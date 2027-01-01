//! Leashes and cages: who holds whom, and pulling along whoever is on a leash.

use super::{Game, LineState};
use pup_shared::hold::{self, GIVE, PAWS};
use pup_shared::proto::{Dir, Motion, Pose, ServerMsg};
use pup_shared::sleeper;
use pup_shared::together::{CAGE, LEASH};

/// Steps a pup made before it felt the pull still arrive for this long.
const LATE_MS: u64 = 200;
/// Looking for a way around something takes time that everybody waits for, so
/// there are only a few searches in one tick, and
const SEARCHES: u32 = 4;
/// where there was no way, nobody looks again before this has passed.
const NO_WAY_MS: u64 = 500;

pub(super) struct Hold {
    pub by: u32,
    pub kind: u8,
    /// When it was pulled last, while it is still on the move from that.
    pulled: Option<u64>,
    /// When a way around something was searched last, and when it may be next.
    pub searched: u64,
    search_at: u64,
}

impl Game {
    pub(super) fn caged(&self, id: u32) -> bool {
        self.holds.get(&id).is_some_and(|h| h.kind == CAGE)
    }

    /// The one at the other end of the leash.
    fn leashed_to(&self, id: u32) -> Option<(i32, i32)> {
        let hold = self.holds.get(&id).filter(|h| h.kind == LEASH)?;
        self.spot_of(hold.by)
    }

    /// Whether the leash of a pup, if there is one, is long enough for this step.
    pub(super) fn leash_lets(&self, id: u32, from: (i32, i32), to: (i32, i32)) -> bool {
        self.leashed_to(id).is_none_or(|holder| {
            let at = self.players.get(&id).and_then(|s| sleeper::on(self.places.map(s.place)));
            hold::lets(holder, from, to, sleeper::leash(at, holder, from) + GIVE)
        })
    }

    /// Whether a step was made before the pup felt that it was pulled.
    pub(super) fn just_pulled(&self, id: u32, now: u64) -> bool {
        self.holds.get(&id).and_then(|h| h.pulled).is_some_and(|at| now < at + LATE_MS)
    }

