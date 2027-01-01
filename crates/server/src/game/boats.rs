//! Boats on the lake of the harbour: who sits in which, and that they stay on the
//! water. However a trip ends, everybody in the boat stands at the quay after it.

use super::{Game, LAKE, LONGEST_STEP, LineState, saved, travel::nearest};
use pup_shared::boat::{self, BOAT_SLOT, Boat, PRICE, ROWS_ON_MS};
use pup_shared::map::Map;
use pup_shared::proto::{Dir, Motion, Pose, ServerMsg};

/// Strokes that are further apart than this do not belong together.
const STROKES_MS: u64 = 600;
/// Two pups stand so far apart when they have got out.
const ASIDE: i32 = 18;

pub(super) struct Afloat {
    pub boat: Boat,
    moved: bool,
    /// Since when the pup rows although a line is out, and its last stroke.
    against: Option<(u64, u64)>,
}

/// Whether a boat can go straight from one place to another.
fn clear(map: &Map, from: (i32, i32), to: (i32, i32)) -> bool {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let steps = (dx.abs().max(dy.abs()) / 6).max(1);
    (1..=steps).all(|n| map.rowable(from.0 + dx * n / steps, from.1 + dy * n / steps))
}

impl Game {
    /// The boat where a pup sits.
    pub(super) fn boat_of(&self, id: u32) -> Option<Boat> {
        self.boats.values().map(|a| a.boat).find(|b| b.holds(id))
    }

    /// The boats that somebody sees who comes to the lake.
    pub(super) fn boats_message(&self) -> Option<ServerMsg> {
        let mut all: Vec<_> = self.boats.values().map(|a| a.boat).collect();
        all.sort_by_key(|b| b.rower);
        (!all.is_empty()).then_some(ServerMsg::Boats(all))
    }

    fn reeling(&self, id: u32) -> bool {
        let line = self.players.get(&id).and_then(|s| s.line.as_ref());
        line.is_some_and(|l| matches!(l.state, LineState::Reeling { .. }))
    }

    /// Where they sit follows from the boat.
    fn sit_down(&mut self, boat: Boat) {
        for id in [Some(boat.rower), boat.guest].into_iter().flatten() {
            let (x, y) = boat.spot(id);
            if let Some(s) = self.players.get_mut(&id) {
                let turned = s.line.is_some();
                let dir = if turned { s.motion.dir } else { boat::looks(boat.heading) };
                s.motion = Motion { x: x as u16, y: y as u16, dir, pose: Pose::Sit };
            }
        }
    }

    /// Nobody takes anything into a boat that is fastened to somebody on land.
    fn get_ready(&mut self, id: u32) {
        self.lose_line(id);
        self.forget_offers(id);
        self.forget_holds(id, LAKE);
        self.rise(id);
    }

    fn show_boat(&mut self, rower: u32) {
        let Some(Afloat { boat, moved, .. }) = self.boats.get_mut(&rower) else { return };
        *moved = false;
        let boat = *boat;
        self.sit_down(boat);
        self.tell(LAKE, &ServerMsg::Boats(vec![boat]));
    }

    pub(super) fn on_rent(&mut self, id: u32) {
        let Some(s) = self.players.get(&id).filter(|s| s.place == LAKE) else { return };
        if self.boat_of(id).is_some() {
            return;
        }
        let Some(n) = boat::at_mooring((s.motion.x as i32, s.motion.y as i32)) else {
            return self.notice(id, "Go a little closer to the boats first.");
        };
        if self.caged(id) {
            return self.notice(id, "Not with a cage around you.");
        }
        if self.reeling(id) {
            return self.notice(id, "Not with a fish on the line!");
        }
        let Some(s) = self.players.get_mut(&id) else { return };
        let price = if s.owned.contains(&(BOAT_SLOT, 0)) { PRICE } else { 0 };
        if s.coins < price {
            return self.notice(id, "A trip is 15 coins. A few fish from the quay, and you have them.");
        }
        s.coins -= price;
        let (first, coins, account) = (s.owned.insert((BOAT_SLOT, 0)), s.coins, s.account);
        saved("a trip", self.db.save_purchase(account, BOAT_SLOT, 0, coins));
        if first {
            self.send(id, &ServerMsg::Owned { slot: BOAT_SLOT, row: 0 });
        }
        self.send(id, &ServerMsg::Coins(coins));
        self.get_ready(id);
        let m = boat::mooring(n);
        let heading = boat::heading((m.boat.0 - m.stand.0) as f32, 0.0);
        let boat = Boat { rower: id, guest: None, x: m.boat.0 as u16, y: m.boat.1 as u16, heading, rows: false };
        self.boats.insert(id, Afloat { boat, moved: false, against: None });
        self.show_boat(id);
    }

