//! The running game in the browser: who is where, what the player does, and
//! what the page needs to know. It never calls JavaScript; the page passes
//! input in and collects messages and events with `next_out`.

mod boats;
mod build;
mod harbour;
mod lobby;
mod places;
mod play;
mod rooms;
mod sleeper;

use crate::art_props::smooth;
use crate::art_fish;
use crate::art_hold;
use crate::art_pup::{self, Frame};
use crate::canvas::Canvas;
use crate::deeds;
use crate::scene::place::GRID;
use crate::scene::{AnswerView, DeedView, FishView, FledView, HoldView, LineView, Prize, PupView, Scene, StrayView, Tug, View};
use build::Building;
use harbour::{Behind, Harbour};
use lobby::Lobby;
use places::{Passage, Visit};
use rooms::{Inside, TRADER};
use pup_shared::byname::{self, Profile};
use pup_shared::drift::{DASH_MS, Way};
use pup_shared::hold;
use pup_shared::jukebox::{Juke, Room};
use pup_shared::look::{Look, Slot};
use pup_shared::map::{CAST_RANGE, keeps_line};
use pup_shared::proto::{ClientMsg, Dir, Goal, LogEntry, Motion, Player, Pose, ServerMsg, Stray, VERSION, WALK_SPEED};
use pup_shared::reel::{BAR, CALM_MS, DIVE_MS, MISSES_TO_LOSE, Reel, Step, Tap};
use pup_shared::sleeper::leash as leash_of;
use pup_shared::together::{CAGE, DEEDS, LEASH, in_reach};
use pup_shared::toys::{Act, Board, EMPTY, Fly, NEAR, Outcome, Placed, State};
use pup_shared::voice::Voice;
use pup_shared::{fish, rules};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt::Write;

const SEND_EVERY_MS: f64 = 100.0;
/// How far behind the last message other pups are drawn.
const BEHIND_SECS: f32 = 0.2;
const PRIZE_MS: f64 = 2600.0;
/// How long the page keeps an epic or legendary fish a secret, see `.reveal` in
/// style.css.
const SECRET_MS: f64 = 1000.0;
const EMOTE_MS: f64 = 3200.0;
/// Labels are placed in parts of a pixel.
pub const PARTS: f32 = 256.0;
/// How quickly the camera follows the pup, and how quickly it looks ahead.
const CAMERA_PER_SEC: f32 = 10.0;
/// The camera looks at the pup this far above its feet.
const EYES: f32 = 12.0;
const LOOK_PER_SEC: f32 = 4.0;
/// So many pups can walk between the pixels of the world at the same time.
const WALKERS: usize = 8;
const MARK_MS: f64 = 700.0;
const AFTER_BITE_MS: f64 = 700.0;
/// So long a wake can be seen after a fish has dashed off with a float.
const WAKE_MS: u64 = 25_000;
/// A float that was let go drifts back to its way for this long.
const SLIPS_MS: f32 = 700.0;
/// The float of a pup whose own is gone.
const CORK: u32 = 0xC79A6B;
/// A cast without an answer from the server may be repeated after this time.
const CAST_WAITS_MS: f64 = 2000.0;
/// The line comes out with a fish, and flies out again after this time.
const RECAST_MS: f64 = 1500.0;
/// The star whale answers so long after a fish was landed in its pool, and after
/// one that is a secret at first. So long its stars fall.
const ANSWERS_MS: f64 = 900.0;
const ANSWERS_LATE_MS: f64 = 2200.0;
const ANSWER_MS: f64 = 4000.0;
/// A fight may last longer than the pool stays, and most fights of others are
/// not seen, so they count as this long.
const FIGHT_MS: u64 = 8_000;
/// The mouth opens and closes this often while a pup talks.
const SYLLABLE_MS: u64 = 95;
/// The middle of the lake, which the start screen looks at.
const LAKE: (f32, f32) = (770.0, 515.0);
/// An ear that nobody scratches: no pup has this number.
const EMPTY_PAW: u32 = 0;

pub mod key {
    pub const UP: u8 = 1;
    pub const DOWN: u8 = 2;
    pub const LEFT: u8 = 4;
    pub const RIGHT: u8 = 8;
}

/// Something for the page to pass on.
#[derive(Debug, PartialEq)]
pub enum OutMsg {
    /// A frame for the server.
    Server(Vec<u8>),
    /// A JSON object for the user interface.
    Event(String),
}

struct Actor {
    player: Player,
    /// Where it is drawn; follows the last known position smoothly.
    x: f32,
    y: f32,
    /// How fast it follows, in pixels per second, and where it looks.
    speed: f32,
    dir: Dir,
    art: HashMap<(u8, Frame, bool), Canvas>,
    emote: Option<(u8, f64)>,
    prize: Option<(u16, f64)>,
    /// When the line flies out; before that it is not in the water.
    cast_at: f64,
    /// Talks until then.
    talks: f64,
    hook: Option<Hook>,
    fled: Option<Fled>,
}

/// Where the float in the lip of a fish is, next to that of the line: it comes
/// there from where it was hooked.
fn beside(float: (f32, f32), s: &Stray, age: f32) -> (f32, f32) {
    let t = smooth((age / 0.5).clamp(0.0, 1.0));
    let (x, y) = (s.run.at.0 as f32, s.run.at.1 as f32);
    (x + (float.0 + 7.0 - x) * t, y + (float.1 + 2.0 - y) * t)
}

/// What bites on the player's own line.
#[derive(Clone, Copy)]
struct Bite {
    seed: u32,
    rarity: u8,
    /// How often it got away, if it has a float already.
    tired: Option<u8>,
}

struct Toy {
    placed: Placed,
    /// Where it is drawn; balls follow the last known position smoothly.
    x: f32,
    y: f32,
    /// Pixels per second, and how far the ball has turned.
    speed: f32,
    turned: f32,
    /// When it was taken out or, for dice, rolled.
    since: f64,
    show: play::Show,
}

/// Something two pups do together.
struct Deed {
    /// The one who asked, and the other one.
    a: u32,
    b: u32,
    deed: u8,
    /// When the news came, and when they began: once both are in place.
    known: f64,
    since: Option<f64>,
    heard: bool,
}

/// A pup on a leash or in a cage.
struct Held {
    by: u32,
    kind: u8,
    /// When the cage came down or the leash was clipped on. Before that the
    /// two are still busy with it.
    since: Option<f64>,
}

/// How long a cage takes to fly away.
const LIFT_MS: f64 = 700.0;
/// The pull is over when nothing was heard of it for this long.
const TUG_MS: f64 = 300.0;

/// After this time they begin even if one of them is still on the way.
const DEED_WAITS_MS: f64 = 1300.0;

struct Reeling {
    reel: Reel,
    /// Lies ahead while the float is under.
    swing_from: f64,
    /// What the last tap was, and when.
    last: Option<(Tap, f64)>,
    /// Where the float stopped after the last hit. The water is still, and the
    /// server says what comes next.
    still: Option<u32>,
}

/// What hangs on the line of a pup.
struct Hook {
    rarity: u8,
    /// Half the length of its shadow.
    shadow: u8,
    since: f64,
    /// It took the line from another fish.
    pulled: bool,
    /// Own hits since then.
    hits: u32,
    /// The part of the day when it took the line, one bit from `fish::time`.
    time: u8,
}

impl Hook {
    fn view(&self, now: f64) -> FishView {
        let age = ((now - self.since) / 1000.0) as f32;
        FishView { rarity: self.rarity, shadow: self.shadow, age, pulled: self.pulled, hits: self.hits }
    }
}

/// A fish that swims off.
struct Fled {
    shadow: u8,
    since: f64,
    /// Where it, its nose and the float were.
    from: Tug,
    /// Away from the pup, one pixel long.
    away: (f32, f32),
}

pub struct App {
    pub scene: Scene,
    /// Milliseconds since the page opened.
    now: f64,
    /// When the last frame was drawn.
    drawn: f64,
    /// Server time and the page's time when it was received.
    clock: (u64, f64),
    actors: BTreeMap<u32, Actor>,
    /// Toys that are out, by their owner.
    toys: BTreeMap<u32, Toy>,
    me: Option<u32>,
    /// The number of the player's account, known once its pup appears.
    who: Option<u32>,
    /// The isle where the player is, `None` at the lake.
    visit: Option<Visit>,
    /// The shop where the player is.
    inside: Option<Inside>,
    /// How wide and tall its trader is, once it was drawn.
    trader_size: (i32, i32),
    /// The way to another place, while clouds close over the old one.
    passage: Option<Passage>,
    /// Where the pup goes once everything it has built is sent.
    leaving: Option<Goal>,
    /// How much of the picture clouds cover, from 0.0 to 1.0.
    clouds: f32,
    /// The camera goes to the pup at once, because it is somewhere else now.
    arrived: bool,
    building: Building,
    fleet: boats::Fleet,
    raining: bool,
    rain: f32,
    keys: u8,
    path: Vec<(i32, i32)>,
    cast_after: Option<(i32, i32)>,
    /// The float of this pup is what the cast is for, wherever it is by then.
    chase: Option<u32>,
    /// Fish that swim around with a float.
    strays: Vec<(Stray, Way)>,
    /// How far beside its way such a float was last seen, and since when it
    /// drifts back.
    slips: HashMap<u32, ((f32, f32), f64)>,
    /// What the star whale answers, and when its stars begin to fall.
    answers: Vec<(AnswerView, f64)>,
    /// The seat the player walks to, and where to look from there.
    sit_after: Option<((i32, i32), Dir)>,
    /// The toy the player walks to, by its owner, and the seat there.
    use_after: Option<(u32, Option<u8>)>,
    /// The pup the player walks to, and what to ask it for.
    ask_after: Option<(u32, u8)>,
    /// The player walks to a door, and what is behind it.
    door_after: Option<Behind>,
    harbour: Harbour,
    /// The ear of the sleeper that the player walks to.
    scratch_after: Option<usize>,
    sleeper: sleeper::Sleeper,
    /// What this pup asked for, and what others ask it for.
    offers: BTreeMap<(u32, u32), u8>,
    deeds: Vec<Deed>,
    /// Who is on a leash or in a cage, by the pup that is held.
    holds: BTreeMap<u32, Held>,
    /// Cages that fly away: from where, and since when.
    lifted: Vec<((i32, i32), f64)>,
    /// When the leash pulled at the player last. Until the pup is there, it
    /// does not walk by itself.
    tug: Option<f64>,
    /// When the player last tried to walk out of the cage.
    rattled: f64,
    /// Where the player clicked, and when.
    mark: Option<((i32, i32), f64)>,
    sent: Motion,
    sent_at: f64,
    bite: Option<Bite>,
    reeling: Option<Reeling>,
    /// News that would break the still water after the last hit, until when.
    breath: Option<(f64, Vec<ServerMsg>)>,
    /// When the last bite was over. The next clicks are still meant for it.
    ended: f64,
    /// When a cast was sent that the server has not answered yet.
    casting: f64,
    /// Where the pup was when it cast.
    stood: (u16, u16),
    /// The pup fishes by itself, because nobody answered its bites.
    alone: bool,
    /// Where on the screen a finger or button is held to walk there.
    heading: Option<(f32, f32)>,
    /// Who was fishing where when the connection was lost.
    resume: Option<(u32, (u16, u16), (u16, u16))>,
    /// When the last question was sent.
    asked: f64,
    /// Where the line was before the pup walked over to somebody. It goes out
    /// again there as soon as the two are done.
    again: Option<(u16, u16)>,
    /// The camera follows the pup, and looks ahead to the bobber more slowly.
    camera: (f32, f32),
    ahead: (f32, f32),
    /// Where the pup was when the camera last followed it.
    followed: (f32, f32),
    lobby: Lobby,
    log: HashMap<u16, LogEntry>,
    tallies: [u32; byname::TALLIES],
    /// Which pups here wear headphones, and whose jukebox they hear.
    listens: HashMap<u32, u32>,
    pub owned: HashSet<(u8, u8)>,
    pub coins: u32,
    fish_art: HashMap<u16, Canvas>,
    out: VecDeque<OutMsg>,
}

/// What a pup shows of itself, as fields of an event.
fn about(p: &Profile) -> String {
    format!(
        "\"byname\":{},\"smells\":{},\"says\":{},\"shows\":{}",
        p.byname,
        json(&byname::text(byname::SMELLS, p.smell)),
        json(&p.says),
        list(&p.shows, |s| format!("[{},{},{}]", s.species, s.best_mm, s.shiny)),
    )
}

/// A JSON string with quotes.
pub fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn list<T>(items: impl IntoIterator<Item = T>, each: impl Fn(T) -> String) -> String {
    format!("[{}]", items.into_iter().map(each).collect::<Vec<_>>().join(","))
}

impl App {
    /// `unix_ms` is the time on the player's own computer. It is only used
    /// until the server sends the right one.
    pub fn new(width: i32, height: i32, unix_ms: u64) -> Self {
        let scene = Scene::new(width, height);
        let camera = LAKE;
        let harbour = Harbour::new(&scene.place.map);
        App {
            scene,
            now: 0.0,
            drawn: 0.0,
            clock: (unix_ms, 0.0),
            actors: BTreeMap::new(),
            toys: BTreeMap::new(),
            me: None,
            who: None,
            visit: None,
            inside: None,
            trader_size: (0, 0),
            passage: None,
            leaving: None,
            clouds: 0.0,
            arrived: false,
            building: Building::default(),
            fleet: boats::Fleet::default(),
            raining: false,
            rain: 0.0,
            keys: 0,
            path: Vec::new(),
            cast_after: None,
            chase: None,
            strays: Vec::new(),
            slips: HashMap::new(),
            answers: Vec::new(),
            sit_after: None,
            use_after: None,
            ask_after: None,
            door_after: None,
            harbour,
            scratch_after: None,
            sleeper: sleeper::Sleeper::default(),
            offers: BTreeMap::new(),
            deeds: Vec::new(),
            holds: BTreeMap::new(),
            lifted: Vec::new(),
            tug: None,
            rattled: f64::MIN,
            mark: None,
            sent: Motion::default(),
            sent_at: 0.0,
            bite: None,
            reeling: None,
            breath: None,
            ended: f64::MIN,
            casting: f64::MIN,
            stood: (0, 0),
            alone: false,
            heading: None,
            resume: None,
            again: None,
            asked: f64::MIN,
            camera,
            ahead: (0.0, 0.0),
            followed: camera,
            lobby: Lobby::default(),
            log: HashMap::new(),
            tallies: [0; byname::TALLIES],
            listens: HashMap::new(),
            owned: HashSet::new(),
            coins: 0,
            fish_art: HashMap::new(),
            out: VecDeque::new(),
        }
    }

    pub fn next_out(&mut self) -> Option<OutMsg> {
        self.out.pop_front()
    }

    fn tell_server(&mut self, msg: ClientMsg) {
        self.out.push_back(OutMsg::Server(msg.encode()));
    }

    /// `fields` is the inside of a JSON object after the type.
    fn event(&mut self, kind: &str, fields: &str) {
        let comma = if fields.is_empty() { "" } else { "," };
        self.out.push_back(OutMsg::Event(format!("{{\"t\":\"{kind}\"{comma}{fields}}}")));
    }

    fn notice(&mut self, text: &str) {
        self.event("notice", &format!("\"text\":{}", json(text)));
    }

    fn sound(&mut self, name: &str) {
        self.event("sound", &format!("\"name\":\"{name}\""));
    }

    pub fn hello(&mut self, code: &str, name: &str) {
        self.tell_server(ClientMsg::Hello { version: VERSION, code: code.into(), name: name.into() });
    }

    pub fn say(&mut self, text: &str) {
        self.tell_server(ClientMsg::Chat(text.into()));
    }

    /// Tells others that the player writes a message, or stopped.
    pub fn writes(&mut self, on: bool) {
        self.tell_server(ClientMsg::Writes(on));
    }

    pub fn rename(&mut self, name: &str) {
        self.tell_server(ClientMsg::Rename(name.into()));
    }

    pub fn emote(&mut self, n: u8) {
        self.tell_server(ClientMsg::Emote(n));
    }

    pub fn buy(&mut self, slot: u8, row: u8) {
        self.tell_server(ClientMsg::Buy { slot, row });
    }

    pub fn set_look(&mut self, look: Look) {
        self.tell_server(ClientMsg::SetLook(look));
    }

    pub fn set_voice(&mut self, voice: Voice) {
        self.tell_server(ClientMsg::SetVoice(voice));
    }

    /// The bynames that come next by counting: row, how many it has, how many it
    /// needs.
    pub fn milestones(&self) -> Vec<(u8, u32, u32)> {
        byname::next_milestones(self.log.values(), &self.tallies)
    }

    /// Puts a byname under the name, or none.
    pub fn wear(&mut self, row: u8) {
        self.tell_server(ClientMsg::Wear(row));
    }

    pub fn set_says(&mut self, text: &str) {
        self.tell_server(ClientMsg::Says(text.into()));
    }

    pub fn show_fish(&mut self, species: Vec<u16>) {
        self.tell_server(ClientMsg::Show(species));
    }

    pub fn my_look(&self) -> Look {
        self.mine().map_or_else(Look::default, |a| a.player.look)
    }

    fn mine(&self) -> Option<&Actor> {
        self.actors.get(&self.me?)
    }

    fn mine_mut(&mut self) -> Option<&mut Actor> {
        self.actors.get_mut(&self.me?)
    }

    fn server_ms(&self) -> u64 {
        self.clock.0 + (self.now - self.clock.1).max(0.0) as u64
    }

    pub fn minute(&self) -> f32 {
        rules::minute_of_day(self.server_ms()) as f32
    }

