//! The world. One task owns a `Game` and feeds it messages and ticks, so there
//! are no locks. Time is always passed in, which lets tests skip hours.
//!
//! Pups are at the lake or on an isle. They only see and hear who is in the
//! same place.

mod boats;
mod bynames;
mod harbour;
mod hold;
mod jukebox;
mod play;
mod isles;
#[cfg(test)]
mod mixed;
mod rooms;
mod shoal;
mod sleeper;
mod strays;
mod together;
mod toys;
mod travel;

pub use strays::Stray;

use crate::db::{Account, Db};
use axum::body::Bytes;
use pup_shared::byname::{self, Earned};
use pup_shared::jukebox::Juke;
use pup_shared::isle::{ISLE_SLOT, ITEMS, LAND_SLOT, LEVELS};
use pup_shared::look::{self, Look, SLOTS};
use pup_shared::map::{hash, keeps_line};
use pup_shared::proto::{
    self, ClientMsg, LogEntry, MAX_CHAT_CHARS, MAX_NAME_CHARS, Motion, Player, ServerMsg,
    WRITING_MS, clean_text,
};
use pup_shared::reel::{BITE_WINDOW_MS, CALM_MS, DIVE_MS, Reel, Step, TAP_TIMEOUT_MS, TAP_TOLERANCE_MS};
use pup_shared::rng::Rng;
use pup_shared::room::of_place;
use pup_shared::rules::{self, ACTIVE_BITE_SECS, Catch, Conditions, IDLE_BITE_SECS};
use pup_shared::toys::{TOY_SLOT, TOYS};
use pup_shared::voice::Voice;
use std::collections::{HashMap, HashSet};
use tokio::sync::mpsc::Sender;

pub const TICK_MS: u64 = 100;
/// Pups tell where they are ten times a second, so one step is about seven
/// pixels. This leaves room for a message or two that got lost.
const LONGEST_STEP: f32 = 48.0;
const MAX_PLAYERS: usize = 300;
const EMOTES: u8 = 8;
/// The weather is decided anew for each block of this length.
const WEATHER_BLOCK_MS: u64 = 20 * 60 * 1000;
const RAIN_PERCENT: u32 = 25;

/// Refills steadily up to a cap. Limits how often something may happen.
struct Bucket {
    tokens: f32,
    cap: f32,
    per_sec: f32,
    at: u64,
}

impl Bucket {
    fn new(cap: f32, per_sec: f32, now: u64) -> Self {
        Self { tokens: cap, cap, per_sec, at: now }
    }

    fn take(&mut self, n: f32, now: u64) -> bool {
        let secs = now.saturating_sub(self.at) as f32 / 1000.0;
        self.tokens = (self.tokens + secs * self.per_sec).min(self.cap);
        self.at = now;
        let ok = self.tokens >= n;
        if ok {
            self.tokens -= n;
        }
        ok
    }
}

/// A line in the water.
struct Line {
    place: u32,
    at: (u16, u16),
    zone: u8,
    state: LineState,
    /// Bites in a row that nobody answered.
    missed: u32,
    /// Whose float the fish has that took the line, see `strays`.
    stray: Option<u32>,
    /// The pool of the star whale is over the float. From the bite on this stays
    /// as it is, however long the fight is.
    under: bool,
    /// The pup fishes alone, and another one has set off its line in this pool.
    shared: bool,
    /// Since when the float is in the water.
    wet: u64,
}

impl Line {
    fn new(place: u32, at: (u16, u16), zone: u8, state: LineState, now: u64) -> Self {
        Line { place, at, zone, state, missed: 0, stray: None, under: false, shared: false, wet: now + FLIGHT_MS }
    }
}

/// How long a float flies until it is in the water.
const FLIGHT_MS: u64 = 420;

/// Everybody near sees what hangs on a line from this rarity on.
const SEEN_FROM: u8 = 2;

/// Who landed a fish. `flawless` means with nothing but gold.
enum By {
    Player { flawless: bool },
    Pup,
}

/// After so many missed bites the player is thought to be away.
const AWAY_AFTER: u32 = 3;

enum LineState {
    /// `idle` marks the slow rhythm for players who are away. Only those bites
    /// are landed by the pup alone; after a fresh cast an ignored bite is
    /// lost, or recasting all the time would beat waiting.
    Waiting { until: u64, idle: bool },
    /// `catch` is what hangs on the line, and `luck` decides whether something
    /// rarer takes it after a good reel, see `rules::rarity_of`.
    Bite { seed: u32, catch: Catch, luck: u32, until: u64, idle: bool },
    /// `swing_from` may lie ahead, while the float is under.
    Reeling { reel: Reel, seed: u32, catch: Catch, luck: u32, swing_from: u64 },
}

/// What a pup hears about a fish that is gone.
fn got_away(rarity: u8) -> &'static str {
    match rarity {
        4 => "A legendary fish got away!",
        3 => "An epic fish got away!",
        2 => "A rare fish got away!",
        _ => "It got away!",
    }
}

/// The number of the place where everybody meets. Isles have the account of
/// their owner.
const LAKE: u32 = 0;

struct Session {
    out: Sender<Bytes>,
    account: i64,
    name: String,
    look: Look,
    voice: Voice,
    coins: u32,
    owned: HashSet<(u8, u8)>,
    log: HashMap<u16, LogEntry>,
    /// The bynames it has earned, and the one it wears. `None` until the first.
    bynames: HashSet<u8>,
    tallies: [u32; byname::TALLIES],
    byname: Option<u8>,
    /// The species that was caught last.
    smell: Option<u16>,
    says: String,
    /// The fish chosen for others to see.
    shows: Vec<u16>,
    notes: bynames::Notes,
    /// The lake, the `who` of the pup whose isle it is, or the inside of a
    /// shop.
    place: u32,
    /// Where the pup left the lake, while it is on an isle or in a shop.
    lake: Option<(u16, u16)>,
    motion: Motion,
    moved: bool,
    line: Option<Line>,
    /// Where the pup stood when it cast.
    stood: (u16, u16),
    frames: Bucket,
    actions: Bucket,
    /// Travelling, and what the owner of an isle decides.
    plans: Bucket,
    chats: Bucket,
    steps: Bucket,
    edits: Bucket,
    /// Changes of the light on an isle.
    lights: Bucket,
    scratches: Bucket,
    /// When others were last told that the pup writes, 0 while it does not.
    writes: u64,
}

impl Session {
    /// What others know the account by.
    fn who(&self) -> u32 {
        self.account as u32
    }

    fn player(&self, id: u32) -> Player {
        Player {
            id,
            who: self.who(),
            name: self.name.clone(),
            look: self.look,
            voice: self.voice,
            profile: self.profile(),
            motion: self.motion,
            bobber: self.line.as_ref().map(|l| l.at),
        }
    }
}

