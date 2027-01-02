//! Many random messages of a few pups who come, go, build and quarrel over
//! keys. Every one of them only believes what it was told, and has to know
//! exactly what is going on around it, and nothing about other places.

use super::super::tests::{Client, T0, code_of, join};
use super::super::{Db, TICK_MS};
use super::*;
use pup_shared::jukebox::Juke;
use pup_shared::isle::{AREA, CLIMATES, CORNER, ITEMS, LEVELS, NO_WALL, WALLS};
use pup_shared::map::{Prop, Tile, keeps_line};
use pup_shared::proto::{ClientMsg, Dir, Goal, LogEntry, Player};
use pup_shared::rng::Rng;
use pup_shared::room::place_of;
use pup_shared::together::{CAGE, HIGH_FIVE, KISS, LEASH};
use pup_shared::toys::{Act, EMPTY, Placed, State, TOY_SLOT, TOYS};
use std::collections::BTreeMap;

const PUPS: usize = 6;

/// What a browser knows about the place where its pup is.
#[derive(Default)]
struct View {
    me: u32,
    who: u32,
    place: Option<u32>,
    isle: Option<Isle>,
    /// What the owner of the isle has bought.
    stock: Vec<u8>,
    may_build: bool,
    pups: HashMap<u32, Player>,
    toys: HashMap<u32, Placed>,
    /// Whom a pup asked, and for what.
    offers: HashMap<u32, (u32, u8)>,
    /// Who is held by whom, and how.
    holds: HashMap<u32, (u32, u8)>,
    /// How many edits were sent and not answered yet.
    asked: usize,
}

/// How often something happened, so that the storm does not calm down unseen.
type Seen = BTreeMap<&'static str, usize>;

impl View {
    fn pup(&mut self, id: u32) -> &mut Player {
        self.pups.get_mut(&id).unwrap_or_else(|| panic!("news about {id}, who is not here"))
    }