    /// The parts of the day whose fish bite now: at the float of the player, if
    /// there is one, which may lie in the pool of the star whale.
    pub fn hours(&self) -> u8 {
        let float = self.mine().and_then(|a| a.player.bobber);
        let under = float.is_some_and(|(x, y)| self.scene.place.map.in_pool(self.server_ms(), x as i32, y as i32));
        rules::awake(self.time(), under)
    }

    fn time(&self) -> u8 {
        rules::time_mask(rules::minute_of_day(self.server_ms()))
    }

    /// What `Scene::surroundings` says about where the player is.
    pub fn surroundings(&self) -> [f32; 5] {
        let at = self.mine().map_or(self.scene.place.map.spawn, |a| (a.x as i32, a.y as i32));
        self.scene.surroundings(at, self.server_ms())
    }

    /// The chapter whose fish like the water around the float most, and the
    /// bit of its zone. `None` without a line in the water.
    pub fn waters(&self) -> Option<(u8, u8)> {
        let (x, y) = self.mine()?.player.bobber?;
        let (map, x, y) = (&self.scene.place.map, x as i32, y as i32);
        Some((map.home(x, y), map.tile_at(x, y).zone()?))
    }

    /// The connection was lost; the page will say hello again.
    pub fn disconnected(&mut self) {
        self.offers.clear();
        self.deeds.clear();
        self.holds.clear();
        self.lifted.clear();
        self.tug = None;
        self.heading = None;
        self.alone = false;
        self.casting = f64::MIN;
        if let Some(a) = self.mine() {
            let at = (a.player.motion.x, a.player.motion.y);
            self.resume = a.player.bobber.map(|bobber| (a.player.who, at, bobber));
        }
        self.me = None;
        self.sleeper = sleeper::Sleeper::default();
        self.passage = None;
        self.actors.clear();
        self.listens.clear();
        self.toys.clear();
        self.strays.clear();
        self.fleet.clear();
        self.answers.clear();
        self.bite = None;
        self.reeling = None;
        self.breath = None;
        self.stop_plans();
    }

    fn stop_plans(&mut self) {
        self.path.clear();
        self.cast_after = None;
        self.chase = None;
        self.sit_after = None;
        self.use_after = None;
        self.ask_after = None;
        self.door_after = None;
        self.harbour.stop();
        self.fleet.stop();
        self.scratch_after = None;
        self.end_scratch();
    }

    pub fn on_server(&mut self, frame: &[u8], now: f64) {
        self.now = now;
        self.breathe_out();
        let Some(msg) = ServerMsg::decode(frame) else { return };
        // What became of the fish stays a secret, and the rest goes on.
        let mine = |id: u32| Some(id) == self.me;
        let tells = match &msg {
            ServerMsg::Hooked { id, .. } | ServerMsg::Caught { id, .. } | ServerMsg::Earned { id, .. } | ServerMsg::Profile { id, .. } => mine(*id),
            ServerMsg::BiteOver { .. } | ServerMsg::Coins(_) | ServerMsg::Notice(_) | ServerMsg::Strays(_) => true,
            _ => false,
        };
        // In another place it would come too late.
        if matches!(msg, ServerMsg::Place { .. })
            && let Some((until, _)) = &mut self.breath
        {
            *until = now;
            self.breathe_out();
        }
        if let Some((_, held)) = self.breath.as_mut().filter(|_| tells) {
            return held.push(msg);
        }
        self.hear(msg);
    }

    fn hear(&mut self, msg: ServerMsg) {
        if let Some(msg) = self.hold_back(msg) {
            self.on_message(msg);
        }
    }

    /// Hears what came while the water was still, once that is over.
    fn breathe_out(&mut self) {
        if let Some((_, held)) = self.breath.take_if(|(until, _)| self.now >= *until) {
            held.into_iter().for_each(|msg| self.hear(msg));
        }
    }

    fn on_message(&mut self, msg: ServerMsg) {
        let now = self.now;
        match msg {
            ServerMsg::Welcome { id, code, server_ms, raining, coins, owned, log, bynames } => {
                self.disconnected();
                self.leave_lobby();
                self.who = None;
                self.me = Some(id);
                self.clock = (server_ms, now);
                self.raining = raining;
                self.coins = coins;
                self.owned = owned.iter().copied().collect();
                self.log = log.iter().map(|e| (e.species, *e)).collect();
                self.tallies = Default::default();
                let fields = format!(
                    "\"id\":{id},\"code\":{},\"coins\":{coins},\"raining\":{raining},\"owned\":{},\"log\":{},\"bynames\":{}",
                    json(&code),
                    list(&owned, |(slot, row)| format!("[{slot},{row}]")),
                    list(&log, |e| format!("[{},{},{},{}]", e.species, e.count, e.best_mm, e.shinies)),
                    list(&bynames, |it| format!("[{},{},{}]", it.row, it.ms, json(&it.friend))),
                );
                self.event("welcome", &fields);
            }
            ServerMsg::Refused(why) => self.event("refused", &format!("\"text\":{}", json(&why))),
            ServerMsg::Player(p) => self.on_player(p),
            ServerMsg::Left(id) => {
                self.actors.remove(&id);
                self.listens.remove(&id);
                self.deeds.retain(|d| d.a != id && d.b != id);
                self.event("left", &format!("\"id\":{id}"));
            }
            ServerMsg::Moved(moves) => {
                for (id, motion) in moves {
                    if Some(id) != self.me
                        && let Some(a) = self.actors.get_mut(&id)
                    {
                        a.player.motion = motion;
                    }
                }
            }
            ServerMsg::MoveBack(motion) => {
                self.path.clear();
                self.tug = None;
                self.sent = motion;
                // Set down somewhere else, with the line still out.
                if !keeps_line(self.stood, (motion.x, motion.y)) {
                    self.stood = (motion.x, motion.y);
                }
                if let Some(a) = self.mine_mut() {
                    a.player.motion = motion;
                    (a.x, a.y) = (motion.x as f32, motion.y as f32);
                }
            }
            ServerMsg::Bell => self.on_bell(),
            ServerMsg::Bobber { id, at } => {
                self.unhook(id, true);
                if let Some(a) = self.actors.get_mut(&id) {
                    a.player.bobber = at;
                    a.cast_at = now;
                }
                if Some(id) == self.me {
                    self.bite = None;
                    self.reeling = None;
                    self.alone = false;
                    self.casting = f64::MIN;
                    self.sound(if at.is_some() { "cast" } else { "pull" });
                    self.event("line", &format!("\"out\":{}", at.is_some()));
                }
            }
            ServerMsg::Bite { seed, rarity, shadow, stray } => {
                let rarity = rarity.min(4);
                self.bite = Some(Bite { seed, rarity, tired: stray.map(|s| s.1) });
                if let Some(me) = self.me {
                    self.hook(me, rarity, shadow);
                }
                self.sound(if rarity >= fish::Rarity::Rare as u8 { "rarebite" } else { "bite" });
                let whose = stray.and_then(|(who, _)| self.strays.iter().find(|s| s.0.who == who));
                let whose = whose.map_or(String::new(), |(s, _)| format!(",\"whose\":{},\"name\":{}", s.who, json(&s.name)));
                self.event("bite", &format!("\"rarity\":{rarity}{whose}"));
            }
            ServerMsg::Hooked { id, fish: Some((rarity, shadow)) } => {
                let rarity = rarity.min(4);
                if Some(id) != self.me {
                    return self.hook(id, rarity, shadow);
                }
                // The bite itself was told already.
                let Some(r) = self.reeling.as_mut().filter(|r| r.still.is_some()) else { return };
                r.reel.pulls_again(rarity);
                r.still = None;
                // Counted from the tap, as the server does, however long the news
                // were on their way.
                r.swing_from = r.last.map_or(now, |(_, at)| at + CALM_MS as f64) + DIVE_MS as f64;
                self.hook(id, rarity, shadow);
                self.sound(if rarity >= fish::Rarity::Rare as u8 { "deepdive" } else { "dive" });
                self.event("pulls", &format!("\"rarity\":{rarity}"));
            }
            ServerMsg::Strays(strays) => self.on_strays(strays),
            ServerMsg::Sleeper(nap) => self.on_nap(nap),
            ServerMsg::Home { who, by, size_mm, shiny, entry: e } => {
                self.log.insert(e.species, e);
                let fields = format!(
                    "\"who\":{who},\"by\":{},\"species\":{},\"size\":{size_mm},\"shiny\":{shiny},\"first\":{},\"entry\":[{},{},{},{}]",
                    json(&by), e.species, e.count == 1, e.species, e.count, e.best_mm, e.shinies,
                );
                self.event("home", &fields);
                self.tell_server(ClientMsg::Heard);
            }
            ServerMsg::Hooked { id, fish: None } => {
                if Some(id) != self.me {
                    self.unhook(id, true);
                }
            }
            ServerMsg::BiteOver { alone } => {
                if let Some(me) = self.me {
                    self.unhook(me, true);
                }
                if self.bite.take().is_some() | self.reeling.take().is_some() {
                    self.ended = now;
                }
                self.alone = alone;
                self.event("biteover", &format!("\"alone\":{alone}"));
            }
            ServerMsg::Caught { id, species, size_mm, shiny } => {
                self.on_caught(id, species, size_mm, shiny);
            }
            ServerMsg::Coins(n) => {
                self.coins = n;
                self.event("coins", &format!("\"n\":{n}"));
            }
            ServerMsg::Owned { slot, row } => {
                self.owned.insert((slot, row));
                self.event("owned", &format!("\"slot\":{slot},\"row\":{row}"));
            }
            ServerMsg::Chat { id, text } => {
                self.event("chat", &format!("\"id\":{id},\"text\":{}", json(&text)));
            }
            ServerMsg::Listens { id, to } => {
                let before = self.listens_to(id);
                if to == 0 { self.listens.remove(&id) } else { self.listens.insert(id, to) };
                if (before == 0) != (to == 0)
                    && let Some(a) = self.actors.get_mut(&id)
                {
                    a.art.clear();
                }
            }
            ServerMsg::Room(room) => self.tell_room(room),
            ServerMsg::Tally { row, count } => {
                if let Some(mine) = self.tallies.get_mut(row as usize) {
                    *mine = count;
                }
            }
            ServerMsg::Writes { id, on } => {
                self.event("writes", &format!("\"id\":{id},\"on\":{on}"));
            }
            ServerMsg::Emote { id, emote } => {
                if let Some(a) = self.actors.get_mut(&id) {
                    a.emote = Some((emote, now + EMOTE_MS));
                }
            }
            ServerMsg::Weather { raining } => {
                self.raining = raining;
                self.event("weather", &format!("\"raining\":{raining}"));
            }
            ServerMsg::Notice(text) => self.notice(&text),
            ServerMsg::NoticeOf { who, text } => self.event("notice", &format!("\"who\":{who},\"text\":{}", json(&text))),
            ServerMsg::Offer { from, to, deed } => {
                self.offers.insert((from, to), deed);
                self.event("offer", &format!("\"from\":{from},\"to\":{to},\"deed\":{deed}"));
            }
            ServerMsg::OfferOver { from, to } => {
                self.offers.remove(&(from, to));
                if Some(from) == self.me {
                    // If it was accepted, the next message says so.
                    self.asked = now;
                }
                self.event("offerover", &format!("\"from\":{from},\"to\":{to}"));
            }
            ServerMsg::Together { a, b, deed, at } => self.on_together(a, b, deed, at),
            ServerMsg::Earned { id, what } => {
                let last = self.actors.get(&id).and_then(|a| a.player.profile.smell);
                let text = byname::text(what.row, last);
                let fields = format!(
                    "\"id\":{id},\"row\":{},\"ms\":{},\"friend\":{},\"text\":{}",
                    what.row, what.ms, json(&what.friend), json(&text),
                );
                self.event("earned", &fields);
            }
            ServerMsg::Profile { id, profile } => {
                self.event("profile", &format!("\"id\":{id},{}", about(&profile)));
                if let Some(a) = self.actors.get_mut(&id) {
                    a.player.profile = profile;
                }
            }
            ServerMsg::Place { owner, name, title, build, isle } => self.enter(owner, name, title, build, &isle),
            ServerMsg::Built { by, edit } => self.on_built(by, edit),
            ServerMsg::NotBuilt(why) => self.on_not_built(&why),
            ServerMsg::MayBuild(may) => self.on_may_build(may),
            ServerMsg::Stock(rows) => self.on_stock(rows),
            ServerMsg::Invited { who, name, title } => {
                self.event("invited", &format!("\"who\":{who},\"name\":{},\"title\":{}", json(&name), json(&title)));
            }
            ServerMsg::Isles { title, open, link, friends, hosts } => {
                self.on_isles(&title, open, &link, &friends, &hosts);
            }
            ServerMsg::Held { id, by, kind, new } => {
                let since = (!new).then_some(now - 60_000.0);
                self.holds.insert(id, Held { by, kind, since });
                if new && Some(id) == self.me && kind == CAGE {
                    self.stop_plans();
                }
                self.event("holds", &format!("\"id\":{id},\"by\":{by},\"kind\":{kind},\"fresh\":{new}"));
            }
            ServerMsg::Freed { id, slipped } => self.on_freed(id, slipped),
            ServerMsg::Pulled(motion) => {
                if self.tug.is_none() {
                    self.stop_plans();
                }
                self.tug = Some(now);
                // The line goes out again when the walk is over.
                self.again = self.mine().and_then(|a| a.player.bobber).or(self.again);
                self.asked = now;
                self.sent = motion;
                if let Some(a) = self.mine_mut() {
                    a.player.motion = motion;
                }
            }
            ServerMsg::Boats(boats) => self.on_boats(boats),
            ServerMsg::Ashore { id, at } => self.on_ashore(id, at),
            ServerMsg::RowBack(boat) => self.on_row_back(boat),
            ServerMsg::Toy(placed) => self.on_toy(placed),
            ServerMsg::ToyGone(owner) => {
                self.toys.remove(&owner);
                self.event("toygone", &format!("\"owner\":{owner}"));
            }
        }
    }

    fn on_player(&mut self, p: Player) {
        let me = Some(p.id) == self.me;
        let (id, new) = (p.id, !self.actors.contains_key(&p.id));
        let fields = format!(
            "\"id\":{},\"who\":{},\"name\":{},\"me\":{me},\"voice\":{},{}",
            p.id,
            p.who,
            json(&p.name),
            list(p.voice.to_bytes(), |n| n.to_string()),
            about(&p.profile),
        );
        if let Some(a) = self.actors.get_mut(&p.id) {
            if a.player.look != p.look {
                a.art.clear();
            }
            a.player.name = p.name;
            a.player.look = p.look;
            a.player.voice = p.voice;
            a.player.profile = p.profile;
        } else {
            if me {
                self.who = Some(p.who);
                // A step from the last place may still be on its way, so the spot
                // is told once more after a trip.
                let arrived = std::mem::take(&mut self.arrived);
                self.sent = Motion { x: p.motion.x ^ arrived as u16, ..p.motion };
                let (x, y) = (p.motion.x as f32, p.motion.y as f32 - EYES);
                // After a short loss of the connection the picture stays.
                let far = (self.camera.0 - x).hypot(self.camera.1 - y) > 60.0 && !self.building.is_on();
                // From the start screen it glides over.
                if arrived || (far && !self.from_lobby()) {
                    self.look_at(x, y);
                }
            }
            let (x, y) = (p.motion.x as f32, p.motion.y as f32);
            // Whoever is already fishing threw the line out long ago.
            let cast_at = self.now - 60_000.0;
            let dir = p.motion.dir;
            let actor = Actor { x, y, speed: 0.0, dir, art: HashMap::new(), emote: None, prize: None, cast_at, talks: 0.0, hook: None, fled: None, player: p };
            let (id, who, at) = (actor.player.id, actor.player.who, (actor.player.motion.x, actor.player.motion.y));
            self.actors.insert(id, actor);
            // The line goes out again where it was before the connection broke.
            if let Some((_, _, (x, y))) = self.resume.take_if(|_| me).filter(|old| (old.0, old.1) == (who, at)) {
                self.cast((x as i32, y as i32));
            }
        }
        self.event("player", &fields);
        if new && !me {
            self.newcomer(id);
        }
    }

    /// Something is on the line of a pup, or takes it from another fish.
    fn hook(&mut self, id: u32, rarity: u8, shadow: u8) {
        let (since, time) = (self.now, self.time());
        // A longer one drives the other away.
        let before = self.actors.get(&id).and_then(|a| a.hook.as_ref()).map(|h| h.shadow);
        self.unhook(id, before.is_some_and(|before| before < shadow));
        if let Some(a) = self.actors.get_mut(&id) {
            a.hook = Some(Hook { rarity, shadow, since, pulled: before.is_some(), hits: 0, time });
        }
    }

    /// Nothing is on the line any more. `flees` if the fish is seen swimming off.
    fn unhook(&mut self, id: u32, flees: bool) {
        let since = self.now;
        let Some(a) = self.actors.get_mut(&id) else { return };
        let Some(hook) = a.hook.take() else { return };
        if let Some((x, y)) = a.player.bobber.filter(|_| flees) {
            let (dx, dy) = (x as f32 - a.x, y as f32 - a.y);
            let far = dx.hypot(dy).max(1.0);
            let from = self.scene.tug((a.x as i32, a.y as i32), (x as i32, y as i32), &hook.view(since));
            // With a float in its lip it is drawn there, and not twice.
            let stray = self.strays.iter().find(|(s, _)| s.held == Some(id));
            if let Some((s, _)) = stray {
                let (fx, fy) = beside(from.float, s, hook.view(since).age);
                self.slips.insert(s.who, ((fx - s.run.at.0 as f32, fy - s.run.at.1 as f32), since));
            }
            let shadow = if stray.is_some() { 0 } else { hook.shadow };
            a.fled = Some(Fled { shadow, since, from, away: (dx / far, dy / far) });
        }
    }

