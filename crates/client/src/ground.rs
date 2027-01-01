//! Paints the whole ground once: moss, sand, paths, docks, bridges and the
//! cliffs of the islands. Water and sky stay empty here because they move every frame.
//! The lake is painted here from its shape, isles in `ground/isle.rs` from the
//! tiles that their pups lay.

mod bridge;
mod crag;
mod isle;

use crate::canvas::{OPAQUE, bayer, mix, shade};
use crate::theme::{OWN, THIRD, climate};
use pup_shared::map::land::{REALMS, Realm, Shape, nearest};
use std::ops::Range;
use pup_shared::map::{H, Map, Object, Prop, TILE, Tile, W, hash, noise, third};
pub(crate) use bridge::{pieces, rope};
use isle::{layers_of, sheet};
pub use crag::{FALLEN, FALLS};

/// The size of the lake in pixels.
pub const WORLD_W: i32 = W * TILE;
pub const WORLD_H: i32 = H * TILE;

/// The same surface on the cold and on the warm side, and on the third island.
struct Sides<const N: usize> {
    cold: [u32; N],
    warm: [u32; N],
    own: [u32; N],
}

/// Stands for the third island where `warm` goes from 0 to 256.
const THE_THIRD: i32 = -1;

const MOSS: Sides<5> = Sides {
    cold: [0x36457A, 0x41548A, 0x4E6599, 0x5E78A8, 0x7590BA],
    warm: [0xB55C76, 0xC66C7E, 0xD67E86, 0xE39390, 0xEFAC9C],
    own: THIRD.moss,
};
const BLOOM: Sides<5> = Sides {
    cold: [0x4A4C92, 0x575DA2, 0x676FB1, 0x7B86C0, 0x95A2D0],
    warm: [0xCB7272, 0xDB8576, 0xE99B7F, 0xF3B38C, 0xFACB9F],
    own: THIRD.bloom,
};
const SAND: Sides<3> = Sides { cold: [0xB4C8E6, 0xCBDCF1, 0xE6F0FB], warm: [0xF6BFA6, 0xFCD2B6, 0xFFE5CC], own: THIRD.sand };
const WET_SAND: Sides<1> = Sides { cold: [0x86A2D0], warm: [0xDB8F93], own: [THIRD.wet_sand] };
const STONE: Sides<4> = Sides {
    cold: [0x98B2DA, 0xA9C2E4, 0xBCD3EE, 0xCFE2F7],
    warm: [0xF6CDA8, 0xFBDAB8, 0xFFE6C8, 0xF3BFA6],
    own: THIRD.stone,
};
const WOOD: Sides<4> = Sides {
    cold: [0x86A8D8, 0x98BAE6, 0xADCCF1, 0x7898CA],
    warm: [0xDB9C72, 0xE8AF82, 0xF2C296, 0xCD8B69],
    own: THIRD.wood,
};
const GAP: Sides<1> = Sides { cold: [0x35457E], warm: [0x7C405C], own: [THIRD.gap] };
const ROCK: Sides<4> = Sides {
    cold: [0x1F2450, 0x303968, 0x465386, 0x6577AA],
    warm: [0x44264F, 0x643A62, 0x8A5478, 0xB37690],
    own: THIRD.rock,
};

impl<const N: usize> Sides<N> {
    /// `warm` goes from 0 to 256. Between the two sides lies violet, because
    /// coral and blue on their own would mix to grey.
    fn at(&self, n: usize, warm: i32) -> u32 {
        if warm == THE_THIRD {
            return self.own[n];
        }
        match warm {
            0 => return self.cold[n],
            256 => return self.warm[n],
            _ => {}
        }
        let color = mix(self.cold[n], self.warm[n], warm);
        let light = ((color >> 16 & 255) * 3 + (color >> 8 & 255) * 6 + (color & 255)) as i32 / 10;
        let between = 128 - (warm - 128).abs();
        mix(color, shade(0x9C74C4, light * 100 / 136), between * 5 / 4)
    }
}

/// Marks water that lies in the shadow of a dock.
pub const SHADED: u32 = 1;

pub struct Ground {
    /// Its size in pixels. An isle is smaller than the lake.
    pub w: i32,
    pub h: i32,
    /// Opaque colours on land, 0, `SHADED` or `FALLS` on water. In the sky it says how
    /// much of a shadow lies on the clouds far below, from 0 to 255.
    pub land: Vec<u32>,
    /// 1 at the shore to 255 in the middle of the lake, 0 where there is no water.
    pub depth: Vec<u8>,
    /// 0 on the cold side to 255 on the warm side, see `theme`.
    pub warm: Vec<u8>,
    /// What `repaint` has to know about an isle.
    plan: Option<isle::Plan>,
    /// Only while the lake is painted: where no island is.
    hanging: Vec<bool>,
}

/// One value per tile, read with smooth transitions between tiles.
struct Grid(Vec<f32>);

impl Grid {
    fn new(f: impl Fn(i32, i32) -> f32) -> Self {
        Grid((0..W * H).map(|i| f(i % W, i / W)).collect())
    }

    /// The values for the pixels of a tile.
    fn around(&self, tx: i32, ty: i32) -> Slope {
        let row = |ty: i32| {
            let values = [tx - 1, tx, tx + 1].map(|tx| self.0[(ty.clamp(0, H - 1) * W + tx.clamp(0, W - 1)) as usize]);
            std::array::from_fn(|n| between(&values, n))
        };
        Slope([ty - 1, ty, ty + 1].map(row))
    }
}

