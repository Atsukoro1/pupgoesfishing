//! The ground of an isle. Pups paint it tile by tile, and it bends softly
//! around what they painted.
//!
//! It is painted in two steps. First every pixel finds out what it shows: the
//! tiles around it vote, the nearest the most, and the place it asks from is
//! shaken a little, so that no shore follows the grid. Then the pixels get
//! their colours, which depend only on what the pixels around them show. So
//! after a change only the blocks nearby have to be painted again, and they
//! come out as if everything had been.

use super::*;
use crate::theme::of_isle;
use pup_shared::isle::{AREA, CORNER, H, W};
use wide::f32x4;

/// The size of an isle in pixels.
const WORLD_W: i32 = W * TILE;
const WORLD_H: i32 = H * TILE;

/// What a pixel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Kind {
    #[default]
    Sky,
    Water,
    Moss,
    Bloom,
    Sand,
    Path,
    Soil,
    Snow,
    /// Floors and docks. They fill their tiles exactly.
    Laid,
}

impl Kind {
    fn of(tile: Tile) -> Self {
        match tile {
            Tile::Void => Kind::Sky,
            Tile::Shallow | Tile::Reeds | Tile::Deep => Kind::Water,
            Tile::Moss => Kind::Moss,
            Tile::Bloom => Kind::Bloom,
            Tile::Sand => Kind::Sand,
            Tile::Path => Kind::Path,
            Tile::Soil => Kind::Soil,
            Tile::Snow => Kind::Snow,
            Tile::Dock | Tile::Slabs | Tile::Boards(_) | Tile::Checks(_) | Tile::Carpet(_) => Kind::Laid,
        }
    }

    fn is_green(self) -> bool {
        matches!(self, Kind::Moss | Kind::Bloom)
    }

    /// Natural ground.
    fn is_wild(self) -> bool {
        !matches!(self, Kind::Sky | Kind::Water | Kind::Laid)
    }
}

/// Some kinds of ground, one bit for each.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Kinds(u16);

impl Kinds {
    fn just(kind: Kind) -> Self {
        Kinds(1 << kind as u16)
    }

    fn with(self, more: Kinds) -> Self {
        Kinds(self.0 | more.0)
    }

    fn has(self, kind: Kind) -> bool {
        self.0 & Kinds::just(kind).0 != 0
    }

    fn is_one(self) -> bool {
        self.0.count_ones() == 1
    }
}

/// What the pixels around a tile have to know about it.
#[derive(Clone, Copy, PartialEq)]
struct Cell {
    tile: Tile,
    kind: Kind,
    /// Water with water all around it.
    inner: bool,
    votes: Votes,
}

impl Cell {
    const SKY: Cell = Cell { tile: Tile::Void, kind: Kind::Sky, inner: false, votes: Votes::SKY };
}

/// What a tile votes for. Tiles that are alone count more, or they would vanish.
#[derive(Clone, Copy, Default, PartialEq)]
struct Votes {
    /// Sky or land, then water or dry land.
    first: f32x4,
    /// Kinds of dry land: moss or meadow, sand, path and soil.
    dry: f32x4,
    /// Snow, and meadow (above 0) or moss (below 0).
    more: f32x4,
    /// Far from the shore, deep, and shallow.
    wet: f32x4,
}

impl Votes {
    const SKY: Votes =
        Votes { first: f32x4::from_array([1.0, 0.0, 0.0, 0.0]), dry: f32x4::ZERO, more: f32x4::ZERO, wet: f32x4::ZERO };
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Spot {
    kind: Kind,
    /// Of water, as in `Ground::depth`.
    depth: u8,
}

pub(super) struct Plan {
    cells: Vec<Cell>,
    spots: Vec<Spot>,
    /// What the pixels of every tile show.
    seen: Vec<Kinds>,
    /// The trees and bushes that petals fall from.
    trees: Vec<Object>,
    /// From frosty 0.0 to golden 1.0.
    climate: f32,
}

/// Some tiles of the map.
struct Blocks(Vec<bool>);

impl Blocks {
    fn none() -> Self {
        Blocks(vec![false; (W * H) as usize])
    }

    fn has(&self, tx: i32, ty: i32) -> bool {
        on_map(tx, ty) && self.0[(ty * W + tx) as usize]
    }

    fn add(&mut self, tx: i32, ty: i32) {
        if on_map(tx, ty) {
            self.0[(ty * W + tx) as usize] = true;
        }
    }

    fn add_around(&mut self, tx: i32, ty: i32, reach: i32) {
        around(tx, ty, reach).for_each(|(x, y)| self.add(x, y));
    }

    fn all(&self) -> impl Iterator<Item = (i32, i32)> {
        (0..W * H).filter(|&i| self.0[i as usize]).map(|i| (i % W, i / W))
    }