pub struct Game {
    places: isles::Places,
    db: Db,
    rng: Rng,
    players: HashMap<u32, Session>,
    /// Toys that are out, by the id of their owner.
    toys: HashMap<u32, toys::Out>,
    /// What pups asked each other for, by the id of the one who asked.
    offers: HashMap<u32, together::Offer>,
    /// Who should not ask whom until when.
    pauses: HashMap<(i64, i64), u64>,
    /// Who was asked to come to whose isle, the owner, then the guest, and how
    /// long that is good for. A visit may last longer.
    invites: HashMap<(u32, u32), u64>,
    /// When an owner's news reached a pup: the owner, the pup, and whether it
    /// was an invitation or about a key.
    told: HashMap<(u32, u32, isles::About), u64>,
    /// Fish that got away with a float.
    strays: strays::Strays,
    /// Who is on a leash or in a cage.
    holds: HashMap<u32, hold::Hold>,
    /// Boats on the lake of the harbour, by the pup that rows.
    boats: HashMap<u32, boats::Afloat>,
    /// When somebody last rang the bell of the harbour.
    rung: u64,
    sleeper: sleeper::Sleeper,
    /// What was going on with pups that left just now, and when they did.
    notes: HashMap<i64, (bynames::Notes, u64)>,
    rooms: jukebox::Rooms,
    next_id: u32,
    raining: bool,
    /// Players whose connection cannot keep up; removed on the next tick.
    lagging: Vec<u32>,
}

fn is_raining(now: u64) -> bool {
    hash((now / WEATHER_BLOCK_MS) as i32, 0, 77) % 100 < RAIN_PERCENT
}

/// Saving must not stop the game, so a failure is reported and play goes on.
fn saved(what: &str, result: rusqlite::Result<()>) {
    if let Err(e) = result {
        eprintln!("could not save {what}: {e}");
    }
}

impl Game {
    pub fn new(db: Db, seed: u64, now: u64) -> Self {
        let strays = db.load_strays().unwrap_or_else(|e| {
            eprintln!("could not read the floats: {e}");
            Vec::new()
        });
        let mut game = Game {
            strays: strays::Strays::new(strays),
            places: isles::Places::new(),
            db,
            rng: Rng::new(seed),
            players: HashMap::new(),
            toys: HashMap::new(),
            offers: HashMap::new(),
            pauses: HashMap::new(),
            invites: HashMap::new(),
            told: HashMap::new(),
            holds: HashMap::new(),
            boats: HashMap::new(),
            rung: 0,
            sleeper: sleeper::Sleeper::default(),
            notes: HashMap::new(),
            rooms: Default::default(),
            next_id: 1,
            raining: is_raining(now),
            lagging: Vec::new(),
        };
        game.fill_lake(now);
        game
    }

    pub fn online(&self) -> usize {
        self.players.len()
    }

    fn send(&mut self, id: u32, msg: &ServerMsg) {
        if let Some(s) = self.players.get(&id)
            && s.out.try_send(msg.encode().into()).is_err()
        {
            self.lagging.push(id);
        }
    }

    /// Sends a message to everybody in the game.
    fn broadcast(&mut self, msg: &ServerMsg) {
        self.tell_all(msg, |_| true);
    }

    /// Sends a message to everybody in a place.
    fn tell(&mut self, place: u32, msg: &ServerMsg) {
        self.tell_all(msg, |s| s.place == place);
    }

    /// Sends a message to everybody in the place where a player is.
    fn tell_around(&mut self, id: u32, msg: &ServerMsg) {
        if let Some(place) = self.players.get(&id).map(|s| s.place) {
            self.tell(place, msg);
        }
    }

    fn tell_all(&mut self, msg: &ServerMsg, whom: impl Fn(&Session) -> bool) {
        let bytes = Bytes::from(msg.encode());
        for (id, s) in self.players.iter().filter(|(_, s)| whom(s)) {
            if s.out.try_send(bytes.clone()).is_err() {
                self.lagging.push(*id);
            }
        }
    }

    fn notice(&mut self, id: u32, text: &str) {
        self.send(id, &ServerMsg::Notice(text.into()));
    }

    /// Something that another pup did. A player who has muted it hears nothing.
    fn notice_of(&mut self, id: u32, who: u32, text: String) {
        self.send(id, &ServerMsg::NoticeOf { who, text });
    }

    /// Adds a player and returns their id, or the reason why they cannot play.
    pub fn join(
        &mut self,
        out: Sender<Bytes>,
        version: u8,
        code: &str,
        name: &str,
        now: u64,
    ) -> Result<u32, String> {
        if version != proto::VERSION {
            return Err("The game was updated. Please reload the page.".into());
        }
        if self.players.len() >= MAX_PLAYERS {
            return Err("The lake is full right now. Please try again later.".into());
        }
        let failed = |e| {
            eprintln!("could not open an account: {e}");
            "Your saved game could not be opened. Please try again later.".to_string()
        };
        let (mut account, new_code) = if code.trim().is_empty() {
            let name = clean_text(name, MAX_NAME_CHARS);
            let name = if name.is_empty() { "Pup".to_string() } else { name };
            self.db.create(&name, now).map_err(failed)?
        } else {
            let found = self.db.load(code).map_err(failed)?;
            (found.ok_or("Nobody has this recovery code. Please check it.")?, String::new())
        };

        if let Some(old) = self.session_of(account.id as u32) {
            self.send(old, &ServerMsg::Refused("You opened the game somewhere else.".into()));
            // Its place is saved only now, after the account was read.
            self.leave(old, now);
            account = self.db.load(code).map_err(failed)?.unwrap_or(account);
        }

        Ok(self.enter(out, account, new_code, now))
    }

    /// The player of an account, if it is in the game.
    fn session_of(&self, who: u32) -> Option<u32> {
        self.players.iter().find(|(_, s)| s.who() == who).map(|(id, _)| *id)
    }

