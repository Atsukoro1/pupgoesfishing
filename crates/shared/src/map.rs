//! The dreaming lake: an island adrift in the sky, warm in the south-west and
//! cold in the north-east. Generated from code, and it must come out identical on the server
//! and in the browser, so it only uses integer maths and basic f32 operations
//! (no sin, pow or similar, which may differ between platforms).

use crate::fish::zone;
use crate::isle::{Isle, NO_FISH, Part, WALLS};

pub const TILE: i32 = 16;
pub const W: i32 = 96;
pub const H: i32 = 72;
/// How far a line can be cast, in pixels.
pub const CAST_RANGE: i32 = 88;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// The open sky around the island.
    Void,
    Moss,
    Bloom,
    Sand,
    Path,
    Dock,
    Shallow,
    Reeds,
    Deep,
    // Only on isles. The numbers are colours, 0 to 3.
    Soil,
    Slabs,
    Snow,
    Boards(u8),
    Checks(u8),
    Carpet(u8),
}

impl Tile {
    /// How isles are saved. Codes never change their meaning.
    pub fn code(self) -> u8 {
        match self {
            Tile::Void => 0,
            Tile::Moss => 1,
            Tile::Bloom => 2,
            Tile::Sand => 3,
            Tile::Path => 4,
            Tile::Dock => 5,
            Tile::Shallow => 6,
            Tile::Reeds => 7,
            Tile::Deep => 8,
            Tile::Soil => 9,
            Tile::Slabs => 10,
            Tile::Snow => 11,
            Tile::Boards(n) => 12 + n % 4,
            Tile::Checks(n) => 16 + n % 4,
            Tile::Carpet(n) => 20 + n % 4,
        }
    }

    pub fn from_code(code: u8) -> Option<Self> {
        const FIRST: [Tile; 12] = [
            Tile::Void, Tile::Moss, Tile::Bloom, Tile::Sand, Tile::Path, Tile::Dock, Tile::Shallow, Tile::Reeds,
            Tile::Deep, Tile::Soil, Tile::Slabs, Tile::Snow,
        ];
        match code {
            0..=11 => Some(FIRST[code as usize]),
            12..=15 => Some(Tile::Boards(code - 12)),
            16..=19 => Some(Tile::Checks(code - 16)),
            20..=23 => Some(Tile::Carpet(code - 20)),
            _ => None,
        }
    }

    /// Laid by somebody, with straight edges.
    pub fn is_floor(self) -> bool {
        matches!(self, Tile::Slabs | Tile::Boards(_) | Tile::Checks(_) | Tile::Carpet(_))
    }

    /// The fishing zone of a water tile, `None` on land.
    pub fn zone(self) -> Option<u8> {
        match self {
            Tile::Shallow => Some(zone::SHORE),
            Tile::Reeds => Some(zone::REEDS),
            Tile::Deep => Some(zone::DEEP),
            _ => None,
        }
    }

    pub fn is_water(self) -> bool {
        self.zone().is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Prop {
    // Plants
    CloudTree,
    Bush,
    Willow,
    BoneTree,
    Mushroom,
    Spiral,
    Tuft,
    // Stones
    Rock,
    Crystal,
    /// A standing stone with an eye that follows pups.
    Watcher,
    // Remains of something huge
    Rib,
    Skull,
    // Made by somebody
    Lantern,
    Sign,
    Fire,
    Cushion,
    MoonBench,
    PaperBoat,
    Door,
    Stairs,
    // One of a kind
    MoonTree,
    /// A giant pup asleep, big enough to live in.
    Sleeper,
    /// A small island in the sky around the big one.
    Islet,
    // Only on isles: for the house
    Stool,
    Table,
    Rug,
    Armchair,
    Bed,
    Shelf,
    Stove,
    Bath,
    Clock,
    Piano,
    /// Shows a living fish.
    Tank,
    /// A fish on a board, for the proud.
    Trophy,
    Lamp,
    Candles,
    Garland,
    Fireplace,
    // and for the garden
    FlowerBed,
    Pot,
    Pumpkin,
    Letterbox,
    Crate,
    Barrel,
    BirdHouse,
    Pinwheel,
    DeckChair,
    Parasol,
    Swing,
    Hammock,
    /// Pups walk through it.
    Arch,
    Tent,
    Well,
    Stall,
    Fountain,
    Hut,
    SnowPup,
    Statue,
    Telescope,
}

/// Where a pup sits on something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seat {
    /// How far its feet are above those of the thing.
    pub up: i32,
    /// How many pixels it sits above the ground.
    pub lift: i32,
}

// Looks. Plants of several sizes and colours use `colour * SIZES + size`.
pub const SMALL: u8 = 0;
pub const MEDIUM: u8 = 1;
pub const LARGE: u8 = 2;
pub const SIZES: u8 = 3;
pub const CORAL: u8 = 0;
pub const APRICOT: u8 = 1;
pub const LILAC: u8 = 2;
pub const MINT: u8 = 3;
/// Bushes under snow. Trees have no such colour.
pub const SNOW: u8 = 4;

const fn look(colour: u8, size: u8) -> u8 {
    colour * SIZES + size
}

impl Prop {
    /// Whether it lies flat on the ground and everybody walks over it.
    pub fn is_flat(self) -> bool {
        self == Prop::Rug
    }

    /// What a pup can sit on, and how.
    pub fn seat(self) -> Option<Seat> {
        let (up, lift) = match self {
            Prop::Cushion | Prop::MoonBench => (2, 0),
            Prop::Stool => (2, 7),
            Prop::Armchair => (3, 8),
            Prop::Bed => (6, 7),
            Prop::DeckChair => (3, 4),
            Prop::Swing => (3, 6),
            Prop::Hammock => (3, 7),
            Prop::Bath => (4, 7),
            _ => return None,
        };
        Some(Seat { up, lift })
    }