    /// The rectangle of pixels around them.
    fn bounds(&self) -> [i32; 4] {
        let none = [WORLD_W, WORLD_H, 0, 0];
        let [left, top, right, bottom] = self.all().fold(none, |[left, top, right, bottom], (tx, ty)| {
            let (x, y) = (tx * TILE, ty * TILE);
            [left.min(x), top.min(y), right.max(x + TILE), bottom.max(y + TILE)]
        });
        if left < right { [left, top, right, bottom] } else { [0; 4] }
    }
}

fn on_map(tx: i32, ty: i32) -> bool {
    (0..W).contains(&tx) && (0..H).contains(&ty)
}

/// Everything that drops petals.
fn trees(map: &Map) -> Vec<Object> {
    map.objects.iter().filter(|o| petals(o, 0).next().is_some()).copied().collect()
}

fn is_same(a: &Object, b: &Object) -> bool {
    (a.kind, a.look, a.x, a.y) == (b.kind, b.look, b.x, b.y)
}

/// Whether a tile can show anything but sky and hanging rock. The shores of an
/// isle reach a little further out than the tiles that can be painted.
fn may_show(tx: i32, ty: i32) -> bool {
    (-1..=AREA.0).contains(&(tx - CORNER.0)) && (-1..=AREA.1).contains(&(ty - CORNER.1))
}

fn around(tx: i32, ty: i32, reach: i32) -> impl Iterator<Item = (i32, i32)> {
    (-reach..=reach).flat_map(move |dy| (-reach..=reach).map(move |dx| (tx + dx, ty + dy)))
}

/// How many tiles away a tile still decides what a pixel shows.
const REACH: i32 = 3;
/// How many tiles rock hangs down at most.
const ROCK_REACH: i32 = 6;

/// `noise` for the pixels of a tile and some rows around it. Much faster than
/// one by one, because the corners of its cells are only looked up once.
pub(super) fn sheet<const N: usize>(x0: i32, y0: i32, cell: i32, seed: u32) -> [[f32; TILE as usize]; N] {
    let smooth = |v: i32| {
        let t = v.rem_euclid(cell) as f32 / cell as f32;
        t * t * (3.0 - 2.0 * t)
    };
    let first = x0.div_euclid(cell);
    let across: [(usize, f32); TILE as usize] = std::array::from_fn(|n| {
        let x = x0 + n as i32;
        ((x.div_euclid(cell) - first) as usize, smooth(x))
    });
    // Cells are at least 3 pixels wide, so there are at most seven corners.
    let last = across[TILE as usize - 1].0 + 1;
    let row = |gy: i32| -> [f32; TILE as usize] {
        let corner = |n: usize| if n > last { 0.0 } else { (hash(first + n as i32, gy, seed) >> 16) as f32 / 65536.0 };
        let corners: [f32; 7] = std::array::from_fn(corner);
        across.map(|(n, t)| corners[n] + (corners[n + 1] - corners[n]) * t)
    };
    let mut gy = y0.div_euclid(cell);
    let (mut top, mut bottom) = (row(gy), row(gy + 1));
    std::array::from_fn(|n| {
        let y = y0 + n as i32;
        if y.div_euclid(cell) != gy {
            gy += 1;
            (top, bottom) = (bottom, row(gy + 1));
        }
        let t = smooth(y);
        std::array::from_fn(|x| top[x] + (bottom[x] - top[x]) * t)
    })
}

/// How far beside itself every pixel of a tile asks what it shows.
fn bends(tx: i32, ty: i32) -> [[(f32, f32); TILE as usize]; TILE as usize] {
    let (x, y) = (tx * TILE, ty * TILE);
    let one = |seed: u32| {
        let (a, b, c) = (sheet::<16>(x, y, 26, seed), sheet::<16>(x, y, 10, seed + 1), sheet::<16>(x, y, 4, seed + 2));
        move |x: usize, y: usize| (a[y][x] - 0.5) * 6.4 + (b[y][x] - 0.5) * 3.4 + (c[y][x] - 0.5) * 1.5
    };
    let (across, down) = (one(141), one(146));
    std::array::from_fn(|y| std::array::from_fn(|x| (across(x, y), down(x, y))))
}

/// `layer` for the pixels of a tile and the two rows above it.
pub(super) fn layers_of(tx: i32, ty: i32) -> [[u8; TILE as usize]; TILE as usize + 2] {
    let (x, y) = (tx * TILE, ty * TILE - 2);
    let blades: [usize; TILE as usize] = std::array::from_fn(|n| blade(x + n as i32) as usize);
    let (a, b, c) = (sheet::<24>(x, y, 54, 57), sheet::<24>(x, y, 21, 58), sheet::<24>(x, y, 8, 59));
    std::array::from_fn(|row| {
        std::array::from_fn(|x| {
            let y = row + blades[x];
            height_of_moss(a[y][x], b[y][x], c[y][x])
        })
    })
}

impl Plan {
    /// Whether this is a plan of the same kind of place.
    pub(super) fn is_for(&self, map: &Map) -> bool {
        !map.is_lake() && map.warmth(0, 0) == self.climate
    }

    fn cell(&self, tx: i32, ty: i32) -> Cell {
        if on_map(tx, ty) { self.cells[(ty * W + tx) as usize] } else { Cell::SKY }
    }

    fn tile(&self, tx: i32, ty: i32) -> Tile {
        self.cell(tx, ty).tile
    }

    fn spot(&self, x: i32, y: i32) -> Spot {
        let on = (0..WORLD_W).contains(&x) && (0..WORLD_H).contains(&y);
        if on { self.spots[(y * WORLD_W + x) as usize] } else { Spot::default() }
    }

    fn at(&self, x: i32, y: i32) -> Kind {
        self.spot(x, y).kind
    }

    fn seen(&self, tx: i32, ty: i32) -> Kinds {
        if on_map(tx, ty) { self.seen[(ty * W + tx) as usize] } else { Kinds::just(Kind::Sky) }
    }

    /// What this tile and those around it show.
    fn seen_around(&self, tx: i32, ty: i32) -> Kinds {
        around(tx, ty, 1).fold(Kinds::default(), |all, (x, y)| all.with(self.seen(x, y)))
    }

    /// Works out the cell of a tile from the map.
    fn look_at(map: &Map, tx: i32, ty: i32) -> Cell {
        let tile = map.tile(tx, ty);
        let kind = Kind::of(tile);
        let near = |dx: i32, dy: i32| map.tile(tx + dx, ty + dy);
        // Tiles that are something else, among the four next to it.
        let alone = |other: &dyn Fn(Tile, Kind) -> bool| {
            let count = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|d| {
                let t = near(d.0, d.1);
                other(t, Kind::of(t))
            });
            [1.0, 1.0, 1.0, 1.25, 1.75][count.count()]
        };
        let natural = |k: Kind| k == Kind::Water || k.is_wild();
        let group = |k: Kind| if k.is_green() { Kind::Moss } else { k };
        let inner = kind == Kind::Water
            && around(0, 0, 1).all(|(dx, dy)| matches!(near(dx, dy), t if t.is_water() || t == Tile::Dock));
        // Floors and docks have no say: they fill their own tile, whatever is beside them.
        let ground = alone(&|_, k| k != Kind::Laid && (k == Kind::Sky) != (kind == Kind::Sky));
        let shore = alone(&|_, k| natural(k) && (k == Kind::Water) != (kind == Kind::Water));
        let pick = |n: Kind, much: f32| if group(kind) == n { much } else { 0.0 };
        let mut votes = Votes::default();
        match kind {
            Kind::Laid => {}
            Kind::Sky => votes.first = f32x4::from([ground, 0.0, 0.0, 0.0]),
            Kind::Water => {
                let deep = tile == Tile::Deep;
                let depth = alone(&|t, k| k == Kind::Water && (t == Tile::Deep) != deep);
                let far = if inner { 1.0 } else { 0.0 };
                votes.first = f32x4::from([0.0, ground, shore, 0.0]);
                votes.wet = f32x4::from(if deep { [far, depth, 0.0, 0.0] } else { [far, 0.0, depth, 0.0] });
            }
            _ => {
                let much = alone(&|_, k| k.is_wild() && group(k) != group(kind));
                let green = alone(&|_, k| k.is_green() && k != kind);
                let meadow =
                    [(Kind::Bloom, green), (Kind::Moss, -green)].iter().find(|m| m.0 == kind).map_or(0.0, |m| m.1);
                votes.first = f32x4::from([0.0, ground, 0.0, shore]);
                votes.dry = f32x4::from([Kind::Moss, Kind::Sand, Kind::Path, Kind::Soil].map(|n| pick(n, much)));
                votes.more = f32x4::from([pick(Kind::Snow, much), meadow, 0.0, 0.0]);
            }
        }
        Cell { tile, kind, inner, votes }
    }

