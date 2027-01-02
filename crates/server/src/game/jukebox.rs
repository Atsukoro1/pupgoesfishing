//! Rooms in which pups listen together. A room is known by the account of the
//! pup whose jukebox it is. It goes on when that pup walks away, goes home or
//! loses its connection, as long as somebody listens.

use super::Game;
use pup_shared::jukebox::{Juke, LONGEST_MS, MAX_SONGS, MAX_SONGS_EACH, Room, Song};
use pup_shared::proto::ServerMsg;
use pup_shared::toys::State;
use std::collections::{HashMap, HashSet};

/// Nobody has heard of a song for this long: then it does not play at all.
const SILENT_MS: u64 = 40_000;
/// The last moments of a song need not reach everybody at the same time.
const TAIL_MS: u64 = 1_200;
/// Whoever is back within this time finds the headphones still on.
const BACK_MS: u64 = 3 * 60_000;

struct Open {
    name: String,
    songs: Vec<Song>,
    since: u64,
    /// How long the song takes that plays, as soon as a browser has told.
    long: Option<u64>,
    /// Pups whose browser cannot play it.
    fails: HashSet<u32>,
    pups: Vec<u32>,
    /// Accounts that the owner has sent out, until they are asked in again.
    out: HashSet<i64>,
    next: u16,
}

impl Open {
    /// Takes a song out. Returns whether there was one.
    fn drop_song(&mut self, n: u16, now: u64) -> bool {
        let Some(at) = self.songs.iter().position(|s| s.n == n) else { return false };
        self.songs.remove(at);
        if at == 0 {
            self.begin(now);
        }
        true
    }

    fn begin(&mut self, now: u64) {
        (self.since, self.long) = (now, None);
        self.fails.clear();
    }
}

#[derive(Default)]
pub(super) struct Rooms {
    open: HashMap<u32, Open>,
    /// Which room a pup listens to.
    of: HashMap<u32, u32>,
    /// Accounts that left the game with headphones on: the room and when.
    left: HashMap<i64, (u32, u64)>,
}

impl Game {
    /// The room a pup listens to, or 0.
    pub(super) fn listens_to(&self, id: u32) -> u32 {
        self.rooms.of.get(&id).copied().unwrap_or(0)
    }

    /// Who wears headphones in a place, for `reader` who comes there.
    pub(super) fn listeners_in(&self, place: u32, reader: u32) -> Vec<ServerMsg> {
        let here = |id: &u32| *id != reader && self.players.get(id).is_some_and(|s| s.place == place);
        self.rooms.of.iter().filter(|(id, _)| here(id)).map(|(id, to)| ServerMsg::Listens { id: *id, to: *to }).collect()
    }

    /// A jukebox was put down. Its owner is the first to listen.
    pub(super) fn open_room(&mut self, id: u32, now: u64) {
        let Some(s) = self.players.get(&id) else { return };
        let (who, name) = (s.who(), s.name.clone());
        self.rooms.open.entry(who).or_insert_with(|| Open {
            name,
            songs: Vec::new(),
            since: now,
            long: None,
            fails: HashSet::new(),
            pups: Vec::new(),
            out: HashSet::new(),
            next: 1,
        });
        self.put_on(id, who);
        self.show_jukebox(who);
    }

    /// The owner packs the jukebox up, and everybody gives the headphones back.
    pub(super) fn close_room(&mut self, id: u32) {
        let Some(who) = self.players.get(&id).map(|s| s.who()) else { return };
        let Some(room) = self.rooms.open.remove(&who) else { return };
        for pup in room.pups {
            self.rooms.of.remove(&pup);
            self.send(pup, &ServerMsg::Room(None));
            self.tell_around(pup, &ServerMsg::Listens { id: pup, to: 0 });
            if pup != id {
                self.notice(pup, &format!("{} packed the jukebox up.", room.name));
            }
        }
    }

    /// Somebody beside the jukebox takes a pair of headphones.
    pub(super) fn take_headphones(&mut self, id: u32, owner: u32) {
        let Some(who) = self.players.get(&owner).map(|s| s.who()) else { return };
        let Some(account) = self.players.get(&id).map(|s| s.account) else { return };
        if self.rooms.open.get(&who).is_some_and(|room| room.out.contains(&account)) {
            return self.notice(id, "Somebody has to offer you the headphones first.");
        }
        self.put_on(id, who);
    }

    /// Both have agreed: `id` gets headphones for what `from` hears.
    pub(super) fn share_headphones(&mut self, from: u32, id: u32) {
        let who = self.listens_to(from);
        let Some(account) = self.players.get(&id).map(|s| s.account) else { return };
        if let Some(room) = self.rooms.open.get_mut(&who) {
            room.out.remove(&account);
        }
        self.put_on(id, who);
    }

