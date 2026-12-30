//! Paints the whole ground once: moss, sand, paths, docks and the cliffs of
//! the island. Water and sky stay empty here because they move every frame.

use crate::canvas::{OPAQUE, bayer, mix, shade};
use pup_shared::map::{H, Map, Prop, TILE, Tile, W, hash, noise, shape, warmth};

pub const WORLD_W: i32 = W * TILE;
pub const WORLD_H: i32 = H * TILE;

/// The same surface on the cold and on the warm side.
struct Sides<const N: usize> {
    cold: [u32; N],
    warm: [u32; N],
}

const MOSS: Sides<5> = Sides {
    cold: [0x36457A, 0x41548A, 0x4E6599, 0x5E78A8, 0x7590BA],
    warm: [0xB55C76, 0xC66C7E, 0xD67E86, 0xE39390, 0xEFAC9C],
};
const BLOOM: Sides<5> = Sides {
    cold: [0x4A4C92, 0x575DA2, 0x676FB1, 0x7B86C0, 0x95A2D0],
    warm: [0xCB7272, 0xDB8576, 0xE99B7F, 0xF3B38C, 0xFACB9F],
};
const SAND: Sides<3> = Sides { cold: [0xB4C8E6, 0xCBDCF1, 0xE6F0FB], warm: [0xF6BFA6, 0xFCD2B6, 0xFFE5CC] };
const WET_SAND: Sides<1> = Sides { cold: [0x86A2D0], warm: [0xDB8F93] };
const STONE: Sides<4> = Sides {
    cold: [0x98B2DA, 0xA9C2E4, 0xBCD3EE, 0xCFE2F7],
    warm: [0xF6CDA8, 0xFBDAB8, 0xFFE6C8, 0xF3BFA6],
};
const WOOD: Sides<4> = Sides {
    cold: [0x86A8D8, 0x98BAE6, 0xADCCF1, 0x7898CA],
    warm: [0xDB9C72, 0xE8AF82, 0xF2C296, 0xCD8B69],
};
const GAP: Sides<1> = Sides { cold: [0x35457E], warm: [0x7C405C] };
const ROCK: Sides<4> = Sides {
    cold: [0x1F2450, 0x303968, 0x465386, 0x6577AA],
    warm: [0x44264F, 0x643A62, 0x8A5478, 0xB37690],
};

impl<const N: usize> Sides<N> {
    /// `warm` goes from 0 to 256. Between the two sides lies violet, because
    /// coral and blue on their own would mix to grey.
    fn at(&self, n: usize, warm: i32) -> u32 {
        let color = mix(self.cold[n], self.warm[n], warm);
        let light = ((color >> 16 & 255) * 3 + (color >> 8 & 255) * 6 + (color & 255)) as i32 / 10;
        let between = 128 - (warm - 128).abs();
        mix(color, shade(0x9C74C4, light * 100 / 136), between * 5 / 4)
    }
}

/// Marks water that lies in the shadow of a dock.
pub const SHADED: u32 = 1;

pub struct Ground {
    /// Opaque colours on land, 0 or `SHADED` on water, 0 in the sky.
    pub land: Vec<u32>,
    /// 1 at the shore to 255 in the middle of the lake, 0 where there is no water.
    pub depth: Vec<u8>,
    /// 0 on the cold side to 255 on the warm side.
    pub warm: Vec<u8>,
}

/// One value per tile, read with smooth transitions between tiles.
struct Grid(Vec<f32>);

impl Grid {
    fn new(f: impl Fn(i32, i32) -> f32) -> Self {
        Grid((0..W * H).map(|i| f(i % W, i / W)).collect())
    }

    fn at(&self, x: i32, y: i32) -> f32 {
        let (fx, fy) = ((x as f32 - 7.5) / TILE as f32, (y as f32 - 7.5) / TILE as f32);
        let (ix, iy) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - ix, fy - iy);
        let get = |dx: i32, dy: i32| {
            let (cx, cy) = ((ix as i32 + dx).clamp(0, W - 1), (iy as i32 + dy).clamp(0, H - 1));
            self.0[(cy * W + cx) as usize]
        };
        let top = get(0, 0) + (get(1, 0) - get(0, 0)) * tx;
        let bottom = get(0, 1) + (get(1, 1) - get(0, 1)) * tx;
        top + (bottom - top) * ty
    }
}