    /// Finds out what the pixels of a tile show, and returns whether any of
    /// them changed.
    fn settle(&mut self, tx: i32, ty: i32) -> bool {
        let cells: [[Cell; 5]; 5] =
            std::array::from_fn(|y| std::array::from_fn(|x| self.cell(tx + x as i32 - 2, ty + y as i32 - 2)));
        let own = cells[2][2];
        let is_deep = own.tile == Tile::Deep;
        let same = |c: &Cell| c.kind == own.kind && c.inner == own.inner && (c.tile == Tile::Deep) == is_deep;
        // Most tiles are like all the others around them.
        let plain = own.kind == Kind::Laid || cells.iter().flatten().all(same);
        let depth = if own.kind == Kind::Water { deepness(1.0, 1.0, is_deep as i32 as f32) } else { 0 };
        let everywhere = Spot { kind: own.kind, depth };
        let mut set = |x: i32, y: i32, spot: Spot| {
            let old = &mut self.spots[(y * WORLD_W + x) as usize];
            std::mem::replace(old, spot) != spot
        };
        let (mut seen, mut changed) = (Kinds::just(own.kind), false);
        if plain {
            for (x, y) in pixels(tx, ty) {
                changed |= set(x, y, everywhere);
            }
        } else {
            seen = Kinds::default();
            for ((x, y), bend) in pixels(tx, ty).zip(bends(tx, ty).iter().flatten()) {
                let spot = vote(&cells, [(x - tx * TILE, bend.0), (y - ty * TILE, bend.1)]);
                seen = seen.with(Kinds::just(spot.kind));
                changed |= set(x, y, spot);
            }
        }
        self.seen[(ty * W + tx) as usize] = seen;
        changed
    }
}

/// How deep water is: `shore` goes from 0.0 at the land to 1.0 a tile away
/// from it, `open` to 1.0 further out, and `deep` to 1.0 in deep water.
fn deepness(shore: f32, open: f32, deep: f32) -> u8 {
    1 + (shore * 74.0 + open * 52.0 * shore + deep * 128.0 * (shore * 1.7).min(1.0)) as u8
}

/// The tiles around a pixel decide what it shows. Its place is counted from
/// the corner of the middle cell, and bent.
fn vote(cells: &[[Cell; 5]; 5], place: [(i32, f32); 2]) -> Spot {
    // In tiles, from the corner of the outermost cell.
    let [px, py] = place.map(|(p, bend)| (p as f32 + 0.5 + bend) / TILE as f32 + 2.0);
    let shares = |v: f32| {
        let t = v.fract() - 0.5;
        [0.5 * (0.5 - t).powi(2), 0.75 - t * t, 0.5 * (0.5 + t).powi(2)]
    };
    let (across, down) = (shares(px), shares(py));
    let rows = &cells[py as usize - 1..][..3];
    let sum = |of: fn(&Votes) -> f32x4| -> [f32; 4] {
        let mut sum = f32x4::ZERO;
        for (row, down) in rows.iter().zip(down) {
            let mut part = f32x4::ZERO;
            for (cell, across) in row[px as usize - 1..][..3].iter().zip(across) {
                part += of(&cell.votes) * across;
            }
            sum += part * down;
        }
        sum.to_array()
    };
    let [sky, land, wet, dry] = sum(|v| v.first);
    if sky > land {
        return Spot::default();
    }
    // A bank keeps the water from running off the isle.
    if wet > dry && sky <= land * 0.42 {
        let [open, deep, shallow, _] = sum(|v| v.wet);
        let t = deep / (deep + shallow);
        return Spot { kind: Kind::Water, depth: deepness((wet - dry) / (wet + dry), open, t * t * (3.0 - 2.0 * t)) };
    }
    let ([moss, sand, path, soil], [snow, meadow, ..]) = (sum(|v| v.dry), sum(|v| v.more));
    let green = if meadow > 0.0 { Kind::Bloom } else { Kind::Moss };
    let kinds = [(green, moss), (Kind::Sand, sand), (Kind::Path, path), (Kind::Soil, soil), (Kind::Snow, snow)];
    let most = kinds.iter().fold(kinds[0], |best, k| if k.1 > best.1 { *k } else { best });
    Spot { kind: most.0, depth: 0 }
}