    fn put_on(&mut self, id: u32, who: u32) {
        if self.listens_to(id) == who {
            return self.tell_room_to(who, &[id]);
        }
        if !self.rooms.open.contains_key(&who) {
            return;
        }
        self.leave_room(id);
        if let Some(room) = self.rooms.open.get_mut(&who) {
            room.pups.push(id);
            self.rooms.of.insert(id, who);
            self.tell_around(id, &ServerMsg::Listens { id, to: who });
            self.tell_room(who);
        }
    }

    /// The headphones come off, for whatever reason.
    fn leave_room(&mut self, id: u32) {
        let Some(who) = self.rooms.of.remove(&id) else { return };
        self.tell_around(id, &ServerMsg::Listens { id, to: 0 });
        let Some(room) = self.rooms.open.get_mut(&who) else { return };
        room.pups.retain(|pup| *pup != id);
        room.fails.remove(&id);
        let empty = room.pups.is_empty();
        if empty && !self.has_jukebox(who) {
            self.rooms.open.remove(&who);
        } else {
            self.tell_room(who);
        }
    }

    /// A pup has left the game.
    pub(super) fn forget_listener(&mut self, id: u32, account: i64, now: u64) {
        let who = self.listens_to(id);
        if who == 0 {
            return;
        }
        self.rooms.left.insert(account, (who, now));
        self.leave_room(id);
    }

    /// Whoever comes back soon puts the headphones on again.
    pub(super) fn recall_listener(&mut self, id: u32, now: u64) {
        self.rooms.left.retain(|_, (_, left)| now < *left + BACK_MS);
        let Some(account) = self.players.get(&id).map(|s| s.account) else { return };
        if let Some((who, _)) = self.rooms.left.remove(&account) {
            self.put_on(id, who);
        }
    }

    fn has_jukebox(&self, who: u32) -> bool {
        self.toys.iter().any(|(owner, out)| {
            matches!(out.toy.state, State::Jukebox { .. }) && self.players.get(owner).is_some_and(|s| s.who() == who)
        })
    }

    /// The lights of a jukebox go on with the first song and off after the last.
    fn show_jukebox(&mut self, who: u32) {
        let plays = self.rooms.open.get(&who).is_some_and(|room| !room.songs.is_empty());
        let owner = self.players.iter().find(|(_, s)| s.who() == who).map(|(id, _)| *id);
        let Some(owner) = owner else { return };
        if let Some(State::Jukebox { on }) = self.toys.get_mut(&owner).map(|out| &mut out.toy.state)
            && *on != plays
        {
            *on = plays;
            self.show_toy(owner);
        }
    }

    fn tell_room(&mut self, who: u32) {
        let Some(pups) = self.rooms.open.get(&who).map(|room| room.pups.clone()) else { return };
        self.tell_room_to(who, &pups);
    }

    fn tell_room_to(&mut self, who: u32, readers: &[u32]) {
        let Some(room) = self.rooms.open.get(&who) else { return };
        let name = |id: &u32| Some((*id, self.players.get(id)?.name.clone()));
        let news = ServerMsg::Room(Some(Room {
            owner: who,
            name: room.name.clone(),
            songs: room.songs.clone(),
            since: room.since,
            pups: room.pups.iter().filter_map(name).collect(),
        }));
        readers.iter().for_each(|id| self.send(*id, &news));
    }