    /// Learns from a message what a browser would.
    fn hear(&mut self, msg: ServerMsg, seen: &mut Seen) {
        let name = match msg {
            ServerMsg::Welcome { id, .. } => {
                self.me = id;
                "welcome"
            }
            ServerMsg::Place { owner, build, isle, title, .. } => {
                self.isle = Isle::from_bytes(&isle);
                let shop = of_place(owner).is_some();
                assert_eq!(self.isle.is_some(), owner != LAKE && !shop, "an isle belongs to an owner");
                assert_eq!(title.is_empty(), owner == LAKE || shop);
                self.stock.clear();
                self.pups.clear();
                self.toys.clear();
                self.offers.clear();
                self.holds.clear();
                self.place = Some(owner);
                self.may_build = build;
                if shop { "shop" } else if owner == LAKE || owner == self.who { "home" } else { "visit" }
            }
            _ if self.place.is_none() => panic!("before the first place came {msg:?}"),
            ServerMsg::Player(p) => {
                self.pups.insert(p.id, p);
                "player"
            }
            ServerMsg::Left(id) => {
                assert_ne!(id, self.me, "nobody sees themselves leave");
                assert!(!self.toys.contains_key(&id), "a toy is left behind");
                assert!(self.holds.iter().all(|(held, (by, _))| *held != id && *by != id), "a leash is left behind");
                assert!(self.pups.remove(&id).is_some(), "{id} left without having been here");
                "left"
            }
            ServerMsg::Moved(pups) => {
                pups.into_iter().for_each(|(id, motion)| self.pup(id).motion = motion);
                "moved"
            }
            ServerMsg::MoveBack(motion) => {
                self.pup(self.me).motion = motion;
                "back"
            }
            ServerMsg::Bobber { id, at } => {
                self.pup(id).bobber = at;
                "bobber"
            }
            ServerMsg::Caught { id, species, .. } => {
                self.pup(id).profile.smell = Some(species);
                "caught"
            }
            ServerMsg::Earned { id, .. } => {
                self.pup(id);
                "earned"
            }
            ServerMsg::Profile { id, profile } => {
                self.pup(id).profile = profile;
                "profile"
            }
            ServerMsg::Chat { id, .. } | ServerMsg::Emote { id, .. } => {
                self.pup(id);
                "chat"
            }
            ServerMsg::Tally { row, count } => {
                assert!((row as usize) < pup_shared::byname::TALLIES && count > 0);
                "tally"
            }
            ServerMsg::Listens { id, .. } => {
                self.pup(id);
                "listens"
            }
            ServerMsg::Room(room) => {
                if let Some(room) = room {
                    assert!(room.pups.iter().any(|(id, _)| *id == self.me), "only listeners hear of it");
                }
                "room"
            }
            ServerMsg::Writes { id, .. } => {
                assert_ne!(id, self.me, "nobody is told what they do themselves");
                self.pup(id);
                "writes"
            }
            ServerMsg::Toy(toy) => {
                self.pup(toy.owner);
                if let State::Table(t) = &toy.state {
                    assert!(t.seats.iter().all(|id| *id == EMPTY || self.pups.contains_key(id)), "somebody sits there");
                }
                self.toys.insert(toy.owner, toy);
                "toy"
            }
            ServerMsg::ToyGone(owner) => {
                assert!(self.toys.remove(&owner).is_some(), "a toy vanished that was not here");
                "toy gone"
            }
            ServerMsg::Offer { from, to, deed } => {
                assert!(from == self.me || to == self.me, "an offer between others");
                self.pup(from);
                self.pup(to);
                self.offers.insert(from, (to, deed));
                "offer"
            }
            ServerMsg::OfferOver { from, to } => {
                assert_eq!(self.offers.remove(&from).map(|o| o.0), Some(to));
                "offer over"
            }
            ServerMsg::Together { a, b, at, .. } => {
                self.pup(b);
                self.pup(a).motion = at;
                "together"
            }
            ServerMsg::Held { id, by, kind, .. } => {
                self.pup(id);
                self.pup(by);
                assert!(self.holds.insert(id, (by, kind)).is_none(), "held twice");
                if kind == CAGE { "caged" } else { "leashed" }
            }
            ServerMsg::Freed { id, .. } => {
                assert!(self.holds.remove(&id).is_some(), "{id} was free already");
                "freed"
            }
            ServerMsg::Pulled(motion) => {
                self.pup(self.me).motion = motion;
                "pulled"
            }
            ServerMsg::Built { by, edit } => {
                self.isle.as_mut().expect("something was built at the lake").follow(&edit);
                if by == self.me {
                    self.asked -= 1;
                } else if by != 0 {
                    self.pup(by);
                }
                match edit {
                    Edit::Grow(_) => "grown",
                    _ if self.place != Some(self.pups[&by].who) => "built by a guest",
                    Edit::Door(..) => "door",
                    Edit::Ground(_) | Edit::Walls(_) => "laid",
                    _ => "built",
                }
            }
            ServerMsg::NotBuilt(_) => {
                self.asked -= 1;
                "not built"
            }
            ServerMsg::Stock(rows) => {
                assert!(self.isle.is_some(), "nothing is sold at the lake");
                self.stock = rows;
                "stock"
            }
            ServerMsg::MayBuild(may) => {
                assert_ne!(self.may_build, may, "this is no news");
                self.may_build = may;
                "may build"
            }
            ServerMsg::Invited { who, .. } => {
                assert_ne!(who, self.who);
                "invited"
            }
            ServerMsg::Isles { friends, hosts, .. } => {
                assert!(friends.iter().all(|f| f.who != self.who) && hosts.iter().all(|h| h.who != self.who));
                "isles"
            }
            // About the player alone, or the same everywhere.
            ServerMsg::Strays(_) => {
                assert_eq!(self.place, Some(LAKE), "floats on an isle");
                "strays"
            }
            ServerMsg::Boats(_) | ServerMsg::Ashore { .. } | ServerMsg::RowBack(_) => {
                assert_eq!(self.place, Some(LAKE), "boats on an isle");
                "boats"
            }
            ServerMsg::Bell => {
                assert_eq!(self.place, Some(LAKE), "the bell on an isle");
                "bell"
            }
            ServerMsg::Sleeper(_) => {
                assert_eq!(self.place, Some(LAKE), "the sleeper on an isle");
                "sleeper"
            }
            ServerMsg::Home { .. } | ServerMsg::Refused(_) | ServerMsg::Bite { .. } | ServerMsg::Hooked { .. } | ServerMsg::BiteOver { .. } | ServerMsg::Coins(_)
            | ServerMsg::Owned { .. } | ServerMsg::Weather { .. } | ServerMsg::Notice(_)
            | ServerMsg::NoticeOf { .. } => "other",
        };
        *seen.entry(name).or_default() += 1;
    }
}

