//! The big sleeper by the lake: whose paws are at its ears, and what it does.

use super::{Game, LAKE};
use pup_shared::proto::{Pose, ServerMsg};
use pup_shared::sleeper::{self, Does, FORGETS_MS, GOOD_MS, LOOKS_MS, Nap, RESTS_MS, SCRATCH_MS, SIGHS_MS, TOGETHER_MS, WARM_MS};

#[derive(Default)]
pub(super) struct Sleeper {
    nap: Nap,
    /// Until when each ear is scratched, if nothing more is heard.
    until: [u64; 2],
    /// How long it was scratched without a long break, and at both ears.
    scratched: u64,
    both: u64,
    /// When it was scratched last, and when it was looked after last.
    felt: u64,
    at: u64,
    /// It does not thump before, and not open its eye before. Two who come
    /// after one pup alone are still looked at.
    rests: u64,
    seen: u64,
    /// It has sighed about this scratch already.
    sighed: bool,
}

impl Sleeper {
    /// For players who come later, if there is anything to see.
    pub(super) fn message(&self) -> Option<ServerMsg> {
        let asleep = self.nap.paws == [0; 2] && self.nap.does == Does::Sleeps;
        (!asleep).then_some(ServerMsg::Sleeper(self.nap))
    }

    #[cfg(test)]
    pub(super) fn paws(&self) -> [u32; 2] {
        self.nap.paws
    }

    /// Goes on until `now`, with these paws at its ears.
    fn feel(&mut self, paws: [u32; 2], now: u64) {
        let passed = now.saturating_sub(self.at).min(500);
        self.at = now;
        let count = paws.iter().filter(|id| **id != 0).count();
        if count > 0 {
            self.felt = now;
            self.scratched += passed;
        } else if now >= self.felt + FORGETS_MS {
            (self.scratched, self.both, self.sighed) = (0, 0, false);
        }
        if count == 2 {
            self.both += passed;
        }
        let age = now.saturating_sub(self.nap.since);
        let does = match self.nap.does {
            Does::Looks if age < LOOKS_MS => Does::Looks,
            Does::Looks => {
                self.seen = now + RESTS_MS;
                self.good(now)
            }
            sighs @ (Does::Glad | Does::Sighs) if age < SIGHS_MS => sighs,
            _ if count == 2 && self.both >= TOGETHER_MS && now >= self.seen => Does::Looks,
            _ if count == 0 || self.scratched < WARM_MS => Does::Sleeps,
            _ if now < self.rests && self.sighed => Does::Sleeps,
            _ if now < self.rests => {
                self.sighed = true;
                Does::Sighs
            }
            _ if self.scratched >= GOOD_MS => self.good(now),
            _ => Does::Thumps,
        };
        let since = if does == self.nap.does { self.nap.since } else { now };
        self.nap = Nap { paws, does, since };
    }

    /// That was a good scratch.
    fn good(&mut self, now: u64) -> Does {
        self.rests = now + RESTS_MS;
        (self.scratched, self.both, self.sighed) = (0, 0, true);
        Does::Glad
    }
}

impl Game {
    /// Whether a pup stands at an ear of the sleeper, and not in a boat.
    fn at_ear(&self, id: u32, ear: usize) -> bool {
        if self.boat_of(id).is_some() {
            return false;
        }
        let Some(s) = self.players.get(&id).filter(|s| s.place == LAKE && s.motion.pose != Pose::Walk) else { return false };
        let here = (s.motion.x as i32, s.motion.y as i32);
        sleeper::on(&self.places.lake).is_some_and(|at| sleeper::in_reach(at, ear, here))
    }

    pub(super) fn on_scratch(&mut self, id: u32, ear: usize, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        if !s.scratches.take(1.0, now) || !self.at_ear(id, ear) {
            return;
        }
        let paws = &mut self.sleeper.nap.paws;
        // One pup at an ear.
        if paws[ear] == 0 || paws[ear] == id {
            self.sleeper.until[ear] = now + SCRATCH_MS;
            if paws[ear] == 0 {
                paws[ear] = id;
                let msg = ServerMsg::Sleeper(self.sleeper.nap);
                self.tell(LAKE, &msg);
            }
        }
    }