    fn enter(&mut self, out: Sender<Bytes>, account: Account, code: String, now: u64) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let who = account.id as u32;
        // While its owner is in the game an isle is ready for guests.
        self.open_home(who, now);
        let stay = account.stay.filter(|stay| self.may_return(who, stay, now));
        let place = stay.map_or(LAKE, |stay| stay.isle);
        let at = stay.map(|stay| stay.at).or(account.at);
        let at = at.filter(|&(x, y)| self.places.map(place).walkable(x as i32, y as i32));
        let (x, y) = at.unwrap_or_else(|| self.arrival(place));
        let session = Session {
            out,
            account: account.id,
            name: account.name,
            look: account.look,
            voice: account.voice,
            coins: account.coins,
            owned: account.owned.iter().copied().collect(),
            log: account.log.iter().map(|e| (e.species, *e)).collect(),
            bynames: account.bynames.iter().map(|it| it.row).collect(),
            tallies: account.tallies,
            byname: account.byname,
            smell: account.smell,
            says: account.says,
            shows: account.shows,
            notes: self.recall_notes(account.id, now),
            place,
            lake: account.at,
            motion: Motion { x, y, ..Motion::default() },
            moved: false,
            line: None,
            frames: Bucket::new(120.0, 40.0, now),
            actions: Bucket::new(10.0, 2.0, now),
            plans: Bucket::new(20.0, 3.0, now),
            chats: Bucket::new(5.0, 0.5, now),
            // Enough for the steps of twelve seconds at once: a slow connection
            // delivers them together, and the pup must not be thrown back.
            steps: Bucket::new(proto::WALK_SPEED as f32 * 12.0, proto::WALK_SPEED as f32 * 1.3, now),
            edits: Bucket::new(40.0, 15.0, now),
            lights: Bucket::new(5.0, 1.0, now),
            scratches: Bucket::new(4.0, 3.5, now),
            writes: 0,
            stood: (0, 0),
        };
        self.players.insert(id, session);
        let mut bynames = account.bynames;
        let before: HashSet<u8> = bynames.iter().map(|it| it.row).collect();
        self.earn_from_book(id);
        let old = self.players[&id].bynames.difference(&before);
        bynames.extend(old.map(|row| Earned { row: *row, ms: 0, friend: String::new() }));
        let welcome = ServerMsg::Welcome {
            id,
            code,
            server_ms: now,
            raining: self.raining,
            coins: account.coins,
            owned: account.owned,
            log: account.log,
            bynames,
        };
        saved("a visit", self.db.seen(account.id, now));
        self.send(id, &welcome);
        self.arrive(id);
        self.float_comes(who, now);
        self.hear_of_home(id);
        self.recall_listener(id, now);
        for (row, count) in account.tallies.into_iter().enumerate().filter(|t| t.1 > 0) {
            self.send(id, &ServerMsg::Tally { row: row as u8, count });
        }
        if account.stay.is_some() && place == LAKE {
            self.notice(id, "The isle where you were is not open to you now, so you are back at the lake.");
        }
        id
    }

    pub fn leave(&mut self, id: u32, now: u64) {
        self.ashore(id);
        if let Some(s) = self.players.remove(&id) {
            self.forget_listener(id, s.account, now);
            self.forget_holds(id, s.place);
            self.forget_offers(id);
            self.rise(id);
            self.pack_toy(id);
            self.save_place(&s, now);
            self.float_stays(s.who(), now);
            self.remember_notes(s.account, s.notes, now);
            self.tell(s.place, &ServerMsg::Left(id));
            self.close_home(s.place, now);
            self.close_home(s.who(), now);
        }
    }

    /// Saves everyone's position and every isle before the server stops.
    pub fn shut_down(&mut self, now: u64) {
        for id in self.players.keys().copied().collect::<Vec<_>>() {
            self.leave(id, now);
        }
    }

    pub fn handle(&mut self, id: u32, msg: ClientMsg, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        if !s.frames.take(1.0, now) {
            return self.leave(id, now);
        }
        // These reach everyone or the disk, so they are limited more strictly.
        let limited = matches!(
            msg,
            ClientMsg::Cast { .. }
                | ClientMsg::PullIn
                | ClientMsg::Emote(_)
                | ClientMsg::Buy { .. }
                | ClientMsg::SetLook(_)
                | ClientMsg::Rename(_)
                | ClientMsg::SetVoice(_)
                | ClientMsg::PutToy(_)
                | ClientMsg::PackToy
                | ClientMsg::UseToy { .. }
                | ClientMsg::Offer { .. }
                | ClientMsg::Answer { .. }
                | ClientMsg::Rent
                | ClientMsg::Ashore
                | ClientMsg::Wear(_)
                | ClientMsg::Heard
                | ClientMsg::Ring
                | ClientMsg::Says(_)
                | ClientMsg::Show(_)
                | ClientMsg::Juke(Juke::Add(_) | Juke::Drop(_) | Juke::TakeOff | Juke::Out(_))
        );
        if limited && !s.actions.take(1.0, now) {
            return;
        }
        let plan = matches!(
            msg,
            ClientMsg::Travel(_)
                | ClientMsg::SetIsle { .. }
                | ClientMsg::Invite { .. }
                | ClientMsg::SetTrust { .. }
                | ClientMsg::NewLink
                | ClientMsg::AskIsles
        );
        // Whoever makes plans waits for an answer.
        if plan && !s.plans.take(1.0, now) {
            return self.notice(id, "Not so fast! Try again in a moment.");
        }
        match msg {
            ClientMsg::Hello { .. } => {}
            ClientMsg::Move(m) => self.on_move(id, m, now),
            ClientMsg::Cast { x, y } => self.on_cast(id, (x, y), now),
            ClientMsg::PullIn => {
                if self.players.get(&id).is_some_and(|s| s.line.is_some()) {
                    self.is_back(id, now);
                }
                self.pull_in(id);
            }
            ClientMsg::StartReel => self.on_start_reel(id, now),
            ClientMsg::Tap { t_ms } => self.on_tap(id, t_ms, now),
            ClientMsg::Chat(text) => self.on_chat(id, &text, now),
            ClientMsg::Emote(emote) if emote < EMOTES => {
                self.tell_around(id, &ServerMsg::Emote { id, emote });
            }
            ClientMsg::Emote(_) => {}
            ClientMsg::Buy { slot, row } => self.on_buy(id, slot, row, now),
            ClientMsg::SetLook(look) => self.on_set_look(id, look),
            ClientMsg::Rename(name) => self.on_rename(id, &name, now),
            ClientMsg::SetVoice(voice) => self.on_set_voice(id, voice),
            ClientMsg::PutToy(kind) => self.on_put_toy(id, kind, now),
            ClientMsg::PackToy => {
                self.close_room(id);
                self.pack_toy(id);
            }
            ClientMsg::UseToy { owner, act } => self.on_use_toy(id, owner, act, now),
            ClientMsg::Offer { to, deed } => self.on_offer(id, to, deed, now),
            ClientMsg::Answer { from, deed, yes } => self.on_answer(id, from, deed, yes, now),
            ClientMsg::Travel(goal) => self.on_travel(id, goal, now),
            ClientMsg::Build(edit) => self.on_build(id, &edit, now),
            ClientMsg::SetIsle { title, open } => self.on_set_isle(id, &title, open, now),
            ClientMsg::Invite { who } => self.on_invite(id, who, now),
            ClientMsg::SetTrust { who, trust } => self.on_set_trust(id, who, trust, now),
            ClientMsg::NewLink => self.on_new_link(id, now),
            ClientMsg::AskIsles => self.tell_isles(id, now),
            ClientMsg::Free(held) => self.on_free(id, held),
            ClientMsg::Wear(row) => self.on_wear(id, row),
            ClientMsg::Heard => self.on_heard(id),
            ClientMsg::Ring => self.on_ring(id, now),
            ClientMsg::Says(text) => self.on_says(id, &text),
            ClientMsg::Show(fish) => self.on_show(id, fish),
            ClientMsg::Rent => self.on_rent(id),
            ClientMsg::Row { x, y, heading, rows } => self.on_row(id, (x, y), heading, rows, now),
            ClientMsg::Ashore => self.ashore(id),
            ClientMsg::Scratch { ear } => self.on_scratch(id, ear as usize, now),
            ClientMsg::Writes(on) => self.on_writes(id, on, now),
            ClientMsg::Juke(juke) => self.on_juke(id, juke, now),
        }
    }

    fn on_move(&mut self, id: u32, to: Motion, now: u64) {
        if self.boat_of(id).is_some() {
            return self.turns(id, to);
        }
        let Some(from) = self.players.get(&id).map(|s| s.motion) else { return };
        if (to.x, to.y) != (from.x, from.y) {
            if self.caged(id) {
                return self.send(id, &ServerMsg::MoveBack(from));
            }
            if self.just_pulled(id, now) {
                return;
            }
            if !self.leash_lets(id, (from.x as i32, from.y as i32), (to.x as i32, to.y as i32)) {
                return self.send(id, &ServerMsg::Pulled(from));
            }
        }
        let Some(s) = self.players.get_mut(&id) else { return };
        if (to.x, to.y) != (from.x, from.y) {
            let (dx, dy) = (to.x as f32 - from.x as f32, to.y as f32 - from.y as f32);
            let far = (dx * dx + dy * dy).sqrt();
            let allowed = far <= LONGEST_STEP
                && self.places.map(s.place).walkable(to.x as i32, to.y as i32)
                && s.steps.take(far, now);
            if !allowed {
                return self.send(id, &ServerMsg::MoveBack(from));
            }
            s.motion = to;
            s.moved = true;
            let keeps = keeps_line(s.stood, (to.x, to.y));
            self.stepped(id, now);
            if !keeps {
                self.pull_in(id);
            }
            self.walked(id, to);
        } else if to != from {
            s.motion = to;
            s.moved = true;
        }
    }

    fn on_cast(&mut self, id: u32, at: (u16, u16), now: u64) {
        let Some(s) = self.players.get_mut(&id).filter(|s| of_place(s.place).is_none()) else { return };
        let from = (s.motion.x as i32, s.motion.y as i32);
        let Some(zone) = self.places.map(s.place).cast_zone(from, (at.0 as i32, at.1 as i32)) else {
            return self.notice(id, "The line does not reach the water there.");
        };
        // A second click beside the same float does not shake the fish off.
        if let Some(Line { at: there, stray: Some(_), state: LineState::Waiting { .. }, .. }) = s.line
            && (there.0 as f32 - at.0 as f32).hypot(there.1 as f32 - at.1 as f32) < strays::HOOKS
        {
            return self.send(id, &ServerMsg::Bobber { id, at: Some(there) });
        }
        let riches = self.places.map(s.place).riches(at.0 as i32, at.1 as i32);
        let until = now + secs(&mut self.rng, rules::waits_in(riches, ACTIVE_BITE_SECS));
        // A browser casts by itself only when there is no line.
        let back = matches!(s.line, Some(Line { state: LineState::Waiting { idle: true, .. } | LineState::Bite { idle: true, .. }, .. }));
        // Casting again while waiting does not start the wait again.
        let (until, under) = match &s.line {
            Some(Line { state: LineState::Waiting { until: old, idle: false }, stray: None, under, .. }) => (*old, *under),
            _ => (until, false),
        };
        let mut line = Line::new(s.place, at, zone, LineState::Waiting { until, idle: false }, now);
        // Nor does it shorten the wait again and again under the whale.
        line.under = under;
        if !under {
            line.cast_under(now, &mut self.rng);
        }
        s.line = Some(line);
        s.stood = (s.motion.x, s.motion.y);
        self.tell_around(id, &ServerMsg::Bobber { id, at: Some(at) });
        self.led_away(id, false);
        if back {
            self.is_back(id, now);
        }
    }

    fn pull_in(&mut self, id: u32) {
        if let Some(s) = self.players.get_mut(&id)
            && s.line.take().is_some()
        {
            self.tell_around(id, &ServerMsg::Bobber { id, at: None });
        }
    }

    /// The pup goes, or the water does, whatever hangs on the line.
    fn lose_line(&mut self, id: u32) {
        let line = self.players.get(&id).and_then(|s| s.line.as_ref());
        if let Some(Line { state: LineState::Reeling { catch, .. }, .. }) = line {
            let lost = got_away(catch.rarity());
            self.notice(id, lost);
        }
        self.pull_in(id);
    }

    fn on_start_reel(&mut self, id: u32, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        match &mut s.line {
            Some(Line { state, stray, .. }) if matches!(state, LineState::Bite { .. }) => {
                let LineState::Bite { seed, catch, luck, .. } = *state else { return };
                let reel = match stray.and_then(|who| self.strays.get(who)) {
                    Some(stray) => Reel::again(seed, catch.rarity(), stray.tired),
                    None => Reel::new(seed, catch.rarity()),
                };
                *state = LineState::Reeling { reel, seed, catch, luck, swing_from: now };
                self.is_back(id, now);
            }
            // The player is back and wants to fish along.
            Some(line @ Line { state: LineState::Waiting { idle: true, .. }, .. }) => {
                line.missed = 0;
                let riches = self.places.map(s.place).riches(line.at.0 as i32, line.at.1 as i32);
                line.state = LineState::Waiting { until: now + secs(&mut self.rng, rules::waits_in(riches, ACTIVE_BITE_SECS)), idle: false };
                line.cast_under(now, &mut self.rng);
                self.send(id, &ServerMsg::BiteOver { alone: false });
                self.is_back(id, now);
            }
            // Too late: tell the browser to close the minigame.
            _ => self.send(id, &ServerMsg::BiteOver { alone: false }),
        }
    }

    fn on_tap(&mut self, id: u32, t_ms: u16, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let Some(line) = &mut s.line else { return };
        let water = waters(&self.places, self.raining, s.place, line, now);
        let riches = self.places.map(s.place).riches(line.at.0 as i32, line.at.1 as i32);
        let LineState::Reeling { reel, catch, luck, swing_from, .. } = &mut line.state else { return };
        // The browser says when it tapped, but only within what the server saw.
        let saw = now as i64 - *swing_from as i64;
        let honest = (saw - t_ms as i64).unsigned_abs() <= TAP_TOLERANCE_MS;
        *swing_from = now;
        let step = if honest { reel.tap(t_ms as u32).1 } else { Step::Lost };
        let quality = match step {
            Step::On => return,
            Step::Done(quality) => quality,
            Step::Lost => {
                self.end_bite(id, None, now);
                if honest {
                    self.earn(id, byname::LET_IT_WIN, None, now);
                }
                return;
            }
        };
        // A good reel may bring something rarer, which takes the line now. Where
        // nothing so rare bites, the fish stays the one it is.
        let rarity = rules::rarity_in(riches, *luck, quality);
        if !reel.pulled && rarity > reel.rarity as usize {
            let known = |id: u16| s.log.contains_key(&id);
            let other = rules::roll(&water, rarity, known, &mut self.rng);
            if let Some(other) = other.filter(|other| other.rarity() > reel.rarity) {
                *catch = other;
                reel.pulls_again(other.rarity());
                *swing_from = now + CALM_MS + DIVE_MS;
                let msg = ServerMsg::Hooked { id, fish: Some((other.rarity(), other.shadow())) };
                return if other.rarity() >= SEEN_FROM { self.tell_around(id, &msg) } else { self.send(id, &msg) };
            }
        }
        let flawless = reel.flawless();
        self.end_bite(id, Some(By::Player { flawless }), now);
    }

    /// Ends a bite and waits for the next. The fish is landed if somebody did it.
    fn end_bite(&mut self, id: u32, landed: Option<By>, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let Some(line) = &mut s.line else { return };
        // If it gets away, it takes the float of another pup along, or this one's.
        let stray = line.stray.take();
        let (on_line, answered, fight) = match &line.state {
            LineState::Bite { catch, .. } => (*catch, false, None),
            LineState::Reeling { reel, seed, catch, swing_from, .. } => {
                let fight = strays::Fight { catch: *catch, seed: *seed, stray, hits: reel.hits, at: line.at };
                (*catch, now < swing_from + TAP_TIMEOUT_MS, Some(fight))
            }
            LineState::Waiting { .. } => return,
        };
        line.missed = if answered { 0 } else { line.missed + 1 };
        let idle = line.missed >= AWAY_AFTER;
        let riches = self.places.map(s.place).riches(line.at.0 as i32, line.at.1 as i32);
        let wait = secs(&mut self.rng, rules::waits_in(riches, if idle { IDLE_BITE_SECS } else { ACTIVE_BITE_SECS }));
        line.state = LineState::Waiting { until: now + wait, idle };
        let woken = line.under && stray.is_none();
        let by_hand = matches!(landed, Some(By::Player { .. }));
        match landed {
            Some(_) => line.landed(on_line.rarity(), by_hand, now, &mut self.rng),
            None => line.got_off(now),
        }
        let catch = landed.as_ref().map(|_| on_line);
        let Some(catch) = catch else {
            if idle {
                self.left_alone(id, now);
            }
            if let Some(fight) = fight {
                let lost = self.breaks_loose(id, fight, now);
                self.notice(id, lost);
            }
            if on_line.rarity() >= SEEN_FROM {
                self.tell_around(id, &ServerMsg::Hooked { id, fish: None });
            }
            return self.send(id, &ServerMsg::BiteOver { alone: idle });
        };
        let before = s.profile();

        let entry = strays::add_to_book(&mut s.log, &catch);
        let first = entry.count == 1;
        s.coins = s.coins.saturating_add(rules::reward(&catch, first));
        s.smell = Some(catch.species);
        let coins = s.coins;
        saved("a catch", self.db.save_catch(s.account, &entry, coins));
        self.tell_around(id, &ServerMsg::Caught {
            id,
            species: catch.species,
            size_mm: catch.size_mm,
            shiny: catch.shiny,
        });
        self.send(id, &ServerMsg::Coins(coins));
        let reeled = match landed {
            Some(By::Player { flawless }) => Some(flawless),
            _ => None,
        };
        self.landed(id, catch.species, reeled, now);
        if woken && by_hand {
            self.shoal(id, now);
        }
        if let Some(owner) = stray {
            self.brought_home(id, owner, now);
        }
        // Everybody follows the smell by themselves.
        if before.shows != self.players[&id].profile().shows {
            self.tell_profile(id);
        }
    }

    /// Tells the others that a pup writes, not more often than they need it.
    fn on_writes(&mut self, id: u32, on: bool, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        if if on { now < s.writes + WRITING_MS / 4 } else { s.writes == 0 } {
            return;
        }
        s.writes = if on { now } else { 0 };
        let (place, me) = (s.place, s.account);
        self.tell_all(&ServerMsg::Writes { id, on }, |s| s.place == place && s.account != me);
    }

    fn on_chat(&mut self, id: u32, text: &str, now: u64) {
        let text = clean_text(text, MAX_CHAT_CHARS);
        let Some(s) = self.players.get_mut(&id) else { return };
        // A message ends the writing by itself.
        s.writes = 0;
        if text.is_empty() {
            return;
        }
        if !s.chats.take(1.0, now) {
            return self.notice(id, "You are writing too fast. Wait a moment.");
        }
        self.tell_around(id, &ServerMsg::Chat { id, text: text.clone() });
        self.said(id, &text, now);
    }

    fn on_buy(&mut self, id: u32, slot: u8, row: u8, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let price = match slot {
            TOY_SLOT => TOYS.get(row as usize).map(|toy| toy.price),
            ISLE_SLOT => ITEMS.get(row as usize).map(|item| item.price),
            LAND_SLOT => LEVELS.get(row as usize).map(|level| level.price),
            _ => look::slot(slot).and_then(|slot| look::item(slot, row)).map(|item| item.price),
        };
        let Some(price) = price.filter(|p| *p > 0 && !s.owned.contains(&(slot, row))) else { return };
        if slot == LAND_SLOT && row > 1 && !s.owned.contains(&(slot, row - 1)) {
            return self.notice(id, "Your isle grows step by step. The next one comes first.");
        }
        if s.coins < price {
            return self.notice(id, "You do not have enough coins for that yet.");
        }
        s.coins -= price;
        s.owned.insert((slot, row));
        let coins = s.coins;
        saved("a purchase", self.db.save_purchase(s.account, slot, row, coins));
        self.send(id, &ServerMsg::Coins(coins));
        self.send(id, &ServerMsg::Owned { slot, row });
        match slot {
            ISLE_SLOT => self.item_bought(id, row),
            LAND_SLOT => self.land_bought(id, row, now),
            _ => {}
        }
    }

    /// The body is free to design, but clothes must be bought first. What is
    /// not paid for is taken off again.
    fn on_set_look(&mut self, id: u32, mut look: Look) {
        let Some(s) = self.players.get_mut(&id) else { return };
        for slot in SLOTS {
            let row = look.wear[slot as usize];
            if look.item(slot).price > 0 && !s.owned.contains(&(slot as u8, row)) {
                look.put_on(slot, 0);
            }
        }
        s.look = look;
        self.profile_changed(id);
    }

    fn on_set_voice(&mut self, id: u32, voice: Voice) {
        if let Some(s) = self.players.get_mut(&id) {
            s.voice = voice;
            self.profile_changed(id);
        }
    }

    fn on_rename(&mut self, id: u32, name: &str, now: u64) {
        let name = clean_text(name, MAX_NAME_CHARS);
        let Some(s) = self.players.get_mut(&id) else { return };
        if !name.is_empty() {
            s.name = name.clone();
            let who = s.who();
            if let Some(home) = self.places.isles.get_mut(&who) {
                home.name = name.clone();
            }
            self.rename_float(who, name, now);
            self.profile_changed(id);
        }
    }

    fn profile_changed(&mut self, id: u32) {
        let Some(s) = self.players.get(&id) else { return };
        saved("a profile", self.db.save_profile(s.account, &s.name, &s.look, s.voice));
        let player = s.player(id);
        self.tell_around(id, &ServerMsg::Player(player));
    }

    pub fn tick(&mut self, now: u64) {
        let raining = is_raining(now);
        if raining != self.raining {
            self.raining = raining;
            self.broadcast(&ServerMsg::Weather { raining });
        }

        self.tick_strays(now);
        self.tick_lines(now);
        self.tick_toys();
        self.tick_play(now);
        self.tick_rooms(now);
        self.tick_offers(now);
        self.tick_isles(now);
        self.tick_holds(now);
        self.tick_boats();
        self.tick_sleeper(now);

        let mut moved: HashMap<u32, Vec<_>> = HashMap::new();
        for (id, s) in self.players.iter_mut().filter(|(_, s)| s.moved) {
            s.moved = false;
            moved.entry(s.place).or_default().push((*id, s.motion));
        }
        for (place, pups) in moved {
            self.tell(place, &ServerMsg::Moved(pups));
        }

        for id in std::mem::take(&mut self.lagging) {
            self.leave(id, now);
        }
    }

    fn tick_lines(&mut self, now: u64) {
        let mut bites = Vec::new();
        let mut over = Vec::new();
        for (id, s) in &mut self.players {
            let Some(line) = &mut s.line else { continue };
            line.watch_whale(now, &mut self.rng);
            match &line.state {
                LineState::Waiting { until, idle } if now >= *until => {
                    if let Some((who, other)) = line.stray.and_then(|who| Some((who, self.strays.get(who)?))) {
                        // It is the same fish, whatever bites here now.
                        let (seed, catch) = (other.seed, other.catch);
                        line.state = LineState::Bite { seed, catch, luck: 0, until: now + BITE_WINDOW_MS, idle: false };
                        bites.push((*id, seed, catch, Some((who, other.tired))));
                        continue;
                    }
                    let seed = self.rng.next_u64() as u32;
                    let mut luck = self.rng.next_u64() as u32;
                    if line.under {
                        luck = luck.max(self.rng.next_u64() as u32);
                    }
                    let idle = *idle;
                    let water = waters(&self.places, self.raining, s.place, line, now);
                    let known = |id: u16| s.log.contains_key(&id);
                    let riches = self.places.map(s.place).riches(line.at.0 as i32, line.at.1 as i32);
                    let Some(catch) = rules::roll(&water, rules::rarity_in(riches, luck, 0), known, &mut self.rng) else {
                        line.state = LineState::Waiting { until: now + secs(&mut self.rng, IDLE_BITE_SECS), idle };
                        continue;
                    };
                    line.state = LineState::Bite { seed, catch, luck, until: now + BITE_WINDOW_MS, idle };
                    bites.push((*id, seed, catch, None));
                }
                LineState::Bite { until, idle, .. } if now >= *until => {
                    over.push((*id, idle.then_some(By::Pup)));
                }
                LineState::Reeling { swing_from, .. } if now >= swing_from + TAP_TIMEOUT_MS => {
                    over.push((*id, None));
                }
                _ => {}
            }
        }
        for (id, seed, catch, stray) in bites {
            let (rarity, shadow) = (catch.rarity(), catch.shadow());
            self.send(id, &ServerMsg::Bite { seed, rarity, shadow, stray });
            if rarity >= SEEN_FROM {
                self.tell_around(id, &ServerMsg::Hooked { id, fish: Some((rarity, shadow)) });
            }
        }
        for (id, landed) in over {
            self.end_bite(id, landed, now);
        }
    }
}

