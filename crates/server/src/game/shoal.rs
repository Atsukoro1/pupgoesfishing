//! Fishing under the star whale. Its pool of night wakes fish, and they bite
//! almost at once; what bites there is decided in `rules` and `whale`.

use super::{FLIGHT_MS, Game, LAKE, Line, LineState, SEEN_FROM};
use pup_shared::rng::Rng;
use pup_shared::whale;

/// How soon something bites when the pool comes to a float,
const COMES_MS: (u32, u32) = (1_500, 3_500);
/// when a line goes out in the pool,
const CAST_MS: (u32, u32) = (3_000, 4_500);
/// and when somebody else lands a fish there.
const SHOAL_MS: (u32, u32) = (300, 800);
/// After a catch the line goes out again, and an epic or legendary fish has its
/// moment. See `RECAST_MS` and `PRIZE_MS` in the browser.
const RECAST_MS: u64 = 1_500 + FLIGHT_MS;
const NEXT_MS: (u32, u32) = (3_000, 4_500);
const NEXT_PRIZE_MS: (u32, u32) = (5_000, 5_500);
/// Nobody else sets off a float that is not in the water for this long yet.
const SETTLED_MS: u64 = 2_000;

impl Line {
    /// Whether the pool is over the float. The whale does not come to isles.
    fn in_pool(&self, now: u64) -> bool {
        self.place == LAKE && whale::over(now, self.at.0 as i32, self.at.1 as i32)
    }

    /// Whether the whale has a say in when it bites.
    fn is_free(&self) -> bool {
        self.stray.is_none() && matches!(self.state, LineState::Waiting { .. })
    }

    /// It bites within so many milliseconds from `from` on, if not before.
    fn hurry(&mut self, from: u64, (lo, hi): (u32, u32), rng: &mut Rng) {
        if let LineState::Waiting { until, .. } = &mut self.state {
            *until = (*until).min(from + rng.range(lo, hi) as u64);
        }
    }

    /// The pool comes and goes while the line waits.
    pub(super) fn watch_whale(&mut self, now: u64, rng: &mut Rng) {
        if !self.is_free() {
            return;
        }
        let under = self.in_pool(now);
        // Once in every pass, so a pup that fishes alone has one fish from it.
        if under && !self.under {
            self.hurry(now.max(self.wet), COMES_MS, rng);
        }
        self.shared &= under;
        self.under = under;
    }

    /// The line goes out, or the player takes it over from the pup.
    pub(super) fn cast_under(&mut self, now: u64, rng: &mut Rng) {
        self.under = self.in_pool(now);
        if self.under {
            self.hurry(now, CAST_MS, rng);
        }
    }

    /// A fish is gone. Neither the pool nor the others make the next one come
    /// before the player has seen that.
    pub(super) fn got_off(&mut self, now: u64) {
        self.wet = now + RECAST_MS;
    }

    /// A fish of this rarity was landed, `by_hand` or by the pup alone.
    pub(super) fn landed(&mut self, rarity: u8, by_hand: bool, now: u64, rng: &mut Rng) {
        let prize = rarity > SEEN_FROM;
        self.wet = now + if prize { NEXT_PRIZE_MS.0 as u64 - SETTLED_MS } else { RECAST_MS };
        if by_hand {
            self.under = self.in_pool(now);
            if self.under {
                self.hurry(now, if prize { NEXT_PRIZE_MS } else { NEXT_MS }, rng);
            }
        }
    }
}

impl Game {
    /// A pup has landed a fish by hand under the whale, and the others there feel
    /// it. Those that fish alone have one such fish in every pass.
    pub(super) fn shoal(&mut self, by: u32, now: u64) {
        let Some(place) = self.players.get(&by).map(|s| s.place) else { return };
        for (_, s) in self.players.iter_mut().filter(|(id, s)| **id != by && s.place == place) {
            let Some(line) = s.line.as_mut().filter(|l| l.under && l.is_free()) else { continue };
            let alone = matches!(line.state, LineState::Waiting { idle: true, .. });
            if now >= line.wet + SETTLED_MS && !(alone && line.shared) {
                line.shared = alone;
                line.hurry(now, SHOAL_MS, &mut self.rng);
            }
        }
    }
}

#[cfg(test)]
mod ride;

#[cfg(test)]
mod tests {
    use super::super::tests::{Client, T0, game, join};
    use super::super::{AWAY_AFTER, By, TICK_MS};
    use super::*;
    use pup_shared::map::{Map, Tile};
    use pup_shared::proto::{ClientMsg, ServerMsg};
    use pup_shared::rules::{Catch, minute_of_day, time_mask};
    use pup_shared::{fish, rules};

