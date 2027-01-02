//! The dreaming lakes: three islands adrift in one sky, with bridges between
//! them. Generated from code, and it must come out identical on the server
//! and in the browser, so it only uses integer maths and basic f32 operations
//! (no sin, pow or similar, which may differ between platforms).

pub mod land;
mod magic;
mod nature;
pub mod third;

use crate::fish::zone;
use crate::isle::{self, Isle, NO_FISH, Part, WALLS};
use crate::room;
use land::{Bridge, REALMS, Realm, Shape, realm};
pub use land::shape;

pub const TILE: i32 = 16;
/// Columns and rows of the lake.
pub const W: i32 = 158;
/// Below the islands there is room for the rock that hangs there.
pub const H: i32 = 142;
/// How far a line can be cast, in pixels.
pub const CAST_RANGE: i32 = 88;
/// How far from where it cast a pup can step without pulling the line in. A
/// key that is only touched must not end the fishing.
pub const CAST_GIVE: i32 = 24;

/// Whether the line of a pup that cast at `stood` stays out when it is at `at`.
pub fn keeps_line(stood: (u16, u16), at: (u16, u16)) -> bool {
    let (dx, dy) = (stood.0 as i32 - at.0 as i32, stood.1 as i32 - at.1 as i32);
    dx.abs().max(dy.abs()) <= CAST_GIVE && dx * dx + dy * dy <= CAST_GIVE * CAST_GIVE
}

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
    /// At the ends of the bridges between the islands.
    Post,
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
    // Only in the harbour
    /// The tailor, the rod maker, the toy shop, home and garden, the tea house.
    Shop,
    BellTower,
    /// Lanterns on a line between two roofs, high over everybody.
    LanternLine,
    Rowboat,
    TeaTable,
    Boathouse,
    /// A pelican who lends the boats. Its looks are what he does just now.
    Boatkeeper,
    Lighthouse,
    /// A lantern that floats on the lake.
    WaterLight,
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

