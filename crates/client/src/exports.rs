//! The functions the page calls. Text, messages and pictures pass through one
//! shared buffer: the page asks for its address with `buffer(len)`, writes or
//! reads there, and functions that return data return its length.

use crate::app::{self, App, OutMsg, json};
use crate::art_fish;
use crate::art_pup::{self, Frame};
use crate::art_toys::{self, Moment};
use crate::canvas::Canvas;
use crate::deeds;
use crate::dice;
use crate::scene::{WALKER, sample};
use pup_shared::boat::BOAT_SLOT;
use pup_shared::byname::{BYNAMES, MAX_SAYS_CHARS, is_milestone};
use pup_shared::fish;
use pup_shared::jukebox::{Juke, is_video};
use pup_shared::isle::{CLIMATES, GROUPS, ISLE_SLOT, ITEMS, Item, LAND_SLOT, LEVELS, MAX_THINGS, MAX_TITLE_CHARS, Make, shows_fish};
use pup_shared::look::{Look, MARK_COLORS, PARTS, SLOT_NAMES, SLOTS, Slot, items, part, presets, slot};
use pup_shared::rules;
use pup_shared::proto::{Dir, Goal, Trust};
use pup_shared::rng::Rng;
use pup_shared::together::DEEDS;
use pup_shared::toys::{Act, Board, FOUR_W, Four, State, TAPES, TOYS};
use pup_shared::voice::{KINDS, Voice};
use std::cell::RefCell;

struct Page {
    app: App,
    /// The look being edited in the creator.
    draft: Look,
    rng: Rng,
    /// The last frame as the browser wants it, and what `places` and `walker`
    /// tell about it.
    pixels: Vec<u8>,
    places: Vec<f32>,
    walker: Vec<u8>,
}

thread_local! {
    static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) };
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn page<T: Default>(f: impl FnOnce(&mut Page) -> T) -> T {
    PAGE.with_borrow_mut(|p| p.as_mut().map(f).unwrap_or_default())
}

fn input(len: usize) -> Vec<u8> {
    BUFFER.with_borrow(|b| b[..len.min(b.len())].to_vec())
}

fn text(len: usize) -> String {
    String::from_utf8_lossy(&input(len)).into_owned()
}

fn output(bytes: &[u8]) -> usize {
    BUFFER.with_borrow_mut(|b| {
        b.clear();
        b.extend_from_slice(bytes);
    });
    bytes.len()
}

/// Pixels as the browser wants them: red, green, blue, alpha.
fn rgba(px: &[u32], out: &mut Vec<u8>) {
    out.resize(px.len() * 4, 0);
    for (p, to) in px.iter().zip(out.as_chunks_mut::<4>().0) {
        *to = p.rotate_left(8).to_be_bytes();
    }
}

