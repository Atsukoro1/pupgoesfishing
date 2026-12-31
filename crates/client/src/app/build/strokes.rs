//! The tiles that a stroke covers: patches of ground, and lines of wall.

use pup_shared::isle::{Edit, MAX_MANY, MAX_TILES};
use pup_shared::map::{H, TILE, W};
use std::collections::HashSet;

/// Column and row on the map.
pub type Spot = (i32, i32);

pub fn tile_of((x, y): (i32, i32)) -> Spot {
    (x.div_euclid(TILE).clamp(0, W - 1), y.div_euclid(TILE).clamp(0, H - 1))
}

/// The points of a way from one to the other, not further apart than `step`.
pub fn between(a: (i32, i32), b: (i32, i32), step: i32) -> impl Iterator<Item = (i32, i32)> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let count = (dx.abs().max(dy.abs()) + step - 1) / step;
    (1..=count).map(move |n| (a.0 + dx * n / count, a.1 + dy * n / count))
}

/// Puts tiles into edits that are not too long for the server.
pub fn in_parts(tiles: &[(u8, u8, u8)], make: fn(Vec<(u8, u8, u8)>) -> Edit) -> impl Iterator<Item = Edit> {
    tiles.chunks(MAX_TILES).map(move |part| make(part.to_vec()))
}

/// The same for things that are swept away.
pub fn take_all(things: &[u16]) -> impl Iterator<Item = Edit> {
    things.chunks(MAX_MANY).map(|part| match part {
        [id] => Edit::Take(*id),
        _ => Edit::Many(part.iter().map(|id| Edit::Take(*id)).collect()),
    })
}

/// Ground that is being painted.
pub struct Paint {
    code: u8,
    wide: i32,
    seen: HashSet<Spot>,
    pub tiles: Vec<(u8, u8, u8)>,
    last: (i32, i32),
}

impl Paint {
    pub fn new(code: u8, wide: i32, at: (i32, i32)) -> Self {
        let mut paint = Paint { code, wide, seen: HashSet::new(), tiles: Vec::new(), last: at };
        paint.dab(at);
        paint
    }

    /// The first tile under a brush at a point of the world.
    pub fn corner((x, y): (i32, i32), wide: i32) -> Spot {
        let back = (wide - 1) * TILE / 2;
        ((x - back).div_euclid(TILE), (y - back).div_euclid(TILE))
    }

    fn dab(&mut self, at: (i32, i32)) {
        let (left, top) = Self::corner(at, self.wide);
        for (tx, ty) in (top..top + self.wide).flat_map(|ty| (left..left + self.wide).map(move |tx| (tx, ty))) {
            if (0..W).contains(&tx) && (0..H).contains(&ty) && self.seen.insert((tx, ty)) {
                self.tiles.push((tx as u8, ty as u8, self.code));
            }
        }
    }

    pub fn draw_to(&mut self, to: (i32, i32)) {
        for at in between(self.last, to, TILE / 4) {
            self.dab(at);
        }
        self.last = to;
    }
}

/// How far beside a line the pointer may go before the line turns there, in
/// pixels from the middle of its tiles.
const BEND: i32 = 20;

/// A line of walls. It stays straight when the hand trembles, and turns at
/// right angles.
pub struct Line {
    /// The tile where it begins, and those where it turns.
    corners: Vec<Spot>,
    end: Spot,
    /// Whether the part after the last corner goes across, once it is long
    /// enough to tell.
    across: Option<bool>,
}

impl Line {
    pub fn new(at: (i32, i32)) -> Self {
        Line { corners: vec![tile_of(at)], end: tile_of(at), across: None }
    }

    pub fn draw_to(&mut self, (x, y): (i32, i32)) {
        let pointer = tile_of((x, y));
        // At most one corner is taken back and one made for every step.
        for _ in 0..3 {
            let from = self.corners[self.corners.len() - 1];
            let (dx, dy) = (x - from.0 * TILE - TILE / 2, y - from.1 * TILE - TILE / 2);
            let across = self.across.unwrap_or(dx.abs() >= dy.abs());
            let beside = if across { dy } else { dx };
            self.end = if across { (pointer.0, from.1) } else { (from.0, pointer.1) };
            if self.across.is_none() || beside.abs() <= BEND {
                break;
            }
            if self.end != from {
                self.corners.push(self.end);
                self.across = Some(!across);
            } else if self.corners.len() > 1 {
                // Back at the corner: the part before it goes on.
                self.corners.pop();
                self.across = Some(!across);
            } else {
                self.across = None;
            }
        }
        let from = self.corners[self.corners.len() - 1];
        if (self.end.0 - from.0).abs().max((self.end.1 - from.1).abs()) >= 2 {
            self.across = Some(self.end.1 == from.1);
        }
    }

    pub fn tiles(&self) -> Vec<Spot> {
        let mut seen = HashSet::from([self.corners[0]]);
        let mut tiles = vec![self.corners[0]];
        for pair in self.corners.windows(2).chain([&[self.corners[self.corners.len() - 1], self.end][..]]) {
            tiles.extend(between(pair[0], pair[1], 1).filter(|t| seen.insert(*t)));
        }
        tiles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(points: &[(i32, i32)]) -> Vec<Spot> {
        let mut line = Line::new(points[0]);
        for pair in points.windows(2) {
            between(pair[0], pair[1], 3).for_each(|p| line.draw_to(p));
        }
        line.tiles()
    }

    #[test]
    fn a_trembling_hand_draws_a_straight_wall() {
        let row: Vec<Spot> = (2..=9).map(|x| (x, 5)).collect();
        assert_eq!(line(&[(40, 88), (70, 94), (90, 80), (120, 101), (152, 72)]), row);
        let mut back = row.clone();
        back.reverse();
        assert_eq!(line(&[(152, 88), (100, 70), (40, 100)]), back);
    }

    #[test]
    fn a_wall_goes_around_corners() {
        // Three sides of a room.
        let tiles = line(&[(40, 40), (120, 44), (122, 120), (42, 118)]);
        assert_eq!(tiles.len(), 6 + 5 + 5, "{tiles:?}");
        for corner in [(2, 2), (7, 2), (7, 7), (2, 7)] {
            assert!(tiles.contains(&corner), "{tiles:?}");
        }
        for pair in tiles.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            assert_eq!((a.0 - b.0).abs() + (a.1 - b.1).abs(), 1, "a gap in {tiles:?}");
        }
    }

    #[test]
    fn a_line_follows_the_pointer_back() {
        assert_eq!(line(&[(40, 40), (120, 40), (120, 100), (120, 40), (56, 40)]), [(2, 2), (3, 2)]);
        assert_eq!(line(&[(40, 40), (120, 40), (40, 40)]), [(2, 2)]);
    }

    #[test]
    fn a_fast_stroke_has_no_gaps() {
        let mut paint = Paint::new(3, 1, (20, 20));
        paint.draw_to((400, 150));
        for pair in paint.tiles.windows(2) {
            let far = pair[0].0.abs_diff(pair[1].0).max(pair[0].1.abs_diff(pair[1].1));
            assert_eq!(far, 1, "{:?}", paint.tiles);
        }
        assert_eq!(Paint::new(3, 2, (40, 40)).tiles.len(), 4);
        assert_eq!(Paint::new(3, 3, (40, 40)).tiles[4], (2, 2, 3));
    }
}