/// Between the middles of three tiles, at a pixel of the second one.
fn between(values: &[f32; 3], n: usize) -> f32 {
    let (k, t) = if n < 8 { (0, n as f32 + 8.5) } else { (1, n as f32 - 7.5) };
    values[k] + (values[k + 1] - values[k]) * (t / TILE as f32)
}

/// What a `Grid` says at every pixel of a tile. In its rows it goes from one
/// side to the other already.
struct Slope([[f32; TILE as usize]; 3]);

impl Slope {
    /// At a column and row of the tile.
    fn at(&self, (col, row): (usize, usize)) -> f32 {
        between(&[self.0[0][col], self.0[1][col], self.0[2][col]], row)
    }
}

/// How far inside of a way every pixel lies, in pixels. Only kept for the tiles
/// near one.
struct Ways {
    /// For every tile of the map the row in `tiles`, or `NOWHERE`.
    of: Vec<u16>,
    tiles: Vec<[f32; (TILE * TILE) as usize]>,
}

impl Ways {
    const NOWHERE: u16 = u16::MAX;
    const FAR: f32 = -99.0;

    fn new(paving: &[(f32, f32, f32)]) -> Self {
        let mut ways = Ways { of: vec![Self::NOWHERE; (W * H) as usize], tiles: Vec::new() };
        for &(px, py, r) in paving {
            let reach = r as i32 + 8;
            let span = |v: f32, world: i32| (v as i32 - reach).max(0)..(v as i32 + reach).min(world);
            let (across, down) = (span(px, WORLD_W), span(py, WORLD_H));
            for (tx, ty) in tiles_of(&across, &down) {
                let tile = ways.open(tx, ty);
                for y in down.start.max(ty * TILE)..down.end.min((ty + 1) * TILE) {
                    for x in across.start.max(tx * TILE)..across.end.min((tx + 1) * TILE) {
                        let there = &mut tile[((y - ty * TILE) * TILE + x - tx * TILE) as usize];
                        let (dx, dy) = (px - x as f32, py - y as f32);
                        // Most pixels lie deeper inside of another disc.
                        let (square, more) = (dx * dx + dy * dy, r - *there);
                        if more > 0.0 && square < more * more * 1.001 {
                            *there = there.max(r - square.sqrt());
                        }
                    }
                }
            }
        }
        ways
    }

    fn open(&mut self, tx: i32, ty: i32) -> &mut [f32; (TILE * TILE) as usize] {
        let row = &mut self.of[(ty * W + tx) as usize];
        if *row == Self::NOWHERE {
            *row = self.tiles.len() as u16;
            self.tiles.push([Self::FAR; (TILE * TILE) as usize]);
        }
        &mut self.tiles[*row as usize]
    }

    /// Whether one is on a tile or beside it.
    fn are_near(&self, tx: i32, ty: i32) -> bool {
        (-1..=1).any(|dy| (-1..=1).any(|dx| {
            let (tx, ty) = (tx + dx, ty + dy);
            (0..W).contains(&tx) && (0..H).contains(&ty) && self.of[(ty * W + tx) as usize] != Self::NOWHERE
        }))
    }

    fn at(&self, x: i32, y: i32) -> f32 {
        if !(0..WORLD_W).contains(&x) || !(0..WORLD_H).contains(&y) {
            return Self::FAR;
        }
        let row = self.of[(y / TILE * W + x / TILE) as usize];
        self.tiles.get(row as usize).map_or(Self::FAR, |tile| tile[(y % TILE * TILE + x % TILE) as usize])
    }
}

/// The tiles that some columns and rows of pixels touch.
fn tiles_of(across: &Range<i32>, down: &Range<i32>) -> impl Iterator<Item = (i32, i32)> + use<> {
    let (from, to) = (across.start / TILE, (across.end + TILE - 1) / TILE);
    (down.start / TILE..(down.end + TILE - 1) / TILE).flat_map(move |ty| (from..to).map(move |tx| (tx, ty)))
}

/// How warm a pixel is, in the numbers of `Sides`.
fn warm_of(climate: u8) -> i32 {
    if climate == OWN { THE_THIRD } else { climate as i32 * 256 / 255 }
}

/// What fills the gaps between them.
const GROUT: u32 = 0x81768A;

/// How stones lie on a way: one somewhere in every cell, and every pixel
/// belongs to the nearest one.
struct Floor {
    /// Width and height of a cell, and how far every second row is shifted.
    cell: (i32, i32),
    shifted: i32,
    /// Where in its cell a stone can be: the first place, and how many.
    from: (i32, i32),
    spread: (u32, u32),
    seed: u32,
    /// How much flatter than wide the stones are.
    flat: f32,
    gap: f32,
    /// Further from its middle than this no stone reaches.
    reach: f32,
}

/// Flat stones of a mosaic.
const MOSAIC: Floor =
    Floor { cell: (9, 9), shifted: 0, from: (0, 0), spread: (8, 8), seed: 45, flat: 1.25, gap: 1.3, reach: f32::MAX };
/// Worn cobbles in rows, small and round.
const COBBLES: Floor =
    Floor { cell: (9, 6), shifted: 4, from: (3, 2), spread: (4, 3), seed: 145, flat: 1.4, gap: 1.2, reach: 5.2 };

/// The middle of a stone and its number.
type Stone = (i32, i32, u32);