    /// A water in which one can fish, far out.
    fn spot() -> (u16, u16) {
        let map = Map::lake();
        let (x, y) = whale::waters().into_iter().find(|&(x, y)| map.tile_at(x, y) == Tile::Deep).unwrap();
        (x as u16, y as u16)
    }

    /// When the pool comes to this water the next time after `from` and does not
    /// only touch it, and when it has passed.
    fn pass(from: u64) -> (u64, u64) {
        let (x, y) = spot();
        let over = |now: &u64| whale::over(*now, x as i32, y as i32);
        let ticks = |from: u64| (from..).step_by(TICK_MS as usize);
        let mut gone = from;
        loop {
            let comes = ticks(gone).skip_while(over).find(over).unwrap();
            gone = ticks(comes).find(|now| !over(now)).unwrap();
            if gone - comes > 10_000 {
                return (comes, gone);
            }
        }
    }

    /// A line in that water on which nothing would bite for a long time.
    fn wait(g: &mut Game, id: u32, idle: bool, now: u64) {
        let state = LineState::Waiting { until: now + 3_600_000, idle };
        let line = Line { missed: if idle { AWAY_AFTER } else { 0 }, ..Line::new(LAKE, spot(), fish::zone::DEEP, state, now) };
        g.players.get_mut(&id).unwrap().line = Some(line);
    }