    fn on_strays(&mut self, strays: Vec<Stray>) {
        let gone: Vec<_> = self.strays.iter().filter_map(|(s, _)| Some((s.who, s.held?))).collect();
        for (who, id) in gone {
            if strays.iter().all(|s| s.who != who || s.held.is_none()) {
                self.unhook(id, true);
            }
        }
        let before = std::mem::take(&mut self.strays);
        self.strays = strays.into_iter().map(|s| (Way::new(s.run, s.who), s)).map(|(way, s)| (s, way)).collect();
        let now = self.server_ms();
        for (s, _) in self.strays.clone().iter().filter(|(s, _)| s.run.dash && now < s.run.since + 1_500) {
            let old = before.iter().find(|(old, _)| old.who == s.who);
            if old.is_some_and(|(old, _)| old.run == s.run) {
                continue;
            }
            // The fish that somebody fought with swims on with the float, and is not
            // seen twice.
            let id = self.actors.iter().find(|(_, a)| a.player.who == s.who).map(|(id, _)| *id);
            if let Some(id) = id.filter(|_| old.is_none_or(|(old, _)| old.held.is_none())) {
                self.unhook(id, true);
                if let Some(fled) = self.actors.get_mut(&id).and_then(|a| a.fled.as_mut()) {
                    fled.shadow = 0;
                }
            }
            if self.far_from(s.run.at.0 as f32, s.run.at.1 as f32) < 300.0 {
                self.sound("breaks");
            }
        }
        let who = self.mine().map(|a| a.player.who);
        let out = self.strays.iter().any(|(s, _)| Some(s.who) == who);
        self.event("float", &format!("\"out\":{out}"));
    }

    /// What is seen of a fish that swims around.
    fn stray_view(&self, (s, way): &(Stray, Way), now: u64) -> StrayView {
        let spot = way.at(now);
        let mut view = StrayView {
            at: (spot.x, spot.y),
            heading: spot.heading,
            swims: spot.swims && s.held.is_none(),
            color: s.color,
            rarity: s.rarity,
            shadow: s.shadow,
            wake: Vec::new(),
        };
        if let Some(id) = s.held {
            view.at = (s.run.at.0 as f32, s.run.at.1 as f32);
            // Once it bites it is drawn on the line, with the float beside the other.
            let Some(a) = self.actors.get(&id) else { return view };
            if let (Some(hook), Some((x, y))) = (&a.hook, a.player.bobber) {
                let tug = self.scene.tug((a.x as i32, a.y as i32), (x as i32, y as i32), &hook.view(self.now));
                view.at = beside(tug.float, s, hook.view(self.now).age);
                view.shadow = 0;
                return view;
            }
        }
        if let Some(((dx, dy), since)) = self.slips.get(&s.who) {
            let left = 1.0 - smooth(((self.now - since) as f32 / SLIPS_MS).min(1.0));
            view.at = (view.at.0 + dx * left, view.at.1 + dy * left);
        }
        if s.held.is_some() {
            return view;
        }
        // After a dash the wake shows for a while where it went.
        let run = s.run;
        if run.dash && now < run.since + DASH_MS + WAKE_MS {
            let from = run.since.max(now.saturating_sub(WAKE_MS));
            for t in (from..now.min(run.since + DASH_MS)).step_by(35) {
                let p = way.at(t);
                view.wake.push((p.x, p.y, p.heading, (now - t) as f32 / WAKE_MS as f32));
            }
        } else {
            // What it left while it rested is no wake.
            let ago = (now.saturating_sub(7_000).max(run.since)..now).step_by(500).map(|t| (t, way.at(t)));
            for (t, p) in ago.filter(|(_, p)| p.swims) {
                view.wake.push((p.x, p.y, p.heading, 0.35 + (now - t) as f32 / 7_000.0 * 0.65));
            }
        }
        view
    }

    /// The float that swims around here, if nobody has it on the line.
    fn stray_at(&self, (x, y): (i32, i32)) -> Option<u32> {
        if !self.scene.place.map.tile_at(x, y).is_water() {
            return None;
        }
        let now = self.server_ms();
        let near = |(s, way): &&(Stray, Way)| {
            let spot = way.at(now);
            let fish = (spot.x + spot.heading.0 * (s.shadow + 5) as f32, spot.y + spot.heading.1 * (s.shadow + 5) as f32);
            let close = |p: (f32, f32), far: f32| (p.0 - x as f32).hypot(p.1 - y as f32) < far;
            s.held.is_none() && (close((spot.x, spot.y), 13.0) || close(fish, s.shadow as f32 + 3.0))
        };
        self.strays.iter().find(near).map(|(s, _)| s.who)
    }

    /// Where to cast for a float, seen from a place where a pup stands: right
    /// beside it, `later` from now.
    fn beside_stray(&self, who: u32, from: (i32, i32), later: u64) -> Option<(i32, i32)> {
        let (_, way) = self.strays.iter().find(|(s, _)| s.who == who)?;
        let spot = way.at(self.server_ms() + later);
        let (dx, dy) = (from.0 as f32 - spot.x, from.1 as f32 - spot.y);
        let far = dx.hypot(dy).max(1.0);
        Some(((spot.x + dx / far * 9.0) as i32, (spot.y + dy / far * 9.0) as i32))
    }

    fn cast_for_stray(&mut self, from: (i32, i32), who: u32, clicked: (i32, i32)) {
        let Some(to) = self.beside_stray(who, from, 0) else { return };
        // What the line reaches does not make the pup walk.
        for to in [to, clicked] {
            if self.scene.place.map.cast_zone(from, to).is_some() {
                return self.cast(to);
            }
        }
        // It swims on while the pup walks.
        let walk = ((to.0 - from.0) as f32).hypot((to.1 - from.1) as f32) * 1.3 / WALK_SPEED as f32 * 1000.0;
        let Some(to) = self.beside_stray(who, from, walk as u64) else { return };
        self.walk_to(from, |p| {
            let (dx, dy) = (p.0 - to.0, p.1 - to.1);
            dx * dx + dy * dy < (CAST_RANGE - 20).pow(2)
        });
        if self.path.is_empty() {
            return self.notice("The line does not reach that far from any shore.");
        }
        self.cast_after = Some(to);
        self.chase = Some(who);
        self.straighten(from);
    }

    fn on_caught(&mut self, id: u32, species: u16, size_mm: u16, shiny: bool) {
        let now = self.now;
        let rarity = fish::get(species).map_or(fish::Rarity::Common, |s| s.rarity);
        let secret = Some(id) == self.me && rarity >= fish::Rarity::Epic;
        let (time, since) = self.actors.get(&id).and_then(|a| a.hook.as_ref()).map(|h| (h.time, h.since)).unzip();
        self.unhook(id, false);
        self.whale_answers(id, rarity as u8, now - since.unwrap_or(now));
        if let Some(a) = self.actors.get_mut(&id) {
            a.prize = Some((species, if secret { now + SECRET_MS } else { now }));
            a.cast_at = now + RECAST_MS;
            a.player.profile.smell = Some(species);
        }
        let smells = json(&byname::text(byname::SMELLS, Some(species)));
        let mut fields =
            format!("\"id\":{id},\"species\":{species},\"size\":{size_mm},\"shiny\":{shiny},\"smells\":{smells}");
        if Some(id) == self.me {
            // A fish of the other half of the day, which the whale has woken.
            let time = time.unwrap_or(self.time());
            let times = fish::get(species).map_or(0, |s| s.times);
            let other = times & rules::awake(time, true);
            if times & time == 0 && other != 0 {
                let _ = write!(fields, ",\"hour\":{}", other.ilog2());
            }
            self.bite = None;
            self.reeling = None;
            self.ended = now;
            let empty = LogEntry { species, count: 0, best_mm: 0, shinies: 0 };
            let e = self.log.entry(species).or_insert(empty);
            let (first, record) = (e.count == 0, e.count > 0 && size_mm > e.best_mm);
            e.count += 1;
            e.best_mm = e.best_mm.max(size_mm);
            e.shinies += shiny as u16;
            let _ = write!(
                fields,
                ",\"first\":{first},\"record\":{record},\"entry\":[{species},{},{},{}],\"coins\":{}",
                e.count,
                e.best_mm,
                e.shinies,
                rules::reward(&rules::Catch { species, size_mm, shiny }, first),
            );
            self.sound(match rarity {
                fish::Rarity::Legendary => "legendary",
                fish::Rarity::Epic => "epic",
                fish::Rarity::Rare => "rare",
                _ if shiny => "rare",
                _ => "catch",
            });
        }
        self.event("caught", &fields);
    }

    /// Somebody has landed a fish after a fight of so many milliseconds. In the
    /// pool of the star whale it answers with a call, and a few stars fall to the
    /// float.
    fn whale_answers(&mut self, id: u32, rarity: u8, fight: f64) {
        let now = self.server_ms();
        let Some((x, y)) = self.actors.get(&id).and_then(|a| a.player.bobber) else { return };
        let to = (x as i32, y as i32);
        let bit = now.saturating_sub((fight as u64).max(FIGHT_MS));
        let map = &self.scene.place.map;
        if map.whale(now).is_none() || ![now, bit].iter().any(|t| map.in_pool(*t, to.0, to.1)) {
            return;
        }
        let secret = Some(id) == self.me && rarity >= fish::Rarity::Epic as u8;
        let late = if secret { ANSWERS_LATE_MS } else { ANSWERS_MS };
        self.answers.retain(|(_, since)| self.now < since + ANSWER_MS);
        self.answers.push((AnswerView { to, rarity, age: 0.0 }, self.now + late));
        let [_, _, near, _, side] = self.surroundings();
        self.event("whale", &format!("\"rarity\":{rarity},\"late\":{},\"near\":{near:.2},\"side\":{side:.2}", late / 1000.0));
    }

    // --- input -------------------------------------------------------------

    pub fn set_keys(&mut self, keys: u8) {
        self.keys = keys;
        // While building they move the view.
        if keys != 0 && !self.building.is_on() {
            self.stop_plans();
            self.again = None;
            // Walking on is always possible.
            let me = self.me;
            self.deeds.retain(|d| Some(d.a) != me && Some(d.b) != me);
        }
    }

    /// The page is hidden and will not draw: nobody should see the pup
    /// walking on the spot until it is shown again.
    pub fn stop(&mut self) {
        self.keys = 0;
        self.heading = None;
        self.stop_plans();
        self.build_cancel();
        if let Some(a) = self.mine_mut()
            && a.player.motion.pose == Pose::Walk
        {
            a.player.motion.pose = Pose::Stand;
            self.send_motion();
        }
    }

    /// Walks towards a point of the screen for as long as it is held there.
    pub fn steer(&mut self, to: Option<(f32, f32)>) {
        if to.is_some() && (self.bite.is_some() || self.reeling.is_some() || self.building.is_on()) {
            return;
        }
        if to.is_some() && self.heading.is_none() {
            self.set_keys(self.keys);
            self.stop_plans();
            self.again = None;
            let me = self.me;
            self.deeds.retain(|d| Some(d.a) != me && Some(d.b) != me);
        }
        self.heading = to;
    }

    /// Space or a tap on the button: reel if something bites, else cast.
    pub fn act(&mut self) {
        if self.passage.is_some() {
            return;
        }
        if let Some(r) = &mut self.reeling {
            // Still water, or the float is under.
            if r.still.is_some() || self.now < r.swing_from {
                return;
            }
            let t_ms = (self.now - r.swing_from) as u32;
            // Compare exactly what the server will see.
            let t_ms = t_ms.min(u16::MAX as u32);
            let at = r.reel.swing().marker(t_ms);
            let (tap, step) = r.reel.tap(t_ms);
            r.swing_from = self.now;
            r.last = Some((tap, self.now));
            match step {
                Step::On => {}
                Step::Done(_) => {
                    r.still = Some(at);
                    // Nothing is rarer than a legendary one.
                    if !r.reel.pulled && r.reel.rarity < 4 {
                        self.breath = Some((self.now + CALM_MS as f64, Vec::new()));
                    }
                }
                Step::Lost => {
                    self.reeling = None;
                    self.ended = self.now;
                }
            }
            if tap != Tap::Miss
                && let Some(hook) = self.me.and_then(|id| self.actors.get_mut(&id)).and_then(|a| a.hook.as_mut())
            {
                hook.hits += 1;
            }
            self.tell_server(ClientMsg::Tap { t_ms: t_ms as u16 });
            self.sound(match tap {
                Tap::Gold => "gold",
                Tap::Green => "hit",
                Tap::Miss => "miss",
            });
        } else if let Some(Bite { seed, rarity, tired }) = self.bite.take() {
            let reel = tired.map_or_else(|| Reel::new(seed, rarity), |tired| Reel::again(seed, rarity, tired));
            self.reeling = Some(Reeling { reel, swing_from: self.now, last: None, still: None });
            self.tell_server(ClientMsg::StartReel);
            self.sound("reel");
            self.alone = false;
            self.event("reel", "");
        } else if self.mine().is_some_and(|a| a.player.bobber.is_none()) {
            if !self.throw_stick() && !self.go_in() {
                self.cast_ahead();
            }
        } else if self.alone {
            // Fishing along again.
            self.alone = false;
            self.tell_server(ClientMsg::StartReel);
            self.sound("press");
        }
    }

    /// Whether a click may still have been meant for the bite before it.
    fn too_soon(&self) -> bool {
        self.now - self.ended < AFTER_BITE_MS
    }

    pub fn pull_in(&mut self) {
        if self.too_soon() || self.passage.is_some() {
            return;
        }
        self.again = None;
        if self.mine().is_some_and(|a| a.player.bobber.is_some()) {
            self.tell_server(ClientMsg::PullIn);
        }
    }

    pub fn toggle_sit(&mut self) {
        if self.passage.is_some() || self.in_boat() {
            return;
        }
        self.stop_plans();
        if let Some(a) = self.mine_mut() {
            let m = &mut a.player.motion;
            m.pose = if m.pose == Pose::Sit { Pose::Stand } else { Pose::Sit };
        }
    }

    /// Casts towards where the pup looks, or to any water nearby. Without any
    /// it goes to the shore first.
    fn cast_ahead(&mut self) {
        let Some(a) = self.mine() else { return };
        let from = (a.x as i32, a.y as i32);
        if let Some(to) = self.water_near(from, a.player.motion.dir) {
            return self.cast(to);
        }
        if self.playing() {
            return self.notice("There is no water here. Stand up from the board first.");
        }
        if self.in_boat() {
            return self.notice("There is no free water around the boat.");
        }
        if self.building.is_on() {
            return self.notice("There is no water here. Finish building to walk to the shore.");
        }
        self.stop_plans();
        let map = &self.scene.place.map;
        let shore = |p: (i32, i32)| {
            [(0, -48), (48, 0), (-48, 0), (0, 48)].iter().any(|d| map.cast_zone(p, (p.0 + d.0, p.1 + d.1)).is_some())
        };
        let mut path = std::mem::take(&mut self.path);
        self.find_way(from, shore, &mut path);
        self.path = path;
        let Some(&end) = self.path.first() else {
            return self.notice("There is no water to be seen from here.");
        };
        self.cast_after = self.water_near(end, Dir::Up);
        self.straighten(from);
        self.mark = Some((end, self.now));
    }

    /// A good place for the bobber: straight ahead, or as little to one side
    /// as possible.
    fn water_near(&self, from: (i32, i32), dir: Dir) -> Option<(i32, i32)> {
        let looking: f32 = match dir {
            Dir::Right => 0.0,
            Dir::Down => 90.0,
            Dir::Left => 180.0,
            Dir::Up => 270.0,
        };
        // Straight ahead first, then further and further to both sides.
        let turns = (0..=16).map(|n| if n % 2 == 0 { n / 2 } else { -(n + 1) / 2 } as f32 * 22.5);
        turns
            .map(|turn| (looking + turn).to_radians())
            .flat_map(|angle| {
                [64.0, 76.0, 52.0, 40.0, 28.0].map(|far| {
                    (from.0 + (angle.cos() * far) as i32, from.1 + (angle.sin() * far) as i32)
                })
            })
            .find(|&to| self.scene.place.map.cast_zone(from, to).is_some())
    }

    fn cast(&mut self, to: (i32, i32)) {
        if self.now - self.casting < CAST_WAITS_MS {
            return;
        }
        self.casting = self.now;
        self.again = None;
        self.hold_water();
        let Some(a) = self.mine_mut() else { return };
        let (dx, dy) = (to.0 as f32 - a.x, to.1 as f32 - a.y);
        a.player.motion.dir = facing(dx, dy);
        a.player.motion.pose = Pose::Sit;
        self.stood = (a.player.motion.x, a.player.motion.y);
        self.send_motion();
        self.tell_server(ClientMsg::Cast { x: to.0 as u16, y: to.1 as u16 });
    }

