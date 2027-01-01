//! The three islands that fly in one sky, and what they have in common. Every
//! island is a table in a file of its own, in coordinates of its own.

use super::{Map, Prop, TILE, magic, nature, noise, third};

/// Which island something belongs to. Each has a climate of its own, and they
/// never mix on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Realm {
    Nature,
    Magic,
    Third,
}

pub const REALMS: [Realm; 3] = [Realm::Nature, Realm::Magic, Realm::Third];

/// How far inside something a tile lies, in tiles. Less than 0 is outside.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub land: f32,
    pub water: f32,
    /// The water together with its beach.
    pub beach: f32,
    pub deep: f32,
}

/// What stands somewhere: kind, look, mirrored, and the place in tiles.
pub type Put = (Prop, u8, bool, f32, f32);

/// Everything about an island. All places are tiles in its own coordinates.
pub struct Island {
    /// Where its tile 0, 0 is in the world.
    pub at: (i32, i32),
    pub shape: fn(i32, i32) -> Shape,
    /// The ways on it. The curves pass through all the points; the last number
    /// is half the width.
    pub ways: &'static [(&'static [(f32, f32)], f32)],
    /// Round places: middle and radius.
    pub plazas: &'static [(f32, f32, f32)],
    /// Meadows under the groups of plants: middle and radius.
    pub glades: &'static [(f32, f32, f32)],
    /// The middle of the waters where the fish of a chapter are at home. Every
    /// water belongs to the nearest one on its island.
    pub homes: &'static [(u8, i32, i32)],
    pub places: &'static [Put],
    /// The first of four looks of `Prop::Tuft` that grow wild there.
    pub grass: Option<u8>,
    /// Low banks where the land steps down: a curve through these points, and
    /// how many pixels high it is in its middle. They are only painted, and
    /// everybody walks over them.
    pub banks: &'static [(&'static [(f32, f32)], f32)],
}

/// Room for a building that is not there yet.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub name: &'static str,
    /// The middle of the foot of its front, in tiles of its island.
    pub front: (f32, f32),
    /// Width and depth in tiles.
    pub size: (f32, f32),
}

impl Site {
    /// Whether a point, in tiles of its island, lies inside.
    pub fn holds(&self, x: f32, y: f32) -> bool {
        (x - self.front.0).abs() < self.size.0 / 2.0 && y <= self.front.1 && y > self.front.1 - self.size.1
    }
}

impl Realm {
    pub fn island(self) -> &'static Island {
        match self {
            Realm::Nature => &nature::ISLAND,
            Realm::Magic => &magic::ISLAND,
            Realm::Third => &third::ISLAND,
        }
    }

    /// 1.0 where it is warm, 0.0 where it is cold.
    pub fn warmth(self) -> f32 {
        match self {
            Realm::Nature => 1.0,
            Realm::Magic => 0.0,
            Realm::Third => third::WARMTH,
        }
    }

    /// The shape of this island at a tile of the world.
    pub fn shape(self, tx: i32, ty: i32) -> Shape {
        let island = self.island();
        (island.shape)(tx - island.at.0, ty - island.at.1)
    }
}

/// The island of a tile. In the open sky it is the nearest one.
pub fn realm(tx: i32, ty: i32) -> Realm {
    shape(tx, ty).0
}

pub fn shape(tx: i32, ty: i32) -> (Realm, Shape) {
    nearest(REALMS.map(|r| r.shape(tx, ty)))
}

/// The island that a tile belongs to, of the shapes that all of them have there.
pub fn nearest(all: [Shape; 3]) -> (Realm, Shape) {
    let most = (0..3).max_by(|a, b| all[*a].land.total_cmp(&all[*b].land)).unwrap_or(0);
    (REALMS[most], all[most])
}

/// Makes the edges of an island uneven, from -0.5 to 0.5.
pub(super) fn wobble(x: i32, y: i32) -> f32 {
    noise(x, y, 9, 1) * 0.7 + noise(x, y, 4, 2) * 0.3 - 0.5
}

/// Below 1.0 inside of an oval, 0.0 in its middle.
pub(super) fn oval(x: i32, y: i32, (cx, cy): (f32, f32), (rx, ry): (f32, f32)) -> f32 {
    let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
    dx * dx + dy * dy
}

/// Like an oval, but with fuller corners.
pub(super) fn pebble(x: i32, y: i32, (cx, cy): (f32, f32), (rx, ry): (f32, f32)) -> f32 {
    let (dx, dy) = (((x as f32 - cx) / rx).abs(), ((y as f32 - cy) / ry).abs());
    dx * dx * dx + dy * dy * dy
}

/// A bridge of planks on ropes across the open sky. In its middle it is wider,
/// for those who want to sit there and look down.
#[derive(Clone, Copy, Debug)]
pub struct Bridge {
    /// The middle of both ends in pixels, and the islands there.
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub ends: [Realm; 2],
    bend: Bend,
    long: f32,
}

#[derive(Clone, Copy, Debug)]
enum Bend {
    /// Its middle hangs so many pixels lower than its ends.
    Hangs(f32),
    /// It leaves both islands straight up or down, sways from one to the other
    /// in between, and its middle swings so many pixels to the side.
    Sways(f32),
}

/// Half the width of a bridge, and how much more it is at the lookout.
const HALF: f32 = 19.0;
const LOOKOUT: f32 = 11.0;
/// Half the length of the lookout, and of the way on which it widens.
const LOOKOUT_LONG: f32 = 25.0;
const WIDENS: f32 = 13.0;
const WIDENS_GENTLY: f32 = 62.0;