const SOIL: Sides<5> = Sides {
    cold: [0x2B2F5E, 0x3B4072, 0x4B5185, 0x5F6799, 0x7A83B1],
    warm: [0x673249, 0x7F4350, 0x97575A, 0xAE6E64, 0xC78B78],
    // There are none on the third island.
    own: [0; _],
};
const SNOW: Sides<4> = Sides {
    cold: [0x9DB4E2, 0xC4D6F3, 0xE2ECFB, 0xF6FAFF],
    warm: [0xB79FDC, 0xD9CAF0, 0xF2E9F7, 0xFFFCF8],
    // There are none on the third island.
    own: [0; _],
};
const SLABS: Sides<5> = Sides {
    cold: [0x4F5E98, 0x8094C6, 0x93A7D6, 0xA8BBE4, 0xC6D6F4],
    warm: [0x8A5478, 0xCB9DB4, 0xD9AFBE, 0xE6C2C8, 0xF6DEDA],
    // There are none on the third island.
    own: [0; _],
};
/// Gap, dark, middle and light.
const BOARDS: [[u32; 4]; 4] = [
    [0x8E4F56, 0xD2935F, 0xE4AA70, 0xF3C68C],
    [0x642A4C, 0xA64F66, 0xBC6673, 0xD48686],
    [0x382044, 0x664062, 0x7B5274, 0x966B8A],
    [0xA48AAE, 0xDACBDC, 0xEBDFE6, 0xFBF3F0],
];
/// Dark, light, and what lies between them.
const CHECKS: [[u32; 3]; 4] = [
    [0xE58A86, 0xFFEBD8, 0xB05A72],
    [0x7CC4AC, 0xF6F4DC, 0x4A8C8C],
    [0x86ABDD, 0xF2F6FF, 0x5A78B8],
    [0x8A6BC0, 0xEBDCF8, 0x5E458E],
];
/// Dark rim, cloth, pattern, border and the thread in it.
const CARPETS: [[u32; 5]; 4] = [
    [0x7C2F55, 0xC9566E, 0xDB6F7C, 0xF7C38E, 0xA23F62],
    [0x1F5468, 0x3F9288, 0x58AA98, 0xD8F2C6, 0x2B7078],
    [0x4A3580, 0x8462BE, 0x9A7AD0, 0xF3DFF9, 0x65489E],
    [0x1F2352, 0x39457F, 0x4B5A98, 0xFFDD9E, 0x2B3468],
];

/// Colours made by somebody lean only a little towards those of the isle.
fn tinted(color: u32, warm: i32) -> u32 {
    let light = ((color >> 16 & 255) * 3 + (color >> 8 & 255) * 6 + (color & 255)) as i32 / 10;
    let tint = if warm < 128 { mix(0x7F9FEC, 0xA57CD0, warm * 2) } else { mix(0xA57CD0, 0xFFB48C, warm * 2 - 256) };
    mix(color, shade(tint, 40 + light * 90 / 255), 44)
}

/// Between gold and frost, moss and meadows would both be lilac. There the
/// meadows are rosy, so that one sees what was painted.
fn rosy(color: u32, warm: i32) -> u32 {
    let light = ((color >> 16 & 255) * 3 + (color >> 8 & 255) * 6 + (color & 255)) as i32 / 10;
    let between = 128 - (warm - 128).abs();
    mix(color, shade(0xE58CB2, light * 100 / 156), between * 5 / 4)
}

/// Pixels from the end of an area to a point inside it: 0 at its rim, counted
/// up to 8. `same` tells which of the tiles around belong to it.
fn from_rim(x: i32, y: i32, same: &impl Fn(i32, i32) -> bool) -> i32 {
    let (px, py) = (x.rem_euclid(TILE), y.rem_euclid(TILE));
    let (tx, ty) = (x.div_euclid(TILE), y.div_euclid(TILE));
    let side = |d: i32, p: i32| if d < 0 { p } else if d > 0 { TILE - 1 - p } else { 0 };
    let far = |(dx, dy): (i32, i32)| if same(tx + dx, ty + dy) { 8 } else { side(dx, px).max(side(dy, py)) };
    around(0, 0, 1).filter(|d| *d != (0, 0)).map(far).min().unwrap_or(8).min(8)
}

/// Large plates of stone in courses, none quite like another: the course and
/// number of the plate at a point.
fn plate(x: i32, y: i32) -> (i32, i32) {
    // The edges are worn.
    let off = |seed: u32| ((noise(x, y, 5, seed) - 0.5) * 2.4).round() as i32;
    let (x, y) = (x + off(152), y + off(155));
    // Three courses to two tiles, with joints that are never one above the other.
    let row = y.rem_euclid(32);
    let course = y.div_euclid(32) * 3 + (row >= 11) as i32 + (row >= 21) as i32;
    let x = x + course.rem_euclid(2) * 9;
    let joint = |n: i32| n * 18 + hash(n, course, 151) as i32 % 6;
    let n = x.div_euclid(18);
    (course, if x < joint(n) { n - 1 } else { n })
}

/// The plates around the pixels of a tile, from two pixels before its corner.
type Plates = [[(i32, i32); TILE as usize + 4]; TILE as usize + 4];

fn plates(tx: i32, ty: i32) -> Plates {
    std::array::from_fn(|y| std::array::from_fn(|x| plate(tx * TILE + x as i32 - 2, ty * TILE + y as i32 - 2)))
}

fn slab(plates: &Plates, x: i32, y: i32, warm: i32) -> u32 {
    let (px, py) = (x.rem_euclid(TILE) + 2, y.rem_euclid(TILE) + 2);
    let at = |dx: i32, dy: i32| plates[(py + dy) as usize][(px + dx) as usize];
    let own = at(0, 0);
    if at(1, 0) != own || at(0, 1) != own {
        return SLABS.at(0, warm);
    }
    let r = hash(own.0, own.1, 153);
    let tone = SLABS.at(1 + (r % 3) as usize, warm);
    if at(-1, 0) != own || at(0, -1) != own {
        return mix(tone, SLABS.at(4, warm), 170);
    }
    if at(2, 0) != own || at(0, 2) != own {
        return shade(tone, 90);
    }
    match noise(x * 2, y * 3, 9, 154) {
        v if v > 0.74 => shade(tone, 93),
        v if v < 0.2 => shade(tone, 108),
        _ => tone,
    }
}