struct Pup {
    code: String,
    who: u32,
    client: Option<Client>,
    view: View,
}

struct Storm {
    g: Game,
    now: u64,
    rng: Rng,
    pups: Vec<Pup>,
    /// The newest link of each isle.
    links: Vec<String>,
    seen: Seen,
}

impl Storm {
    fn new(seed: u64) -> Self {
        let mut g = Game::new(Db::in_memory(), seed, T0);
        let mut new_pup = |n: usize| {
            let mut c = join(&mut g, "", &format!("Pup {n}"), T0);
            let (code, who) = (code_of(&mut c), g.players[&c.id].who());
            g.leave(c.id, T0);
            let account = who as i64;
            // Some are rich, others have nothing.
            for row in (0..ITEMS.len() as u8).filter(|row| !(*row as usize + n).is_multiple_of(3)) {
                g.db.save_purchase(account, ISLE_SLOT, row, n as u32 * 4000).unwrap();
            }
            (0..TOYS.len() as u8).for_each(|row| g.db.save_purchase(account, TOY_SLOT, row, n as u32 * 4000).unwrap());
            let entry = LogEntry { species: n as u16, count: 1, best_mm: 99, shinies: 0 };
            g.db.save_catch(account, &entry, n as u32 * 4000).unwrap();
            Pup { code, who, client: None, view: View::default() }
        };
        let pups = (0..PUPS).map(&mut new_pup).collect();
        Storm { g, now: T0, rng: Rng::new(seed), pups, links: Vec::new(), seen: Seen::new() }
    }

    fn below(&mut self, n: usize) -> usize {
        self.rng.below(n as u32) as usize
    }

    fn anybody(&mut self) -> u32 {
        let n = self.below(PUPS + 1);
        self.pups.get(n).map_or_else(|| self.rng.below(12), |p| p.who)
    }

    /// The pup with this id, or a made up number.
    fn some_id(&mut self) -> u32 {
        let n = self.below(PUPS + 1);
        let id = self.pups.get(n).and_then(|p| Some(p.client.as_ref()?.id));
        id.unwrap_or_else(|| self.rng.below(200))
    }

    fn comes(&mut self, n: usize) {
        let client = join(&mut self.g, &self.pups[n].code, "", self.now);
        let pup = &mut self.pups[n];
        pup.view = View { who: pup.who, ..View::default() };
        // If the pup is in the game already, that one is sent away.
        if let Some(mut old) = pup.client.replace(client) {
            assert!(matches!(&old.read()[..], [ServerMsg::Refused(_)]));
        }
    }

    fn sends(&mut self, n: usize, msg: ClientMsg) {
        let Some(id) = self.pups[n].client.as_ref().map(|c| c.id) else { return };
        let mut frame = msg.encode();
        // Some browsers send nonsense.
        if self.below(12) == 0 {
            let at = self.below(frame.len());
            frame[at] = self.rng.below(256) as u8;
        }
        let Some(msg) = ClientMsg::decode(&frame) else { return };
        if matches!(msg, ClientMsg::Build(_)) {
            self.pups[n].view.asked += 1;
        }
        if let ClientMsg::Move(to) = msg {
            self.pups[n].view.pup(id).motion = to;
        }
        self.g.handle(id, msg, self.now);
    }

