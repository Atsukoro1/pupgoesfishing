//! The world. One task owns a `Game` and feeds it messages and ticks, so there
//! are no locks. Time is always passed in, which lets tests skip hours.
//!
//! Pups are at the lake or on an isle. They only see and hear who is in the
//! same place.

mod hold;
mod isles;
mod together;
mod toys;
mod travel;

use crate::db::{Account, Db};
use axum::body::Bytes;
use pup_shared::isle::{ISLE_SLOT, ITEMS, LAND_SLOT, LEVELS};
use pup_shared::look::{self, Look, SLOTS};
use pup_shared::map::hash;
use pup_shared::proto::{
    self, ClientMsg, LogEntry, MAX_CHAT_CHARS, MAX_NAME_CHARS, Motion, Player, ServerMsg,
    clean_text,
};
use pup_shared::reel::{BITE_WINDOW_MS, Reel, Step, TAP_TIMEOUT_MS, TAP_TOLERANCE_MS};
use pup_shared::rng::Rng;
use pup_shared::rules::{self, ACTIVE_BITE_SECS, Conditions, IDLE_BITE_SECS};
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
    at: (u16, u16),
    zone: u8,
    state: LineState,
    /// Bites in a row that nobody answered.
    missed: u32,
}

/// After so many missed bites the player is thought to be away.
const AWAY_AFTER: u32 = 3;

enum LineState {
    /// `idle` marks the slow rhythm for players who are away. Only those bites
    /// are landed by the pup alone; after a fresh cast an ignored bite is
    /// lost, or recasting all the time would beat waiting.
    Waiting { until: u64, idle: bool },
    /// `luck` decides how rare the fish is, see `rules::at_least`.
    Bite { seed: u32, luck: u32, until: u64, idle: bool },
    Reeling { reel: Reel, luck: u32, swing_from: u64 },
}