/// Flat stones of a mosaic: the middle and number of the stone at a point,
/// and whether the point lies in a gap between stones.
fn mosaic(x: i32, y: i32) -> ((i32, i32), u32, bool) {
    const CELL: i32 = 9;
    let (cx, cy) = (x.div_euclid(CELL), y.div_euclid(CELL));
    let (mut near, mut next, mut stone, mut at) = (f32::MAX, f32::MAX, 0, (0, 0));
    for gy in cy - 1..=cy + 1 {
        for gx in cx - 1..=cx + 1 {
            let r = hash(gx, gy, 45);
            let sx = gx * CELL + (r % 8) as i32;
            let sy = gy * CELL + (r >> 8) as i32 % 8;
            let (dx, dy) = ((x - sx) as f32, (y - sy) as f32 * 1.25);
            let d = (dx * dx + dy * dy).sqrt();
            if d < near {
                (next, near, stone, at) = (near, d, r >> 16, (sx, sy));
            } else if d < next {
                next = d;
            }
        }
    }
    (at, stone, next - near <= 1.3)
}

impl Ground {
    pub fn paint(map: &Map) -> Self {
        let size = (WORLD_W * WORLD_H) as usize;
        let mut g = Ground { land: vec![0; size], depth: vec![0; size], warm: vec![0; size] };
        let flag = |on: bool| if on { 1.0 } else { 0.0 };
        // Distances in tiles, more than 0 inside. Smooth, so that shores bend
        // instead of following the corners of tiles.
        let water = Grid::new(|x, y| {
            let s = shape(x, y);
            ((1.0 - s.lake) / 0.085).min((s.island - 1.0) / 0.4)
        });
        let beach = Grid::new(|x, y| {
            let s = shape(x, y);
            ((1.14 - s.lake) / 0.085).min((s.island - 0.55) / 0.3)
        });
        let deep = Grid::new(|x, y| {
            let s = shape(x, y);
            ((0.62 - s.lake) / 0.067).min((s.island - 1.9) / 0.55)
        });
        let sky = Grid::new(|x, y| (shape(x, y).edge - 1.0) / 0.055);
        // How far inside a path every pixel lies, in pixels.
        let mut path = vec![-99.0f32; size];
        for &(px, py, r) in &map.paving {
            let reach = r as i32 + 8;
            for y in (py as i32 - reach).max(0)..(py as i32 + reach).min(WORLD_H) {
                for x in (px as i32 - reach).max(0)..(px as i32 + reach).min(WORLD_W) {
                    let i = (y * WORLD_W + x) as usize;
                    path[i] = path[i].max(r - (px - x as f32).hypot(py - y as f32));
                }
            }
        }
        let inside_path = |x: i32, y: i32| {
            let on = (0..WORLD_W).contains(&x) && (0..WORLD_H).contains(&y);
            if on { path[(y * WORLD_W + x) as usize] } else { -99.0 }
        };
        let bloom = Grid::new(|x, y| flag(map.tile(x, y) == Tile::Bloom));
        let heat = Grid::new(warmth);
        // Moss grows in layers. Every column of pixels ends at its own height,
        // so the edge of a layer looks like blades hanging over the next.
        let blade = |x: i32| [0, 2, 1, 4, 0, 3, 1, 5, 2, 0, 3][hash(x, 0, 55) as usize % 11];
        let layers: Vec<u8> = (0..size as i32)
            .map(|i| {
                let (x, y) = (i % WORLD_W, i / WORLD_W);
                let y = y + blade(x);
                let v = noise(x, y, 54, 57) * 0.55 + noise(x, y, 21, 58) * 0.3 + noise(x, y, 8, 59) * 0.15;
                1 + (v > 0.45) as u8 + (v > 0.6) as u8
            })
            .collect();

        for y in 0..WORLD_H {
            for x in 0..WORLD_W {
                let i = (y * WORLD_W + x) as usize;
                let rough = (noise(x, y, 7, 41) - 0.5) * 0.34 + (noise(x, y, 3, 42) - 0.5) * 0.14;
                let dither = bayer(x, y) as f32 / 16.0 - 0.5;
                let warm = (heat.at(x, y) + rough * 0.5).clamp(0.0, 1.0);
                g.warm[i] = (warm * 255.0) as u8;
                if sky.at(x, y) + rough > 0.0 {
                    continue;
                }
                let shore = water.at(x, y);
                let wetness = shore + rough + 0.5;
                if wetness > 0.5 {
                    let near = (shore / 3.6).clamp(0.0, 1.0);
                    let depth = near * 0.5 + (deep.at(x, y) * 0.7 + 0.5).clamp(0.0, 1.0) * 0.5;
                    g.depth[i] = (depth * 254.0) as u8 + 1;
                    continue;
                }
                // The two sides mix in steps, like everything drawn in pixels.
                let warm = (((warm * 6.0 + dither * 0.9 + 0.5) as i32).clamp(0, 6)) * 256 / 6;
                let sandy = beach.at(x, y) + rough + 0.5;
                // Whole stones only: the edge of a path is where they end, and
                // a few lie loose beside it.
                let ((mx, my), stone, gap) = mosaic(x, y);
                let middle = inside_path(mx, my);
                let laid = middle > 1.0 || (middle > -7.0 && stone % 7 == 0);
                let trodden = inside_path(x, y) + rough * 6.0;
                let moss = |sides: &Sides<5>| {
                    let above = |up: i32| layers[(i as i32 - up * WORLD_W).max(0) as usize];
                    // A layer throws a thin shadow on the one below it.
                    let shadow = above(1) > layers[i] || above(2) > layers[i];
                    let color = sides.at(layers[i] as usize, warm);
                    if shadow { shade(color, 87) } else { color }
                };
                let color = if laid && !gap {
                    let base = STONE.at(stone as usize / 7 % 4, warm);
                    let ((_, _), above, seam) = mosaic(x, y - 1);
                    if seam || above != stone { shade(base, 126) } else { base }
                } else if trodden > 1.0 || (laid && gap) {
                    shade(MOSS.at(0, warm), 90)
                } else if sandy > 0.5 {
                    let n = noise(x, y, 17, 53) * 0.6 + noise(x, y, 5, 54) * 0.4;
                    let tone = ((n * 1.5 - 0.25) * 3.0 + dither * 0.55).clamp(0.0, 2.0) as usize;
                    match wetness {
                        w if w > 0.42 => shade(WET_SAND.at(0, warm), 86),
                        w if w > 0.32 + dither * 0.05 => WET_SAND.at(0, warm),
                        _ if sandy < 0.56 => shade(SAND.at(0, warm), 88),
                        _ => SAND.at(tone, warm),
                    }
                } else if sandy > 0.43 || trodden > -1.5 {
                    // Moss hangs over the sand and the path in a darker rim.
                    shade(MOSS.at(0, warm), 82)
                } else if bloom.at(x, y + blade(x)) + rough > 0.5 {
                    moss(&BLOOM)
                } else {
                    moss(&MOSS)
                };
                g.land[i] = OPAQUE | color;
            }
        }
        g.scatter_details(map);
        g.drop_petals(map);
        g.lay_docks(map);
        g.drop_cliffs();
        g
    }

