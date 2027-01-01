//! Going into the shops of the harbour and out again. Their rooms belong to
//! nobody, and whoever is in the same one meets there.

use super::travel::nearest;
use super::{Game, LAKE};
#[cfg(test)]
use pup_shared::map::Map;
use pup_shared::room::{BEFORE, place_of, threshold};

/// From so far away a pup can go through a door. It may be walking still.
const REACH: i32 = 56;
/// So many pups fit into a room.
const MOST_INSIDE: usize = 24;
/// Pups closer than this stand on each other.
const APART: i32 = 11;
/// Where the next ones stand when somebody is at the door already. `y` is how
/// far it is away from the door.
const BESIDE: [(i32, i32); 9] = [(0, 0), (-12, 2), (12, 2), (-6, 13), (7, 13), (-19, 12), (19, 12), (0, 24), (-14, 23)];

impl Game {
    /// The first place at a door where nobody stands. `away` is the direction
    /// that leads away from it.
    fn free_at(&self, place: u32, (x, y): (i32, i32), away: i32) -> (u16, u16) {
        let map = self.places.map(place);
        let free = |at: (i32, i32)| {
            let mut others = self.players.values().filter(|s| s.place == place).map(|s| (s.motion.x as i32, s.motion.y as i32));
            others.all(|o| (o.0 - at.0).pow(2) + (o.1 - at.1).pow(2) >= APART * APART)
        };
        let mut spots = BESIDE.iter().map(|d| (x + d.0, y + d.1 * away)).filter(|at| map.walkable(at.0, at.1));
        let at = spots.find(|at| free(*at)).or_else(|| nearest(map, (x, y))).unwrap_or((x, y));
        (at.0 as u16, at.1 as u16)
    }

    /// Where a pup comes out of a shop.
    pub(super) fn before_door(&self, shop: u8) -> Option<(u16, u16)> {
        let (x, y) = threshold(&self.places.lake, shop)?;
        Some(self.free_at(LAKE, (x, y + BEFORE), 1))
    }

    /// Where a pup comes into a shop.
    pub(super) fn on_the_mat(&self, room: u32) -> (u16, u16) {
        self.free_at(room, self.places.map(room).spawn, -1)
    }

    /// Whether a pup may go in: through the door, or to somebody who is inside.
    pub(super) fn may_go_in(&mut self, id: u32, shop: u8) -> bool {
        let Some((place, m)) = self.players.get(&id).map(|s| (s.place, s.motion)) else { return false };
        let inside = self.players.values().filter(|s| s.place == place_of(shop)).count();
        // Nobody steps from a boat into a shop.
        let afloat = self.boat_of(id).is_some();
        let door = threshold(&self.places.lake, shop).filter(|_| place == LAKE && !afloat);
        let at_door = door.is_some_and(|(x, y)| (x - m.x as i32).pow(2) + (y + BEFORE - m.y as i32).pow(2) <= REACH * REACH);
        if !at_door && inside == 0 {
            self.notice(id, if afloat { "Get out of the boat first." } else { "They have just left." });
            return false;
        }
        if inside >= MOST_INSIDE {
            self.notice(id, "It is full in there. Somebody will come out soon.");
            return false;
        }
        true
    }
}