    fn tile(&mut self) -> (u8, u8) {
        // Mostly in the middle, where all isles have land.
        if self.below(5) > 0 {
            return (36 + self.below(24) as u8, 27 + self.below(18) as u8);
        }
        let mut any = |corner: i32, size: i32| corner as u8 - 1 + self.below(size as usize + 2) as u8;
        (any(CORNER.0, AREA.0), any(CORNER.1, AREA.1))
    }

    fn random_edit(&mut self, n: usize) -> Edit {
        let things = self.pups[n].view.isle.as_ref().map(|isle| isle.things.clone()).unwrap_or_default();
        let old = if things.is_empty() { None } else { Some(things[self.below(things.len())]) };
        let (tx, ty) = self.tile();
        let (x, y) = (tx as u16 * 16 + self.below(16) as u16, ty as u16 * 16 + self.below(16) as u16);
        match self.below(11) {
            0..=2 => {
                let size = [1, 2, 6, 17u16][self.below(4)];
                let codes = [Tile::Void, Tile::Moss, Tile::Shallow, Tile::Path, Tile::Deep].map(Tile::code);
                let code = if self.below(3) == 0 { self.rng.below(30) as u8 } else { codes[self.below(5)] };
                Edit::Ground((0..size * size).map(|i| (tx + (i % size) as u8, ty + (i / size) as u8, code)).collect())
            }
            3..=4 => {
                let wall = if self.below(3) == 0 { NO_WALL } else { self.rng.below(WALLS.len() as u32 + 1) as u8 };
                let along = self.below(2) == 0;
                Edit::Walls((0..5).map(|i| if along { (tx + i, ty, wall) } else { (tx, ty + i, wall) }).collect())
            }
            5..=6 => {
                let item = self.below(ITEMS.len());
                let look = self.rng.below(ITEMS[item].looks as u32) as u8;
                let fish = if self.below(3) == 0 { self.rng.below(PUPS as u32) as u16 } else { NO_FISH };
                let id = self.rng.below(60) as u16;
                Edit::Put(Thing { id, item: item as u8, look, flip: self.below(2) == 0, x, y, fish })
            }
            7 => old.map_or(Edit::Take(1), |old| match self.below(3) {
                0 => Edit::Take(old.id),
                1 => Edit::Change(Thing { x: x.min(old.x + 9), flip: !old.flip, ..old }),
                _ => Edit::Change(Thing { x, y, ..old }),
            }),
            8 => Edit::Door(x, y),
            9 => {
                let some = things.iter().filter(|t| t.id % 4 == 1).take(self.below(5) + 1);
                let put = Thing { id: 0, item: 22, look: 1, flip: false, x, y, fish: NO_FISH };
                Edit::Many(some.map(|t| Edit::Take(t.id)).chain([Edit::Put(put)]).collect())
            }
            _ if self.below(2) == 0 => Edit::Climate(self.below(CLIMATES.len() + 1) as u8),
            _ => Edit::Grow(2),
        }
    }