    fn is_sky(&self, x: i32, y: i32) -> bool {
        let i = (y * WORLD_W + x) as usize;
        self.land[i] == 0 && self.depth[i] == 0
    }

    fn warm_at(&self, x: i32, y: i32) -> i32 {
        let i = y.clamp(0, WORLD_H - 1) * WORLD_W + x.clamp(0, WORLD_W - 1);
        self.warm[i as usize] as i32 * 256 / 255
    }

    /// Hanging rock below every southern edge of the island.
    fn drop_cliffs(&mut self) {
        for x in 0..WORLD_W {
            for y in (1..WORLD_H).rev() {
                if self.is_sky(x, y - 1) || !self.is_sky(x, y) {
                    continue;
                }
                let warm = self.warm_at(x, y);
                let spike = noise(x, y / 40, 9, 46) * 0.65 + noise(x, y / 40, 4, 47) * 0.35;
                let long = 16 + (spike * spike * 74.0) as i32;
                for dy in 0..long {
                    if y + dy >= WORLD_H || !self.is_sky(x, y + dy) {
                        break;
                    }
                    let t = dy as f32 / long as f32;
                    // Rounded columns of rock with layers across them.
                    let column = noise(x, 0, 6, 48) * 2.6 - t * 1.7 + 1.0;
                    let layer = (dy + (noise(x, y, 22, 49) * 14.0) as i32) % 9 == 0;
                    let level = (column + layer as i32 as f32 * 0.9).clamp(0.0, 3.0) as usize;
                    let color = if dy < 2 { shade(MOSS.at(0, warm), 76) } else { ROCK.at(level, warm) };
                    if t < 0.75 || bayer(x, y + dy) as f32 / 16.0 > (t - 0.75) * 4.0 {
                        self.land[((y + dy) * WORLD_W + x) as usize] = OPAQUE | color;
                    }
                }
                // A light rim where the moss bends over the edge.
                self.land[((y - 1) * WORLD_W + x) as usize] = OPAQUE | MOSS.at(4, warm);
            }
        }
    }