impl Floor {
    /// The stone of a cell.
    fn stone(&self, gx: i32, gy: i32) -> Stone {
        let r = hash(gx, gy, self.seed);
        let x = gx * self.cell.0 + gy.rem_euclid(2) * self.shifted + self.from.0 + (r % self.spread.0) as i32;
        (x, gy * self.cell.1 + self.from.1 + ((r >> 8) % self.spread.1) as i32, r >> 16)
    }

    /// The middle and number of the stone at a point, and whether the point lies
    /// in a gap between stones. `stone` tells what is in a cell.
    fn at(&self, x: i32, y: i32, stone: impl Fn(i32, i32) -> Stone) -> ((i32, i32), u32, bool) {
        let row = y.div_euclid(self.cell.1);
        let (mut near, mut next, mut best) = (f32::MAX, f32::MAX, (0, 0, 0));
        for gy in row - 1..=row + 1 {
            let col = (x - gy.rem_euclid(2) * self.shifted).div_euclid(self.cell.0);
            for gx in col - 1..=col + 1 {
                let it = stone(gx, gy);
                let (dx, dy) = ((x - it.0) as f32, (y - it.1) as f32 * self.flat);
                let d = dx * dx + dy * dy;
                if d < near {
                    (next, near, best) = (near, d, it);
                } else if d < next {
                    next = d;
                }
            }
        }
        let near = near.sqrt();
        ((best.0, best.1), best.2, next.sqrt() - near <= self.gap || near > self.reach)
    }
}

/// The stone of a mosaic at a point, see `Floor::at`.
fn mosaic(x: i32, y: i32) -> ((i32, i32), u32, bool) {
    MOSAIC.at(x, y, |gx, gy| MOSAIC.stone(gx, gy))
}

/// The stones that the pixels of a tile belong to, and those of the rows right
/// above and below it.
struct Stones([[Laid; TILE as usize]; TILE as usize + 2]);

#[derive(Clone, Copy, Default, PartialEq)]
struct Laid {
    number: u32,
    gap: bool,
    /// Whether this stone is a part of a way. A few lie loose beside it.
    laid: bool,
}

impl Stones {
    /// `None` if none of them is a part of a way.
    fn new(floor: &'static Floor, ways: &Ways, tx: i32, ty: i32) -> Option<Self> {
        if !ways.are_near(tx, ty) {
            return None;
        }
        // Looked up once, and not again for every pixel.
        let (x0, y0) = (tx * TILE, ty * TILE - 1);
        let first = ((x0 - floor.shifted).div_euclid(floor.cell.0) - 1, y0.div_euclid(floor.cell.1) - 1);
        let cells: [[Stone; 7]; 7] =
            std::array::from_fn(|row| std::array::from_fn(|col| floor.stone(first.0 + col as i32, first.1 + row as i32)));
        let is_laid = |(x, y, number): Stone| {
            let inside = ways.at(x, y);
            inside > 1.0 || (inside > -7.0 && number % 7 == 0)
        };
        if !cells.iter().flatten().any(|stone| is_laid(*stone)) {
            return None;
        }
        Some(Stones(std::array::from_fn(|row| std::array::from_fn(|col| {
            let cell = |gx: i32, gy: i32| cells[(gy - first.1) as usize][(gx - first.0) as usize];
            let ((x, y), number, gap) = floor.at(x0 + col as i32, y0 + row as i32, cell);
            Laid { number, gap, laid: is_laid((x, y, number)) }
        }))))
    }
}

/// The pixels of a tile.
fn pixels(tx: i32, ty: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..TILE * TILE).map(move |n| (tx * TILE + n % TILE, ty * TILE + n / TILE))
}

/// Every column of pixels ends at its own height, so the edge of moss looks
/// like blades hanging over what is below it.
fn blade(x: i32) -> i32 {
    [0, 2, 1, 4, 0, 3, 1, 5, 2, 0, 3][hash(x, 0, 55) as usize % 11]
}

/// Moss grows in layers, 1 to 3.
fn layer(x: i32, y: i32) -> u8 {
    let y = y + blade(x);
    height_of_moss(noise(x, y, 54, 57), noise(x, y, 21, 58), noise(x, y, 8, 59))
}

fn height_of_moss(wide: f32, middle: f32, small: f32) -> u8 {
    let v = wide * 0.55 + middle * 0.3 + small * 0.15;
    1 + (v > 0.45) as u8 + (v > 0.6) as u8
}

/// The two sides of an isle mix in steps, like everything drawn in pixels.
fn in_steps(warm: f32, x: i32, y: i32) -> i32 {
    let dither = bayer(x, y) as f32 / 16.0 - 0.5;
    ((warm * 6.0 + dither * 0.9 + 0.5) as i32).clamp(0, 6) * 256 / 6
}

/// Dry sand in three tones.
fn sand_tone(x: i32, y: i32) -> usize {
    let n = noise(x, y, 17, 53) * 0.6 + noise(x, y, 5, 54) * 0.4;
    let dither = bayer(x, y) as f32 / 16.0 - 0.5;
    ((n * 1.5 - 0.25) * 3.0 + dither * 0.55).clamp(0.0, 2.0) as usize
}

/// How far the rock hangs down below an edge at `x`, `y`.
fn rock_length(x: i32, y: i32) -> i32 {
    let spike = noise(x, y / 40, 9, 46) * 0.65 + noise(x, y / 40, 4, 47) * 0.35;
    16 + (spike * spike * 74.0) as i32
}