    /// A click on the world, in screen pixels of the game.
    pub fn click(&mut self, sx: f32, sy: f32) {
        if self.reeling.is_some() {
            return self.act();
        }
        if self.building.is_on() || self.passage.is_some() {
            return;
        }
        let Some(a) = self.mine() else { return };
        let from = (a.x as i32, a.y as i32);
        let to = self.world_at((sx, sy));
        if self.bite.is_some() {
            // On land it means: enough of this, go there.
            let at_pup = (to.0 - from.0).abs() < 14 && (-40..6).contains(&(to.1 - from.1));
            if at_pup || self.scene.place.map.tile_at(to.0, to.1).is_water() {
                return self.act();
            }
            if let Some(id) = self.pup_at(to) {
                return self.event("pup", &format!("\"id\":{id}"));
            }
        }
        if self.too_soon() || self.scratches_on(to) || self.throws_at(to) {
            return;
        }
        self.stop_plans();
        if let Some(id) = self.pup_at(to) {
            return self.event("pup", &format!("\"id\":{id}"));
        }
        self.again = None;
        if self.in_boat() {
            return self.click_afloat(from, to);
        }
        if self.click_boats(from, to) {
            return;
        }
        if let Some(owner) = self.toy_at(to) {
            if self.sings_at(owner, to) {
                return;
            }
            return self.use_toy(owner);
        }
        if let Some((way, to)) = self.in_room_at(to) {
            return self.go_in_room(from, way, to);
        }
        if let Some(door) = self.door_at(to) {
            return self.go_to_door(from, door);
        }
        if let Some(ear) = self.ear_at(to) {
            return self.go_to_ear(from, ear);
        }
        if let Some(who) = self.stray_at(to) {
            return self.cast_for_stray(from, who, to);
        }
        if self.scene.place.map.cast_zone(from, to).is_some() {
            self.cast(to);
        } else if self.scene.place.map.tile_at(to.0, to.1).is_water() {
            // Too far: walk to the closest place that can reach it.
            self.walk_to(from, |p| {
                let (dx, dy) = (p.0 - to.0, p.1 - to.1);
                dx * dx + dy * dy < (CAST_RANGE - 12).pow(2)
            });
            if self.path.is_empty() {
                self.notice("The line does not reach that far from any shore.");
            } else {
                self.cast_after = Some(to);
            }
        } else {
            let seat = self.free_seat(to);
            let to = seat.map_or(to, |s| s.0);
            let Some(to) = self.standing_near(to) else { return };
            if self.walk_right_to(from, to) {
                self.mark = Some((to, self.now));
                self.sit_after = seat;
            } else if self.clear_way(from, to) {
                // So close that no square lies between.
                self.path.push(to);
                self.mark = Some((to, self.now));
            }
        }
        self.straighten(from);
    }

    /// Whether a pup can walk from `a` straight to `b`, with a pixel to spare.
    fn clear_way(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        if self.in_boat() {
            return self.clear_water(a, b);
        }
        let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        (1..=steps).all(|n| {
            let (x, y) = (a.0 + (b.0 - a.0) * n / steps, a.1 + (b.1 - a.1) * n / steps);
            [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().all(|d| self.scene.place.map.walkable(x + d.0, y + d.1))
        })
    }

    /// Leaves out every point of the path that can be passed in a straight
    /// line, so that pups do not walk along the grid.
    fn straighten(&mut self, from: (i32, i32)) {
        if self.path.first().is_some_and(|&end| self.clear_way(from, end)) {
            return self.path.truncate(1);
        }
        let mut straight = Vec::new();
        let (mut at, mut left) = (from, self.path.len());
        while left > 0 {
            // The path is stored backwards; its end is the next point.
            let nearest = left - 1;
            let next = (left.saturating_sub(16)..nearest).find(|&n| self.clear_way(at, self.path[n])).unwrap_or(nearest);
            at = self.path[next];
            straight.push(at);
            left = next;
        }
        straight.reverse();
        self.path = straight;
    }

    /// What a click at a point of the screen would do: 0 nothing, 1 walk,
    /// 2 cast, 3 sit down, 4 use a toy or a door, 5 meet a pup, 6 scratch the
    /// sleeper. While building it is 4 over a thing that the hand can pick,
    /// else 0.
    pub fn pointing(&mut self, sx: f32, sy: f32) -> u32 {
        let to = self.world_at((sx, sy));
        if self.mine().is_none() {
            0
        } else if self.building.is_on() {
            if self.can_pick(to) { 4 } else { 0 }
        } else if self.pup_at(to).is_some() {
            5
        } else if let Some(what) = self.pointing_boats(to) {
            what
        } else if let Some(owner) = self.toy_at(to) {
            // The page asks before a walk ends a game.
            if self.playing() && self.walks_to_toy(owner) { 1 } else { 4 }
        } else if let Some((way, _)) = self.in_room_at(to) {
            if way == Behind::Trader { 5 } else { 4 }
        } else if self.door_at(to).is_some() {
            if self.playing() { 1 } else { 4 }
        } else if self.ear_at(to).is_some() && !(self.caged() && self.sleeper_far()) {
            if self.playing() { 1 } else { 6 }
        } else if self.free_seat(to).is_some() {
            3
        } else if self.scene.place.map.tile_at(to.0, to.1).is_water() {
            let far = self.mine().is_some_and(|a| self.scene.place.map.cast_zone((a.x as i32, a.y as i32), to).is_none());
            if self.caged() && far { 0 } else if self.playing() && far { 1 } else { 2 }
        } else {
            (!self.caged() && self.scene.place.map.walkable(to.0, to.1)) as u32
        }
    }

    /// Finds the shortest way to the first place where `done` holds.
    fn walk_to(&mut self, from: (i32, i32), done: impl Fn((i32, i32)) -> bool) {
        if self.caged() {
            return self.rattle();
        }
        if self.in_boat() {
            return self.find_water_way(done);
        }
        let mut path = std::mem::take(&mut self.path);
        self.find_way(from, done, &mut path);
        self.path = path;
    }

    /// Writes the way backwards: its end is the next point.
    fn find_way(&self, from: (i32, i32), done: impl Fn((i32, i32)) -> bool, path: &mut Vec<(i32, i32)>) {
        let (gw, gh) = self.scene.place.grid();
        let middle = |i: i32| (i % gw * GRID + GRID / 2, i / gw * GRID + GRID / 2);
        let start = from.1 / GRID * gw + from.0 / GRID;
        let mut came = vec![-1; (gw * gh) as usize];
        came[start as usize] = start;
        let mut queue = VecDeque::from([start]);
        // At the edge of a dock or beside a rock a pup can stand in a square
        // that has no way out by itself. Then it first goes to one nearby.
        let mut nearby = true;
        path.clear();
        loop {
            let Some(i) = queue.pop_front() else {
                if !std::mem::take(&mut nearby) {
                    return;
                }
                queue.extend(self.squares_around(from).into_iter().map(|(x, y)| y * gw + x));
                queue.retain(|&i| came[i as usize] < 0);
                queue.iter().for_each(|&i| came[i as usize] = i);
                continue;
            };
            if i != start && done(middle(i)) {
                let mut at = i;
                while at != start {
                    path.push(middle(at));
                    let before = came[at as usize];
                    if before == at {
                        break;
                    }
                    at = before;
                }
                return;
            }
            let (x, y) = (i % gw, i / gw);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !(0..gw).contains(&nx) || !(0..gh).contains(&ny) {
                    continue;
                }
                let free = |x: i32, y: i32| self.scene.place.ways[(y * gw + x) as usize].0;
                let down = |x: i32, y: i32| self.scene.place.ways[(y * gw + x) as usize].1;
                let through = dy == 0 || (down(x, y.min(ny)) && down(nx, y.min(ny)));
                let next = ny * gw + nx;
                // Diagonal steps must not cut a corner.
                if came[next as usize] < 0 && through && free(nx, ny) && free(x, ny) && free(nx, y) {
                    came[next as usize] = i;
                    queue.push_back(next);
                }
            }
        }
    }

    // --- together ------------------------------------------------------------

    /// The pup at a point of the world, unless it is the player's own.
    fn pup_at(&self, (x, y): (i32, i32)) -> Option<u32> {
        let hit = |a: &Actor| (x as f32 - a.x).abs() < 11.0 && (-30.0..3.0).contains(&(y as f32 - a.y));
        let others = self.actors.iter().filter(|(id, a)| Some(**id) != self.me && hit(a));
        others.max_by_key(|(_, a)| a.y as i32).map(|(id, _)| *id)
    }

    /// The nearest pup that can be asked for something without a walk.
    pub fn neighbour(&self) -> Option<u32> {
        let me = self.mine()?;
        let from = (me.x as i32, me.y as i32);
        let others = self.actors.iter().filter(|(id, a)| Some(**id) != self.me && in_reach(from, (a.x as i32, a.y as i32)));
        others.min_by_key(|(_, a)| (a.x - me.x).hypot(a.y - me.y) as i32).map(|(id, _)| *id)
    }

    /// Asks a pup for something, after walking up to it if it is far away.
    pub fn ask(&mut self, id: u32, deed: u8) {
        self.stop_plans();
        let (Some(me), Some(other)) = (self.mine(), self.actors.get(&id)) else { return };
        if deed as usize >= DEEDS.len() || Some(id) == self.me {
            return;
        }
        let from = (me.x as i32, me.y as i32);
        let to = (other.player.motion.x as i32, other.player.motion.y as i32);
        if self.caged() && !in_reach(from, to) {
            return self.event("notice", "\"text\":\"You cannot get there from inside the cage.\"");
        }
        if in_reach(from, to) {
            // The server measures from where it knows the pup to be.
            self.again = self.mine().and_then(|a| a.player.bobber).or(self.again);
            self.send_motion();
            self.asked = self.now;
            return self.tell_server(ClientMsg::Offer { to: id, deed });
        }
        let line = me.player.bobber;
        if self.playing() {
            return self.notice("They are too far away. Stand up from the board first.");
        }
        self.walk_to(from, |p| (p.0 - to.0).pow(2) + (p.1 - to.1).pow(2) < 34 * 34);
        if self.path.is_empty() {
            return self.notice("There is no way over there.");
        }
        self.straighten(from);
        self.ask_after = Some((id, deed));
        self.again = line.or(self.again);
    }

    // --- leashes and cages -------------------------------------------------

    /// Lets a pup go, or slips out of what holds the player.
    pub fn let_go(&mut self, id: u32) {
        self.tell_server(ClientMsg::Free(id));
    }

    fn caged(&self) -> bool {
        self.me.and_then(|id| self.holds.get(&id)).is_some_and(|h| h.kind == CAGE)
    }

    /// Where the one stands who holds the player's leash.
    fn leashed_to(&self) -> Option<(i32, i32)> {
        let held = self.holds.get(&self.me?).filter(|h| h.kind == LEASH)?;
        let m = self.actors.get(&held.by)?.player.motion;
        Some((m.x as i32, m.y as i32))
    }

    /// The player wants to walk, but the cage does not open.
    fn rattle(&mut self) {
        self.stop_plans();
        if self.now - self.rattled > 700.0 {
            self.rattled = self.now;
            self.sound("rattle");
        }
    }

    fn on_freed(&mut self, id: u32, slipped: bool) {
        let Some(held) = self.holds.remove(&id) else { return };
        if Some(id) == self.me && self.tug.is_some() {
            self.tug = Some(f64::MIN);
        }
        if let Some(a) = self.actors.get(&id).filter(|_| held.kind == CAGE && held.since.is_some()) {
            self.lifted.push(((a.x as i32, a.y as i32), self.now));
        }
        self.event("freed", &format!("\"id\":{id},\"by\":{},\"kind\":{},\"slipped\":{slipped}", held.by, held.kind));
    }

    /// A leash holds from the moment it is clipped on, and a cage from when it
    /// has come down.
    fn go_on_with_holds(&mut self) {
        let now = self.now;
        for (id, held) in self.holds.iter_mut().filter(|(_, h)| h.since.is_none()) {
            let deed = self.deeds.iter().find(|d| d.a == held.by && d.b == *id && d.deed == held.kind);
            held.since = match deed {
                Some(d) => d.since.map(|since| since + deeds::meets(held.kind) as f64),
                None => Some(now),
            };
        }
        self.lifted.retain(|(_, since)| now - since < LIFT_MS);
    }

    fn hold_views(&self) -> Vec<HoldView> {
        let end = |id: u32| {
            let a = self.actors.get(&id)?;
            let part = self.part_of(id);
            let shift = part.as_ref().map_or((0, 0), |p| (p.0.shift, p.0.lift));
            let m = a.player.motion;
            let sits = m.pose == Pose::Sit && part.is_none();
            let dir = part.as_ref().map_or(if Some(id) == self.me && self.tug.is_none() { m.dir } else { a.dir }, |p| p.0.dir);
            let seat = self.seat_of(a).filter(|_| part.is_none()).map_or(0, |s| s.0);
            Some(art_hold::End { x: a.x as i32 + shift.0, y: a.y as i32, lift: shift.1 + seat, sits, dir })
        };
        // All of it is before the sleeper whose ear a pup is at, and the bars
        // stand before the bed or the tub that it is in.
        let perch = |id: u32| self.actors.get(&id).and_then(|a| self.perch_of(a)).unwrap_or(0);
        let front = |id: u32| self.actors.get(&id).and_then(|a| self.seat_of(a)).map_or(perch(id), |s| s.1) + 1;
        let held = self.holds.iter().filter_map(|(id, h)| {
            let age = (self.now - h.since?) as i32;
            let shake = Some(*id) == self.me && self.now - self.rattled < 260.0;
            let front = if h.kind == CAGE { front(*id) } else { perch(*id).max(perch(h.by)) + 1 };
            let by = end(h.by).zip(self.look_of(h.by).map(|look| art_hold::tint(&look)));
            Some(HoldView { cage: h.kind == CAGE, held: end(*id)?, by, front, back: perch(*id) - 1, age, gone: 0, shake })
        });
        let gone = self.lifted.iter().map(|&((x, y), since)| {
            let held = art_hold::End { x, y, lift: 0, sits: false, dir: Dir::Down };
            HoldView { cage: true, held, by: None, front: 0, back: 0, age: i32::MAX, gone: (self.now - since) as i32 + 1, shake: false }
        });
        held.chain(gone).collect()
    }

    pub fn answer(&mut self, from: u32, deed: u8, yes: bool) {
        if yes {
            self.stop_plans();
            self.send_motion();
        }
        self.tell_server(ClientMsg::Answer { from, deed, yes });
    }

    /// Arrives where the pup was; if it went on, it is followed once more by
    /// the player and not by the game.
    fn meet(&mut self, id: u32, deed: u8) {
        let (Some(me), Some(other)) = (self.mine(), self.actors.get(&id)) else { return };
        let (from, to) = ((me.x as i32, me.y as i32), (other.x as i32, other.y as i32));
        if in_reach(from, to) {
            self.ask(id, deed);
        } else {
            self.notice("They have walked away.");
        }
    }

    fn on_together(&mut self, a: u32, b: u32, deed: u8, at: Motion) {
        self.deeds.retain(|d| ![d.a, d.b].iter().any(|id| [a, b].contains(id)));
        self.deeds.push(Deed { a, b, deed, known: self.now, since: None, heard: false });
        if self.me == Some(a) || self.me == Some(b) {
            self.stop_plans();
        }
        if self.me == Some(a) {
            // A last step may still be on its way, so the place is told again.
            self.sent = Motion { x: at.x ^ 1, ..at };
        }
        if let Some(actor) = self.actors.get_mut(&a) {
            let m = std::mem::replace(&mut actor.player.motion, at);
            if self.me == Some(a) && (m.x, m.y) != (at.x, at.y) {
                self.stood = (at.x, at.y);
            }
        }
        self.event("together", &format!("\"a\":{a},\"b\":{b},\"deed\":{deed}"));
    }

    /// Whether this pup is being led to the one it asked.
    fn led(&self, id: u32) -> bool {
        self.deeds.iter().any(|d| d.a == id && d.since.is_none())
    }

    fn go_on_with_deeds(&mut self) {
        let now = self.now;
        let mut heard = Vec::new();
        let actors = &self.actors;
        self.deeds.retain_mut(|d| {
            let (Some(a), Some(b)) = (actors.get(&d.a), actors.get(&d.b)) else { return false };
            let there = |a: &Actor| {
                let m = a.player.motion;
                (a.x - m.x as f32).abs() + (a.y - m.y as f32).abs() < 1.0
            };
            // Whoever walks away ends it.
            if a.player.motion.pose == Pose::Walk || b.player.motion.pose == Pose::Walk {
                return d.since.is_none() && now - d.known < 250.0;
            }
            if d.since.is_none() && ((there(a) && there(b)) || now - d.known > DEED_WAITS_MS) {
                d.since = Some(now);
            }
            let Some(since) = d.since else { return true };
            if !d.heard && now - since >= deeds::meets(d.deed) as f64 {
                d.heard = true;
                heard.push((d.a, d.b, d.deed));
            }
            now - since < DEEDS[d.deed as usize].lasts_ms as f64
        });
        for (a, b, deed) in heard {
            self.event("deed", &format!("\"a\":{a},\"b\":{b},\"deed\":{deed}"));
        }
    }

    /// Casts again after an interruption by a kiss or the like.
    fn fish_on(&mut self) {
        let Some((x, y)) = self.again else { return };
        let me = self.me;
        let busy = self.tug.is_some()
            || self.ask_after.is_some()
            || !self.path.is_empty()
            || self.offers.keys().any(|(from, _)| Some(*from) == me)
            || self.deeds.iter().any(|d| Some(d.a) == me || Some(d.b) == me);
        let Some(a) = self.mine().filter(|a| !busy && a.player.motion.pose != Pose::Walk) else { return };
        // The server has not answered the question yet.
        if self.now - self.asked < CAST_WAITS_MS {
            return;
        }
        let (free, from, old) = (a.player.bobber.is_none(), (a.x as i32, a.y as i32), (x as i32, y as i32));
        self.again = None;
        // As close to the old place as the line reaches from here.
        let nearer = |n: i32| (from.0 + (old.0 - from.0) * n / 20, from.1 + (old.1 - from.1) * n / 20);
        let place = (4..=20).rev().map(nearer).find(|&p| self.scene.place.map.cast_zone(from, p).is_some());
        let place = place.or_else(|| self.water_near(from, facing((old.0 - from.0) as f32, (old.1 - from.1) as f32)));
        if !free {
            return;
        }
        if place.is_none() && (self.leashed_to().is_some() || self.caged()) {
            // Whoever holds the pup may still lead it to some water.
            self.again = Some((x, y));
            self.asked = self.now;
            return;
        }
        if let Some(to) = place {
            self.cast(to);
        } else if !self.playing() && !self.building.is_on() {
            // Back to where the old place can be reached.
            self.walk_to(from, |p| (p.0 - old.0).pow(2) + (p.1 - old.1).pow(2) < (CAST_RANGE - 12).pow(2));
            if !self.path.is_empty() {
                self.cast_after = Some(old);
                self.straighten(from);
            }
        }
    }

