use super::super::tests::{Client, T0, code_of, join, last_toy};
use super::super::travel::{MOST_PUPS, is_hidden};
use super::super::{Db, TICK_MS};
use super::*;
use pup_shared::isle::{ITEMS, LEVELS, NO_WALL};
use pup_shared::map::Tile;
use pup_shared::proto::{ClientMsg, Goal, LogEntry};
use pup_shared::together::HUG;
use pup_shared::toys::{Act, BALL, CHESS, State, TOY_SLOT};

/// A game in which everybody takes their time.
struct World {
    g: Game,
    now: u64,
}

impl World {
    fn new() -> Self {
        World { g: Game::new(Db::in_memory(), 1, T0), now: T0 }
    }

    fn join(&mut self, name: &str) -> Client {
        self.now += 10;
        join(&mut self.g, "", name, self.now)
    }

    fn back(&mut self, code: &str) -> Client {
        self.now += 10;
        join(&mut self.g, code, "", self.now)
    }

    fn does(&mut self, c: &Client, msg: ClientMsg) {
        self.now += 600;
        self.g.handle(c.id, msg, self.now);
    }

    fn goes(&mut self, c: &Client, to: u32) {
        let goal = if to == LAKE { Goal::Lake } else { Goal::Isle(to) };
        self.does(c, ClientMsg::Travel(goal));
    }

    fn leaves(&mut self, c: &Client) {
        self.now += 10;
        self.g.leave(c.id, self.now);
    }

    fn waits(&mut self, ms: u64) {
        for _ in 0..ms / TICK_MS {
            self.now += TICK_MS;
            self.g.tick(self.now);
        }
    }

    /// Stops the server and starts it again.
    fn restart(self) -> Self {
        let World { mut g, now } = self;
        g.shut_down(now);
        World { g: Game::new(g.db, 2, now), now }
    }

    fn who(&self, c: &Client) -> u32 {
        self.g.players[&c.id].who()
    }

    fn place(&self, c: &Client) -> u32 {
        self.g.players[&c.id].place
    }

    fn feet(&self, c: &Client) -> (i32, i32) {
        let m = self.g.players[&c.id].motion;
        (m.x as i32, m.y as i32)
    }

    fn put(&mut self, c: &Client, (x, y): (i32, i32)) {
        self.g.players.get_mut(&c.id).unwrap().motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
    }

    fn rich(&mut self, c: &Client) {
        self.g.players.get_mut(&c.id).unwrap().coins = 1_000_000;
    }

    fn isle(&self, owner: u32) -> &Isle {
        &self.g.places.isles[&owner].isle
    }

    /// A pup on its own isle.
    fn host(&mut self, name: &str) -> (Client, u32) {
        let c = self.join(name);
        let who = self.who(&c);
        self.goes(&c, who);
        assert_eq!(self.place(&c), who);
        (c, who)
    }

    /// A pup that was given a key and went there.
    fn guest(&mut self, name: &str, owner: &Client, trust: Trust) -> Client {
        let c = self.join(name);
        let (who, isle) = (self.who(&c), self.who(owner));
        self.does(owner, ClientMsg::SetTrust { who, trust });
        self.goes(&c, isle);
        assert_eq!(self.place(&c), isle);
        c
    }
}

fn notices(c: &mut Client) -> Vec<String> {
    let text = |m| match m {
        ServerMsg::Notice(text) | ServerMsg::NoticeOf { text, .. } => Some(text),
        _ => None,
    };
    c.read().into_iter().filter_map(text).collect()
}

fn isles_news(c: &mut Client) -> (String, bool, String, Vec<Friend>, Vec<Host>) {
    let news = c.read().into_iter().rev().find_map(|m| match m {
        ServerMsg::Isles { title, open, link, friends, hosts } => Some((title, open, link, friends, hosts)),
        _ => None,
    });
    news.expect("no list of isles was sent")
}

fn row(name: &str) -> u8 {
    ITEMS.iter().position(|i| i.name == name).unwrap() as u8
}

fn thing(name: &str, (x, y): (i32, i32)) -> Thing {
    Thing { id: 0, item: row(name), look: 0, flip: false, x: x as u16, y: y as u16, fish: NO_FISH }
}

/// Tiles of a square around a spot.
fn square((x, y): (i32, i32), reach: i32, code: u8) -> Vec<(u8, u8, u8)> {
    let (tx, ty) = (x / 16, y / 16);
    (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| ((tx + dx) as u8, (ty + dy) as u8, code))).collect()
}

#[test]
fn arriving_tells_the_place_first_and_the_pup_last() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.join("Ada");
    let who = w.who(&ada);
    // Joining is an arrival too. Rex is not at the lake.
    let msgs = ada.read();
    assert!(matches!(&msgs[0], ServerMsg::Welcome { .. }));
    assert!(matches!(&msgs[1], ServerMsg::Place { owner: LAKE, isle, build: false, .. } if isle.is_empty()));
    assert!(matches!(&msgs[2..], [ServerMsg::Strays(_), ServerMsg::Player(p)] if p.who == who), "{msgs:?}");

    w.does(&rex, ClientMsg::SetIsle { title: "  Kopec \n u vody ".into(), open: true });
    w.g.players.get_mut(&rex.id).unwrap().owned.insert((TOY_SLOT, BALL));
    w.does(&rex, ClientMsg::PutToy(BALL));
    rex.read();
    w.goes(&ada, isle);
    let msgs = ada.read();
    let ServerMsg::Place { owner, name, title, build, isle: bytes } = &msgs[0] else { panic!("{msgs:?}") };
    assert_eq!((*owner, name.as_str(), title.as_str(), *build), (isle, "Rex", "Kopec u vody", false));
    assert_eq!(Isle::from_bytes(bytes).as_ref(), Some(w.isle(isle)));
    assert!(matches!(&msgs[1], ServerMsg::Stock(rows) if rows.is_empty()));
    assert!(matches!(&msgs[2], ServerMsg::Player(p) if p.id == rex.id));
    assert!(matches!(&msgs[3], ServerMsg::Toy(toy) if toy.owner == rex.id));
    assert!(matches!(&msgs[4..], [ServerMsg::Player(p)] if p.who == who));
    assert!(matches!(&rex.read()[..], [ServerMsg::Player(p)] if p.who == who));
    // In front of the door, not on top of each other.
    let (a, b, door) = (w.feet(&rex), w.feet(&ada), w.isle(isle).spawn());
    assert!((a.0 - b.0).abs() + (a.1 - b.1).abs() > 10 && (b.0 - door.0).abs() < 60, "{a:?} {b:?} {door:?}");
}

#[test]
fn guests_learn_what_the_owner_has_bought() {
    let mut w = World::new();
    let (rex, isle) = w.host("Rex");
    let mut ada = w.join("Ada");
    w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
    w.goes(&ada, isle);
    ada.read();
    w.g.players.get_mut(&rex.id).unwrap().coins = 9000;
    w.does(&rex, ClientMsg::Buy { slot: ISLE_SLOT, row: row("Bed") });
    assert!(matches!(&ada.read()[..], [ServerMsg::Stock(rows)] if *rows == [row("Bed")]));
    // And whoever comes later too.
    let mut bob = w.join("Bob");
    w.goes(&bob, isle);
    let told = |m: &ServerMsg| matches!(m, ServerMsg::Stock(rows) if *rows == [row("Bed")]);
    assert!(bob.read().iter().any(told));
}

