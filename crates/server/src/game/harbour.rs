//! The bell of the harbour of lanterns. Whoever stands before its tower may
//! ring it, and everybody on the islands hears it.

use super::{Game, LAKE};
use pup_shared::map::{Map, Prop};
use pup_shared::proto::ServerMsg;

/// The bell hangs still for this long before anybody can ring it again.
const RESTS_MS: u64 = 30_000;
/// How far from the door of the tower its rope can be reached.
const ROPE: i32 = 48;

/// Whether the rope can be reached from a place.
fn at_the_tower(map: &Map, (x, y): (i32, i32)) -> bool {
    let near = |tx: i32, ty: i32| (tx - x).pow(2) + (ty - y).pow(2) <= ROPE.pow(2);
    map.objects.iter().any(|o| o.kind == Prop::BellTower && near(o.x, o.y))
}

impl Game {
    pub(super) fn on_ring(&mut self, id: u32, now: u64) {
        let Some((place, m)) = self.players.get(&id).map(|s| (s.place, s.motion)) else { return };
        if place != LAKE || !at_the_tower(self.places.map(LAKE), (m.x as i32, m.y as i32)) {
            return;
        }
        if now < self.rung + RESTS_MS {
            return self.notice(id, "The bell is still humming.");
        }
        self.rung = now;
        self.tell(LAKE, &ServerMsg::Bell);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{Client, T0, game, join};
    use pup_shared::proto::{ClientMsg, Motion};

    fn stand(g: &mut Game, c: &Client, (x, y): (i32, i32)) {
        g.players.get_mut(&c.id).unwrap().motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
    }

    fn rings(c: &mut Client) -> usize {
        c.read().iter().filter(|m| **m == ServerMsg::Bell).count()
    }

    #[test]
    fn everybody_hears_the_bell_but_not_all_the_time() {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Ada", T0));
        let tower = g.places.lake.objects.iter().find(|o| o.kind == Prop::BellTower).map(|o| (o.x, o.y)).unwrap();
        // From the spawn nobody reaches the rope.
        g.handle(a.id, ClientMsg::Ring, T0);
        assert_eq!((rings(&mut a), rings(&mut b)), (0, 0));
        for c in [&a, &b] {
            stand(&mut g, c, (tower.0, tower.1 + 10));
        }
        g.handle(a.id, ClientMsg::Ring, T0 + 1_000);
        assert_eq!((rings(&mut a), rings(&mut b)), (1, 1));
        // One pause for all of them.
        g.handle(b.id, ClientMsg::Ring, T0 + 2_000);
        g.handle(a.id, ClientMsg::Ring, T0 + RESTS_MS);
        assert_eq!(rings(&mut a), 0);
        let told = b.read();
        assert!(matches!(&told[..], [ServerMsg::Notice(_)]), "{told:?}");
        g.handle(b.id, ClientMsg::Ring, T0 + 1_000 + RESTS_MS);
        assert_eq!((rings(&mut a), rings(&mut b)), (1, 1));
    }

    #[test]
    fn an_isle_is_too_far_away() {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Ada", T0));
        let tower = g.places.lake.objects.iter().find(|o| o.kind == Prop::BellTower).map(|o| (o.x, o.y)).unwrap();
        for c in [&a, &b] {
            stand(&mut g, c, (tower.0, tower.1 + 10));
        }
        let who = g.players[&b.id].who();
        g.players.get_mut(&b.id).unwrap().place = who;
        g.handle(b.id, ClientMsg::Ring, T0 + 1_000);
        assert_eq!((rings(&mut a), rings(&mut b)), (0, 0));
        g.handle(a.id, ClientMsg::Ring, T0 + 1_100);
        assert_eq!((rings(&mut a), rings(&mut b)), (1, 0));
    }
}
