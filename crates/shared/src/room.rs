//! The insides of the shops of the harbour of lanterns: where one can walk, and
//! where the trader, the seats and the wares are. All places are in tiles; a
//! point is where feet stand.

pub mod garden;
pub mod rods;
pub mod tailor;
pub mod tea;
pub mod toys;

use crate::map::{Map, Prop, TILE};

/// A thing on show that one can click.
pub struct Ware {
    /// The middle of its lower edge.
    pub at: (f32, f32),
    pub size: (f32, f32),
    /// What of the wares it stands for. At the tailor: 0 hats, 1 glasses,
    /// 2 scarves, 3 clothes. Elsewhere 0.
    pub part: u8,
}

pub struct Room {
    /// One letter per tile: `#` is in the way, `.` is floor.
    pub plan: &'static [&'static str],
    /// The mat where pups come in and go out.
    pub door: (f32, f32),
    pub trader: (f32, f32),
    /// Where one stands to talk to the trader.
    pub talk: (f32, f32),
    pub seats: &'static [(f32, f32)],
    pub wares: &'static [Ware],
}

/// In the order of the looks of `Prop::Shop`.
pub const ROOMS: [&Room; 5] = [&tailor::ROOM, &rods::ROOM, &toys::ROOM, &garden::ROOM, &tea::ROOM];

/// How far to the right of its foot the door of each shop is, in pixels.
pub const DOORS: [i32; 5] = [18, -7, 26, 17, -36];
/// How far below its threshold one stands before a door.
pub const BEFORE: i32 = 10;

/// Places have the number of the account whose isle they are, and 0 is the
/// lake. The rooms have the last numbers, which no account will ever get.
const FIRST: u32 = u32::MAX - 15;

/// The number of the place behind the door of a shop.
pub const fn place_of(shop: u8) -> u32 {
    FIRST + shop as u32
}

/// The shop that a place is the room of.
pub fn of_place(place: u32) -> Option<u8> {
    place.checked_sub(FIRST).map(|n| n as u8).filter(|n| (*n as usize) < ROOMS.len())
}

/// A point of a room in pixels.
pub fn px((x, y): (f32, f32)) -> (i32, i32) {
    ((x * TILE as f32) as i32, (y * TILE as f32) as i32)
}

/// The threshold of a shop at the lake.
pub fn threshold(lake: &Map, shop: u8) -> Option<(i32, i32)> {
    let house = lake.objects.iter().find(|o| o.kind == Prop::Shop && o.look == shop)?;
    Some((house.x + DOORS.get(shop as usize)?, house.y))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every point of a room that one can walk to from its mat, in steps of
    /// two pixels.
    fn reached(map: &Map) -> Vec<(i32, i32)> {
        let mut seen = std::collections::HashSet::new();
        let mut todo = vec![map.spawn];
        while let Some((x, y)) = todo.pop() {
            if map.walkable(x, y) && seen.insert((x, y)) {
                todo.extend([(x + 2, y), (x - 2, y), (x, y + 2), (x, y - 2)]);
            }
        }
        seen.into_iter().collect()
    }

    #[test]
    fn every_room_is_a_place_to_walk_around_in() {
        for (shop, room) in (0..).zip(ROOMS) {
            let map = Map::of_room(shop);
            let (w, h) = (room.plan[0].len(), room.plan.len());
            assert!((16..=24).contains(&w) && (10..=16).contains(&h), "room {shop} is {w} by {h}");
            assert!(room.plan.iter().all(|row| row.len() == w && row.chars().all(|c| "#.".contains(c))), "room {shop}");
            let seen = reached(&map);
            let near = |p: (f32, f32), far: i32| {
                let (x, y) = px(p);
                seen.iter().any(|s| (s.0 - x).pow(2) + (s.1 - y).pow(2) <= far * far)
            };
            assert!(near(room.door, 3), "nobody can come into room {shop}");
            assert!(near(room.talk, 3), "nobody can talk to the trader of room {shop}");
            assert!(room.talk.1 > room.trader.1, "one talks from before the counter in room {shop}");
            assert!(!near(room.trader, 7), "one can walk over the trader of room {shop}");
            for (n, seat) in room.seats.iter().enumerate() {
                assert!(near(*seat, 3), "nobody can sit on seat {n} of room {shop}");
            }
            for (n, ware) in room.wares.iter().enumerate() {
                let (x, y) = ware.at;
                assert!((0.0..=w as f32).contains(&x) && (1.0..=h as f32).contains(&y), "ware {n} of room {shop} is outside");
                assert!(ware.size.0 > 0.4 && ware.size.1 > 0.4, "ware {n} of room {shop} is too small to click");
                assert!(near(ware.at, 64), "ware {n} of room {shop} is out of reach");
            }
        }
    }

    #[test]
    fn rooms_have_numbers_of_their_own() {
        for shop in 0..5 {
            assert_eq!(of_place(place_of(shop)), Some(shop));
        }
        assert!([0, 1, 70_000, place_of(5), u32::MAX].iter().all(|p| of_place(*p).is_none()));
    }

    #[test]
    fn two_pups_can_stand_before_every_door() {
        let lake = Map::lake();
        for shop in 0..5 {
            let (x, y) = threshold(&lake, shop).unwrap();
            assert!([(0, BEFORE), (12, BEFORE + 4), (0, BEFORE + 14)].iter().all(|d| lake.walkable(x + d.0, y + d.1)), "the door of shop {shop}");
        }
    }
}
