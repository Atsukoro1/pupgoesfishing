//! Toys that are played with by running about: the stick, the firefly and the
//! mushrooms that sing.

use super::Game;
use super::toys::{Out, ahead};
use pup_shared::byname::{BROUGHT, FIREFLIES};
use pup_shared::map::Map;
use pup_shared::proto::{Motion, Pose, ServerMsg};
use pup_shared::rng::Rng;
use pup_shared::toys::{EMPTY, FIREFLY_MS, Fly, SONG_NOTES, State, sings_ms};
use std::f32::consts::PI;

/// How hard a stick is thrown, in pixels per tick.
const THROW: f32 = 28.0;
/// A pup this close takes what lies or flies there.
const REACH: f32 = 15.0;
/// This close to whoever threw it a stick is handed over.
const BRINGS: f32 = 26.0;
/// Nobody takes back at once what was just let go.
const PAUSE: u64 = 700;
/// The firefly cannot be taken from a pup that has only just caught it.
const SAFE: u64 = 1_500;
/// It does not stay with anybody for longer.
const WRIGGLES: u64 = 8_000;
/// Pixels per tick, a little slower than a pup.
const FLIES: f32 = 5.6;
/// It keeps this close to its jar.
const ROAMS: f32 = 130.0;
/// A pup that takes it farther away loses it.
const STRAYS: f32 = 280.0;
/// When it is late and nobody wants it, it goes home after this time.
const WAITS: u64 = 15_000;
/// A song that nobody goes on with is over.
const FORGETS: u64 = 40_000;
const HEART: u8 = 0;

/// What only the server knows about a game.
#[derive(Default)]
pub(super) struct Timing {
    /// When something was last taken, thrown or sung.
    since: u64,
    ends: u64,
    heading: f32,
}

/// A pup that may take part: it stands on its own paws and does not fish.
struct Runner {
    id: u32,
    place: u32,
    motion: Motion,
}

impl Runner {
    fn at(&self) -> (f32, f32) {
        (self.motion.x as f32, self.motion.y as f32)
    }
    fn far(&self, at: (f32, f32)) -> f32 {
        (self.motion.x as f32 - at.0).hypot(self.motion.y as f32 - at.1)
    }
}

/// An angle of at most `wide` to either side.
fn turn(rng: &mut Rng, wide: f32) -> f32 {
    (rng.below(2001) as f32 / 1000.0 - 1.0) * wide
}

fn free(map: &Map, at: (f32, f32)) -> bool {
    map.walkable(at.0.round() as i32, at.1.round() as i32)
}

impl Out {
    /// Takes the stick that lies there, or throws the one in the mouth.
    pub(super) fn touch_stick(&mut self, id: u32, me: Motion, now: u64) -> bool {
        let State::Stick { by, thrower } = &mut self.toy.state else { return false };
        if *by == id {
            (*by, *thrower) = (EMPTY, id);
            self.at = (me.x as f32, me.y as f32);
            (self.toy.x, self.toy.y) = (me.x, me.y);
            let (dx, dy) = ahead(me.dir);
            self.speed = (dx * THROW, dy * THROW);
        } else if *by == EMPTY && self.speed == (0.0, 0.0) {
            *by = id;
        } else {
            return false;
        }
        self.game.since = now;
        true
    }

    /// Opens the jar.
    pub(super) fn open_jar(&mut self, rng: &mut Rng, now: u64) -> bool {
        let at = (self.toy.x, self.toy.y);
        let State::Firefly { fly, won, late } = &mut self.toy.state else { return false };
        if *fly != Fly::Jar {
            return false;
        }
        (*fly, *won, *late) = (Fly::Free(at.0, at.1), EMPTY, 0);
        self.at = (at.0 as f32, at.1 as f32);
        self.game = Timing { since: now, ends: now + FIREFLY_MS, heading: turn(rng, PI) };
        true
    }