/// Three boards to a tile, from left to right.
fn board(x: i32, y: i32, wood: &[u32; 4]) -> u32 {
    let (row, top, high) = match y.rem_euclid(TILE) {
        p @ 0..5 => (0, p, 5),
        p @ 5..11 => (1, p - 5, 6),
        p => (2, p - 11, 5),
    };
    let course = y.div_euclid(TILE) * 3 + row;
    // Where one board ends and the next one begins.
    let x = x + hash(course, 0, 161) as i32 % 41;
    let (n, along) = (x.div_euclid(41), x.rem_euclid(41));
    let r = hash(n, course, 162);
    let tone = wood[1 + (r % 5 / 2) as usize];
    if top == high - 1 || along == 0 {
        return if along == 0 || (x + course) % 7 > 1 { wood[0] } else { mix(wood[0], tone, 60) };
    }
    if top == 0 {
        return mix(tone, wood[3], 150);
    }
    if (along == 2 || along == 39) && top == high / 2 {
        return mix(tone, wood[0], 150);
    }
    // The grain runs along the board.
    match noise(x, y * 9 + course * 50, 13, 163) {
        v if v > 0.66 => mix(tone, wood[0], 44),
        v if v < 0.28 => mix(tone, wood[3], 90),
        _ => tone,
    }
}

fn check(x: i32, y: i32, [dark, light, between]: &[u32; 3]) -> u32 {
    let (px, py) = (x.rem_euclid(8), y.rem_euclid(8));
    let tile = (x.div_euclid(8), y.div_euclid(8));
    let color = if (tile.0 + tile.1) % 2 == 0 { *light } else { *dark };
    let color = shade(color, 97 + (hash(tile.0, tile.1, 171) % 7) as i32);
    match (px, py) {
        (7, _) | (_, 7) => mix(color, *between, 120),
        (0, _) | (_, 0) => shade(color, 116),
        (2, 3) | (3, 2) => shade(color, 124),
        _ => color,
    }
}

fn carpet(x: i32, y: i32, rim: i32, [dark, cloth, pattern, border, thread]: &[u32; 5]) -> u32 {
    let woven = (x + y) % 2 == 0;
    match rim {
        0 => *dark,
        1 | 4 => *thread,
        2 | 3 => if (x + y).rem_euclid(4) == 0 { mix(*border, *thread, 110) } else { *border },
        _ => {
            // Small flowers in a net of diamonds.
            let (px, py) = (x.rem_euclid(16) - 8, y.rem_euclid(16) - 8);
            match px.abs() + py.abs() {
                1 => *border,
                0 => *thread,
                8 => *pattern,
                4 if px == 0 || py == 0 => *pattern,
                _ if woven => *cloth,
                _ => shade(*cloth, 96),
            }
        }
    }
}

impl Plan {
    /// Steps from a pixel to the next one of a kind, `far` + 1 if it is
    /// further away.
    fn steps(&self, x: i32, y: i32, (dx, dy): (i32, i32), far: i32, kind: Kind) -> i32 {
        (1..=far).find(|n| self.at(x + dx * n, y + dy * n) == kind).unwrap_or(far + 1)
    }