/// Hanging rock `dy` pixels below an edge at `x`, `y`. `None` where it is
/// worn away.
fn rock(x: i32, y: i32, dy: i32, long: i32, warm: i32) -> Option<u32> {
    let t = dy as f32 / long as f32;
    // Rounded columns of rock with layers across them.
    let column = noise(x, 0, 6, 48) * 2.6 - t * 1.7 + 1.0;
    let layer = (dy + (noise(x, y, 22, 49) * 14.0) as i32) % 9 == 0;
    let level = (column + layer as i32 as f32 * 0.9).clamp(0.0, 3.0) as usize;
    let color = if dy < 2 { shade(MOSS.at(0, warm), 76) } else { ROCK.at(level, warm) };
    (t < 0.75 || bayer(x, y + dy) as f32 / 16.0 > (t - 0.75) * 4.0).then_some(color)
}

/// A plank of a dock. `upright` ones run up and down.
fn plank(x: i32, y: i32, upright: bool, warm: i32) -> u32 {
    let (along, over) = if upright { (x, y) } else { (y, x) };
    let plank = along.div_euclid(5);
    let wood = WOOD.at(hash(plank, 0, 71) as usize % 4, warm);
    match along.rem_euclid(5) {
        0 => GAP.at(0, warm),
        1 => shade(wood, 113),
        _ if hash(over / 5, plank, 72) % 9 == 0 => shade(wood, 88),
        _ => wood,
    }
}

/// The quay is laid of large old stones.
fn slab(x: i32, y: i32) -> u32 {
    let row = y.div_euclid(9);
    let shifted = x + row.rem_euclid(3) * 6 + (hash(0, row, 150) % 5) as i32;
    let (n, along, down) = (shifted.div_euclid(17), shifted.rem_euclid(17), y.rem_euclid(9));
    let r = hash(n, row, 151);
    let base = THIRD.stone[r as usize % 4];
    match () {
        _ if along == 0 || down == 0 => shade(base, 64),
        _ if down == 1 || along == 1 => shade(base, 116),
        _ if hash(x / 2, y, 152) % 23 == 0 => shade(base, 88),
        _ => base,
    }
}

/// Whether the planks of a dock run up and down on this tile: across the
/// longer way over it.
fn is_upright(dock: &impl Fn(i32, i32) -> bool, tx: i32, ty: i32) -> bool {
    let run = |dx: i32, dy: i32| (1..12).take_while(|n| dock(tx + dx * n, ty + dy * n)).count();
    run(1, 0) + run(-1, 0) > run(0, 1) + run(0, -1)
}

/// The sides of a dock tile where the dock ends.
fn draw_dock_edge(
    tx: i32, ty: i32, dock: &impl Fn(i32, i32) -> bool, warm: i32, mut put: impl FnMut(i32, i32, u32),
) {
    let (x0, y0) = (tx * TILE, ty * TILE);
    for n in 0..TILE {
        if !dock(tx - 1, ty) {
            put(x0, y0 + n, shade(WOOD.at(3, warm), 72));
        }
        if !dock(tx + 1, ty) {
            put(x0 + TILE - 1, y0 + n, shade(WOOD.at(3, warm), 72));
        }
        if !dock(tx, ty - 1) {
            put(x0 + n, y0, shade(WOOD.at(2, warm), 112));
        }
    }
}

/// The front of a dock tile and its legs, just below the tile.
fn draw_dock_face(tx: i32, ty: i32, warm: i32, mut put: impl FnMut(i32, i32, u32)) {
    let (x0, y0) = (tx * TILE, ty * TILE + TILE);
    for (dx, dy) in (0..4).flat_map(|dy| (0..TILE).map(move |dx| (dx, dy))) {
        let color = if dy == 0 { shade(WOOD.at(2, warm), 108) } else { shade(WOOD.at(3, warm), 78 - dy * 8) };
        put(x0 + dx, y0 + dy, color);
    }
    for (dx, dy) in (4..9).flat_map(|dy| (0..3).map(move |dx| (dx, dy))) {
        for x in [x0 + 1, x0 + TILE - 4] {
            put(x + dx, y0 + dy, shade(WOOD.at(3, warm), 62 - dx * 8));
        }
    }
}

/// The water in the shadow of a dock tile.
fn dock_shadow(tx: i32, ty: i32) -> impl Iterator<Item = (i32, i32)> {
    (4..11).flat_map(move |dy| (0..TILE).map(move |dx| (tx * TILE + dx, ty * TILE + TILE + dy)))
}