    pub(super) fn on_row(&mut self, id: u32, to: (u16, u16), heading: u8, rows: bool, now: u64) {
        // The trip may have ended while this was on its way.
        let Some(boat) = self.boats.get(&id).map(|a| a.boat) else { return };
        let (from, next) = (boat.middle(), (to.0 as i32, to.1 as i32));
        let moves = from != next;
        // The boat lies still while the guest has a line out. But nobody sits out
        // there for ever because the other one has fallen asleep over it.
        let guest = boat.guest.filter(|g| self.players.get(g).is_some_and(|s| s.line.is_some()));
        if let Some(guest) = guest {
            let Some(it) = self.boats.get_mut(&id) else { return };
            let since = it.against.filter(|a| now < a.1 + STROKES_MS).map_or(now, |a| a.0);
            it.against = rows.then_some((since, now));
            let long = rows && now >= since + ROWS_ON_MS;
            let bites = self.players.get(&guest).and_then(|s| s.line.as_ref());
            let bites = bites.is_some_and(|l| !matches!(l.state, LineState::Waiting { .. }));
            if long && !bites {
                self.pull_in(guest);
            } else if moves {
                return self.send(id, &ServerMsg::RowBack(boat));
            }
            if !moves {
                return;
            }
        }
        if moves {
            let far = ((next.0 - from.0) as f32).hypot((next.1 - from.1) as f32);
            let Some(s) = self.players.get_mut(&id) else { return };
            if far > LONGEST_STEP || !clear(&self.places.lake, from, next) || !s.steps.take(far, now) {
                return self.send(id, &ServerMsg::RowBack(boat));
            }
            self.pull_in(id);
            self.is_back(id, now);
        }
        let Some(it) = self.boats.get_mut(&id) else { return };
        let next = Boat { x: to.0, y: to.1, heading, rows, ..boat };
        it.against = None;
        if next != boat {
            it.boat = next;
            it.moved = true;
            self.sit_down(next);
        }
    }

    /// In a boat a pup only turns around; the boat takes it along.
    pub(super) fn turns(&mut self, id: u32, to: Motion) {
        if let Some(s) = self.players.get_mut(&id).filter(|s| s.motion.dir != to.dir) {
            s.motion.dir = to.dir;
            s.moved = true;
        }
    }

    /// The pup gets out at the nearest mooring. If it rowed, so does its guest,
    /// and the boat is back.
    pub(super) fn ashore(&mut self, id: u32) {
        let Some(boat) = self.boat_of(id) else { return };
        let out = if boat.rower == id {
            self.boats.remove(&id);
            vec![Some(id), boat.guest]
        } else {
            vec![Some(id)]
        };
        let m = boat::mooring(boat::homeward(boat.middle()));
        for pup in out.into_iter().flatten() {
            self.lose_line(pup);
            self.forget_offers(pup);
            let map = &self.places.lake;
            // The jetty has room on the side away from the boats.
            let side = if boat.guest == Some(pup) { ASIDE } else { 0 };
            let (x, y) = nearest(map, (m.stand.0 - side, m.stand.1)).unwrap_or(map.spawn);
            let Some(s) = self.players.get_mut(&pup) else { continue };
            s.motion = Motion { x: x as u16, y: y as u16, dir: Dir::Down, pose: Pose::Stand };
            s.moved = false;
            let at = s.motion;
            self.tell(LAKE, &ServerMsg::Ashore { id: pup, at });
        }
        // Whoever rows on sits in the middle again.
        if let Some(it) = self.boats.get_mut(&boat.rower) {
            it.boat.guest = None;
            self.show_boat(boat.rower);
        }
    }