    /// Begins a song, or sings the next note of it.
    pub(super) fn sing(&mut self, note: Option<u8>, id: u32, rng: &mut Rng, now: u64) -> bool {
        let State::Song(song) = &mut self.toy.state else { return false };
        let fresh = rng.below(SONG_NOTES as u32) as u8;
        if !song.is_on() {
            song.begin(fresh);
        } else {
            // Not before the mushrooms are done.
            let sings = song.done == 0 && now < self.game.since + sings_ms(song.notes.len());
            let Some(note) = note.filter(|n| (*n as usize) < SONG_NOTES && !sings) else { return false };
            song.press(note, id, fresh);
        }
        self.game.since = now;
        true
    }

    fn lay_down(&mut self, map: &Map) {
        if free(map, self.at) {
            (self.toy.x, self.toy.y) = (self.at.0.round() as u16, self.at.1.round() as u16);
        } else {
            self.at = (self.toy.x as f32, self.toy.y as f32);
        }
        self.speed = (0.0, 0.0);
    }

    /// Returns whether anything changed, and who brought the stick back.
    fn tick_stick(&mut self, map: &Map, runners: &[&Runner], now: u64) -> (bool, Option<u32>) {
        let State::Stick { by, thrower } = self.toy.state else { return (false, None) };
        let waited = now >= self.game.since + PAUSE;
        if by == EMPTY {
            let flies = self.speed != (0.0, 0.0);
            if flies {
                self.roll(map);
            }
            let slow = self.speed.0.hypot(self.speed.1) < 5.0;
            let taker = runners.iter().find(|r| {
                slow && r.motion.pose == Pose::Walk && r.far(self.at) < REACH && (waited || r.id != thrower)
            });
            if let Some(r) = taker {
                self.toy.state = State::Stick { by: r.id, thrower };
                self.speed = (0.0, 0.0);
                self.game.since = now;
            }
            return (flies || taker.is_some(), None);
        }
        let Some(holder) = runners.iter().find(|r| r.id == by) else {
            self.toy.state = State::Stick { by: EMPTY, thrower: EMPTY };
            self.lay_down(map);
            return (true, None);
        };
        self.at = holder.at();
        let waiting = runners.iter().find(|r| r.id == thrower && r.id != by && waited && r.far(self.at) < BRINGS);
        let Some(friend) = waiting else { return (false, None) };
        self.toy.state = State::Stick { by: friend.id, thrower: EMPTY };
        self.at = friend.at();
        self.game.since = now;
        (true, Some(by))
    }

    fn tick_firefly(&mut self, map: &Map, runners: &[&Runner], rng: &mut Rng, now: u64) -> bool {
        let jar = (self.toy.x as f32, self.toy.y as f32);
        let State::Firefly { fly, won, late } = &mut self.toy.state else { return false };
        if *fly == Fly::Jar {
            return false;
        }
        let over = now >= self.game.ends;
        let before = (*fly, *late);
        *late = (4 - (self.game.ends.saturating_sub(now) * 4).div_ceil(FIREFLY_MS)).min(3) as u8;
        let walks = |r: &&&Runner| r.motion.pose == Pose::Walk;
        let nearest = |at: (f32, f32), but: u32| {
            let others = runners.iter().filter(move |r| r.id != but).filter(walks).map(move |r| (r.far(at), r.id, r.at()));
            others.min_by(|a, b| a.0.total_cmp(&b.0))
        };
        let slips = |game: &mut Timing, rng: &mut Rng, at: (f32, f32)| {
            game.since = now;
            game.heading = turn(rng, PI);
            Fly::Free(at.0.round() as u16, at.1.round() as u16)
        };
        match *fly {
            Fly::Jar => {}
            Fly::On(id) => match runners.iter().find(|r| r.id == id) {
                Some(holder) if holder.far(jar) < STRAYS => {
                    self.at = holder.at();
                    let held = now - self.game.since;
                    let thief = nearest(self.at, id).filter(|n| n.0 < REACH && held >= SAFE);
                    if over {
                        (*fly, *won) = (Fly::Jar, id);
                    } else if let Some((_, thief, _)) = thief {
                        *fly = Fly::On(thief);
                        self.game.since = now;
                    } else if held >= WRIGGLES {
                        *fly = slips(&mut self.game, rng, self.at);
                    }
                }
                // Its pup is gone, or fishes, or ran too far.
                _ => *fly = slips(&mut self.game, rng, self.at),
            },
            Fly::Free(..) => {
                let near = nearest(self.at, EMPTY);
                if let Some((_, id, _)) = near.filter(|n| n.0 < REACH && now >= self.game.since + PAUSE) {
                    // Late as it is, it falls asleep right there.
                    (*fly, *won) = if over { (Fly::Jar, id) } else { (Fly::On(id), EMPTY) };
                    self.game.since = now;
                } else if now >= self.game.ends + WAITS {
                    *fly = Fly::Jar;
                } else {
                    let (dx, dy) = (self.at.0 - jar.0, self.at.1 - jar.1);
                    self.game.heading += turn(rng, 0.45);
                    if dx.hypot(dy) > ROAMS {
                        self.game.heading = (-dy).atan2(-dx) + turn(rng, 0.6);
                    } else if let Some((_, _, from)) = near.filter(|n| n.0 < 40.0) {
                        self.game.heading = (self.at.1 - from.1).atan2(self.at.0 - from.0) + turn(rng, 0.7);
                    }
                    // Around whatever is in the way.
                    let way = (0..8).map(|n| self.game.heading + (if n % 2 == 0 { n } else { -n - 1 }) as f32 * 0.4);
                    let step = way.map(|a| (a, (self.at.0 + a.cos() * FLIES, self.at.1 + a.sin() * FLIES)));
                    if let Some((heading, at)) = step.into_iter().find(|s| free(map, s.1)) {
                        (self.game.heading, self.at) = (heading, at);
                    } else {
                        self.at = jar;
                    }
                    *fly = Fly::Free(self.at.0.round() as u16, self.at.1.round() as u16);
                }
            }
        }
        before != (*fly, *late)
    }
}