/// Grass, a star flower, frost or a shell on ground of the colour `base`.
/// `r` decides about it, and the number beside the tile is how lush it is at
/// least.
fn draw_detail(
    (x, y): (i32, i32), r: u32, (tile, least): (Tile, u32), base: u32, warm: i32, mut put: impl FnMut(i32, i32, u32),
) {
    let roll = (r >> 14) % 100;
    let (dark, light) = (shade(base, 84), shade(base, 118));
    let own = warm == THE_THIRD;
    let warm = own || warm > 128;
    let lush = (((noise(x, y, 34, 66) - 0.3) * 130.0) as u32).max(least);
    match tile {
        Tile::Bloom if roll < lush * 2 / 3 => {
            // Four petals; a different flower in every patch.
            let kind = (noise(x, y, 60, 64) * 3.0) as usize % 3;
            let petal = if own {
                THIRD.flowers[kind]
            } else if warm {
                [0xFFF1DC, 0xFFE08E, 0xBFE8D0][kind]
            } else {
                [0xE9F6FF, 0xD9C2FF, 0xA8F6FF][kind]
            };
            put(x, y + 1, dark);
            for (dx, dy) in [(0, -1), (-1, 0), (1, 0)] {
                put(x + dx, y + dy, petal);
            }
            put(x, y, if own { THIRD.heart } else if warm { 0xE8703C } else { 0x5B7DB8 });
        }
        Tile::Moss | Tile::Bloom if roll < 8 + lush => {
            const GRASS: [&[(i32, i32)]; 4] = [
                &[(-2, -1), (-1, 0), (0, -2), (0, -1), (0, 0), (1, 0), (2, -1)],
                &[(0, 0), (0, -1), (2, 0), (2, -1), (2, -2), (4, 0)],
                &[(-1, -1), (0, 0), (1, -1), (1, -2)],
                &[(0, 0), (1, 0), (3, 1), (-2, 1)],
            ];
            const FROST: [&[(i32, i32)]; 2] =
                [&[(0, -2), (0, 2), (-2, 0), (2, 0), (0, 0)], &[(0, 0), (3, -1), (1, 2)]];
            let frost = !warm && r >> 22 & 1 == 0;
            let shape = match frost {
                true => FROST[(r >> 24) as usize % 2],
                false => GRASS[(r >> 24) as usize % 4],
            };
            for &(dx, dy) in shape {
                put(x + dx, y + dy, if dy < 0 || frost { light } else { dark });
            }
        }
        Tile::Sand if roll < 8 => {
            put(x, y, 0xFFFFFF);
            put(x + 1, y, if warm { 0xF08E86 } else { 0x86ADD8 });
            put(x, y + 1, dark);
        }
        Tile::Sand if roll < 30 => {
            put(x, y, dark);
            put(x + 1, y, dark);
        }
        _ => {}
    }
}

/// Where petals fall from a tree or a bush, and their two colours. `seed`
/// scatters them; the second colour is `None` for the small ones.
fn petals(o: &Object, seed: i32) -> impl Iterator<Item = (i32, i32, u32, Option<u32>)> {
    const PETALS: [[u32; 2]; 4] =
        [[0xFFC2AC, 0xF29A92], [0xFFDD9E, 0xF4B46E], [0xDCC4F2, 0xB294DC], [0xB4E2BE, 0x74BE9E]];
    let (count, reach) = match o.kind {
        Prop::CloudTree => (16 + o.look as i32 % 3 * 22, 16.0 + (o.look % 3) as f32 * 13.0),
        Prop::Bush if o.look < 12 => (9, 17.0),
        _ => (0, 0.0),
    };
    let (ox, oy, [color, other]) = (o.x, o.y, PETALS[o.look as usize / 3 % 4]);
    (0..count).map(move |k| {
        let r = hash(seed, k, 65);
        let (a, far) = ((r % 628) as f32 / 100.0, ((r >> 10) % 100) as f32 / 100.0);
        let far = far.sqrt() * reach;
        let (x, y) = (ox + (a.cos() * far) as i32, oy + (a.sin() * far * 0.5) as i32 + 1);
        (x, y, color, (r >> 24 & 1 == 0).then_some(other))
    })
}

impl Ground {
    pub fn paint(map: &Map) -> Self {
        if map.is_lake() { Ground::paint_lake(map) } else { Ground::paint_isle(map) }
    }

    /// Nothing but its size.
    pub fn none(w: i32, h: i32) -> Self {
        let all = (w * h) as usize;
        Ground { w, h, land: vec![0; all], depth: vec![0; all], warm: vec![OWN; all], plan: None, hanging: Vec::new() }
    }

    /// Paints again what looks different after these tiles changed, and
    /// returns the pixels that may have changed: left, top, right, bottom.
    /// Trees and bushes that came or went are noticed too, because petals lie
    /// around them, and so is another climate.
    pub fn repaint(&mut self, map: &Map, tiles: &[(i32, i32)]) -> [i32; 4] {
        let known = self.plan.as_ref().is_some_and(|plan| plan.is_for(map));
        if !known {
            *self = Ground::paint(map);
            return [0, 0, self.w, self.h];
        }
        self.repaint_isle(map, tiles)
    }

    fn paint_lake(map: &Map) -> Self {
        let size = (WORLD_W * WORLD_H) as usize;
        let mut g = Ground {
            w: WORLD_W, h: WORLD_H, land: vec![0; size], depth: vec![0; size], warm: vec![0; size], plan: None, hanging: Vec::new(),
        };
        // Distances in tiles, more than 0 inside. Smooth, so that shores bend
        // instead of following the corners of tiles.
        let all = REALMS.map(|r| (0..W * H).map(|i| r.shape(i % W, i / W)).collect::<Vec<_>>());
        let shapes: Vec<(Realm, Shape)> = (0..all[0].len()).map(|i| nearest(all.each_ref().map(|shapes| shapes[i]))).collect();
        g.choose_climates(&all, &shapes);
        g.paint_land(map, &shapes);
        g.scatter_details(map);
        g.drop_petals(map);
        g.cut_banks(map);
        g.lay_docks(map);
        g.warm_stones(map);
        g.hanging = g.land.iter().zip(&g.depth).map(|(land, depth)| *land == 0 && *depth == 0).collect();
        g.hang_rocks(&shapes);
        g.hang_bridges(map);
        g.hanging = Vec::new();
        g
    }