    fn put(&mut self, x: i32, y: i32, color: u32) {
        if (0..WORLD_W).contains(&x) && (0..WORLD_H).contains(&y) {
            let i = (y * WORLD_W + x) as usize;
            self.land[i] = OPAQUE | color;
            self.depth[i] = 0;
        }
    }

    fn color(&self, x: i32, y: i32) -> u32 {
        self.land[(y.clamp(0, WORLD_H - 1) * WORLD_W + x.clamp(0, WORLD_W - 1)) as usize]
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
                let roll = (r >> 14) % 100;
                // Only on ground that is the same all around.
                let spots = [(x - 3, y - 3), (x + 3, y - 3), (x - 3, y + 2), (x + 3, y + 2)];
                let tile = map.tile_at(x, y);
                if spots.iter().any(|&(sx, sy)| {
                    map.tile_at(sx, sy) != tile || self.color(sx, sy) < OPAQUE
                }) {
                    continue;
                }
                let base = self.color(x, y) & 0xFF_FFFF;
                let warm = self.warm_at(x, y) > 128;
                let (dark, light) = (shade(base, 84), shade(base, 118));
                let lush = ((noise(x, y, 34, 66) - 0.3) * 130.0) as u32;
                match tile {
                    Tile::Bloom if roll < lush * 2 / 3 => {
                        // Four petals; a different flower in every patch.
                        let kind = (noise(x, y, 60, 64) * 3.0) as usize % 3;
                        let petal = if warm {
                            [0xFFF1DC, 0xFFE08E, 0xBFE8D0][kind]
                        } else {
                            [0xE9F6FF, 0xD9C2FF, 0xA8F6FF][kind]
                        };
                        self.put(x, y + 1, dark);
                        for (dx, dy) in [(0, -1), (-1, 0), (1, 0)] {
                            self.put(x + dx, y + dy, petal);
                        }
                        self.put(x, y, if warm { 0xE8703C } else { 0x5B7DB8 });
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
                            self.put(x + dx, y + dy, if dy < 0 || frost { light } else { dark });
                        }
                    }
                    Tile::Sand if roll < 8 => {
                        self.put(x, y, 0xFFFFFF);
                        self.put(x + 1, y, if warm { 0xF08E86 } else { 0x86ADD8 });
                        self.put(x, y + 1, dark);
                    }
                    Tile::Sand if roll < 30 => {
                        self.put(x, y, dark);
                        self.put(x + 1, y, dark);
                    }
                    _ => {}
                }
            }
        }
    }

    /// Fallen petals under the trees, in the colour of the tree.
    fn drop_petals(&mut self, map: &Map) {
        const PETALS: [[u32; 2]; 4] =
            [[0xFFC2AC, 0xF29A92], [0xFFDD9E, 0xF4B46E], [0xDCC4F2, 0xB294DC], [0xB4E2BE, 0x74BE9E]];
        for (n, o) in map.objects.iter().enumerate() {
            let (count, reach) = match o.kind {
                Prop::CloudTree => (16 + o.look as i32 % 3 * 22, 16.0 + (o.look % 3) as f32 * 13.0),
                Prop::Bush if o.look < 12 => (9, 17.0),
                _ => continue,
            };
            for k in 0..count {
                let r = hash(n as i32, k, 65);
                let (a, far) = ((r % 628) as f32 / 100.0, ((r >> 10) % 100) as f32 / 100.0);
                let far = far.sqrt() * reach;
                let (x, y) = (o.x + (a.cos() * far) as i32, o.y + (a.sin() * far * 0.5) as i32 + 1);
                if matches!(map.tile_at(x, y), Tile::Moss | Tile::Bloom | Tile::Path) && self.color(x, y) >= OPAQUE {
                    let petal = PETALS[o.look as usize / 3 % 4];
                    self.put(x, y, petal[0]);
                    if r >> 24 & 1 == 0 {
                        self.put(x + 1, y, petal[1]);
                    }
                }
            }
        }
    }

    fn lay_docks(&mut self, map: &Map) {
        let dock = |tx: i32, ty: i32| map.tile(tx, ty) == Tile::Dock;
        let run = |tx: i32, ty: i32, dx: i32, dy: i32| {
            (1..12).take_while(|n| dock(tx + dx * n, ty + dy * n)).count()
        };
        for ty in 0..H {
            for tx in 0..W {
                if !dock(tx, ty) {
                    continue;
                }
                let across = run(tx, ty, 1, 0) + run(tx, ty, -1, 0);
                let down = run(tx, ty, 0, 1) + run(tx, ty, 0, -1);
                let upright = across > down; // planks run up and down
                for py in 0..TILE {
                    for px in 0..TILE {
                        let (x, y) = (tx * TILE + px, ty * TILE + py);
                        let (along, over) = if upright { (x, y) } else { (y, x) };
                        let plank = along.div_euclid(5);
                        let warm = if self.warm_at(x, y) + bayer(x, y) * 6 > 176 { 256 } else { 0 };
                        let wood = WOOD.at(hash(plank, 0, 71) as usize % 4, warm);
                        let color = match along.rem_euclid(5) {
                            0 => GAP.at(0, warm),
                            1 => shade(wood, 113),
                            _ if hash(over / 5, plank, 72) % 9 == 0 => shade(wood, 88),
                            _ => wood,
                        };
                        self.put(x, y, color);
                    }
                }
                self.finish_dock_edge(tx, ty, &dock);
            }
        }
        // Posts at the corners and along the sides.
        for ty in 0..H {
            for tx in 0..W {
                let side = |dx: i32| dock(tx, ty) && !dock(tx + dx, ty);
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
        let warm = if self.warm_at(x0 + 8, y0 + 8) > 128 { 256 } else { 0 };
        let wood = |n: usize| WOOD.at(n, warm);
        for n in 0..TILE {
            if !dock(tx - 1, ty) {
                self.put(x0, y0 + n, shade(wood(3), 72));
            }
            if !dock(tx + 1, ty) {
                self.put(x0 + TILE - 1, y0 + n, shade(wood(3), 72));
            }
            if !dock(tx, ty - 1) {
                self.put(x0 + n, y0, shade(wood(2), 112));
            }
        }
        if dock(tx, ty + 1) || self.color(x0 + 8, y0 + TILE + 2) >= OPAQUE {
            return;
        }
        // The front face and the shadow it throws on the water.
        for n in 0..TILE {
            for dy in 0..4 {
                let color = if dy == 0 { shade(wood(2), 108) } else { shade(wood(3), 78 - dy * 8) };
                self.put(x0 + n, y0 + TILE + dy, color);
            }
            for dy in 4..11 {
                let i = ((y0 + TILE + dy) * WORLD_W + x0 + n) as usize;
                if let Some(px) = self.land.get_mut(i)
                    && *px < OPAQUE
                {
                    *px = SHADED;
                }
            }
        }
        for x in [x0 + 1, x0 + TILE - 4] {
            for dy in 4..9 {
                for dx in 0..3 {
                    self.put(x + dx, y0 + TILE + dy, shade(wood(3), 62 - dx * 8));
                }
            }
        }
    }

    fn post(&mut self, x: i32, y: i32) {
        let warm = if self.warm_at(x, y) > 128 { 256 } else { 0 };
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