/// What can bite on a line now.
fn waters(places: &isles::Places, raining: bool, place: u32, line: &Line, now: u64) -> Conditions {
    Conditions {
        location: 0,
        zone: line.zone,
        time: rules::time_mask(rules::minute_of_day(now)),
        raining,
        home: places.map(place).home(line.at.0 as i32, line.at.1 as i32),
        under: line.under,
    }
}

fn secs(rng: &mut Rng, (lo, hi): (u32, u32)) -> u64 {
    rng.range(lo * 1000, hi * 1000) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use pup_shared::map::Map;
    use pup_shared::map::CAST_GIVE;
    use pup_shared::proto::{Dir, Pose, VERSION};
    use pup_shared::reel::Swing;
    use tokio::sync::mpsc::{Receiver, channel};

    pub(super) const T0: u64 = 1_800_000_000_000;

    pub(super) struct Client {
        pub id: u32,
        rx: Receiver<Bytes>,
    }

    impl Client {
        pub fn read(&mut self) -> Vec<ServerMsg> {
            std::iter::from_fn(|| self.rx.try_recv().ok())
                .map(|b| ServerMsg::decode(&b).expect("undecodable message"))
                .collect()
        }
    }

    pub(super) fn game() -> Game {
        Game::new(Db::in_memory(), 1, T0)
    }

    pub(super) fn join(g: &mut Game, code: &str, name: &str, now: u64) -> Client {
        let (tx, rx) = channel(4096);
        let id = g.join(tx, VERSION, code, name, now).expect("refused");
        Client { id, rx }
    }

    /// The recovery code of a pup that is new in the game.
    pub(super) fn code_of(c: &mut Client) -> String {
        match c.read().into_iter().next() {
            Some(ServerMsg::Welcome { code, .. }) => code,
            other => panic!("expected a welcome, got {other:?}"),
        }
    }

    /// The newest news about a toy.
    pub(super) fn last_toy(c: &mut Client) -> pup_shared::toys::Placed {
        let toys = c.read().into_iter().filter_map(|m| if let ServerMsg::Toy(t) = m { Some(t) } else { None });
        toys.last().expect("no toy was sent")
    }

    /// Puts the player on the south dock and casts into the lake.
    fn go_fishing(g: &mut Game, c: &mut Client, now: u64) {
        let (x, y) = dock_end(&g.places.lake);
        g.players.get_mut(&c.id).unwrap().motion = Motion { x, y, ..Motion::default() };
        g.handle(c.id, ClientMsg::Cast { x, y: y - 60 }, now);
        assert!(
            c.read().contains(&ServerMsg::Bobber { id: c.id, at: Some((x, y - 60)) }),
            "the cast was not accepted"
        );
    }

    fn dock_end(map: &Map) -> (u16, u16) {
        let x = map.spawn.0;
        let y = (0..map.spawn.1).step_by(4).find(|&y| map.walkable(x, y) && y > 30 * 16);
        (x as u16, y.unwrap() as u16)
    }

    fn perfect(s: Swing) -> u16 {
        (0..s.period_ms).min_by_key(|&t| s.marker(t).abs_diff(s.centre)).unwrap() as u16
    }

    #[test]
    fn players_see_each_other_come_and_go() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let mut b = join(&mut g, "", "  ", T0);
        let names = |msgs: Vec<ServerMsg>| -> Vec<String> {
            msgs.into_iter()
                .filter_map(|m| if let ServerMsg::Player(p) = m { Some(p.name) } else { None })
                .collect()
        };
        assert_eq!(names(a.read()), ["Rex", "Pup"]);
        assert_eq!(names(b.read()), ["Rex", "Pup"]);
        g.leave(b.id, T0);
        assert_eq!(a.read(), [ServerMsg::Left(b.id)]);
        assert_eq!(g.online(), 1);
    }

    #[test]
    fn an_hour_away_fills_the_collection_and_survives_a_reconnect() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        let code = code_of(&mut c);
        go_fishing(&mut g, &mut c, T0);
        let end = T0 + 3_600_000;
        for now in (T0..end).step_by(TICK_MS as usize) {
            g.tick(now);
        }
        let caught =
            c.read().iter().filter(|m| matches!(m, ServerMsg::Caught { .. })).count() as u32;
        assert!((28..=75).contains(&caught), "{caught} fish in an hour");
        let coins = g.players[&c.id].coins;
        assert!(coins >= caught * 3);

        g.leave(c.id, end);
        let mut c = join(&mut g, &code, "", end);
        let msgs = c.read();
        let ServerMsg::Welcome { code, coins: restored, log, .. } = &msgs[0] else { panic!() };
        assert_eq!((code.as_str(), *restored), ("", coins));
        assert_eq!(log.iter().map(|e| e.count).sum::<u32>(), caught);
    }

    /// Ticks until the next bite and returns the time and the reel.
    fn wait_for_bite(g: &mut Game, c: &mut Client, mut now: u64) -> (u64, Reel) {
        for _ in 0..2_000 {
            now += TICK_MS;
            g.tick(now);
            for m in c.read() {
                if let ServerMsg::Bite { seed, rarity, .. } = m {
                    return (now, Reel::new(seed, rarity));
                }
            }
        }
        panic!("no bite");
    }

    /// Reels in with nothing but gold, and returns what the player is told and
    /// what was on the line in the end.
    fn reel_in(g: &mut Game, c: &mut Client, (mut now, mut mine): (u64, Reel)) -> (u64, Vec<ServerMsg>, Reel) {
        g.handle(c.id, ClientMsg::StartReel, now);
        loop {
            let t_ms = perfect(mine.swing());
            now += t_ms as u64 + 80; // some network delay
            g.handle(c.id, ClientMsg::Tap { t_ms }, now);
            if let Step::Done(quality) = mine.tap(t_ms as u32).1 {
                assert_eq!(quality, 100);
                let msgs = c.read();
                let Some(ServerMsg::Hooked { fish: Some((rarity, _)), .. }) = msgs.first() else { return (now, msgs, mine) };
                assert!(!mine.pulled && *rarity == mine.rarity + 1, "{msgs:?}");
                mine.pulls_again(*rarity);
                now += CALM_MS + DIVE_MS;
            }
        }
    }

    #[test]
    fn good_reeling_lands_what_was_on_the_line() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        go_fishing(&mut g, &mut c, T0);
        let (mut now, mut pulls) = (T0, 0);
        for _ in 0..60 {
            let bite = wait_for_bite(&mut g, &mut c, now);
            let (landed_at, msgs, mine) = reel_in(&mut g, &mut c, bite);
            now = landed_at;
            pulls += mine.pulled as u32;
            let Some(ServerMsg::Caught { species, .. }) = msgs.iter().find(|m| matches!(m, ServerMsg::Caught { .. })) else {
                panic!("{msgs:?}")
            };
            assert_eq!(pup_shared::fish::get(*species).unwrap().rarity as u8, mine.rarity);
            assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Coins(n) if *n > 0)), "{msgs:?}");
        }
        assert!((4..30).contains(&pulls), "{pulls} of 60 pulled again");
    }

    #[test]
    fn others_see_what_is_at_least_rare() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        let mut friend = join(&mut g, "", "Mochi", T0);
        go_fishing(&mut g, &mut c, T0);
        friend.read();
        let (mut now, mut seen) = (T0, 0);
        for _ in 0..200 {
            let (bite, mine) = wait_for_bite(&mut g, &mut c, now);
            let hooked = |msgs: Vec<ServerMsg>| -> Vec<_> {
                msgs.into_iter().filter_map(|m| if let ServerMsg::Hooked { id, fish } = m { Some((id, fish.map(|f| f.0))) } else { None }).collect()
            };
            let rare = mine.rarity >= SEEN_FROM;
            assert_eq!(hooked(friend.read()), if rare { vec![(c.id, Some(mine.rarity))] } else { vec![] });
            // Who comes only now sees it too.
            let mut late = join(&mut g, "", "Bonbon", bite);
            assert_eq!(hooked(late.read()), if rare { vec![(c.id, Some(mine.rarity))] } else { vec![] });
            g.leave(late.id, bite);
            // It gets away.
            g.handle(c.id, ClientMsg::StartReel, bite);
            now = bite + 1;
            g.handle(c.id, ClientMsg::Tap { t_ms: 9_000 }, now);
            assert_eq!(hooked(friend.read()), if rare { vec![(c.id, None)] } else { vec![] });
            seen += rare as u32;
        }
        assert!(seen > 0);
    }

    #[test]
    fn made_up_tap_times_lose_the_fish() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        go_fishing(&mut g, &mut c, T0);
        let (now, _) = wait_for_bite(&mut g, &mut c, T0);
        g.handle(c.id, ClientMsg::StartReel, now);
        g.handle(c.id, ClientMsg::Tap { t_ms: 1_500 }, now + 1);
        assert!(c.read().contains(&ServerMsg::BiteOver { alone: false }));
        assert_eq!(g.players[&c.id].coins, 0);
    }

    #[test]
    fn recasting_without_reeling_catches_nothing() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        let mut now = T0;
        for _ in 0..20 {
            go_fishing(&mut g, &mut c, now);
            let (bite, _) = wait_for_bite(&mut g, &mut c, now);
            now = bite + BITE_WINDOW_MS;
            g.tick(now);
            let msgs = c.read();
            assert!(msgs.contains(&ServerMsg::BiteOver { alone: false }), "{msgs:?}");
        }
        assert!(g.players[&c.id].log.is_empty());
    }

    #[test]
    fn the_pup_fishes_alone_until_the_player_is_back() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        go_fishing(&mut g, &mut c, T0);
        let mut now = T0;
        for missed in 1..=AWAY_AFTER {
            now = wait_for_bite(&mut g, &mut c, now).0;
            now += BITE_WINDOW_MS;
            g.tick(now);
            assert_eq!(c.read(), [ServerMsg::BiteOver { alone: missed == AWAY_AFTER }]);
        }
        // Nothing to reel in, so this means: I am here.
        g.handle(c.id, ClientMsg::StartReel, now);
        assert_eq!(c.read(), [ServerMsg::BiteOver { alone: false }]);
        let (bite, _) = wait_for_bite(&mut g, &mut c, now);
        assert!(bite - now <= ACTIVE_BITE_SECS.1 as u64 * 1000 + TICK_MS, "the bite took {} ms", bite - now);
    }

    #[test]
    fn walking_is_checked_and_pulls_the_line_in_after_some_steps() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        c.read();
        let start = g.players[&c.id].motion;
        let step = Motion { x: start.x + 7, dir: Dir::Right, pose: Pose::Walk, ..start };
        g.handle(c.id, ClientMsg::Move(step), T0 + 100);
        assert_eq!(g.players[&c.id].motion, step);

        let (x, y) = dock_end(&g.places.lake);
        g.handle(c.id, ClientMsg::Move(Motion { x, y, ..step }), T0 + 200);
        assert_eq!(c.read(), [ServerMsg::MoveBack(step)], "teleporting must be refused");

        go_fishing(&mut g, &mut c, T0 + 300);
        let sit = Motion { pose: Pose::Sit, ..g.players[&c.id].motion };
        g.handle(c.id, ClientMsg::Move(sit), T0 + 400);
        assert!(g.players[&c.id].line.is_some(), "sitting down keeps the line out");
        // To and fro beside the float, for as long as the player likes.
        for (n, y) in [4, 20, CAST_GIVE as u16, 9, 0, 15].into_iter().enumerate() {
            g.handle(c.id, ClientMsg::Move(Motion { y: sit.y + y, ..sit }), T0 + 500 + n as u64 * 300);
            assert_eq!(g.players[&c.id].motion.y, sit.y + y);
            assert!(g.players[&c.id].line.is_some(), "{y} pixels away");
        }
        g.handle(c.id, ClientMsg::Move(Motion { y: sit.y + CAST_GIVE as u16 + 1, ..sit }), T0 + 2_500);
        assert!(g.players[&c.id].line.is_none(), "nobody walks away with the line out");
    }

    #[test]
    fn steps_may_arrive_late_and_all_at_once() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        c.read();
        let start = g.players[&c.id].motion;
        // Four seconds of walking to and fro, held back by the network.
        for n in 1..=40 {
            let x = start.x + if n % 2 == 0 { 0 } else { 7 };
            g.handle(c.id, ClientMsg::Move(Motion { x, pose: Pose::Walk, ..start }), T0 + 4_000);
        }
        assert!(!c.read().iter().any(|m| matches!(m, ServerMsg::MoveBack(_))));
    }

    #[test]
    fn skins_must_be_paid_for() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        let (hat, row) = (0, 3); // bucket hat, 60 coins
        let mut wearing = look::presets()[5].1;
        wearing.put_on(look::Slot::Hat, row);
        g.handle(c.id, ClientMsg::Buy { slot: hat, row }, T0);
        g.handle(c.id, ClientMsg::SetLook(wearing), T0);
        let mut bare = wearing;
        bare.put_on(look::Slot::Hat, 0);
        assert_eq!(g.players[&c.id].look, bare, "the body changes, the hat stays in the shop");

        g.players.get_mut(&c.id).unwrap().coins = 100;
        g.handle(c.id, ClientMsg::Buy { slot: hat, row }, T0);
        g.handle(c.id, ClientMsg::Buy { slot: hat, row }, T0);
        g.handle(c.id, ClientMsg::SetLook(wearing), T0);
        assert_eq!(g.players[&c.id].coins, 40, "paid exactly once");
        assert_eq!(g.players[&c.id].look, wearing);
        assert!(c.read().contains(&ServerMsg::Owned { slot: hat, row }));

        // Rows and slots that do not exist are ignored.
        g.handle(c.id, ClientMsg::Buy { slot: 9, row: 200 }, T0);
    }

    #[test]
    fn the_body_is_free_to_design() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        c.read();
        let mut mine = look::presets()[13].1;
        mine.colors[0] = 0x12AB34;
        mine.mark[12] = 4;
        g.handle(c.id, ClientMsg::SetLook(mine), T0);
        assert!(matches!(&c.read()[..], [ServerMsg::Player(p)] if p.look == mine));
    }

    #[test]
    fn everybody_hears_the_chosen_voice() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let mut b = join(&mut g, "", "Bára", T0);
        let code = code_of(&mut a);
        b.read();
        let voice = Voice { kind: 3, pitch: 10, speed: 90, melody: 0 };
        g.handle(a.id, ClientMsg::SetVoice(voice), T0);
        assert!(matches!(&b.read()[..], [ServerMsg::Player(p)] if p.voice == voice));
        g.leave(a.id, T0);
        let a = join(&mut g, &code, "", T0);
        assert_eq!(g.players[&a.id].voice, voice);
    }

    #[test]
    fn chat_is_passed_on_but_cannot_flood() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let mut b = join(&mut g, "", "Bára", T0);
        a.read();
        b.read();
        for i in 0..20 {
            g.handle(a.id, ClientMsg::Chat(format!("haf {i}")), T0 + i);
        }
        let heard = b.read();
        assert_eq!(heard.len(), 5);
        assert_eq!(heard[0], ServerMsg::Chat { id: a.id, text: "haf 0".into() });
        g.handle(a.id, ClientMsg::Chat("again".into()), T0 + 5_000);
        assert_eq!(b.read().len(), 1);
    }

    #[test]
    fn others_see_who_writes() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let mut b = join(&mut g, "", "Bára", T0);
        a.read();
        b.read();
        let writes = |on| ServerMsg::Writes { id: a.id, on };
        // Nobody stops who never began, and every key is not news.
        g.handle(a.id, ClientMsg::Writes(false), T0);
        for i in 0..20 {
            g.handle(a.id, ClientMsg::Writes(true), T0 + i * 10);
        }
        assert_eq!(b.read(), [writes(true)]);
        g.handle(a.id, ClientMsg::Writes(true), T0 + 2_500);
        g.handle(a.id, ClientMsg::Writes(false), T0 + 2_600);
        g.handle(a.id, ClientMsg::Writes(false), T0 + 2_700);
        assert_eq!(b.read(), [writes(true), writes(false)]);
        // After a message the next one can be seen at once.
        g.handle(a.id, ClientMsg::Writes(true), T0 + 2_800);
        g.handle(a.id, ClientMsg::Chat("haf".into()), T0 + 2_900);
        g.handle(a.id, ClientMsg::Writes(true), T0 + 3_000);
        assert_eq!(b.read(), [writes(true), ServerMsg::Chat { id: a.id, text: "haf".into() }, writes(true)]);
        assert!(!a.read().iter().any(|m| matches!(m, ServerMsg::Writes { .. })), "the writer knows");
    }

    #[test]
    fn new_pups_have_room() {
        let mut g = game();
        for n in 0..12 {
            join(&mut g, "", "Rex", T0 + n);
        }
        let at: Vec<_> = g.players.values().map(|s| (s.motion.x as i32, s.motion.y as i32)).collect();
        for (n, a) in at.iter().enumerate() {
            assert!(at[..n].iter().all(|b| (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2) >= 18 * 18), "{at:?}");
        }
    }

    #[test]
    fn the_same_account_plays_only_once() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let code = code_of(&mut a);
        let there = Motion { x: g.players[&a.id].motion.x + 7, ..g.players[&a.id].motion };
        g.handle(a.id, ClientMsg::Move(there), T0 + 100);
        let b = join(&mut g, &code, "", T0 + 200);
        assert!(matches!(a.read().as_slice(), [ServerMsg::Refused(_)]));
        assert_eq!(g.online(), 1);
        assert_eq!(g.players[&b.id].motion.x, there.x, "the pup goes on from where it was");
    }

    #[test]
    fn a_stuck_connection_is_dropped() {
        let mut g = game();
        let (tx, _rx) = channel(4);
        g.join(tx, VERSION, "", "Stuck", T0).unwrap();
        let a = join(&mut g, "", "Rex", T0);
        for i in 0..5 {
            g.handle(a.id, ClientMsg::Chat("haf".into()), T0 + i);
        }
        g.tick(T0 + 100);
        assert_eq!(g.online(), 1);
    }
}
