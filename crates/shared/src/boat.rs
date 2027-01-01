//! Rowing boats on the lake of the harbour. One pup rents a boat and rows, and
//! another one may sit in front of it. Both sit in the boat wherever it goes, so
//! where they are follows from the boat.

use crate::map::{TILE, land::Island, third};
use crate::proto::Dir;

/// Coins for a trip, however long it takes.
pub const PRICE: u32 = 15;
/// A trip was paid for before: a row of `owned`, because only the very first one
/// is a present.
pub const BOAT_SLOT: u8 = 8;
/// About as fast as walking, in pixels per second.
pub const SPEED: f32 = 74.0;
/// A pup this close to where one gets in can rent a boat there,
pub const NEAR: i32 = 30;
/// and a boat this close to its mooring can be left by a step.
pub const LANDS: i32 = 46;
/// Somebody who rows on for so long wants to go, even if a line is out.
pub const ROWS_ON_MS: u64 = 1_400;

/// Directions, clockwise from the right, in eighths of a turn.
pub const HEADINGS: u8 = 8;
/// The boat points there, one pixel long.
pub const AHEAD: [(f32, f32); 8] = [
    (1.0, 0.0), (0.7071, 0.7071), (0.0, 1.0), (-0.7071, 0.7071),
    (-1.0, 0.0), (-0.7071, -0.7071), (0.0, -1.0), (0.7071, -0.7071),
];
/// Where the pup in front sits, from the middle of the boat. The other one is as
/// far behind it.
const BOW: [(i32, i32); 8] = [(11, 0), (9, 4), (0, 7), (-9, 4), (-11, 0), (-9, -4), (0, -7), (9, -4)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boat {
    /// The id of the pup that rows, and the boat has no other name.
    pub rower: u32,
    /// The one that came along.
    pub guest: Option<u32>,
    /// The middle of the boat.
    pub x: u16,
    pub y: u16,
    /// A row of `AHEAD`.
    pub heading: u8,
    /// The oars are moving.
    pub rows: bool,
}

/// Where a pup sits, from the middle of the boat: the guest in front, and a
/// rower who is alone a little behind the middle.
pub fn seat(heading: u8, guest: bool, alone: bool) -> (i32, i32) {
    let (x, y) = BOW[heading as usize % 8];
    match (guest, alone) {
        (true, _) => (x, y),
        (_, false) => (-x, -y),
        (_, true) => (-x / 4, -y / 4),
    }
}

/// The row of `AHEAD` next to a direction.
pub fn heading(dx: f32, dy: f32) -> u8 {
    let along = |n: &u8| AHEAD[*n as usize].0 * dx + AHEAD[*n as usize].1 * dy;
    (0..HEADINGS).max_by(|a, b| along(a).total_cmp(&along(b))).unwrap_or(0)
}

/// Where pups look who sit in a boat with this heading.
pub fn looks(heading: u8) -> Dir {
    match heading % 8 {
        2 => Dir::Down,
        6 => Dir::Up,
        3..=5 => Dir::Left,
        _ => Dir::Right,
    }
}

impl Boat {
    pub fn middle(&self) -> (i32, i32) {
        (self.x as i32, self.y as i32)
    }

    pub fn holds(&self, id: u32) -> bool {
        self.rower == id || self.guest == Some(id)
    }

    /// Where one of its pups is.
    pub fn spot(&self, id: u32) -> (i32, i32) {
        let (dx, dy) = seat(self.heading, self.guest == Some(id), self.guest.is_none());
        (self.x as i32 + dx, self.y as i32 + dy)
    }
}

/// A place at the quay, in pixels of the world.
#[derive(Clone, Copy, Debug)]
pub struct Mooring {
    /// The middle of the free boat.
    pub boat: (i32, i32),
    /// Where a pup gets in and out.
    pub stand: (i32, i32),
}

pub const MOORINGS: usize = third::MOORINGS.len();

/// A place of the harbour in pixels of the world.
fn spot((x, y): (f32, f32)) -> (i32, i32) {
    let Island { at, .. } = third::ISLAND;
    ((x * TILE as f32) as i32 + at.0 * TILE, (y * TILE as f32) as i32 + at.1 * TILE)
}

pub fn mooring(n: usize) -> Mooring {
    let (boat, stand) = third::MOORINGS[n % MOORINGS];
    Mooring { boat: spot(boat), stand: spot(stand) }
}

fn apart(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)
}

/// The mooring where a pup on land can get into a boat.
pub fn at_mooring(pup: (i32, i32)) -> Option<usize> {
    let near = |n: &usize| apart(mooring(*n).stand, pup);
    (0..MOORINGS).min_by_key(near).filter(|n| near(n) <= NEAR * NEAR)
}

/// The mooring nearest to a boat.
pub fn homeward(boat: (i32, i32)) -> usize {
    (0..MOORINGS).min_by_key(|n| apart(mooring(*n).boat, boat)).unwrap_or(0)
}

/// Whether a boat is so near to its mooring that one can step out.
pub fn can_land(boat: (i32, i32)) -> bool {
    apart(mooring(homeward(boat)).boat, boat) <= LANDS * LANDS
}

/// Where the boatkeeper stands.
pub fn keeper() -> (i32, i32) {
    spot(third::KEEPER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    #[test]
    fn everybody_gets_in_and_out_at_every_mooring() {
        let map = Map::lake();
        for n in 0..MOORINGS {
            let m = mooring(n);
            assert!(map.walkable(m.stand.0, m.stand.1), "nobody can stand at mooring {n}");
            assert!(map.rowable(m.boat.0, m.boat.1), "no boat fits at mooring {n}");
            assert!(apart(m.boat, m.stand) < 44 * 44, "mooring {n} is too wide a step");
            assert_eq!((at_mooring(m.stand), homeward(m.boat)), (Some(n), n));
            assert!(can_land(m.boat));
        }
    }

    #[test]
    fn a_boat_reaches_every_mooring_and_the_heart() {
        const STEP: i32 = 4;
        let map = Map::lake();
        let start = mooring(0).boat;
        let mut seen = std::collections::HashSet::from([start]);
        let mut queue = vec![start];
        while let Some((x, y)) = queue.pop() {
            for (dx, dy) in [(STEP, 0), (-STEP, 0), (0, STEP), (0, -STEP)] {
                let next = (x + dx, y + dy);
                if map.rowable(next.0, next.1) && seen.insert(next) {
                    queue.push(next);
                }
            }
        }
        let near = |p: (i32, i32)| seen.iter().any(|s| (s.0 - p.0).abs() <= STEP && (s.1 - p.1).abs() <= STEP);
        assert!((1..MOORINGS).all(|n| near(mooring(n).boat)));
        assert!(seen.iter().any(|p| map.riches(p.0, p.1) == 2), "no boat comes to the heart of the lake");
        // And nobody rows over land or off the island.
        assert!(seen.iter().all(|p| map.tile_at(p.0, p.1).is_water()));
    }

    #[test]
    fn headings_are_what_they_say() {
        for (n, (x, y)) in AHEAD.into_iter().enumerate() {
            assert_eq!(heading(x * 30.0, y * 30.0), n as u8);
            let (fx, fy) = seat(n as u8, true, false);
            assert_eq!(heading(fx as f32, fy as f32 * 1.6), n as u8, "the guest sits in front");
            assert_eq!(seat(n as u8, false, false), (-fx, -fy));
        }
        assert_eq!([0, 2, 4, 6].map(looks), [Dir::Right, Dir::Down, Dir::Left, Dir::Up]);
    }
}