#[test]
fn everybody_is_seen_when_they_arrive() {
    let mut w = World::new();
    for _ in 0..20 {
        let (rex, isle) = w.host("Rex");
        w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
        let guests = [w.join("Ada"), w.join("Bob"), w.join("Max")];
        guests.iter().for_each(|c| w.goes(c, isle));
        let feet: Vec<_> = guests.iter().chain([&rex]).map(|c| w.feet(c)).collect();
        for (n, at) in feet.iter().enumerate() {
            assert!(!is_hidden(w.g.places.map(isle), *at), "a pup stands behind something");
            let apart = |o: &(i32, i32)| (o.0 - at.0).pow(2) + (o.1 - at.1).pow(2);
            assert!(feet[..n].iter().all(|o| apart(o) > 14 * 14), "pups stand on each other: {feet:?}");
        }
        guests.iter().chain([&rex]).for_each(|c| w.leaves(c));
    }
}

#[test]
fn a_new_isle_is_named_after_its_owner() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    assert_eq!(w.isle(isle), &Isle::new(isle));
    let title = |c: &mut Client| isles_news(c).0;
    w.does(&rex, ClientMsg::AskIsles);
    assert_eq!(title(&mut rex), "Rex's isle");
    // The page sends back what it was told, and the name still follows.
    w.does(&rex, ClientMsg::SetIsle { title: "Rex's isle".into(), open: true });
    w.does(&rex, ClientMsg::Rename("Max".into()));
    w.does(&rex, ClientMsg::AskIsles);
    assert_eq!(title(&mut rex), "Max's isle");
    w.does(&rex, ClientMsg::SetIsle { title: "ž".repeat(99), open: true });
    assert_eq!(title(&mut rex), "ž".repeat(MAX_TITLE_CHARS));
    w.does(&rex, ClientMsg::SetIsle { title: " \n".into(), open: true });
    assert_eq!(title(&mut rex), "Max's isle");
}

#[test]
fn whoever_goes_takes_everything_along() {
    let mut w = World::new();
    let (mut rex, mut ada) = (w.join("Rex"), w.join("Ada"));
    let here = w.g.places.lake.spawn;
    w.put(&rex, here);
    w.put(&ada, (here.0 + 24, here.1));
    w.g.players.get_mut(&rex.id).unwrap().owned.insert((TOY_SLOT, BALL));
    w.g.players.get_mut(&ada.id).unwrap().owned.insert((TOY_SLOT, CHESS));
    w.does(&ada, ClientMsg::PutToy(CHESS));
    w.does(&rex, ClientMsg::PutToy(BALL));
    let toy = w.g.toys[&ada.id].toy.clone();
    w.put(&rex, (toy.x as i32, toy.y as i32));
    w.does(&rex, ClientMsg::UseToy { owner: ada.id, act: Act::Sit(0) });
    w.does(&rex, ClientMsg::Offer { to: ada.id, deed: HUG });
    let far = (0..88).rev().find(|d| w.g.places.lake.cast_zone(w.feet(&rex), (w.feet(&rex).0, w.feet(&rex).1 - d)).is_some());
    if let Some(d) = far {
        let (x, y) = w.feet(&rex);
        w.does(&rex, ClientMsg::Cast { x: x as u16, y: (y - d) as u16 });
    }
    ada.read();
    rex.read();
    let who = w.who(&rex);
    w.goes(&rex, who);
    let msgs = ada.read();
    assert_eq!(msgs.last(), Some(&ServerMsg::Left(rex.id)));
    assert!(msgs.contains(&ServerMsg::OfferOver { from: rex.id, to: ada.id }), "{msgs:?}");
    assert!(msgs.contains(&ServerMsg::ToyGone(rex.id)));
    let sits = |state: &State| matches!(state, State::Table(t) if t.seat_of(rex.id).is_some());
    let freed = |m: &ServerMsg| matches!(m, ServerMsg::Toy(t) if t.owner == ada.id && !sits(&t.state));
    assert!(msgs.iter().any(freed), "the seat stays taken: {msgs:?}");
    assert!(w.g.offers.is_empty() && w.g.toys.len() == 1 && w.g.players[&rex.id].line.is_none());
    // Nobody hears that they left themselves.
    assert!(!rex.read().contains(&ServerMsg::Left(rex.id)));
}

#[test]
fn places_do_not_hear_each_other() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let (mut ada, mut bob) = (w.guest("Ada", &rex, Trust::Visit), w.join("Bob"));
    w.g.players.get_mut(&bob.id).unwrap().owned.insert((TOY_SLOT, BALL));
    w.put(&bob, w.feet(&rex)); // the same numbers, but at the lake
    let spawn = w.g.places.lake.spawn;
    w.put(&bob, spawn);
    w.does(&bob, ClientMsg::PutToy(BALL));
    [&mut rex, &mut ada, &mut bob].into_iter().for_each(|c| drop(c.read()));

    w.does(&bob, ClientMsg::Chat("haf".into()));
    w.does(&bob, ClientMsg::Emote(1));
    w.does(&bob, ClientMsg::Rename("Bobík".into()));
    w.does(&bob, ClientMsg::Move(Motion { x: spawn.0 as u16 + 2, y: spawn.1 as u16, ..Motion::default() }));
    w.does(&bob, ClientMsg::UseToy { owner: bob.id, act: Act::Touch });
    w.waits(6_000); // until the ball lies still
    assert_eq!(rex.read(), []);
    assert!(bob.read().len() >= 5);
    w.does(&rex, ClientMsg::Chat("haf".into()));
    assert_eq!(ada.read(), [ServerMsg::Chat { id: rex.id, text: "haf".into() }]);
    assert_eq!(bob.read(), []);

    // Not even whoever knows the numbers reaches over.
    w.put(&rex, spawn);
    rex.read();
    let ball = w.g.toys[&bob.id].toy.clone();
    w.does(&rex, ClientMsg::UseToy { owner: bob.id, act: Act::Touch });
    w.does(&rex, ClientMsg::Offer { to: bob.id, deed: HUG });
    w.waits(300);
    assert_eq!(w.g.toys[&bob.id].toy, ball);
    assert_eq!(bob.read(), []);
    assert_eq!(notices(&mut rex), ["They are too far away for that."]);
    assert_eq!(w.place(&ada), isle);
}