impl Game {
    pub(super) fn tick_play(&mut self, now: u64) {
        let plays = |s: &State| matches!(s, State::Stick { .. } | State::Firefly { .. } | State::Song(_));
        if !self.toys.values().any(|out| plays(&out.toy.state)) {
            return;
        }
        let ready = self.players.iter().filter(|(id, s)| s.line.is_none() && self.boat_of(**id).is_none());
        let mut runners: Vec<_> = ready.map(|(id, s)| Runner { id: *id, place: s.place, motion: s.motion }).collect();
        runners.sort_by_key(|r| r.id);
        let (mut changed, mut thanks, mut winners) = (Vec::new(), Vec::new(), Vec::new());
        for (owner, out) in &mut self.toys {
            let map = self.places.map(out.place);
            let here: Vec<_> = runners.iter().filter(|r| r.place == out.place).collect();
            let news = match &mut out.toy.state {
                State::Stick { .. } => {
                    let (news, brought) = out.tick_stick(map, &here, now);
                    thanks.extend(brought.map(|id| (out.place, id)));
                    news
                }
                State::Firefly { .. } => {
                    let news = out.tick_firefly(map, &here, &mut self.rng, now);
                    if let State::Firefly { fly: Fly::Jar, won, .. } = out.toy.state
                        && news
                    {
                        winners.push(won);
                    }
                    news
                }
                State::Song(song) if song.is_on() && now >= out.game.since + FORGETS => {
                    song.over = true;
                    true
                }
                _ => false,
            };
            if news {
                changed.push(*owner);
            }
        }
        changed.into_iter().for_each(|owner| self.show_toy(owner));
        for (place, id) in thanks {
            self.tell(place, &ServerMsg::Emote { id, emote: HEART });
            self.count(id, BROUGHT, None, now);
        }
        // Nobody is the number of no pup.
        winners.into_iter().for_each(|id| self.count(id, FIREFLIES, None, now));
    }
}

#[cfg(test)]
mod tests {
    use super::super::TICK_MS;
    use super::super::tests::{Client, T0, game, join, last_toy};
    use super::*;
    use pup_shared::proto::{ClientMsg, Dir};
    use pup_shared::toys::{Act, BUBBLES, FIREFLY, SONG, STICK, TOY_SLOT};

