//! The running game in the browser: who is where, what the player does, and
//! what the page needs to know. It never calls JavaScript; the page passes
//! input in and collects messages and events with `next_out`.

use crate::art_fish;
use crate::art_pup::{self, Frame};
use crate::art_toys::{self, Moment};
use crate::canvas::Canvas;
use crate::scene::{LineView, Prize, PupView, Scene, ToyView, View};
use pup_shared::look::{Look, Slot};
use pup_shared::map::{CAST_RANGE, H, Prop, TILE, W};
use pup_shared::proto::{ClientMsg, Dir, LogEntry, Motion, Player, Pose, ServerMsg, VERSION, WALK_SPEED};
use pup_shared::reel::{BAR, HITS_TO_LAND, MISSES_TO_LOSE, Reel, Step};
use pup_shared::toys::{Act, Board, EMPTY, NEAR, Outcome, Placed, State};
use pup_shared::voice::Voice;
use pup_shared::{fish, rules};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt::Write;

const SEND_EVERY_MS: f64 = 100.0;
/// How far behind the last message other pups are drawn.
const BEHIND_SECS: f32 = 0.2;
const PRIZE_MS: f64 = 2600.0;
const EMOTE_MS: f64 = 3200.0;
const MARK_MS: f64 = 700.0;
/// The line comes out with a fish, and flies out again after this time.
const RECAST_MS: f64 = 1500.0;
/// The mouth opens and closes this often while a pup talks.
const SYLLABLE_MS: u64 = 95;
/// Paths are searched on a grid of this many pixels.
const GRID: i32 = 8;
/// The middle of the lake, which the start screen looks at.
const LAKE: (f32, f32) = (770.0, 515.0);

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
}