#[test]
fn a_closed_isle_opens_in_five_ways() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.join("Ada");
    let who = w.who(&ada);
    ada.read();
    let refused = |w: &mut World, ada: &mut Client| {
        w.goes(ada, isle);
        assert_eq!(w.place(ada), LAKE);
        assert!(matches!(&ada.read()[..], [ServerMsg::Notice(_)]));
    };
    refused(&mut w, &mut ada);
    // Isles that do not exist look the same.
    let same = |w: &mut World, c: &mut Client, to: u32| {
        w.goes(c, to);
        notices(c)
    };
    let answers = [isle, 999, u32::MAX].map(|to| same(&mut w, &mut ada, to));
    assert!(answers[0].len() == 1 && answers.iter().all(|a| *a == answers[0]), "{answers:?}");

    // An invitation is good for ten minutes, or for as long as one stays.
    w.does(&rex, ClientMsg::Invite { who });
    assert!(ada.read().contains(&ServerMsg::Invited { who: isle, name: "Rex".into(), title: "Rex's isle".into() }));
    w.goes(&ada, isle);
    assert_eq!(w.place(&ada), isle);
    w.waits(INVITED_MS + 1000);
    assert_eq!(w.place(&ada), isle);
    w.goes(&ada, LAKE);
    w.waits(200);
    ada.read();
    refused(&mut w, &mut ada);

    // Open to everybody. Closing it again sends nobody away.
    w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
    w.goes(&ada, isle);
    w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: false });
    assert_eq!(w.place(&ada), isle);
    w.goes(&ada, LAKE);
    ada.read();
    refused(&mut w, &mut ada);

    // The link, retyped, gives a key for good.
    w.does(&rex, ClientMsg::AskIsles);
    let link = isles_news(&mut rex).2;
    w.does(&ada, ClientMsg::Travel(Goal::Link(format!(" {}", link.to_lowercase()))));
    assert_eq!(w.place(&ada), isle);
    assert_eq!(w.g.places.isles[&isle].trust(who), Trust::Visit);
    assert_eq!(notices(&mut rex), ["Ada used your link and has a key to your isle now."]);
    w.goes(&ada, LAKE);
    w.does(&rex, ClientMsg::NewLink);
    let next = isles_news(&mut rex).2;
    assert_ne!(link, next);
    w.goes(&ada, isle);
    assert_eq!(w.place(&ada), isle, "the key works without the link");
    let mut bob = w.join("Bob");
    bob.read();
    w.does(&bob, ClientMsg::Travel(Goal::Link(link)));
    assert_eq!((w.place(&bob), notices(&mut bob).len()), (LAKE, 1), "the old link is useless");

    // A link used twice takes nothing away.
    w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Build });
    w.does(&ada, ClientMsg::Travel(Goal::Link(next.clone())));
    assert_eq!(notices(&mut ada).last().unwrap(), "You are here already.");
    assert_eq!(w.g.places.isles[&isle].trust(who), Trust::Build);
    // The owner's own link leads home and gives no key.
    w.goes(&rex, LAKE);
    w.does(&rex, ClientMsg::Travel(Goal::Link(next)));
    assert_eq!(w.place(&rex), isle);
    assert_eq!(w.g.places.isles[&isle].guests.len(), 1);
}

#[test]
fn the_place_at_the_lake_is_never_lost() {
    let mut w = World::new();
    let mut rex = w.join("Rex");
    let (who, code) = (w.who(&rex), code_of(&mut rex));
    let spawn = w.g.places.lake.spawn;
    let left = (spawn.0 + 3, spawn.1 - 30);
    w.put(&rex, left);
    w.goes(&rex, who);
    w.goes(&rex, LAKE);
    assert_eq!(w.feet(&rex), left);

    // It is kept through a reconnect and a restart in the middle of a visit,
    // and the pup is back where it stood on the isle.
    w.goes(&rex, who);
    let door = w.isle(who).spawn();
    let there = (door.0 + 9, door.1 + 14);
    w.put(&rex, there);
    w.leaves(&rex);
    assert!(w.g.places.isles.is_empty(), "nobody needs the isle any more");
    let mut rex = w.back(&code);
    assert_eq!((w.place(&rex), w.feet(&rex)), (who, there));
    assert!(matches!(&rex.read()[1], ServerMsg::Place { owner, build: true, .. } if *owner == who));
    let mut w = w.restart();
    let mut rex = w.back(&code);
    assert_eq!((w.place(&rex), w.feet(&rex)), (who, there));
    assert!(notices(&mut rex).is_empty());
    // Also when the game is opened a second time.
    w.put(&rex, (there.0 + 1, there.1));
    let again = w.back(&code);
    assert!(matches!(&rex.read()[..], [ServerMsg::Refused(_)]));
    assert_eq!((w.g.online(), w.place(&again), w.feet(&again)), (1, who, (there.0 + 1, there.1)));
    w.goes(&again, LAKE);
    assert_eq!(w.feet(&again), left);
    // The server may crash without saving anybody.
    w.goes(&again, who);
    let mut w = World { g: Game::new(w.g.db, 3, w.now), now: w.now };
    let rex = w.back(&code);
    assert_eq!(w.place(&rex), who);
    w.goes(&rex, LAKE);
    assert_eq!(w.feet(&rex), left);
}

#[test]
fn guests_come_back_only_if_they_still_may() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let code = |c: &mut Client| code_of(c);
    let (mut ada, mut bob) = (w.join("Ada"), w.join("Bob"));
    let codes = [code(&mut ada), code(&mut bob)];
    let (ada_who, bob_who) = (w.who(&ada), w.who(&bob));
    let left = w.feet(&ada);
    w.does(&rex, ClientMsg::SetTrust { who: ada_who, trust: Trust::Visit });
    w.does(&rex, ClientMsg::Invite { who: bob_who });
    w.goes(&ada, isle);
    w.goes(&bob, isle);
    w.waits(INVITED_MS);

    // A restart in the middle of the party.
    let rex_code = code(&mut rex);
    let mut w = w.restart();
    let (ada, bob) = (w.back(&codes[0]), w.back(&codes[1]));
    assert_eq!((w.place(&ada), w.place(&bob)), (isle, isle), "the owner need not be there");
    let rex = w.back(&rex_code);
    assert_eq!(w.place(&rex), isle);

    // Keys taken away while the guests are out of the game.
    w.leaves(&ada);
    w.leaves(&bob);
    w.does(&rex, ClientMsg::SetTrust { who: ada_who, trust: Trust::None });
    w.does(&rex, ClientMsg::SetTrust { who: bob_who, trust: Trust::None });
    let (mut ada, bob) = (w.back(&codes[0]), w.back(&codes[1]));
    assert_eq!((w.place(&ada), w.place(&bob)), (LAKE, LAKE));
    assert_eq!(w.feet(&ada), left);
    assert_eq!(notices(&mut ada).len(), 1, "the pup is told why");

    // An invitation does not wait forever for somebody who went away.
    w.waits(20_000);
    w.does(&rex, ClientMsg::Invite { who: bob_who });
    w.goes(&bob, isle);
    assert_eq!(w.place(&bob), isle);
    w.leaves(&bob);
    w.waits(INVITED_MS + 1000);
    let bob = w.back(&codes[1]);
    assert_eq!(w.place(&bob), LAKE);
}