    /// A step, best towards somebody who can be seen.
    fn step(&mut self, n: usize) -> ClientMsg {
        let view = &self.pups[n].view;
        let mut to = view.pups[&view.me].motion;
        let mut others: Vec<_> = view.pups.values().filter(|p| p.id != view.me).map(|p| p.motion).collect();
        others.sort_by_key(|m| (m.x, m.y));
        // Whoever holds a leash goes for a walk.
        let leads = view.holds.values().any(|&(by, kind)| by == view.me && kind == LEASH);
        let near = |from: u16, to: u16, reach: i32| from as i32 + (to as i32 - from as i32).clamp(-reach, reach);
        let far = if self.below(9) == 0 { 60 } else { 30 };
        let (x, y) = if leads && self.below(4) > 0 {
            // Always the same way, or it would never get far.
            (to.x as i32 + if n % 2 == 0 { 34 } else { -34 }, to.y as i32 + self.below(41) as i32 - 20)
        } else if others.is_empty() || self.below(3) == 0 {
            (to.x as i32 + self.below(41) as i32 - 20, to.y as i32 + self.below(41) as i32 - 20)
        } else {
            let other = others[self.below(others.len())];
            (near(to.x, other.x, far), near(to.y, other.y, far))
        };
        (to.x, to.y) = (x.max(0) as u16, y.max(0) as u16);
        to.dir = [Dir::Down, Dir::Up, Dir::Left, Dir::Right][self.below(4)];
        to.pose = [Pose::Stand, Pose::Walk, Pose::Sit][self.below(3)];
        ClientMsg::Move(to)
    }

    fn cast(&mut self, n: usize) -> ClientMsg {
        let view = &self.pups[n].view;
        let me = view.pups[&view.me].motion;
        let (x, y) = (me.x as i32 + self.below(160) as i32 - 80, me.y as i32 + self.below(160) as i32 - 80);
        ClientMsg::Cast { x: x.max(0) as u16, y: y.max(0) as u16 }
    }

    /// Best somebody who is on the same isle.
    fn guest(&mut self, n: usize) -> u32 {
        let here: Vec<u32> = self.pups[n].view.pups.values().map(|p| p.who).filter(|who| *who != self.pups[n].who).collect();
        if here.is_empty() || self.below(4) == 0 { self.anybody() } else { *here.iter().min().unwrap_or(&0) }
    }