/// What a pup hears about a fish that is gone.
fn got_away(luck: u32) -> &'static str {
    match rules::at_least(luck) {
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
    /// The lake, or the `who` of the pup whose isle it is.
    place: u32,
    /// Where the pup left the lake, while it is on an isle.
    lake: Option<(u16, u16)>,
    motion: Motion,
    moved: bool,
    line: Option<Line>,
    frames: Bucket,
    actions: Bucket,
    /// Travelling, and what the owner of an isle decides.
    plans: Bucket,
    chats: Bucket,
    steps: Bucket,
    edits: Bucket,
    /// Changes of the light on an isle.
    lights: Bucket,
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
    /// Who is on a leash or in a cage.
    holds: HashMap<u32, hold::Hold>,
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
        Game {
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
            next_id: 1,
            raining: is_raining(now),
            lagging: Vec::new(),
        }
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
        };
        self.players.insert(id, session);
        let welcome = ServerMsg::Welcome {
            id,
            code,
            server_ms: now,
            raining: self.raining,
            coins: account.coins,
            owned: account.owned,
            log: account.log,
        };
        self.send(id, &welcome);
        self.arrive(id);
        if account.stay.is_some() && place == LAKE {
            self.notice(id, "The isle where you were is not open to you now, so you are back at the lake.");
        }
        id
    }

    pub fn leave(&mut self, id: u32, now: u64) {
        if let Some(s) = self.players.remove(&id) {
            self.forget_holds(id, s.place);
            self.forget_offers(id);
            self.rise(id);
            self.pack_toy(id);
            self.save_place(&s, now);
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
            ClientMsg::PullIn => self.pull_in(id),
            ClientMsg::StartReel => self.on_start_reel(id, now),
            ClientMsg::Tap { t_ms } => self.on_tap(id, t_ms, now),
            ClientMsg::Chat(text) => self.on_chat(id, &text, now),
            ClientMsg::Emote(emote) if emote < EMOTES => {
                self.tell_around(id, &ServerMsg::Emote { id, emote });
            }
            ClientMsg::Emote(_) => {}
            ClientMsg::Buy { slot, row } => self.on_buy(id, slot, row, now),
            ClientMsg::SetLook(look) => self.on_set_look(id, look),
            ClientMsg::Rename(name) => self.on_rename(id, &name),
            ClientMsg::SetVoice(voice) => self.on_set_voice(id, voice),
            ClientMsg::PutToy(kind) => self.on_put_toy(id, kind),
            ClientMsg::PackToy => self.pack_toy(id),
            ClientMsg::UseToy { owner, act } => self.on_use_toy(id, owner, act),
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
        }
    }

    fn on_move(&mut self, id: u32, to: Motion, now: u64) {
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
            self.pull_in(id);
            self.walked(id, to);
        } else if to != from {
            s.motion = to;
            s.moved = true;
        }
    }

    fn on_cast(&mut self, id: u32, at: (u16, u16), now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let from = (s.motion.x as i32, s.motion.y as i32);
        let Some(zone) = self.places.map(s.place).cast_zone(from, (at.0 as i32, at.1 as i32)) else {
            return self.notice(id, "The line does not reach the water there.");
        };
        let until = now + secs(&mut self.rng, ACTIVE_BITE_SECS);
        // Casting again while waiting does not start the wait again.
        let until = match &s.line {
            Some(Line { state: LineState::Waiting { until: old, idle: false }, .. }) => *old,
            _ => until,
        };
        s.line = Some(Line { at, zone, state: LineState::Waiting { until, idle: false }, missed: 0 });
        self.tell_around(id, &ServerMsg::Bobber { id, at: Some(at) });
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
        if let Some(Line { state: LineState::Reeling { luck, .. }, .. }) = line {
            let lost = got_away(*luck);
            self.notice(id, lost);
        }
        self.pull_in(id);
    }

    fn on_start_reel(&mut self, id: u32, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        match &mut s.line {
            Some(Line { state, .. }) if matches!(state, LineState::Bite { .. }) => {
                let LineState::Bite { seed, luck, .. } = *state else { return };
                *state = LineState::Reeling { reel: Reel::new(seed), luck, swing_from: now };
            }
            // The player is back and wants to fish along.
            Some(Line { state: state @ LineState::Waiting { idle: true, .. }, missed, .. }) => {
                *missed = 0;
                *state = LineState::Waiting { until: now + secs(&mut self.rng, ACTIVE_BITE_SECS), idle: false };
                self.send(id, &ServerMsg::BiteOver { alone: false });
            }
            // Too late: tell the browser to close the minigame.
            _ => self.send(id, &ServerMsg::BiteOver { alone: false }),
        }
    }

    fn on_tap(&mut self, id: u32, t_ms: u16, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let Some(Line { state: LineState::Reeling { reel, luck, swing_from }, .. }) = &mut s.line else {
            return;
        };
        // The browser says when it tapped, but only within what the server saw.
        let honest = (now - *swing_from).abs_diff(t_ms as u64) <= TAP_TOLERANCE_MS;
        *swing_from = now;
        let step = if honest { reel.tap(t_ms as u32) } else { Step::Lost };
        let lost = got_away(*luck);
        match step {
            Step::Hit | Step::Miss => {}
            Step::Landed(quality) => self.end_bite(id, Some(quality), true, now),
            Step::Lost => {
                self.notice(id, lost);
                self.end_bite(id, None, true, now);
            }
        }
    }

    /// Ends a bite, with a fish if `quality` is given, and waits for the next.
    /// `answered` tells whether the player did something about it.
    fn end_bite(&mut self, id: u32, quality: Option<u32>, answered: bool, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let Some(line) = &mut s.line else { return };
        let luck = match line.state {
            LineState::Bite { luck, .. } | LineState::Reeling { luck, .. } => luck,
            LineState::Waiting { .. } => 0,
        };
        line.missed = if answered { 0 } else { line.missed + 1 };
        let idle = line.missed >= AWAY_AFTER;
        let wait = secs(&mut self.rng, if idle { IDLE_BITE_SECS } else { ACTIVE_BITE_SECS });
        line.state = LineState::Waiting { until: now + wait, idle };
        let conditions = Conditions {
            location: 0,
            zone: line.zone,
            time: rules::time_mask(rules::minute_of_day(now)),
            raining: self.raining,
            home: self.places.map(s.place).home(line.at.0 as i32, line.at.1 as i32),
        };
        let known = |id: u16| s.log.contains_key(&id);
        let catch = quality.and_then(|q| rules::roll(&conditions, q, luck, known, &mut self.rng));
        let Some(catch) = catch else {
            return self.send(id, &ServerMsg::BiteOver { alone: idle });
        };

        let entry = s.log.entry(catch.species).or_insert(LogEntry {
            species: catch.species,
            count: 0,
            best_mm: 0,
            shinies: 0,
        });
        let first = entry.count == 0;
        entry.count += 1;
        entry.best_mm = entry.best_mm.max(catch.size_mm);
        entry.shinies = entry.shinies.saturating_add(catch.shiny as u16);
        s.coins = s.coins.saturating_add(rules::reward(&catch, first));
        let coins = s.coins;
        saved("a catch", self.db.save_catch(s.account, entry, coins));
        self.tell_around(id, &ServerMsg::Caught {
            id,
            species: catch.species,
            size_mm: catch.size_mm,
            shiny: catch.shiny,
        });
        self.send(id, &ServerMsg::Coins(coins));
    }

    fn on_chat(&mut self, id: u32, text: &str, now: u64) {
        let text = clean_text(text, MAX_CHAT_CHARS);
        let Some(s) = self.players.get_mut(&id) else { return };
        if text.is_empty() {
            return;
        }
        if !s.chats.take(1.0, now) {
            return self.notice(id, "You are writing too fast. Wait a moment.");
        }
        self.tell_around(id, &ServerMsg::Chat { id, text });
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

    fn on_rename(&mut self, id: u32, name: &str) {
        let name = clean_text(name, MAX_NAME_CHARS);
        let Some(s) = self.players.get_mut(&id) else { return };
        if !name.is_empty() {
            s.name = name.clone();
            if let Some(home) = self.places.isles.get_mut(&s.who()) {
                home.name = name;
            }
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

        self.tick_lines(now);
        self.tick_toys();
        self.tick_offers(now);
        self.tick_isles(now);
        self.tick_holds(now);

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
            match &line.state {
                LineState::Waiting { until, idle } if now >= *until => {
                    let seed = self.rng.next_u64() as u32;
                    let luck = self.rng.next_u64() as u32;
                    let until = now + BITE_WINDOW_MS;
                    line.state = LineState::Bite { seed, luck, until, idle: *idle };
                    bites.push((*id, seed, rules::at_least(luck)));
                }
                LineState::Bite { until, idle, .. } if now >= *until => {
                    over.push((*id, idle.then_some(0)));
                }
                LineState::Reeling { swing_from, .. } if now >= swing_from + TAP_TIMEOUT_MS => {
                    over.push((*id, None));
                }
                _ => {}
            }
        }
        for (id, seed, at_least) in bites {
            self.send(id, &ServerMsg::Bite { seed, at_least });
        }
        for (id, quality) in over {
            self.end_bite(id, quality, false, now);
        }
    }
}