    /// Two pups at the spawn, and the first one takes out a toy.
    fn two(kind: u8) -> (Game, Client, Client) {
        let mut g = game();
        let (a, b) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Bára", T0));
        g.players.get_mut(&a.id).unwrap().owned.insert((TOY_SLOT, kind));
        let spawn = g.places.lake.spawn;
        stand(&mut g, a.id, spawn, Pose::Stand);
        stand(&mut g, b.id, (spawn.0, spawn.1 + 70), Pose::Stand);
        g.handle(a.id, ClientMsg::PutToy(kind), T0);
        (g, a, b)
    }

    fn stand(g: &mut Game, id: u32, (x, y): (i32, i32), pose: Pose) {
        g.players.get_mut(&id).unwrap().motion = Motion { x: x as u16, y: y as u16, pose, dir: Dir::Down };
    }

    fn touch(g: &mut Game, id: u32, owner: u32, act: Act, now: u64) {
        g.handle(id, ClientMsg::UseToy { owner, act }, now);
    }

    #[test]
    fn a_stick_is_thrown_fetched_and_brought_back() {
        let (mut g, mut a, mut b) = two(STICK);
        assert_eq!(last_toy(&mut a).state, State::Stick { by: a.id, thrower: EMPTY }, "it begins in the mouth");
        let from = g.players[&a.id].motion;
        touch(&mut g, b.id, a.id, Act::Touch, T0 + 50);
        assert_eq!(g.toys[&a.id].toy.state, State::Stick { by: a.id, thrower: EMPTY }, "nobody takes it out of a mouth");
        touch(&mut g, a.id, a.id, Act::Touch, T0 + 100);
        let mut now = T0 + 100;
        for _ in 0..40 {
            now += TICK_MS;
            g.tick(now);
        }
        let lies = last_toy(&mut a);
        assert_eq!(lies.state, State::Stick { by: EMPTY, thrower: a.id });
        assert!(lies.y as i32 - from.y as i32 > 60, "it flew {} pixels", lies.y as i32 - from.y as i32);

        // Whoever only stands there does not take it, and whoever runs there does.
        stand(&mut g, b.id, (lies.x as i32, lies.y as i32), Pose::Sit);
        g.tick(now + 100);
        assert_eq!(g.toys[&a.id].toy.state, State::Stick { by: EMPTY, thrower: a.id });
        stand(&mut g, b.id, (lies.x as i32, lies.y as i32), Pose::Walk);
        g.tick(now + 200);
        assert_eq!(last_toy(&mut a).state, State::Stick { by: b.id, thrower: a.id });
        b.read();
        stand(&mut g, b.id, (from.x as i32 + 10, from.y as i32), Pose::Walk);
        g.tick(now + 1_200);
        assert_eq!(last_toy(&mut a).state, State::Stick { by: a.id, thrower: EMPTY });
        assert!(b.read().contains(&ServerMsg::Emote { id: b.id, emote: HEART }), "good pup");

        // It is not taken along when its holder leaves.
        touch(&mut g, a.id, a.id, Act::Touch, now + 1_300);
        g.toys.get_mut(&a.id).unwrap().toy.state = State::Stick { by: b.id, thrower: EMPTY };
        g.leave(b.id, now + 1_400);
        g.tick(now + 1_500);
        assert_eq!(last_toy(&mut a).state, State::Stick { by: EMPTY, thrower: EMPTY });
    }

