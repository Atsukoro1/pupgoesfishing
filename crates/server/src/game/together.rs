//! High fives, kisses and the like: one pup asks, the other one answers.

use super::{Game, LineState};
use pup_shared::hold::is_hold;
use pup_shared::byname::TOGETHER;
use pup_shared::proto::{Dir, Motion, Pose, ServerMsg};
use pup_shared::toys::State;
use pup_shared::together::{ASKERS, CAGE, CHANGE_MS, DANCE, OFFER_MS, LISTEN, PAUSE_MS, RIDE, in_reach, spot_beside};

pub(super) struct Offer {
    pub to: u32,
    pub deed: u8,
    until: u64,
}

impl Game {
    pub(super) fn spot_of(&self, id: u32) -> Option<(i32, i32)> {
        self.players.get(&id).map(|s| (s.motion.x as i32, s.motion.y as i32))
    }

    fn together_in(&self, a: u32, b: u32) -> Option<u32> {
        let place = |id| self.players.get(&id).map(|s| s.place);
        place(a).filter(|_| place(a) == place(b))
    }

    /// Pauses last, even if somebody leaves the lake and comes back.
    fn accounts(&self, a: u32, b: u32) -> (i64, i64) {
        let account = |id| self.players.get(&id).map_or(0, |s| s.account);
        (account(a), account(b))
    }

    pub(super) fn on_offer(&mut self, id: u32, to: u32, deed: u8, now: u64) {
        let (Some(mine), Some(theirs)) = (self.spot_of(id), self.spot_of(to)) else { return };
        if id == to {
            return;
        }
        // Both want the same. For a leash that is not the same at all.
        if !is_hold(deed) && self.offers.get(&to).is_some_and(|o| o.to == id && o.deed == deed) {
            return self.on_answer(id, to, deed, true, now);
        }
        if self.together_in(id, to).is_none() || !in_reach(mine, theirs) {
            return self.notice(id, "They are too far away for that.");
        }
        let paused = self.pauses.get(&self.accounts(id, to)).is_some_and(|until| now < *until);
        let just_asked = self.offers.get(&id).is_some_and(|o| o.to == to && now + OFFER_MS < o.until + CHANGE_MS);
        if paused || just_asked {
            return self.notice(id, "Give them a moment.");
        }
        if self.offers.iter().filter(|(from, o)| **from != id && o.to == to).count() >= ASKERS {
            return self.notice(id, "Everybody wants something from them right now.");
        }
        if let Some(why) = self.cannot(id, to, deed) {
            return self.notice(id, why);
        }
        self.end_offer(id);
        self.offers.insert(id, Offer { to, deed, until: now + OFFER_MS });
        for reader in [id, to] {
            self.send(reader, &ServerMsg::Offer { from: id, to, deed });
        }
    }