    fn deed_view(&self, d: &Deed) -> Option<DeedView> {
        let mouth = |id: u32| {
            let a = self.actors.get(&id)?;
            let (part, _) = self.part_of(id)?;
            let low = if a.player.motion.pose == Pose::Sit { 11 } else { 13 };
            Some((a.x as i32 + part.shift, a.y as i32 - low - part.lift - self.seat_of(a).map_or(0, |s| s.0)))
        };
        Some(DeedView { deed: d.deed, age: (self.now - d.since?) as i32, a: mouth(d.a)?, b: mouth(d.b)? })
    }

    /// The part a pup plays right now, and the row it stands on for that.
    fn part_of(&self, id: u32) -> Option<(deeds::Part, i32)> {
        let Some(d) = self.deeds.iter().find(|d| d.since.is_some() && (d.a == id || d.b == id)) else {
            return self.scratch_part(id);
        };
        let (a, b) = (self.actors.get(&d.a)?, self.actors.get(&d.b)?);
        let side = |a: &'_ Actor| (a.x.round() as i32, a.player.motion.pose == Pose::Sit);
        // Whoever is in a cage does not come closer.
        let stays = |id: u32| self.holds.get(&id).is_some_and(|h| h.kind == CAGE);
        let one = deeds::Actor { look: &a.player.look, x: side(a).0, sits: side(a).1, stays: stays(d.a) };
        let two = deeds::Actor { look: &b.player.look, x: side(b).0, sits: side(b).1, stays: stays(d.b) };
        let parts = deeds::play(d.deed, (self.now - d.since?) as i32, [&one, &two]);
        // The one who asked is in front, so that its paws can be seen.
        let front = a.y.max(b.y) as i32;
        Some(if d.a == id { (parts[0], front + 1) } else { (parts[1], front) })
    }

    // --- toys ----------------------------------------------------------------

    fn on_toy(&mut self, placed: Placed) {
        let (owner, now) = (placed.owner, self.now);
        let heard = self.far_from(placed.x as f32, placed.y as f32) < 240.0;
        let (x, y) = (placed.x as f32, placed.y as f32);
        let old = self.toys.get_mut(&owner).filter(|t| t.placed.state.kind() == placed.state.kind());
        // Whatever moves without a jump goes on from where it was.
        let near = |t: &&mut Toy| (t.x - x).hypot(t.y - y) < 160.0;
        let kind = placed.state.kind();
        let Some(toy) = old.filter(|t| play::jumps(kind) || near(t)) else {
            // Long past, so that the dice do not roll by themselves.
            let since = now - 60_000.0;
            let toy = Toy { x, y, speed: 0.0, turned: 0.0, since, placed, show: play::Show::default() };
            let sits = matches!(toy.placed.state, State::Table(_)) && Some(owner) == self.me;
            self.toys.insert(owner, toy);
            if heard {
                self.sound("put");
            }
            self.tell_toy(owner);
            // Whoever sets a board up takes the first seat.
            if sits {
                self.use_toy(owner);
            }
            return;
        };
        let before = std::mem::replace(&mut toy.placed, placed);
        let sound = match (&before.state, &toy.placed.state) {
            (State::Dice { rolls: a, .. }, State::Dice { rolls: b, .. }) if a != b => {
                toy.since = now;
                Some("dice")
            }
            (State::Ball, State::Ball) => {
                let far = (x - before.x as f32).hypot(y - before.y as f32) * 10.0;
                let kicked = far > toy.speed + 40.0;
                toy.speed = far;
                kicked.then_some("kick")
            }
            (State::Boombox { tape: a }, State::Boombox { tape: b }) if a != b => Some("tape"),
            (State::Table(a), State::Table(b)) if a.board != b.board || a.outcome != b.outcome => {
                Some(if b.outcome.is_some() && a.outcome.is_none() { "gameover" } else { "piece" })
            }
            _ => None,
        };
        // Whoever follows it sees where it is anyway.
        let flies = |s: &State| matches!(s, State::Firefly { fly: Fly::Free(..), .. });
        let (a, b) = (&before.state, &toy.placed.state);
        let ball = *b == State::Ball || (flies(a) && flies(b)) || (a == b && b.kind() == pup_shared::toys::STICK);
        let rolls = matches!((a, b), (State::Stick { by: EMPTY, .. }, State::Stick { by: EMPTY, .. }));
        if rolls {
            toy.speed = (x - before.x as f32).hypot(y - before.y as f32) * 10.0;
        }
        let sound = sound.or_else(|| self.toy_news(owner, &before.state));
        if let Some(name) = sound.filter(|_| heard) {
            self.sound(name);
        }
        if !ball {
            self.tell_toy(owner);
        }
    }

    /// Tells the page all about a toy.
    /// Whose jukebox a pup hears, or 0.
    pub fn listens_to(&self, id: u32) -> u32 {
        self.listens.get(&id).copied().unwrap_or(0)
    }

    /// What the page needs to play along. `at` is how far the first song is.
    fn tell_room(&mut self, room: Option<Room>) {
        let Some(room) = room else { return self.event("room", "\"owner\":0") };
        let me = self.me.and_then(|id| self.actors.get(&id)).map_or(0, |a| a.player.who);
        let mine = me == room.owner;
        let server = self.clock.0 as f64 + self.now - self.clock.1;
        let songs = list(&room.songs, |s| {
            let video = String::from_utf8_lossy(&s.video);
            format!("[{},{},{},{}]", s.n, json(&video), json(&s.by), mine || s.who == me)
        });
        let fields = format!(
            "\"owner\":{},\"mine\":{mine},\"name\":{},\"at\":{},\"songs\":{songs},\"pups\":{}",
            room.owner,
            json(&room.name),
            (server - room.since as f64).max(0.0) as u64,
            list(&room.pups, |(id, name)| format!("[{id},{}]", json(name))),
        );
        self.event("room", &fields);
    }

    /// Tells the server what the player does with the headphones.
    pub fn juke(&mut self, juke: Juke) {
        self.tell_server(ClientMsg::Juke(juke));
    }

    fn tell_toy(&mut self, owner: u32) {
        let Some(toy) = self.toys.get(&owner) else { return };
        let Placed { x, y, state, .. } = &toy.placed;
        let number = |n: &u8| n.to_string();
        let more = match state {
            State::Ball => String::new(),
            State::Dice { faces, rolls, by } => {
                format!(",\"faces\":{},\"rolls\":{rolls},\"by\":{by}", list(faces, number))
            }
            State::Boombox { tape } => format!(",\"tape\":{}", tape.map_or(-1, i32::from)),
            State::Stick { by, .. } => format!(",\"held\":{by}"),
            State::Bubbles { on } | State::Jukebox { on } => format!(",\"on\":{on}"),
            State::Song(s) => format!(
                ",\"sings\":{},\"over\":{},\"notes\":{},\"best\":{}",
                s.is_on(), s.over, s.notes.len() - (s.over && (s.done as usize) < s.notes.len()) as usize, s.best,
            ),
            State::Firefly { fly, won, .. } => {
                let on = if let Fly::On(id) = fly { *id } else { EMPTY };
                format!(",\"awake\":{},\"held\":{on},\"won\":{won}", *fly != Fly::Jar)
            }
            State::Table(t) => {
                let (cells, last, line, check) = match &t.board {
                    Board::Four(g) => {
                        let line = g.line().map_or(Vec::new(), |l| l.to_vec());
                        (&g.cells[..], g.last.into_iter().collect(), line, false)
                    }
                    Board::Chess(g) => {
                        let last = g.last.map_or(Vec::new(), |(a, b)| vec![a, b]);
                        (&g.board[..], last, Vec::new(), g.check())
                    }
                };
                let outcome = match t.outcome {
                    None => "null".into(),
                    Some(Outcome::Won(seat)) => seat.to_string(),
                    Some(Outcome::Draw) => "2".into(),
                };
                format!(
                    ",\"seats\":[{},{}],\"turn\":{},\"started\":{},\"outcome\":{outcome},\"check\":{check},\"cells\":{},\"last\":{},\"line\":{}",
                    t.seats[0],
                    t.seats[1],
                    t.board.turn(),
                    t.board.started(),
                    list(cells, number),
                    list(&last, number),
                    list(&line, number),
                )
            }
        };
        let fields = format!("\"owner\":{owner},\"kind\":{},\"x\":{x},\"y\":{y}{more}", state.kind());
        self.event("toy", &fields);
    }

    /// How far a place is from the player.
    pub fn far_from(&self, x: f32, y: f32) -> f32 {
        let at = self.position();
        (at.0 - x).hypot(at.1 - y)
    }

    pub fn look_of(&self, id: u32) -> Option<Look> {
        self.actors.get(&id).map(|a| a.player.look)
    }

    pub fn position(&self) -> (f32, f32) {
        self.mine().map_or(self.camera, |a| (a.x, a.y))
    }

    /// The toy at a point of the world.
    fn toy_at(&self, (x, y): (i32, i32)) -> Option<u32> {
        let hit = |t: &&Toy| (x - t.x as i32).abs() < 15 && (-26..6).contains(&(y - t.y as i32));
        self.toys.values().filter(|t| !play::is_out_of_reach(t)).filter(hit).max_by_key(|t| t.y as i32).map(|t| t.placed.owner)
    }

    pub fn put_toy(&mut self, kind: u8) {
        if self.inside.is_some() {
            return;
        }
        // The server puts it in front of where it knows the pup to be.
        self.send_motion();
        self.tell_server(ClientMsg::PutToy(kind));
    }

    pub fn pack_toy(&mut self) {
        self.tell_server(ClientMsg::PackToy);
    }

    pub fn act_on_toy(&mut self, owner: u32, act: Act) {
        self.tell_server(ClientMsg::UseToy { owner, act });
    }

    /// Whether the pup sits at a board. Walking away would end the game.
    fn playing(&self) -> bool {
        self.me.is_some_and(|me| {
            self.toys.values().any(|t| matches!(&t.placed.state, State::Table(t) if t.seat_of(me).is_some()))
        })
    }

    /// Whether using a toy means getting up from the board.
    fn walks_to_toy(&self, owner: u32) -> bool {
        let (Some(toy), Some(me)) = (self.toys.get(&owner), self.mine()) else { return false };
        match &toy.placed.state {
            State::Table(t) => self.me.is_some_and(|id| t.seat_of(id).is_none()) && t.seats.contains(&EMPTY),
            _ => !toy.placed.near((me.x as i32, me.y as i32)),
        }
    }

    /// Goes to a toy and uses it: takes a seat, looks on, rolls or kicks.
    pub fn use_toy(&mut self, owner: u32) {
        self.stop_plans();
        let (Some(toy), Some(me), Some(id)) = (self.toys.get(&owner), self.mine(), self.me) else { return };
        let from = (me.x as i32, me.y as i32);
        let placed = &toy.placed;
        let State::Table(table) = &placed.state else {
            let at = (toy.x as i32, toy.y as i32);
            if !placed.near(from) {
                let close = |p: (i32, i32)| {
                    let (dx, dy) = (p.0 - at.0, p.1 - at.1);
                    dx * dx + dy * dy < (NEAR - 16).pow(2)
                };
                self.walk_to(from, close);
                self.straighten(from);
            }
            self.use_after = Some((owner, None));
            return;
        };
        // The first seat begins, so it is the one to take when both are free.
        let seat = [0, 1].into_iter().find(|&s| table.seats[s as usize] == EMPTY);
        match seat.filter(|_| table.seat_of(id).is_none()) {
            Some(seat) => {
                let at = placed.seat(seat);
                if self.walk_right_to(from, at) {
                    self.straighten(from);
                    self.use_after = Some((owner, Some(seat)));
                } else {
                    self.event("toyopen", &format!("\"owner\":{owner}"));
                }
            }
            None => self.event("toyopen", &format!("\"owner\":{owner}")),
        }
    }

    /// Squares of the search whose middle can be reached in a straight line,
    /// the closest first.
    fn squares_around(&self, from: (i32, i32)) -> Vec<(i32, i32)> {
        let (gw, gh) = self.scene.place.grid();
        let middle = |(x, y): (i32, i32)| (x * GRID + GRID / 2, y * GRID + GRID / 2);
        let far = |c: &(i32, i32)| {
            let m = middle(*c);
            (m.0 - from.0).pow(2) + (m.1 - from.1).pow(2)
        };
        let straight = |to: (i32, i32)| {
            let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
            (1..=steps).all(|n| {
                self.scene.place.map.walkable(from.0 + (to.0 - from.0) * n / steps, from.1 + (to.1 - from.1) * n / steps)
            })
        };
        let mut all: Vec<_> = (-2..=2)
            .flat_map(|dy| (-2..=2).map(move |dx| (from.0 / GRID + dx, from.1 / GRID + dy)))
            .filter(|&(x, y)| (0..gw).contains(&x) && (0..gh).contains(&y))
            .filter(|&c| self.scene.place.ways[(c.1 * gw + c.0) as usize].0 && straight(middle(c)))
            .collect();
        all.sort_by_key(far);
        all
    }

    /// The closest place to stand for somebody who points at a tree or a rock.
    fn standing_near(&self, to: (i32, i32)) -> Option<(i32, i32)> {
        (0..48).step_by(3).find_map(|far| {
            (0..24)
                .map(|n| (n as f32 * std::f32::consts::TAU / 24.0).sin_cos())
                .map(|(sin, cos)| (to.0 + (cos * far as f32) as i32, to.1 + (sin * far as f32) as i32))
                // With the pixel to spare that a walk needs at its end.
                .find(|&p| self.clear_way(p, p))
        })
    }

    /// Plans the way to a point, with the last steps to the very pixel.
    /// Returns whether the point can be reached.
    fn walk_right_to(&mut self, from: (i32, i32), to: (i32, i32)) -> bool {
        // The map is looked at in steps of GRID, so the last bit is walked
        // straight, from the first point where nothing is in the way.
        let mut goal = std::mem::take(&mut self.path);
        goal.clear();
        let (gw, gh) = self.scene.place.grid();
        for y in (to.1 / GRID - 2).max(0)..=(to.1 / GRID + 2).min(gh - 1) {
            for x in (to.0 / GRID - 2).max(0)..=(to.0 / GRID + 2).min(gw - 1) {
                let p = (x * GRID + GRID / 2, y * GRID + GRID / 2);
                if self.clear_way(p, to) {
                    goal.push(p);
                }
            }
        }
        self.walk_to(from, |p| goal.contains(&p));
        let reached = !self.path.is_empty();
        if reached {
            self.path.insert(0, to);
        }
        reached
    }

    fn arrive_at_toy(&mut self, owner: u32, seat: Option<u8>) {
        let Some(toy) = self.toys.get(&owner) else { return };
        let (tx, ty, kind) = (toy.x, toy.y, toy.placed.state.kind());
        let State::Table(table) = &toy.placed.state else {
            if let Some(a) = self.mine_mut() {
                a.player.motion.dir = facing(tx - a.x, ty - a.y);
            }
            self.send_motion();
            return if matches!(kind, pup_shared::toys::BOOMBOX | pup_shared::toys::JUKEBOX) {
                self.event("toyopen", &format!("\"owner\":{owner}"));
            } else {
                self.act_on_toy(owner, Act::Touch);
            };
        };
        let Some(seat) = seat else { return };
        if table.seats[seat as usize] != EMPTY {
            // Somebody was faster: the other seat, or a look at the game.
            return self.use_toy(owner);
        }
        let at = toy.placed.seat(seat);
        if let Some(a) = self.mine_mut() {
            // Something came in the way, such as the toy's owner moving it.
            if (a.x - at.0 as f32).abs() + (a.y - at.1 as f32).abs() > 8.0 {
                return;
            }
            a.player.motion.pose = Pose::Sit;
            a.player.motion.dir = if seat == 0 { Dir::Right } else { Dir::Left };
        }
        self.send_motion();
        self.act_on_toy(owner, Act::Sit(seat));
        self.event("toyopen", &format!("\"owner\":{owner}"));
    }