    fn touches(&self, x: i32, y: i32, is: impl Fn(Kind) -> bool) -> bool {
        [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().any(|d| is(self.at(x + d.0, y + d.1)))
    }

    /// How far dry land is from the water, in pixels. Seen from above and a
    /// little from the front, more of the bank shows where the land is behind
    /// the water.
    fn from_water(&self, x: i32, y: i32) -> f32 {
        let to = |dx: i32, dy: i32, far: i32| match self.steps(x, y, (dx, dy), far, Kind::Water) {
            n if n > far => 9.0,
            n => n as f32,
        };
        let sides = to(1, 0, 4).min(to(-1, 0, 4));
        let slanted = to(1, 1, 3).min(to(-1, 1, 3)) * 1.1;
        (to(0, 1, 6) * 0.72).min(sides).min(slanted).min(to(0, -1, 3) * 1.5)
    }

    /// The colour of a floor. Docks are laid later.
    fn floor(&self, x: i32, y: i32, warm: i32, plates: &Plates) -> u32 {
        let (tx, ty) = (x.div_euclid(TILE), y.div_euclid(TILE));
        let tile = self.tile(tx, ty);
        let rim = from_rim(x, y, &|tx, ty| self.tile(tx, ty) == tile);
        let ends_below = y.rem_euclid(TILE) >= TILE - 2 && self.tile(tx, ty + 1) != tile;
        let ends_above = y.rem_euclid(TILE) == 0 && self.tile(tx, ty - 1) != tile;
        // A border of its own colour, and a step at the front.
        let framed = |color: u32, dark: u32, light: u32| match rim {
            1 if ends_below => light,
            0 if ends_above => light,
            0 => dark,
            _ => color,
        };
        match tile {
            Tile::Slabs => framed(slab(plates, x, y, warm), SLABS.at(0, warm), SLABS.at(4, warm)),
            Tile::Boards(n) => {
                let wood = &BOARDS[n as usize % 4];
                tinted(framed(board(x, y, wood), shade(wood[0], 80), shade(wood[3], 108)), warm)
            }
            Tile::Checks(n) => {
                let colors = &CHECKS[n as usize % 4];
                tinted(framed(check(x, y, colors), shade(colors[2], 86), shade(colors[1], 110)), warm)
            }
            Tile::Carpet(n) => tinted(carpet(x, y, rim, &CARPETS[n as usize % 4]), warm),
            _ => GAP.at(0, warm),
        }
    }

    fn soil(&self, x: i32, y: i32, warm: i32) -> u32 {
        // Ridges with a dark furrow between them, of loose clods that catch
        // the light on their upper left.
        let height = |x: i32, y: i32| {
            let y = y + (noise(x, 0, 23, 181) * 3.4) as i32;
            let ridge = [0.0, 0.3, 0.75, 1.0, 1.0, 0.8, 0.5, 0.15][y.rem_euclid(8) as usize];
            ridge + (noise(x, y, 4, 182) - 0.5) * 0.9
        };
        let here = height(x, y);
        let crumb = [0.7, -0.7].get(hash(x, y, 183) as usize % 34).unwrap_or(&0.0);
        let level = 0.75 + here * 1.5 + (here - height(x - 1, y - 1)) * 1.3 + crumb;
        SOIL.at(level.clamp(0.0, 4.0) as usize, warm)
    }

    fn snow(&self, x: i32, y: i32, warm: i32) -> u32 {
        let ends = |dx: i32, dy: i32| self.at(x + dx, y + dy) != Kind::Snow;
        if ends(0, 1) {
            return SNOW.at(0, warm);
        }
        if ends(0, 2) || ends(1, 0) {
            return SNOW.at(1, warm);
        }
        // Low drifts, light on the side of the sun.
        let height = |x: i32, y: i32| noise(x, y * 3 / 2, 24, 191) * 0.75 + noise(x, y * 3 / 2, 10, 192) * 0.25;
        let level = 2.7 + (height(x, y) - height(x + 1, y + 2)) * 7.0 + (bayer(x, y) as f32 / 16.0 - 0.5) * 0.35;
        SNOW.at(level.clamp(1.0, 3.0) as usize, warm)
    }

    /// The colour of dry ground. `near` is all that the tiles around show.
    fn color(&self, x: i32, y: i32, warm: i32, near: Kinds, layers: &impl Fn(i32, i32) -> u8) -> u32 {
        let kind = self.at(x, y);
        let grown = |meadow: bool| {
            let own = layers(x, y);
            // A layer throws a thin shadow on the one below it.
            let shadow = layers(x, y - 1) > own || layers(x, y - 2) > own;
            let color = if meadow { rosy(BLOOM.at(own as usize, warm), warm) } else { MOSS.at(own as usize, warm) };
            if shadow { shade(color, 87) } else { color }
        };
        if near.is_one() && kind.is_green() {
            return grown(kind == Kind::Bloom);
        }
        let wet = match near.has(Kind::Water).then(|| self.from_water(x, y)) {
            Some(far) if far < 6.0 => far + (noise(x, y, 5, 144) - 0.5) * 1.6,
            _ => 9.0,
        };
        let rim = shade(MOSS.at(0, warm), 82);
        if kind == Kind::Snow {
            return if wet < 1.4 { shade(SNOW.at(0, warm), 88) } else { self.snow(x, y, warm) };
        }
        match wet {
            w if w < 1.3 => return shade(WET_SAND.at(0, warm), 86),
            w if w < 2.3 => return WET_SAND.at(0, warm),
            w if w < 3.1 && kind != Kind::Sand => return shade(SAND.at(0, warm), 88),
            w if w < 4.1 && kind.is_green() => return rim,
            _ => {}
        }
        // Snow lies on top of everything and throws a shadow.
        let lit = |color: u32| if self.at(x, y - 1) == Kind::Snow { shade(color, 78) } else { color };
        let mut laid = false;
        if near.has(Kind::Path) && kind != Kind::Soil {
            let ((mx, my), stone, gap) = mosaic(x, y);
            let paved = |reach: i32| {
                let around = [(0, 0), (reach, 0), (-reach, 0), (0, reach), (0, -reach)];
                around.iter().any(|d| self.at(mx + d.0, my + d.1) == Kind::Path)
            };
            laid = paved(2) || (stone % 7 == 0 && self.at(mx, my).is_green() && paved(6));
            if laid && !gap {
                let base = STONE.at(stone as usize / 7 % 4, warm);
                let (_, above, seam) = mosaic(x, y - 1);
                return lit(if seam || above != stone { shade(base, 126) } else { base });
            }
        }
        match kind {
            Kind::Path => lit(shade(MOSS.at(0, warm), 90)),
            Kind::Soil => {
                let edge = self.touches(x, y, |k| k != Kind::Soil);
                lit(if edge { SOIL.at((hash(x, y, 183) % 3 == 0) as usize, warm) } else { self.soil(x, y, warm) })
            }
            Kind::Sand => {
                let edge = self.touches(x, y, |k| k != Kind::Sand && k != Kind::Sky);
                lit(if edge { shade(SAND.at(0, warm), 88) } else { SAND.at(sand_tone(x, y), warm) })
            }
            _ => {
                // Crumbs of earth lie on the moss around a bed.
                if near.has(Kind::Soil) {
                    let crumb = hash(x, y, 184) as i32 % 9;
                    let far = self.steps(x, y, (0, -1), 3, Kind::Soil).min(self.steps(x, y, (1, 0), 3, Kind::Soil));
                    if (0..4 - far).contains(&crumb) {
                        return SOIL.at(1 + crumb as usize, warm);
                    }
                }
                // Moss hangs over whatever is lower than itself.
                if laid || self.touches(x, y, |k| matches!(k, Kind::Sand | Kind::Path | Kind::Soil)) {
                    return lit(rim);
                }
                let meadow = match self.at(x, y + blade(x)) {
                    k if k.is_green() => k == Kind::Bloom,
                    _ => kind == Kind::Bloom,
                };
                lit(grown(meadow))
            }
        }
    }

    /// The light rim where the ground bends over the edge.
    fn brink(&self, x: i32, y: i32, warm: i32) -> u32 {
        match self.at(x, y) {
            Kind::Sand => SAND.at(2, warm),
            Kind::Snow => SNOW.at(3, warm),
            _ => MOSS.at(4, warm),
        }
    }
}

impl Ground {
    pub(super) fn paint_isle(map: &Map) -> Self {
        let size = (WORLD_W * WORLD_H) as usize;
        let climate = map.warmth(0, 0);
        let mut plan = Plan {
            cells: (0..W * H).map(|i| Plan::look_at(map, i % W, i / W)).collect(),
            spots: vec![Spot::default(); size],
            seen: vec![Kinds::just(Kind::Sky); (W * H) as usize],
            trees: trees(map),
            climate,
        };
        let warm = vec![of_isle(climate); size];
        let mut g = Ground { w: WORLD_W, h: WORLD_H, land: vec![0; size], depth: vec![0; size], warm, plan: None, hanging: Vec::new() };
        let mut solid = Blocks::none();
        for (tx, ty) in (0..W * H).map(|i| (i % W, i / W)).filter(|t| may_show(t.0, t.1)) {
            // Warmer and cooler places, as far as the climate allows.
            for ((x, y), n) in pixels(tx, ty).zip(sheet::<16>(tx * TILE, ty * TILE, 58, 145).iter().flatten()) {
                g.warm[(y * WORLD_W + x) as usize] = of_isle(climate + (n - 0.5) * 0.24);
            }
            if around(tx, ty, REACH).any(|(x, y)| map.tile(x, y) != Tile::Void) {
                plan.settle(tx, ty);
                solid.add_around(tx, ty, 1);
            }
        }
        g.dress(&plan, &mut solid);
        g.plan = Some(plan);
        g
    }