    pub(super) fn on_juke(&mut self, id: u32, juke: Juke, now: u64) {
        let who = self.listens_to(id);
        let Some((me, by)) = self.players.get(&id).map(|s| (s.who(), s.name.clone())) else { return };
        let Some(room) = self.rooms.open.get_mut(&who) else { return };
        let plays = room.songs.first().map(|s| s.n);
        match juke {
            Juke::Add(video) => {
                if room.songs.len() >= MAX_SONGS {
                    return self.notice(id, "So many songs are waiting already. Let some of them play first.");
                }
                if room.songs.iter().filter(|s| s.who == me).count() >= MAX_SONGS_EACH {
                    return self.notice(id, "Ten of your songs are waiting. Let the others choose too!");
                }
                let n = room.next;
                room.next = room.next.wrapping_add(1);
                room.songs.push(Song { n, video, who: me, by });
                if plays.is_none() {
                    room.begin(now);
                }
            }
            Juke::Drop(n) => {
                let may = me == who || room.songs.iter().any(|s| s.n == n && s.who == me);
                if !may || !room.drop_song(n, now) {
                    return;
                }
            }
            // A wrong time can only make a song longer, and its owner can end it.
            Juke::Long(n, secs) if plays == Some(n) && secs > 0 => {
                room.long = room.long.max(Some(secs as u64 * 1000)).map(|ms| ms.min(LONGEST_MS));
                return;
            }
            Juke::Fails(n) if plays == Some(n) => {
                room.fails.insert(id);
                // In some countries it may play all the same.
                if room.fails.len() * 2 <= room.pups.len() {
                    return;
                }
                room.drop_song(n, now);
                let pups = room.pups.clone();
                pups.into_iter().for_each(|pup| self.notice(pup, "YouTube does not let that song be played here."));
            }
            Juke::Long(..) | Juke::Fails(_) => return,
            Juke::TakeOff => {
                self.leave_room(id);
                return self.send(id, &ServerMsg::Room(None));
            }
            Juke::Out(pup) => {
                if me != who || pup == id || !room.pups.contains(&pup) {
                    return;
                }
                if let Some(s) = self.players.get(&pup) {
                    room.out.insert(s.account);
                }
                self.leave_room(pup);
                self.send(pup, &ServerMsg::Room(None));
                return self.notice(pup, &format!("{by} took the headphones back."));
            }
        }
        self.tell_room(who);
        self.show_jukebox(who);
    }