/// Only for the tests of other places.
#[cfg(test)]
pub(super) fn door_of(lake: &Map, shop: u8) -> (i32, i32) {
    threshold(lake, shop).map(|(x, y)| (x, y + BEFORE)).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{Client, T0, code_of, game, join};
    use crate::game::{Db, TICK_MS};
    use pup_shared::proto::{ClientMsg, Dir, Goal, Motion, Pose, ServerMsg};
    use pup_shared::together::HUG;
    use pup_shared::toys::{BALL, TOY_SLOT};

    const TEA: u8 = 4;

    fn to_door(g: &mut Game, c: &Client, shop: u8) {
        let (x, y) = door_of(&g.places.lake, shop);
        g.players.get_mut(&c.id).unwrap().motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
    }

    fn goes(g: &mut Game, c: &Client, to: u32, now: u64) {
        g.handle(c.id, ClientMsg::Travel(if to == LAKE { Goal::Lake } else { Goal::Isle(to) }), now);
    }

    fn enters(g: &mut Game, c: &Client, shop: u8, now: u64) {
        to_door(g, c, shop);
        goes(g, c, place_of(shop), now);
        assert_eq!(g.players[&c.id].place, place_of(shop));
    }

    fn feet(g: &Game, c: &Client) -> (i32, i32) {
        let m = g.players[&c.id].motion;
        (m.x as i32, m.y as i32)
    }

    fn far(a: (i32, i32), b: (i32, i32)) -> i32 {
        (a.0 - b.0).abs().max((a.1 - b.1).abs())
    }

    #[test]
    fn one_goes_in_and_comes_out_at_the_same_door() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        for shop in 0..5 {
            let now = T0 + 5_000 * (shop as u64 + 1);
            a.read();
            enters(&mut g, &a, shop, now);
            let room = place_of(shop);
            assert_eq!(feet(&g, &a), g.places.map(room).spawn, "not on the mat");
            assert_eq!(g.players[&a.id].motion.dir, Dir::Up);
            let told = a.read();
            assert!(matches!(&told[..], [ServerMsg::Place { owner, isle, .. }, ServerMsg::Player(_)] if *owner == room && isle.is_empty()), "{told:?}");
            goes(&mut g, &a, LAKE, now + 1_000);
            assert_eq!((g.players[&a.id].place, feet(&g, &a)), (LAKE, door_of(&g.places.lake, shop)));
            assert_eq!(g.players[&a.id].motion.dir, Dir::Down);
        }
    }

    #[test]
    fn doors_open_only_for_those_who_stand_before_them() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        a.read();
        goes(&mut g, &a, place_of(1), T0 + 1_000);
        to_door(&mut g, &a, 2);
        goes(&mut g, &a, place_of(1), T0 + 2_000);
        // There are no more than five shops.
        goes(&mut g, &a, place_of(5), T0 + 3_000);
        assert_eq!(g.players[&a.id].place, LAKE);
        assert!(a.read().iter().all(|m| matches!(m, ServerMsg::Notice(_))));
    }

    #[test]
    fn pups_meet_in_a_shop_and_nobody_outside_hears_them() {
        let mut g = game();
        let (mut a, mut b, mut c) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Ada", T0), join(&mut g, "", "Bo", T0));
        enters(&mut g, &a, TEA, T0 + 1_000);
        // Those outside see it go.
        assert!(c.read().contains(&ServerMsg::Left(a.id)));
        enters(&mut g, &b, TEA, T0 + 1_100);
        assert!(far(feet(&g, &a), feet(&g, &b)) >= 11, "they stand on each other");
        let sees = |c: &mut Client, id: u32| c.read().iter().any(|m| matches!(m, ServerMsg::Player(p) if p.id == id));
        assert!(sees(&mut a, b.id) && sees(&mut b, a.id));
        c.read();
        g.handle(a.id, ClientMsg::Chat("tea?".into()), T0 + 1_200);
        g.handle(b.id, ClientMsg::Emote(1), T0 + 1_300);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: HUG }, T0 + 1_400);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: HUG, yes: true }, T0 + 1_500);
        let heard = b.read();
        assert!(heard.iter().any(|m| matches!(m, ServerMsg::Chat { .. })) && heard.iter().any(|m| matches!(m, ServerMsg::Together { .. })), "{heard:?}");
        g.tick(T0 + 1_500 + TICK_MS);
        let outside = c.read();
        assert!(outside.iter().all(|m| !matches!(m, ServerMsg::Chat { .. } | ServerMsg::Emote { .. } | ServerMsg::Together { .. } | ServerMsg::Moved(_))), "{outside:?}");
    }

    #[test]
    fn friends_follow_as_long_as_somebody_is_inside() {
        let mut g = game();
        let (a, mut b) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Ada", T0));
        enters(&mut g, &a, 1, T0 + 1_000);
        let before = feet(&g, &b);
        goes(&mut g, &b, place_of(1), T0 + 2_000);
        assert_eq!(g.players[&b.id].place, place_of(1));
        // It comes out at the door and not where it was before.
        goes(&mut g, &b, LAKE, T0 + 3_000);
        assert!(far(feet(&g, &b), door_of(&g.places.lake, 1)) < 30 && feet(&g, &b) != before);
        goes(&mut g, &a, LAKE, T0 + 4_000);
        g.players.get_mut(&b.id).unwrap().motion = Motion { x: before.0 as u16, y: before.1 as u16, ..Motion::default() };
        b.read();
        goes(&mut g, &b, place_of(1), T0 + 5_000);
        assert_eq!(g.players[&b.id].place, LAKE);
        assert!(matches!(&b.read()[..], [ServerMsg::Notice(_)]));
    }

    #[test]
    fn whoever_leaves_the_game_inside_wakes_up_before_the_door() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let code = code_of(&mut a);
        enters(&mut g, &a, 3, T0 + 1_000);
        g.leave(a.id, T0 + 2_000);
        let mut a = join(&mut g, &code, "", T0 + 3_000);
        assert_eq!((g.players[&a.id].place, feet(&g, &a)), (LAKE, door_of(&g.places.lake, 3)));
        assert!(!a.read().iter().any(|m| matches!(m, ServerMsg::Notice(_))), "nothing has to be said about it");
        // The same when the connection is lost, or when the server stops.
        enters(&mut g, &a, 0, T0 + 4_000);
        let a = join(&mut g, &code, "", T0 + 5_000);
        assert_eq!((g.players[&a.id].place, feet(&g, &a)), (LAKE, door_of(&g.places.lake, 0)));
        enters(&mut g, &a, TEA, T0 + 6_000);
        g.shut_down(T0 + 7_000);
        let mut g = Game::new(g.db, 2, T0 + 8_000);
        let a = join(&mut g, &code, "", T0 + 9_000);
        assert_eq!((g.players[&a.id].place, feet(&g, &a)), (LAKE, door_of(&g.places.lake, TEA)));
    }

    #[test]
    fn a_save_from_a_shop_is_one_from_the_lake() {
        let mut g = Game::new(Db::in_memory(), 1, T0);
        let mut a = join(&mut g, "", "Rex", T0);
        let code = code_of(&mut a);
        enters(&mut g, &a, 2, T0 + 1_000);
        // Every version of the game can read that.
        let saved = g.db.load(&code).unwrap().unwrap();
        let door = door_of(&g.places.lake, 2);
        assert!(saved.stay.is_none());
        assert_eq!(saved.at, Some((door.0 as u16, door.1 as u16)));
    }

    #[test]
    fn from_a_shop_to_an_isle_and_back() {
        let mut g = game();
        let a = join(&mut g, "", "Rex", T0);
        enters(&mut g, &a, 1, T0 + 1_000);
        let who = g.players[&a.id].who();
        goes(&mut g, &a, who, T0 + 2_000);
        assert_eq!(g.players[&a.id].place, who);
        goes(&mut g, &a, LAKE, T0 + 3_000);
        assert_eq!(feet(&g, &a), door_of(&g.places.lake, 1));
    }

    #[test]
    fn inside_there_are_walls_and_neither_floats_nor_toys() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        g.players.get_mut(&a.id).unwrap().owned.insert((TOY_SLOT, BALL));
        enters(&mut g, &a, TEA, T0 + 1_000);
        a.read();
        let at = feet(&g, &a);
        g.handle(a.id, ClientMsg::Cast { x: at.0 as u16, y: at.1 as u16 - 30 }, T0 + 2_000);
        g.handle(a.id, ClientMsg::PutToy(BALL), T0 + 2_100);
        g.handle(a.id, ClientMsg::Ring, T0 + 2_200);
        assert_eq!(a.read(), [], "nothing is said about it");
        assert!(g.toys.is_empty() && g.players[&a.id].line.is_none());
        // Straight up there are the counter and the wall.
        let mut y = at.1;
        for n in 0..60 {
            y -= 8;
            g.handle(a.id, ClientMsg::Move(Motion { x: at.0 as u16, y: y.max(0) as u16, dir: Dir::Up, pose: Pose::Walk, ..Motion::default() }), T0 + 3_000 + n * 200);
        }
        assert!(a.read().iter().any(|m| matches!(m, ServerMsg::MoveBack(_))));
        let map = g.places.map(place_of(TEA));
        let feet = feet(&g, &a);
        assert!(map.walkable(feet.0, feet.1) && feet.1 > 4 * 16);
    }

    #[test]
    fn what_is_bought_inside_is_kept() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        g.players.get_mut(&a.id).unwrap().coins = 1_000_000;
        enters(&mut g, &a, 2, T0 + 1_000);
        g.handle(a.id, ClientMsg::Buy { slot: TOY_SLOT, row: BALL }, T0 + 2_000);
        assert!(a.read().iter().any(|m| matches!(m, ServerMsg::Owned { slot: TOY_SLOT, row: BALL, .. })));
    }

    #[test]
    fn a_shop_gets_full() {
        let mut g = game();
        let pups: Vec<_> = (0..=MOST_INSIDE).map(|n| join(&mut g, "", &format!("Pup {n}"), T0)).collect();
        for pup in &pups {
            to_door(&mut g, pup, 0);
            goes(&mut g, pup, place_of(0), T0 + 1_000);
        }
        let inside = |p: &&Client| g.players[&p.id].place == place_of(0);
        assert_eq!(pups.iter().filter(inside).count(), MOST_INSIDE);
        let map = g.places.map(place_of(0));
        assert!(pups.iter().filter(inside).all(|p| map.walkable(feet(&g, p).0, feet(&g, p).1)));
    }
}