    fn random_message(&mut self, n: usize) -> ClientMsg {
        // Builders build, the others look for a place where they may.
        let build = self.pups[n].view.may_build || self.below(9) == 0;
        let view = &self.pups[n].view;
        let held = view.holds.keys().min().copied();
        let leads = view.holds.values().any(|&(by, kind)| by == view.me && kind == LEASH);
        let led = view.holds.get(&view.me).is_some_and(|&(_, kind)| kind == LEASH);
        let question = view.offers.iter().find(|(_, (to, _))| *to == view.me).map(|(from, (_, deed))| (*from, *deed));
        if let Some((from, deed)) = question
            && self.below(3) == 0
        {
            let deed = if self.below(9) == 0 { HIGH_FIVE } else { deed };
            return ClientMsg::Answer { from, deed, yes: self.below(4) > 0 };
        }
        match self.below(43) {
            0..=9 => self.step(n),
            10..=34 if leads && self.below(4) > 0 => self.step(n),
            // Whoever is led mostly stays, so that the leash gets tight.
            10..=34 if led && self.below(8) > 0 => ClientMsg::Emote(1),
            10..=19 if !build => ClientMsg::Travel(Goal::Isle(self.anybody())),
            10..=19 => ClientMsg::Build(self.random_edit(n)),
            20..=22 if self.below(2) == 0 => {
                // Mostly through the door, sometimes from anywhere.
                let shop = self.below(5) as u8;
                let id = self.pups[n].view.me;
                if self.below(4) > 0 && self.g.players[&id].place == LAKE && self.g.holds.is_empty() && self.g.players[&id].line.is_none() {
                    let (x, y) = self.g.before_door(shop).unwrap();
                    self.g.players.get_mut(&id).unwrap().motion = Motion { x, y, ..Motion::default() };
                    self.g.players.get_mut(&id).unwrap().moved = true;
                    self.g.rise(id);
                }
                ClientMsg::Travel(Goal::Isle(place_of(shop)))
            }
            20..=22 => match self.below(6) {
                0 | 1 => ClientMsg::Travel(Goal::Lake),
                2 if !self.links.is_empty() => {
                    let link = self.links[self.rng.below(self.links.len() as u32) as usize].clone();
                    ClientMsg::Travel(Goal::Link(link))
                }
                _ => ClientMsg::Travel(Goal::Isle(self.anybody())),
            },
            23 | 40 | 41 => {
                let trust = [Trust::None, Trust::Visit, Trust::Build, Trust::None, Trust::Visit, Trust::Build, Trust::Build, Trust::Away][self.below(8)];
                ClientMsg::SetTrust { who: self.guest(n), trust }
            }
            24 => ClientMsg::Invite { who: self.anybody() },
            25 => ClientMsg::SetIsle { title: ["", "Kopec", " \u{7} "][self.below(3)].into(), open: self.below(2) == 0 },
            26 => if self.below(8) == 0 { ClientMsg::NewLink } else { ClientMsg::AskIsles },
            27 => ClientMsg::PutToy(self.rng.below(TOYS.len() as u32 + 1) as u8),
            28 => ClientMsg::PackToy,
            29 | 30 => {
                let act = match self.below(4) {
                    0 => Act::Touch,
                    1 => Act::Sit(self.below(2) as u8),
                    2 => Act::Rise,
                    _ => Act::Play(self.below(8) as u8, 0, 0),
                };
                ClientMsg::UseToy { owner: self.some_id(), act }
            }
            31 | 32 => ClientMsg::Offer { to: self.some_id(), deed: [HIGH_FIVE, KISS, LEASH, CAGE, LEASH, LEASH, LEASH][self.below(7)] },
            33 => ClientMsg::Answer { from: self.some_id(), deed: self.below(2) as u8, yes: self.below(4) > 0 },
            42 => ClientMsg::Free(held.unwrap_or_else(|| self.some_id())),
            34 | 35 => self.cast(n),
            36 => [ClientMsg::PullIn, ClientMsg::StartReel, ClientMsg::Tap { t_ms: 300 }][self.below(3)].clone(),
            37 => [ClientMsg::Chat("haf".into()), ClientMsg::Writes(true), ClientMsg::Writes(false)][self.below(3)].clone(),
            38 if self.below(2) == 0 => ClientMsg::Juke(match self.below(6) {
                0 | 1 => Juke::Add([b'a'; 11]),
                2 => Juke::Drop(self.rng.below(5) as u16),
                3 => Juke::Long(self.rng.below(5) as u16, 1),
                4 => Juke::TakeOff,
                _ => Juke::Out(self.some_id()),
            }),
            38 => ClientMsg::Emote(self.rng.below(9) as u8),
            _ => match self.below(3) {
                0 => ClientMsg::Buy { slot: LAND_SLOT, row: self.rng.below(LEVELS.len() as u32) as u8 },
                1 => ClientMsg::Buy { slot: ISLE_SLOT, row: self.rng.below(ITEMS.len() as u32) as u8 },
                _ => ClientMsg::Rename(["Max", "Bob"][self.below(2)].into()),
            },
        }
    }

    fn tick(&mut self) {
        self.now += TICK_MS;
        self.g.tick(self.now);
    }

    /// Stops the server and starts it again.
    fn restart(mut self) -> Self {
        let isles: HashMap<u32, Isle> = self.g.places.isles.iter().map(|(who, home)| (*who, home.isle.clone())).collect();
        self.g.shut_down(self.now);
        assert!(self.g.places.isles.is_empty(), "an isle was not closed");
        let db = self.g.db;
        for (who, isle) in isles {
            assert!(db.load_isle(who).unwrap().unwrap().isle(who) == Some(isle), "a change was lost");
        }
        self.pups.iter_mut().for_each(|p| p.client = None);
        self = Storm { g: Game::new(db, self.rng.next_u64(), self.now), ..self };
        // Most pups come back at once.
        (0..PUPS - 1).for_each(|n| self.comes(n));
        self
    }