struct Reeling {
    reel: Reel,
    swing_from: f64,
    /// Whether the last tap hit, and when it was.
    last: Option<(bool, f64)>,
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
    raining: bool,
    rain: f32,
    keys: u8,
    path: Vec<(i32, i32)>,
    cast_after: Option<(i32, i32)>,
    /// The seat the player walks to, and where to look from there.
    sit_after: Option<((i32, i32), Dir)>,
    /// The toy the player walks to, by its owner, and the seat there.
    use_after: Option<(u32, Option<u8>)>,
    /// Where the player clicked, and when.
    mark: Option<((i32, i32), f64)>,
    sent: Motion,
    sent_at: f64,
    bite: Option<u32>,
    reeling: Option<Reeling>,
    camera: (f32, f32),
    /// The camera's place in whole pixels, seen from the player. Rounding the
    /// two apart would make the pup tremble on the screen while it walks.
    lead: (i32, i32),
    /// For every point of the grid whether a pup can stand there, and whether
    /// it can go on to the point below.
    walk_grid: Vec<(bool, bool)>,
    log: HashMap<u16, LogEntry>,
    pub owned: HashSet<(u8, u8)>,
    pub coins: u32,
    fish_art: HashMap<u16, Canvas>,
    out: VecDeque<OutMsg>,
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
        let (gw, gh) = (W * TILE / GRID, H * TILE / GRID);
        let walk_grid = (0..gw * gh)
            .map(|i| {
                let (x, y) = (i % gw * GRID + GRID / 2, i / gw * GRID + GRID / 2);
                // Some things are so low that they fit between two points.
                let open = scene.map.walkable(x, y);
                (open, open && [2, 4, 6].iter().all(|d| scene.map.walkable(x, y + d)))
            })
            .collect();
        let camera = LAKE;
        App {
            scene,
            now: 0.0,
            drawn: 0.0,
            clock: (unix_ms, 0.0),
            actors: BTreeMap::new(),
            toys: BTreeMap::new(),
            me: None,
            raining: false,
            rain: 0.0,
            keys: 0,
            path: Vec::new(),
            cast_after: None,
            sit_after: None,
            use_after: None,
            mark: None,
            sent: Motion::default(),
            sent_at: 0.0,
            bite: None,
            reeling: None,
            camera,
            lead: (0, 0),
            walk_grid,
            log: HashMap::new(),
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

    fn sound(&mut self, name: &str) {
        self.event("sound", &format!("\"name\":\"{name}\""));
    }

    pub fn hello(&mut self, code: &str, name: &str) {
        self.tell_server(ClientMsg::Hello { version: VERSION, code: code.into(), name: name.into() });
    }

    pub fn say(&mut self, text: &str) {
        self.tell_server(ClientMsg::Chat(text.into()));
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

    /// How warm the place is, how near the fire and how near the star whale.
    pub fn surroundings(&self) -> [f32; 3] {
        let at = self.mine().map_or(self.scene.map.spawn, |a| (a.x as i32, a.y as i32));
        self.scene.surroundings(at, self.server_ms())
    }

    /// The connection was lost; the page will say hello again.
    pub fn disconnected(&mut self) {
        self.me = None;
        self.actors.clear();
        self.toys.clear();
        self.bite = None;
        self.reeling = None;
        self.stop_plans();
    }

    fn stop_plans(&mut self) {
        self.path.clear();
        self.cast_after = None;
        self.sit_after = None;
        self.use_after = None;
    }

    pub fn on_server(&mut self, frame: &[u8], now: f64) {
        self.now = now;
        let Some(msg) = ServerMsg::decode(frame) else { return };
        match msg {
            ServerMsg::Welcome { id, code, server_ms, raining, coins, owned, log } => {
                self.disconnected();
                self.me = Some(id);
                self.clock = (server_ms, now);
                self.raining = raining;
                self.coins = coins;
                self.owned = owned.iter().copied().collect();
                self.log = log.iter().map(|e| (e.species, *e)).collect();
                let fields = format!(
                    "\"id\":{id},\"code\":{},\"coins\":{coins},\"raining\":{raining},\"owned\":{},\"log\":{}",
                    json(&code),
                    list(&owned, |(slot, row)| format!("[{slot},{row}]")),
                    list(&log, |e| format!("[{},{},{},{}]", e.species, e.count, e.best_mm, e.shinies)),
                );
                self.event("welcome", &fields);
            }
            ServerMsg::Refused(why) => self.event("refused", &format!("\"text\":{}", json(&why))),
            ServerMsg::Player(p) => self.on_player(p),
            ServerMsg::Left(id) => {
                self.actors.remove(&id);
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
                self.sent = motion;
                if let Some(a) = self.mine_mut() {
                    a.player.motion = motion;
                    (a.x, a.y) = (motion.x as f32, motion.y as f32);
                }
            }
            ServerMsg::Bobber { id, at } => {
                if let Some(a) = self.actors.get_mut(&id) {
                    a.player.bobber = at;
                    a.cast_at = now;
                }
                if Some(id) == self.me {
                    self.bite = None;
                    self.reeling = None;
                    self.sound(if at.is_some() { "cast" } else { "pull" });
                    self.event("line", &format!("\"out\":{}", at.is_some()));
                }
            }
            ServerMsg::Bite { seed } => {
                self.bite = Some(seed);
                self.sound("bite");
                self.event("bite", "");
            }
            ServerMsg::BiteOver => {
                self.bite = None;
                self.reeling = None;
                self.event("biteover", "");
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
            ServerMsg::Emote { id, emote } => {
                if let Some(a) = self.actors.get_mut(&id) {
                    a.emote = Some((emote, now + EMOTE_MS));
                }
            }
            ServerMsg::Weather { raining } => {
                self.raining = raining;
                self.event("weather", &format!("\"raining\":{raining}"));
            }
            ServerMsg::Notice(text) => self.event("notice", &format!("\"text\":{}", json(&text))),
            ServerMsg::Toy(placed) => self.on_toy(placed),
            ServerMsg::ToyGone(owner) => {
                self.toys.remove(&owner);
                self.event("toygone", &format!("\"owner\":{owner}"));
            }
        }
    }

    fn on_player(&mut self, p: Player) {
        let me = Some(p.id) == self.me;
        let fields = format!(
            "\"id\":{},\"name\":{},\"me\":{me},\"voice\":{}",
            p.id,
            json(&p.name),
            list(p.voice.to_bytes(), |n| n.to_string()),
        );
        if let Some(a) = self.actors.get_mut(&p.id) {
            if a.player.look != p.look {
                a.art.clear();
            }
            a.player.name = p.name;
            a.player.look = p.look;
            a.player.voice = p.voice;
        } else {
            if me {
                self.sent = p.motion;
                self.look_at(p.motion.x as f32, p.motion.y as f32);
            }
            let (x, y) = (p.motion.x as f32, p.motion.y as f32);
            // Whoever is already fishing threw the line out long ago.
            let cast_at = self.now - 60_000.0;
            let dir = p.motion.dir;
            let actor = Actor { x, y, speed: 0.0, dir, art: HashMap::new(), emote: None, prize: None, cast_at, talks: 0.0, player: p };
            self.actors.insert(actor.player.id, actor);
        }
        self.event("player", &fields);
    }

    fn on_caught(&mut self, id: u32, species: u16, size_mm: u16, shiny: bool) {
        let now = self.now;
        if let Some(a) = self.actors.get_mut(&id) {
            a.prize = Some((species, now));
            a.cast_at = now + RECAST_MS;
        }
        let mut fields =
            format!("\"id\":{id},\"species\":{species},\"size\":{size_mm},\"shiny\":{shiny}");
        if Some(id) == self.me {
            self.bite = None;
            self.reeling = None;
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
                rules::value(&rules::Catch { species, size_mm, shiny }),
            );
            let rare = fish::get(species).is_some_and(|s| s.rarity >= fish::Rarity::Rare);
            self.sound(if rare || shiny { "rare" } else { "catch" });
        }
        self.event("caught", &fields);
    }

    // --- input -------------------------------------------------------------

    pub fn set_keys(&mut self, keys: u8) {
        self.keys = keys;
        if keys != 0 {
            self.stop_plans();
        }
    }

    /// Space or a tap on the button: reel if something bites, else cast.
    pub fn act(&mut self) {
        if let Some(r) = &mut self.reeling {
            let t_ms = (self.now - r.swing_from).max(0.0) as u32;
            // Compare exactly what the server will see.
            let t_ms = t_ms.min(u16::MAX as u32);
            let step = r.reel.tap(t_ms);
            r.swing_from = self.now;
            r.last = Some((matches!(step, Step::Hit | Step::Landed(_)), self.now));
            self.tell_server(ClientMsg::Tap { t_ms: t_ms as u16 });
            match step {
                Step::Hit => self.sound("hit"),
                Step::Miss => self.sound("miss"),
                Step::Landed(_) => self.reeling = None,
                Step::Lost => {
                    self.reeling = None;
                    self.sound("miss");
                }
            }
        } else if let Some(seed) = self.bite.take() {
            self.reeling = Some(Reeling { reel: Reel::new(seed), swing_from: self.now, last: None });
            self.tell_server(ClientMsg::StartReel);
            self.sound("reel");
            self.event("reel", "");
        } else if self.mine().is_some_and(|a| a.player.bobber.is_none()) {
            self.cast_ahead();
        }
    }

    pub fn pull_in(&mut self) {
        if self.mine().is_some_and(|a| a.player.bobber.is_some()) {
            self.tell_server(ClientMsg::PullIn);
        }
    }

    pub fn toggle_sit(&mut self) {
        self.stop_plans();
        if let Some(a) = self.mine_mut() {
            let m = &mut a.player.motion;
            m.pose = if m.pose == Pose::Sit { Pose::Stand } else { Pose::Sit };
        }
    }

    /// Casts towards where the pup looks, or to any water nearby.
    fn cast_ahead(&mut self) {
        let Some(a) = self.mine() else { return };
        let from = (a.x as i32, a.y as i32);
        let looking: f32 = match a.player.motion.dir {
            Dir::Right => 0.0,
            Dir::Down => 90.0,
            Dir::Left => 180.0,
            Dir::Up => 270.0,
        };
        // Straight ahead first, then further and further to both sides.
        let turns = (0..=16).map(|n| if n % 2 == 0 { n / 2 } else { -(n + 1) / 2 } as f32 * 22.5);
        let spot = turns
            .map(|turn| (looking + turn).to_radians())
            .flat_map(|angle| {
                [64.0, 76.0, 52.0, 40.0, 28.0].map(|far| {
                    (from.0 + (angle.cos() * far) as i32, from.1 + (angle.sin() * far) as i32)
                })
            })
            .find(|&to| self.scene.map.cast_zone(from, to).is_some());
        match spot {
            Some(to) => self.cast(to),
            None => self.event("notice", "\"text\":\"There is no water close enough. Walk to the lake first.\""),
        }
    }

    fn cast(&mut self, to: (i32, i32)) {
        let Some(a) = self.mine_mut() else { return };
        let (dx, dy) = (to.0 as f32 - a.x, to.1 as f32 - a.y);
        a.player.motion.dir = facing(dx, dy);
        a.player.motion.pose = Pose::Sit;
        self.send_motion();
        self.tell_server(ClientMsg::Cast { x: to.0 as u16, y: to.1 as u16 });
    }

    /// A click on the world, in screen pixels of the game.
    pub fn click(&mut self, sx: i32, sy: i32) {
        if self.bite.is_some() || self.reeling.is_some() {
            return self.act();
        }
        let Some(a) = self.mine() else { return };
        let from = (a.x as i32, a.y as i32);
        let cam = self.scene.camera(self.centre());
        let to = (sx + cam.0, sy + cam.1);
        self.stop_plans();
        if let Some(owner) = self.toy_at(to) {
            return self.use_toy(owner);
        }
        if self.scene.map.cast_zone(from, to).is_some() {
            self.cast(to);
        } else if self.scene.map.tile_at(to.0, to.1).is_water() {
            // Too far: walk to the closest place that can reach it.
            self.walk_to(from, |p| {
                let (dx, dy) = (p.0 - to.0, p.1 - to.1);
                dx * dx + dy * dy < (CAST_RANGE - 12).pow(2)
            });
            if self.path.is_empty() {
                self.event("notice", "\"text\":\"The line does not reach that far from any shore.\"");
            } else {
                self.cast_after = Some(to);
            }
        } else {
            let seat = self.free_seat(to);
            let to = seat.map_or(to, |s| s.0);
            if self.walk_right_to(from, to) {
                self.mark = Some((to, self.now));
                self.sit_after = seat;
            } else if let Some(&end) = self.path.first() {
                self.mark = Some((end, self.now));
            }
        }
        self.straighten(from);
    }

    /// The cushion or bench at a point if nobody sits there: where to sit on
    /// it, and which way to look.
    fn free_seat(&self, (x, y): (i32, i32)) -> Option<((i32, i32), Dir)> {
        let map = &self.scene.map;
        let seat = map.objects.iter().find(|o| {
            let up = if o.kind == Prop::MoonBench { 24 } else { 12 };
            matches!(o.kind, Prop::Cushion | Prop::MoonBench)
                && (x - o.x).abs() < 14
                && (-up..5).contains(&(y - o.y))
        })?;
        let at = (seat.x, seat.y - 2);
        let taken = self.actors.iter().any(|(id, a)| {
            Some(*id) != self.me && (a.x as i32 - at.0).abs() < 9 && (a.y as i32 - at.1).abs() < 9
        });
        let fire = map.objects.iter().find(|o| {
            o.kind == Prop::Fire && (o.x - at.0).abs() < 80 && (o.y - at.1).abs() < 80
        });
        let dir = match fire {
            Some(f) if seat.kind == Prop::Cushion => facing((f.x - at.0) as f32, (f.y - at.1) as f32),
            _ => Dir::Down,
        };
        (!taken).then_some((at, dir))
    }

    /// Whether a pup can walk from `a` straight to `b`, with a pixel to spare.
    fn clear_way(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        (1..=steps).all(|n| {
            let (x, y) = (a.0 + (b.0 - a.0) * n / steps, a.1 + (b.1 - a.1) * n / steps);
            [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().all(|d| self.scene.map.walkable(x + d.0, y + d.1))
        })
    }

    /// Leaves out every point of the path that can be passed in a straight
    /// line, so that pups do not walk along the grid.
    fn straighten(&mut self, from: (i32, i32)) {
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
    /// 2 cast, 3 sit down, 4 use a toy.
    pub fn pointing(&self, sx: i32, sy: i32) -> u32 {
        let cam = self.scene.camera(self.centre());
        let to = (sx + cam.0, sy + cam.1);
        if self.mine().is_none() {
            0
        } else if self.toy_at(to).is_some() {
            4
        } else if self.free_seat(to).is_some() {
            3
        } else if self.scene.map.tile_at(to.0, to.1).is_water() {
            2
        } else {
            self.scene.map.walkable(to.0, to.1) as u32
        }
    }

    /// Finds the shortest way to the first place where `done` holds.
    fn walk_to(&mut self, from: (i32, i32), done: impl Fn((i32, i32)) -> bool) {
        let (gw, gh) = (W * TILE / GRID, H * TILE / GRID);
        let middle = |i: i32| (i % gw * GRID + GRID / 2, i / gw * GRID + GRID / 2);
        let start = from.1 / GRID * gw + from.0 / GRID;
        let mut came = vec![-1; (gw * gh) as usize];
        came[start as usize] = start;
        let mut queue = VecDeque::from([start]);
        self.path.clear();
        while let Some(i) = queue.pop_front() {
            if i != start && done(middle(i)) {
                let mut at = i;
                while at != start {
                    self.path.push(middle(at));
                    at = came[at as usize];
                }
                return;
            }
            let (x, y) = (i % gw, i / gw);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (x + dx, y + dy);
                if !(0..gw).contains(&nx) || !(0..gh).contains(&ny) {
                    continue;
                }
                let free = |x: i32, y: i32| self.walk_grid[(y * gw + x) as usize].0;
                let down = |x: i32, y: i32| self.walk_grid[(y * gw + x) as usize].1;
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

    // --- toys ----------------------------------------------------------------

    fn on_toy(&mut self, placed: Placed) {
        let (owner, now) = (placed.owner, self.now);
        let heard = self.far_from(placed.x as f32, placed.y as f32) < 240.0;
        let (x, y) = (placed.x as f32, placed.y as f32);
        let old = self.toys.get_mut(&owner).filter(|t| t.placed.state.kind() == placed.state.kind());
        // Whatever moves without a jump goes on from where it was.
        let near = |t: &&mut Toy| (t.x - x).hypot(t.y - y) < 160.0;
        let Some(toy) = old.filter(near) else {
            // Long past, so that the dice do not roll by themselves.
            let since = now - 60_000.0;
            let toy = Toy { x, y, speed: 0.0, turned: 0.0, since, placed };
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
        let ball = toy.placed.state == State::Ball;
        if let Some(name) = sound.filter(|_| heard) {
            self.sound(name);
        }
        if !ball {
            self.tell_toy(owner);
        }
    }

    /// Tells the page all about a toy.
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
        self.toys.values().filter(hit).max_by_key(|t| t.y as i32).map(|t| t.placed.owner)
    }

    pub fn put_toy(&mut self, kind: u8) {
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

    /// Plans the way to a point, with the last steps to the very pixel.
    /// Returns whether the point can be reached.
    fn walk_right_to(&mut self, from: (i32, i32), to: (i32, i32)) -> bool {
        // The map is looked at in steps of GRID, so the last bit is walked
        // straight, from the first point where nothing is in the way.
        let mut goal = std::mem::take(&mut self.path);
        goal.clear();
        let (gw, gh) = (W * TILE / GRID, H * TILE / GRID);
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
        let State::Table(_) = &toy.placed.state else {
            if let Some(a) = self.mine_mut() {
                a.player.motion.dir = facing(tx - a.x, ty - a.y);
            }
            self.send_motion();
            return if kind == pup_shared::toys::BOOMBOX {
                self.event("toyopen", &format!("\"owner\":{owner}"));
            } else {
                self.act_on_toy(owner, Act::Touch);
            };
        };
        let Some(seat) = seat else { return };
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
        let until = self.now + ms;
        if let Some(a) = self.actors.get_mut(&id) {
            a.talks = until;
        }
    }

    fn roll_balls(&mut self, dt: f32) {
        for t in self.toys.values_mut().filter(|t| t.placed.state == State::Ball) {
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
        let Some(a) = self.me.and_then(|id| self.actors.get_mut(&id)) else { return };
        let held = |k: u8| (self.keys & k != 0) as i32 as f32;
        let mut go = (held(key::RIGHT) - held(key::LEFT), held(key::DOWN) - held(key::UP));
        if go == (0.0, 0.0)
            && let Some(&(tx, ty)) = self.path.last()
        {
            go = (tx as f32 - a.x, ty as f32 - a.y);
            if go.0.abs() < 2.0 && go.1.abs() < 2.0 {
                self.path.pop();
            }
        }
        let far = (go.0 * go.0 + go.1 * go.1).sqrt();
        let motion = &mut a.player.motion;
        if far < 0.01 {
            if motion.pose == Pose::Walk && self.path.is_empty() {
                motion.pose = Pose::Stand;
            }
        } else {
            let step = WALK_SPEED as f32 * dt;
            let step = if self.keys == 0 { step.min(far) } else { step };
            let (dx, dy) = (go.0 / far * step, go.1 / far * step);
            let before = (a.x, a.y);
            // Try each direction alone, so that the pup slides along obstacles.
            let map = &self.scene.map;
            let at = |v: f32| v.round() as i32;
            if map.walkable(at(a.x + dx), at(a.y)) {
                a.x += dx;
            }
            if map.walkable(at(a.x), at(a.y + dy)) {
                a.y += dy;
            }
            // Down a slope both directions step in the same frame, or the pup
            // would climb a staircase.
            if dx.abs() == dy.abs() && (a.x, a.y) != before {
                let part = if dx * dy > 0.0 { a.x.fract() } else { (1.0 - a.x.fract()).min(0.999) };
                let y = a.y.floor() + part;
                if map.walkable(at(a.x), at(y)) {
                    a.y = y;
                }
            }
            motion.dir = facing(dx, dy);
            motion.pose = Pose::Walk;
            motion.x = a.x.round() as u16;
            motion.y = a.y.round() as u16;
            if (a.x, a.y) == before {
                self.path.clear();
            }
        }
        if self.path.is_empty() && self.keys == 0 {
            if let Some((at, dir)) = self.sit_after.take()
                && let Some(a) = self.mine_mut()
                && (a.x - at.0 as f32).abs() + (a.y - at.1 as f32).abs() < 6.0
            {
                a.player.motion.pose = Pose::Sit;
                a.player.motion.dir = dir;
            }
            if let Some(to) = self.cast_after.take() {
                self.cast(to);
            }
            if let Some((owner, seat)) = self.use_after.take() {
                self.arrive_at_toy(owner, seat);
            }
        }
    }

    fn send_motion(&mut self) {
        let Some(motion) = self.mine().map(|a| a.player.motion) else { return };
        if motion != self.sent {
            self.sent = motion;
            self.sent_at = self.now;
            self.tell_server(ClientMsg::Move(motion));
        }
    }

    /// Moves the camera at once.
    fn look_at(&mut self, x: f32, y: f32) {
        self.camera = (x, y);
        self.lead = self.lead_now(0.0);
    }

    /// The new `lead`. It stays while the camera is less than `slack` off, so
    /// that it does not flicker between two pixels.
    fn lead_now(&self, slack: f32) -> (i32, i32) {
        let Some(a) = self.mine() else { return (0, 0) };
        let step = |camera: f32, pup: f32, old: i32| {
            let new = camera - pup;
            if (new - old as f32).abs() <= slack { old } else { new.round() as i32 }
        };
        (step(self.camera.0, a.x, self.lead.0), step(self.camera.1, a.y, self.lead.1))
    }

    /// The point of the world in the middle of the screen.
    fn centre(&self) -> (i32, i32) {
        match self.mine() {
            Some(a) => (a.x as i32 + self.lead.0, a.y as i32 + self.lead.1),
            None => (self.camera.0 as i32, self.camera.1 as i32),
        }
    }

    /// The others stay a moment behind what the server says. How fast they
    /// follow depends on how far behind they are, so messages that come late
    /// or two at once do not make them stop and jump.
    fn follow_others(&mut self, dt: f32) {
        for (id, a) in &mut self.actors {
            if Some(*id) == self.me {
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

    /// Advances and draws the game.
    pub fn frame(&mut self, now: f64) {
        // Messages between two frames move `now` too, but not the pups.
        let dt = ((now - self.drawn) / 1000.0).clamp(0.0, 0.1) as f32;
        self.drawn = now;
        let now = now.max(self.now);
        let before = std::mem::replace(&mut self.now, now);
        if self.mine().is_some_and(|a| a.player.bobber.is_some() && a.cast_at > before && a.cast_at <= now) {
            self.sound("cast");
        }
        self.walk(dt);
        self.follow_others(dt);
        self.roll_balls(dt);
        if now - self.sent_at >= SEND_EVERY_MS {
            self.send_motion();
        }
        let toward = if self.raining { 1.0 } else { 0.0 };
        self.rain += (toward - self.rain).clamp(-dt * 0.25, dt * 0.25);

        // The camera glides after the player and looks a little ahead to the
        // bobber. Without a player it drifts over the lake.
        let target = match self.mine() {
            Some(a) => {
                let ahead = a.player.bobber.map_or((0.0, 0.0), |(x, y)| {
                    ((x as f32 - a.x) * 0.4, (y as f32 - a.y) * 0.4)
                });
                (a.x + ahead.0, a.y - 12.0 + ahead.1)
            }
            None => {
                let t = now as f32 / 24_000.0;
                (LAKE.0 + t.sin() * 150.0, LAKE.1 - 40.0 + (t * 0.7).cos() * 40.0)
            }
        };
        let ease = 1.0 - (-dt * 5.0).exp();
        self.camera.0 += (target.0 - self.camera.0) * ease;
        self.camera.1 += (target.1 - self.camera.1) * ease;
        self.lead = self.lead_now(0.75);
        self.draw();
    }

    fn draw(&mut self) {
        let now = self.now;
        let mut keys = Vec::new();
        let mut breaths = Vec::new();
        for (id, a) in &mut self.actors {
            let m = a.player.motion;
            let dir = if Some(*id) == self.me { m.dir } else { a.dir };
            let clock = now as u64 + *id as u64 * 977;
            let blink = clock % 4300 < 130;
            let moving = (a.x - m.x as f32).abs() + (a.y - m.y as f32).abs() > 1.5;
            let frame = match m.pose {
                Pose::Walk => Frame::Walk((clock / 120 % 4) as u8),
                _ if moving && Some(*id) != self.me => Frame::Walk((clock / 120 % 4) as u8),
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
            let wag = excited && clock / 170 % 2 == 0;
            let key = (dir as u8, frame, wag);
            a.art.entry(key).or_insert_with(|| art_pup::draw(&a.player.look, dir, frame, wag));
            if let Some((species, _)) = a.prize
                && let Some(s) = fish::get(species)
            {
                self.fish_art.entry(species).or_insert_with(|| art_fish::draw(s, species));
            }
            keys.push(key);
            breaths.push(!matches!(frame, Frame::Walk(_)) && clock % 2600 < 1100);
        }
        let biting = self.bite.is_some() || self.reeling.is_some();
        let pups: Vec<PupView> = self
            .actors
            .iter()
            .zip(keys.iter().zip(&breaths))
            .map(|((id, a), (key, &exhaling))| PupView {
                x: a.x as i32,
                y: a.y as i32,
                art: &a.art[key],
                sitting: a.player.motion.pose == Pose::Sit,
                exhaling,
                line: a.player.bobber.filter(|_| now >= a.cast_at).map(|(x, y)| LineView {
                    age: ((now - a.cast_at) / 1000.0) as f32,
                    bobber: (x as i32, y as i32),
                    colors: a.player.look.dye(Slot::Rod),
                    biting: biting && Some(*id) == self.me,
                }),
                emote: a.emote.filter(|e| now < e.1).map(|e| e.0),
                prize: a.prize.filter(|p| now - p.1 < PRIZE_MS).and_then(|(species, since)| {
                    Some(Prize {
                        art: self.fish_art.get(&species)?,
                        age: ((now - since) / 1000.0) as f32,
                        lasts: (PRIZE_MS / 1000.0) as f32,
                        from: a.player.bobber.map(|(x, y)| (x as i32, y as i32)),
                    })
                }),
            })
            .collect();
        let view = View {
            centre: self.centre(),
            clock: now as u64 as u32 & 0x3FFF_FFFF,
            now_ms: self.server_ms(),
            minute: self.minute(),
            rain: self.rain,
            me: self.mine().map(|a| (a.x as i32, a.y as i32)),
            mark: self
                .mark
                .map(|(at, since)| (at, ((now - since) / MARK_MS) as f32))
                .filter(|m| m.1 < 1.0),
        };
        let toys = self.toys.values().map(|t| t.view(now)).collect::<Vec<_>>();
        self.scene.render(&view, &pups, &toys);
        if let Some(r) = &self.reeling {
            draw_reel(&mut self.scene.frame, r, now);
        }
    }

    /// Player ids with the screen position above their heads.
    pub fn labels(&self) -> Vec<[i32; 3]> {
        let cam = self.scene.camera(self.centre());
        let (w, h) = (self.scene.frame.w, self.scene.frame.h);
        self.actors
            .iter()
            .map(|(id, a)| [*id as i32, a.x as i32 - cam.0, a.y as i32 - cam.1])
            .filter(|l| (-30..w + 30).contains(&l[1]) && (-10..h + 60).contains(&l[2]))
            .collect()
    }
}

impl Toy {
    fn view(&self, now: f64) -> ToyView {
        let state = &self.placed.state;
        let moment = Moment {
            clock: now as u64 as u32 & 0x3FFF_FFFF,
            age: ((now - self.since) / 1000.0) as f32,
            turned: self.turned,
        };
        ToyView {
            x: self.x.round() as i32,
            y: self.y.round() as i32,
            art: art_toys::draw(state, moment),
            // A fast ball hops.
            lift: ((self.turned * 1.7).sin().abs() * (self.speed / 14.0).min(9.0)) as i32,
            shadow: match state {
                State::Ball => 7,
                State::Dice { .. } => 12,
                _ => 15,
            },
            music: matches!(state, State::Boombox { tape: Some(_) }),
        }
    }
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

/// The reeling bar near the bottom of the screen: water in a wooden trough,
/// carved like the frames of the page.
fn draw_reel(c: &mut Canvas, r: &Reeling, now: f64) {
    const LONG: i32 = 168;
    const DARK: u32 = 0x3A2342;
    let (x, y) = (c.w / 2 - LONG / 2, c.h - 64);
    let swing = r.reel.swing();
    let at = |bar: u32| (bar as i32 * LONG) / BAR as i32;
    let flash = r.last.filter(|l| now - l.1 < 180.0).map(|l| l.0);
    let (wood, light, low) = match flash {
        Some(true) => (0x86C566, 0xC2EB93, 0x4C8A50),
        Some(false) => (0xEC7867, 0xFFB39B, 0xAC4453),
        None => (0xD9986E, 0xF4C79A, 0xA8685C),
    };
    c.rect(x - 7, y - 5, LONG + 14, 22, DARK);
    c.rect(x - 8, y - 4, LONG + 16, 20, DARK);
    c.rect(x - 7, y - 4, LONG + 14, 20, wood);
    c.rect(x - 7, y - 4, LONG + 14, 1, light);
    c.rect(x - 7, y + 13, LONG + 14, 3, low);
    for (from, long, down) in [(20, 14, -3), (96, 20, -3), (4, 18, 14), (62, 10, 14), (130, 22, 14)] {
        c.rect(x + from, y + down, long, 1, if down < 0 { low } else { DARK });
    }
    for peg in [x - 5, x + LONG + 3] {
        c.rect(peg, y + 4, 2, 2, DARK);
    }
    c.rect(x - 1, y - 2, LONG + 2, 14, DARK);
    c.rect(x - 2, y - 1, LONG + 4, 12, DARK);
    c.rect(x, y, LONG, 10, 0x5D4F9F);
    c.rect(x, y, LONG, 6, 0x7468BC);
    c.rect(x, y, LONG, 2, 0x8C80D6);
    for n in 0..14 {
        let drift = (now / 90.0) as i32 / if n % 2 == 0 { 1 } else { 2 };
        c.rect(x + (n * 37 + drift).rem_euclid(LONG - 6), y + 1 + (n * 5) % 8, 5, 1, 0xA99DEB);
    }
    let (from, to) = (at(swing.centre - swing.half_width), at(swing.centre + swing.half_width));
    c.rect(x + from - 1, y, to - from + 2, 10, DARK);
    c.rect(x + from, y, to - from, 10, 0x4C8A50);
    c.rect(x + from, y, to - from, 8, 0x86C566);
    c.rect(x + from, y, to - from, 1, 0xC2EB93);
    let core = (to - from) / 6;
    c.rect(x + at(swing.centre) - core, y, core * 2, 10, 0xCC8A34);
    c.rect(x + at(swing.centre) - core, y, core * 2, 8, 0xFFD062);
    c.rect(x + at(swing.centre) - core, y, core * 2, 1, 0xFFF0AE);
    let marker = x + at(swing.marker((now - r.swing_from).max(0.0) as u32)).clamp(1, LONG - 2);
    c.rect(marker - 1, y, 2, 10, DARK);
    c.stamp(marker - 6, y - 10, &FLOAT, false, |l, _, _| {
        Some(match l {
            'k' => DARK,
            'r' => 0xEC7867,
            'c' => 0xFFB39B,
            'd' => 0xAC4453,
            'w' => 0xFFFAEE,
            _ => 0xE6C89B,
        })
    });
    // Hits on the left, misses on the right.
    let mut pips = |count: u32, of: u32, art: &[&str], from: i32, step: i32, tint: [u32; 3]| {
        for n in 0..of as i32 {
            let [face, light, low] = if n < count as i32 { tint } else { [0x6B5570, 0x857089, 0x574360] };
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
    pips(r.reel.hits, HITS_TO_LAND, &HIT, x - 6, 14, [0x86C566, 0xC2EB93, 0x4C8A50]);
    pips(r.reel.misses, MISSES_TO_LOSE, &MISS, x + LONG - 3, -11, [0xEC7867, 0xFFB39B, 0xAC4453]);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined() -> App {
        let mut app = App::new(240, 140, 0);
        let welcome = ServerMsg::Welcome {
            id: 7,
            code: "ABCD".into(),
            server_ms: 1_000_000,
            raining: false,
            coins: 3,
            owned: vec![(0, 3)],
            log: vec![],
        };
        app.on_server(&welcome.encode(), 0.0);
        let (x, y) = app.scene.map.spawn;
        let motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
        let look = Look::default();
        for (id, name) in [(7, "Rex"), (8, "Bára \"B\"")] {
            let voice = Voice { kind: 1, pitch: 50, speed: 60, melody: 70 };
            let p = Player { id, name: name.into(), look, voice, motion, bobber: None };
            app.on_server(&ServerMsg::Player(p).encode(), 0.0);
        }
        app
    }

    fn drain(app: &mut App) -> (Vec<ClientMsg>, Vec<String>) {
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
            r#"{"t":"welcome","id":7,"code":"ABCD","coins":3,"raining":false,"owned":[[0,3]],"log":[]}"#
        );
        assert_eq!(events[2], r#"{"t":"player","id":8,"name":"Bára \"B\"","me":false,"voice":[1,50,60,70]}"#);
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
            if step != 0 {
                turns += (step.signum() == -way) as i32;
                way = step.signum();
            }
        }
        assert!(turns <= 1, "it went back and forth {turns} times");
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
    fn clicking_far_water_walks_there_and_casts() {
        let mut app = joined();
        app.frame(16.0);
        drain(&mut app);
        // The deep water off the end of the south dock.
        let (x, y) = (app.scene.map.spawn.0, 640);
        let cam = app.scene.camera(app.centre());
        app.click(x - cam.0, y - cam.1);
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
        let seat = app.scene.map.objects.iter().find(|o| o.kind == Prop::Cushion).map(|o| (o.x, o.y)).unwrap();
        app.look_at(seat.0 as f32, seat.1 as f32);
        let cam = app.scene.camera(app.centre());
        app.click(seat.0 - cam.0, seat.1 - 3 - cam.1);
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
        let (x, y) = app.scene.map.spawn;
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
        for from in [(990, 1040), (900, 1000), (930, 1075)] {
            let mut app = joined();
            let a = app.mine_mut().unwrap();
            (a.x, a.y) = (from.0 as f32, from.1 as f32);
            app.frame(16.0);
            let state = State::new(pup_shared::toys::CHESS).unwrap();
            let mut board = Placed { owner: 8, x: 941, y: 1037, state };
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
            let to = (rng.below((W * TILE) as u32) as i32, rng.below((H * TILE) as u32) as i32);
            if !app.scene.map.walkable(to.0, to.1) {
                continue;
            }
            tries += 1;
            let a = app.mine().unwrap();
            let from = (a.x as i32, a.y as i32);
            app.look_at(to.0 as f32, to.1 as f32);
            let cam = app.scene.camera(app.centre());
            app.click(to.0 - cam.0, to.1 - cam.1);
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
        app.on_server(&ServerMsg::Bite { seed: 5 }.encode(), 20.0);
        drain(&mut app);
        app.act();
        app.frame(520.0);
        app.act();
        let (sent, _) = drain(&mut app);
        assert_eq!(sent, [ClientMsg::StartReel, ClientMsg::Tap { t_ms: 500 }]);
        app.on_server(&ServerMsg::Caught { id: 7, species: 3, size_mm: 400, shiny: false }.encode(), 600.0);
        assert!(app.reeling.is_none());
        let (_, events) = drain(&mut app);
        assert!(events.iter().any(|e| e.contains("\"first\":true")), "{events:?}");
        app.frame(700.0);
    }
}