    /// Moss, meadows, sand and ways, and how deep the water is.
    fn paint_land(&mut self, map: &Map, shapes: &[(Realm, Shape)]) {
        /// Shores are never further out than this from where they should be.
        const ROUGH: f32 = 0.24;
        let grid = |of: fn(&Shape) -> f32| Grid(shapes.iter().map(|s| of(&s.1)).collect());
        let (land, water, beach, deep) = (grid(|s| s.land), grid(|s| s.water), grid(|s| s.beach), grid(|s| s.deep));
        let bloom = Grid::new(|x, y| if map.tile(x, y) == Tile::Bloom { 1.0 } else { 0.0 });
        let ways = Ways::new(&map.paving);
        for (tx, ty) in (0..W * H).map(|i| (i % W, i / W)) {
            let land = land.around(tx, ty);
            // Most of the world is sky, where nothing has to be worked out.
            if land.0.iter().flatten().all(|l| *l < -ROUGH) {
                continue;
            }
            let [water, beach, deep, meadow] = [&water, &beach, &deep, &bloom].map(|g| g.around(tx, ty));
            let meadow_below = bloom.around(tx, ty + 1);
            let (x0, y0) = (tx * TILE, ty * TILE);
            let (wide, small) = (sheet::<16>(x0, y0, 7, 41), sheet::<16>(x0, y0, 3, 42));
            let layers = layers_of(tx, ty);
            let own = self.warm_at(x0 + 8, y0 + 8) == THE_THIRD;
            let stones = Stones::new(if own { &COBBLES } else { &MOSAIC }, &ways, tx, ty);
            for (x, y) in pixels(tx, ty) {
                let i = (y * WORLD_W + x) as usize;
                let (col, row) = ((x - x0) as usize, (y - y0) as usize);
                let here = (col, row);
                let rough = (wide[row][col] - 0.5) * 0.34 + (small[row][col] - 0.5) * 0.14;
                if land.at(here) < rough {
                    continue;
                }
                let dither = bayer(x, y) as f32 / 16.0 - 0.5;
                let shore = water.at(here);
                let wetness = shore + rough + 0.5;
                if wetness > 0.5 {
                    let near = (shore / 3.6).clamp(0.0, 1.0);
                    let depth = near * 0.5 + (deep.at(here) * 0.7 + 0.5).clamp(0.0, 1.0) * 0.5;
                    self.depth[i] = (depth * 254.0) as u8 + 1;
                    continue;
                }
                let warm = warm_of(self.warm[i]);
                let sandy = beach.at(here) + rough + 0.5;
                let trodden = ways.at(x, y) + rough * 6.0;
                let moss = |sides: &Sides<5>| {
                    let layer = layers[row + 2][col];
                    // A layer throws a thin shadow on the one below it.
                    let shadow = layers[row + 1][col] > layer || layers[row][col] > layer;
                    let color = sides.at(layer as usize, warm);
                    if shadow { shade(color, 87) } else { color }
                };
                // Whole stones only: the edge of a way is where they end.
                let stone = stones.as_ref().map(|s| s.0[row + 1][col]).unwrap_or_default();
                let color = match &stones {
                    Some(Stones(rows)) if stone.laid && !stone.gap => {
                        let base = STONE.at(stone.number as usize / 7 % 4, warm);
                        let ends = |row: usize| rows[row][col].gap || rows[row][col].number != stone.number;
                        // The cobbles of the harbour are round from many feet.
                        match () {
                            _ if ends(row) => shade(base, if own { 118 } else { 126 }),
                            _ if own && ends(row + 2) => shade(base, 84),
                            _ => base,
                        }
                    }
                    Some(_) if trodden > 1.0 || stone.laid => {
                        if own && stone.gap { GROUT } else { shade(MOSS.at(0, warm), 90) }
                    }
                    _ if sandy > 0.5 => match wetness {
                        w if w > 0.42 => shade(WET_SAND.at(0, warm), 86),
                        w if w > 0.32 + dither * 0.05 => WET_SAND.at(0, warm),
                        _ if sandy < 0.56 => shade(SAND.at(0, warm), 88),
                        _ => SAND.at(sand_tone(x, y), warm),
                    },
                    // Moss hangs over the sand and the path in a darker rim.
                    _ if sandy > 0.43 || trodden > -1.5 => shade(MOSS.at(0, warm), 82),
                    _ => {
                        let below = row + blade(x) as usize;
                        let meadow = match below.checked_sub(TILE as usize) {
                            Some(below) => meadow_below.at((col, below)),
                            None => meadow.at((col, below)),
                        };
                        moss(if meadow + rough > 0.5 { &BLOOM } else { &MOSS })
                    }
                };
                self.land[i] = OPAQUE | color;
            }
        }
    }