pub(super) const fn look(colour: u8, size: u8) -> u8 {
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
            Prop::Shop => Some(([42, 36, 43, 46, 50][look as usize % 5], 52)),
            Prop::BellTower => Some((24, 34)),
            Prop::TeaTable => Some((11, 5)),
            Prop::Boathouse => Some((31, 24)),
            Prop::Boatkeeper => Some((11, 6)),
            Prop::Lighthouse => Some((17, 11)),
            Prop::Lantern | Prop::Post | Prop::Sign => Some((2, 3)),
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
            | Prop::Arch | Prop::LanternLine | Prop::Rowboat | Prop::WaterLight => None,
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
    /// Columns and rows: `W` x `H` at the lake, and fewer on an isle.
    pub w: i32,
    pub h: i32,
    tiles: Vec<Tile>,
    /// Rows in `isle::WALLS` or `isle::NO_WALL`, for every tile. Empty at the
    /// lake, which has no walls.
    walls: Vec<u8>,
    /// How warm all of an isle is. At the lake every island has its climate.
    warm: Option<f32>,
    /// It is the inside of this shop, see `room::ROOMS`.
    room: Option<u8>,
    /// Sorted from back to front.
    pub objects: Vec<Object>,
    pub spawn: (i32, i32),
    /// The stone paths as overlapping discs: middle and radius in pixels.
    pub paving: Vec<(f32, f32, f32)>,
    /// Only at the lake.
    pub bridges: Vec<Bridge>,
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

/// Where the islands are, for everything that is told in their coordinates.
pub const NATURE: (i32, i32) = nature::ISLAND.at;
pub const MAGIC: (i32, i32) = magic::ISLAND.at;

/// The left one of the two columns of the big dock.
const DOCK_X: i32 = NATURE.0 + 47;
/// The upper one of the two rows of the boardwalk.
pub const PIER_Y: i32 = NATURE.1 + 34;

/// Whether a pixel belongs to a plot for a building.
pub fn built_on(x: i32, y: i32) -> bool {
    let at = |v: i32, by: i32| v as f32 / TILE as f32 - by as f32;
    let (x, y) = (at(x, third::ISLAND.at.0), at(y, third::ISLAND.at.1));
    third::SITES.iter().any(|s| s.holds(x, y))
}

/// The most that `Prop::solid` says about how far back a thing reaches.
const TALLEST: i32 = 52;

impl Map {
    pub fn lake() -> Self {
        let mut map = Map {
            w: W,
            h: H,
            tiles: vec![Tile::Void; (W * H) as usize],
            walls: Vec::new(),
            warm: None,
            room: None,
            objects: Vec::new(),
            spawn: ((DOCK_X + 1) * TILE, (NATURE.1 + 55) * TILE + 8),
            paving: Vec::new(),
            bridges: land::bridges(),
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
    pub fn of_isle(own: &Isle, seed: u32) -> Self {
        let (w, h) = (isle::W, isle::H);
        let all = || (0..w * h).map(|i| (i % w, i / w));
        let mut map = Map {
            w,
            h,
            tiles: all().map(|(x, y)| own.tile(x, y)).collect(),
            walls: all().map(|(x, y)| own.wall(x, y).unwrap_or(isle::NO_WALL)).collect(),
            warm: Some(isle::CLIMATES[own.climate as usize].1),
            room: None,
            objects: Vec::new(),
            spawn: own.spawn(),
            paving: Vec::new(),
            bridges: Vec::new(),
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
        for t in &own.things {
            if let Some(kind) = t.kind() {
                map.objects.push(Object { kind, look: t.look, flip: t.flip, x: t.x as i32, y: t.y as i32, id: t.id, fish: t.fish });
            }
        }
        map.put(Prop::Door, 0, false, own.door.0 as i32, own.door.1 as i32);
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

    /// The inside of a shop. Whatever is in the way is no floor at all.
    pub fn of_room(shop: u8) -> Self {
        let room = room::ROOMS[shop as usize % room::ROOMS.len()];
        let tile = |c: u8| if c == b'.' { Tile::Boards(0) } else { Tile::Void };
        let mut map = Map {
            w: room.plan[0].len() as i32,
            h: room.plan.len() as i32,
            tiles: room.plan.iter().flat_map(|row| row.bytes().map(tile)).collect(),
            walls: Vec::new(),
            warm: Some(third::WARMTH),
            room: Some(shop),
            objects: Vec::new(),
            spawn: room::px(room.door),
            paving: Vec::new(),
            bridges: Vec::new(),
        };
        for &seat in room.seats {
            let (x, y) = room::px(seat);
            map.put(Prop::Cushion, 0, false, x, y + Prop::Cushion.seat().map_or(0, |s| s.up));
        }
        map.objects.sort_by_key(|o| (o.y, o.x));
        map
    }

    /// The shop whose inside this is.
    pub fn room(&self) -> Option<u8> {
        self.room
    }

    pub fn is_lake(&self) -> bool {
        self.warm.is_none()
    }

    /// 1.0 where it is warm to 0.0 where it is cold.
    pub fn warmth(&self, tx: i32, ty: i32) -> f32 {
        self.warm.unwrap_or_else(|| realm(tx, ty).warmth())
    }

    /// The row in `isle::WALLS` of the wall on a tile.
    pub fn wall(&self, tx: i32, ty: i32) -> Option<u8> {
        if !self.has(tx, ty) {
            return None;
        }
        self.walls.get((ty * self.w + tx) as usize).copied().filter(|w| (*w as usize) < WALLS.len())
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

    fn has(&self, tx: i32, ty: i32) -> bool {
        (0..self.w).contains(&tx) && (0..self.h).contains(&ty)
    }

    pub fn tile(&self, tx: i32, ty: i32) -> Tile {
        if self.has(tx, ty) { self.tiles[(ty * self.w + tx) as usize] } else { Tile::Void }
    }

    pub fn tile_at(&self, x: i32, y: i32) -> Tile {
        self.tile(x.div_euclid(TILE), y.div_euclid(TILE))
    }

    fn set(&mut self, tx: i32, ty: i32, tile: Tile) {
        if self.has(tx, ty) {
            self.tiles[(ty * self.w + tx) as usize] = tile;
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
        // A room has its walls where it ends.
        let at_edge = left < TILE || right >= (self.w - 1) * TILE || top < 2 * TILE || y >= (self.h - 1) * TILE;
        if at_edge && self.room.is_none() {
            return false;
        }
        // The middle as well, because there are gaps between the slanted edge of
        // a bridge and the land that feet would fit over.
        let dry = [(left, y), (right, y), (left, top), (right, top), (x, y)]
            .iter()
            .all(|&(px, py)| {
                let tile = self.tile_at(px, py);
                !tile.is_water() && tile != Tile::Void || self.on_bridge(px, py)
            });
        let walled = !self.walls.is_empty()
            && [(left, y), (right, y), (left, top), (right, top)]
                .iter()
                .any(|&(px, py)| self.hits_wall(px.div_euclid(TILE), py.div_euclid(TILE), [left, top, right, y]));
        dry && !walled && !self.in_the_way(left, right, top, y)
    }

    /// Whether the planks of a bridge are there.
    pub fn on_bridge(&self, x: i32, y: i32) -> bool {
        self.bridges.iter().any(|b| b.holds(x, y))
    }

    /// The fishing zone for a cast from `from` to `to`, `None` if not allowed.
    pub fn cast_zone(&self, from: (i32, i32), to: (i32, i32)) -> Option<u8> {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        // A browser may ask for any place, also one too far away to be squared.
        if dx.abs().max(dy.abs()) > CAST_RANGE || dx * dx + dy * dy > CAST_RANGE * CAST_RANGE {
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
        let island = self.realm(x, y).island();
        let (x, y) = (x - island.at.0 * TILE, y - island.at.1 * TILE);
        let far = |&&(_, tx, ty): &&(u8, i32, i32)| (tx * TILE + 8 - x).pow(2) + (ty * TILE + 8 - y).pow(2);
        island.homes.iter().min_by_key(far).map_or(0, |h| h.0)
    }

    /// How much there is to catch: 2 in the heart of the harbour lake, which
    /// only boats reach, 1 in its open water, and 0 everywhere else.
    pub fn riches(&self, x: i32, y: i32) -> u8 {
        if !self.is_lake() || self.realm(x, y) != Realm::Third || !self.tile_at(x, y).is_water() {
            return 0;
        }
        let at = |v: i32, by: i32| (v - by * TILE) as f32 / TILE as f32;
        third::riches(at(x, third::ISLAND.at.0), at(y, third::ISLAND.at.1))
    }

    /// Whether the middle of a boat can be there: on the harbour lake, with
    /// water all around it and not below what is built over it.
    pub fn rowable(&self, x: i32, y: i32) -> bool {
        // Half of a boat, and the legs and the shadow of a jetty behind it.
        const HALF: i32 = 17;
        const BEHIND: i32 = 15;
        const BEFORE: i32 = 9;
        self.is_lake()
            && [-HALF, 0, HALF].iter().all(|dx| {
                [-BEHIND, 0, BEFORE].iter().all(|dy| {
                    let (tx, ty) = ((x + dx).div_euclid(TILE), (y + dy).div_euclid(TILE));
                    self.tile(tx, ty).is_water()
                        && realm(tx, ty) == Realm::Third
                        && third::in_lake(tx - third::ISLAND.at.0, ty - third::ISLAND.at.1)
                })
            })
    }

    fn shape_terrain(&mut self) {
        for ty in 0..H {
            for tx in 0..W {
                let (realm, Shape { land, water, beach, deep }) = shape(tx, ty);
                let island = realm.island();
                // In the coordinates of the island, so that it can be moved.
                let (x, y) = (tx - island.at.0, ty - island.at.1);
                let wobble = noise(x, y, 4, 7) - 0.5;
                let tile = if land < 0.0 {
                    Tile::Void
                } else if water > 0.0 {
                    let reeds = match realm {
                        Realm::Nature => x < 44 && noise(x, y, 6, 5) > 0.55,
                        Realm::Magic => false,
                        Realm::Third => third::reedy(x, y) && noise(x, y, 5, 5) < 0.46,
                    };
                    match deep > 0.0 {
                        true => Tile::Deep,
                        _ if reeds => Tile::Reeds,
                        _ => Tile::Shallow,
                    }
                } else if beach > 0.0 {
                    Tile::Sand
                } else if island.glades.iter().any(|g| {
                    (g.0 - x as f32 - 0.5).hypot(g.1 - y as f32 - 0.5) < g.2 + wobble * 3.0
                }) {
                    Tile::Bloom
                } else {
                    Tile::Moss
                };
                self.set(tx, ty, tile);
            }
        }
    }

    /// Turns the ways into discs of stone and marks their tiles.
    fn lay_paths(&mut self) {
        for (island, (points, half)) in REALMS.iter().flat_map(|r| r.island().ways.iter().map(|w| (r.island(), w))) {
            let at = |i: usize| {
                let p = points[i.min(points.len() - 1)];
                (p.0 + island.at.0 as f32, p.1 + island.at.1 as f32)
            };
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
        for island in REALMS.map(Realm::island) {
            let at = |v: f32, by: i32| (v + by as f32) * TILE as f32;
            self.paving.extend(island.plazas.iter().map(|&(x, y, r)| (at(x, island.at.0), at(y, island.at.1), r * TILE as f32)));
        }
        // Every tile with its middle on one of the discs.
        for n in 0..self.paving.len() {
            let (x, y, r) = self.paving[n];
            let tiles = |v: f32| (v - r) as i32 / TILE - 1..=(v + r) as i32 / TILE + 1;
            for (tx, ty) in tiles(y).flat_map(|ty| tiles(x).map(move |tx| (tx, ty))) {
                let paved = (x - (tx * TILE + 8) as f32).hypot(y - (ty * TILE + 8) as f32) < r;
                if paved && matches!(self.tile(tx, ty), Tile::Moss | Tile::Bloom | Tile::Sand) {
                    self.set(tx, ty, Tile::Path);
                }
            }
        }
    }

    fn lay_docks(&mut self) {
        // South dock with a wide end.
        let shore = self.dock_shore();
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
        let west = (0..W).find(|&x| self.tile(x, PIER_Y).is_water()).unwrap_or(15);
        for x in west - 1..west + 8 {
            self.set(x, PIER_Y, Tile::Dock);
            self.set(x, PIER_Y + 1, Tile::Dock);
        }

        // From the east of the cold lake to the small island in it.
        let (left, row) = (MAGIC.0 + magic::ISLET.0, MAGIC.1 + magic::ISLET.1);
        let east = (0..W).rev().find(|&x| self.tile(x, row).is_water()).unwrap_or(left + 16);
        let mut x = east + 1;
        while x > left && (x == east + 1 || self.tile(x, row).is_water()) {
            self.set(x, row, Tile::Dock);
            self.set(x, row + 1, Tile::Dock);
            x -= 1;
        }

        // The quay and its jetty, the terrace of the tea house, and where the way
        // crosses the stream.
        let mut lay = |(x, y): (i32, i32), (wide, long): (i32, i32)| {
            for (dx, dy) in (0..long).flat_map(|dy| (0..wide).map(move |dx| (dx, dy))) {
                self.set(x + dx + third::ISLAND.at.0, y + dy + third::ISLAND.at.1, Tile::Dock);
            }
        };
        for (x, y, wide, long) in third::BOATYARD.into_iter().chain(third::LONG_JETTY) {
            lay((x, y), (wide, long));
        }
        let ((jx, jy, long), (dx, dy, wide), (fx, fy, over)) = (third::JETTY, third::DECK, third::FOOTBRIDGE);
        let (qx, qy, along) = third::QUAY;
        lay((qx, qy), (along, 2));
        lay((jx, jy), (2, long));
        lay((dx, dy), (wide, 3));
        lay((dx, dy - 2), (2, 2));
        lay((fx, fy), (over, 2));
    }

    /// The last row of water where the big dock leaves the land.
    fn dock_shore(&self) -> i32 {
        (0..NATURE.1 + 63).rev().find(|&y| self.tile(DOCK_X, y).is_water()).unwrap_or(NATURE.1 + 50)
    }

    fn put(&mut self, kind: Prop, look: u8, flip: bool, x: i32, y: i32) {
        self.objects.push(Object { kind, look, flip, x, y, id: 0, fish: NO_FISH });
    }

    /// Every bigger thing has its place, chosen by hand.
    fn place(&mut self) {
        for island in REALMS.map(Realm::island) {
            for &(kind, look, flip, tx, ty) in island.places {
                let at = |tiles: f32, by: i32| (tiles * TILE as f32).round() as i32 + by * TILE;
                self.put(kind, look, flip, at(tx, island.at.0), at(ty, island.at.1));
            }
        }
        self.furnish_bridges();
        // Light for the night fishers at the far corners of the south dock,
        // behind the pups that sit there.
        let end = (NATURE.1..H).find(|&y| self.tile(DOCK_X, y) == Tile::Dock).unwrap_or(40);
        for x in [(DOCK_X - 3) * TILE + 4, (DOCK_X + 5) * TILE - 5] {
            self.put(Prop::Lantern, 0, false, x, end * TILE + 5);
        }
        let (x, y, long) = third::JETTY;
        let (x, y) = ((x + third::ISLAND.at.0) * TILE, (y + long + third::ISLAND.at.1) * TILE);
        self.put(Prop::Lantern, 0, false, x + 2 * TILE - 4, y - 9);
    }

    /// A post with a light at every corner of the bridges and beside their
    /// lookouts, and two cushions on each lookout.
    fn furnish_bridges(&mut self) {
        for b in self.bridges.clone() {
            let across = (b.to.0 - b.from.0).abs() > (b.to.1 - b.from.1).abs();
            let looks = 42.0 / b.long();
            for (t, sides) in [(0.0, &[-1.0, 1.0][..]), (0.5 - looks, &[-1.0]), (0.5 + looks, &[-1.0]), (1.0, &[-1.0, 1.0])] {
                for side in sides {
                    let (x, y) = b.point(t, side * (b.half(t) + 2.0));
                    // The lights hang to the outside.
                    let left = if across { t < 0.5 } else { *side < 0.0 };
                    self.put(Prop::Post, b.ends[(t > 0.5) as usize] as u8, left, x.round() as i32, y.round() as i32);
                }
            }
            for (n, look) in [(-1.0, 1), (1.0, 2)] {
                let (x, y) = b.point(0.5 + n * 12.0 / b.long(), if across { -16.0 } else { 19.0 });
                self.put(Prop::Cushion, look, false, x.round() as i32, y.round() as i32);
            }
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
                let free = placed.iter().all(|p| (p.x - x).abs() > 7 || (p.y - y).abs() > 5) && !built_on(x, y);
                let grass = realm(x / TILE, y / TILE).island().grass.filter(|_| wild && free);
                if let Some(first) = grass {
                    let look = first + (r >> 16) as u8 % 4;
                    self.put(Prop::Tuft, look, r >> 20 & 1 == 1, x, y);
                }
            }
        }
        // Loose drifts of the same grass through the meadows.
        for ty in 1..H {
            for tx in 1..W {
                let r = hash(tx, ty, 15);
                if self.tile(tx, ty) != Tile::Bloom || r % 3 != 0 || noise(tx, ty, 4, 16) <= 0.56 {
                    continue;
                }
                let (x, y) = (tx * TILE + 3 + (r >> 8) as i32 % 10, ty * TILE + 6 + (r >> 12) as i32 % 9);
                let free = placed.iter().all(|p| (p.x - x).abs() > 14 || (p.y - y).abs() > 10) && !built_on(x, y);
                let dry = (-1..=1).all(|dx| matches!(self.tile(tx + dx, ty), Tile::Bloom | Tile::Moss));
                let grass = realm(tx, ty).island().grass.filter(|_| free && dry);
                if let Some(first) = grass {
                    // One kind of plant to a drift.
                    let kind = (noise(tx, ty, 6, 17) * 4.0) as u8 % 4;
                    self.put(Prop::Tuft, first + kind, r >> 20 & 1 == 1, x, y);
                }
            }
        }
    }
}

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
        // Rain, chapter 8, has no place of its own.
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
                    | Prop::Stairs | Prop::Rib | Prop::Lantern | Prop::Post | Prop::Watcher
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
        assert_eq!(map.cast_zone((x, y), (48 * TILE, 62 * TILE)), None, "out of range");
    }

    /// From one island to another one only over a bridge, and around all three
    /// even if one of the bridges were gone.
    #[test]
    fn the_islands_are_apart_and_the_bridges_make_a_round() {
        let map = Map::lake();
        let on = |r: Realm| (0..W * H).map(|i| (i % W, i / W)).filter(move |t| realm(t.0, t.1) == r);
        let land = |r: Realm| on(r).filter(|t| map.tile(t.0, t.1) != Tile::Void).collect::<Vec<_>>();
        let islands = REALMS.map(land);
        println!("tiles of nature, magic and the third: {:?}", islands.each_ref().map(Vec::len));
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            let gap = islands[a].iter().flat_map(|p| islands[b].iter().map(move |q| (p.0 - q.0).pow(2) + (p.1 - q.1).pow(2))).min();
            let gap = (gap.unwrap() as f32).sqrt() - 1.0;
            println!("{:?} and {:?}: {gap:.1} tiles of sky", REALMS[a], REALMS[b]);
            assert!(gap >= 6.0);
        }
        let w = W * TILE / 4;
        for gone in 0..=map.bridges.len() {
            let mut map = Map::lake();
            if gone < map.bridges.len() {
                map.bridges.remove(gone);
            }
            let seen = reachable(&map);
            for (r, tiles) in REALMS.iter().zip(&islands) {
                let reached = tiles.iter().filter(|t| seen[((t.1 * 4 + 2) * w + t.0 * 4 + 2) as usize]).count();
                assert!(reached > 300, "only {reached} tiles of {r:?} without bridge {gone}");
            }
        }
    }

    #[test]
    fn two_pups_pass_each_other_on_every_bridge() {
        let map = Map::lake();
        for b in &map.bridges {
            for n in 0..=40 {
                let t = n as f32 / 40.0;
                for side in [-9.0, 0.0, 9.0] {
                    let (x, y) = b.point(t, side);
                    let (back, aside) = b.at(x, y);
                    assert!((back - t).abs() < 0.01 && (aside - side).abs() < 0.5, "{t} {side} became {back} {aside}");
                    assert!(map.walkable(x as i32, y as i32), "stuck at {x} {y} on {:?}", b.ends);
                }
            }
        }
    }

    /// Every plot is free and flat, three pups have room in front of it, and
    /// they can walk there from where they arrive.
    #[test]
    fn there_is_room_for_every_shop() {
        let map = Map::lake();
        let seen = reachable(&map);
        let (ox, oy) = third::ISLAND.at;
        for s in &third::SITES {
            let (x, y) = (((s.front.0 + ox as f32) * TILE as f32) as i32, ((s.front.1 + oy as f32) * TILE as f32) as i32);
            let (half, deep) = ((s.size.0 * TILE as f32) as i32 / 2, (s.size.1 * TILE as f32) as i32);
            for (px, py) in (y - deep..y).step_by(4).flat_map(|py| (x - half..x + half).step_by(4).map(move |px| (px, py))) {
                assert!(matches!(map.tile_at(px, py), Tile::Moss | Tile::Bloom | Tile::Path | Tile::Sand), "{}: {:?} at {px} {py}", s.name, map.tile_at(px, py));
                assert!(!map.on_bridge(px, py), "{}: a bridge", s.name);
            }
            let is_house = |o: &&Object| matches!(o.kind, Prop::Shop | Prop::BellTower);
            for o in map.objects.iter().filter(|o| !is_house(o)) {
                assert!(!built_on(o.x, o.y), "{:?} stands in the {}", o.kind, s.name);
            }
            let house = map.objects.iter().filter(is_house).find(|o| (o.x - x).abs() < 3 && (o.y - y).abs() < 3);
            assert!(house.is_some(), "nothing stands on the place of the {}", s.name);
            for dx in [-26, 0, 26] {
                let (px, py) = (x + dx, y + 18);
                assert!(map.walkable(px, py) && seen[(py / 4 * (W * TILE / 4) + px / 4) as usize], "nobody can stand at {dx} before the {}", s.name);
            }
        }
    }

    /// Whoever walks along the middle of a way in the harbour never has to go
    /// around more than the foot of a lantern.
    #[test]
    fn nothing_blocks_the_ways_of_the_harbour() {
        let map = Map::lake();
        let seen = reachable(&map);
        let free = |x: i32, y: i32| map.walkable(x, y) && seen[(y / 4 * (W * TILE / 4) + x / 4) as usize];
        for &(x, y, r) in map.paving.iter().filter(|p| realm(p.0 as i32 / TILE, p.1 as i32 / TILE) == Realm::Third) {
            let (x, y) = (x as i32, y as i32);
            if map.tile_at(x, y) == Tile::Void || map.tile_at(x, y).is_water() {
                continue;
            }
            assert!([(0, 0), (-8, 0), (8, 0), (0, 8), (0, -8)].iter().any(|d| free(x + d.0, y + d.1)), "blocked at {x} {y}, {r} wide");
        }
    }

    /// Nobody on land casts into the heart of the lake, every boat gets there
    /// from its mooring, and nowhere else are more rare fish.
    #[test]
    fn only_boats_reach_the_heart_of_the_lake() {
        let map = Map::lake();
        let seen = reachable(&map);
        let w = W * TILE / 4;
        let all = || (0..W * H).map(|i| (i % W * TILE + 8, i / W * TILE + 8));
        let heart: Vec<_> = all().filter(|p| map.riches(p.0, p.1) == 2).collect();
        let open = all().filter(|p| map.riches(p.0, p.1) == 1).count();
        let lake = all().filter(|p| map.realm(p.0, p.1) == Realm::Third && map.tile_at(p.0, p.1).is_water()).count();
        println!("tiles of the harbour lake: {lake}, open {open}, heart {}", heart.len());
        assert!(heart.len() > 80 && open > 200);
        let near = (0..).zip(&seen).filter(|(_, s)| **s).map(|(i, _)| (i % w * 4, i / w * 4));
        let near = near.filter(|p| map.realm(p.0, p.1) == Realm::Third).collect::<Vec<_>>();
        let far = heart.iter().flat_map(|a| near.iter().map(move |b| ((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2), *b))).min().unwrap();
        let (far, from) = far;
        println!("from land at {from:?} to its heart: {:.2} tiles", (far as f32).sqrt() / TILE as f32);
        assert!(far > (9 * TILE).pow(2));
        for (x, y) in all().filter(|p| map.riches(p.0, p.1) > 0) {
            assert!(map.realm(x, y) == Realm::Third && map.tile_at(x, y).is_water());
        }

        let (ox, oy) = (third::ISLAND.at.0 as f32, third::ISLAND.at.1 as f32);
        let pixel = |p: (f32, f32)| (((p.0 + ox) * TILE as f32) as i32, ((p.1 + oy) * TILE as f32) as i32);
        for (boat, feet) in third::MOORINGS.map(|m| (pixel(m.0), pixel(m.1))) {
            assert!(map.rowable(boat.0, boat.1), "a boat lies on land: {boat:?}");
            assert!(map.walkable(feet.0, feet.1) && seen[(feet.1 / 4 * w + feet.0 / 4) as usize], "nobody gets to {feet:?}");
            let (mut todo, mut been) = (vec![boat], std::collections::HashSet::new());
            while let Some((x, y)) = todo.pop() {
                if been.insert((x, y)) {
                    todo.extend([(x + 4, y), (x - 4, y), (x, y + 4), (x, y - 4)].into_iter().filter(|p| map.rowable(p.0, p.1)));
                }
            }
            let reached = been.iter().filter(|p| map.riches(p.0, p.1) == 2).count();
            assert!(reached > 80 * 16, "only {reached} places in the heart for the boat at {boat:?}");
        }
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
