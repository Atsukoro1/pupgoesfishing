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
use crate::scene::WALKER;
use pup_shared::fish;
use pup_shared::look::{Look, MARK_COLORS, PARTS, SLOT_NAMES, SLOTS, Slot, items, part, presets, slot};
use pup_shared::proto::Dir;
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

/// Ids and screen positions of visible players, three i32 each. The positions
/// are 256ths of a pixel.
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

/// A picture of the player doing something with another pup, `age`
/// milliseconds after the beginning, or at its best moment.
#[unsafe(no_mangle)]
pub extern "C" fn draw_deed(deed: u32, id: u32, age: i32) -> usize {
    page(|p| {
        let (me, other) = (p.app.my_look(), p.app.look_of(id).unwrap_or_default());
        picture(&deeds::still(deed as u8, (age >= 0).then_some(age), &me, &other))
    })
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
/// 1 how near the fire is, 2 how near the star whale is.
#[unsafe(no_mangle)]
pub extern "C" fn surroundings(what: u32) -> f32 {
    page(|p| p.app.surroundings()[what as usize % 3])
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
    let now = Moment { clock: 0, age: 9.0, turned: 0.5 };
    picture(&art_toys::draw(&state, now))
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
    let fishes = fish::species_of(0).iter().map(|s| {
        format!(
            "{{\"name\":{},\"rarity\":{},\"times\":{},\"zones\":{},\"weather\":{},\"min\":{},\"max\":{}}}",
            json(s.name), s.rarity as u8, s.times, s.zones, s.weather as u8, s.min_mm, s.max_mm
        )
    });
    let chapters = fish::CHAPTERS.iter().map(|c| {
        let verse = join(c.verse.iter().map(|l| json(l)).collect());
        format!("[{},{},{verse},{}]", json(c.title), json(c.home), c.mascot)
    });
    let toys = TOYS.iter().map(|t| format!("[{},{},{}]", json(t.name), t.price, json(t.about)));
    let deeds = DEEDS.iter().map(|d| format!("[{},{}]", json(d.name), d.lasts_ms));
    let all = format!(
        "{{\"chapters\":{},\"deeds\":{},\"deedSize\":[{},{}],\"toys\":{},\"tapes\":{},\"voices\":{},\"toySize\":[{},{}],\"parts\":{},\"slots\":{},\"presets\":{},\"marks\":{},\"fish\":{},\"pup\":[{},{}],\"walker\":[{},{}],\"fishSize\":[{},{}]}}",
        join(chapters.collect()),
        join(deeds.collect()),
        deeds::STILL.0, deeds::STILL.1,
        join(toys.collect()),
        join(TAPES.iter().map(|t| json(t)).collect()),
        join(KINDS.iter().map(|k| json(k)).collect()),
        art_toys::W, art_toys::H,
        join(parts.collect()),
        join(slots.collect()),
        join(presets().iter().map(|(name, _)| json(name)).collect()),
        join(MARK_COLORS.iter().map(|c| json(&format!("#{c:06x}"))).collect()),
        join(fishes.collect()),
        art_pup::W, art_pup::H, WALKER.0, WALKER.1, art_fish::W, art_fish::H,
    );
    output(all.as_bytes())
}