    #[test]
    fn the_firefly_goes_from_pup_to_pup_and_falls_asleep_on_one() {
        let (mut g, mut a, b) = two(FIREFLY);
        let owner = a.id;
        touch(&mut g, a.id, a.id, Act::Touch, T0);
        let fly = |g: &Game| {
            let State::Firefly { fly, won, .. } = g.toys[&owner].toy.state else { panic!() };
            (fly, won)
        };
        assert!(matches!(fly(&g).0, Fly::Free(..)));
        let (mut now, mut last) = (T0, fly(&g).0);
        let (mut changes, mut stages) = (0, std::collections::BTreeSet::new());
        while fly(&g).0 != Fly::Jar {
            now += TICK_MS;
            assert!(now < T0 + FIREFLY_MS + WAITS + 1_000, "it ends some day");
            // Both run after it, one of them slower.
            let goal = match fly(&g).0 {
                Fly::Free(x, y) => (x as i32, y as i32),
                Fly::On(id) => (g.players[&id].motion.x as i32, g.players[&id].motion.y as i32),
                Fly::Jar => unreachable!(),
            };
            for (id, speed) in [(a.id, 7), (b.id, 6)] {
                let m = g.players[&id].motion;
                let step = |v: u16, to: i32| v as i32 + (to - v as i32).clamp(-speed, speed);
                // Along whatever is in the way, like a pup.
                for to in [(step(m.x, goal.0), m.y as i32), (m.x as i32, step(m.y, goal.1))] {
                    let m = g.players[&id].motion;
                    let to = (if to.0 == m.x as i32 { m.x as i32 } else { to.0 }, to.1);
                    let to = if to.1 == m.y as i32 { to } else { (m.x as i32, to.1) };
                    if g.places.lake.walkable(to.0, to.1) {
                        stand(&mut g, id, to, Pose::Walk);
                    }
                }
            }
            g.tick(now);
            if let Fly::Free(x, y) = fly(&g).0 {
                assert!(g.places.lake.walkable(x as i32, y as i32), "nobody gets there");
            }
            if let State::Firefly { late, .. } = g.toys[&a.id].toy.state {
                stages.insert(late);
            }
            changes += matches!((last, fly(&g).0), (Fly::On(a), Fly::On(b)) if a != b) as u32;
            last = fly(&g).0;
        }
        assert!(now >= T0 + FIREFLY_MS, "it sleeps after {} ms", now - T0);
        assert!(changes >= 2, "it changed {changes} times");
        assert_eq!(stages.into_iter().collect::<Vec<_>>(), [0, 1, 2, 3]);
        assert!([a.id, b.id].contains(&fly(&g).1));
        // The next game begins with a touch.
        let toy = last_toy(&mut a);
        stand(&mut g, a.id, (toy.x as i32, toy.y as i32), Pose::Stand);
        touch(&mut g, a.id, a.id, Act::Touch, now + 2_000);
        assert!(matches!(fly(&g), (Fly::Free(..), EMPTY)));
    }

    #[test]
    fn everybody_near_sings_along() {
        let (mut g, mut a, b) = two(SONG);
        let spot = last_toy(&mut a);
        stand(&mut g, b.id, (spot.x as i32, spot.y as i32 + 20), Pose::Stand);
        let mut now = T0 + 1_000;
        touch(&mut g, a.id, a.id, Act::Touch, now);
        let owner = a.id;
        let song = |g: &Game| {
            let State::Song(song) = &g.toys[&owner].toy.state else { panic!() };
            song.clone()
        };
        let first = song(&g).notes[0];
        touch(&mut g, b.id, a.id, Act::Play(first, 0, 0), now + 100);
        assert_eq!(song(&g).presses, 0, "not while they sing");
        for round in 1..=4 {
            assert_eq!(song(&g).notes.len(), round);
            now += sings_ms(round);
            for (n, note) in song(&g).notes.into_iter().enumerate() {
                now += 200;
                touch(&mut g, [a.id, b.id][n % 2], a.id, Act::Play(note, 0, 0), now);
            }
        }
        let wrong = (song(&g).notes[0] + 1) % SONG_NOTES as u8;
        touch(&mut g, b.id, a.id, Act::Play(wrong, 0, 0), now + sings_ms(5));
        let end = song(&g);
        assert!(end.over && end.best == 4 && end.by == b.id, "{end:?}");
        touch(&mut g, b.id, a.id, Act::Touch, now + 10_000);
        assert_eq!((song(&g).notes.len(), song(&g).best), (1, 4));
        g.tick(now + 11_000 + FORGETS);
        assert!(song(&g).over, "nobody went on");
    }

    #[test]
    fn bubbles_are_turned_on_and_off() {
        let (mut g, mut a, _b) = two(BUBBLES);
        assert_eq!(last_toy(&mut a).state, State::Bubbles { on: true });
        touch(&mut g, a.id, a.id, Act::Touch, T0 + 100);
        assert_eq!(last_toy(&mut a).state, State::Bubbles { on: false });
    }
}