    /// Half width and height in pixels of the part that blocks walking,
    /// measured from the bottom centre.
    pub fn solid(self, look: u8) -> Option<(i32, i32)> {
        let size = (look % SIZES) as i32;
        match self {
            Prop::CloudTree | Prop::BoneTree => Some((3 + size, 4 + size)),
            Prop::Willow => Some((5, 6)),
            Prop::Mushroom => match look % SIZES {
                SMALL => None,
                MEDIUM => Some((4, 4)),
                _ => Some((8, 7)),
            },
            Prop::Spiral => Some((4, 5)),
            Prop::Crystal => Some((5 + size * 4, 4 + size * 2)),
            Prop::Rock => (look % 2 == 0).then_some((11, 6)),
            Prop::Watcher => Some((9, 6)),
            Prop::Skull => Some((24, 10)),
            Prop::MoonTree => Some((10, 8)),
            Prop::Door => Some((15, 4)),
            Prop::Stairs => Some((11, 6)),
            Prop::Fire => Some((8, 7)),
            Prop::Sleeper => Some((56, 34)),
            Prop::Lantern | Prop::Sign => Some((2, 3)),
            Prop::Bush => (size > 0).then_some((8, 4)),
            Prop::Table => Some((12, 9)),
            Prop::Shelf => Some((12, 6)),
            Prop::Stove => Some((11, 8)),
            Prop::Clock => Some((6, 5)),
            Prop::Piano => Some((18, 9)),
            Prop::Tank => Some((15, 7)),
            Prop::Trophy => Some((9, 5)),
            Prop::Lamp | Prop::Pinwheel | Prop::BirdHouse | Prop::Letterbox => Some((3, 3)),
            Prop::Fireplace => Some((17, 8)),
            Prop::Pot => Some((4, 4)),
            Prop::Pumpkin => (size > 0).then_some((5, 4)),
            Prop::Crate => Some((8, 7)),
            Prop::Barrel => Some((7, 6)),
            Prop::Parasol => Some((3, 3)),
            Prop::Tent => Some((20, 14)),
            Prop::Well => Some((13, 9)),
            Prop::Stall => Some((22, 9)),
            Prop::Fountain => Some((25, 13)),
            Prop::Hut => Some((30, 20)),
            Prop::SnowPup => Some((7, 5)),
            Prop::Statue => Some((9, 6)),
            Prop::Telescope => Some((6, 5)),
            Prop::Tuft | Prop::Rib | Prop::Cushion | Prop::MoonBench | Prop::PaperBoat | Prop::Islet
            | Prop::Stool | Prop::Rug | Prop::Armchair | Prop::Bed | Prop::Bath | Prop::Candles
            | Prop::Garland | Prop::FlowerBed | Prop::DeckChair | Prop::Swing | Prop::Hammock
            | Prop::Arch => None,
        }
    }
}

/// `x`, `y` is the bottom centre in world pixels.
#[derive(Clone, Copy, Debug)]
pub struct Object {
    pub kind: Prop,
    /// Which picture of this kind.
    pub look: u8,
    /// Drawn the other way round.
    pub flip: bool,
    pub x: i32,
    pub y: i32,
    /// The `isle::Thing` it is, or 0.
    pub id: u16,
    /// The species it shows, or `isle::NO_FISH`.
    pub fish: u16,
}

pub struct Map {
    tiles: Vec<Tile>,
    /// Rows in `isle::WALLS` or `isle::NO_WALL`, for every tile. Empty at the
    /// lake, which has no walls.
    walls: Vec<u8>,
    /// How warm all of an isle is. The lake has a warm and a cold side.
    warm: Option<f32>,
    /// Sorted from back to front.
    pub objects: Vec<Object>,
    pub spawn: (i32, i32),
    /// The stone paths as overlapping discs: middle and radius in pixels.
    pub paving: Vec<(f32, f32, f32)>,
}

/// Stable hash of a position. Also used by the client to vary the art.
pub fn hash(x: i32, y: i32, seed: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ seed.wrapping_mul(0xC2B2_AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Smooth noise in `0.0..1.0` with features about `cell` units wide.
pub fn noise(x: i32, y: i32, cell: i32, seed: u32) -> f32 {
    let (gx, gy) = (x.div_euclid(cell), y.div_euclid(cell));
    let at = |dx: i32, dy: i32| (hash(gx + dx, gy + dy, seed) >> 16) as f32 / 65536.0;
    let smooth = |v: i32| {
        let t = v.rem_euclid(cell) as f32 / cell as f32;
        t * t * (3.0 - 2.0 * t)
    };
    let (tx, ty) = (smooth(x), smooth(y));
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * tx;
    let bottom = at(0, 1) + (at(1, 1) - at(0, 1)) * tx;
    top + (bottom - top) * ty
}

/// 1.0 in the cosy south-west, 0.0 in the cold north-east, with a soft border
/// that runs across the lake.
pub fn warmth(tx: i32, ty: i32) -> f32 {
    let slope = (ty - 30) as f32 / 70.0 + (60 - tx) as f32 / 120.0;
    ((slope + (noise(tx, ty, 11, 4) - 0.5) * 0.22) / 0.26).clamp(0.0, 1.0)
}

/// How far out a tile lies. The numbers grow outwards.
pub struct Shape {
    /// Below 1.0 in the lake, up to 1.14 on its beach.
    pub lake: f32,
    /// Below 0.55 on the moss of the small island, below 1.0 on its beach.
    pub island: f32,
    /// Above 1.0 in the open sky.
    pub edge: f32,
}

pub fn shape(tx: i32, ty: i32) -> Shape {
    let wobble = noise(tx, ty, 9, 1) * 0.7 + noise(tx, ty, 4, 2) * 0.3 - 0.5;
    let oval = |cx: i32, cy: i32, rx: f32, ry: f32| {
        let (dx, dy) = ((tx - cx) as f32 / rx, (ty - cy) as f32 / ry);
        dx * dx + dy * dy
    };
    Shape {
        lake: oval(48, 33, 31.0, 19.0) + wobble * 0.55,
        island: oval(ISLAND.0, ISLAND.1, 5.5, 4.5) + wobble * 0.4,
        edge: oval(48, 37, 44.0, 33.0) + wobble * 0.3,
    }
}

const ISLAND: (i32, i32) = (60, 28);
/// The ways around the lake. The curves pass through all the points; the
/// numbers are tiles, and the last one is half the width.
const WAYS: [(&[(f32, f32)], f32); 5] = [
    // From the sleeper past the dock to the fire.
    (&[(27.0, 64.6), (31.0, 65.0), (38.0, 64.4), (46.0, 63.6), (55.0, 64.2), (60.0, 62.6)], 1.05),
    // Up to the dock.
    (&[(48.0, 64.0), (47.6, 60.0), (48.0, 56.0), (48.0, 52.5)], 1.05),
    // From the fire around the cold side to the door.
    (&[
        (65.0, 61.5), (71.0, 60.4), (77.5, 56.0), (82.6, 50.0), (85.0, 43.0), (85.6, 36.0),
        (84.4, 28.6), (81.6, 21.5), (76.0, 15.6), (68.5, 12.0), (60.0, 10.4), (51.0, 10.8),
        (43.0, 11.6), (36.5, 11.6),
    ], 0.98),
    // From the sleeper past the mushrooms and the reeds to the door.
    (&[
        (25.5, 65.0), (22.0, 61.0), (18.6, 55.0), (15.2, 49.0), (14.2, 42.0), (14.2, 34.6),
        (15.6, 27.0), (19.8, 19.6), (26.5, 14.0), (36.5, 11.6),
    ], 0.98),
    // Into the circle of watchers.
    (&[(80.6, 52.8), (77.4, 51.4), (74.6, 50.4)], 0.8),
];
/// Round places: middle and radius in tiles.
const PLAZAS: [(f32, f32, f32); 3] = [(63.5, 62.2, 3.7), (73.6, 49.9, 2.3), (36.4, 11.3, 1.9)];
/// Meadows under the groups of plants: middle and radius in tiles.
const GLADES: [(f32, f32, f32); 15] = [
    (36.5, 57.5, 5.5), (43.0, 59.0, 3.0), (64.0, 57.0, 6.5), (55.0, 60.0, 3.5), (30.0, 58.0, 5.0),
    (9.6, 47.0, 5.0), (8.0, 36.0, 4.0), (11.6, 26.0, 4.0), (41.0, 68.4, 3.0), (80.0, 58.0, 4.5),
    (73.6, 49.9, 5.5), (49.0, 6.8, 5.0), (81.5, 15.0, 4.0), (88.5, 25.5, 3.0), (20.0, 14.5, 4.0),
];
/// The middle of the waters where the fish of a chapter are at home, in tiles.
/// Every water belongs to the nearest one. Rain has no place of its own.
pub const HOMES: [(u8, i32, i32); 13] = [
    (0, 25, 24), // the lake: the quiet north-west
    (1, 20, 35), (1, 34, 49), (1, 50, 46), // the boardwalk, the reeds beside the dock, and the dock
    (2, 24, 44), // the shore below the willows, towards the sleeper
    (3, 42, 52), // under the autumn trees west of the dock
    (4, 59, 51), // the bay in front of the fire
    (5, 48, 36), // over the moon
    (6, 79, 33), (6, 73, 20), // by the bones and the crystals
    (7, 71, 45), // where the watchers look
    (9, 58, 29), (9, 52, 16), // around the moon tree, and below the stairs
];
const PATH_Y: i32 = 63;
const DOCK_X: i32 = 47;

/// The most that `Prop::solid` says about how far back a thing reaches.
const TALLEST: i32 = 34;

impl Map {
    pub fn lake() -> Self {
        let mut map = Map {
            tiles: vec![Tile::Void; (W * H) as usize],
            walls: Vec::new(),
            warm: None,
            objects: Vec::new(),
            spawn: ((DOCK_X + 1) * TILE, 55 * TILE + 8),
            paving: Vec::new(),
        };
        map.shape_terrain();
        map.lay_paths();
        map.lay_docks();
        map.place();
        map.grow();
        map.objects.sort_by_key(|o| (o.y, o.x));
        map
    }

    /// The map of an isle. `seed` is its owner: it decides what drifts in the
    /// sky around it.
    pub fn of_isle(isle: &Isle, seed: u32) -> Self {
        let all = || (0..W * H).map(|i| (i % W, i / W));
        let mut map = Map {
            tiles: all().map(|(x, y)| isle.tile(x, y)).collect(),
            walls: all().map(|(x, y)| isle.wall(x, y).unwrap_or(crate::isle::NO_WALL)).collect(),
            warm: Some(crate::isle::CLIMATES[isle.climate as usize].1),
            objects: Vec::new(),
            spawn: isle.spawn(),
            paving: Vec::new(),
        };
        // Path tiles as discs that touch, so that ways have round edges.
        for (tx, ty) in all().filter(|t| map.tile(t.0, t.1) == Tile::Path).collect::<Vec<_>>() {
            let at = |v: i32| (v * TILE + TILE / 2) as f32;
            map.paving.push((at(tx), at(ty), 10.0));
            for (dx, dy) in [(1, 0), (0, 1)] {
                if map.tile(tx + dx, ty + dy) == Tile::Path {
                    map.paving.push((at(tx) + (dx * TILE / 2) as f32, at(ty) + (dy * TILE / 2) as f32, 10.0));
                }
            }
        }
        for t in &isle.things {
            if let Some(kind) = t.kind() {
                map.objects.push(Object { kind, look: t.look, flip: t.flip, x: t.x as i32, y: t.y as i32, id: t.id, fish: t.fish });
            }
        }
        map.put(Prop::Door, 0, false, isle.door.0 as i32, isle.door.1 as i32);
        // Small islands far out, where nobody can build.
        for n in 0..9 {
            let r = hash(n, 3, seed);
            let (x, y) = [(180, 200), (90, 560), (230, 930), (620, 130), (1010, 180), (1330, 260), (1440, 610), (1300, 980), (760, 1080)][n as usize];
            let look = ((r >> 4) % 8) as u8;
            if r % 3 > 0 {
                map.put(Prop::Islet, look, r >> 9 & 1 == 1, x + (r >> 12) as i32 % 90 - 45, y + (r >> 20) as i32 % 70 - 35);
            }
        }
        map.objects.sort_by_key(|o| (o.y, o.x));
        map
    }

    pub fn is_lake(&self) -> bool {
        self.warm.is_none()
    }

    /// 1.0 where it is warm to 0.0 where it is cold.
    pub fn warmth(&self, tx: i32, ty: i32) -> f32 {
        self.warm.unwrap_or_else(|| warmth(tx, ty))
    }

    /// The row in `isle::WALLS` of the wall on a tile.
    pub fn wall(&self, tx: i32, ty: i32) -> Option<u8> {
        if !(0..W).contains(&tx) || !(0..H).contains(&ty) {
            return None;
        }
        self.walls.get((ty * W + tx) as usize).copied().filter(|w| (*w as usize) < WALLS.len())
    }

    /// Whether a wall goes on from a tile to the left, right, up and down.
    pub fn wall_arms(&self, tx: i32, ty: i32) -> [bool; 4] {
        [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(dx, dy)| self.wall(tx + dx, ty + dy).is_some())
    }

    /// Whether feet between these pixels run into the wall of a tile: into its
    /// middle, or one of the arms that reach out to the walls next to it.
    fn hits_wall(&self, tx: i32, ty: i32, [left, top, right, bottom]: [i32; 4]) -> bool {
        let Some(wall) = self.wall(tx, ty) else { return false };
        if WALLS[wall as usize].part == Part::Gate {
            return false;
        }
        let [west, east, north, south] = self.wall_arms(tx, ty);
        let (x, y) = (tx * TILE, ty * TILE);
        let hit = |x0: i32, y0: i32, x1: i32, y1: i32| right >= x + x0 && left < x + x1 && bottom >= y + y0 && top < y + y1;
        hit(if west { 0 } else { 4 }, 6, if east { TILE } else { 12 }, 14)
            || hit(4, if north { 0 } else { 6 }, 12, if south { TILE } else { 14 })
    }

    pub fn tile(&self, tx: i32, ty: i32) -> Tile {
        if (0..W).contains(&tx) && (0..H).contains(&ty) {
            self.tiles[(ty * W + tx) as usize]
        } else {
            Tile::Void
        }
    }

    pub fn tile_at(&self, x: i32, y: i32) -> Tile {
        self.tile(x.div_euclid(TILE), y.div_euclid(TILE))
    }

    fn set(&mut self, tx: i32, ty: i32, tile: Tile) {
        if (0..W).contains(&tx) && (0..H).contains(&ty) {
            self.tiles[(ty * W + tx) as usize] = tile;
        }
    }

    /// The objects are sorted by how far down they stand, so only those near
    /// the feet have to be looked at.
    fn in_the_way(&self, left: i32, right: i32, top: i32, y: i32) -> bool {
        let first = self.objects.partition_point(|o| o.y <= top);
        self.objects[first..].iter().take_while(|o| o.y < y + TALLEST).any(|o| {
            o.kind.solid(o.look).is_some_and(|(half, height)| right > o.x - half && left < o.x + half && y > o.y - height)
        })
    }

    /// Whether a pup can stand with its feet at `x`, `y`.
    pub fn walkable(&self, x: i32, y: i32) -> bool {
        let (left, right, top) = (x - 4, x + 4, y - 3);
        if left < TILE || right >= (W - 1) * TILE || top < 2 * TILE || y >= (H - 1) * TILE {
            return false;
        }
        let dry = [(left, y), (right, y), (left, top), (right, top)]
            .iter()
            .all(|&(px, py)| {
                let tile = self.tile_at(px, py);
                !tile.is_water() && tile != Tile::Void
            });
        let walled = !self.walls.is_empty()
            && [(left, y), (right, y), (left, top), (right, top)]
                .iter()
                .any(|&(px, py)| self.hits_wall(px.div_euclid(TILE), py.div_euclid(TILE), [left, top, right, y]));
        dry && !walled && !self.in_the_way(left, right, top, y)
    }

    /// The fishing zone for a cast from `from` to `to`, `None` if not allowed.
    pub fn cast_zone(&self, from: (i32, i32), to: (i32, i32)) -> Option<u8> {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        if dx * dx + dy * dy > CAST_RANGE * CAST_RANGE {
            return None;
        }
        self.tile_at(to.0, to.1).zone()
    }

    /// The chapter of the fish book whose fish like this water most. On an
    /// isle it is the first one, whatever swims there.
    pub fn home(&self, x: i32, y: i32) -> u8 {
        if !self.is_lake() {
            return 0;
        }
        let far = |&&(_, tx, ty): &&(u8, i32, i32)| (tx * TILE + 8 - x).pow(2) + (ty * TILE + 8 - y).pow(2);
        HOMES.iter().min_by_key(far).map_or(0, |h| h.0)
    }

    fn shape_terrain(&mut self) {
        for y in 0..H {
            for x in 0..W {
                let Shape { lake, island, edge } = shape(x, y);
                let wobble = noise(x, y, 4, 7) - 0.5;
                let tile = if edge > 1.0 {
                    Tile::Void
                } else if island < 0.55 {
                    Tile::Moss
                } else if island < 1.0 {
                    Tile::Sand
                } else if lake < 0.62 && island > 1.9 {
                    Tile::Deep
                } else if lake < 1.0 {
                    if x < 44 && noise(x, y, 6, 5) > 0.55 { Tile::Reeds } else { Tile::Shallow }
                } else if lake < 1.14 {
                    Tile::Sand
                } else if GLADES.iter().any(|g| {
                    (g.0 - x as f32 - 0.5).hypot(g.1 - y as f32 - 0.5) < g.2 + wobble * 3.0
                }) {
                    Tile::Bloom
                } else {
                    Tile::Moss
                };
                self.set(x, y, tile);
            }
        }
    }

    /// Turns the ways into discs of stone and marks their tiles.
    fn lay_paths(&mut self) {
        for (points, half) in WAYS {
            let at = |i: usize| points[i.min(points.len() - 1)];
            for i in 0..points.len() - 1 {
                // A Catmull-Rom curve from point `i` to the next.
                let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
                let curve = |a: f32, b: f32, c: f32, d: f32, t: f32| {
                    b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
                };
                let steps = ((c.0 - b.0).abs().max((c.1 - b.1).abs()) * 5.0) as i32 + 1;
                for n in 0..=steps {
                    let t = n as f32 / steps as f32;
                    let (x, y) = (curve(a.0, b.0, c.0, d.0, t), curve(a.1, b.1, c.1, d.1, t));
                    let wide = half + (noise((x * 9.0) as i32, (y * 9.0) as i32, 40, 6) - 0.5) * 0.36;
                    self.paving.push((x * TILE as f32, y * TILE as f32, wide * TILE as f32));
                }
            }
        }
        self.paving.extend(PLAZAS.map(|(x, y, r)| (x * TILE as f32, y * TILE as f32, r * TILE as f32)));
        for ty in 0..H {
            for tx in 0..W {
                let (x, y) = ((tx * TILE + 8) as f32, (ty * TILE + 8) as f32);
                let paved = self.paving.iter().any(|p| (p.0 - x).hypot(p.1 - y) < p.2);
                if paved && matches!(self.tile(tx, ty), Tile::Moss | Tile::Bloom | Tile::Sand) {
                    self.set(tx, ty, Tile::Path);
                }
            }
        }
    }

    fn lay_docks(&mut self) {
        // South dock with a wide end.
        let shore = (0..PATH_Y).rev().find(|&y| self.tile(DOCK_X, y).is_water()).unwrap_or(50);
        for x in DOCK_X..=DOCK_X + 1 {
            for y in shore - 9..=shore + 1 {
                self.set(x, y, Tile::Dock);
            }
        }
        for x in DOCK_X - 3..=DOCK_X + 4 {
            self.set(x, shore - 9, Tile::Dock);
            self.set(x, shore - 10, Tile::Dock);
        }

        // West boardwalk into the reeds.
        let west = (0..W).find(|&x| self.tile(x, 34).is_water()).unwrap_or(15);
        for x in west - 1..west + 8 {
            self.set(x, 34, Tile::Dock);
            self.set(x, 35, Tile::Dock);
        }

        // East bridge to the island.
        let east = (0..W).rev().find(|&x| self.tile(x, ISLAND.1).is_water()).unwrap_or(80);
        let mut x = east + 1;
        while x > ISLAND.0 && (x == east + 1 || self.tile(x, ISLAND.1).is_water()) {
            self.set(x, ISLAND.1, Tile::Dock);
            self.set(x, ISLAND.1 + 1, Tile::Dock);
            x -= 1;
        }
    }

    fn put(&mut self, kind: Prop, look: u8, flip: bool, x: i32, y: i32) {
        self.objects.push(Object { kind, look, flip, x, y, id: 0, fish: NO_FISH });
    }

    /// Every bigger thing has its place, chosen by hand.
    fn place(&mut self) {
        for &(kind, look, flip, tx, ty) in PLACES {
            let at = |tiles: f32| (tiles * TILE as f32).round() as i32;
            self.put(kind, look, flip, at(tx), at(ty));
        }
        // Light for the night fishers at the far corners of the south dock,
        // behind the pups that sit there.
        let end = (0..PATH_Y).find(|&y| self.tile(DOCK_X, y) == Tile::Dock).unwrap_or(40);
        for x in [(DOCK_X - 3) * TILE + 4, (DOCK_X + 5) * TILE - 5] {
            self.put(Prop::Lantern, 0, false, x, end * TILE + 5);
        }
    }

    /// Grass and flowers around the feet of everything that grows, so that
    /// nothing stands on bare ground.
    fn grow(&mut self) {
        let placed = self.objects.clone();
        for o in &placed {
            let (count, reach) = match (o.kind, o.look % SIZES) {
                (Prop::CloudTree | Prop::BoneTree, size) => (1 + size as i32, 9 + size as i32 * 5),
                (Prop::Willow, _) => (3, 24),
                (Prop::Mushroom, LARGE) => (3, 22),
                (Prop::Crystal, size) if size > SMALL => (2, 22),
                (Prop::Spiral, _) => (2, 12),
                (Prop::Watcher, _) => (1, 14),
                (Prop::Rock, _) => (1, 16),
                (Prop::Skull, _) => (2, 34),
                (Prop::Sleeper, _) => (5, 78),
                _ => continue,
            };
            for n in 0..count {
                let r = hash(o.x + n * 31, o.y, 14);
                let side = if n % 2 == 0 { 1 } else { -1 };
                let x = o.x + side * (reach + (r % 7) as i32 - 3);
                let y = o.y + (r >> 8) as i32 % 9 - 3;
                let wild = [(0, 0), (-8, 2), (8, 2), (0, -8)].iter().all(|&(dx, dy)| {
                    matches!(self.tile_at(x + dx, y + dy), Tile::Moss | Tile::Bloom)
                });
                let free = placed.iter().all(|p| (p.x - x).abs() > 7 || (p.y - y).abs() > 5);
                if wild && free {
                    let cold = warmth(x / TILE, y / TILE) < 0.5;
                    let look = (r >> 16) as u8 % 4 + if cold { 4 } else { 0 };
                    self.put(Prop::Tuft, look, r >> 20 & 1 == 1, x, y);
                }
            }
        }
        // Loose drifts of the same grass through the meadows.
        for ty in 1..H {
            for tx in 1..W {
                let r = hash(tx, ty, 15);
                let drift = self.tile(tx, ty) == Tile::Bloom && noise(tx, ty, 4, 16) > 0.56 && r % 3 == 0;
                let (x, y) = (tx * TILE + 3 + (r >> 8) as i32 % 10, ty * TILE + 6 + (r >> 12) as i32 % 9);
                let free = placed.iter().all(|p| (p.x - x).abs() > 14 || (p.y - y).abs() > 10);
                let dry = (-1..=1).all(|dx| matches!(self.tile(tx + dx, ty), Tile::Bloom | Tile::Moss));
                if drift && free && dry {
                    // One kind of plant to a drift.
                    let kind = (noise(tx, ty, 6, 17) * 4.0) as u8 % 4;
                    let cold = warmth(tx, ty) < 0.5;
                    self.put(Prop::Tuft, kind + if cold { 4 } else { 0 }, r >> 20 & 1 == 1, x, y);
                }
            }
        }
    }
}

/// What stands where: kind, look, mirrored, and the place in tiles.
#[rustfmt::skip]
const PLACES: &[(Prop, u8, bool, f32, f32)] = {
    use Prop::*;
    &[
        // The way to the dock: two ferns bow to each other over it.
        (Spiral, look(MINT, LARGE), false, 45.4, 57.4),
        (Spiral, look(MINT, LARGE), true, 50.3, 57.4),
        (Lantern, 0, false, 45.3, 62.0),
        (Sign, 0, false, 50.6, 62.2),
        (PaperBoat, 0, false, 55.6, 50.4),

        // The grove between the sleeper and the dock, tall in the middle.
        (CloudTree, look(CORAL, LARGE), false, 36.6, 58.0),
        (CloudTree, look(APRICOT, MEDIUM), false, 40.2, 57.0),
        (CloudTree, look(CORAL, SMALL), true, 33.4, 57.2),
        (Bush, look(APRICOT, MEDIUM), false, 38.6, 59.3),
        (Bush, look(CORAL, SMALL), false, 34.6, 59.4),
        (Mushroom, look(CORAL, SMALL), false, 41.6, 58.8),
        (Rock, 0, false, 32.2, 59.0),

        // The sleeper and the garden.
        (Sleeper, 0, false, 28.5, 63.0),
        (CloudTree, look(APRICOT, LARGE), true, 27.8, 56.4),
        (CloudTree, look(CORAL, MEDIUM), false, 31.6, 55.2),
        (Bush, look(CORAL, MEDIUM), false, 24.4, 56.6),
        (Bush, look(APRICOT, MEDIUM), true, 34.4, 62.8),
        (Mushroom, look(CORAL, MEDIUM), false, 35.8, 62.4),
        (Mushroom, look(CORAL, SMALL), true, 36.8, 63.0),
        (Lantern, 1, false, 33.2, 66.6),
        (Lantern, 1, false, 23.0, 64.2),

        // A seat on the southern edge, looking out into the sky.
        (MoonBench, 0, false, 41.0, 68.6),
        (Lantern, 0, false, 43.4, 68.4),
        (Bush, look(LILAC, MEDIUM), false, 38.6, 69.0),
        (Bush, look(CORAL, SMALL), true, 37.0, 69.4),

        // The fire, sheltered by a half circle of trees.
        (Fire, 0, false, 63.5, 62.3),
        (MoonBench, 0, false, 63.5, 60.4),
        (Cushion, 2, false, 61.2, 62.1),
        (Cushion, 1, false, 65.8, 62.0),
        (Cushion, 0, false, 62.2, 64.0),
        (Cushion, 3, false, 64.9, 63.9),
        (CloudTree, look(CORAL, LARGE), true, 60.4, 57.2),
        (CloudTree, look(APRICOT, LARGE), false, 66.6, 56.8),
        (CloudTree, look(APRICOT, MEDIUM), true, 57.0, 58.6),
        (CloudTree, look(CORAL, MEDIUM), false, 70.2, 57.8),
        (Bush, look(CORAL, MEDIUM), false, 63.4, 57.6),
        (Bush, look(APRICOT, SMALL), false, 58.8, 59.4),
        (Bush, look(LILAC, SMALL), true, 68.6, 58.4),
        (Lantern, 0, false, 59.2, 60.6),
        (Lantern, 0, false, 68.2, 63.4),
        (Rock, 1, false, 58.2, 66.6),

        // The mushroom hollow in the west.
        (Mushroom, look(LILAC, LARGE), false, 9.4, 46.4),
        (Mushroom, look(LILAC, MEDIUM), true, 11.9, 47.6),
        (Mushroom, look(CORAL, MEDIUM), false, 7.0, 48.2),
        (Mushroom, look(LILAC, SMALL), false, 10.4, 49.0),
        (Mushroom, look(CORAL, SMALL), true, 8.6, 50.2),
        (Rock, 0, true, 12.2, 44.2),
        (Lantern, 0, false, 16.8, 46.4),
        (Bush, look(LILAC, MEDIUM), false, 12.0, 53.6),
        (CloudTree, look(LILAC, MEDIUM), false, 10.6, 55.8),
        (CloudTree, look(CORAL, SMALL), false, 13.4, 57.0),

        // Willows over the reeds.
        (Willow, 0, false, 17.2, 39.4),
        (Willow, 0, true, 21.6, 46.6),
        (Rock, 1, false, 20.0, 47.0),
        (Lantern, 0, false, 12.2, 34.0),
        (CloudTree, look(MINT, SMALL), false, 25.6, 50.6),
        (Bush, look(MINT, MEDIUM), false, 27.4, 51.4),
        (Rock, 0, false, 24.0, 51.6),
        (CloudTree, look(MINT, LARGE), false, 8.0, 37.0),
        (CloudTree, look(MINT, SMALL), true, 10.6, 38.0),
        (Bush, look(MINT, MEDIUM), false, 7.4, 39.0),

        // Where the warm side ends: lilac trees, then the first bare ones.
        (CloudTree, look(LILAC, LARGE), false, 11.4, 26.4),
        (CloudTree, look(LILAC, MEDIUM), true, 13.0, 23.2),
        (Bush, look(LILAC, MEDIUM), false, 9.4, 28.0),
        (Bush, look(LILAC, SMALL), false, 13.0, 27.8),
        (Lantern, 3, false, 21.6, 22.0),
        (BoneTree, MEDIUM, false, 20.4, 13.8),
        (BoneTree, SMALL, true, 19.2, 16.4),
        (Crystal, look(1, SMALL), false, 22.6, 14.6),

        // The door at the far end, between crystals.
        (Door, 0, false, 36.4, 9.4),
        (Crystal, look(1, LARGE), false, 32.6, 9.2),
        (Crystal, look(1, SMALL), true, 34.0, 9.8),
        (Crystal, look(0, MEDIUM), true, 40.0, 9.0),
        (Lantern, 3, false, 39.6, 13.6),

        // A bare grove on the northern edge.
        (BoneTree, LARGE, false, 46.0, 7.6),
        (BoneTree, MEDIUM, true, 49.8, 6.6),
        (BoneTree, SMALL, false, 43.6, 8.8),
        (Bush, look(SNOW, MEDIUM), false, 47.8, 8.4),
        (Bush, look(SNOW, SMALL), true, 51.6, 7.8),
        (Rock, 2, false, 44.8, 9.0),
        (Lantern, 2, false, 53.0, 8.8),

        (Bush, look(SNOW, MEDIUM), true, 57.2, 13.6),
        (Crystal, look(0, SMALL), false, 59.0, 13.4),

        // The stairs that lead to a seat in the sky.
        (Stairs, 0, false, 56.6, 8.4),
        (Islet, 7, false, 66.4, 3.2),

        // The crystal corner in the north-east.
        (Crystal, look(0, LARGE), false, 80.4, 15.6),
        (Crystal, look(1, MEDIUM), false, 82.6, 17.4),
        (Crystal, look(0, SMALL), true, 78.8, 14.0),
        (Bush, look(SNOW, MEDIUM), true, 83.6, 19.4),
        (Lantern, 2, false, 73.0, 16.6),
        (Spiral, look(SNOW, MEDIUM), false, 69.6, 10.2),
        (Spiral, look(SNOW, SMALL), true, 67.6, 9.7),

        // By the bridge.
        (BoneTree, LARGE, true, 88.6, 26.0),
        (BoneTree, SMALL, false, 87.0, 28.4),
        (Bush, look(SNOW, SMALL), false, 89.6, 27.4),
        (Lantern, 2, false, 81.6, 27.4),
        (Lantern, 2, false, 81.6, 31.6),

        // The way through the bones of a star whale.
        (Skull, 0, false, 89.2, 32.0),
        (Rib, 0, false, 85.7, 36.6),
        (Rib, 1, false, 85.5, 39.4),
        (Rib, 2, false, 85.2, 42.2),
        (Rib, 3, false, 84.6, 45.0),
        (Rock, 2, true, 89.4, 41.0),
        (Bush, look(SNOW, SMALL), true, 88.6, 46.6),

        // The circle of watchers.
        (Watcher, 0, false, 73.6, 46.2),
        (Watcher, 1, false, 77.4, 47.6),
        (Watcher, 2, true, 70.0, 47.8),
        (Watcher, 3, false, 68.9, 51.2),
        (Watcher, 2, false, 71.4, 54.4),
        (Crystal, look(1, SMALL), false, 75.6, 54.4),

        // Lilac trees lead back to the warm side.
        (CloudTree, look(LILAC, LARGE), true, 82.2, 57.4),
        (CloudTree, look(LILAC, MEDIUM), false, 85.4, 54.6),
        (Bush, look(LILAC, MEDIUM), true, 79.6, 58.8),
        (Bush, look(LILAC, SMALL), false, 84.0, 58.6),
        (CloudTree, look(LILAC, SMALL), false, 77.4, 60.6),
        (Lantern, 3, false, 80.2, 49.2),

        // The moon tree has the island to itself.
        (MoonTree, 0, false, 60.0, 28.2),
        (MoonBench, 0, false, 62.4, 28.6),

        // Small islands adrift.
        (Islet, 0, false, 7.0, 65.0),
        (Islet, 2, true, 14.0, 69.6),
        (Islet, 3, false, 5.4, 12.0),
        (Islet, 2, false, 11.6, 6.0),
        (Islet, 1, false, 89.6, 65.4),
        (Islet, 2, true, 81.8, 69.8),
        (Islet, 4, false, 91.6, 8.4),
        (Islet, 6, false, 85.6, 4.4),
        (Islet, 5, false, 24.0, 4.8),
    ]
};

#[cfg(test)]
mod tests {
    use super::*;

    /// Every 4-pixel step reachable from the spawn.
    fn reachable(map: &Map) -> Vec<bool> {
        const S: i32 = 4;
        let (w, h) = (W * TILE / S, H * TILE / S);
        let mut seen = vec![false; (w * h) as usize];
        let mut todo = vec![(map.spawn.0 / S, map.spawn.1 / S)];
        while let Some((x, y)) = todo.pop() {
            if !(0..w).contains(&x) || !(0..h).contains(&y) || seen[(y * w + x) as usize] {
                continue;
            }
            if !map.walkable(x * S, y * S) {
                continue;
            }
            seen[(y * w + x) as usize] = true;
            todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
        seen
    }

    #[test]
    fn only_things_near_the_feet_are_in_the_way() {
        let map = Map::lake();
        assert!(map.objects.iter().all(|o| o.kind.solid(o.look).is_none_or(|s| s.1 <= TALLEST)));
        for item in crate::isle::ITEMS.iter() {
            if let crate::isle::Make::Thing(kind) = item.make {
                assert!((0..=u8::MAX).all(|look| kind.solid(look).is_none_or(|s| s.1 <= TALLEST)), "{}", item.name);
            }
        }
        for y in (0..H * TILE).step_by(3) {
            for x in (0..W * TILE).step_by(3) {
                let (left, right, top) = (x - 4, x + 4, y - 3);
                let any = map.objects.iter().any(|o| {
                    o.kind.solid(o.look).is_some_and(|(half, height)| {
                        right > o.x - half && left < o.x + half && y > o.y - height && top < o.y
                    })
                });
                assert_eq!(map.in_the_way(left, right, top, y), any, "{x} {y}");
            }
        }
    }

    #[test]
    fn all_water_kinds_can_be_fished_from_reachable_land() {
        let map = Map::lake();
        assert!(map.walkable(map.spawn.0, map.spawn.1), "spawn is blocked");
        let seen = reachable(&map);
        let w = W * TILE / 4;
        let mut spots = [0; 3];
        for (i, _) in seen.iter().enumerate().filter(|(_, s)| **s) {
            let from = (i as i32 % w * 4, i as i32 / w * 4);
            for (dx, dy) in [(64, 0), (-64, 0), (0, 64), (0, -64)] {
                match map.cast_zone(from, (from.0 + dx, from.1 + dy)) {
                    Some(zone::SHORE) => spots[0] += 1,
                    Some(zone::REEDS) => spots[1] += 1,
                    Some(zone::DEEP) => spots[2] += 1,
                    _ => {}
                }
            }
        }
        assert!(spots.iter().all(|&n| n > 100), "shore, reeds, deep: {spots:?}");
    }

    #[test]
    fn every_home_water_can_be_fished() {
        let map = Map::lake();
        let seen = reachable(&map);
        let w = W * TILE / 4;
        let mut tiles = std::collections::HashMap::new();
        for ty in 0..H {
            for tx in 0..W {
                let (x, y) = (tx * TILE + 8, ty * TILE + 8);
                let Some(zone) = map.tile(tx, ty).zone() else { continue };
                let near = seen.iter().enumerate().any(|(i, s)| {
                    *s && map.cast_zone((i as i32 % w * 4, i as i32 / w * 4), (x, y)).is_some()
                });
                if near {
                    *tiles.entry(map.home(x, y)).or_insert([0; 3])
                        .get_mut(zone.trailing_zeros() as usize).unwrap() += 1;
                }
            }
        }
        for home in [0, 1, 2, 3, 4, 5, 6, 7, 9] {
            let all = tiles.get(&home).copied().unwrap_or_default();
            println!("chapter {home}: shore, reeds, deep {all:?}");
            assert!(all.iter().sum::<i32>() >= 25, "chapter {home} has only {all:?} tiles");
        }
    }

    #[test]
    fn landmarks_are_reachable() {
        let map = Map::lake();
        let seen = reachable(&map);
        let w = W * TILE / 4;
        let near = |x: i32, y: i32| {
            (-5..=5).any(|dy| {
                (-5..=5).any(|dx| {
                    let (gx, gy) = (x / 4 + dx, y / 4 + dy);
                    seen.get((gy * w + gx) as usize).copied().unwrap_or(false)
                })
            })
        };
        for o in &map.objects {
            if matches!(
                o.kind,
                Prop::Fire | Prop::MoonBench | Prop::Cushion | Prop::MoonTree | Prop::Door
                    | Prop::Stairs | Prop::Rib | Prop::Lantern | Prop::Watcher
            ) {
                assert!(near(o.x, o.y), "cannot reach {:?} at {},{}", o.kind, o.x, o.y);
            }
        }
        let door = map.objects.iter().find(|o| o.kind == Prop::Sleeper).expect("no sleeper");
        assert!(near(door.x, door.y + 16), "cannot reach the sleeper");
    }

    #[test]
    fn casting_needs_water_in_range() {
        let map = Map::lake();
        let (x, y) = map.spawn;
        assert_eq!(map.cast_zone((x, y), (x, y)), None);
        assert_eq!(map.cast_zone((x, y), (48 * TILE, 33 * TILE)), None, "out of range");
    }

    /// Prints the map: cargo test -p pup-shared print_map -- --ignored --nocapture
    #[test]
    #[ignore]
    fn print_map() {
        let map = Map::lake();
        for ty in 0..H {
            let row: String = (0..W)
                .map(|tx| {
                    let here = map.objects.iter().find(|o| {
                        o.x.div_euclid(TILE) == tx && (o.y - 1).div_euclid(TILE) == ty
                    });
                    match (here.map(|o| o.kind), map.tile(tx, ty)) {
                        (Some(Prop::CloudTree | Prop::Willow | Prop::Mushroom), _) => 'T',
                        (Some(Prop::BoneTree | Prop::Crystal), _) => 'Y',
                        (Some(Prop::Tuft | Prop::Rock | Prop::Bush), _) => 'o',
                        (Some(Prop::Watcher), _) => '@',
                        (Some(_), _) => 'x',
                        (_, Tile::Void) => ' ',
                        (_, Tile::Moss) => '.',
                        (_, Tile::Bloom) => ',',
                        (_, Tile::Sand) => ':',
                        (_, Tile::Path) => '#',
                        (_, Tile::Dock) => '=',
                        (_, Tile::Shallow) => '-',
                        (_, Tile::Reeds) => '|',
                        (_, Tile::Deep) => '~',
                        _ => '?',
                    }
                })
                .collect();
            println!("{row}");
        }
    }
}