    /// What is in the way of a deed, besides the will of the other pup.
    fn cannot(&self, id: u32, to: u32, deed: u8) -> Option<&'static str> {
        let (from, other) = (self.spot_of(id)?, self.spot_of(to)?);
        if deed == LISTEN {
            return match self.listens_to(id) {
                0 => Some("You need a jukebox for that, or the headphones of somebody else."),
                room if room == self.listens_to(to) => Some("They hear it already."),
                _ => None,
            };
        }
        // Nobody else than the asker walks over, and out of a cage nobody can.
        if self.caged(id) && spot_beside(from, other, true, |_, _| true) != Some(from) {
            return Some("You cannot get that close from inside the cage.");
        }
        if let Some(why) = self.cannot_in_boat(id, to, deed == RIDE, is_hold(deed)) {
            return Some(why);
        }
        is_hold(deed).then(|| self.cannot_hold(id, to, deed)).flatten()
    }

    pub(super) fn on_answer(&mut self, id: u32, from: u32, deed: u8, yes: bool, now: u64) {
        // The question may have changed on the way.
        if !self.offers.get(&from).is_some_and(|o| o.to == id && o.deed == deed) {
            return;
        }
        if !yes {
            self.end_offer(from);
            self.pauses.insert(self.accounts(from, id), now + PAUSE_MS);
            return self.notice(from, "Maybe another time.");
        }
        let (Some(asker), Some(other)) = (self.spot_of(from), self.spot_of(id)) else { return };
        let Some(place) = self.together_in(from, id) else { return };
        // That is done in passing, even with a fish on the line.
        if deed == LISTEN {
            self.end_offer(from);
            if let Some(why) = self.cannot(from, id, deed) {
                return self.notice(from, why);
            }
            self.share_headphones(from, id);
            return [from, id].into_iter().for_each(|pup| self.count(pup, TOGETHER, None, now));
        }
        let reeling = |id: u32| {
            let line = self.players.get(&id).and_then(|s| s.line.as_ref());
            line.is_some_and(|l| matches!(l.state, LineState::Reeling { .. }))
        };
        // The question stands until the fish is out.
        if reeling(id) {
            return self.notice(id, "Not with a fish on the line!");
        }
        if reeling(from) {
            return self.notice(id, "They have a fish on the line. Try again in a moment.");
        }
        if self.players.get(&from).is_some_and(|s| s.motion.pose == Pose::Walk) {
            return self.notice(id, "They are on the move. Try again in a moment.");
        }
        self.end_offer(from);
        if !in_reach(asker, other) {
            return self.notice(id, "They have walked away.");
        }
        if let Some(why) = self.cannot(from, id, deed) {
            return self.notice(from, why);
        }
        if deed == RIDE {
            return self.come_along(from, id);
        }
        // Nobody gets up from a board: they meet over it.
        let seated = self.toys.values().any(|o| matches!(&o.toy.state, State::Table(t) if t.seat_of(from).is_some()));
        let seated = seated || self.caged(from) || self.boat_of(from).is_some();
        let cage = deed == CAGE || self.caged(id);
        let free = |x, y| self.places.map(place).walkable(x, y) && self.leash_lets(from, asker, (x, y));
        let spot = if seated { Some(asker) } else { spot_beside(asker, other, cage, free) };
        let Some(spot) = spot else {
            [id, from].into_iter().for_each(|reader| self.notice(reader, "There is no room for two here."));
            return;
        };
        if spot != asker {
            let Some(s) = self.players.get_mut(&from) else { return };
            let dir = if spot.0 < other.0 { Dir::Right } else { Dir::Left };
            s.motion = Motion { x: spot.0 as u16, y: spot.1 as u16, dir, pose: Pose::Stand };
            let motion = s.motion;
            s.stood = (motion.x, motion.y);
            // A few steps to the side do not end the fishing.
            let line = s.line.as_ref().map(|l| (l.at.0 as i32, l.at.1 as i32));
            if line.is_some_and(|at| self.places.map(place).cast_zone(spot, at).is_none()) {
                self.pull_in(from);
            }
            self.walked(from, motion);
        }
        let Some(at) = self.players.get(&from).map(|s| s.motion) else { return };
        self.tell(place, &ServerMsg::Together { a: from, b: id, deed, at });
        [from, id].into_iter().for_each(|pup| self.count(pup, TOGETHER, None, now));
        if is_hold(deed) {
            self.begin_hold(id, from, deed);
        } else if deed == DANCE {
            self.danced(from, id, place, now);
        }
    }

    fn end_offer(&mut self, from: u32) {
        if let Some(o) = self.offers.remove(&from) {
            for reader in [from, o.to] {
                self.send(reader, &ServerMsg::OfferOver { from, to: o.to });
            }
        }
    }

    pub(super) fn tick_offers(&mut self, now: u64) {
        let late: Vec<_> = self.offers.iter().filter(|(_, o)| now >= o.until).map(|(id, o)| (*id, o.to)).collect();
        for (from, to) in late {
            self.end_offer(from);
            self.pauses.insert(self.accounts(from, to), now + PAUSE_MS);
        }
        self.pauses.retain(|_, until| now < *until);
    }

    /// Somebody goes away.
    pub(super) fn forget_offers(&mut self, id: u32) {
        let open: Vec<_> = self.offers.iter().filter(|(from, o)| **from == id || o.to == id).map(|(from, _)| *from).collect();
        open.into_iter().for_each(|from| self.end_offer(from));
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Client, T0, game, join};
    use super::*;
    use pup_shared::proto::ClientMsg;
    use pup_shared::together::{HIGH_FIVE, KISS};

    /// Two pups with some distance between them.
    fn two(dx: u16) -> (Game, Client, Client) {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let (x, y) = (g.places.lake.spawn.0 as u16, g.places.lake.spawn.1 as u16);
        g.players.get_mut(&a.id).unwrap().motion = Motion { x: x + dx, y, ..Motion::default() };
        g.players.get_mut(&b.id).unwrap().motion = Motion { x, y, ..Motion::default() };
        a.read();
        b.read();
        (g, a, b)
    }

    fn together(c: &mut Client) -> Option<(u32, u32, u8, Motion)> {
        c.read().into_iter().find_map(|m| match m {
            ServerMsg::Together { a, b, deed, at } => Some((a, b, deed, at)),
            _ => None,
        })
    }

    #[test]
    fn nothing_happens_before_the_other_pup_agrees() {
        let (mut g, mut a, mut b) = two(40);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: KISS }, T0);
        assert_eq!(b.read(), [ServerMsg::Offer { from: a.id, to: b.id, deed: KISS }]);
        // Nobody can answer their own question.
        g.handle(a.id, ClientMsg::Answer { from: a.id, deed: KISS, yes: true }, T0);
        assert_eq!(together(&mut a), None);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: KISS, yes: true }, T0 + 500);
        let (first, second, deed, at) = together(&mut a).expect("they did not kiss");
        assert_eq!((first, second, deed), (a.id, b.id, KISS));
        assert_eq!(together(&mut b).unwrap().3, at);
        // The one who asked came over, and the server knows.
        let there = g.players[&b.id].motion;
        assert_eq!((at.x - there.x, at.y, at.dir), (22, there.y, Dir::Left));
        assert_eq!(g.players[&a.id].motion, at);
        // Only once.
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: KISS, yes: true }, T0 + 600);
        assert_eq!(together(&mut b), None);
    }

    #[test]
    fn a_kiss_does_not_end_the_fishing() {
        let (mut g, a, b) = two(40);
        let from = g.spot_of(a.id).unwrap();
        let water = |g: &Game, from: (i32, i32)| {
            let around = (0..40).flat_map(|y| (0..40).map(move |x| (from.0 + (x - 20) * 5, from.1 + (y - 20) * 5)));
            around.min_by_key(|&p| if g.places.lake.cast_zone(from, p).is_some() { (p.0 - from.0).pow(2) + (p.1 - from.1).pow(2) } else { i32::MAX }).unwrap()
        };
        let at = water(&g, from);
        g.handle(a.id, ClientMsg::Cast { x: at.0 as u16, y: at.1 as u16 }, T0);
        assert!(g.players[&a.id].line.is_some());
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: KISS }, T0);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: KISS, yes: true }, T0 + 500);
        assert_ne!(g.spot_of(a.id).unwrap(), from, "the pup went over");
        assert!(g.players[&a.id].line.is_some(), "the line stayed out");
    }

    #[test]
    fn a_no_is_accepted_for_a_while() {
        let (mut g, mut a, mut b) = two(30);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: KISS }, T0);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: KISS, yes: false }, T0);
        assert!(a.read().contains(&ServerMsg::OfferOver { from: a.id, to: b.id }));
        b.read();
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: HIGH_FIVE }, T0 + 1000);
        assert_eq!(b.read(), []);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: HIGH_FIVE }, T0 + PAUSE_MS + 1);
        assert_eq!(b.read().len(), 1);
    }

    #[test]
    fn nobody_is_buried_in_questions() {
        let (mut g, a, mut b) = two(24);
        for n in 0..20 {
            g.handle(a.id, ClientMsg::Offer { to: b.id, deed: (n % 6) as u8 }, T0 + n * 100);
        }
        assert_eq!(b.read().len(), 1);
        // The answer to a question that has changed counts for nothing.
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: KISS }, T0 + 5000);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: HIGH_FIVE, yes: true }, T0 + 5010);
        assert_eq!(together(&mut b), None);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: KISS, yes: false }, T0 + 5020);
        // Coming back does not shorten the pause.
        g.leave(a.id, T0 + 5030);
        assert!(!g.pauses.is_empty());
        let more: Vec<_> = (0..5).map(|_| join(&mut g, "", "Biscuit", T0)).collect();
        b.read();
        for m in &more {
            g.players.get_mut(&m.id).unwrap().motion = g.players[&b.id].motion;
            g.handle(m.id, ClientMsg::Offer { to: b.id, deed: KISS }, T0 + 6000);
        }
        assert_eq!(b.read().len(), ASKERS);
    }

    #[test]
    fn asking_for_the_same_is_a_yes() {
        let (mut g, a, mut b) = two(24);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: HIGH_FIVE }, T0);
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: HIGH_FIVE }, T0 + 900);
        // They already stood side by side, so nobody moves.
        let (.., at) = together(&mut b).unwrap();
        assert_eq!(at.x, g.places.lake.spawn.0 as u16 + 24);
    }

    #[test]
    fn offers_end_by_themselves() {
        let (mut g, a, mut b) = two(24);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: HIGH_FIVE }, T0);
        g.tick(T0 + OFFER_MS);
        assert!(b.read().contains(&ServerMsg::OfferOver { from: a.id, to: b.id }));
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: HIGH_FIVE, yes: true }, T0 + OFFER_MS + 10);
        assert_eq!(together(&mut b), None);
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: HIGH_FIVE }, T0 + OFFER_MS + 20);
        b.read();
        g.leave(a.id, T0 + OFFER_MS + 30);
        assert!(b.read().contains(&ServerMsg::OfferOver { from: b.id, to: a.id }));
        assert!(g.offers.is_empty());
    }

    #[test]
    fn it_takes_two_who_are_close() {
        let (mut g, mut a, mut b) = two(100);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: HIGH_FIVE }, T0);
        g.handle(a.id, ClientMsg::Offer { to: a.id, deed: HIGH_FIVE }, T0);
        assert_eq!(b.read(), []);
        assert!(matches!(a.read()[..], [ServerMsg::Notice(_)]));
    }
}