#[test]
fn each_build_has_one_answer() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let (mut ada, mut bob) = (w.guest("Ada", &rex, Trust::Build), w.guest("Bob", &rex, Trust::Visit));
    let mut max = w.join("Max");
    let door = w.isle(isle).spawn();
    [&mut rex, &mut ada, &mut bob, &mut max].into_iter().for_each(|c| drop(c.read()));

    // Everybody there learns what was built, also who built it.
    let rock = ClientMsg::Build(Edit::Put(thing("Rock", (door.0 + 30, door.1 + 50))));
    w.does(&ada, rock.clone());
    let seen = ada.read();
    assert!(matches!(&seen[..], [ServerMsg::Built { by, edit: Edit::Put(t) }] if *by == ada.id && t.id > 0), "{seen:?}");
    assert_eq!((rex.read(), bob.read(), max.read()), (seen.clone(), seen, vec![]));

    let answer = |w: &mut World, c: &mut Client, msg: ClientMsg| {
        w.does(c, msg);
        match &c.read()[..] {
            [ServerMsg::NotBuilt(why)] => why.clone(),
            other => panic!("{other:?}"),
        }
    };
    let before = w.isle(isle).clone();
    assert!(answer(&mut w, &mut bob, rock.clone()).contains("key"));
    assert!(answer(&mut w, &mut max, rock).contains("lake"));
    let bed = ClientMsg::Build(Edit::Put(thing("Bed", (door.0 + 30, door.1 + 50))));
    assert!(answer(&mut w, &mut rex, bed.clone()).contains("bought"));
    answer(&mut w, &mut rex, ClientMsg::Build(Edit::Grow(2)));
    answer(&mut w, &mut rex, ClientMsg::Build(Edit::Ground(vec![])));
    answer(&mut w, &mut rex, ClientMsg::Build(Edit::Ground(vec![(44, 33, 3), (45, 33, 200)])));
    answer(&mut w, &mut rex, ClientMsg::Build(Edit::Take(60_000)));
    answer(&mut w, &mut rex, ClientMsg::Build(Edit::Door(60_000, 60_000)));
    assert_eq!(w.isle(isle), &before, "what was refused changed something");

    // What the owner bought is there for whoever builds.
    w.rich(&rex);
    w.does(&rex, ClientMsg::Buy { slot: ISLE_SLOT, row: row("Bed") });
    rex.read();
    w.does(&ada, bed);
    assert!(matches!(&rex.read()[..], [ServerMsg::Built { by, .. }] if *by == ada.id));

    // Too fast is an answer too.
    ada.read();
    w.now += 5_000;
    for n in 0..60 {
        let tile = [Tile::Moss, Tile::Sand][n % 2].code();
        w.g.handle(ada.id, ClientMsg::Build(Edit::Ground(vec![(40, 41, tile)])), w.now);
    }
    let answers = ada.read();
    let fast = answers.iter().filter(|m| matches!(m, ServerMsg::NotBuilt(why) if why.contains("fast"))).count();
    assert_eq!((answers.len(), fast), (60, 20));
}

#[test]
fn only_caught_fish_are_shown() {
    let mut w = World::new();
    let (rex, isle) = w.host("Rex");
    let ada = w.guest("Ada", &rex, Trust::Build);
    w.rich(&rex);
    w.does(&rex, ClientMsg::Buy { slot: ISLE_SLOT, row: row("Fish tank") });
    w.g.players.get_mut(&rex.id).unwrap().log.insert(7, LogEntry { species: 7, count: 1, best_mm: 9, shinies: 0 });
    let door = w.isle(isle).spawn();
    let tank = Thing { fish: 7, ..thing("Fish tank", (door.0 + 40, door.1 + 40)) };
    let count = w.isle(isle).things.len();
    w.does(&ada, ClientMsg::Build(Edit::Put(tank)));
    assert_eq!(w.isle(isle).things.len(), count, "Ada has not caught it");
    w.does(&rex, ClientMsg::Build(Edit::Put(tank)));
    let placed = *w.isle(isle).things.last().unwrap();
    assert_eq!((w.isle(isle).things.len(), placed.fish), (count + 1, 7));
    // Ada may move the tank with the fish in it, but not change the fish.
    w.does(&ada, ClientMsg::Build(Edit::Change(Thing { x: placed.x + 9, ..placed })));
    w.does(&ada, ClientMsg::Build(Edit::Change(Thing { fish: 8, ..placed })));
    let moved = Thing { x: placed.x + 9, ..placed };
    assert_eq!(w.isle(isle).thing(placed.id), Some(&moved));
    // Taking a tank away can be taken back, but gives nobody a second fish.
    w.does(&ada, ClientMsg::Build(Edit::Take(placed.id)));
    w.does(&ada, ClientMsg::Build(Edit::Put(moved)));
    assert_eq!(w.isle(isle).thing(placed.id), Some(&moved));
    w.does(&ada, ClientMsg::Build(Edit::Put(moved)));
    w.does(&ada, ClientMsg::Build(Edit::Put(Thing { id: 0, ..moved })));
    assert_eq!(w.isle(isle).things.len(), count + 1);
    // The same goes for a fish that was exchanged.
    w.g.players.get_mut(&ada.id).unwrap().log.insert(8, LogEntry { species: 8, count: 1, best_mm: 9, shinies: 0 });
    for fish in [8, NO_FISH, 8, 7] {
        w.does(&ada, ClientMsg::Build(Edit::Change(Thing { fish, ..moved })));
    }
    assert_eq!(w.isle(isle).thing(placed.id).unwrap().fish, 8, "too long ago");
    // Nor does doing many things at once give anybody a second one.
    w.does(&rex, ClientMsg::Build(Edit::Change(moved)));
    let further = Thing { x: moved.x + 9, ..moved };
    w.does(&ada, ClientMsg::Build(Edit::Many(vec![Edit::Change(further), Edit::Put(Thing { id: 0, ..moved })])));
    assert_eq!((w.isle(isle).things.len(), w.isle(isle).thing(placed.id)), (count + 1, Some(&further)));
}

#[test]
fn many_things_go_and_come_back_at_once() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.guest("Ada", &rex, Trust::Visit);
    let before = w.isle(isle).clone();
    let gone = Edit::Many(before.things.iter().map(|t| Edit::Take(t.id)).chain([Edit::Take(60_000)]).collect());
    let back = Edit::Many(before.things.iter().map(|t| Edit::Put(*t)).collect());
    let count = before.things.len();
    assert!(count > 3);
    (rex.read(), ada.read());
    for (edit, left) in [(gone, 0), (back, count)] {
        w.does(&rex, ClientMsg::Build(edit));
        assert_eq!(w.isle(isle).things.len(), left);
        let news = rex.read();
        assert!(matches!(&news[..], [ServerMsg::Built { edit: Edit::Many(done), .. }] if done.len() == count), "{news:?}");
        assert_eq!(ada.read(), news);
    }
    assert_eq!(w.isle(isle).things, before.things);
    // Only things can be many, and never too many.
    for bad in [vec![Edit::Climate(2)], vec![Edit::Grow(2)], vec![], vec![Edit::Take(before.things[0].id); 76]] {
        w.does(&rex, ClientMsg::Build(Edit::Many(bad)));
        assert!(matches!(&rex.read()[..], [ServerMsg::NotBuilt(_)]));
    }
    assert_eq!(w.isle(isle).things, before.things);
}

#[test]
fn the_light_does_not_flicker() {
    let mut w = World::new();
    let (mut rex, _) = w.host("Rex");
    rex.read();
    for n in 0..12 {
        w.g.handle(rex.id, ClientMsg::Build(Edit::Climate(1 + n % 2)), w.now);
    }
    let built = rex.read().iter().filter(|m| matches!(m, ServerMsg::Built { .. })).count();
    assert_eq!(built, 5);
    w.now += 2_000;
    w.does(&rex, ClientMsg::Build(Edit::Climate(0)));
    assert!(matches!(&rex.read()[..], [ServerMsg::Built { .. }]));
}