    pub(super) fn repaint_isle(&mut self, map: &Map, tiles: &[(i32, i32)]) -> [i32; 4] {
        let Some(mut plan) = self.plan.take() else { return [0; 4] };
        let (mut cells, mut kinds, mut colors) = (Blocks::none(), Blocks::none(), Blocks::none());
        for &(tx, ty) in tiles.iter().filter(|t| on_map(t.0, t.1)) {
            let (old, new) = (plan.tile(tx, ty), map.tile(tx, ty));
            if old == new {
                continue;
            }
            cells.add_around(tx, ty, 1);
            colors.add_around(tx, ty, 1);
            // Planks turn when a dock becomes longer or shorter.
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let dock = |n: &i32| {
                    let (tx, ty) = (tx + dx * n, ty + dy * n);
                    map.tile(tx, ty) == Tile::Dock || plan.tile(tx, ty) == Tile::Dock
                };
                if old == Tile::Dock || new == Tile::Dock {
                    (1..12).take_while(dock).for_each(|n| colors.add(tx + dx * n, ty + dy * n));
                }
            }
        }
        for (tx, ty) in cells.all() {
            let cell = Plan::look_at(map, tx, ty);
            if plan.cell(tx, ty) != cell {
                plan.cells[(ty * W + tx) as usize] = cell;
                kinds.add_around(tx, ty, 2);
            }
        }
        for (tx, ty) in kinds.all() {
            if may_show(tx, ty) && plan.settle(tx, ty) {
                colors.add_around(tx, ty, 1);
            }
        }
        // Petals lie around every tree that came or went.
        let now = trees(map);
        for (some, others) in [(&plan.trees, &now), (&now, &plan.trees)] {
            for o in some.iter().filter(|o| !others.iter().any(|t| is_same(t, o))) {
                colors.add_around(o.x / TILE, o.y / TILE, REACH);
            }
        }
        plan.trees = now;
        self.dress(&plan, &mut colors);
        self.plan = Some(plan);
        colors.bounds()
    }

    /// Gives the pixels of these tiles, and the rock below them, their colours.
    fn dress(&mut self, plan: &Plan, blocks: &mut Blocks) {
        for (tx, ty) in blocks.all() {
            self.color_tile(plan, tx, ty);
        }
        self.scatter(plan, blocks);
        self.shed_petals(plan, blocks);
        self.build_docks(plan, blocks);
        self.hang_rock(plan, blocks);
    }

    fn color_tile(&mut self, plan: &Plan, tx: i32, ty: i32) {
        let steps = |g: &Ground, x: i32, y: i32| in_steps(g.warm[(y * WORLD_W + x) as usize] as f32 / 255.0, x, y);
        if plan.cell(tx, ty).kind == Kind::Laid {
            let plates = if plan.tile(tx, ty) == Tile::Slabs { plates(tx, ty) } else { Plates::default() };
            for (x, y) in pixels(tx, ty) {
                self.put(x, y, plan.floor(x, y, steps(self, x, y), &plates));
            }
            return;
        }
        let (near, own) = (plan.seen_around(tx, ty), plan.seen(tx, ty));
        let green = own.has(Kind::Moss) || own.has(Kind::Bloom);
        let layers = if green { layers_of(tx, ty) } else { [[0; TILE as usize]; TILE as usize + 2] };
        let layers = |x: i32, y: i32| layers[(y - ty * TILE + 2) as usize][(x - tx * TILE) as usize];
        for (x, y) in pixels(tx, ty) {
            let i = (y * WORLD_W + x) as usize;
            let spot = plan.spots[i];
            self.depth[i] = spot.depth;
            self.land[i] = match spot.kind {
                Kind::Sky | Kind::Water => 0,
                _ => OPAQUE | plan.color(x, y, steps(self, x, y), near, &layers),
            };
        }
    }

    /// Sets a pixel if it is one of those that are painted now.
    fn put_in(&mut self, blocks: &Blocks, x: i32, y: i32, color: u32) {
        if blocks.has(x.div_euclid(TILE), y.div_euclid(TILE)) {
            self.put(x, y, color);
        }
    }

    /// Grass, flowers, frost and shells as at the lake, and stars on the snow.
    fn scatter(&mut self, plan: &Plan, blocks: &Blocks) {
        const CELL: i32 = 8;
        let [left, top, right, bottom] = blocks.bounds();
        for cy in top / CELL - 1..=bottom / CELL {
            for cx in left / CELL - 1..=right / CELL {
                let r = hash(cx, cy, 61);
                let x = cx * CELL + (r >> 4) as i32 % CELL;
                let y = cy * CELL + (r >> 9) as i32 % CELL;
                let near = [(-4, -4), (4, -4), (-4, 4), (4, 4)];
                if !near.iter().any(|d| blocks.has((x + d.0).div_euclid(TILE), (y + d.1).div_euclid(TILE))) {
                    continue;
                }
                let kind = plan.at(x, y);
                let tile = match kind {
                    Kind::Moss => Tile::Moss,
                    Kind::Bloom => Tile::Bloom,
                    Kind::Sand => Tile::Sand,
                    Kind::Snow => Tile::Snow,
                    _ => continue,
                };
                // Only on ground that is the same all around. Flowers need less of it.
                let far = if tile == Tile::Bloom { 3 } else { 4 };
                let ends = near.iter().any(|d| plan.at(x + d.0 / 4 * far, y + d.1 / 4 * far) != kind);
                if ends || plan.from_water(x, y + 2) < 4.0 {
                    continue;
                }
                let warm = self.warm_at(x, y);
                if tile == Tile::Snow {
                    self.sparkle(blocks, x, y, r, warm);
                    continue;
                }
                let around = plan.seen_around(x / TILE, y / TILE);
                let base = plan.color(x, y, in_steps(warm as f32 / 256.0, x, y), around, &layer);
                // Even a small meadow is full of flowers.
                let least = if tile == Tile::Bloom { 66 } else { 26 };
                draw_detail((x, y), r, (tile, least), base, warm, |x, y, color| self.put_in(blocks, x, y, color));
            }
        }
        // A meadow of a single tile always has two flowers.
        let bloom = |tx: i32, ty: i32| plan.tile(tx, ty) == Tile::Bloom;
        let alone = |tx: i32, ty: i32| bloom(tx, ty) && around(tx, ty, 1).filter(|t| bloom(t.0, t.1)).count() == 1;
        for (tx, ty) in blocks.all().filter(|t| alone(t.0, t.1)) {
            for (x, y) in [(tx * TILE + 6, ty * TILE + 5), (tx * TILE + 10, ty * TILE + 10)] {
                let warm = self.warm_at(x, y);
                let put = |x: i32, y: i32, color: u32| self.put_in(blocks, x, y, color);
                draw_detail((x, y), 0, (Tile::Bloom, 26), BLOOM.at(2, warm), warm, put);
            }
        }
    }