impl Bridge {
    const fn of(ends: [Realm; 2], from: (f32, f32), to: (f32, f32), bend: Bend) -> Self {
        let t = TILE as f32;
        Bridge { from: (from.0 * t, from.1 * t), to: (to.0 * t, to.1 * t), ends, bend, long: 0.0 }
    }

    /// From one end to the other, in pixels.
    pub fn long(&self) -> f32 {
        self.long
    }

    /// The middle of the bridge so far along, and the direction it has there,
    /// one pixel long.
    fn middle(&self, t: f32) -> ((f32, f32), (f32, f32)) {
        let (dx, dy) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        match self.bend {
            Bend::Hangs(sag) => {
                let long = (dx * dx + dy * dy).sqrt();
                ((self.from.0 + dx * t, self.from.1 + dy * t + sag * 4.0 * t * (1.0 - t)), (dx / long, dy / long))
            }
            Bend::Sways(aside) => {
                // Both are level at the ends. Beyond them it goes straight on.
                let u = t.clamp(0.0, 1.0);
                let (ease, lean) = (u * u * (3.0 - 2.0 * u), 6.0 * u * (1.0 - u));
                let bow = 16.0 * u * u * (1.0 - u) * (1.0 - u);
                let bows = 32.0 * u * (1.0 - u) * (1.0 - 2.0 * u);
                let vx = dx * lean + aside * bows;
                let long = (vx * vx + dy * dy).sqrt();
                ((self.from.0 + dx * ease + aside * bow, self.from.1 + dy * t), (vx / long, dy / long))
            }
        }
    }

    /// How far along a point is, from 0.0 to 1.0, and how many pixels beside
    /// the middle.
    pub fn at(&self, x: f32, y: f32) -> (f32, f32) {
        let (dx, dy) = (self.to.0 - self.from.0, self.to.1 - self.from.1);
        let apart = |t: f32| {
            let ((mx, my), (ux, uy)) = self.middle(t);
            let (px, py) = (x - mx, y - my);
            // Along the bridge, and beside it.
            (px * ux + py * uy, py * ux - px * uy, (ux, uy))
        };
        let square = dx * dx + dy * dy;
        let mut t = ((x - self.from.0) * dx + (y - self.from.1) * dy) / square;
        // How it bends depends on how far along the point is.
        for _ in 0..match self.bend { Bend::Hangs(_) => 4, Bend::Sways(_) => 6 } {
            let (along, _, (ux, uy)) = apart(t);
            // A step of 1.0 goes so many pixels in this direction.
            let pace = match self.bend {
                Bend::Hangs(_) => dx * ux + dy * uy,
                Bend::Sways(_) => dy / uy,
            };
            t += along / pace;
        }
        (t, apart(t).1)
    }

    /// The point so far along and so far beside the middle.
    pub fn point(&self, t: f32, side: f32) -> (f32, f32) {
        let ((x, y), (ux, uy)) = self.middle(t);
        (x - uy * side, y + ux * side)
    }

    /// Half the width there.
    pub fn half(&self, t: f32) -> f32 {
        let widens = match self.bend {
            Bend::Hangs(_) => WIDENS,
            Bend::Sways(_) => WIDENS_GENTLY,
        };
        let far = ((t - 0.5).abs() * self.long - LOOKOUT_LONG) / widens;
        let wide = 1.0 - far.clamp(0.0, 1.0);
        HALF + LOOKOUT * wide * wide * (3.0 - 2.0 * wide)
    }

    /// Whether feet find hold there. Nobody walks on the ends of the planks.
    pub fn holds(&self, x: i32, y: i32) -> bool {
        let (x, y) = (x as f32, y as f32);
        let reach = HALF + LOOKOUT + match self.bend { Bend::Hangs(by) | Bend::Sways(by) => by.abs() };
        let near = |v: f32, a: f32, b: f32| v > a.min(b) - reach && v < a.max(b) + reach;
        if !near(x, self.from.0, self.to.0) || !near(y, self.from.1, self.to.1) {
            return false;
        }
        let (t, side) = self.at(x, y);
        (0.0..=1.0).contains(&t) && side.abs() < self.half(t) - 2.0
    }
}

/// Together with the ways on the islands they make one round walk.
pub fn bridges() -> Vec<Bridge> {
    const ALL: [Bridge; 3] = [
        Bridge::of([Realm::Nature, Realm::Magic], (49.0, 59.6), (51.7, 38.4), Bend::Sways(0.0)),
        Bridge::of([Realm::Nature, Realm::Third], (74.6, 82.0), (89.6, 80.6), Bend::Hangs(17.0)),
        Bridge::of([Realm::Magic, Realm::Third], (91.0, 40.4), (98.2, 61.8), Bend::Sways(0.0)),
    ];
    ALL.map(|b| {
        let points: [(f32, f32); 33] = std::array::from_fn(|n| b.middle(n as f32 / 32.0).0);
        let apart = |w: &[(f32, f32)]| {
            let (x, y) = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            (x * x + y * y).sqrt()
        };
        let long = match b.bend {
            Bend::Hangs(_) => apart(&[b.from, b.to]),
            Bend::Sways(_) => points.windows(2).map(apart).sum(),
        };
        Bridge { long, ..b }
    })
    .to_vec()
}

impl Map {
    /// The island of a point in pixels. An isle counts as a part of nature.
    pub fn realm(&self, x: i32, y: i32) -> Realm {
        if self.is_lake() { realm(x.div_euclid(TILE), y.div_euclid(TILE)) } else { Realm::Nature }
    }
}