    /// Every island has its own climate up to its edge. In the sky between two
    /// of them their air is woven into each other.
    fn choose_climates(&mut self, all: &[Vec<Shape>; 3], shapes: &[(Realm, Shape)]) {
        /// As far as this from the middle between two islands, in tiles.
        const WOVEN: f32 = 7.0;
        // Far out the numbers of `land` grow much faster than the distance.
        let far = |land: f32| if land < 0.0 { (1.0 - (1.0 - land * 0.1).sqrt()) * 20.0 } else { land };
        let lands = all.each_ref().map(|shapes| Grid(shapes.iter().map(|s| far(s.land)).collect()));
        let drifts = Grid::new(|x, y| (noise(x, y, 4, 67) - 0.5) * 0.9 + (noise(x, y, 2, 62) - 0.5) * 0.4);
        for ty in 0..H {
            for tx in 0..W {
                let (realm, here) = shapes[(ty * W + tx) as usize];
                let second = REALMS
                    .into_iter()
                    .zip(&lands)
                    .filter(|(r, _)| *r != realm)
                    .map(|(_, l)| l.0[(ty * W + tx) as usize])
                    .fold(f32::MIN, f32::max);
                let pure = here.land > -0.8 || far(here.land) - second > WOVEN * 2.0 + 2.0;
                if pure {
                    for y in ty * TILE..(ty + 1) * TILE {
                        self.warm[(y * WORLD_W + tx * TILE) as usize..][..TILE as usize].fill(climate(realm));
                    }
                    continue;
                }
                let (near, drifts) = (lands.each_ref().map(|l| l.around(tx, ty)), drifts.around(tx, ty));
                for (x, y) in pixels(tx, ty) {
                    let here = ((x - tx * TILE) as usize, (y - ty * TILE) as usize);
                    // Like everything else in the sky: in wide drifts that are
                    // dithered into each other.
                    let drift = drifts.at(here);
                    let grain = drift + (bayer(x, y) as f32 / 16.0 - 0.47) * 0.5;
                    let pull = |n: usize| [grain, -grain, drift * 0.5][n] * WOVEN;
                    let near: [f32; 3] = std::array::from_fn(|n| near[n].at(here) + pull(n));
                    let realm = REALMS[(0..3).max_by(|a, b| near[*a].total_cmp(&near[*b])).unwrap_or(0)];
                    self.warm[(y * WORLD_W + x) as usize] = climate(realm);
                }
            }
        }
    }

    /// Where a pixel is in `land`, `depth` and `warm`. What lies outside has the
    /// place of the nearest one inside.
    pub fn index(&self, x: i32, y: i32) -> usize {
        (y.clamp(0, self.h - 1) * self.w + x.clamp(0, self.w - 1)) as usize
    }

    pub fn has(&self, x: i32, y: i32) -> bool {
        (0..self.w).contains(&x) && (0..self.h).contains(&y)
    }

    fn is_sky(&self, x: i32, y: i32) -> bool {
        let i = (y * self.w + x) as usize;
        self.land[i] == 0 && self.depth[i] == 0
    }

    fn warm_at(&self, x: i32, y: i32) -> i32 {
        warm_of(self.warm[self.index(x, y)])
    }

    fn put(&mut self, x: i32, y: i32, color: u32) {
        if self.has(x, y) {
            let i = (y * self.w + x) as usize;
            self.land[i] = OPAQUE | color;
            self.depth[i] = 0;
        }
    }

    fn color(&self, x: i32, y: i32) -> u32 {
        self.land[self.index(x, y)]
    }

    /// Grass, star flowers, frost and shells, dense in some places and
    /// sparse in others.
    fn scatter_details(&mut self, map: &Map) {
        const CELL: i32 = 8;
        for cy in 1..WORLD_H / CELL - 1 {
            for cx in 1..WORLD_W / CELL - 1 {
                let r = hash(cx, cy, 61);
                let x = cx * CELL + (r >> 4) as i32 % CELL;
                let y = cy * CELL + (r >> 9) as i32 % CELL;
                // Only on ground that is the same all around.
                let spots = [(x - 3, y - 3), (x + 3, y - 3), (x - 3, y + 2), (x + 3, y + 2)];
                let tile = map.tile_at(x, y);
                if spots.iter().any(|&(sx, sy)| {
                    map.tile_at(sx, sy) != tile || self.color(sx, sy) < OPAQUE
                }) {
                    continue;
                }
                let base = self.color(x, y) & 0xFF_FFFF;
                let warm = self.warm_at(x, y);
                draw_detail((x, y), r, (tile, 0), base, warm, |x, y, color| self.put(x, y, color));
            }
        }
    }

    /// Fallen petals under the trees, in the colour of the tree.
    fn drop_petals(&mut self, map: &Map) {
        for (n, o) in map.objects.iter().enumerate() {
            for (x, y, color, other) in petals(o, n as i32) {
                if matches!(map.tile_at(x, y), Tile::Moss | Tile::Bloom | Tile::Path) && self.color(x, y) >= OPAQUE {
                    self.put(x, y, color);
                    if let Some(other) = other {
                        self.put(x + 1, y, other);
                    }
                }
            }
        }
    }

    fn lay_docks(&mut self, map: &Map) {
        let dock = |tx: i32, ty: i32| map.tile(tx, ty) == Tile::Dock;
        for ty in 0..H {
            for tx in 0..W {
                if !dock(tx, ty) {
                    continue;
                }
                let upright = is_upright(&dock, tx, ty);
                for (x, y) in pixels(tx, ty) {
                    let warm = self.warm_at(x, y);
                    self.put(x, y, if third::on_quay(tx, ty) { slab(x, y) } else { plank(x, y, upright, warm) });
                }
                if third::on_quay(tx, ty) {
                    self.finish_quay(tx, ty, &dock);
                } else {
                    self.finish_dock_edge(tx, ty, &dock);
                }
            }
        }
        // Posts at the corners and along the sides.
        for ty in 0..H {
            for tx in 0..W {
                let side = |dx: i32| dock(tx, ty) && !dock(tx + dx, ty) && !third::on_quay(tx, ty);
                let below = ((ty * TILE + 8) * WORLD_W + tx * TILE + 8) as usize;
                if (tx + ty) % 2 == 0 && self.depth[below] > 0 {
                    for (on, x) in [(side(-1), tx * TILE), (side(1), tx * TILE + TILE - 3)] {
                        if on {
                            self.post(x, ty * TILE + 1);
                        }
                    }
                }
            }
        }
    }