    fn line<'a>(g: &'a Game, c: &Client) -> &'a Line {
        g.players[&c.id].line.as_ref().unwrap()
    }

    fn until(g: &Game, c: &Client) -> u64 {
        let LineState::Waiting { until, .. } = line(g, c).state else { panic!("it does not wait") };
        until
    }

    /// Ticks until something bites on this line, at most until `end`.
    fn bites(g: &mut Game, c: &Client, from: u64, end: u64) -> Option<u64> {
        (from..end).step_by(TICK_MS as usize).find(|now| {
            g.tick(*now);
            matches!(line(g, c).state, LineState::Bite { .. })
        })
    }

    fn land(g: &mut Game, c: &Client, now: u64) {
        g.end_bite(c.id, Some(By::Player { flawless: false }), now);
    }

    fn on_line(g: &Game, c: &Client) -> Catch {
        let LineState::Bite { catch, .. } = line(g, c).state else { panic!("nothing bites") };
        catch
    }

    #[test]
    fn the_pool_wakes_fish_and_they_bite_soon() {
        let mut g = game();
        let c = join(&mut g, "", "Rex", T0);
        let (mut asleep, mut all, mut now) = (0, 0, T0);
        for _ in 0..60 {
            let (comes, gone) = pass(now);
            wait(&mut g, c.id, false, comes - 5_000);
            let bite = bites(&mut g, &c, comes - 5_000, gone).expect("nothing bites");
            assert!((1_500..=3_600).contains(&(bite - comes)), "after {} ms", bite - comes);
            let real = time_mask(minute_of_day(bite));
            let catch = on_line(&g, &c);
            let times = fish::get(catch.species).unwrap().times;
            assert!(times & rules::awake(real, true) != 0);
            asleep += (times & real == 0) as u32;
            all += 1;
            // The fish has its moment before the next one bites.
            land(&mut g, &c, bite);
            let least = if catch.rarity() > SEEN_FROM { 5_000 } else { 3_000 };
            assert!((least..=5_500).contains(&(until(&g, &c) - bite)) || !whale::over(bite, spot().0 as i32, spot().1 as i32));
            now = gone;
        }
        println!("{asleep} of {all} should have been asleep");
        assert!(asleep * 2 > all);
    }

    #[test]
    fn a_pup_alone_has_one_fish_from_every_pass() {
        let mut g = game();
        let c = join(&mut g, "", "Rex", T0);
        let mut now = T0;
        for _ in 0..20 {
            let (comes, gone) = pass(now);
            wait(&mut g, c.id, true, comes - 1_000);
            let bite = bites(&mut g, &c, comes - 1_000, gone).unwrap();
            assert!(bite - comes <= 3_600);
            g.end_bite(c.id, Some(By::Pup), bite);
            assert!(until(&g, &c) >= bite + 45_000);
            assert_eq!(bites(&mut g, &c, bite, gone), None);
            now = gone;
        }
    }

    #[test]
    fn what_is_on_the_line_stays_when_the_pool_has_passed() {
        let mut g = game();
        let c = join(&mut g, "", "Rex", T0);
        let (comes, gone) = pass(T0);
        wait(&mut g, c.id, false, comes - 1_000);
        assert!(bites(&mut g, &c, comes - 1_000, gone).is_some());
        // A long fight.
        let LineState::Bite { until, .. } = &mut g.players.get_mut(&c.id).unwrap().line.as_mut().unwrap().state else { panic!() };
        *until = u64::MAX;
        g.tick(gone + 1_000);
        assert!(line(&g, &c).under);
        land(&mut g, &c, gone + 1_000);
        assert!(!line(&g, &c).under);
    }

    #[test]
    fn one_catch_sets_off_the_other_floats() {
        let mut g = game();
        let pups: Vec<_> = ["Rex", "Mochi", "Bonbon", "Biscuit", "Pixel"].map(|name| join(&mut g, "", name, T0)).into();
        let [rex, mochi, alone, late, far] = &pups[..] else { panic!() };
        let (comes, _) = pass(T0);
        // The quick bite of this pass is over for all of them.
        for c in &pups {
            wait(&mut g, c.id, c.id == alone.id, comes - 10_000);
            g.players.get_mut(&c.id).unwrap().line.as_mut().unwrap().under = true;
        }
        g.players.get_mut(&far.id).unwrap().line.as_mut().unwrap().at = (spot().0, spot().1 + 200);
        let now = comes + 200;
        g.tick(now);
        g.players.get_mut(&late.id).unwrap().line.as_mut().unwrap().wet = now - 1_000;
        let soon = |g: &Game, c: &Client| until(g, c) < now + 1_000;
        let lands = |g: &mut Game, c: &Client, by: By| {
            let catch = Catch { species: 0, size_mm: 90, shiny: false };
            let line = g.players.get_mut(&c.id).unwrap().line.as_mut().unwrap();
            line.state = LineState::Bite { seed: 1, catch, luck: 0, until: u64::MAX, idle: false };
            g.end_bite(c.id, Some(by), now);
        };
        lands(&mut g, rex, By::Pup);
        assert!(!soon(&g, mochi), "a pup alone sets off nobody");
        lands(&mut g, rex, By::Player { flawless: false });
        assert!((300..=800).contains(&(until(&g, mochi) - now)));
        assert!(soon(&g, alone) && !soon(&g, late) && !soon(&g, far) && !soon(&g, rex));
        // The pup alone has had its one.
        let line = g.players.get_mut(&alone.id).unwrap().line.as_mut().unwrap();
        line.state = LineState::Waiting { until: now + 60_000, idle: true };
        lands(&mut g, rex, By::Player { flawless: false });
        assert!(!soon(&g, alone));
    }

    #[test]
    fn a_line_after_a_lost_float_is_left_alone() {
        let mut g = game();
        let c = join(&mut g, "", "Rex", T0);
        let (comes, gone) = pass(T0);
        wait(&mut g, c.id, false, comes - 1_000);
        g.players.get_mut(&c.id).unwrap().line.as_mut().unwrap().stray = Some(99);
        assert_eq!(bites(&mut g, &c, comes - 1_000, gone), None);
        assert!(!line(&g, &c).under);
    }

    #[test]
    fn a_cast_into_the_pool_does_not_wait_long() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        let (x, y) = (spot().0, spot().1);
        let s = g.players.get_mut(&c.id).unwrap();
        (s.motion.x, s.motion.y) = (x, y + 60);
        let (comes, gone) = pass(T0);
        for now in (comes + 100..gone).step_by(3_000) {
            g.pull_in(c.id);
            g.handle(c.id, ClientMsg::Cast { x, y }, now);
            assert!((3_000..=4_500).contains(&(until(&g, &c) - now)));
        }
        assert!(c.read().contains(&ServerMsg::Bobber { id: c.id, at: Some((x, y)) }));
        // Casting again and again does not make it shorter.
        let first = until(&g, &c);
        for n in 0..100 {
            g.handle(c.id, ClientMsg::Cast { x, y }, comes + 100 + n);
        }
        assert_eq!(until(&g, &c), first);
    }

    #[test]
    fn what_was_lost_is_seen_before_the_next_bite() {
        let mut g = game();
        let (c, mochi) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Mochi", T0));
        let (comes, _) = pass(T0);
        for id in [c.id, mochi.id] {
            wait(&mut g, id, false, comes - 20_000);
        }
        // The pool comes while the pup fights.
        let catch = Catch { species: 0, size_mm: 90, shiny: false };
        let state = LineState::Bite { seed: 1, catch, luck: 0, until: u64::MAX, idle: false };
        g.players.get_mut(&c.id).unwrap().line.as_mut().unwrap().state = state;
        let now = comes + 1_000;
        g.tick(now);
        g.end_bite(c.id, None, now);
        g.tick(now + TICK_MS);
        g.shoal(mochi.id, now + TICK_MS);
        assert!(until(&g, &c) >= now + RECAST_MS + COMES_MS.0 as u64);
    }
}