    /// One thing happens. Tells whether it was the clock.
    fn step_on(&mut self) -> bool {
        let n = self.below(PUPS);
        self.now += self.rng.below(60) as u64;
        let thing = self.below(400);
        match thing {
            0 => (0..self.below(100)).for_each(|_| self.tick()),
            // Long enough for pups to catch something alone.
            1 => {
                for n in (0..PUPS * 4).map(|n| n % PUPS) {
                    if self.pups[n].client.is_some() && self.pups[n].view.pups[&self.pups[n].view.me].bobber.is_none() {
                        let msg = self.cast(n);
                        self.sends(n, msg);
                        self.check(false);
                    }
                }
                (0..self.below(3000)).for_each(|_| self.tick());
            }
            2..=8 => self.comes(n),
            9..=12 => {
                if let Some(c) = self.pups[n].client.take() {
                    self.g.leave(c.id, self.now);
                }
            }
            13..=99 => self.tick(),
            _ if self.pups[n].client.is_some() => {
                let msg = self.random_message(n);
                self.sends(n, msg);
            }
            _ => self.comes(n),
        }
        (13..=99).contains(&thing)
    }

    /// Everybody reads what came, and it must be the truth. After a tick they
    /// also agree on where everybody stands.
    fn check(&mut self, ticked: bool) {
        let g = &self.g;
        for pup in &mut self.pups {
            let Some(client) = &mut pup.client else { continue };
            for msg in client.read() {
                if let ServerMsg::Isles { link, .. } = &msg {
                    let home = &g.places.isles[&pup.who];
                    assert_eq!(*link, home.link, "somebody else's link");
                    if !self.links.contains(link) {
                        self.links.push(link.clone());
                    }
                }
                pup.view.hear(msg, &mut self.seen);
            }
            let (view, me) = (&pup.view, &g.players[&client.id]);
            assert_eq!(view.place, Some(me.place));
            assert_eq!(view.asked, 0, "an edit without an answer");
            assert_eq!(view.isle.as_ref(), g.places.isles.get(&me.place).map(|home| &home.isle), "another isle");
            let may_build = g.places.isles.get(&me.place).is_some_and(|home| home.may_build(me.place, pup.who));
            assert_eq!(view.may_build, may_build);
            let stock = g.players.values().find(|s| s.who() == me.place).map(|owner| {
                owner.owned.iter().filter(|o| o.0 == ISLE_SLOT).map(|o| o.1).collect::<std::collections::BTreeSet<_>>()
            });
            assert!(stock.is_none_or(|rows| rows.into_iter().collect::<Vec<_>>() == view.stock), "{:?}", view.stock);

            let here: HashMap<u32, Player> =
                g.players.iter().filter(|(_, s)| s.place == me.place).map(|(id, s)| (*id, s.player(*id))).collect();
            let known = |pups: &HashMap<u32, Player>| {
                let mut known: Vec<_> = pups.values().map(|p| (p.id, p.who, p.name.clone(), p.bobber)).collect();
                known.sort();
                known
            };
            assert_eq!(known(&view.pups), known(&here));
            here.values().for_each(|p| assert_eq!(view.pups[&p.id].profile, p.profile, "{} shows something else", p.name));
            if ticked {
                here.values().for_each(|p| assert_eq!(view.pups[&p.id].motion, p.motion, "{} is elsewhere", p.name));
            }
            let toys: HashMap<u32, Placed> = g.toys_in(me.place).into_iter().map(|toy| (toy.owner, toy.clone())).collect();
            assert_eq!(view.toys, toys);
            let offers = g.offers.iter().filter(|(from, o)| **from == client.id || o.to == client.id);
            assert_eq!(view.offers, offers.map(|(from, o)| (*from, (o.to, o.deed))).collect());
            let holds = g.holds.iter().filter(|(id, _)| here.contains_key(id));
            assert_eq!(view.holds, holds.map(|(id, h)| (*id, (h.by, h.kind))).collect());
        }
        self.check_order();
        let late = |home: &Home| home.save_at.is_some_and(|at| at <= self.now);
        assert!(!ticked || !self.g.places.isles.values().any(late), "a change was not saved in time");
    }