    fn finish_dock_edge(&mut self, tx: i32, ty: i32, dock: &impl Fn(i32, i32) -> bool) {
        let (x0, y0) = (tx * TILE, ty * TILE);
        let warm = self.warm_at(x0 + 8, y0 + 8);
        draw_dock_edge(tx, ty, dock, warm, |x, y, color| self.put(x, y, color));
        if dock(tx, ty + 1) || self.color(x0 + 8, y0 + TILE + 2) >= OPAQUE {
            return;
        }
        draw_dock_face(tx, ty, warm, |x, y, color| self.put(x, y, color));
        for (x, y) in dock_shadow(tx, ty) {
            if let Some(px) = self.land.get_mut((y * WORLD_W + x) as usize)
                && *px < OPAQUE
            {
                *px = SHADED;
            }
        }
    }

    /// Where the quay ends: an edge of long stones, a wall down to the water
    /// with its shadow, and here and there a bollard for a rope.
    fn finish_quay(&mut self, tx: i32, ty: i32, dock: &impl Fn(i32, i32) -> bool) {
        for (on, x) in [(!dock(tx - 1, ty), tx * TILE), (!dock(tx + 1, ty), tx * TILE + TILE - 1)] {
            for dy in 0..if on { TILE } else { 0 } {
                self.put(x, ty * TILE + dy, shade(THIRD.stone[0], 62));
            }
        }
        if third::on_quay(tx, ty + 1) {
            return;
        }
        let (x0, y0) = (tx * TILE, ty * TILE + TILE);
        for (x, dy) in (x0..x0 + TILE).flat_map(|x| (-5..0).map(move |dy| (x, dy))) {
            let n = (x + 7).div_euclid(21);
            let seam = (x + 7).rem_euclid(21) == 0 || dy == -5;
            let base = mix(THIRD.stone[2], THIRD.stone[1], (hash(n, 3, 147) % 200) as i32);
            self.put(x, y0 + dy, if seam { shade(base, 66) } else { shade(base, if dy == -4 { 124 } else { 108 }) });
        }
        if dock(tx, ty + 1) || self.color(x0 + 8, y0 + 2) >= OPAQUE {
            return;
        }
        for (x, dy) in (x0..x0 + TILE).flat_map(|x| (0..9).map(move |dy| (x, dy))) {
            let row = dy / 4;
            let along = (x + row * 6).rem_euclid(13);
            let stone = hash((x + row * 6).div_euclid(13), row, 148) % 20;
            let weed = dy > 5 && hash(x / 2, dy, 149) % 3 == 0;
            let level = 62 - dy * 3 + stone as i32 / 2 - if along == 0 || dy % 4 == 3 { 22 } else { 0 };
            self.put(x, y0 + dy, if weed { 0x3F6660 } else { shade(THIRD.stone[1], level) });
        }
        for (x, y) in (x0..x0 + TILE).flat_map(|x| (9..16).map(move |dy| (x, y0 + dy))) {
            if let Some(px) = self.land.get_mut((y * WORLD_W + x) as usize)
                && *px < OPAQUE
            {
                *px = SHADED;
            }
        }
        if (tx - third::ISLAND.at.0) % 4 == 3 {
            self.bollard(x0 + 5, y0 - 10);
        }
    }

    /// Short and round, of dark iron.
    fn bollard(&mut self, x: i32, y: i32) {
        const ROWS: [&str; 7] = [".3332.", "433321", ".2221.", ".3221.", ".3221.", "332211", ".1111."];
        for (row, dy) in ROWS.iter().zip(0..) {
            for (letter, dx) in row.chars().zip(0..).filter(|l| l.0 != '.') {
                self.put(x + dx, y + dy, [0x2A2236, 0x3A3048, 0x544862, 0x7C6E86, 0xB0A2AC][letter as usize - '0' as usize]);
            }
        }
    }

    /// Under the lanterns of the harbour the stones are always a little golden.
    fn warm_stones(&mut self, map: &Map) {
        let lights = map.objects.iter().filter(|o| matches!(o.kind, Prop::Lantern | Prop::Shop | Prop::BellTower));
        for o in lights {
            if self.warm_at(o.x, o.y) != THE_THIRD {
                continue;
            }
            let (wide, high, down) = if o.kind == Prop::Lantern { (34.0f32, 19.0f32, 2) } else { (50.0, 26.0, 10) };
            for (dx, dy) in (-high as i32..=high as i32).flat_map(|dy| (-wide as i32..=wide as i32).map(move |dx| (dx, dy))) {
                let (x, y) = (o.x + dx, o.y + down + dy);
                let far = ((dx as f32 / wide).powi(2) + (dy as f32 / high).powi(2)).sqrt();
                let steps = ((1.0 - far) * 4.0 + bayer(x, y) as f32 / 16.0) as i32;
                if far < 1.0 && steps > 0 && self.color(x, y) >= OPAQUE && self.warm_at(x, y) == THE_THIRD {
                    let lit = mix(self.color(x, y) & 0xFF_FFFF, 0xFFC884, steps * 21);
                    self.put(x, y, lit);
                }
            }
        }
    }

    fn post(&mut self, x: i32, y: i32) {
        let warm = self.warm_at(x, y);
        let wood = |n: usize| WOOD.at(n, warm);
        for dy in 0..7 {
            for dx in 0..3 {
                let color = match (dx, dy) {
                    (_, 0) => shade(wood(2), 130),
                    (0, _) => shade(wood(2), 104),
                    (1, _) => wood(0),
                    _ => shade(wood(3), 70),
                };
                self.put(x + dx, y + dy, if dy == 2 { mix(color, 0xFFF4E4, 170) } else { color });
            }
        }
    }
}

#[cfg(test)]
mod tests;