#[test]
fn pups_lines_and_toys_make_way() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.guest("Ada", &rex, Trust::Visit);
    w.rich(&rex);
    w.does(&rex, ClientMsg::Buy { slot: ISLE_SLOT, row: row("Little house") });
    // Everything happens on a wide empty meadow with a pond in it.
    let ids: Vec<u16> = w.isle(isle).things.iter().map(|t| t.id).collect();
    ids.into_iter().for_each(|id| w.does(&rex, ClientMsg::Build(Edit::Take(id))));
    let (dx, dy) = w.isle(isle).spawn();
    let there = (dx, dy + 100);
    let mut meadow = square(there, 6, Tile::Moss.code());
    meadow.retain(|t| t.1 as i32 > dy / 16 + 1);
    w.does(&rex, ClientMsg::Build(Edit::Ground(meadow)));
    let pond = (there.0 + 60, there.1);
    w.does(&rex, ClientMsg::Build(Edit::Ground(square(pond, 1, Tile::Shallow.code()))));
    w.g.players.get_mut(&ada.id).unwrap().owned.insert((TOY_SLOT, BALL));
    w.put(&ada, there);
    w.does(&ada, ClientMsg::PutToy(BALL));
    let ball = last_toy(&mut ada);
    w.does(&ada, ClientMsg::Cast { x: pond.0 as u16, y: pond.1 as u16 });
    assert!(w.g.players[&ada.id].line.is_some());

    // The water becomes deep, and the line knows.
    w.does(&rex, ClientMsg::Buy { slot: ISLE_SLOT, row: row("Deep water") });
    w.does(&rex, ClientMsg::Build(Edit::Ground(square(pond, 1, Tile::Deep.code()))));
    assert_eq!(w.g.players[&ada.id].line.as_ref().unwrap().zone, Tile::Deep.zone().unwrap());
    // Then it is gone.
    w.does(&rex, ClientMsg::Build(Edit::Ground(square(pond, 1, Tile::Moss.code()))));
    assert!(w.g.players[&ada.id].line.is_none());
    assert!(ada.read().contains(&ServerMsg::Bobber { id: ada.id, at: None }));

    // A house where the ball lies.
    w.does(&rex, ClientMsg::Build(Edit::Put(thing("Little house", (ball.x as i32, ball.y as i32 + 4)))));
    let msgs = ada.read();
    assert!(msgs.contains(&ServerMsg::ToyGone(ada.id)), "{msgs:?}");
    assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Notice(_))));

    // The ground goes from under the paws.
    let from = (there.0 - 40, there.1);
    w.put(&ada, from);
    rex.read();
    w.does(&rex, ClientMsg::Build(Edit::Ground(square(from, 1, Tile::Void.code()))));
    let at = w.feet(&ada);
    assert!(w.g.places.map(isle).walkable(at.0, at.1));
    assert!((at.0 - from.0).abs().max((at.1 - from.1).abs()) <= 40, "{from:?} to {at:?}");
    let motion = w.g.players[&ada.id].motion;
    let msgs = ada.read();
    let built = msgs.iter().position(|m| matches!(m, ServerMsg::Built { .. })).unwrap();
    assert_eq!(msgs[built + 1], ServerMsg::MoveBack(motion), "first the change, then the place");
    w.waits(TICK_MS);
    assert!(rex.read().contains(&ServerMsg::Moved(vec![(ada.id, motion)])));
}

#[test]
fn an_isle_grows_step_by_step() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.guest("Ada", &rex, Trust::Visit);
    w.does(&rex, ClientMsg::Buy { slot: LAND_SLOT, row: 1 });
    assert_eq!(w.isle(isle).level, 0, "no coins, no land");
    w.rich(&rex);
    for row in [0, 2, 3, 255] {
        w.does(&rex, ClientMsg::Buy { slot: LAND_SLOT, row });
    }
    w.does(&rex, ClientMsg::Buy { slot: ISLE_SLOT, row: row("Moss") });
    w.does(&rex, ClientMsg::Buy { slot: ISLE_SLOT, row: 254 });
    assert_eq!((w.isle(isle).level, w.g.players[&rex.id].coins), (0, 1_000_000));
    ada.read();
    rex.read();
    w.does(&rex, ClientMsg::Buy { slot: LAND_SLOT, row: 1 });
    let grown = ServerMsg::Built { by: 0, edit: Edit::Grow(1) };
    assert_eq!(ada.read(), std::slice::from_ref(&grown));
    let coins = 1_000_000 - LEVELS[1].price;
    assert_eq!(rex.read(), [ServerMsg::Coins(coins), ServerMsg::Owned { slot: LAND_SLOT, row: 1 }, grown]);

    // From the lake, while a guest is there, and after a crash.
    w.goes(&rex, LAKE);
    w.does(&rex, ClientMsg::Buy { slot: LAND_SLOT, row: 2 });
    w.does(&rex, ClientMsg::Buy { slot: LAND_SLOT, row: 2 });
    assert_eq!(ada.read().last(), Some(&ServerMsg::Built { by: 0, edit: Edit::Grow(2) }));
    assert_eq!(w.g.players[&rex.id].coins, coins - LEVELS[2].price);
    let mut g = Game::new(w.g.db, 3, w.now);
    assert!(g.open_home(isle, w.now));
    assert_eq!(g.places.isles[&isle].isle.level, 2);

    // Bought by somebody who has never seen its isle.
    let mut w = World { g, now: w.now };
    let max = w.join("Max");
    w.rich(&max);
    w.does(&max, ClientMsg::Buy { slot: LAND_SLOT, row: 1 });
    let who = w.who(&max);
    w.goes(&max, who);
    assert_eq!(w.isle(who).level, 1);
}

#[test]
fn keys_change_during_a_visit() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.guest("Ada", &rex, Trust::Visit);
    let who = w.who(&ada);
    let build = |w: &World| ClientMsg::Build(Edit::Climate(1 - w.isle(isle).climate));
    ada.read();
    w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Build });
    let msgs = ada.read();
    assert!(matches!(&msgs[..], [ServerMsg::MayBuild(true), ServerMsg::NoticeOf { .. }]), "{msgs:?}");
    let msg = build(&w);
    w.does(&ada, msg);
    assert_eq!(w.isle(isle).climate, 1);
    w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Visit });
    let msgs = ada.read();
    assert!(matches!(&msgs[..], [ServerMsg::Built { .. }, ServerMsg::MayBuild(false), ServerMsg::NoticeOf { .. }]), "{msgs:?}");
    let msg = build(&w);
    w.does(&ada, msg);
    assert_eq!(w.isle(isle).climate, 1);
    ada.read();
    // The same key again is no news.
    w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Visit });
    assert_eq!(ada.read(), []);

    rex.read();
    w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::None });
    assert_eq!(w.place(&ada), LAKE);
    let msgs = ada.read();
    assert!(matches!(msgs[0], ServerMsg::Place { owner: LAKE, .. }) && matches!(msgs.last(), Some(ServerMsg::Notice(_))));
    let msgs = rex.read();
    assert!(matches!(&msgs[..], [ServerMsg::Left(id), ServerMsg::Isles { .. }] if *id == ada.id), "{msgs:?}");
    // Nobody gives keys to themselves or to strangers, or sends themselves away.
    let me = w.who(&rex);
    for who in [me, 0, 12_345] {
        for trust in [Trust::Visit, Trust::Build, Trust::None] {
            w.does(&rex, ClientMsg::SetTrust { who, trust });
        }
    }
    assert!(w.g.places.isles[&isle].guests.is_empty() && w.place(&rex) == isle);
    // Whoever came through the open door can be sent away as well.
    w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
    w.goes(&ada, isle);
    w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::None });
    assert_eq!(w.place(&ada), LAKE);
}