    /// What has to be true on the server at any time.
    fn check_order(&self) {
        let g = &self.g;
        for s in g.players.values() {
            let map = g.places.map(s.place);
            assert_eq!(map.is_lake(), s.place == LAKE, "a pup on an isle that is not there");
            let at = (s.motion.x as i32, s.motion.y as i32);
            assert!(map.walkable(at.0, at.1), "{} stands in something", s.name);
            let sent_away = |home: &Home| home.trust(s.who()) == Trust::Away;
            assert!(!g.places.isles.get(&s.place).is_some_and(sent_away), "{} was sent away and is still there", s.name);
            if let Some(line) = &s.line {
                assert!(keeps_line(s.stood, (s.motion.x, s.motion.y)), "{} went away with the line out", s.name);
                let stood = (s.stood.0 as i32, s.stood.1 as i32);
                assert_eq!(map.cast_zone(stood, (line.at.0 as i32, line.at.1 as i32)), Some(line.zone));
            }
        }
        for (owner, out) in &g.toys {
            assert_eq!(g.players[owner].place, out.place, "a toy is not where its owner is");
            assert!(of_place(out.place).is_none(), "a toy on the floor of a shop");
            assert!(g.places.map(out.place).walkable(out.toy.x as i32, out.toy.y as i32));
        }
        for (from, offer) in &g.offers {
            assert_eq!(g.players[from].place, g.players[&offer.to].place);
        }
        for (id, hold) in &g.holds {
            assert_eq!(g.players[id].place, g.players[&hold.by].place, "a leash from one place to another");
            let mut above = Some(hold.by);
            while let Some(next) = above {
                assert_ne!(next, *id, "pups hold each other in a circle");
                above = g.holds.get(&next).map(|h| h.by);
            }
        }
        for (owner, home) in &g.places.isles {
            assert!(g.players.values().any(|s| s.place == *owner || s.who() == *owner), "nobody needs this isle");
            assert!(home.save_at.is_none_or(|at| at <= self.now + SAVE_AFTER_MS));
            assert!(home.map.walkable(home.isle.spawn().0, home.isle.spawn().1), "nobody can arrive");
            assert!(home.isle.things.iter().all(|t| t.kind() != Some(Prop::Door)));
        }
    }
}

#[test]
fn everybody_knows_their_own_place_and_no_other() {
    let mut seen = Seen::new();
    // More of them with STORMS=from-to.
    let range = std::env::var("STORMS").ok();
    let (first, last) = range.as_deref().and_then(|r| r.split_once('-')).unwrap_or(("1", "6"));
    for seed in first.parse().unwrap()..=last.parse().unwrap() {
        let mut storm = Storm::new(seed);
        for _ in 0..8 {
            for _ in 0..1000 {
                let ticked = storm.step_on();
                storm.check(ticked);
            }
            storm = storm.restart();
            storm.check(false);
        }
        storm.seen.into_iter().for_each(|(name, count)| *seen.entry(name).or_default() += count);
    }
    println!("{seen:?}");
    let often = [
        ("visit", 300), ("shop", 40), ("built", 200), ("laid", 400), ("not built", 1000), ("door", 25), ("built by a guest", 500),
        ("grown", 5), ("may build", 40),
        ("leashed", 5), ("caged", 3), ("freed", 8), ("pulled", 15), ("toy", 100), ("offer", 50), ("together", 10), ("caught", 5), ("bobber", 100), ("back", 50), 
        ("invited", 20), ("isles", 100), ("chat", 300), ("writes", 50), ("moved", 1000), ("left", 300),
    ];
    for (name, least) in often {
        assert!(seen.get(name).is_some_and(|n| *n >= least), "{name} hardly ever happened: {seen:?}");
    }
}