fn secs(rng: &mut Rng, (lo, hi): (u32, u32)) -> u64 {
    rng.range(lo * 1000, hi * 1000) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use pup_shared::map::Map;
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

    /// Ticks until the next bite and returns the time and seed.
    fn wait_for_bite(g: &mut Game, c: &mut Client, mut now: u64) -> (u64, u32) {
        for _ in 0..2_000 {
            now += TICK_MS;
            g.tick(now);
            for m in c.read() {
                if let ServerMsg::Bite { seed, .. } = m {
                    return (now, seed);
                }
            }
        }
        panic!("no bite");
    }

    #[test]
    fn good_reeling_lands_a_fish() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        go_fishing(&mut g, &mut c, T0);
        let (mut now, seed) = wait_for_bite(&mut g, &mut c, T0);
        g.handle(c.id, ClientMsg::StartReel, now);
        let mut mine = Reel::new(seed);
        loop {
            let t_ms = perfect(mine.swing());
            now += t_ms as u64 + 80; // some network delay
            g.handle(c.id, ClientMsg::Tap { t_ms }, now);
            if let Step::Landed(_) = mine.tap(t_ms as u32) {
                break;
            }
        }
        let msgs = c.read();
        assert!(matches!(msgs[0], ServerMsg::Caught { .. }), "{msgs:?}");
        assert!(matches!(msgs[1], ServerMsg::Coins(n) if n > 0), "{msgs:?}");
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
    fn walking_is_checked_and_pulls_the_line_in() {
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
        g.handle(c.id, ClientMsg::Move(Motion { x: sit.x + 4, ..sit }), T0 + 500);
        assert!(g.players[&c.id].line.is_none());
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