#[test]
fn whoever_was_sent_away_stays_away() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.join("Ada");
    let who = w.who(&ada);
    w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
    w.does(&rex, ClientMsg::AskIsles);
    let link = isles_news(&mut rex).2;
    w.does(&ada, ClientMsg::Travel(Goal::Link(link.clone())));
    assert_eq!(w.place(&ada), isle);
    w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Away });
    assert_eq!(w.place(&ada), LAKE);
    ada.read();
    // Neither the link nor the open door helps, and the isle is not in the list.
    for goal in [Goal::Link(link.clone()), Goal::Isle(isle)] {
        w.does(&ada, ClientMsg::Travel(goal));
        assert_eq!((w.place(&ada), notices(&mut ada)), (LAKE, vec![super::super::travel::CLOSED.to_string()]));
    }
    w.does(&ada, ClientMsg::AskIsles);
    assert!(isles_news(&mut ada).4.is_empty());
    // The owner sees who that is.
    w.does(&rex, ClientMsg::AskIsles);
    assert!(isles_news(&mut rex).3.iter().any(|f| f.who == who && f.trust == Trust::Away));
    // A new invitation makes up for it.
    w.waits(ASK_AGAIN_MS);
    w.does(&rex, ClientMsg::Invite { who });
    w.goes(&ada, isle);
    assert_eq!((w.place(&ada), w.g.places.isles[&isle].trust(who)), (isle, Trust::None));
    // Whoever was never there cannot be put on the list.
    w.does(&rex, ClientMsg::SetTrust { who: 12_345, trust: Trust::Away });
    assert!(w.g.places.isles[&isle].guests.is_empty());
}

#[test]
fn keys_cannot_flood() {
    let mut w = World::new();
    let (rex, isle) = w.host("Rex");
    let mut ada = w.join("Ada");
    let who = w.who(&ada);
    ada.read();
    for _ in 0..5 {
        w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Visit });
        w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Away });
        w.does(&rex, ClientMsg::Invite { who });
    }
    let msgs = ada.read();
    assert!(matches!(&msgs[..], [ServerMsg::NoticeOf { who, .. }, ServerMsg::Invited { .. }] if *who == isle), "{msgs:?}");
}

#[test]
fn looking_at_the_list_stores_no_isle() {
    let mut w = World::new();
    let rex = w.join("Rex");
    let who = w.who(&rex);
    w.does(&rex, ClientMsg::AskIsles);
    assert!(w.g.db.load_isle(who).unwrap().unwrap().bytes.is_empty());
    w.goes(&rex, who);
    let first = w.isle(who).clone();
    w.leaves(&rex);
    let rex = w.join("Max");
    w.goes(&rex, who);
    assert!(w.g.open_home(who, w.now) && *w.isle(who) == first);
    assert!(w.g.db.broken_isles(who).unwrap().is_empty());
}

#[test]
fn nobody_searches_all_the_time_where_there_is_no_way() {
    let mut w = World::new();
    let (rex, isle) = w.host("Rex");
    let free: Vec<u16> = w.isle(isle).things.iter().map(|t| t.id).collect();
    free.into_iter().for_each(|id| w.does(&rex, ClientMsg::Build(Edit::Take(id))));
    // Water all around the leashed pup.
    let (x, y) = w.isle(isle).spawn();
    let (tx, ty) = (x / 16, y / 16 + 4);
    let ring = square((tx * 16, ty * 16), 2, Tile::Moss.code());
    w.does(&rex, ClientMsg::Build(Edit::Ground(ring.clone())));
    let shore = |t: &(u8, u8, u8)| (t.0 as i32 - tx).abs().max((t.1 as i32 - ty).abs()) == 1;
    let moat = ring.into_iter().filter(shore).map(|t| (t.0, t.1, Tile::Shallow.code())).collect();
    w.does(&rex, ClientMsg::Build(Edit::Ground(moat)));
    let pups: Vec<Client> = (0..8).map(|_| w.guest("Ada", &rex, Trust::Visit)).collect();
    let middle = (tx * 16 + 8, ty * 16 + 9);
    let map = w.g.places.map(isle);
    let far = (62..100).map(|d| (middle.0 + d, middle.1)).find(|at| map.walkable(at.0, at.1));
    let far = far.unwrap_or_else(|| nearest(map, (middle.0 + 70, middle.1)).unwrap());
    assert!(map.walkable(middle.0, middle.1));
    for pup in &pups {
        w.put(pup, middle);
        w.g.begin_hold(pup.id, rex.id, pup_shared::together::LEASH);
    }
    w.put(&rex, far);
    let mut searches = 0;
    for _ in 0..50 {
        let before: Vec<u64> = pups.iter().map(|p| w.g.holds[&p.id].searched).collect();
        w.waits(TICK_MS);
        let now = pups.iter().zip(before).filter(|(p, at)| w.g.holds[&p.id].searched != *at).count();
        assert!(now <= 4, "{now} searches in one tick");
        searches += now;
    }
    // Everybody gets a turn, twice a second at most.
    assert!((8 * 9..=8 * 11).contains(&searches), "{searches}");
    assert!(pups.iter().all(|p| w.feet(p) == middle));
}

#[test]
fn invitations_cannot_flood() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let mut ada = w.join("Ada");
    let who = w.who(&ada);
    ada.read();
    rex.read();
    for _ in 0..5 {
        w.does(&rex, ClientMsg::Invite { who });
    }
    assert_eq!(ada.read().len(), 1);
    assert_eq!(notices(&mut rex).len(), 5, "the one who invites always hears what became of it");
    w.waits(ASK_AGAIN_MS);
    w.does(&rex, ClientMsg::Invite { who });
    assert_eq!(ada.read().len(), 1);
    w.goes(&ada, isle);
    ada.read();
    for who in [who, isle, 0, 999] {
        w.does(&rex, ClientMsg::Invite { who });
    }
    assert_eq!(ada.read(), []);
}

#[test]
fn an_isle_has_room_for_forty() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
    w.goes(&rex, LAKE);
    let mut guests: Vec<Client> = (0..MOST_PUPS).map(|_| w.join("Pup")).collect();
    guests.iter().for_each(|c| w.goes(c, isle));
    let there = |w: &World| w.g.players.values().filter(|s| s.place == isle).count();
    assert_eq!(there(&w), MOST_PUPS - 1);
    let last = guests.last_mut().unwrap();
    assert_eq!((w.place(last), notices(last).len()), (LAKE, 1));
    w.goes(&rex, isle);
    assert_eq!((w.place(&rex), there(&w)), (isle, MOST_PUPS), "the owner always comes home");
    // Whoever loses the connection finds the place taken by nobody.
    rex.read();
    w.does(&rex, ClientMsg::AskIsles);
    let (.., friends, _) = isles_news(&mut rex);
    assert_eq!(friends.len(), MOST_PUPS);
    assert_eq!(friends.iter().filter(|f| f.at == Some(isle)).count(), MOST_PUPS - 1);
}