    /// Whoever goes away, in whatever way, has no paw at an ear any more.
    pub(super) fn tick_sleeper(&mut self, now: u64) {
        let before = self.sleeper.nap;
        let paws = std::array::from_fn(|ear| {
            let id = before.paws[ear];
            if id != 0 && now < self.sleeper.until[ear] && self.at_ear(id, ear) { id } else { 0 }
        });
        self.sleeper.feel(paws, now);
        if self.sleeper.nap != before {
            self.tell(LAKE, &ServerMsg::Sleeper(self.sleeper.nap));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::TICK_MS;
    use super::super::tests::{Client, T0, game, join};
    use super::*;
    use pup_shared::hold::LONG;
    use pup_shared::proto::{ClientMsg, Dir, Motion};
    use pup_shared::sleeper::{AGAIN_MS, spot};
    use pup_shared::together::LEASH;

    fn put(g: &mut Game, id: u32, (x, y): (i32, i32)) {
        g.players.get_mut(&id).unwrap().motion = Motion { x: x as u16, y: y as u16, dir: Dir::Right, pose: Pose::Stand };
    }

    fn ear(g: &Game, ear: usize) -> (i32, i32) {
        spot(sleeper::on(&g.places.lake).unwrap(), ear)
    }

    /// A pup at each ear, and one that only looks on from the dock.
    fn three() -> (Game, [Client; 3]) {
        let mut g = game();
        g.tick(T0);
        let mut all = ["Rex", "Mochi", "Bonbon"].map(|name| join(&mut g, "", name, T0));
        for n in 0..2 {
            let at = ear(&g, n);
            put(&mut g, all[n].id, at);
        }
        all.iter_mut().for_each(|c| drop(c.read()));
        (g, all)
    }

    /// Scratches for some time as a browser does, and returns what the last of
    /// them was told.
    fn scratch(g: &mut Game, paws: &[(u32, u8)], watcher: &mut Client, now: &mut u64, ms: u64) -> Vec<Nap> {
        let (from, mut next) = (*now, *now);
        while *now < from + ms {
            if *now >= next {
                next = *now + AGAIN_MS;
                paws.iter().for_each(|&(id, ear)| g.handle(id, ClientMsg::Scratch { ear }, *now));
            }
            *now += TICK_MS;
            g.tick(*now);
        }
        naps(watcher)
    }

    fn naps(c: &mut Client) -> Vec<Nap> {
        c.read().into_iter().filter_map(|m| if let ServerMsg::Sleeper(nap) = m { Some(nap) } else { None }).collect()
    }

    fn does(naps: &[Nap]) -> Vec<Does> {
        let mut all: Vec<_> = naps.iter().map(|n| n.does).collect();
        all.dedup();
        all
    }

    #[test]
    fn it_feels_nothing_from_far_away() {
        let (mut g, [a, _, mut c]) = three();
        let mut now = T0;
        let at = ear(&g, 0);
        // Beside it, at the other ear, on the move, and on an isle.
        for away in [(at.0 - 14, at.1), ear(&g, 1)] {
            put(&mut g, a.id, away);
            assert_eq!(scratch(&mut g, &[(a.id, 0)], &mut c, &mut now, 2_000), []);
        }
        put(&mut g, a.id, at);
        g.players.get_mut(&a.id).unwrap().motion.pose = Pose::Walk;
        assert_eq!(scratch(&mut g, &[(a.id, 0)], &mut c, &mut now, 2_000), []);
        put(&mut g, a.id, at);
        g.players.get_mut(&a.id).unwrap().place = 99;
        assert_eq!(scratch(&mut g, &[(a.id, 0)], &mut c, &mut now, 2_000), []);
    }

    #[test]
    fn one_pup_makes_the_leg_go_until_it_sighs() {
        let (mut g, [a, _, mut c]) = three();
        let mut now = T0;
        let seen = scratch(&mut g, &[(a.id, 0)], &mut c, &mut now, 700);
        assert_eq!(seen, [Nap { paws: [a.id, 0], does: Does::Sleeps, since: 0 }]);
        let seen = scratch(&mut g, &[(a.id, 0)], &mut c, &mut now, GOOD_MS + SIGHS_MS + 1_000);
        assert_eq!(does(&seen), [Does::Thumps, Does::Glad, Does::Sleeps]);
        assert!(seen.iter().all(|nap| nap.paws == [a.id, 0]));
        // It only tells what changes.
        assert_eq!(seen.len(), 3);
    }

    #[test]
    fn a_short_scratch_ends_by_itself() {
        let (mut g, [a, _, mut c]) = three();
        let mut now = T0;
        scratch(&mut g, &[(a.id, 0)], &mut c, &mut now, WARM_MS + 500);
        let seen = scratch(&mut g, &[], &mut c, &mut now, SCRATCH_MS + 500);
        assert_eq!((seen.len(), seen[0].paws, seen[0].does), (1, [0; 2], Does::Sleeps));
        assert_eq!(g.sleeper.message(), None);
    }

    #[test]
    fn two_pups_are_looked_at() {
        let (mut g, [a, b, mut c]) = three();
        let mut now = T0;
        let paws = [(a.id, 0), (b.id, 1)];
        let seen = scratch(&mut g, &paws, &mut c, &mut now, TOGETHER_MS + LOOKS_MS + SIGHS_MS + 1_000);
        assert_eq!(does(&seen), [Does::Sleeps, Does::Thumps, Does::Looks, Does::Glad, Does::Sleeps]);
        assert_eq!(seen.last().unwrap().paws, [a.id, b.id]);
        let eye = seen.iter().find(|n| n.does == Does::Looks).unwrap();
        assert!(eye.since >= T0 + TOGETHER_MS && eye.since <= T0 + TOGETHER_MS + 300);
    }

    #[test]
    fn a_leash_is_long_enough_for_both_ears() {
        let (mut g, [a, b, mut c]) = three();
        let mut now = T0;
        g.begin_hold(b.id, a.id, LEASH);
        let seen = scratch(&mut g, &[(a.id, 0), (b.id, 1)], &mut c, &mut now, TOGETHER_MS + 500);
        assert_eq!(does(&seen), [Does::Sleeps, Does::Thumps, Does::Looks]);
        // And no longer once its holder goes on.
        let at = sleeper::on(&g.places.lake).unwrap();
        put(&mut g, a.id, (at.0 - 56, at.1 - 118));
        scratch(&mut g, &[], &mut c, &mut now, 3_000);
        let (a, b) = (g.spot_of(a.id).unwrap(), g.spot_of(b.id).unwrap());
        assert!((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2) <= (LONG + 1).pow(2), "{a:?} {b:?}");
    }

    #[test]
    fn an_ear_has_room_for_one() {
        let (mut g, [a, b, mut c]) = three();
        let mut now = T0;
        let at = ear(&g, 0);
        put(&mut g, b.id, at);
        let seen = scratch(&mut g, &[(a.id, 0), (b.id, 0)], &mut c, &mut now, 3_000);
        assert!(seen.iter().all(|nap| nap.paws == [a.id, 0]), "{seen:?}");
    }

    #[test]
    fn after_a_good_scratch_it_wants_to_sleep() {
        let (mut g, [a, b, mut c]) = three();
        let mut now = T0;
        let solo = [(a.id, 0)];
        scratch(&mut g, &solo, &mut c, &mut now, GOOD_MS + SIGHS_MS + 500);
        scratch(&mut g, &[], &mut c, &mut now, FORGETS_MS + 2_000);
        // One sigh, and not another one before it was left alone.
        assert_eq!(does(&scratch(&mut g, &solo, &mut c, &mut now, 20_000)), [Does::Sleeps, Does::Sighs, Does::Sleeps]);
        // But two pups are still worth a look, once.
        let both = [(a.id, 0), (b.id, 1)];
        let seen = scratch(&mut g, &both, &mut c, &mut now, TOGETHER_MS + LOOKS_MS + SIGHS_MS + 1_000);
        assert_eq!(does(&seen), [Does::Sleeps, Does::Looks, Does::Glad, Does::Sleeps]);
        scratch(&mut g, &[], &mut c, &mut now, FORGETS_MS + 2_000);
        assert_eq!(does(&scratch(&mut g, &both, &mut c, &mut now, 20_000)), [Does::Sleeps, Does::Sighs, Does::Sleeps]);
        // And some minutes later all of it begins again.
        scratch(&mut g, &[], &mut c, &mut now, RESTS_MS);
        let seen = scratch(&mut g, &both, &mut c, &mut now, TOGETHER_MS + 500);
        assert_eq!(does(&seen), [Does::Sleeps, Does::Thumps, Does::Looks]);
    }

    #[test]
    fn whoever_walks_off_or_leaves_is_forgotten() {
        let (mut g, [a, b, mut c]) = three();
        let mut now = T0;
        let both = [(a.id, 0), (b.id, 1)];
        scratch(&mut g, &both, &mut c, &mut now, TOGETHER_MS / 2);
        // One walks off before the eye opens: it stays shut.
        let at = ear(&g, 1);
        put(&mut g, b.id, (at.0, at.1 - 20));
        let seen = scratch(&mut g, &both, &mut c, &mut now, 4_000);
        assert_eq!((seen[0].paws, does(&seen)), ([a.id, 0], vec![Does::Sleeps, Does::Thumps]));
        // It comes back, and both go while the sleeper looks.
        put(&mut g, b.id, at);
        let seen = scratch(&mut g, &both, &mut c, &mut now, TOGETHER_MS);
        assert_eq!(seen.last().unwrap().does, Does::Looks);
        g.leave(b.id, now);
        g.leave(a.id, now);
        let seen = scratch(&mut g, &[], &mut c, &mut now, LOOKS_MS + SIGHS_MS + 500);
        assert_eq!((seen[0].paws, does(&seen)), ([0; 2], vec![Does::Looks, Does::Glad, Does::Sleeps]));
        assert_eq!(g.sleeper.message(), None);
    }

    #[test]
    fn whoever_comes_late_sees_it_too() {
        let (mut g, [a, _, mut c]) = three();
        let mut now = T0;
        scratch(&mut g, &[(a.id, 0)], &mut c, &mut now, WARM_MS + 500);
        let mut late = join(&mut g, "", "Late", now);
        let seen = naps(&mut late);
        assert_eq!(does(&seen), [Does::Thumps]);
        let seen = scratch(&mut g, &[], &mut late, &mut now, SCRATCH_MS + 500);
        assert_eq!(does(&seen), [Does::Sleeps]);
        // Nothing to tell when nothing happens.
        assert_eq!(naps(&mut join(&mut g, "", "Later", now)), []);
    }

    #[test]
    fn nobody_scratches_faster_than_a_paw() {
        let (mut g, [a, _, mut c]) = three();
        for _ in 0..30 {
            g.handle(a.id, ClientMsg::Scratch { ear: 0 }, T0);
        }
        assert!(g.players[&a.id].scratches.tokens < 1.0);
        assert_eq!(naps(&mut c).len(), 1);
    }
}