    pub(super) fn tick_rooms(&mut self, now: u64) {
        let mut next = Vec::new();
        for (who, room) in &mut self.rooms.open {
            let Some(n) = room.songs.first().map(|s| s.n) else { continue };
            let over = match room.long {
                Some(long) => now >= room.since + long + TAIL_MS,
                // Without listeners nobody can tell.
                None => !room.pups.is_empty() && now >= room.since + SILENT_MS,
            };
            if over {
                room.drop_song(n, now);
                next.push(*who);
            } else if room.pups.is_empty() && room.long.is_none() {
                room.since = now;
            }
        }
        for who in next {
            self.tell_room(who);
            self.show_jukebox(who);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Client, T0, code_of, game, join};
    use super::*;
    use pup_shared::proto::{ClientMsg, Motion};
    use pup_shared::together::LISTEN;
    use pup_shared::toys::{Act, BALL, JUKEBOX, TOY_SLOT};

    const A: [u8; 11] = *b"aaaaaaaaaaa";
    const B: [u8; 11] = *b"bbbbbbbbbbb";

    /// Two pups side by side, and the jukebox of the first one is out.
    fn two() -> (Game, Client, Client, String) {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Bára", T0));
        let code = code_of(&mut b);
        let (x, y) = (g.places.lake.spawn.0 as u16, g.places.lake.spawn.1 as u16);
        for (id, dx) in [(a.id, 0), (b.id, 30)] {
            g.players.get_mut(&id).unwrap().motion = Motion { x: x + dx, y, ..Motion::default() };
        }
        g.players.get_mut(&a.id).unwrap().owned.extend([(TOY_SLOT, JUKEBOX), (TOY_SLOT, BALL)]);
        g.handle(a.id, ClientMsg::PutToy(JUKEBOX), T0);
        a.read();
        b.read();
        (g, a, b, code)
    }

    fn room(c: &mut Client) -> Option<Option<Room>> {
        c.read().into_iter().filter_map(|m| if let ServerMsg::Room(room) = m { Some(room) } else { None }).next_back()
    }

    fn videos(room: Option<Option<Room>>) -> Vec<[u8; 11]> {
        room.flatten().expect("a room").songs.iter().map(|s| s.video).collect()
    }

    fn share(g: &mut Game, a: &Client, b: &Client, now: u64) {
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: LISTEN }, now);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: LISTEN, yes: true }, now);
    }

    #[test]
    fn headphones_are_offered_and_everybody_adds_songs() {
        let (mut g, mut a, mut b, _) = two();
        // Nobody without headphones says what is played.
        g.handle(b.id, ClientMsg::Juke(Juke::Add(B)), T0);
        assert_eq!(room(&mut a), None);
        // And whoever has none cannot share them.
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: LISTEN }, T0);
        assert!(g.offers.is_empty());

        share(&mut g, &a, &b, T0 + 100);
        let news = b.read();
        let who = g.players[&a.id].who();
        assert!(news.contains(&ServerMsg::Listens { id: b.id, to: who }), "{news:?}");
        g.handle(b.id, ClientMsg::Juke(Juke::Add(B)), T0 + 1000);
        g.handle(a.id, ClientMsg::Juke(Juke::Add(A)), T0 + 2000);
        let seen = room(&mut b).flatten().unwrap();
        assert_eq!((seen.since, seen.name.as_str(), seen.pups.len()), (T0 + 1000, "Rex", 2));
        assert_eq!(seen.songs.iter().map(|s| (s.video, s.by.as_str())).collect::<Vec<_>>(), [(B, "Bára"), (A, "Rex")]);
        assert_eq!(room(&mut a), Some(Some(seen)));
        assert_eq!(g.toys[&a.id].toy.state, State::Jukebox { on: true });
    }

    #[test]
    fn songs_follow_each_other_by_the_clock() {
        let (mut g, mut a, mut b, _) = two();
        share(&mut g, &a, &b, T0);
        for video in [A, B, A] {
            g.handle(a.id, ClientMsg::Juke(Juke::Add(video)), T0);
        }
        let first = room(&mut a).flatten().unwrap().songs[0].n;
        g.handle(b.id, ClientMsg::Juke(Juke::Long(first, 3)), T0 + 500);
        g.handle(a.id, ClientMsg::Juke(Juke::Long(first, 60)), T0 + 600);
        // The shorter time was a mistake, or a joke.
        g.tick(T0 + 10_000);
        assert_eq!(room(&mut a), None);
        g.tick(T0 + 61_300);
        assert_eq!(videos(room(&mut a)), [B, A]);
        // It belongs to somebody else.
        g.handle(b.id, ClientMsg::Juke(Juke::Drop(first + 1)), T0 + 62_000);
        assert_eq!(room(&mut a), None);
        // One browser of two fails, then both.
        g.handle(b.id, ClientMsg::Juke(Juke::Fails(first + 1)), T0 + 62_000);
        assert_eq!(room(&mut a), None);
        g.handle(a.id, ClientMsg::Juke(Juke::Fails(first + 1)), T0 + 62_000);
        assert_eq!(videos(room(&mut a)), [A]);
        // Nobody ever hears of the last one.
        g.tick(T0 + 62_000 + SILENT_MS);
        assert!(videos(room(&mut a)).is_empty());
        assert_eq!(g.toys[&a.id].toy.state, State::Jukebox { on: false });
    }

    #[test]
    fn a_room_outlives_its_owner_but_not_its_jukebox() {
        let (mut g, a, mut b, code) = two();
        let who = g.players[&a.id].who();
        share(&mut g, &a, &b, T0);
        g.handle(a.id, ClientMsg::Juke(Juke::Add(A)), T0);
        // A reload keeps the headphones on.
        g.leave(b.id, T0 + 1000);
        assert_eq!(g.rooms.open[&who].pups, [a.id]);
        b = join(&mut g, &code, "", T0 + 2000);
        assert_eq!(videos(room(&mut b)), [A]);
        g.leave(a.id, T0 + 3000);
        assert_eq!(videos(room(&mut b)), [A]);
        g.handle(b.id, ClientMsg::Juke(Juke::TakeOff), T0 + 4000);
        assert_eq!(room(&mut b), Some(None));
        assert!(g.rooms.open.is_empty() && g.rooms.of.is_empty());

        // Another toy takes the place of the jukebox.
        let (mut g, a, mut b, _) = two();
        share(&mut g, &a, &b, T0);
        g.handle(a.id, ClientMsg::PutToy(JUKEBOX), T0 + 10);
        assert!(room(&mut b).flatten().is_some(), "it was only moved");
        g.handle(a.id, ClientMsg::PutToy(BALL), T0 + 20);
        assert_eq!(room(&mut b), Some(None));
        assert!(g.rooms.open.is_empty());
    }

    #[test]
    fn the_owner_can_take_headphones_back() {
        let (mut g, a, mut b, _) = two();
        let touch = ClientMsg::UseToy { owner: a.id, act: Act::Touch };
        g.handle(b.id, touch.clone(), T0);
        assert_ne!(g.listens_to(b.id), 0);
        g.handle(b.id, ClientMsg::Juke(Juke::Out(a.id)), T0);
        assert_ne!(g.listens_to(a.id), 0);
        g.handle(a.id, ClientMsg::Juke(Juke::Out(b.id)), T0);
        assert_eq!(room(&mut b), Some(None));
        g.handle(b.id, touch, T0 + 100);
        assert_eq!(g.listens_to(b.id), 0, "not without being asked");
        share(&mut g, &a, &b, T0 + 200);
        assert_ne!(g.listens_to(b.id), 0);
    }

    #[test]
    fn nobody_fills_the_whole_list() {
        let (mut g, mut a, _, _) = two();
        for _ in 0..15 {
            g.on_juke(a.id, Juke::Add(A), T0);
        }
        assert_eq!(videos(room(&mut a)).len(), MAX_SONGS_EACH);
    }
}