#[test]
fn there_are_a_hundred_keys() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    w.does(&rex, ClientMsg::AskIsles);
    let link = isles_news(&mut rex).2;
    for n in 0..=MOST_GUESTS {
        let mut c = w.join("Pup");
        c.read();
        let who = w.who(&c);
        if n % 2 == 0 {
            w.does(&c, ClientMsg::Travel(Goal::Link(link.clone())));
        } else {
            w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Visit });
        }
        let home = &w.g.places.isles[&isle];
        assert_eq!(home.guests.len(), (n + 1).min(MOST_GUESTS));
        if n == MOST_GUESTS {
            assert_eq!((w.place(&c), notices(&mut c).len()), (LAKE, 1));
            w.does(&rex, ClientMsg::SetTrust { who, trust: Trust::Build });
            assert_eq!(w.g.places.isles[&isle].trust(who), Trust::None);
            // An open door needs no key.
            w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
            w.does(&c, ClientMsg::Travel(Goal::Link(link.clone())));
            assert_eq!(w.place(&c), isle);
        }
        w.leaves(&c);
    }
    rex.read();
    w.does(&rex, ClientMsg::AskIsles);
    let (.., friends, _) = isles_news(&mut rex);
    assert_eq!(friends.len(), MOST_GUESTS);
    assert!(friends.iter().all(|f| f.at.is_none() && f.trust == Trust::Visit && f.name == "Pup"));
}

#[test]
fn changes_are_saved_soon_and_when_the_last_pup_leaves() {
    let mut w = World::new();
    let (rex, isle) = w.host("Rex");
    let ada = w.guest("Ada", &rex, Trust::Build);
    let stored = |w: &World| w.g.db.load_isle(isle).unwrap().unwrap().isle(isle).unwrap();
    w.does(&ada, ClientMsg::Build(Edit::Climate(1)));
    w.waits(5_000);
    w.does(&ada, ClientMsg::Build(Edit::Climate(2)));
    assert_eq!(stored(&w).climate, 0);
    w.waits(4_500);
    assert_eq!(&stored(&w), w.isle(isle), "ten seconds after the first change");
    // The owner goes, the guest stays and builds on.
    w.leaves(&rex);
    w.does(&ada, ClientMsg::Build(Edit::Climate(1)));
    assert_eq!(w.isle(isle).climate, 1);
    w.goes(&ada, LAKE);
    assert_eq!(stored(&w).climate, 1);
    assert!(w.g.places.isles.is_empty());
    // And when the server stops during a visit.
    w.goes(&ada, isle);
    w.does(&ada, ClientMsg::Build(Edit::Climate(2)));
    let w = w.restart();
    assert_eq!(stored(&w).climate, 2);
}

#[test]
fn a_broken_isle_stops_nobody() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    w.rich(&rex);
    w.does(&rex, ClientMsg::Buy { slot: LAND_SLOT, row: 1 });
    w.does(&rex, ClientMsg::SetIsle { title: "Kopec".into(), open: true });
    let code = code_of(&mut rex);
    w.leaves(&rex);
    w.g.db.save_isle(isle, b"not an isle").unwrap();
    // Even if a guest finds it first.
    let ada = w.join("Ada");
    w.goes(&ada, isle);
    assert_eq!(w.place(&ada), isle);
    let rex = w.back(&code);
    assert_eq!(w.place(&rex), isle);
    let mut fresh = Isle::new(isle);
    fresh.follow(&Edit::Grow(1));
    assert_eq!(w.isle(isle), &fresh, "a new isle, with the land that was paid for");
    assert_eq!(w.g.places.isles[&isle].title(), "Kopec");
    assert_eq!(w.g.db.broken_isles(isle).unwrap(), [b"not an isle"]);
}

/// A file may be damaged in many ways. Whatever is left of the isle, its owner
/// can go there, stand somewhere and build.
#[test]
fn damaged_isles_open_or_begin_anew() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let code = code_of(&mut rex);
    let good = w.isle(isle).to_bytes();
    w.leaves(&rex);
    let mut rng = pup_shared::rng::Rng::new(5);
    let mut anew = 0;
    for n in 0..400 {
        let mut bytes = good.clone();
        for _ in 0..=rng.below(4) {
            // Most bytes are ground, but the interesting ones come first and last.
            let at = [rng.below(11), rng.below(bytes.len() as u32), bytes.len() as u32 - 1 - rng.below(99)][n % 3];
            bytes[at as usize] = rng.below(256) as u8;
        }
        if rng.below(20) == 0 {
            bytes.truncate(rng.below(bytes.len() as u32) as usize);
        }
        w.g.db.save_isle(isle, &bytes).unwrap();
        w.g.db.save_place(isle as i64, None, None, w.now).unwrap();
        let rex = w.back(&code);
        w.goes(&rex, isle);
        let at = w.feet(&rex);
        assert_eq!(w.place(&rex), isle);
        assert!(w.g.places.map(isle).walkable(at.0, at.1), "{n}: nobody can stand there");
        anew += (w.isle(isle) == &Isle::new(isle)) as usize;
        for edit in [Edit::Climate(1), Edit::Door(at.0 as u16, at.1 as u16 - 12), Edit::Ground(square(at, 8, 0))] {
            w.does(&rex, ClientMsg::Build(edit));
        }
        w.leaves(&rex);
    }
    assert!((50..350).contains(&anew), "{anew} isles began anew");
    assert!(w.g.db.broken_isles(isle).unwrap().len() >= 50);
}

#[test]
fn the_lists_show_friends_and_isles_to_visit() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let (ada, ada_isle) = w.host("ada");
    let (bob, bob_isle) = w.host("Bob");
    let (cat, cat_isle) = w.host("Cat");
    let (rex_who, ada_who) = (isle, ada_isle);
    w.does(&rex, ClientMsg::SetTrust { who: ada_who, trust: Trust::Build });
    w.does(&ada, ClientMsg::SetTrust { who: rex_who, trust: Trust::Visit });
    w.does(&bob, ClientMsg::SetIsle { title: "Zahrada".into(), open: true });
    w.goes(&cat, bob_isle);
    w.does(&rex, ClientMsg::AskIsles);
    let (title, open, link, friends, hosts) = isles_news(&mut rex);
    assert_eq!((title.as_str(), open, link.len()), ("Rex's isle", false, 10));
    let friend = |who: u32, name: &str, trust: Trust, at: u32| Friend { who, name: name.into(), trust, at: Some(at) };
    assert_eq!(friends, [
        friend(ada_who, "ada", Trust::Build, ada_isle),
        friend(bob_isle, "Bob", Trust::None, bob_isle),
        friend(cat_isle, "Cat", Trust::None, bob_isle),
    ]);
    let host = |who, name: &str, title: &str, pups, open| Host { who, name: name.into(), title: title.into(), pups, open };
    // Cat's isle is closed, and Rex knows his own.
    let zahrada = host(bob_isle, "Bob", "Zahrada", 2, true);
    assert_eq!(hosts, [zahrada, host(ada_isle, "ada", "ada's isle", 1, false)]);

    // When everybody has gone home, only the key is left.
    [&ada, &bob, &cat].into_iter().for_each(|c| w.leaves(c));
    w.does(&rex, ClientMsg::AskIsles);
    let (.., friends, hosts) = isles_news(&mut rex);
    assert_eq!(friends, [Friend { at: None, ..friend(ada_who, "ada", Trust::Build, 0) }]);
    assert_eq!(hosts, [host(ada_isle, "ada", "ada's isle", 0, false)]);
    w.goes(&rex, ada_isle);
    assert_eq!(w.place(&rex), ada_isle, "a key opens an isle without its owner");
}