fn picture(c: &Canvas) -> usize {
    BUFFER.with_borrow_mut(|b| {
        rgba(&c.px, b);
        b.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn buffer(len: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|b| {
        if b.len() < len {
            b.resize(len, 0);
        }
        b.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn start(width: i32, height: i32, seed: u32, unix_ms: f64) {
    let page = Page {
        app: App::new(width, height, unix_ms as u64),
        draft: Look::default(),
        rng: Rng::new(seed as u64),
        pixels: Vec::new(),
        places: Vec::new(),
        walker: Vec::new(),
    };
    PAGE.with_borrow_mut(|p| *p = Some(page));
}

#[unsafe(no_mangle)]
pub extern "C" fn resize(width: i32, height: i32) {
    page(|p| p.app.scene.resize(width, height));
}

/// What the start screen shows: the pup fishing on the pier (0) or the dock
/// (1). The middle of the screen is `x` and `y` away from there.
#[unsafe(no_mangle)]
pub extern "C" fn lobby(spot: u32, x: f32, y: f32) {
    page(|p| {
        p.app.show_lobby(spot as usize, (x, y));
        p.app.dress_lobby(p.draft.clone());
    });
}

/// How far the view still is from that place, sideways and downwards.
#[unsafe(no_mangle)]
pub extern "C" fn lobby_x() -> f32 {
    page(|p| p.app.lobby_ahead().0)
}

#[unsafe(no_mangle)]
pub extern "C" fn lobby_y() -> f32 {
    page(|p| p.app.lobby_ahead().1)
}

/// Draws a frame, which is a pixel larger than the screen each way, and
/// returns the address of its pixels.
#[unsafe(no_mangle)]
pub extern "C" fn frame(now: f64) -> *const u8 {
    PAGE.with_borrow_mut(|p| match p {
        Some(p) => {
            p.app.frame(now);
            rgba(&p.app.scene.frame.px, &mut p.pixels);
            p.places = p.app.places();
            p.pixels.as_ptr()
        }
        None => std::ptr::null(),
    })
}

/// The address of numbers about the last frame: how far the screen begins
/// inside its first pixel, across and down, how many pups walk between the
/// pixels of the world, and then where the picture of each of them belongs on
/// the screen, two each.
#[unsafe(no_mangle)]
pub extern "C" fn places() -> usize {
    page(|p| p.places.as_ptr() as usize)
}

/// The address of the picture of one of these pups.
#[unsafe(no_mangle)]
pub extern "C" fn walker(n: usize) -> usize {
    page(|p| {
        rgba(&p.app.scene.walkers[n].px, &mut p.walker);
        p.walker.as_ptr() as usize
    })
}

/// Ids and screen positions of visible players, and whether they walk, four i32
/// each. The positions are 256ths of a pixel.
#[unsafe(no_mangle)]
pub extern "C" fn labels() -> usize {
    let bytes: Vec<u8> =
        page(|p| p.app.labels().into_iter().flatten().flat_map(i32::to_le_bytes).collect());
    output(&bytes)
}

/// The next thing for the page: a first byte of 0 starts a frame for the
/// server, 1 a JSON event. Returns 0 when there is nothing left.
#[unsafe(no_mangle)]
pub extern "C" fn next_out() -> usize {
    match page(|p| p.app.next_out()) {
        Some(OutMsg::Server(bytes)) => output(&[&[0], &bytes[..]].concat()),
        Some(OutMsg::Event(json)) => output(&[&[1], json.as_bytes()].concat()),
        None => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn on_server(len: usize, now: f64) {
    let bytes = input(len);
    page(|p| p.app.on_server(&bytes, now));
}

#[unsafe(no_mangle)]
pub extern "C" fn disconnected() {
    page(|p| p.app.disconnected());
}

/// The buffer holds the recovery code, a line break and the name.
#[unsafe(no_mangle)]
pub extern "C" fn hello(len: usize) {
    let text = text(len);
    let (code, name) = text.split_once('\n').unwrap_or((&text, ""));
    page(|p| p.app.hello(code, name));
}

#[unsafe(no_mangle)]
pub extern "C" fn say(len: usize) {
    let text = text(len);
    page(|p| p.app.say(&text));
}

/// Somebody writes in the bubble over the own pup, or stopped.
#[unsafe(no_mangle)]
pub extern "C" fn writes(on: bool) {
    page(|p| p.app.writes(on));
}

#[unsafe(no_mangle)]
pub extern "C" fn rename(len: usize) {
    let text = text(len);
    page(|p| p.app.rename(&text));
}

#[unsafe(no_mangle)]
pub extern "C" fn set_keys(keys: u32) {
    page(|p| p.app.set_keys(keys as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn act() {
    page(|p| p.app.act());
}

#[unsafe(no_mangle)]
pub extern "C" fn pull_in() {
    page(|p| p.app.pull_in());
}

#[unsafe(no_mangle)]
pub extern "C" fn toggle_sit() {
    page(|p| p.app.toggle_sit());
}

#[unsafe(no_mangle)]
pub extern "C" fn click(x: f32, y: f32) {
    page(|p| p.app.click(x, y));
}

#[unsafe(no_mangle)]
pub extern "C" fn pointing(x: f32, y: f32) -> u32 {
    page(|p| p.app.pointing(x, y))
}

/// Walks towards a point of the screen until `rest`.
#[unsafe(no_mangle)]
pub extern "C" fn steer(x: f32, y: f32) {
    page(|p| p.app.steer(Some((x, y))));
}

#[unsafe(no_mangle)]
pub extern "C" fn rest() {
    page(|p| p.app.steer(None));
}

/// Called now and then while the page is hidden.
#[unsafe(no_mangle)]
pub extern "C" fn idle(now: f64) {
    page(|p| p.app.idle(now));
}

/// The page is about to be hidden.
#[unsafe(no_mangle)]
pub extern "C" fn halt() {
    page(|p| p.app.stop());
}

/// Where the reeling bar is, in pixels of the art.
#[unsafe(no_mangle)]
pub extern "C" fn reel_top() -> i32 {
    page(|p| app::reel_top(p.app.scene.frame.w, p.app.scene.frame.h))
}

#[unsafe(no_mangle)]
pub extern "C" fn ask(id: u32, deed: u32) {
    page(|p| p.app.ask(id, deed as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn answer(from: u32, deed: u32, yes: u32) {
    page(|p| p.app.answer(from, deed as u8, yes != 0));
}

/// The nearest pup within reach, 0 if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn neighbour() -> u32 {
    page(|p| p.app.neighbour().unwrap_or(0))
}

/// The usual key, beside the boats: asks for one, or gets out. Returns whether
/// it was for that.
#[unsafe(no_mangle)]
pub extern "C" fn board() -> u32 {
    page(|p| p.app.board() as u32)
}

/// Takes the boat that the boatkeeper offers, or not.
#[unsafe(no_mangle)]
pub extern "C" fn rent(yes: u32) {
    page(|p| p.app.rent(yes != 0));
}

/// Out of the boat and back to the quay.
#[unsafe(no_mangle)]
pub extern "C" fn get_out() {
    page(|p| p.app.get_out());
}

/// What a boat has to do with another pup, see `App::aboard`.
#[unsafe(no_mangle)]
pub extern "C" fn aboard(id: u32) -> u32 {
    page(|p| p.app.aboard(id))
}

/// Where the boatkeeper stands on the screen, and whether it is seen: three i32
/// like those of `labels`.
#[unsafe(no_mangle)]
pub extern "C" fn boatkeeper() -> usize {
    let bytes: Vec<u8> = page(|p| p.app.keeper_spot().into_iter().flat_map(i32::to_le_bytes).collect());
    output(&bytes)
}

/// Scratches the big sleeper if an ear of it is near, and says whether it is.
#[unsafe(no_mangle)]
pub extern "C" fn scratch() -> bool {
    page(|p| p.app.scratch())
}

/// The key, button or finger that scratches goes down or up.
#[unsafe(no_mangle)]
pub extern "C" fn press(down: bool) {
    page(|p| p.app.press(down));
}

/// Lets a pup off the leash or out of the cage, also the player's own.
#[unsafe(no_mangle)]
pub extern "C" fn let_go(id: u32) {
    page(|p| p.app.let_go(id));
}

/// A picture of the player doing something with another pup, `age`
/// milliseconds after the beginning, or at its best moment. `asked` if the
/// other one began.
#[unsafe(no_mangle)]
pub extern "C" fn draw_deed(deed: u32, id: u32, age: i32, asked: u32) -> usize {
    page(|p| {
        let (me, other) = (p.app.my_look(), p.app.look_of(id).unwrap_or_default());
        let (one, two) = if asked != 0 { (other, me) } else { (me, other) };
        picture(&deeds::still(deed as u8, (age >= 0).then_some(age), &one, &two))
    })
}

/// The bynames that come next by counting, as JSON: [row, has, needs].
#[unsafe(no_mangle)]
pub extern "C" fn milestones() -> usize {
    let next = page(|p| p.app.milestones());
    let all: Vec<_> = next.iter().map(|m| format!("[{},{},{}]", m.0, m.1, m.2)).collect();
    output(format!("[{}]", all.join(",")).as_bytes())
}

/// Puts a byname under the name, or 255 for none.
#[unsafe(no_mangle)]
pub extern "C" fn wear(row: u32) {
    page(|p| p.app.wear(row as u8));
}

/// What the pup says when somebody clicks it.
#[unsafe(no_mangle)]
pub extern "C" fn set_says(len: usize) {
    let text = text(len);
    page(|p| p.app.set_says(&text));
}

/// The fish to show to others, two bytes each.
#[unsafe(no_mangle)]
pub extern "C" fn show_fish(len: usize) {
    let species = input(len).as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
    page(|p| p.app.show_fish(species));
}

#[unsafe(no_mangle)]
pub extern "C" fn emote(n: u32) {
    page(|p| p.app.emote(n as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn buy(slot: u32, row: u32) {
    page(|p| p.app.buy(slot as u8, row as u8));
}

/// What is around the player, from 0.0 to 1.0: 0 the warmth of the place,
/// 1 how near the fire is, 2 how near the star whale is, 3 how far in the
/// harbour it is. 4 is the side where the whale is, from -1.0 to 1.0.
#[unsafe(no_mangle)]
pub extern "C" fn surroundings(what: u32) -> f32 {
    page(|p| p.app.surroundings()[what as usize % 5])
}

/// The chapter of the water around the float, and 256 times the bit of its
/// zone. -1 without a line in the water.
#[unsafe(no_mangle)]
pub extern "C" fn waters() -> i32 {
    page(|p| p.app.waters().map_or(-1, |(home, zone)| home as i32 | (zone as i32) << 8))
}

/// The parts of the day whose fish bite at the player's float, one bit each.
#[unsafe(no_mangle)]
pub extern "C" fn hours() -> u32 {
    page(|p| p.app.hours() as u32)
}

/// Minute of the day at the lake, in Prague time.
#[unsafe(no_mangle)]
pub extern "C" fn minute() -> f32 {
    page(|p| p.app.minute())
}

// --- voices and toys ---------------------------------------------------------

/// The mouth of a pup moves for some time.
#[unsafe(no_mangle)]
pub extern "C" fn talk(id: u32, ms: f64) {
    page(|p| p.app.talk(id, ms));
}

#[unsafe(no_mangle)]
pub extern "C" fn set_voice(kind: u32, pitch: u32, speed: u32, melody: u32) {
    let bytes = [kind, pitch, speed, melody].map(|n| n.min(255) as u8);
    if let Some(voice) = Voice::from_bytes(&bytes) {
        page(|p| p.app.set_voice(voice));
    }
}

/// Takes one of the player's toys out.
#[unsafe(no_mangle)]
pub extern "C" fn put_toy(kind: u32) {
    page(|p| p.app.put_toy(kind as u8));
}

#[unsafe(no_mangle)]
pub extern "C" fn pack_toy() {
    page(|p| p.app.pack_toy());
}

/// Walks to somebody's toy and uses it, like a click on it.
#[unsafe(no_mangle)]
pub extern "C" fn use_toy(owner: u32) {
    page(|p| p.app.use_toy(owner));
}

#[unsafe(no_mangle)]
pub extern "C" fn toy_play(owner: u32, a: u32, b: u32, c: u32) {
    page(|p| p.app.act_on_toy(owner, Act::Play(a as u8, b as u8, c as u8)));
}

/// Whose jukebox a pup hears: the account of the owner, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn listens(id: u32) -> u32 {
    page(|p| p.app.listens_to(id))
}

/// Adds a song to the room, its number at YouTube from the shared buffer.
#[unsafe(no_mangle)]
pub extern "C" fn add_song(length: usize) {
    if let Ok(video) = text(length).as_bytes().try_into()
        && is_video(&video)
    {
        page(|p| p.app.juke(Juke::Add(video)));
    }
}

/// What else can be done with headphones on: 0 takes a song out, 1 says how many
/// seconds it takes, 2 that it does not play, 3 takes the headphones off, and 4
/// takes them from the pup `n`.
#[unsafe(no_mangle)]
pub extern "C" fn juke(what: u32, n: u32, secs: u32) {
    page(|p| {
        p.app.juke(match what {
            0 => Juke::Drop(n as u16),
            1 => Juke::Long(n as u16, secs.min(u16::MAX as u32) as u16),
            2 => Juke::Fails(n as u16),
            3 => Juke::TakeOff,
            _ => Juke::Out(n),
        })
    });
}

/// Takes the headphones that hang on a jukebox, without walking there first.
#[unsafe(no_mangle)]
pub extern "C" fn take_headphones(owner: u32) {
    page(|p| p.app.act_on_toy(owner, Act::Touch));
}

/// Puts a tape into a boombox; a negative number turns it off.
#[unsafe(no_mangle)]
pub extern "C" fn toy_tape(owner: u32, tape: i32) {
    page(|p| p.app.act_on_toy(owner, Act::Tape(u8::try_from(tape).ok())));
}

/// 0 rolls or kicks, 1 leaves the seat, 2 starts again and 3 gives up.
#[unsafe(no_mangle)]
pub extern "C" fn toy_act(owner: u32, what: u32) {
    let act = [Act::Touch, Act::Rise, Act::Restart, Act::GiveUp][what as usize % 4];
    page(|p| p.app.act_on_toy(owner, act));
}

/// The squares a chess piece may go to, one byte each.
#[unsafe(no_mangle)]
pub extern "C" fn toy_moves(owner: u32, from: u32) -> usize {
    output(&page(|p| p.app.toy_moves(owner, from as u8)))
}

/// How far a point of the world is from the player, in pixels.
#[unsafe(no_mangle)]
pub extern "C" fn far_from(x: f32, y: f32) -> f32 {
    page(|p| p.app.far_from(x, y))
}

/// Goes through the door before which the pup stands, if there is one.
#[unsafe(no_mangle)]
pub extern "C" fn go_in() -> u32 {
    page(|p| p.app.go_in() as u32)
}

/// Out of a shop, back to the harbour.
#[unsafe(no_mangle)]
pub extern "C" fn leave_room() {
    page(|p| p.app.leave_room());
}

/// The trader has reason to be happy.
#[unsafe(no_mangle)]
pub extern "C" fn please_trader() {
    page(|p| p.app.please_trader());
}

/// Looks for a cushion and a cup of tea. Returns 0 if all of them are taken.
#[unsafe(no_mangle)]
pub extern "C" fn have_tea() -> u32 {
    page(|p| p.app.have_tea() as u32)
}

/// The window with the wares is closed.
#[unsafe(no_mangle)]
pub extern "C" fn leave_shop() {
    page(|p| p.app.leave_shop());
}

/// Moves the view, so that the pup is seen above what covers the lower part of
/// the screen.
#[unsafe(no_mangle)]
pub extern "C" fn look_over_wares(sink: f32) {
    page(|p| p.app.look_over_wares(sink));
}

/// How far to the right of the player a point is.
#[unsafe(no_mangle)]
pub extern "C" fn side_of(x: f32) -> f32 {
    page(|p| x - p.app.position().0)
}

/// A toy as it looks in the middle of being used.
#[unsafe(no_mangle)]
pub extern "C" fn draw_toy(kind: u32) -> usize {
    let mut state = State::new(kind as u8).unwrap_or(State::Ball);
    if let State::Table(t) = &mut state
        && let Board::Four(game) = &mut t.board
    {
        *game = Four::default();
        for column in [3, 3, 2, 4, 4, 1, 2, 2, 5] {
            game.play(column % FOUR_W as u8);
        }
    }
    let now = Moment { clock: 0, age: 9.0, turned: 0.5, lit: None };
    picture(&art_toys::draw(&state, now))
}

// --- isles -------------------------------------------------------------------

/// The size of the pictures of things to build with.
pub const ITEM_SIZE: (i32, i32) = sample::SIZE;

/// Goes to the isle of the pup with this `who`, or to the lake for 0.
#[unsafe(no_mangle)]
pub extern "C" fn travel(who: u32) {
    page(|p| p.app.travel(if who == 0 { Goal::Lake } else { Goal::Isle(who) }));
}

/// Goes where an invitation link leads to. The buffer holds its code.
#[unsafe(no_mangle)]
pub extern "C" fn follow_link(len: usize) {
    let link = text(len);
    page(|p| p.app.travel(Goal::Link(link)));
}

/// Names the own isle, and opens it for everybody or closes it.
#[unsafe(no_mangle)]
pub extern "C" fn set_isle(open: u32, len: usize) {
    let title = text(len);
    page(|p| p.app.set_isle(&title, open != 0));
}

#[unsafe(no_mangle)]
pub extern "C" fn invite(who: u32) {
    page(|p| p.app.invite(who));
}

/// 0 takes the key to the own isle away, 1 lets a pup come, 2 also build, and 3
/// sends it away until it is asked to come again.
#[unsafe(no_mangle)]
pub extern "C" fn set_trust(who: u32, trust: u32) {
    let trust = [Trust::None, Trust::Visit, Trust::Build, Trust::Away][trust.min(3) as usize];
    page(|p| p.app.set_trust(who, trust));
}

#[unsafe(no_mangle)]
pub extern "C" fn new_link() {
    page(|p| p.app.new_link());
}

/// The answer is an `isles` event.
#[unsafe(no_mangle)]
pub extern "C" fn ask_isles() {
    page(|p| p.app.ask_isles());
}

/// Begins or ends building.
#[unsafe(no_mangle)]
pub extern "C" fn build(on: u32) {
    page(|p| p.app.build(on != 0));
}

/// 0 the hand picks and moves things, 1 puts down what is held, 2 takes away,
/// 3 moves the door.
#[unsafe(no_mangle)]
pub extern "C" fn build_tool(tool: u32) {
    page(|p| p.app.build_tool(tool));
}

/// What tool 1 puts down: a row of the catalogue, one of its looks, whether
/// it is turned round, and the fish it shows, 65535 for none.
#[unsafe(no_mangle)]
pub extern "C" fn build_item(row: u32, look: u32, flip: u32, fish: u32) {
    page(|p| p.app.build_item(row, look, flip != 0, fish));
}

/// How many tiles wide the ground is painted and cleared, 1 to 3.
#[unsafe(no_mangle)]
pub extern "C" fn build_brush(wide: u32) {
    page(|p| p.app.build_brush(wide));
}

/// The mouse is over this point of the screen.
#[unsafe(no_mangle)]
pub extern "C" fn build_point(x: f32, y: f32) {
    page(|p| p.app.build_point(Some((x, y))));
}

/// The mouse has left the world.
#[unsafe(no_mangle)]
pub extern "C" fn build_leave() {
    page(|p| p.app.build_point(None));
}

#[unsafe(no_mangle)]
pub extern "C" fn build_press(x: f32, y: f32) {
    page(|p| p.app.build_press(x, y));
}

#[unsafe(no_mangle)]
pub extern "C" fn build_drag(x: f32, y: f32) {
    page(|p| p.app.build_drag(x, y));
}

#[unsafe(no_mangle)]
pub extern "C" fn build_release() {
    page(|p| p.app.build_release());
}

/// Forgets the stroke or the move that has begun.
#[unsafe(no_mangle)]
pub extern "C" fn build_cancel() {
    page(|p| p.app.build_cancel());
}

/// Moves the view by pixels of the art.
#[unsafe(no_mangle)]
pub extern "C" fn build_pan(dx: f32, dy: f32) {
    page(|p| p.app.build_pan(dx, dy));
}

/// Turns round what is picked, or else what is held.
#[unsafe(no_mangle)]
pub extern "C" fn build_turn() {
    page(|p| p.app.build_turn());
}

/// Gives the picked thing another look.
#[unsafe(no_mangle)]
pub extern "C" fn build_look(look: u32) {
    page(|p| p.app.build_look(look));
}

/// Shows another fish in the picked thing.
#[unsafe(no_mangle)]
pub extern "C" fn build_fish(fish: u32) {
    page(|p| p.app.build_fish(fish));
}

/// Takes the picked thing away.
#[unsafe(no_mangle)]
pub extern "C" fn build_take() {
    page(|p| p.app.build_take());
}

/// Holds another one like the picked thing.
#[unsafe(no_mangle)]
pub extern "C" fn build_copy() {
    page(|p| p.app.build_copy());
}

#[unsafe(no_mangle)]
pub extern "C" fn build_undo() {
    page(|p| p.app.build_undo());
}

#[unsafe(no_mangle)]
pub extern "C" fn build_redo() {
    page(|p| p.app.build_redo());
}

#[unsafe(no_mangle)]
pub extern "C" fn build_climate(n: u32) {
    page(|p| p.app.build_climate(n));
}

/// A picture of something to build with.
#[unsafe(no_mangle)]
pub extern "C" fn draw_item(row: u32, look: u32) -> usize {
    page(|p| picture(&p.app.scene.draw_item(row as usize, look as usize)))
}

// --- the pup creator ---------------------------------------------------------

/// Starts editing the look the player has now.
#[unsafe(no_mangle)]
pub extern "C" fn edit_open() {
    page(|p| p.draft = p.app.my_look());
}

#[unsafe(no_mangle)]
pub extern "C" fn edit_save() {
    page(|p| p.app.set_look(p.draft));
}

#[unsafe(no_mangle)]
pub extern "C" fn edit_part(part: usize, style: u32) {
    page(|p| {
        if PARTS.get(part).is_some_and(|x| (style as usize) < x.styles.len()) {
            p.draft.parts[part] = style as u8;
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn edit_color(area: usize, rgb: u32) {
    page(|p| {
        if let Some(c) = p.draft.colors.get_mut(area) {
            *c = rgb & 0xFF_FFFF;
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn edit_wear(slot_n: u32, row: u32) {
    page(|p| {
        if let Some(s) = slot(slot_n as u8) {
            p.draft.put_on(s, row as u8);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn edit_dye(slot: usize, n: usize, rgb: u32) {
    page(|p| {
        if let Some(c) = p.draft.dyes.get_mut(slot).and_then(|d| d.get_mut(n)) {
            *c = rgb & 0xFF_FFFF;
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn edit_mark(pixel: usize, color: u32) {
    page(|p| {
        if (color as usize) < MARK_COLORS.len()
            && let Some(c) = p.draft.mark.get_mut(pixel)
        {
            *c = color as u8;
        }
    });
}

/// Takes the body of a preset and keeps the clothes and the mark.
#[unsafe(no_mangle)]
pub extern "C" fn edit_preset(n: usize) {
    page(|p| {
        if let Some((_, look)) = presets().get(n) {
            p.draft.parts = look.parts;
            p.draft.colors = look.colors;
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn edit_dice() {
    page(|p| dice::roll(&mut p.draft, &mut p.rng));
}

/// The draft as bytes, for undo and for sharing.
#[unsafe(no_mangle)]
pub extern "C" fn edit_get() -> usize {
    let bytes = page(|p| p.draft.to_bytes().to_vec());
    output(&bytes)
}

/// Replaces the draft. Returns 1 if the bytes were a valid look.
#[unsafe(no_mangle)]
pub extern "C" fn edit_set(len: usize) -> u32 {
    let look = Look::from_bytes(&input(len));
    page(|p| {
        look.map(|l| p.draft = l).is_some() as u32
    })
}

fn direction(n: u32) -> Dir {
    [Dir::Down, Dir::Right, Dir::Up, Dir::Left][n as usize % 4]
}

/// Draws the draft. `pose` is 0 standing, 1 sitting, 2 to 5 walking.
#[unsafe(no_mangle)]
pub extern "C" fn draw_draft(dir: u32, pose: u32, wag: u32) -> usize {
    let frame = match pose {
        0 => Frame::Stand,
        1 => Frame::Sit,
        n => Frame::Walk((n - 2) as u8 % 4),
    };
    picture(&art_pup::draw(&page(|p| p.draft), direction(dir), frame, wag != 0))
}

/// Draws a player at the lake from the front, `talking` with an open mouth.
#[unsafe(no_mangle)]
pub extern "C" fn draw_player(id: u32, talking: u32) -> usize {
    let frame = if talking != 0 { Frame::Talk } else { Frame::Stand };
    match page(|p| p.app.look_of(id)) {
        Some(look) => picture(&art_pup::draw(&look, direction(0), frame, false)),
        None => 0,
    }
}

/// Draws the draft with one thing changed, for the pictures on the buttons.
/// `kind` is 0 for a body part, 1 for an item and 2 for a preset.
#[unsafe(no_mangle)]
pub extern "C" fn draw_choice(kind: u32, which: usize, row: u32, dir: u32) -> usize {
    let mut look = page(|p| p.draft);
    match kind {
        0 if which < PARTS.len() => {
            look.parts[which] = row as u8;
            // A hat would hide what is being chosen.
            if matches!(which, part::EARS | part::HAIR | part::FACE) {
                look.wear[Slot::Hat as usize] = 0;
            }
        }
        1 => {
            if let Some(s) = slot(which as u8)
                && look.wear[which] != row as u8
            {
                look.put_on(s, row as u8);
            }
        }
        _ => {
            if let Some((_, preset)) = presets().get(which) {
                look = *preset;
            }
        }
    }
    picture(&art_pup::draw(&look, direction(dir), Frame::Stand, false))
}

#[unsafe(no_mangle)]
pub extern "C" fn draw_fish(id: u32) -> usize {
    fish::get(id as u16).map_or(0, |s| picture(&art_fish::draw(s, id as u16)))
}

/// Everything the page shows in lists, as JSON.
#[unsafe(no_mangle)]
pub extern "C" fn catalog() -> usize {
    let join = |items: Vec<String>| format!("[{}]", items.join(","));
    let parts = PARTS.iter().map(|p| {
        let styles = join(p.styles.iter().map(|s| json(s)).collect());
        let tints = join(p.tints.iter().map(|(n, label)| format!("[{n},{}]", json(label))).collect());
        format!("{{\"name\":{},\"styles\":{styles},\"tints\":{tints}}}", json(p.name))
    });
    let slots = SLOTS.iter().map(|s| {
        let rows = items(*s).iter().map(|i| format!("[{},{}]", json(i.name), i.price));
        format!("{{\"name\":{},\"items\":{}}}", json(SLOT_NAMES[*s as usize]), join(rows.collect()))
    });
    let fishes = fish::species_of(0).iter().enumerate().map(|(id, s)| {
        format!(
            "{{\"name\":{},\"rarity\":{},\"times\":{},\"zones\":{},\"weather\":{},\"min\":{},\"max\":{},\"worth\":{}}}",
            json(s.name), s.rarity as u8, s.times, s.zones, s.weather as u8, s.min_mm, s.max_mm,
            rules::value(&rules::Catch { species: id as u16, size_mm: s.min_mm, shiny: false })
        )
    });
    let chapters = fish::CHAPTERS.iter().map(|c| {
        let verse = join(c.verse.iter().map(|l| json(l)).collect());
        format!("[{},{},{verse},{}]", json(c.title), json(c.home), c.mascot)
    });
    let toys = TOYS.iter().map(|t| format!("[{},{},{}]", json(t.name), t.price, json(t.about)));
    let deeds = DEEDS.iter().enumerate().map(|(n, d)| {
        let (w, h) = deeds::still_size(n as u8);
        format!("[{},{},[{w},{h}]]", json(d.name), d.lasts_ms)
    });
    let made = |i: &Item| match i.make {
        Make::Ground(_) => "ground",
        Make::Wall(_) => "wall",
        Make::Thing(kind) if shows_fish(kind) => "fish",
        Make::Thing(_) => "thing",
    };
    let isle = format!(
        "{{\"items\":{},\"groups\":{},\"levels\":{},\"climates\":{},\"itemSize\":[{},{}],\"itemSlot\":{ISLE_SLOT},\"landSlot\":{LAND_SLOT},\"maxThings\":{MAX_THINGS},\"maxTitle\":{MAX_TITLE_CHARS}}}",
        join(ITEMS.iter().map(|i| format!("[{},{},{},{},\"{}\"]", json(i.name), i.price, i.group, i.looks, made(i))).collect()),
        join(GROUPS.iter().map(|g| json(g)).collect()),
        join(LEVELS.iter().map(|l| format!("[{},{},{},{}]", json(l.name), l.price, l.size.0, l.size.1)).collect()),
        join(CLIMATES.iter().map(|c| json(c.0)).collect()),
        ITEM_SIZE.0, ITEM_SIZE.1,
    );
    let all = format!(
        "{{\"boatSlot\":{BOAT_SLOT},\"isle\":{isle},\"maxSays\":{MAX_SAYS_CHARS},\"bynames\":{},\"chapters\":{},\"deeds\":{},\"toys\":{},\"tapes\":{},\"voices\":{},\"toySize\":[{},{}],\"parts\":{},\"slots\":{},\"presets\":{},\"marks\":{},\"fish\":{},\"odds\":{},\"pup\":[{},{}],\"walker\":[{},{}],\"fishSize\":[{},{}]}}",
        join(BYNAMES.iter().enumerate().map(|(n, b)| format!("[{},{},{}]", json(b.text), json(b.hint), is_milestone(n))).collect()),
        join(chapters.collect()),
        join(deeds.collect()),
        join(toys.collect()),
        join(TAPES.iter().map(|t| json(t)).collect()),
        join(KINDS.iter().map(|k| json(k)).collect()),
        art_toys::W, art_toys::H,
        join(parts.collect()),
        join(slots.collect()),
        join(presets().iter().map(|(name, _)| json(name)).collect()),
        join(MARK_COLORS.iter().map(|c| json(&format!("#{c:06x}"))).collect()),
        join(fishes.collect()),
        join((0..5).map(|r| format!("{:?}", rules::one_in(r))).collect()),
        art_pup::W, art_pup::H, WALKER.0, WALKER.1, art_fish::W, art_fish::H,
    );
    output(all.as_bytes())
}