    // --- along with another one --------------------------------------------------

    /// Who would come along with whom if the first one asks: the guest, and the
    /// one who rows.
    fn ride(&self, id: u32, other: u32) -> Result<(u32, u32), &'static str> {
        match (self.boat_of(id), self.boat_of(other)) {
            (Some(a), Some(b)) if a.rower == b.rower => Err("You sit in the same boat already."),
            (None, None) => Err("Neither of you has a boat."),
            (_, Some(b)) if b.rower == other && b.guest.is_none() => Ok((id, other)),
            (Some(a), None) if a.rower == id && a.guest.is_none() => Ok((other, id)),
            _ => Err("There is no seat left in that boat."),
        }
    }

    /// Why two pups cannot do this, if one of them sits in a boat.
    pub(super) fn cannot_in_boat(&self, id: u32, other: u32, rides: bool, holds: bool) -> Option<&'static str> {
        if rides {
            let guest = match self.ride(id, other) {
                Ok((guest, _)) => guest,
                Err(why) => return Some(why),
            };
            return self.caged(guest).then_some("Not with a cage around them.");
        }
        let (a, b) = (self.boat_of(id), self.boat_of(other));
        match (a, b) {
            (None, None) => None,
            _ if holds => Some("Not in a boat. It would tip over."),
            (Some(a), Some(b)) if a.rower == b.rower => None,
            _ => Some("You are not in the same boat."),
        }
    }

    /// Both have agreed that one comes along.
    pub(super) fn come_along(&mut self, id: u32, other: u32) {
        let Ok((guest, rower)) = self.ride(id, other) else { return };
        // Its own boat goes back by itself.
        self.ashore(guest);
        self.get_ready(guest);
        // Lines stay out: nothing moves but the boat under them.
        if let Some(it) = self.boats.get_mut(&rower) {
            it.boat.guest = Some(guest);
        }
        self.show_boat(rower);
    }

    pub(super) fn tick_boats(&mut self) {
        let moved = self.boats.values_mut().filter(|a| a.moved);
        let mut all: Vec<_> = moved
            .map(|a| {
                a.moved = false;
                a.boat
            })
            .collect();
        if all.is_empty() {
            return;
        }
        all.sort_by_key(|b| b.rower);
        self.tell(LAKE, &ServerMsg::Boats(all));
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Client, T0, code_of, game, join};
    use super::super::{Line, TICK_MS};
    use super::*;
    use pup_shared::proto::{ClientMsg, Goal};
    use pup_shared::reel::Reel;
    use pup_shared::rules::Catch;
    use pup_shared::together::{CAGE, KISS, LEASH, RIDE};
    use pup_shared::toys::{BALL, TOY_SLOT};

    fn stand(g: &mut Game, id: u32, (x, y): (i32, i32)) {
        g.players.get_mut(&id).unwrap().motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
    }

    fn spot(g: &Game, id: u32) -> (i32, i32) {
        g.spot_of(id).unwrap()
    }

    /// Two pups at the first mooring, and Biscuit is in a boat.
    fn afloat() -> (Game, Client, Client) {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let m = boat::mooring(0);
        stand(&mut g, a.id, m.stand);
        stand(&mut g, b.id, (m.stand.0 + 12, m.stand.1));
        g.handle(a.id, ClientMsg::Rent, T0);
        assert!(g.boat_of(a.id).is_some());
        a.read();
        b.read();
        (g, a, b)
    }

    fn together(g: &mut Game, a: &Client, b: &Client, now: u64) {
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: RIDE }, now);
        g.handle(a.id, ClientMsg::Answer { from: b.id, deed: RIDE, yes: true }, now);
        assert_eq!(g.boat_of(a.id).unwrap().guest, Some(b.id));
    }

    fn row(g: &mut Game, id: u32, (dx, dy): (i32, i32), now: u64) -> bool {
        let boat = g.boats[&id].boat;
        let (x, y) = ((boat.x as i32 + dx) as u16, (boat.y as i32 + dy) as u16);
        g.handle(id, ClientMsg::Row { x, y, heading: boat::heading(dx as f32, dy as f32), rows: true }, now);
        (g.boats[&id].boat.x, g.boats[&id].boat.y) == (x, y)
    }

    fn at_quay(g: &Game, id: u32) -> bool {
        let (x, y) = spot(g, id);
        g.boat_of(id).is_none() && g.places.lake.walkable(x, y) && boat::at_mooring((x, y)).is_some()
    }

    fn line(g: &mut Game, id: u32, state: LineState) {
        g.players.get_mut(&id).unwrap().line = Some(Line::new(LAKE, (700, 500), 1, state, T0));
    }

    fn waiting(now: u64) -> LineState {
        LineState::Waiting { until: now + 60_000, idle: false }
    }

    fn fight(now: u64) -> LineState {
        let catch = Catch { species: 5, size_mm: 300, shiny: false };
        LineState::Reeling { reel: Reel::new(1, 0), seed: 1, catch, luck: 0, swing_from: now }
    }

    #[test]
    fn the_first_trip_is_a_present_and_the_next_ones_are_not() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let code = code_of(&mut a);
        let m = boat::mooring(2);
        g.handle(a.id, ClientMsg::Rent, T0);
        assert!(g.boats.is_empty(), "the boats are far away");
        stand(&mut g, a.id, m.stand);
        g.handle(a.id, ClientMsg::Rent, T0);
        let news = a.read();
        assert!(news.contains(&ServerMsg::Owned { slot: BOAT_SLOT, row: 0 }) && news.contains(&ServerMsg::Coins(0)), "{news:?}");
        assert_eq!(g.boats[&a.id].boat.middle(), m.boat);
        // A second one at the same time makes no sense.
        g.handle(a.id, ClientMsg::Rent, T0);
        assert_eq!((g.boats.len(), a.read()), (1, vec![]));
        g.leave(a.id, T0);
        let mut a = join(&mut g, &code, "", T0);
        assert!(at_quay(&g, a.id) && g.boats.is_empty());
        g.handle(a.id, ClientMsg::Rent, T0);
        assert!(g.boats.is_empty(), "nobody rows on credit");
        g.players.get_mut(&a.id).unwrap().coins = 40;
        g.handle(a.id, ClientMsg::Rent, T0);
        assert!(a.read().contains(&ServerMsg::Coins(25)));
        g.leave(a.id, T0);
        assert_eq!(g.db.load(&code).unwrap().unwrap().coins, 25);
        // It is nothing that could be bought in a shop.
        let a = join(&mut g, "", "Ada", T0);
        g.handle(a.id, ClientMsg::Buy { slot: BOAT_SLOT, row: 0 }, T0);
        assert!(!g.players[&a.id].owned.contains(&(BOAT_SLOT, 0)));
    }

    #[test]
    fn there_is_a_boat_for_everybody() {
        let mut g = game();
        for n in 0..12 {
            let c = join(&mut g, "", "Pup", T0);
            stand(&mut g, c.id, boat::mooring(n % 4).stand);
            g.handle(c.id, ClientMsg::Rent, T0);
        }
        assert_eq!(g.boats.len(), 12);
        let mut late = join(&mut g, "", "Late", T0);
        let seen = late.read().into_iter().find_map(|m| if let ServerMsg::Boats(all) = m { Some(all.len()) } else { None });
        assert_eq!(seen, Some(12), "who comes later sees them too");
    }

    #[test]
    fn a_boat_stays_on_the_water_and_is_no_faster_than_that() {
        let (mut g, mut a, _) = afloat();
        let from = g.boats[&a.id].boat;
        assert!(row(&mut g, a.id, (0, 8), T0 + 100));
        assert_eq!(a.read(), []);
        g.tick(T0 + TICK_MS);
        assert!(a.read().iter().any(|m| matches!(m, ServerMsg::Boats(all) if all.len() == 1)));
        assert_eq!(spot(&g, a.id), g.boats[&a.id].boat.spot(a.id));
        // Onto the quay, over the sky, or across the lake in one stroke.
        for wrong in [(0, -60), (0, -20), (-400, 0), (0, 47), (3000, 3000)] {
            let before = g.boats[&a.id].boat;
            if row(&mut g, a.id, wrong, T0 + 200) {
                let (x, y) = g.boats[&a.id].boat.middle();
                assert!(g.places.lake.rowable(x, y));
                assert!(row(&mut g, a.id, (-wrong.0, -wrong.1), T0 + 200));
            } else {
                assert!(a.read().contains(&ServerMsg::RowBack(before)), "{wrong:?}");
            }
        }
        // To and fro as fast as it goes: in the end the strokes are used up.
        let quick = (0..2_000).take_while(|n| row(&mut g, a.id, (0, if n % 2 == 0 { 8 } else { -8 }), T0 + 1_000 + n / 30)).count();
        assert!((60..200).contains(&quick), "{quick} strokes at once");
        // No step takes a pup out of its boat.
        let to = Motion { x: from.x + 20, y: from.y, dir: Dir::Left, pose: Pose::Walk };
        g.handle(a.id, ClientMsg::Move(to), T0 + 9_000);
        assert_eq!(spot(&g, a.id), g.boats[&a.id].boat.spot(a.id));
        assert_eq!(g.players[&a.id].motion.pose, Pose::Sit);
        // And no other pup rows it.
        let b = join(&mut g, "", "Mochi", T0);
        g.handle(b.id, ClientMsg::Row { x: from.x, y: from.y, heading: 0, rows: true }, T0 + 9_000);
        assert_eq!(g.boats.len(), 1);
    }

    #[test]
    fn two_sit_in_one_boat() {
        let (mut g, mut a, mut b) = afloat();
        let coins = g.players[&b.id].coins;
        together(&mut g, &a, &b, T0);
        assert_eq!(g.players[&b.id].coins, coins, "the guest pays nothing");
        let boat = g.boats[&a.id].boat;
        assert!(a.read().contains(&ServerMsg::Boats(vec![boat])) && b.read().contains(&ServerMsg::Boats(vec![boat])));
        assert!(row(&mut g, a.id, (0, 8), T0 + 100));
        assert_eq!(spot(&g, b.id), g.boats[&a.id].boat.spot(b.id));
        // The guest does not row, and a third pup has no room.
        g.handle(b.id, ClientMsg::Row { x: boat.x, y: boat.y, heading: 0, rows: true }, T0 + 200);
        assert_eq!(g.boats[&a.id].boat.y, boat.y + 8);
        let mut c = join(&mut g, "", "Third", T0);
        stand(&mut g, c.id, boat::mooring(0).stand);
        c.read();
        g.handle(c.id, ClientMsg::Offer { to: a.id, deed: RIDE }, T0 + 200);
        assert_eq!(c.read(), [ServerMsg::Notice("There is no seat left in that boat.".into())]);
        // They kiss where they sit.
        g.handle(b.id, ClientMsg::Offer { to: a.id, deed: KISS }, T0 + 300);
        g.handle(a.id, ClientMsg::Answer { from: b.id, deed: KISS, yes: true }, T0 + 300);
        assert!(a.read().iter().any(|m| matches!(m, ServerMsg::Together { deed: KISS, .. })));
        assert_eq!(spot(&g, b.id), g.boats[&a.id].boat.spot(b.id));
        // The guest gets out alone.
        g.handle(b.id, ClientMsg::Ashore, T0 + 400);
        assert!(at_quay(&g, b.id));
        assert_eq!(g.boats[&a.id].boat.guest, None);
    }

    #[test]
    fn one_can_be_invited_and_change_boats() {
        let (mut g, a, mut b) = afloat();
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: RIDE }, T0);
        assert!(g.boats[&a.id].boat.guest.is_none(), "not before the other one agrees");
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: RIDE, yes: true }, T0);
        assert_eq!(g.boats[&a.id].boat.guest, Some(b.id));
        g.handle(b.id, ClientMsg::Ashore, T0 + 100);
        g.handle(b.id, ClientMsg::Rent, T0 + 200);
        assert_eq!(g.boats.len(), 2);
        b.read();
        // From boat to boat, and the empty one is back.
        together(&mut g, &a, &b, T0 + 300);
        assert_eq!(g.boats.len(), 1);
        let news = b.read();
        assert!(news.iter().any(|m| matches!(m, ServerMsg::Ashore { id, .. } if *id == b.id)), "{news:?}");
    }

    #[test]
    fn from_land_nothing_reaches_into_a_boat() {
        let (mut g, mut a, mut b) = afloat();
        for (deed, why) in [(KISS, "You are not in the same boat."), (LEASH, "Not in a boat. It would tip over.")] {
            for (from, to) in [(a.id, b.id), (b.id, a.id)] {
                g.handle(from, ClientMsg::Offer { to, deed }, T0);
                let heard = if from == a.id { a.read() } else { b.read() };
                assert_eq!(heard, [ServerMsg::Notice(why.into())]);
            }
        }
        together(&mut g, &a, &b, T0 + 9_000);
        for deed in [LEASH, CAGE] {
            g.handle(a.id, ClientMsg::Offer { to: b.id, deed }, T0 + 9_000);
        }
        assert!(g.offers.is_empty() && g.holds.is_empty());
        g.players.get_mut(&a.id).unwrap().owned.insert((TOY_SLOT, BALL));
        g.handle(a.id, ClientMsg::PutToy(BALL), T0 + 9_500);
        assert!(g.toys.is_empty());
    }

    #[test]
    fn whoever_is_held_is_free_in_a_boat_and_nobody_rents_in_a_cage() {
        let mut g = game();
        let (a, b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let m = boat::mooring(0);
        stand(&mut g, a.id, m.stand);
        stand(&mut g, b.id, (m.stand.0 + 22, m.stand.1));
        g.begin_hold(b.id, a.id, CAGE);
        g.handle(b.id, ClientMsg::Rent, T0);
        assert!(g.boats.is_empty());
        g.begin_hold(b.id, a.id, LEASH);
        g.handle(a.id, ClientMsg::Rent, T0);
        assert!(g.holds.is_empty() && g.boats.len() == 1);
        (1..20).for_each(|n| g.tick(T0 + n * TICK_MS));
        assert_eq!(spot(&g, b.id), (m.stand.0 + 22, m.stand.1));
    }

    #[test]
    fn a_line_holds_the_boat_but_not_for_ever() {
        let (mut g, mut a, b) = afloat();
        together(&mut g, &a, &b, T0);
        // The own line comes in, as it does when a pup walks.
        line(&mut g, a.id, waiting(T0));
        assert!(row(&mut g, a.id, (0, 4), T0 + 100));
        assert!(g.players[&a.id].line.is_none());
        line(&mut g, b.id, waiting(T0));
        a.read();
        assert!(!row(&mut g, a.id, (0, 4), T0 + 200));
        assert!(matches!(a.read()[..], [ServerMsg::RowBack(_)]));
        let here = g.boats[&a.id].boat;
        let stroke = |g: &mut Game, now: u64| g.handle(a.id, ClientMsg::Row { x: here.x, y: here.y, heading: 2, rows: true }, now);
        // A stroke now and then does nothing,
        for n in 1..6 {
            stroke(&mut g, T0 + 1_000 * n);
        }
        assert!(g.players[&b.id].line.is_some());
        // and with a fish on the line nobody rows at all.
        line(&mut g, b.id, fight(T0));
        (0..30).for_each(|n| stroke(&mut g, T0 + 10_000 + n * 100));
        assert!(g.players[&b.id].line.is_some());
        // But whoever rows on is heard.
        line(&mut g, b.id, waiting(T0));
        (0..20).for_each(|n| stroke(&mut g, T0 + 20_000 + n * 100));
        assert!(g.players[&b.id].line.is_none());
        assert!(row(&mut g, a.id, (0, 4), T0 + 23_000));
    }

    #[test]
    fn nobody_is_left_on_the_lake() {
        // However it ends: who does what, and who is in the game afterwards.
        for n in 0..6 {
            let (mut g, a, mut b) = afloat();
            together(&mut g, &a, &b, T0);
            (1..12).for_each(|k| assert!(row(&mut g, a.id, (0, 4), T0 + k * 100)));
            line(&mut g, b.id, fight(T0));
            b.read();
            let who = |g: &Game, id: u32| g.players[&id].account;
            let accounts = [who(&g, a.id), who(&g, b.id)];
            match n {
                0 => g.handle(a.id, ClientMsg::Ashore, T0 + 2_000),
                1 => g.leave(a.id, T0 + 2_000),
                2 => g.leave(b.id, T0 + 2_000),
                3 => g.handle(a.id, ClientMsg::Travel(Goal::Isle(accounts[0] as u32)), T0 + 2_000),
                4 => g.handle(b.id, ClientMsg::Travel(Goal::Isle(accounts[1] as u32)), T0 + 2_000),
                _ => g.shut_down(T0 + 2_000),
            }
            let rows_on = matches!(n, 2 | 4);
            assert_eq!(g.boats.len(), rows_on as usize, "case {n}");
            if rows_on {
                assert_eq!(g.boats[&a.id].boat.guest, None);
                assert!(row(&mut g, a.id, (0, -4), T0 + 3_000), "the other one rows on");
                g.handle(a.id, ClientMsg::Ashore, T0 + 3_000);
            }
            // Where each of them is, or will be when it comes back.
            let mut spots = Vec::new();
            for (id, account) in [a.id, b.id].into_iter().zip(accounts) {
                let at = match g.players.get(&id) {
                    Some(s) if s.place == LAKE => (s.motion.x, s.motion.y),
                    Some(s) => s.lake.expect("it came from the lake"),
                    None => g.db.place_of(account).expect("its place was saved"),
                };
                let at = (at.0 as i32, at.1 as i32);
                assert!(g.places.lake.walkable(at.0, at.1) && boat::at_mooring(at).is_some(), "case {n}: {at:?}");
                spots.push(at);
            }
            let (dx, dy) = (spots[0].0 - spots[1].0, spots[0].1 - spots[1].1);
            assert!(rows_on || dx * dx + dy * dy >= 14 * 14, "case {n}: both stand at {spots:?}");
            assert!(g.players.values().all(|s| s.line.is_none()), "case {n}");
        }
    }

    #[test]
    fn the_heart_is_richer_and_takes_longer() {
        let (mut g, a, _) = afloat();
        let map = Map::lake();
        let all = (0..map.h * 2).flat_map(|y| (0..map.w * 2).map(move |x| (x * 8 + 4, y * 8 + 4)));
        let heart: Vec<_> = all.filter(|p| map.riches(p.0, p.1) == 2).collect();
        let (x, y) = heart[heart.len() / 2];
        let it = g.boats.get_mut(&a.id).unwrap();
        (it.boat.x, it.boat.y) = (x as u16 - 40, y as u16);
        g.show_boat(a.id);
        let mut wait = |at: (i32, i32)| {
            let mut sum = 0;
            for n in 0..60 {
                let now = T0 + 1_000_000 * n;
                g.pull_in(a.id);
                g.players.get_mut(&a.id).unwrap().actions.tokens = 9.0;
                g.handle(a.id, ClientMsg::Cast { x: at.0 as u16, y: at.1 as u16 }, now);
                let Some(Line { state: LineState::Waiting { until, .. }, .. }) = &g.players[&a.id].line else { panic!("no line") };
                sum += until - now;
            }
            sum / 60
        };
        let here = wait((x, y));
        assert!((9_000..13_000).contains(&here), "{here} ms in the heart");
    }
}