#[test]
fn nobody_waits_for_an_answer_that_does_not_come() {
    let mut w = World::new();
    let mut rex = w.join("Rex");
    let who = w.who(&rex);
    rex.read();
    for n in 0..40 {
        let goal = if n % 2 == 0 { Goal::Isle(who) } else { Goal::Lake };
        w.g.handle(rex.id, ClientMsg::Travel(goal), w.now);
        assert!(rex.read().iter().any(|m| matches!(m, ServerMsg::Place { .. } | ServerMsg::Notice(_))), "trip {n}");
    }
    for msg in [
        ClientMsg::SetIsle { title: String::new(), open: true },
        ClientMsg::SetTrust { who: 9, trust: Trust::Visit },
        ClientMsg::Invite { who: 9 },
        ClientMsg::NewLink,
        ClientMsg::AskIsles,
    ] {
        w.g.handle(rex.id, msg, w.now);
        assert_eq!(notices(&mut rex), ["Not so fast! Try again in a moment."]);
    }
    // Plans and paws do not slow each other down.
    w.g.handle(rex.id, ClientMsg::Emote(1), w.now);
    assert_eq!(rex.read(), [ServerMsg::Emote { id: rex.id, emote: 1 }]);
}

#[test]
fn fishing_works_on_an_isle() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let map = w.g.places.map(isle);
    let water = (0..96 * 72).map(|i| (i % 96, i / 96)).find(|t| map.tile(t.0, t.1).is_water()).unwrap();
    let water = (water.0 * 16 + 8, water.1 * 16 + 8);
    let shore = nearest(map, water).unwrap();
    w.put(&rex, shore);
    w.does(&rex, ClientMsg::Cast { x: water.0 as u16, y: water.1 as u16 });
    let zone = w.g.places.map(isle).cast_zone(shore, water).unwrap();
    assert_eq!(w.g.players[&rex.id].line.as_ref().unwrap().zone, zone);
    w.waits(1_200_000);
    assert!(rex.read().iter().any(|m| matches!(m, ServerMsg::Caught { .. })));
    // Travelling with a fish on the line lets it go.
    w.does(&rex, ClientMsg::PullIn);
    w.does(&rex, ClientMsg::Cast { x: water.0 as u16, y: water.1 as u16 });
    while !rex.read().iter().any(|m| matches!(m, ServerMsg::Bite { .. })) {
        w.waits(TICK_MS);
    }
    w.does(&rex, ClientMsg::StartReel);
    w.goes(&rex, LAKE);
    assert!(notices(&mut rex).iter().any(|n| n.ends_with("got away!")));
    w.does(&rex, ClientMsg::Tap { t_ms: 400 });
    assert_eq!(rex.read(), []);
}

/// A full isle with forty pups on it, where everybody builds as fast as they
/// may. The numbers are far from what is needed, so that a busy computer does
/// not matter.
#[test]
fn a_full_isle_is_quick() {
    let mut w = World::new();
    let (rex, isle) = w.host("Rex");
    w.rich(&rex);
    for (slot, row) in [(LAND_SLOT, 1), (LAND_SLOT, 2), (ISLE_SLOT, row("Little house"))] {
        w.does(&rex, ClientMsg::Buy { slot, row });
    }
    w.does(&rex, ClientMsg::SetIsle { title: String::new(), open: true });
    let mut guests: Vec<Client> = (0..MOST_PUPS - 1).map(|_| w.join("Pup")).collect();
    guests.iter().for_each(|c| w.goes(c, isle));
    for ty in 18..54 {
        let ground = (24..72).map(|tx| (tx, ty, Tile::Moss.code())).collect();
        w.does(&rex, ClientMsg::Build(Edit::Ground(ground)));
    }
    for n in 0..400 {
        let at = (24 * 16 + 20 + n % 20 * 36, 18 * 16 + 30 + n / 20 * 27);
        w.does(&rex, ClientMsg::Build(Edit::Put(thing("Little house", at))));
    }
    assert!(w.isle(isle).things.len() > 380);
    let corner = nearest(w.g.places.map(isle), (71 * 16, 53 * 16)).unwrap();
    let started = std::time::Instant::now();
    let edits = 300;
    for n in 0..edits {
        guests.iter().for_each(|c| w.put(c, corner));
        let tile = [Tile::Void, Tile::Moss][n % 2].code();
        let ground = (0..300).map(|i| (24 + (i % 48) as u8, 48 + (i / 48) as u8, tile)).collect();
        w.does(&rex, ClientMsg::Build(Edit::Ground(ground)));
        guests.iter_mut().for_each(|c| drop(c.read()));
    }
    let each = started.elapsed().as_secs_f32() * 1000.0 / edits as f32;
    println!("{each:.2} ms for one edit that moves forty pups on a full isle");
    assert!(each < 30.0, "{each} ms for one edit");

    let started = std::time::Instant::now();
    guests.iter().for_each(|c| w.goes(c, LAKE));
    guests.iter().for_each(|c| w.goes(c, isle));
    let each = started.elapsed().as_secs_f32() * 1000.0 / (guests.len() * 2) as f32;
    println!("{each:.2} ms for one trip to a full isle or back");
    assert!(each < 30.0, "{each} ms for one trip");
}

#[test]
fn nobody_stands_in_a_wall() {
    let mut w = World::new();
    let (mut rex, isle) = w.host("Rex");
    let door = w.isle(isle).spawn();
    let tile = ((door.0 / 16) as u8, (door.1 / 16 + 4) as u8);
    let at = (tile.0 as i32 * 16 + 8, tile.1 as i32 * 16 + 10);
    w.does(&rex, ClientMsg::Build(Edit::Ground(square(at, 2, Tile::Moss.code()))));
    let ids: Vec<u16> = w.isle(isle).things.iter().map(|t| t.id).collect();
    ids.into_iter().for_each(|id| w.does(&rex, ClientMsg::Build(Edit::Take(id))));
    w.put(&rex, at);
    w.does(&rex, ClientMsg::Build(Edit::Walls(vec![(tile.0, tile.1, 0)])));
    assert_ne!(w.feet(&rex), at);
    w.does(&rex, ClientMsg::Build(Edit::Walls(vec![(tile.0, tile.1, NO_WALL)])));
    assert_eq!(rex.read().iter().filter(|m| matches!(m, ServerMsg::MoveBack(_))).count(), 1);
}