    fn sparkle(&mut self, blocks: &Blocks, x: i32, y: i32, r: u32, warm: i32) {
        let glint = [0xBDF2FF, 0xFFD6EE, 0xD9C2FF][(r >> 22) as usize % 3];
        match (r >> 14) % 100 {
            0..12 => {
                for (dx, dy) in [(0, -2), (0, 2), (-2, 0), (2, 0), (0, -1), (0, 1), (-1, 0), (1, 0)] {
                    self.put_in(blocks, x + dx, y + dy, if dx.abs() + dy.abs() == 2 { glint } else { 0xFFFFFF });
                }
                self.put_in(blocks, x, y, 0xFFFFFF);
            }
            12..40 => self.put_in(blocks, x, y, 0xFFFFFF),
            40..60 => self.put_in(blocks, x, y, shade(SNOW.at(0, warm), 112)),
            _ => {}
        }
    }

    fn shed_petals(&mut self, plan: &Plan, blocks: &Blocks) {
        let is_near = |o: &&Object| around(o.x / TILE, o.y / TILE, REACH).any(|(tx, ty)| blocks.has(tx, ty));
        for o in plan.trees.iter().filter(is_near) {
            for (x, y, color, other) in petals(o, o.x * 131 + o.y) {
                let on_land = matches!(plan.at(x, y), Kind::Moss | Kind::Bloom | Kind::Path | Kind::Snow);
                if on_land && plan.from_water(x, y) > 3.0 {
                    self.put_in(blocks, x, y, color);
                    if let Some(other) = other.filter(|_| plan.at(x + 1, y) == plan.at(x, y)) {
                        self.put_in(blocks, x + 1, y, other);
                    }
                }
            }
        }
    }

    fn build_docks(&mut self, plan: &Plan, blocks: &Blocks) {
        let dock = |tx: i32, ty: i32| plan.tile(tx, ty) == Tile::Dock;
        // Honey, rose or blue wood, never something grey between them.
        let climate = |warm: i32| if warm > 176 { 256 } else if warm < 80 { 0 } else { 208 };
        for (tx, ty) in (0..W * H).map(|i| (i % W, i / W)).filter(|t| dock(t.0, t.1)) {
            if !blocks.has(tx, ty) && !blocks.has(tx, ty + 1) {
                continue;
            }
            let warm = climate(self.warm_at(tx * TILE + 8, ty * TILE + 8));
            let upright = is_upright(&dock, tx, ty);
            for (x, y) in pixels(tx, ty) {
                self.put_in(blocks, x, y, plank(x, y, upright, warm));
            }
            draw_dock_edge(tx, ty, &dock, warm, |x, y, color| self.put_in(blocks, x, y, color));
            if dock(tx, ty + 1) || !matches!(plan.cell(tx, ty + 1).kind, Kind::Water | Kind::Sky) {
                continue;
            }
            draw_dock_face(tx, ty, warm, |x, y, color| self.put_in(blocks, x, y, color));
            for (x, y) in dock_shadow(tx, ty) {
                let i = (y * WORLD_W + x) as usize;
                if plan.at(x, y) == Kind::Water && blocks.has(tx, ty + 1) && self.land[i] < OPAQUE {
                    self.land[i] = SHADED;
                }
            }
        }
    }

    /// Hanging rock below every southern edge. Adds the tiles where it changed.
    fn hang_rock(&mut self, plan: &Plan, blocks: &mut Blocks) {
        let mut below = Blocks::none();
        for (tx, ty) in blocks.all() {
            (0..=ROCK_REACH).for_each(|n| below.add(tx, ty + n));
        }
        for (tx, ty) in below.all() {
            // Rock and rims are only where the sky begins.
            if !plan.seen(tx, ty).with(plan.seen(tx, ty + 1)).has(Kind::Sky) {
                continue;
            }
            let fresh = blocks.has(tx, ty);
            let columns = tx * TILE..(tx + 1) * TILE;
            let changed = columns.fold(false, |c, x| self.hang_column(plan, x, ty * TILE, fresh) || c);
            if changed {
                blocks.add(tx, ty);
            }
        }
    }

    /// One column of pixels in a tile. `fresh` if it was painted just now.
    /// Returns whether the rock changed.
    fn hang_column(&mut self, plan: &Plan, x: i32, top: i32, fresh: bool) -> bool {
        let mut changed = false;
        let solid = |y: i32| plan.at(x, y) != Kind::Sky;
        // The next ground above, if rock could reach down from there.
        let mut edge = (top - ROCK_REACH * TILE..top).rev().find(|&y| solid(y)).map(|y| y + 1);
        for y in top..top + TILE {
            let i = (y * WORLD_W + x) as usize;
            if solid(y) {
                edge = Some(y + 1);
                if fresh && !solid(y + 1) && plan.at(x, y) != Kind::Laid {
                    self.land[i] = OPAQUE | plan.brink(x, y, self.warm_at(x, y));
                }
                continue;
            }
            // Nothing hangs below a dock but its own legs.
            let dock = edge.filter(|e| plan.tile(x.div_euclid(TILE), (e - 1).div_euclid(TILE)) == Tile::Dock);
            if dock.is_some_and(|e| y - e < TILE) {
                continue;
            }
            let hanging = edge.filter(|_| dock.is_none()).and_then(|edge| {
                let long = rock_length(x, edge);
                rock(x, edge, y - edge, long, self.warm_at(x, edge)).filter(|_| y - edge < long)
            });
            let color = hanging.map_or(0, |color| OPAQUE | color);
            changed |= self.land[i] != color;
            self.land[i] = color;
        }
        changed
    }
}