    /// Why `by` cannot hold this pup.
    pub(super) fn cannot_hold(&self, by: u32, id: u32, kind: u8) -> Option<&'static str> {
        if self.holds.get(&id).is_some_and(|h| h.by == by && h.kind == kind) {
            return Some(if kind == CAGE { "They are in your cage already." } else { "They are on your leash already." });
        }
        // Not in a circle.
        let mut above = self.holds.get(&by).map(|h| h.by);
        while let Some(next) = above {
            if next == id {
                return Some("Not while they hold you!");
            }
            above = self.holds.get(&next).map(|h| h.by);
        }
        let held = self.holds.iter().filter(|(held, h)| h.by == by && **held != id).count();
        (held >= PAWS).then_some("You have no paw left to hold anybody else.")
    }

    pub(super) fn begin_hold(&mut self, id: u32, by: u32, kind: u8) {
        // Nobody is held over water.
        self.ashore(id);
        self.ashore(by);
        self.end_hold(id, false);
        self.holds.insert(id, Hold { by, kind, pulled: None, searched: 0, search_at: 0 });
        self.tell_around(id, &ServerMsg::Held { id, by, kind, new: true });
    }

    /// The one who holds a pup lets it go, or the pup frees itself.
    pub(super) fn on_free(&mut self, id: u32, held: u32) {
        if id == held || self.holds.get(&held).is_some_and(|h| h.by == id) {
            self.end_hold(held, id == held);
        }
    }

    fn end_hold(&mut self, id: u32, slipped: bool) {
        if let Some(place) = self.players.get(&id).map(|s| s.place) {
            self.end_hold_in(place, id, slipped);
        }
    }

    fn end_hold_in(&mut self, place: u32, id: u32, slipped: bool) {
        let Some(hold) = self.holds.remove(&id) else { return };
        if hold.pulled.is_some() {
            self.come_to_rest(id);
        }
        self.tell(place, &ServerMsg::Freed { id, slipped });
    }

    /// Somebody leaves a place, alone and without anything in the paws.
    pub(super) fn forget_holds(&mut self, id: u32, place: u32) {
        let over: Vec<_> = self.holds.iter().filter(|(held, h)| **held == id || h.by == id).map(|(held, _)| *held).collect();
        over.into_iter().for_each(|held| self.end_hold_in(place, held, false));
    }

    /// For players who come later.
    pub(super) fn holds_in(&self, place: u32) -> Vec<ServerMsg> {
        let here = |id: &u32| self.players.get(id).is_some_and(|s| s.place == place);
        self.holds.iter().filter(|(id, _)| here(id)).map(|(id, h)| ServerMsg::Held { id: *id, by: h.by, kind: h.kind, new: false }).collect()
    }

    fn come_to_rest(&mut self, id: u32) {
        let Some(s) = self.players.get_mut(&id) else { return };
        s.motion.pose = Pose::Stand;
        s.moved = true;
        let motion = s.motion;
        self.send(id, &ServerMsg::Pulled(motion));
    }

    pub(super) fn tick_holds(&mut self, now: u64) {
        let leashed = self.holds.iter().filter(|(_, h)| h.kind == LEASH);
        let mut leashed: Vec<_> = leashed.map(|(id, h)| (h.searched, *id, h.by, now >= h.search_at)).collect();
        // Whoever has waited longest is first.
        leashed.sort();
        let mut searches = SEARCHES;
        for (_, id, by, may_search) in leashed {
            let (Some(from), Some(holder)) = (self.spot_of(id), self.spot_of(by)) else { continue };
            let Some(place) = self.players.get(&id).map(|s| s.place) else { continue };
            let map = self.places.map(place);
            let mut searched = false;
            let next = hold::pull(from, holder, sleeper::leash(sleeper::on(map), holder, from), |x, y| map.walkable(x, y), || {
                searched = may_search && searches > 0;
                searched
            });
            let Some(hold) = self.holds.get_mut(&id) else { continue };
            if searched {
                searches -= 1;
                hold.searched = now;
                hold.search_at = if next.is_none() { now + NO_WAY_MS } else { now };
            }
            let Some(to) = next else {
                if hold.pulled.take().is_some() {
                    self.come_to_rest(id);
                }
                continue;
            };
            hold.pulled = Some(now);
            let Some(s) = self.players.get_mut(&id) else { continue };
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let dir = match (dx.abs() > dy.abs(), dx > 0, dy > 0) {
                (true, true, _) => Dir::Right,
                (true, false, _) => Dir::Left,
                (_, _, true) => Dir::Down,
                _ => Dir::Up,
            };
            s.motion = Motion { x: to.0 as u16, y: to.1 as u16, dir, pose: Pose::Walk };
            s.moved = true;
            let motion = s.motion;
            // The pup has to know why its line comes in.
            self.send(id, &ServerMsg::Pulled(motion));
            let line = self.players.get(&id).and_then(|s| s.line.as_ref());
            let reeling = line.is_some_and(|l| matches!(l.state, LineState::Reeling { .. }));
            if line.is_some() {
                self.led_away(id, true);
            }
            self.lose_line(id);
            if reeling {
                self.spoiled(id, by, now);
            }
            self.walked(id, motion);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Client, T0, game, join};
    use super::super::TICK_MS;
    use super::*;
    use pup_shared::hold::LONG;
    use pup_shared::proto::ClientMsg;
    use pup_shared::together::KISS;

    fn put(g: &mut Game, id: u32, dx: i32, dy: i32) {
        let (x, y) = g.places.lake.spawn;
        g.players.get_mut(&id).unwrap().motion = Motion { x: (x + dx) as u16, y: (y + dy) as u16, ..Motion::default() };
    }

    /// Biscuit holds Mochi.
    fn held(kind: u8) -> (Game, Client, Client) {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        put(&mut g, a.id, 30, 0);
        put(&mut g, b.id, 0, 0);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: kind }, T0);
        assert!(g.holds.is_empty(), "nobody is held before they agree");
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: kind, yes: true }, T0);
        let news = ServerMsg::Held { id: b.id, by: a.id, kind, new: true };
        assert!(a.read().contains(&news) && b.read().contains(&news));
        (g, a, b)
    }

    fn gap(g: &Game, a: u32, b: u32) -> f32 {
        let (a, b) = (g.spot_of(a).unwrap(), g.spot_of(b).unwrap());
        ((a.0 - b.0) as f32).hypot((a.1 - b.1) as f32)
    }

    #[test]
    fn no_means_no() {
        let mut g = game();
        let (a, b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: CAGE }, T0);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: CAGE, yes: false }, T0);
        assert!(g.holds.is_empty());
        // Nobody can say yes for somebody else, or without a question.
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: LEASH }, T0 + 60_000);
        g.handle(a.id, ClientMsg::Answer { from: a.id, deed: LEASH, yes: true }, T0 + 60_000);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: CAGE, yes: true }, T0 + 60_000);
        assert!(g.holds.is_empty());
    }

    #[test]
    fn a_leashed_pup_comes_along() {
        let (mut g, a, mut b) = held(LEASH);
        let mut now = T0;
        // Biscuit walks away along the path.
        put(&mut g, a.id, 0, 20);
        for n in 1..=25 {
            now += TICK_MS;
            let from = g.players[&a.id].motion;
            let to = Motion { y: from.y + 7, pose: Pose::Walk, dir: Dir::Down, ..from };
            assert!(g.places.lake.walkable(to.x as i32, to.y as i32), "step {n} is blocked");
            g.handle(a.id, ClientMsg::Move(to), now);
            g.tick(now);
            assert!(gap(&g, a.id, b.id) <= LONG as f32 + 2.0, "{} after {n}", gap(&g, a.id, b.id));
        }
        let there = g.players[&b.id].motion;
        assert_eq!(there.pose, Pose::Walk);
        assert!(b.read().contains(&ServerMsg::Pulled(there)));
        g.tick(now + TICK_MS);
        assert_eq!(b.read().last_chunk(), Some(&[ServerMsg::Pulled(Motion { pose: Pose::Stand, ..there }), ServerMsg::Moved(vec![(b.id, Motion { pose: Pose::Stand, ..there })])]));
    }

    #[test]
    fn nobody_runs_off_with_the_leash() {
        let (mut g, a, mut b) = held(LEASH);
        b.read();
        for n in 1..=30 {
            let from = g.players[&b.id].motion;
            g.handle(b.id, ClientMsg::Move(Motion { x: from.x - 7, pose: Pose::Walk, ..from }), T0 + n * TICK_MS);
        }
        assert!(gap(&g, a.id, b.id) <= (LONG + GIVE) as f32 + 1.0);
        let at = g.players[&b.id].motion;
        assert!(b.read().contains(&ServerMsg::Pulled(at)), "the pup was not told");
        // Free again, it can.
        g.handle(b.id, ClientMsg::Free(b.id), T0 + 10_000);
        assert_eq!(b.read().last(), Some(&ServerMsg::Freed { id: b.id, slipped: true }));
        g.handle(b.id, ClientMsg::Move(Motion { x: at.x - 30, ..at }), T0 + 11_000);
        assert_eq!(g.players[&b.id].motion.x, at.x - 30);
    }

    #[test]
    fn a_caged_pup_stays_where_it_is() {
        let (mut g, a, mut b) = held(CAGE);
        let at = g.players[&b.id].motion;
        g.handle(b.id, ClientMsg::Move(Motion { x: at.x + 5, ..at }), T0 + 100);
        assert_eq!(g.players[&b.id].motion, at);
        assert_eq!(b.read().last(), Some(&ServerMsg::MoveBack(at)));
        // It can sit down and look around, and does not follow anybody.
        g.handle(b.id, ClientMsg::Move(Motion { pose: Pose::Sit, dir: Dir::Left, ..at }), T0 + 200);
        assert_eq!(g.players[&b.id].motion.pose, Pose::Sit);
        put(&mut g, a.id, 0, 150);
        g.tick(T0 + 300);
        assert_eq!((g.players[&b.id].motion.x, g.players[&b.id].motion.y), (at.x, at.y));
        // Out of the cage it cannot go and hug anybody far away.
        g.handle(b.id, ClientMsg::Free(a.id), T0 + 400);
        assert_eq!(g.holds.len(), 1);
        g.handle(a.id, ClientMsg::Free(b.id), T0 + 500);
        assert!(g.holds.is_empty());
        assert_eq!(b.read().last(), Some(&ServerMsg::Freed { id: b.id, slipped: false }));
    }

    #[test]
    fn a_caged_pup_kisses_only_whom_it_can_reach() {
        let (mut g, a, mut b) = held(CAGE);
        let at = g.players[&b.id].motion;
        put(&mut g, a.id, 50, 0);
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: KISS }, T0 + 1000);
        assert!(g.offers.is_empty(), "it cannot walk over there");
        assert!(matches!(b.read().last(), Some(ServerMsg::Notice(_))));
        put(&mut g, a.id, 30, 0);
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: KISS }, T0 + 2000);
        g.handle(a.id, ClientMsg::Answer { from: b.id, deed: KISS, yes: true }, T0 + 2000);
        assert!(b.read().iter().any(|m| matches!(m, ServerMsg::Together { .. })));
        assert_eq!((g.players[&b.id].motion.x, g.players[&b.id].motion.y), (at.x, at.y));
    }

    #[test]
    fn only_these_two_can_end_it() {
        let (mut g, _a, b) = held(LEASH);
        let c = join(&mut g, "", "Rex", T0);
        g.handle(c.id, ClientMsg::Free(b.id), T0);
        assert!(g.holds.contains_key(&b.id));
    }

    #[test]
    fn nobody_holds_in_a_circle() {
        let (mut g, a, mut b) = held(LEASH);
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: CAGE }, T0 + 1000);
        assert!(g.offers.is_empty());
        assert!(matches!(b.read().last(), Some(ServerMsg::Notice(_))));
        // Also not through a third one.
        let c = join(&mut g, "", "Rex", T0);
        put(&mut g, c.id, 0, 10);
        g.handle(b.id, ClientMsg::Offer { to: c.id, deed: LEASH }, T0 + 2000);
        g.handle(c.id, ClientMsg::Answer { from: b.id, deed: LEASH, yes: true }, T0 + 2000);
        assert_eq!(g.holds.len(), 2);
        assert!(g.cannot_hold(c.id, a.id, LEASH).is_some());
        // The cage instead of the leash.
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: CAGE }, T0 + 3000);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: CAGE, yes: true }, T0 + 3000);
        assert!(g.caged(b.id));
        assert_eq!(g.holds.len(), 2);
    }

    #[test]
    fn it_ends_when_one_of_them_leaves_and_others_are_told() {
        for first in [true, false] {
            let (mut g, a, b) = held(CAGE);
            let mut c = join(&mut g, "", "Rex", T0);
            assert!(c.read().contains(&ServerMsg::Held { id: b.id, by: a.id, kind: CAGE, new: false }));
            g.leave(if first { a.id } else { b.id }, T0 + 1000);
            assert!(g.holds.is_empty());
            assert!(c.read().contains(&ServerMsg::Freed { id: b.id, slipped: false }));
        }
    }

    #[test]
    fn a_leash_pulls_away_from_the_water() {
        let (mut g, a, mut b) = held(LEASH);
        let at = g.players[&b.id].motion;
        g.players.get_mut(&b.id).unwrap().line = Some(super::super::Line::new(
            super::super::LAKE,
            (at.x, at.y),
            0,
            LineState::Waiting { until: u64::MAX, idle: false },
            T0,
        ));
        put(&mut g, a.id, 30, 45);
        b.read();
        g.tick(T0 + 100);
        assert!(g.players[&b.id].line.is_some(), "a slack leash does not matter");
        put(&mut g, a.id, 30, 70);
        g.tick(T0 + 200);
        assert!(g.players[&b.id].line.is_none());
        let news = b.read();
        let pulled = news.iter().position(|m| matches!(m, ServerMsg::Pulled(_)));
        let line = news.iter().position(|m| matches!(m, ServerMsg::Bobber { at: None, .. }));
        assert!(pulled.unwrap() < line.unwrap(), "{news:?}");
    }
}