    /// Where a chess piece may go, for the page to show.
    pub fn toy_moves(&self, owner: u32, from: u8) -> Vec<u8> {
        match self.toys.get(&owner).map(|t| &t.placed.state) {
            Some(State::Table(t)) => match &t.board {
                Board::Chess(g) if t.outcome.is_none() => g.moves(from),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        }
    }

    /// The babble of a pup's message lasts this long; the mouth moves along.
    pub fn talk(&mut self, id: u32, ms: f64) {
        if id == TRADER {
            return self.trader_talks(ms);
        }
        let until = self.now + ms;
        if let Some(a) = self.actors.get_mut(&id) {
            a.talks = until;
        }
    }

    fn roll_balls(&mut self, dt: f32) {
        let rolls = |s: &State| matches!(s, State::Ball | State::Stick { by: EMPTY, .. });
        for t in self.toys.values_mut().filter(|t| rolls(&t.placed.state)) {
            let (dx, dy) = (t.placed.x as f32 - t.x, t.placed.y as f32 - t.y);
            let ease = 1.0 - (-dt * 12.0).exp();
            t.x += dx * ease;
            t.y += dy * ease;
            let went = dx.hypot(dy) * ease;
            t.turned += went / 7.0 * if dx < 0.0 { -1.0 } else { 1.0 };
            t.speed = if dx.hypot(dy) < 0.6 { 0.0 } else { t.speed };
        }
    }

    // --- every frame ---------------------------------------------------------

    fn walk(&mut self, dt: f32) {
        if self.in_boat() {
            return self.row(dt);
        }
        if self.me.is_some_and(|id| self.led(id)) {
            return;
        }
        if let (Some(since), Some(a)) = (self.tug, self.mine()) {
            let m = a.player.motion;
            let there = (a.x - m.x as f32).abs() + (a.y - m.y as f32).abs() < 1.0;
            if !there || (m.pose == Pose::Walk && self.now - since < TUG_MS) {
                return;
            }
            self.tug = None;
        }
        let caged = self.caged();
        if caged && !self.path.is_empty() {
            self.rattle();
        }
        let leash = self.leashed_to();
        let mut taut = false;
        let heading = self.heading.map(|to| self.world_at(to));
        let float = self.float_near();
        // Whoever has the firefly is easier to catch.
        let speed = WALK_SPEED as f32 * if self.shines() { 0.84 } else { 1.0 };
        let Some(a) = self.me.and_then(|id| self.actors.get_mut(&id)) else { return };
        let keys = if self.building.is_on() { 0 } else { self.keys };
        let held = |k: u8| (keys & k != 0) as i32 as f32;
        let mut go = (held(key::RIGHT) - held(key::LEFT), held(key::DOWN) - held(key::UP));
        if go == (0.0, 0.0)
            && let Some((tx, ty)) = heading
        {
            go = (tx as f32 - a.x, ty as f32 - a.y);
            // Under the finger it stands still.
            if go.0.hypot(go.1) < 8.0 {
                go = (0.0, 0.0);
            }
        } else if go == (0.0, 0.0)
            && let Some(&(tx, ty)) = self.path.last()
        {
            go = (tx as f32 - a.x, ty as f32 - a.y);
            if go.0.abs() < 2.0 && go.1.abs() < 2.0 {
                self.path.pop();
            }
        }
        let far = (go.0 * go.0 + go.1 * go.1).sqrt();
        let motion = &mut a.player.motion;
        if caged && far >= 0.01 {
            // It can only turn around in there.
            motion.dir = facing(go.0, go.1);
            motion.pose = Pose::Stand;
            return self.rattle();
        }
        if far < 0.01 {
            // Comes to rest on a whole pixel.
            let step = WALK_SPEED as f32 * dt * 0.5;
            a.x += (motion.x as f32 - a.x).clamp(-step, step);
            a.y += (motion.y as f32 - a.y).clamp(-step, step);
            if motion.pose == Pose::Walk && self.path.is_empty() {
                motion.pose = Pose::Stand;
                // After a step or two it goes on fishing.
                if let Some((x, y)) = float {
                    motion.dir = facing(x as f32 - a.x, y as f32 - a.y);
                    motion.pose = Pose::Sit;
                }
            }
        } else {
            let step = speed * dt;
            let step = if keys == 0 { step.min(far) } else { step };
            let (dx, dy) = (go.0 / far * step, go.1 / far * step);
            let before = (a.x, a.y);
            // Try each direction alone, so that the pup slides along obstacles.
            let map = &self.scene.place.map;
            let at = |v: f32| v.round() as i32;
            let ears = self.scene.place.sleeper;
            let mut free = |from: (f32, f32), to: (f32, f32)| {
                let (from, to) = ((at(from.0), at(from.1)), (at(to.0), at(to.1)));
                let lets = leash.is_none_or(|holder| hold::lets(holder, from, to, leash_of(ears, holder, from)));
                taut |= !lets;
                lets && map.walkable(to.0, to.1)
            };
            if free((a.x, a.y), (a.x + dx, a.y)) {
                a.x += dx;
            }
            if free((a.x, a.y), (a.x, a.y + dy)) {
                a.y += dy;
            }
            motion.dir = facing(dx, dy);
            motion.pose = Pose::Walk;
            motion.x = a.x.round() as u16;
            motion.y = a.y.round() as u16;
            if (a.x, a.y) == before {
                if taut && !self.path.is_empty() {
                    self.stop_plans();
                    self.event("notice", "\"text\":\"The leash is not that long.\"");
                }
                self.path.clear();
            }
        }
        if self.path.is_empty() && keys == 0 {
            if let Some((at, dir)) = self.sit_after.take()
                && let Some(a) = self.mine_mut()
                && (a.x - at.0 as f32).abs() + (a.y - at.1 as f32).abs() < 6.0
            {
                a.player.motion.pose = Pose::Sit;
                a.player.motion.dir = dir;
            }
            if let Some((owner, seat)) = self.use_after.take() {
                self.arrive_at_toy(owner, seat);
            }
            self.arrived_there();
            if let Some(way) = self.door_after.take() {
                self.arrive_at_door(way);
            }
            self.arrive_at_boats();
            if let Some(ear) = self.scratch_after.take() {
                self.begin_scratch(ear);
            }
        }
    }

    /// The own float, unless the pup has walked away from it, even if the
    /// server has not said yet that the line is in.
    fn float_near(&self) -> Option<(u16, u16)> {
        let p = &self.mine()?.player;
        p.bobber.filter(|_| self.in_boat() || keeps_line(self.stood, (p.motion.x, p.motion.y)))
    }

    /// At the end of a way, on land and on the water: the cast or the question
    /// that it was for.
    fn arrived_there(&mut self) {
        if let Some(to) = self.cast_after.take() {
            let here = self.mine().map(|a| (a.x as i32, a.y as i32));
            // If it is late, the line waits where the float was to be.
            let there = self.chase.take().zip(here).and_then(|(who, here)| {
                let to = self.beside_stray(who, here, 0)?;
                self.scene.place.map.cast_zone(here, to).map(|_| to)
            });
            self.cast(there.unwrap_or(to));
        }
        if let Some((id, deed)) = self.ask_after.take() {
            self.meet(id, deed);
        }
    }

    fn send_motion(&mut self) {
        let Some(motion) = self.mine().map(|a| a.player.motion) else { return };
        self.send_boat();
        // In a boat a pup only turns around.
        if motion != self.sent && !(self.in_boat() && motion.dir == self.sent.dir) {
            self.sent = motion;
            self.sent_at = self.now;
            self.tell_server(ClientMsg::Move(motion));
        }
    }

    /// Moves the camera at once.
    fn look_at(&mut self, x: f32, y: f32) {
        self.camera = (x, y);
        self.followed = (x, y);
        self.ahead = (0.0, 0.0);
    }

    /// World position of the top left corner of the screen, which may lie
    /// between two pixels.
    pub fn corner(&self) -> (f32, f32) {
        if self.inside.is_some() {
            return self.room_corner();
        }
        self.scene.corner((self.camera.0 + self.ahead.0, self.camera.1 + self.ahead.1))
    }

    /// The point of the world at a point of the screen.
    fn world_at(&self, (sx, sy): (f32, f32)) -> (i32, i32) {
        let corner = self.corner();
        ((corner.0 + sx).floor() as i32, (corner.1 + sy).floor() as i32)
    }

    /// The camera glides after the player and looks a little ahead to the
    /// bobber, or at the head that is scratched. Without a player it drifts over the lake.
    fn follow_pup(&mut self, dt: f32) {
        if self.building.is_on() {
            return self.move_view(dt);
        }
        if self.watch_lobby(dt) {
            return;
        }
        let (pup, ahead) = match self.mine() {
            Some(a) => {
                let ahead = self.float_near().map_or((0.0, self.harbour.sink()), |(x, y)| ((x as f32 - a.x) * 0.4, (y as f32 - a.y) * 0.4));
                ((a.x, a.y - EYES), self.head_from(a).unwrap_or(ahead))
            }
            // The connection is lost: the picture stays where it is.
            None if self.sent != Motion::default() => return,
            None => {
                let t = self.now as f32 / 24_000.0;
                ((LAKE.0 + t.sin() * 150.0, LAKE.1 - 40.0 + (t * 0.7).cos() * 40.0), (0.0, 0.0))
            }
        };
        let from = std::mem::replace(&mut self.followed, pup);
        let speed = dt * self.camera_speed();
        self.camera.0 = glide(self.camera.0, from.0, pup.0, speed);
        self.camera.1 = glide(self.camera.1, from.1, pup.1, speed);
        self.ahead.0 = glide(self.ahead.0, ahead.0, ahead.0, dt * LOOK_PER_SEC);
        self.ahead.1 = glide(self.ahead.1, ahead.1, ahead.1, dt * LOOK_PER_SEC);
    }

    /// The others stay a moment behind what the server says. How fast they
    /// follow depends on how far behind they are, so messages that come late
    /// or two at once do not make them stop and jump.
    fn follow_others(&mut self, dt: f32) {
        let led = self.tug.is_some() || self.me.is_some_and(|id| self.led(id));
        for (id, a) in &mut self.actors {
            if (Some(*id) == self.me && !led) || self.fleet.holds(*id) {
                continue;
            }
            let (dx, dy) = (a.player.motion.x as f32 - a.x, a.player.motion.y as f32 - a.y);
            let far = (dx * dx + dy * dy).sqrt();
            let walk = WALK_SPEED as f32;
            let wanted = if far < 0.01 { 0.0 } else { (far / BEHIND_SECS).clamp(walk * 0.4, walk * 3.0) };
            a.speed += (wanted - a.speed) * (1.0 - (-dt * 10.0).exp());
            let step = a.speed.max(walk * 0.3) * dt;
            if far <= step || far > 160.0 {
                (a.x, a.y) = (a.player.motion.x as f32, a.player.motion.y as f32);
                a.dir = a.player.motion.dir;
            } else {
                a.x += dx / far * step;
                a.y += dy / far * step;
                if far > 3.0 {
                    a.dir = facing(dx, dy);
                }
            }
        }
    }

    /// What has to go on while the page is hidden and nothing is drawn. Called
    /// at most twice a second.
    pub fn idle(&mut self, now: f64) {
        self.now = now.max(self.now);
        self.breathe_out();
        self.arrive_unseen();
        if self.passage.is_some() {
            return;
        }
        self.refresh();
        for a in self.actors.values_mut() {
            (a.x, a.y) = (a.player.motion.x as f32, a.player.motion.y as f32);
        }
        self.go_on_with_deeds();
        self.go_on_with_holds();
        self.fish_on();
        // Back to the water, in steps as long as those of a slow frame.
        for _ in 0..5 {
            self.walk(0.1);
            self.go_on_with_boats(0.1);
            self.send_motion();
        }
        self.keep_doors(0.5);
        self.keep_room();
        self.go_on_with_scratch();
    }

    /// Advances and draws the game.
    pub fn frame(&mut self, now: f64) {
        // Messages between two frames move `now` too, but not the pups.
        let dt = ((now - self.drawn) / 1000.0).clamp(0.0, 0.1) as f32;
        self.drawn = now;
        let now = now.max(self.now);
        let before = std::mem::replace(&mut self.now, now);
        self.breathe_out();
        if self.travels(dt) {
            return;
        }
        if self.mine().is_some_and(|a| a.player.bobber.is_some() && a.cast_at > before && a.cast_at <= now) {
            self.sound("cast");
        }
        self.walk(dt);
        self.follow_others(dt);
        self.go_on_with_boats(dt);
        self.keep_doors(dt);
        self.keep_room();
        self.roll_balls(dt);
        self.go_on_with_toys(dt);
        self.go_on_with_deeds();
        self.go_on_with_holds();
        self.fish_on();
        if now - self.sent_at >= SEND_EVERY_MS {
            self.send_motion();
        }
        self.go_on_with_scratch();
        self.watch_sleeper();
        let toward = if self.raining { 1.0 } else { 0.0 };
        self.rain += (toward - self.rain).clamp(-dt * 0.25, dt * 0.25);

        self.follow_pup(dt);
        self.refresh();
        self.draw();
        self.draw_clouds();
    }

    fn draw(&mut self) {
        let now = self.now;
        let plan = self.plan();
        self.lobby.paint(now);
        let mut keys = Vec::new();
        let mut breaths = Vec::new();
        let parts: Vec<_> = self.actors.keys().map(|id| self.part_of(*id)).collect();
        let led = self.me.filter(|id| self.tug.is_some() || self.led(*id));
        let holds = self.hold_views();
        for ((id, a), part) in self.actors.iter_mut().zip(&parts) {
            let m = a.player.motion;
            let mine = Some(*id) == self.me && Some(*id) != led;
            let dir = part.map_or(if mine { m.dir } else { a.dir }, |p| p.0.dir);
            let clock = now as u64 + *id as u64 * 977;
            let blink = clock % 4300 < 130;
            let moving = (a.x - m.x as f32).abs() + (a.y - m.y as f32).abs() > 1.5;
            let frame = match m.pose {
                _ if part.is_some() => part.map_or(Frame::Stand, |p| p.0.frame),
                Pose::Walk => Frame::Walk((clock / 120 % 4) as u8),
                _ if moving && !mine => Frame::Walk((clock / 120 % 4) as u8),
                pose if now < a.talks && clock / SYLLABLE_MS % 2 == 0 => {
                    if pose == Pose::Sit { Frame::SitTalk } else { Frame::Talk }
                }
                Pose::Sit if blink => Frame::SitBlink,
                Pose::Sit => Frame::Sit,
                Pose::Stand if blink => Frame::Blink,
                Pose::Stand => Frame::Stand,
            };
            // Tails wag now and then, and always over a fish.
            let excited = a.prize.is_some_and(|p| now - p.1 < PRIZE_MS) || clock % 9000 < 2200;
            let wag = part.map_or(excited && clock / 170 % 2 == 0, |p| p.0.wag);
            let key = (dir as u8, frame, wag);
            let hears = self.listens.contains_key(id);
            a.art.entry(key).or_insert_with(|| {
                let worn = if hears { deeds::with_headphones(&a.player.look) } else { a.player.look };
                art_pup::draw(&worn, dir, frame, wag)
            });
            if let Some((species, _)) = a.prize
                && let Some(s) = fish::get(species)
            {
                self.fish_art.entry(species).or_insert_with(|| art_fish::draw(s, species));
            }
            keys.push(key);
            breaths.push(!matches!(frame, Frame::Walk(_) | Frame::Act(_)) && clock % 2600 < 1100);
        }
        let biting = self.bite.is_some() || self.reeling.is_some();
        let corner = self.corner();
        let middle = (corner.0 + self.scene.frame.w as f32 / 2.0, corner.1 + self.scene.frame.h as f32 / 2.0);
        // The nearest ones, if there are too many.
        let mut between: Vec<(i32, u32)> = self
            .actors
            .iter()
            .zip(&parts)
            .filter(|((_, a), part)| {
                self.clouds == 0.0 && (a.x.fract(), a.y.fract()) != (0.0, 0.0) && a.player.bobber.is_none() && part.is_none()
            })
            .filter(|((id, _), _)| !self.fleet.holds(**id))
            .map(|((id, a), _)| ((a.x - middle.0).hypot(a.y - middle.1) as i32, *id))
            .collect();
        between.sort_unstable();
        between.truncate(WALKERS);
        // A pup in a boat, on a seat, or at an ear of the sleeper.
        let seat = |id: u32, a: &Actor| {
            let perch = || self.perch_of(a).map(|row| (0, row));
            self.seat_in_boat(id).map(|up| (up, 0)).or_else(|| self.seat_of(a)).or_else(perch)
        };
        let seats: Vec<_> = self.actors.iter().map(|(id, a)| (seat(*id, a), self.cup_of(*id, a))).collect();
        let ids: Vec<u32> = self.actors.keys().copied().collect();
        let boats = self.boat_views(&ids, middle);
        let pups: Vec<PupView> = self
            .actors
            .iter()
            .zip(keys.iter().zip(&breaths).zip(parts.iter().zip(&seats)))
            .map(|((id, a), ((key, &exhaling), (part, seat)))| PupView {
                x: a.x as i32 + part.map_or(0, |p| p.0.shift),
                y: a.y as i32,
                front: part.map_or(a.y as i32, |p| p.1).max(seat.0.map_or(0, |s| s.1)),
                lift: part.map_or(0, |p| p.0.lift) + seat.0.map_or(0, |s| s.0),
                cup: seat.1.filter(|_| part.is_none()),
                caged: self.holds.get(id).is_some_and(|h| h.kind == CAGE && h.since.is_some_and(|since| now >= since)),
                asks: self.offers.iter().find(|(pair, _)| pair.0 == *id).map(|(_, deed)| *deed),
                art: &a.art[key],
                sitting: a.player.motion.pose == Pose::Sit,
                exhaling,
                between: between.iter().any(|b| b.1 == *id).then(|| (a.x.fract(), a.y.fract())),
                line: a.player.bobber.filter(|_| now >= a.cast_at).map(|(x, y)| LineView {
                    age: ((now - a.cast_at) / 1000.0) as f32,
                    bobber: (x as i32, y as i32),
                    colors: {
                        let [rod, handle, float] = a.player.look.dye(Slot::Rod);
                        // Until it is back a cork has to do.
                        let gone = self.strays.iter().any(|(s, _)| s.who == a.player.who);
                        [rod, handle, if gone { CORK } else { float }]
                    },
                    calls: biting && Some(*id) == self.me,
                    fish: a.hook.as_ref().map(|h| h.view(now)),
                }),
                fled: a.fled.as_ref().map(|f| FledView {
                    shadow: f.shadow,
                    age: ((now - f.since) / 1000.0) as f32,
                    from: f.from,
                    away: f.away,
                }),
                emote: a.emote.filter(|e| now < e.1).map(|e| e.0),
                prize: a.prize.filter(|p| (0.0..PRIZE_MS).contains(&(now - p.1))).and_then(|(species, since)| {
                    Some(Prize {
                        art: self.fish_art.get(&species)?,
                        age: ((now - since) / 1000.0) as f32,
                        lasts: (PRIZE_MS / 1000.0) as f32,
                        from: a.player.bobber.map(|(x, y)| (x as i32, y as i32)),
                    })
                }),
            })
            .chain(self.lobby.pup(now))
            .collect();
        let view = View {
            corner: (corner.0.floor() as i32, corner.1.floor() as i32),
            clock: now as u64 as u32 & 0x3FFF_FFFF,
            now_ms: self.sky_ms(),
            minute: self.light(),
            rain: self.rain,
            me: self.mine().filter(|_| !self.building.is_on()).map(|a| (a.x as i32, a.y as i32)),
            mark: self
                .mark
                .map(|(at, since)| (at, ((now - since) / MARK_MS) as f32))
                .filter(|m| m.1 < 1.0),
            deeds: self.deeds.iter().filter_map(|d| self.deed_view(d)).collect(),
            holds,
            strays: self.strays.iter().map(|s| self.stray_view(s, self.server_ms())).collect(),
            doors: self.door_views(),
            bell: self.bell_view(),
            trader: self.trader_view(),
            answers: self.answers.iter().map(|(a, since)| AnswerView { age: ((now - since) / 1000.0) as f32, ..*a }).collect(),
        };
        let toys = self.toys.values().map(|t| self.toy_view(t)).collect::<Vec<_>>();
        let nap = self.nap_view();
        self.scene.plan = plan;
        self.scene.boats = boats;
        self.scene.keeper = self.keeper_pose();
        self.scene.nap = nap;
        self.scene.render(&view, &pups, &toys);
        if let Some(r) = &self.reeling {
            draw_reel(&mut self.scene.frame, r, now);
        }
    }

    /// Player ids with the screen position of their feet, in parts of a pixel, and
    /// whether they are walking.
    pub fn labels(&self) -> Vec<[i32; 4]> {
        if self.clouds > 0.4 {
            return Vec::new();
        }
        let corner = self.corner();
        let (w, h) = (self.scene.frame.w as f32, self.scene.frame.h as f32);
        self.actors
            .iter()
            .map(|(id, a)| (*id, a.x - corner.0, a.y - corner.1, a.player.motion.pose == Pose::Walk))
            .chain(self.trader_label())
            .filter(|l| (-30.0..w + 30.0).contains(&l.1) && (-10.0..h + 60.0).contains(&l.2))
            .map(|(id, x, y, walks)| [id as i32, (x * PARTS).round() as i32, (y * PARTS).round() as i32, walks as i32])
            .collect()
    }

    /// How far the screen begins inside the frame's first pixel, how many
    /// walkers there are, and where each of them stands on the screen.
    pub fn places(&self) -> Vec<f32> {
        let corner = self.corner();
        let part = (corner.0.rem_euclid(1.0), corner.1.rem_euclid(1.0));
        let mut all = vec![part.0, part.1, self.scene.walkers.len() as f32];
        for w in &self.scene.walkers {
            all.extend([w.at.0 as f32 + w.part.0 - part.0, w.at.1 as f32 + w.part.1 - part.1]);
        }
        all
    }
}

/// Follows something that went evenly from `from` to `to`, `amount` being the
/// time in relation to how lazily it is followed. Unlike a step towards `to`,
/// this comes out the same however the time is divided into frames.
fn glide(at: f32, from: f32, to: f32, amount: f32) -> f32 {
    if amount <= 0.0 {
        return at;
    }
    let trail = (to - from) / amount;
    let next = to - trail + (at - from + trail) * (-amount).exp();
    // Rests in the end instead of creeping for ever.
    if from == to && (next - to).abs() < 0.02 { to } else { next }
}

fn facing(dx: f32, dy: f32) -> Dir {
    match (dx.abs() > dy.abs(), dx > 0.0, dy > 0.0) {
        (true, true, _) => Dir::Right,
        (true, false, _) => Dir::Left,
        (_, _, true) => Dir::Down,
        _ => Dir::Up,
    }
}

/// The float that swings along the reeling bar, the same one as on the sliders
/// of the page.
const FLOAT: [&str; 16] = [
    ".....kk.....",
    ".....kk.....",
    ".....kk.....",
    "....kkkk....",
    "...kcrrdk...",
    "..kcrrrrdk..",
    ".kccrrrrddk.",
    ".kcrrrrrrdk.",
    ".kkkkkkkkkk.",
    ".kwwwwwwppk.",
    ".kwwwwwwppk.",
    "..kwwwwppk..",
    "...kwwppk...",
    "....kkkk....",
    ".....kk.....",
    ".....kk.....",
];

/// A fish for every hit and a snapped line for every miss.
const HIT: [&str; 9] = [
    "....kkkk....",
    "..kkhhhhkkkk",
    ".khhffffkkfk",
    "khfffffffffk",
    "kfkffffffllk",
    "kffffffffllk",
    ".kllfffkkkfk",
    "..kkllkk.kkk",
    "....kk......",
];
const MISS: [&str; 9] = [
    "kkk...kkk",
    "khhk.khfk",
    "khffkhffk",
    ".kfffffk.",
    "..kfffk..",
    ".kfffffk.",
    "kfflklffk",
    "kllk.kllk",
    "kkk...kkk",
];

/// Where the reeling bar is on a screen of this size. Narrow screens have
/// buttons where it is on wide ones.
pub fn reel_top(w: i32, h: i32) -> i32 {
    if w < 330 { h * 69 / 100 } else { h - 64 }
}

/// The reeling bar near the bottom of the screen: water in a wooden trough,
/// carved like the frames of the page.
fn draw_reel(c: &mut Canvas, r: &Reeling, now: f64) {
    const DARK: u32 = 0x3A2342;
    let long = 168.min(c.w - 28);
    let (x, y) = (c.w / 2 - long / 2, reel_top(c.w, c.h));
    let swing = r.reel.swing();
    let under = now < r.swing_from;
    let at = |bar: u32| (bar as i32 * long) / BAR as i32;
    let flash = r.last.filter(|l| now - l.1 < 180.0).map(|l| l.0);
    let (wood, light, low) = match flash {
        Some(Tap::Gold) => (0xFFD062, 0xFFF0AE, 0xCC8A34),
        Some(Tap::Green) => (0x86C566, 0xC2EB93, 0x4C8A50),
        Some(Tap::Miss) => (0xEC7867, 0xFFB39B, 0xAC4453),
        None => (0xD9986E, 0xF4C79A, 0xA8685C),
    };
    c.rect(x - 7, y - 5, long + 14, 22, DARK);
    c.rect(x - 8, y - 4, long + 16, 20, DARK);
    c.rect(x - 7, y - 4, long + 14, 20, wood);
    c.rect(x - 7, y - 4, long + 14, 1, light);
    c.rect(x - 7, y + 13, long + 14, 3, low);
    for (from, wide, down) in [(20, 14, -3), (96, 20, -3), (4, 18, 14), (62, 10, 14), (130, 22, 14)] {
        c.rect(x + from * long / 168, y + down, wide * long / 168, 1, if down < 0 { low } else { DARK });
    }
    for peg in [x - 5, x + long + 3] {
        c.rect(peg, y + 4, 2, 2, DARK);
    }
    c.rect(x - 1, y - 2, long + 2, 14, DARK);
    c.rect(x - 2, y - 1, long + 4, 12, DARK);
    c.rect(x, y, long, 10, 0x5D4F9F);
    c.rect(x, y, long, 6, 0x7468BC);
    c.rect(x, y, long, 2, 0x8C80D6);
    for n in 0..14 {
        // Still water holds its breath.
        let clock = if r.still.is_some() { r.swing_from } else { now };
        let drift = (clock / 90.0) as i32 / if n % 2 == 0 { 1 } else { 2 };
        c.rect(x + (n * 37 + drift).rem_euclid(long - 6), y + 1 + (n * 5) % 8, 5, 1, 0xA99DEB);
    }
    let (from, to) = (at(swing.centre - swing.half_width), at(swing.centre + swing.half_width));
    let (gold, gold_to) = (at(swing.centre - swing.half_gold()), at(swing.centre + swing.half_gold()));
    // Nothing to aim at while the water is still or the float is under.
    if r.still.is_none() && !under {
    c.rect(x + from - 1, y, to - from + 2, 10, DARK);
    c.rect(x + from, y, to - from, 10, 0x4C8A50);
    c.rect(x + from, y, to - from, 8, 0x86C566);
    c.rect(x + from, y, to - from, 1, 0xC2EB93);
    c.rect(x + gold, y, gold_to - gold, 10, 0xCC8A34);
    c.rect(x + gold, y, gold_to - gold, 8, 0xFFD062);
    c.rect(x + gold, y, gold_to - gold, 1, 0xFFF0AE);
    }
    let marker = r.still.unwrap_or_else(|| swing.marker((now - r.swing_from).max(0.0) as u32));
    let marker = x + at(marker).clamp(1, long - 2);
    // Something drags it under, and it comes up where the next swing begins.
    let sunk = if under { (((r.swing_from - now) / DIVE_MS as f64) * 3.0).min(1.0) * 12.0 } else { 0.0 } as i32;
    c.rect(marker - 1, y, 2, 10, DARK);
    c.stamp(marker - 6, y - 10 + sunk, &FLOAT, false, |l, _, row| {
        if y - 10 + sunk + row as i32 >= y + 10 {
            return None;
        }
        Some(match l {
            'k' => DARK,
            'r' => 0xEC7867,
            'c' => 0xFFB39B,
            'd' => 0xAC4453,
            'w' => 0xFFFAEE,
            _ => 0xE6C89B,
        })
    });
    // Hits on the left, misses on the right. One more blinks when something
    // rarer has taken the line.
    let more = if under && (now / 90.0) as u32 % 2 == 0 { r.reel.hits as i32 } else { -1 };
    let mut pips = |count: u32, of: u32, art: &[&str], from: i32, step: i32, tint: [u32; 3]| {
        for n in 0..of as i32 {
            let [face, light, low] = if n < count as i32 {
                tint
            } else if n == more && step > 0 {
                [0xFFD062, 0xFFF0AE, 0xCC8A34]
            } else { [0x6B5570, 0x857089, 0x574360] };
            c.stamp(from + n * step, y - 18, art, false, |l, _, _| {
                Some(match l {
                    'k' => DARK,
                    'h' => light,
                    'l' => low,
                    _ => face,
                })
            });
        }
    };
    pips(r.reel.hits, r.reel.needs(), &HIT, x - 6, 14, [0x86C566, 0xC2EB93, 0x4C8A50]);
    pips(r.reel.misses, MISSES_TO_LOSE, &MISS, x + long - 3, -11, [0xEC7867, 0xFFB39B, 0xAC4453]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ground::{WORLD_H, WORLD_W};
    use pup_shared::map::{Prop, TILE};

    pub(super) fn joined() -> App {
        let mut app = App::new(240, 140, 0);
        let welcome = ServerMsg::Welcome {
            id: 7,
            code: "ABCD".into(),
            server_ms: 1_000_000,
            raining: false,
            coins: 3,
            owned: vec![(0, 3)],
            log: vec![],
            bynames: vec![],
        };
        app.on_server(&welcome.encode(), 0.0);
        let (x, y) = app.scene.place.map.spawn;
        let motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
        let look = Look::default();
        for (id, name) in [(7, "Rex"), (8, "Bára \"B\"")] {
            let voice = Voice { kind: 1, pitch: 50, speed: 60, melody: 70 };
            let p = Player { id, who: id, name: name.into(), look, voice, profile: Profile::default(), motion, bobber: None };
            app.on_server(&ServerMsg::Player(p).encode(), 0.0);
        }
        app
    }

    pub(super) fn drain(app: &mut App) -> (Vec<ClientMsg>, Vec<String>) {
        let (mut sent, mut events) = (Vec::new(), Vec::new());
        while let Some(out) = app.next_out() {
            match out {
                OutMsg::Server(bytes) => sent.push(ClientMsg::decode(&bytes).unwrap()),
                OutMsg::Event(e) => events.push(e),
            }
        }
        (sent, events)
    }

    #[test]
    fn events_are_json() {
        let mut app = joined();
        let (_, events) = drain(&mut app);
        assert_eq!(
            events[0],
            r#"{"t":"welcome","id":7,"code":"ABCD","coins":3,"raining":false,"owned":[[0,3]],"log":[],"bynames":[]}"#
        );
        assert_eq!(events[2], r#"{"t":"player","id":8,"who":8,"name":"Bára \"B\"","me":false,"voice":[1,50,60,70],"byname":255,"smells":"Smells of Water","says":"","shows":[]}"#);
    }

    /// Whoever cannot use keys must never get stuck.
    #[test]
    fn there_is_a_way_out_of_every_place() {
        let mut app = joined();
        let home = app.scene.place.map.spawn;
        // Where one can walk to from the start, seen on every pixel.
        let (w, h) = (app.scene.place.map.w * TILE, app.scene.place.map.h * TILE);
        let mut seen = vec![false; (w * h) as usize];
        let mut stack = vec![home];
        seen[(home.1 * w + home.0) as usize] = true;
        while let Some((x, y)) = stack.pop() {
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let i = (ny * w + nx) as usize;
                if app.scene.place.map.walkable(nx, ny) && !seen[i] {
                    seen[i] = true;
                    stack.push((nx, ny));
                }
            }
        }
        let mut stuck = Vec::new();
        for y in (0..h).step_by(2) {
            for x in 0..w {
                if !seen[(y * w + x) as usize] || (x + y / 2) % 3 != 0 && app.scene.place.map.walkable(x + 4, y) {
                    continue;
                }
                // Out of the squares around is enough: the rest is connected.
                app.walk_to((x, y), |p| (p.0 - x).abs().max((p.1 - y).abs()) > 28);
                if app.path.is_empty() {
                    stuck.push((x, y));
                }
            }
        }
        assert!(stuck.is_empty(), "{} places, such as {:?}", stuck.len(), &stuck[..stuck.len().min(12)]);
    }

    #[test]
    fn walking_moves_the_pup_and_tells_the_server() {
        let mut app = joined();
        drain(&mut app);
        let start = app.mine().unwrap().y;
        app.set_keys(key::UP);
        for n in 1..=60 {
            app.frame(n as f64 * 16.0);
        }
        app.set_keys(0);
        for n in 61..=80 {
            app.frame(n as f64 * 16.0);
        }
        let walked = start - app.mine().unwrap().y;
        assert!((55.0..75.0).contains(&walked), "walked {walked}");
        let (sent, _) = drain(&mut app);
        assert!((8..=12).contains(&sent.len()), "{} messages", sent.len());
        let Some(ClientMsg::Move(last)) = sent.last() else { panic!() };
        assert_eq!((last.pose, last.dir), (Pose::Stand, Dir::Up));
        assert_eq!(last.y, app.mine().unwrap().y.round() as u16);
    }

    #[test]
    fn messages_do_not_slow_the_pup_down() {
        let walk = |messages: bool| {
            let mut app = joined();
            app.frame(16.0);
            let start = app.mine().unwrap().y;
            app.set_keys(key::UP);
            for n in 2..40 {
                if messages {
                    app.on_server(&ServerMsg::Moved(vec![]).encode(), n as f64 * 16.0 - 3.0);
                }
                app.frame(n as f64 * 16.0);
            }
            start - app.mine().unwrap().y
        };
        assert_eq!(walk(true), walk(false));
    }

    #[test]
    fn a_walking_pup_does_not_tremble_on_the_screen() {
        let mut app = joined();
        app.scene.resize(200, 120);
        let mut turns = 0;
        let (mut last, mut way) = (None, 0);
        app.set_keys(key::UP);
        for n in 1..90 {
            // Frames never come perfectly even.
            app.frame(n as f64 * 16.7 + (n % 3) as f64);
            let y = app.labels()[0][2];
            let step = y - last.replace(y).unwrap_or(y);
            let step = if step.abs() < 8 { 0 } else { step };
            if step != 0 {
                turns += (step.signum() == -way) as i32;
                way = step.signum();
            }
        }
        assert!(turns <= 1, "it went back and forth {turns} times");
    }

    #[test]
    fn the_world_scrolls_evenly_while_the_pup_walks() {
        let mut app = joined();
        app.scene.resize(200, 120);
        app.set_keys(key::UP);
        let (mut before, mut seen) = (app.corner().1, Vec::new());
        let mut now = 0.0;
        for n in 0..90 {
            let dt = [16.0, 17.0, 33.0, 8.0][n % 4];
            now += dt;
            app.frame(now);
            let y = app.corner().1;
            if n > 45 {
                seen.push((before - y) / dt as f32 * 1000.0);
            }
            before = y;
        }
        let walk = WALK_SPEED as f32;
        assert!(seen.iter().all(|v| (v - walk).abs() < 1.0), "scrolls with {seen:?} pixels per second");
    }

    #[test]
    fn a_pup_that_stops_rests_on_a_pixel() {
        let mut app = joined();
        app.set_keys(key::UP | key::RIGHT);
        (1..40).for_each(|n| app.frame(n as f64 * 16.7));
        assert_eq!(app.scene.walkers.len(), 1);
        app.set_keys(0);
        (40..160).for_each(|n| app.frame(n as f64 * 16.7));
        let a = app.mine().unwrap();
        assert_eq!((a.x.fract(), a.y.fract()), (0.0, 0.0));
        assert_eq!((a.x as u16, a.y as u16), (app.sent.x, app.sent.y));
        assert!(app.scene.walkers.is_empty());
        assert_eq!(app.corner().1.fract(), 0.0);
    }

    #[test]
    fn everybody_smells_of_the_last_fish() {
        let mut app = joined();
        drain(&mut app);
        app.on_server(&ServerMsg::Caught { id: 8, species: 0, size_mm: 90, shiny: false }.encode(), 1.0);
        let smells = format!("\"smells\":\"Smells of {}\"", byname::smell(0));
        let (_, events) = drain(&mut app);
        assert!(events.iter().any(|e| e.contains("\"t\":\"caught\"") && e.contains(&smells)), "{events:?}");
        let what = byname::Earned { row: byname::SMELLS, ms: 5, friend: String::new() };
        app.on_server(&ServerMsg::Earned { id: 8, what }.encode(), 2.0);
        let (_, events) = drain(&mut app);
        assert!(events[0].contains(&format!("Smells of {}", byname::smell(0))), "{events:?}");
    }

    #[test]
    fn others_walk_evenly_when_messages_come_unevenly() {
        let mut app = joined();
        let mut other = Player { id: 9, ..app.mine().unwrap().player.clone() };
        app.on_player(other.clone());
        let mut rng = pup_shared::rng::Rng::new(3);
        // Steps are made every 100 ms and arrive up to 90 ms late.
        let start = other.motion.x;
        let mut post: Vec<(f64, u16)> =
            (1..30).map(|n| (n as f64 * 100.0 + rng.below(90) as f64, start + n * 7)).collect();
        post.reverse();
        let (mut slowest, mut fastest) = (f32::MAX, 0.0f32);
        for n in 1..180 {
            let now = n as f64 * 16.0;
            while post.last().is_some_and(|p| p.0 <= now) {
                other.motion.x = post.pop().unwrap().1;
                app.on_server(&ServerMsg::Moved(vec![(9, other.motion)]).encode(), now);
            }
            let before = app.actors[&9].x;
            app.frame(now);
            let speed = (app.actors[&9].x - before) / 0.016;
            if (60..180).contains(&n) {
                (slowest, fastest) = (slowest.min(speed), fastest.max(speed));
            }
        }
        assert!(slowest > 35.0 && fastest < 115.0, "between {slowest} and {fastest} pixels per second");
    }

    #[test]
    fn a_touched_key_does_not_end_the_fishing() {
        let mut app = joined();
        app.frame(16.0);
        let m = app.mine().unwrap().player.motion;
        let float = (m.x, m.y - 60);
        app.cast((float.0 as i32, float.1 as i32));
        app.on_server(&ServerMsg::Bobber { id: 7, at: Some(float) }.encode(), 20.0);
        let mut n = 1;
        let mut frames = |app: &mut App, keys: u8, count: usize| {
            app.set_keys(keys);
            for _ in 0..count {
                n += 1;
                app.frame(n as f64 * 16.0);
            }
        };
        frames(&mut app, 0, 60);
        let ahead = app.ahead;
        // A touch, and then some steps away from the water.
        for count in [1, 15] {
            frames(&mut app, key::DOWN, count);
            assert!(app.mine().unwrap().y > m.y as f32);
            assert!(app.float_near().is_some(), "{count} frames");
            frames(&mut app, 0, 30);
            let now = app.mine().unwrap().player.motion;
            assert_eq!((now.pose, now.dir), (Pose::Sit, Dir::Up), "back to fishing after {count} frames");
            assert!((app.ahead.1 - ahead.1).abs() < 8.0, "the view stays at the float");
        }
        // Who goes on walking goes away.
        frames(&mut app, key::DOWN, 20);
        assert!(app.float_near().is_none());
        frames(&mut app, 0, 5);
        assert_eq!(app.mine().unwrap().player.motion.pose, Pose::Stand);
    }

    #[test]
    fn clicking_far_water_walks_there_and_casts() {
        let mut app = joined();
        app.frame(16.0);
        drain(&mut app);
        // The deep water off the end of the south dock.
        let (x, y) = (app.scene.place.map.spawn.0, 1216);
        let cam = app.corner();
        app.click(x as f32 - cam.0, y as f32 - cam.1);
        let mut casts = Vec::new();
        for n in 1..1_200 {
            app.frame(16.0 + n as f64 * 16.0);
            casts.extend(drain(&mut app).0.into_iter().filter(|m| matches!(m, ClientMsg::Cast { .. })));
        }
        assert_eq!(casts, [ClientMsg::Cast { x: x as u16, y: y as u16 }]);
        assert_eq!(app.mine().unwrap().player.motion.pose, Pose::Sit);
    }

    #[test]
    fn clicking_a_cushion_sits_down_on_it() {
        let mut app = joined();
        let seat = app.scene.place.map.objects.iter().find(|o| o.kind == Prop::Cushion).map(|o| (o.x, o.y)).unwrap();
        app.look_at(seat.0 as f32, seat.1 as f32);
        let cam = app.corner();
        app.click(seat.0 as f32 - cam.0, (seat.1 - 3) as f32 - cam.1);
        for n in 1..4_000 {
            app.frame(n as f64 * 16.0);
            if app.path.is_empty() {
                break;
            }
        }
        let a = app.mine().unwrap();
        assert_eq!(a.player.motion.pose, Pose::Sit);
        assert!((a.x - seat.0 as f32).abs() < 3.0 && (a.y - seat.1 as f32).abs() < 5.0);
    }

    #[test]
    fn a_new_board_seats_its_owner_and_shows_the_moves() {
        let mut app = joined();
        app.frame(16.0);
        let (x, y) = app.scene.place.map.spawn;
        let state = State::new(pup_shared::toys::CHESS).unwrap();
        let mut board = Placed { owner: 7, x: x as u16, y: y as u16 - 20, state };
        app.on_server(&ServerMsg::Toy(board.clone()).encode(), 20.0);
        let mut sent = Vec::new();
        for n in 1..200 {
            app.frame(20.0 + n as f64 * 16.0);
            sent.extend(drain(&mut app).0);
        }
        assert!(matches!(sent.last(), Some(ClientMsg::UseToy { owner: 7, act: Act::Sit(_) })), "{sent:?}");
        assert_eq!(app.mine().unwrap().player.motion.pose, Pose::Sit);

        let State::Table(t) = &mut board.state else { panic!() };
        t.seats = [7, 8];
        app.on_server(&ServerMsg::Toy(board).encode(), 4_000.0);
        assert_eq!(app.toy_moves(7, 52), [44, 36]);
        assert!(app.toy_moves(8, 52).is_empty());
        let (_, events) = drain(&mut app);
        assert!(events.iter().any(|e| e.contains("\"seats\":[7,8]")), "{events:?}");
        app.on_server(&ServerMsg::ToyGone(7).encode(), 4_100.0);
        assert!(app.toys.is_empty());
    }

    /// Next to a stone, where only a narrow way leads to the seat.
    #[test]
    fn a_guest_sits_down_right_at_the_board() {
        for from in [(974, 1616), (884, 1576), (914, 1651)] {
            let mut app = joined();
            let a = app.mine_mut().unwrap();
            (a.x, a.y) = (from.0 as f32, from.1 as f32);
            app.frame(16.0);
            let state = State::new(pup_shared::toys::CHESS).unwrap();
            let mut board = Placed { owner: 8, x: 925, y: 1613, state };
            let State::Table(t) = &mut board.state else { panic!() };
            t.seats = [8, 0];
            let seat = board.seat(1);
            app.on_server(&ServerMsg::Toy(board).encode(), 20.0);
            app.use_toy(8);
            for n in 1..400 {
                app.frame(20.0 + n as f64 * 16.0);
            }
            let a = app.mine().unwrap();
            assert_eq!(a.player.motion.pose, Pose::Sit, "from {from:?}");
            assert!((a.x - seat.0 as f32).abs() + (a.y - seat.1 as f32).abs() < 4.0, "at {:?}, not {seat:?}", (a.x, a.y));
        }
    }

    /// Pups get to where the player clicks, from anywhere to anywhere.
    #[test]
    fn walking_by_click_arrives() {
        let mut app = joined();
        let mut rng = pup_shared::rng::Rng::new(4);
        let mut now = 0.0;
        let (mut tries, mut stuck) = (0, Vec::new());
        while tries < 150 {
            let to = (rng.below(WORLD_W as u32) as i32, rng.below(WORLD_H as u32) as i32);
            if !app.scene.place.map.walkable(to.0, to.1) {
                continue;
            }
            tries += 1;
            let a = app.mine().unwrap();
            let from = (a.x as i32, a.y as i32);
            app.look_at(to.0 as f32, to.1 as f32);
            let cam = app.corner();
            app.click(to.0 as f32 - cam.0, to.1 as f32 - cam.1);
            let end = app.path.first().copied().unwrap_or(from);
            for _ in 0..3000 {
                now += 16.0;
                app.now = now;
                app.walk(0.016);
                if app.path.is_empty() {
                    break;
                }
            }
            let a = app.mine().unwrap();
            if (a.x - end.0 as f32).abs() + (a.y - end.1 as f32).abs() > 6.0 {
                stuck.push((from, to, (a.x, a.y)));
                let a = app.mine_mut().unwrap();
                (a.x, a.y) = (to.0 as f32, to.1 as f32);
            }
        }
        assert!(stuck.is_empty(), "{} of {tries} got stuck: {stuck:?}", stuck.len());
    }

    #[test]
    fn a_bite_leads_to_the_minigame() {
        let mut app = joined();
        app.on_server(&ServerMsg::Bobber { id: 7, at: Some((700, 700)) }.encode(), 10.0);
        app.on_server(&ServerMsg::Bite { seed: 5, rarity: 0, shadow: 6, stray: None }.encode(), 20.0);
        drain(&mut app);
        app.act();
        app.frame(520.0);
        app.act();
        let (sent, _) = drain(&mut app);
        assert_eq!(sent, [ClientMsg::StartReel, ClientMsg::Tap { t_ms: 500 }]);
        app.on_server(&ServerMsg::Caught { id: 7, species: 3, size_mm: 400, shiny: false }.encode(), 600.0);
        app.frame(520.0 + CALM_MS as f64);
        assert!(app.reeling.is_none());
        let (_, events) = drain(&mut app);
        assert!(events.iter().any(|e| e.contains("\"first\":true")), "{events:?}");
        app.frame(900.0);
    }

    /// The fish that wins is the one that swims off with the float, and is not
    /// seen twice.
    #[test]
    fn a_fish_that_wins_takes_the_float_from_the_line() {
        use pup_shared::drift::Run;
        let mut app = joined();
        let line = Some((752, 1210));
        app.on_server(&ServerMsg::Bobber { id: 8, at: line }.encode(), 0.0);
        app.on_server(&ServerMsg::Hooked { id: 8, fish: Some((4, 20)) }.encode(), 100.0);
        app.frame(900.0);
        assert!(app.actors[&8].hook.is_some());
        let run = Run { at: (752, 1210), since: app.server_ms(), dash: true };
        let stray = Stray { who: 8, name: "Bára".into(), color: 0xFF0000, rarity: 4, shadow: 20, run, held: None };
        app.on_server(&ServerMsg::Strays(vec![stray]).encode(), 1000.0);
        let a = &app.actors[&8];
        assert!(a.hook.is_none() && a.fled.as_ref().is_some_and(|f| f.shadow == 0));
        app.frame(4000.0);
        let view = app.stray_view(&app.strays[0], app.server_ms());
        assert!(view.swims && view.shadow == 20 && view.wake.len() > 50);
        // On an isle there are none.
        app.enter(8, "Bára".into(), String::new(), false, &pup_shared::isle::Isle::new(0).to_bytes());
        assert!(app.strays.is_empty());
    }

    /// A click on a float that swims around casts right beside it, wherever it is
    /// once the pup is there.
    #[test]
    fn clicking_a_lost_float_goes_after_it() {
        use pup_shared::drift::Run;
        let mut app = joined();
        // It is somewhere on its way, far from the spawn.
        let run = Run { at: (960, 1312), since: 0, dash: false };
        let stray = Stray { who: 8, name: "Bára".into(), color: 0xFF0000, rarity: 4, shadow: 20, run, held: None };
        app.on_server(&ServerMsg::Strays(vec![stray]).encode(), 0.0);
        let mut now = 16.0;
        app.frame(now);
        let spot = app.strays[0].1.at(app.server_ms());
        app.look_at(spot.x, spot.y);
        let cam = app.corner();
        app.click(spot.x - cam.0, spot.y - cam.1);
        assert_eq!(app.chase, Some(8));
        drain(&mut app);
        let cast = loop {
            now += 16.0;
            app.frame(now);
            assert!(now < 120_000.0, "it never cast");
            if let Some(ClientMsg::Cast { x, y }) = drain(&mut app).0.iter().find(|m| matches!(m, ClientMsg::Cast { .. })) {
                break (*x as f32, *y as f32);
            }
        };
        let spot = app.strays[0].1.at(app.server_ms());
        assert!((spot.x - cast.0).hypot(spot.y - cast.1) < 20.0, "{cast:?} is not beside {spot:?}");
        // While its own float is gone the pup has a cork, and the bite says whose
        // fish it is.
        drain(&mut app);
        app.on_server(&ServerMsg::Bite { seed: 5, rarity: 4, shadow: 20, stray: Some((8, 1)) }.encode(), now);
        assert!(drain(&mut app).1.iter().any(|e| e.contains(r#""whose":8,"name":"Bára""#)));
        app.act();
        assert_eq!(app.reeling.as_ref().unwrap().reel.swing().half_width, 140);
    }

    /// After the last hit the water is still, also when the answer came at once,
    /// and then something rarer may take the line.
    #[test]
    fn it_pulls_again() {
        let gold = |reel: &Reel| {
            let swing = reel.swing();
            (0..swing.period_ms).min_by_key(|&t| swing.marker(t).abs_diff(swing.centre)).unwrap() as f64
        };
        let mut app = joined();
        app.on_server(&ServerMsg::Bobber { id: 7, at: Some((700, 700)) }.encode(), 10.0);
        app.on_server(&ServerMsg::Bite { seed: 5, rarity: 0, shadow: 6, stray: None }.encode(), 20.0);
        app.act();
        let mut mine = Reel::new(5, 0);
        let hit = 20.0 + gold(&mine);
        mine.tap(gold(&mine) as u32);
        app.frame(hit);
        app.act();
        drain(&mut app);
        app.on_server(&ServerMsg::Hooked { id: 7, fish: Some((1, 9)) }.encode(), hit + 40.0);
        assert!(!drain(&mut app).1.iter().any(|e| e.contains("pulls")), "too early");
        // What is not about the fish does not wait.
        app.on_server(&ServerMsg::Refused("Elsewhere".into()).encode(), hit + 50.0);
        assert!(drain(&mut app).1.iter().any(|e| e.contains("refused")));
        app.frame(hit + CALM_MS as f64 + 1.0);
        assert!(drain(&mut app).1.iter().any(|e| e.contains("pulls")));
        // No tap counts while the float is under.
        app.act();
        app.frame(hit + 600.0);
        app.act();
        assert_eq!(drain(&mut app).0, []);
        mine.pulls_again(1);
        let up = app.reeling.as_ref().unwrap().swing_from;
        assert_eq!(up, hit + (CALM_MS + DIVE_MS) as f64);
        app.frame(up + gold(&mine));
        app.act();
        assert_eq!(drain(&mut app).0, [ClientMsg::Tap { t_ms: gold(&mine) as u16 }]);
        // It cannot pull a third time, so nothing waits any more.
        app.on_server(&ServerMsg::Caught { id: 7, species: 3, size_mm: 400, shiny: false }.encode(), up + gold(&mine) + 30.0);
        assert!(app.reeling.is_none() && app.mine().unwrap().hook.is_none());
    }

    #[test]
    fn a_catch_under_the_whale_has_an_answer() {
        use pup_shared::whale;
        use fish::time::{DAY, DUSK, NIGHT};
        let (x, y) = whale::waters()[0];
        // At noon or a little later.
        let noon = (1_800_000_000_000u64..).step_by(1000).find(|t| rules::minute_of_day(*t) == 720).unwrap();
        let over = (noon..).step_by(100).find(|t| whale::over(*t, x, y)).unwrap();
        let mut app = joined();
        app.clock = (over, 0.0);
        assert_eq!(app.hours(), DAY);
        app.on_server(&ServerMsg::Bobber { id: 7, at: Some((x as u16, y as u16)) }.encode(), 10.0);
        assert_eq!(app.hours(), DUSK | NIGHT);
        let of = |awake: u8, asleep: u8| fish::species_of(0).iter().position(|s| s.times & awake != 0 && s.times & asleep == 0).unwrap() as u16;
        let mut catch = |species: u16| {
            app.on_server(&ServerMsg::Bite { seed: 5, rarity: 0, shadow: 6, stray: None }.encode(), 20.0);
            drain(&mut app);
            app.on_server(&ServerMsg::Caught { id: 7, species, size_mm: 400, shiny: false }.encode(), 30.0);
            drain(&mut app).1.concat()
        };
        let events = catch(of(NIGHT, DAY));
        assert!(events.contains("\"hour\":3") && events.contains("\"t\":\"whale\""), "{events}");
        // One that is awake at noon is nothing special.
        assert!(!catch(of(DAY, 0)).contains("\"hour\""));
        assert_eq!(app.answers.len(), 2);
    }
}
