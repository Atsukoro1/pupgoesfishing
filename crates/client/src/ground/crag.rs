//! The islands are torn out of the earth: below the front edge of each hangs a
//! mountain upside down. Under a lip of turf or snow lies a shelf of earth, and
//! under it broad cones of rock that step inwards on their way down and lose
//! themselves in the haze. All of it is only painted sky, nobody walks there.
//!
//! The rock is made of facets: every pixel belongs to the nearest of many
//! scattered points, and light falls on a whole facet at once.

use super::*;
use crate::art_props;
use crate::canvas::LIT;
use pup_shared::map::land::Island;
use pup_shared::map::{SIZES, SMALL};

/// Marks water that falls through the sky. Its depth says how far it has
/// fallen, from 1 to `FALLEN`.
pub const FALLS: u32 = 2;
pub const FALLEN: u8 = 20;

/// One of the cones of rock below an island.
struct Cone {
    /// From 0.0 at the western end of the island to 1.0 at the eastern one.
    at: f32,
    /// Half its width at the top and its depth, in tiles.
    wide: f32,
    deep: f32,
    /// How many tiles its tip lies aside.
    lean: f32,
}

const fn cone(at: f32, wide: f32, deep: f32, lean: f32) -> Cone {
    Cone { at, wide, deep, lean }
}

/// What an island looks like from below. All colours go from dark to light.
struct Under {
    cones: &'static [Cone],
    /// What hangs over the edge.
    lip: [u32; 4],
    earth: [u32; 5],
    /// A layer of paler stone under the earth, and the rock below it.
    pale: [u32; 6],
    rock: [u32; 6],
    haze: u32,
    root: [u32; 3],
    /// How deep the earth is, in pixels.
    soil: f32,
}

fn under(realm: Realm) -> Under {
    match realm {
        Realm::Nature => Under {
            cones: const { &[cone(0.19, 11.0, 9.5, 1.2), cone(0.45, 19.0, 16.0, -0.6), cone(0.71, 13.0, 11.5, -1.6), cone(0.9, 6.0, 5.0, -0.8)] },
            lip: [0xA84F6C, 0xC9697A, 0xE08A86, 0xF6B8A0],
            earth: [0x5E3148, 0x7B4251, 0x97575C, 0xB3706A, 0xCC8F7C],
            pale: [0x4E2D52, 0x6A4066, 0x87567A, 0xA4708C, 0xC08F9F, 0xDCB3B4],
            rock: [0x3A2148, 0x4D2F5B, 0x633F6F, 0x7C5483, 0x986F97, 0xB890AC],
            haze: 0xB4A3DA,
            root: [0x4A2942, 0x8C5458, 0xC99080],
            soil: 24.0,
        },
        Realm::Magic => Under {
            cones: const { &[cone(0.2, 9.0, 7.5, 1.0), cone(0.43, 16.0, 13.0, 0.8), cone(0.69, 11.0, 10.5, -1.0), cone(0.9, 5.0, 4.6, -1.0)] },
            lip: [0x8FABDA, 0xB7CEEE, 0xD9E7F9, 0xF7FBFF],
            earth: [0x283266, 0x35427C, 0x465592, 0x5C6EA9, 0x788DC0],
            pale: [0x28336C, 0x384784, 0x4E609E, 0x687DB6, 0x88A0CE, 0xAFC6E6],
            rock: [0x1D2354, 0x293268, 0x38457F, 0x4B5B97, 0x6478B0, 0x869CCB],
            haze: 0x98ABE2,
            root: [0x28336A, 0x5D73AC, 0x9CB6DE],
            soil: 18.0,
        },
        Realm::Third => Under {
            cones: const { &[cone(0.19, 9.5, 8.5, 1.4), cone(0.44, 17.0, 15.0, 0.6), cone(0.77, 12.0, 11.5, -1.6), cone(0.91, 5.5, 5.5, -0.9)] },
            lip: [0x56685E, 0x728468, 0x95A277, 0xC2C495],
            earth: [0x4A3544, 0x64484F, 0x80605C, 0x9C7B6E, 0xB89A86],
            pale: [0x493C56, 0x645468, 0x816F7A, 0xA08D8E, 0xBEACA2, 0xDBCBB8],
            rock: [0x352A4C, 0x483A60, 0x5F4F74, 0x7A6988, 0x998A9E, 0xBAACB4],
            haze: 0xB9ACDC,
            root: [0x46343E, 0x7E6450, 0xB89C78],
            soil: 20.0,
        },
    }
}

/// The middle of a facet of rock.
struct Facet {
    x: i32,
    y: i32,
    /// How far it stands out towards the viewer.
    out: f32,
    light: f32,
    /// How many pixels it reaches beyond the round shape, or falls short of it.
    chip: f32,
}

const FACET: (i32, i32) = (33, 25);

fn seed(realm: Realm) -> u32 {
    300 + realm as u32 * 20
}

/// A point below an edge.
struct Felt {
    /// How many pixels it lies inside of the rock. Less than 0 is the sky.
    inside: f32,
    out: f32,
    light: f32,
}

/// The rock below one edge of an island.
struct Crag {
    /// The first column, and the row below the land for every one of them.
    left: i32,
    edge: Vec<i32>,
    /// The same without its small teeth.
    smooth: Vec<f32>,
    /// How thick the shelf is.
    shelf: Vec<f32>,
    /// Of every cone its middle and half its width at every depth.
    cones: Vec<Vec<(f32, f32)>>,
    span: (f32, f32),
    seed: u32,
}

impl Crag {
    /// `edge` begins at the column `left`, with 0 where there is none.
    fn new(realm: Realm, left: i32, (edge, shelf): (Vec<i32>, Vec<f32>), span: (f32, f32), cones: &[Cone]) -> Self {
        let seed = seed(realm);
        let count = edge.len() as i32;
        let wide = span.1 - span.0;
        let smooth = (0..count)
            .map(|n| {
                let near = (n - 20).max(0)..(n + 21).min(count);
                let (sum, all) = near.map(|k| edge[k as usize]).filter(|e| *e > 0).fold((0, 0), |(s, n), e| (s + e, n + 1));
                let mean = sum as f32 / all.max(1) as f32;
                let here = edge[n as usize] as f32;
                if here > 0.0 { mean.clamp(here - 6.0, here + 8.0) } else { mean }
            })
            .collect();
        let cones = cones
            .iter()
            .zip(0..)
            .map(|(c, k)| {
                let deep = c.deep * TILE as f32;
                // It goes down in steps: steep walls with ledges between them.
                let steps = (deep / 37.0).round().max(2.0);
                (0..deep as i32)
                    .map(|d| {
                        let t = d as f32 / deep;
                        let uneven = (noise(d, k * 90, 30, seed + 2) - 0.5) * 0.5;
                        let step = ((t * steps + uneven).fract() - 0.5) / steps;
                        let t = (t - step * 0.95 * (1.0 - t)).clamp(0.0, 1.0);
                        let sway = (noise(d, k * 90, 46, seed + 3) - 0.5) * 22.0 * t;
                        let middle = span.0 + c.at * wide + c.lean * TILE as f32 * t + sway;
                        (middle, c.wide * TILE as f32 * (1.0 - t).powf(0.86))
                    })
                    .collect()
            })
            .collect();
        Crag { left, edge, smooth, shelf, cones, span, seed }
    }

    fn column(&self, x: i32) -> usize {
        (x - self.left).clamp(0, self.edge.len() as i32 - 1) as usize
    }

    /// How far a point lies below the edge.
    fn depth(&self, x: i32, y: i32) -> f32 {
        y as f32 - self.smooth[self.column(x)]
    }

    fn feel(&self, x: i32, y: i32) -> Felt {
        let down = self.depth(x, y);
        let side = (x as f32 - self.span.0) / (self.span.1 - self.span.0) * 2.0 - 1.0;
        let shelf = self.shelf[self.column(x)] - down;
        let mut felt = Felt { inside: -99.0, out: 0.0, light: 0.3 };
        for cone in &self.cones {
            let Some(&(middle, half)) = cone.get(down.max(0.0) as usize) else { continue };
            let t = down.max(0.0) / cone.len() as f32;
            let h = (x as f32 - middle) / half.max(1.0);
            let inside = half - (x as f32 - middle).abs();
            // The nearer of two cones hides the other one.
            let out = half.min(150.0) * 0.62 * (1.0 - h * h).max(0.0).sqrt();
            if if inside > 0.0 { out > felt.out } else { felt.inside < inside } {
                felt = Felt { inside, out, light: 0.66 - h * 0.42 - t * 0.2 };
            }
        }
        if shelf > 0.0 {
            return Felt { inside: shelf.max(felt.inside), out: felt.out + 15.0, light: 0.72 - side * 0.16 };
        }
        if felt.inside < 0.0 { Felt { inside: felt.inside.max(shelf), ..felt } } else { felt }
    }

    /// The lowest point that the rock can reach.
    fn bottom(&self) -> i32 {
        let deep = self.cones.iter().map(Vec::len).max().unwrap_or(0).max(64) as i32;
        (self.edge.iter().max().unwrap_or(&0) + deep + 8).min(WORLD_H)
    }
}

/// Which facet every pixel belongs to, in a piece of the world.
struct Shards {
    at: (i32, i32),
    size: (i32, i32),
    /// 0 is the sky, and more is one more than the number of a facet.
    of: Vec<u16>,
    facets: Vec<Facet>,
}

impl Shards {
    fn new(crag: &Crag) -> Self {
        let top = crag.edge.iter().copied().filter(|e| *e > 0).min().unwrap_or(0) - 4;
        let at = (crag.left, top);
        let size = (crag.edge.len() as i32, crag.bottom() - top);
        let (cols, rows) = (size.0 / FACET.0 + 3, size.1 / FACET.1 + 3);
        let facets: Vec<Facet> = (0..cols * rows)
            .map(|n| {
                let r = hash(n % cols, n / cols, crag.seed + 5);
                let x = at.0 + (n % cols - 1) * FACET.0 + (r % FACET.0 as u32) as i32;
                let y = at.1 + (n / cols - 1) * FACET.1 + ((r >> 6) % FACET.1 as u32) as i32;
                let part = |by: u32| (r >> by & 63) as f32 / 63.0 - 0.5;
                let felt = crag.feel(x, y);
                Facet { x, y, out: felt.out + part(12) * 17.0, light: felt.light + part(18) * 0.17, chip: part(24) * 13.0 }
            })
            .collect();
        let mut of = vec![0u16; (size.0 * size.1) as usize];
        for x in 0..size.0 {
            let edge = crag.edge[x as usize];
            if edge == 0 {
                continue;
            }
            for y in edge - at.1..size.1 {
                let (wx, wy) = (at.0 + x, at.1 + y);
                let felt = crag.feel(wx, wy);
                if felt.inside < -7.0 && wy - edge > 4 {
                    continue;
                }
                let (cx, cy) = (x / FACET.0 + 1, y / FACET.1 + 1);
                let mut near = (i32::MAX, 0);
                for n in 0..9 {
                    let n = (cy + n / 3 - 1) * cols + cx + n % 3 - 1;
                    let f = &facets[n as usize];
                    let (dx, dy) = (wx - f.x, (wy - f.y) * 4 / 3);
                    near = near.min((dx * dx + dy * dy, n));
                }
                // Near the tips only small pieces are missing.
                let chip = facets[near.1 as usize].chip;
                if felt.inside + chip > 0.0 || wy - edge <= 4 {
                    of[(y * size.0 + x) as usize] = near.1 as u16 + 1;
                }
            }
        }
        let mut shards = Shards { at, size, of, facets };
        // Nothing thinner than this stays: it would look like dirt.
        for _ in 0..3 {
            shards.smooth_out(crag, (1, 0), 7);
            shards.smooth_out(crag, (0, 1), 6);
        }
        shards.drop_scraps(crag);
        shards.close_cracks(crag);
        // Where the rock ends right below the land, nothing floats below it.
        for x in 0..size.0 {
            let edge = crag.edge[x as usize] - at.1;
            let i = |y: i32| (y * size.0 + x) as usize;
            if edge > 0 && (edge..size.1.min(edge + 12)).any(|y| shards.of[i(y)] == 0) {
                (edge + 5..size.1).for_each(|y| shards.of[i(y)] = 0);
            }
        }
        shards
    }

    /// No sky shines through a narrow crack between two pieces of rock.
    fn close_cracks(&mut self, crag: &Crag) {
        const WIDE: i32 = 7;
        let (w, h) = self.size;
        for y in 0..h {
            let mut last = None;
            for x in 0..w {
                let here = self.of[(y * w + x) as usize];
                if here == 0 {
                    continue;
                }
                if let Some((from, rock)) = last.replace((x, here)).filter(|l| x - l.0 > 1 && x - l.0 <= WIDE) {
                    for gap in from + 1..x {
                        if crag.edge[gap as usize] > 0 && self.at.1 + y >= crag.edge[gap as usize] {
                            self.of[(y * w + gap) as usize] = rock;
                        }
                    }
                }
            }
        }
    }

    /// Takes away what is too small to be a rock: pieces of earth that would
    /// stick to the side of a steep shore.
    fn drop_scraps(&mut self, crag: &Crag) {
        const LEAST: usize = 700;
        let (w, h) = self.size;
        let below = |x: i32, y: i32| crag.edge[x as usize] > 0 && self.at.1 + y - crag.edge[x as usize] > 4;
        let mut seen = vec![false; self.of.len()];
        for start in 0..w * h {
            if seen[start as usize] || self.of[start as usize] == 0 || !below(start % w, start / w) {
                continue;
            }
            seen[start as usize] = true;
            let (mut piece, mut next) = (vec![start], 0);
            while let Some(&i) = piece.get(next) {
                next += 1;
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let (x, y) = (i % w + dx, i / w + dy);
                    if !(0..w).contains(&x) || !(0..h).contains(&y) {
                        continue;
                    }
                    let k = (y * w + x) as usize;
                    if !seen[k] && self.of[k] > 0 && below(x, y) {
                        seen[k] = true;
                        piece.push(k as i32);
                    }
                }
            }
            if piece.len() < LEAST {
                piece.iter().for_each(|i| self.of[*i as usize] = 0);
            }
        }
    }

    /// Where rock begins beside the sky it slants down from the land, instead
    /// of beginning with a wall as high as it is thick. Rock that leans on
    /// land beside it stays.
    fn slant_ends(&mut self, crag: &Crag, is_open: impl Fn(i32, i32) -> bool) {
        const LONG: i32 = 30;
        let (w, h) = self.size;
        for way in [1, -1] {
            // Since how many columns there is rock, the land where it began, and
            // whether that is beside the sky.
            let (mut since, mut began, mut open) = (0, 0, false);
            for x in (0..w).map(|k| if way == 1 { k } else { w - 1 - k }) {
                let edge = crag.edge[x as usize] - self.at.1;
                let i = |y: i32| (y * w + x) as usize;
                if edge <= 0 || edge + 7 >= h || self.of[i(edge + 7)] == 0 {
                    since = 0;
                    continue;
                }
                if since == 0 {
                    began = edge;
                    let beside = self.at.0 + x - way * 3;
                    open = (6..40).all(|down| is_open(beside, self.at.1 + edge + down));
                }
                since += 1;
                if open && since < LONG {
                    let most = (began + 2 + since * 7 / 4).max(edge + 3);
                    (most.min(h)..h).for_each(|y| self.of[i(y)] = 0);
                }
            }
        }
    }

    /// Takes away all rows, or columns, of rock that are shorter than `least`.
    fn smooth_out(&mut self, crag: &Crag, (dx, dy): (i32, i32), least: i32) {
        let (w, h) = self.size;
        let (lines, long) = if dx == 1 { (h, w) } else { (w, h) };
        for line in 0..lines {
            let spot = |n: i32| (n * dx + line * dy, n * dy + line * dx);
            let mut from = 0;
            for n in 0..=long {
                let (x, y) = spot(n);
                if n < long && self.of[(y * w + x) as usize] > 0 {
                    continue;
                }
                if n - from < least {
                    for (x, y) in (from..n).map(spot) {
                        // Right below the land there is always something.
                        if self.at.1 + y - crag.edge[x as usize] > 9 {
                            self.of[(y * w + x) as usize] = 0;
                        }
                    }
                }
                from = n + 1;
            }
        }
    }

    fn get(&self, x: i32, y: i32) -> Option<&Facet> {
        let (x, y) = (x - self.at.0, y - self.at.1);
        if !(0..self.size.0).contains(&x) || !(0..self.size.1).contains(&y) {
            return None;
        }
        self.of[(y * self.size.0 + x) as usize].checked_sub(1).map(|n| &self.facets[n as usize])
    }
}

/// How far turf or snow hangs over an edge there.
fn overhang(x: i32, snow: bool) -> i32 {
    let wave = noise(x, 0, 19, 46);
    if snow { 4 + (wave * 7.0 + noise(x, 0, 6, 47) * 3.0) as i32 } else { 4 + (wave * wave * 9.0) as i32 + blade(x) }
}

fn pick<const N: usize>(tones: &[u32; N], level: f32) -> u32 {
    tones[level.clamp(0.0, N as f32 - 1.0) as usize]
}

impl Ground {
    /// Rock below every southern edge of the islands.
    pub(super) fn hang_rocks(&mut self, shapes: &[(Realm, Shape)]) {
        for realm in REALMS {
            let on = || (0..).zip(shapes).filter(|(_, s)| s.0 == realm && s.1.land > 0.0).map(|(i, _)| (i % W, i / W));
            let (columns, rows) = (on().map(|t| t.0), on().map(|t| t.1));
            let (west, east) = (columns.clone().min().unwrap_or(0) * TILE, (columns.max().unwrap_or(0) + 1) * TILE);
            // No other island is so near that it could be in between.
            let (top, low) = ((rows.clone().min().unwrap_or(0) - 2) * TILE, (rows.max().unwrap_or(0) + 3) * TILE);
            let (left, right) = ((west - TILE).max(0), (east + TILE).min(WORLD_W));
            // The lowest edge of every column, and the edges above bays.
            let mut edges = [(); 2].map(|_| vec![0; (right - left) as usize]);
            // The teeth of a steep shore are no edges: there is land again right
            // below them. For every column how many edges were found, and how many
            // rows of sky there are below.
            let mut columns = vec![(0, WORLD_H); (right - left) as usize];
            for y in (top.max(1)..low.min(WORLD_H)).rev() {
                for (x, (found, open)) in (left..).zip(&mut columns) {
                    if !self.is_hanging(x, y) {
                        *open = 0;
                        continue;
                    }
                    *open += 1;
                    let edge = *open > 24 && *found < 2 && !self.is_hanging(x, y - 1);
                    if edge && shapes[((y - 1) / TILE * W + x / TILE) as usize].0 == realm {
                        edges[*found][(x - left) as usize] = y;
                        *found += 1;
                    }
                }
            }
            // Rock that leans on a ragged shore reaches as far as the shore.
            for (way, k) in [(1, 0), (-1, 0), (1, 1), (-1, 1)] {
                let count = edges[k].len() as i32;
                let (mut last, mut gap) = (0, 0);
                for n in (0..count).map(|n| if way == 1 { n } else { count - 1 - n }) {
                    if edges[k][n as usize] > 0 {
                        (last, gap) = (edges[k][n as usize], 0);
                        continue;
                    }
                    gap += 1;
                    if last == 0 || gap > 10 {
                        continue;
                    }
                    let sky = |y: i32| self.is_hanging(left + n, y);
                    let begins = |y: &i32| !sky(y - 1) && (0..3).all(|d| sky(y + d));
                    if let Some(y) = (last - 12..(last + 60).min(WORLD_H - 3)).find(begins) {
                        edges[k][n as usize] = y;
                    }
                }
            }
            let under = under(realm);
            let [lower, upper] = edges;
            let span = (west as f32, east as f32);
            let [thick, thin] = self.shelves(realm, left, [&lower, &upper], span);
            let crags = [(lower, thick, under.cones), (upper, thin, &[][..])].map(|(edge, shelf, cones)| {
                // Only where there is an edge at all.
                let first = edge.iter().position(|e| *e > 0);
                let last = edge.iter().rposition(|e| *e > 0);
                first.zip(last).map(|(a, b)| Crag::new(realm, left + a as i32, (edge[a..=b].to_vec(), shelf[a..=b].to_vec()), span, cones))
            });
            for crag in crags.iter().flatten() {
                self.paint_crag(realm, &under, crag);
            }
            if let Some(crag) = &crags[0] {
                self.pour(realm, crag);
                self.shade_clouds(crag);
            }
        }
    }

    /// How thick the shelf is below every column of both edges, which begin at
    /// `left`.
    fn shelves(&self, realm: Realm, left: i32, edges: [&Vec<i32>; 2], span: (f32, f32)) -> [Vec<f32>; 2] {
        const FAR: i32 = 150;
        // How far an edge goes on to one side, and whether it ends at land that
        // reaches further down. If not, it ends in the sky.
        let end = |n: usize, mut edge: i32, way: i32| {
            for k in 1..FAR {
                let x = n as i32 + way * k;
                let next = edges.iter().filter_map(|e| e.get(x as usize)).filter(|e| **e > 0 && (**e - edge).abs() <= 20);
                match next.min_by_key(|e| (**e - edge).abs()) {
                    Some(e) => edge = *e,
                    None => {
                        let mut beside = (0..4).flat_map(|d| (6..64).map(move |down| (left + x + way * d, edge + down)));
                        return (k - 1, beside.any(|(x, y)| x >= 0 && x < WORLD_W && y < WORLD_H && !self.is_hanging(x, y)));
                    }
                }
            }
            (FAR, false)
        };
        let seed = seed(realm);
        let mut shelves = edges.map(|edge| {
            let thick = |(n, &edge): (usize, &i32)| {
                if edge == 0 {
                    return 0.0;
                }
                let x = n as i32 + left;
                let side = (x as f32 - span.0) / (span.1 - span.0) * 2.0 - 1.0;
                let rough = noise(x, 0, 58, seed) * 16.0 + noise(x, 0, 17, seed + 1) * 7.0;
                let ends = [end(n, edge, -1), end(n, edge, 1)];
                let [land, sky] = [true, false].map(|at| ends.iter().filter(|e| e.1 == at).map(|e| e.0).min().unwrap_or(FAR));
                // Where it ends in the sky the rock is thin. Where a part of the
                // island bulges out beside another one, its rock leans on that.
                let thin = ((sky as f32 - 26.0) / 56.0).clamp(0.0, 1.0).powf(0.7);
                let free = (7.0 + (28.0 + rough) * (1.0 - side.powi(4)).max(0.0)) * thin;
                let leans = ((sky as f32 - 3.0) * 1.1 + rough * 0.6 - 5.0).clamp(0.0, 52.0 + rough);
                let near = 1.0 - land as f32 / FAR as f32;
                free + (leans - free).max(0.0) * near
            };
            edge.iter().enumerate().map(thick).collect::<Vec<f32>>()
        });
        // Rock that begins at a higher edge goes on behind a lower one.
        let count = edges[0].len() as i32;
        for (first, way) in [(1, 1), (count - 2, -1)] {
            for n in (0..count - 1).map(|k| first + k * way) {
                let (n, before) = (n as usize, (n - way) as usize);
                for (k, above) in (0..4).map(|k| (k / 2, k % 2)) {
                    let (edge, higher) = (edges[k][n], edges[above][before]);
                    // Not across a bay.
                    if edge > higher && higher > 0 && edge - higher < 64 {
                        let goes_on = higher as f32 + shelves[above][before] - 1.3 - edge as f32;
                        shelves[k][n] = shelves[k][n].max(goes_on);
                    }
                }
            }
        }
        shelves
    }

    fn set_rock(&mut self, realm: Realm, x: i32, y: i32, color: u32) {
        if (0..WORLD_W).contains(&x) && (0..WORLD_H).contains(&y) && self.is_hanging(x, y) {
            let i = (y * WORLD_W + x) as usize;
            self.land[i] = OPAQUE | color;
            // It hangs in the light of its island, however far down.
            self.warm[i] = climate(realm);
        }
    }

    /// Whether there is sky or something that hangs in it: no tile of an island
    /// reaches there.
    fn is_hanging(&self, x: i32, y: i32) -> bool {
        self.hanging[(y * WORLD_W + x) as usize]
    }

    fn paint_crag(&mut self, realm: Realm, under: &Under, crag: &Crag) {
        let mut shards = Shards::new(crag);
        shards.slant_ends(crag, |x, y| x < 0 || x >= WORLD_W || y >= WORLD_H || self.is_hanging(x, y));
        let snow = realm == Realm::Magic;
        for x in crag.left..crag.left + crag.edge.len() as i32 {
            let edge = crag.edge[crag.column(x)];
            if edge == 0 {
                continue;
            }
            let hangs = overhang(x, snow);
            // Nothing hangs from the side of a steep shore.
            let apart = |d: i32| (crag.edge[crag.column(x + d)] - edge).abs() > 9;
            let steep = crag.shelf[crag.column(x)] < 6.0 && (apart(-2) || apart(2));
            let soil = under.soil * (0.7 + noise(x, 1, 47, crag.seed + 7) * 0.9);
            let pale = soil + 30.0 + noise(x, 2, 70, crag.seed + 8) * 62.0;
            for y in edge..shards.at.1 + shards.size.1 {
                let n = y - edge;
                if !self.is_sky(x, y) || n > 1 && steep {
                    // Another part of the land, in front of it.
                    continue;
                }
                let Some(f) = shards.get(x, y) else { continue };
                if n < hangs {
                    let level = 3.4 - n as f32 / hangs as f32 * 3.6 + (noise(x, 0, 5, 49) - 0.5) * 1.4;
                    self.set_rock(realm, x, y, pick(&under.lip, level));
                    continue;
                }
                let down = crag.depth(x, y).max(0.0);
                let warped = down + (noise(x, y, 24, crag.seed + 9) - 0.5) * 12.0;
                let mut level = f.light * 5.6;
                // Light from the top left: ledges shine, and what stands out
                // throws its shadow on what lies behind and below it.
                let out = |dx: i32, dy: i32| if y + dy < edge { None } else { shards.get(x + dx, y + dy).map(|g| g.out - f.out) };
                if out(-1, -2).is_some_and(|o| o < -5.0) {
                    level += 1.1;
                } else if out(-2, -4).is_some_and(|o| o > 5.0) || out(-4, -9).is_some_and(|o| o > 15.0) {
                    level -= 1.25;
                }
                if out(1, 2).is_some_and(|o| o < -7.0) {
                    level -= 0.7;
                }
                // The outline: lit on the left, dark below and on the right.
                let open = |dx: i32, dy: i32| shards.get(x + dx, y + dy).is_none() && y + dy >= edge && self.is_hanging(x + dx, (y + dy).min(WORLD_H - 1));
                if open(1, 0) || open(0, 1) {
                    level -= 1.8;
                } else if open(-1, 0) || open(-2, 0) {
                    level += 0.9;
                }
                if n < hangs + 5 {
                    level -= 1.5;
                }
                // Veins along the layers, broken off here and there.
                let vein = (warped + noise(x, y, 60, crag.seed + 10) * 26.0) as i32 % 17;
                if vein == 0 && noise(x, y, 15, crag.seed + 11) > 0.5 {
                    level -= 0.9;
                }
                level += (bayer(x, y) as f32 / 16.0 - 0.5) * 0.36;
                let color = if warped < soil {
                    // Earth, with small stones in it.
                    let (cx, cy) = (x.div_euclid(11), y.div_euclid(9));
                    let r = hash(cx, cy, crag.seed + 12);
                    let (px, py) = (x - cx * 11 - 3 - (r % 5) as i32, y - cy * 9 - 3 - (r >> 4) as i32 % 3);
                    if r >> 8 & 3 == 0 && px * px + py * py * 2 < 7 {
                        pick(&under.pale, level + if px + py < 0 { 1.4 } else { 0.2 })
                    } else {
                        pick(&under.earth, level - 0.3)
                    }
                } else if warped < soil + 1.6 && noise(x, 4, 21, crag.seed + 18) > 0.3 {
                    pick(&under.earth, 0.0)
                } else if warped < pale {
                    pick(&under.pale, level)
                } else {
                    pick(&under.rock, level - if warped < pale + 2.0 { 1.0 } else { 0.0 })
                };
                let far = ((down - 60.0) / 190.0).clamp(0.0, 0.5) * 256.0;
                let far = (far / 20.0 + bayer(x, y) as f32 / 16.0).floor() * 20.0;
                self.set_rock(realm, x, y, mix(color, under.haze, far as i32));
            }
            // No sky shines through between the teeth of the edge.
            for y in (edge - 24).max(0)..edge {
                if crag.shelf[crag.column(x)] >= 6.0 && self.is_sky(x, y) {
                    self.set_rock(realm, x, y, under.lip[1]);
                }
            }
            // The rim of the land, where the turf bends over.
            let rim = if snow { 2 + (hangs - 4) / 3 } else { 1 };
            for n in 1..=rim {
                let i = ((edge - n) * WORLD_W + x) as usize;
                if self.land[i] >= OPAQUE {
                    self.land[i] = OPAQUE | under.lip[if n == rim && snow { 2 } else { 3 }];
                }
            }
        }
        self.grow_on_ledges(realm, under, crag, &shards);
        self.let_roots_hang(realm, under, crag);
        if !crag.cones.is_empty() {
            self.drop_crumbs(realm, under, crag);
        }
    }

    /// Here and there something has found hold on a ledge: the widest ones, far
    /// from each other.
    fn grow_on_ledges(&mut self, realm: Realm, under: &Under, crag: &Crag, shards: &Shards) {
        let is = |x: i32, y: i32, f: &Facet| shards.get(x, y).is_some_and(|g| std::ptr::eq(g, f));
        // The upper end of a facet, as long as it is a ledge.
        let top = |f: &Facet, x: i32| {
            let inside = (-9..=9).map(|d| f.y + d).find(|&y| is(x, y, f))?;
            let y = (1..30).map(|up| inside - up).find(|&y| !is(x, y, f))? + 1;
            shards.get(x, y - 1).is_none_or(|g| g.out < f.out - 2.0).then_some(y)
        };
        let mut ledges = Vec::new();
        for f in &shards.facets {
            if crag.depth(f.x, f.y) < 58.0 || !is(f.x, f.y, f) || top(f, f.x).is_none() {
                continue;
            }
            let reach = |way: i32| (1..20).take_while(|k| top(f, f.x + way * k).is_some()).last().unwrap_or(0);
            let (left, right) = (f.x - reach(-1), f.x + reach(1));
            // Nothing holds on to a slope.
            let slope = top(f, left).zip(top(f, right)).map_or(99, |(a, b)| (a - b).abs());
            if right - left >= 10 && slope * 2 < right - left {
                ledges.push((right - left - slope, left, right, f));
            }
        }
        ledges.sort_by_key(|l| (-l.0, l.1));
        let mut taken: Vec<(i32, i32)> = Vec::new();
        for (_, left, right, f) in ledges {
            if taken.len() >= 8 || taken.iter().any(|t| (t.0 - f.x).abs() + (t.1 - f.y).abs() < 96) {
                continue;
            }
            let n = taken.len();
            taken.push((f.x, f.y));
            let middle = (left + right) / 2;
            // First what stands on it, and then the turf around its foot.
            let (kind, looks) = match realm {
                Realm::Magic => (Prop::Crystal, 2),
                _ => (Prop::Mushroom, 2),
            };
            if let Some(y) = top(f, middle).filter(|_| realm != Realm::Third && n % 2 == 0) {
                let look = (n as u8 / 2 % looks) * SIZES + SMALL;
                self.put_on_ledge(realm, kind, look, (middle, y + 1), shards);
            }
            for x in left..=right {
                let t = ((x - left + 1).min(right - x + 1) as f32 / 7.0).min(1.0);
                let (Some(y), wave) = (top(f, x), noise(x, 0, 6, 57)) else { continue };
                let (up, hang) = ((t * (0.6 + wave * 2.4)) as i32, (t * (2.0 + wave * 2.0 + blade(x) as f32 * 0.8)) as i32);
                for dy in -up..=hang {
                    let level = if dy == -up { 3.0 } else if dy < 1 { 2.0 } else if dy < hang { 1.0 } else { 0.0 };
                    self.set_rock(realm, x, y + dy, pick(&under.lip, level));
                }
            }
        }
    }

    fn put_on_ledge(&mut self, realm: Realm, kind: Prop, look: u8, (x, y): (i32, i32), shards: &Shards) {
        let it = art_props::draw(kind, look as usize);
        for (px, py) in (0..it.art.h).flat_map(|py| (0..it.art.w).map(move |px| (px, py))) {
            let (p, wx, wy) = (it.art.get(px, py), x + px - it.foot.0, y + py - it.foot.1);
            // In front of the rock only, or it would be cut off at the sky.
            if p >= LIT && shards.get(wx, wy).is_some() {
                self.set_rock(realm, wx, wy, p & 0xFF_FFFF);
            }
        }
    }

    /// Roots come out of the earth, and some hang far down.
    fn let_roots_hang(&mut self, realm: Realm, under: &Under, crag: &Crag) {
        let mut x = crag.left + 10;
        let right = crag.left + crag.edge.len() as i32 - 10;
        while x < right {
            let r = hash(x, 7, crag.seed + 14);
            x += 20 + (r % 74) as i32;
            let edge = crag.edge[crag.column(x)];
            if edge == 0 || x >= right || self.depth[((edge - 1) * WORLD_W + x) as usize] > 0 {
                continue;
            }
            let shelf = crag.shelf[crag.column(x)];
            // Not where the rock is so narrow that they would hang in the sky.
            if shelf < 20.0 || [-26, 26].iter().any(|d| crag.shelf[crag.column(x + d)] < 14.0) {
                continue;
            }
            let thick = 1 + (r >> 7) as i32 % 4;
            let long = (shelf * 0.5) as i32 + 8 + thick * 9 + (r >> 10) as i32 % 30;
            let top = edge + overhang(x, realm == Realm::Magic) + 1 + (r >> 15) as i32 % 6;
            // First it grows aside, and then its weight pulls it down.
            let (mut px, mut drift) = (x as f32, if r >> 18 & 1 == 0 { 0.55 } else { -0.55 });
            let way: Vec<f32> = (0..long)
                .map(|n| {
                    drift = drift * 0.965 + (noise(n, x, 9, crag.seed + 15) - 0.5) * 0.16;
                    px += drift;
                    px
                })
                .collect();
            // Only its tip hangs free in the sky, and only from below. At the
            // ends of an island, where the rock slants away, it stays inside.
            let sky = |n: i32, aside: i32| top + n >= WORLD_H || self.is_sky((way[n as usize] as i32 + aside).clamp(0, WORLD_W - 1), top + n);
            let slants = |n: i32| [-14, 14].iter().any(|d| sky((n - 10).max(0), *d));
            let long = match (0..long).find(|n| sky(*n, 0)) {
                Some(n) if slants(n) => (0..n).find(|n| sky(*n, -9) || sky(*n, 9)).unwrap_or(n),
                Some(n) => long.min(n + 9),
                None => long,
            };
            // A short one would only be a scratch across thin rock.
            if long < 34 {
                continue;
            }
            for (n, px) in (0..long).zip(way) {
                let t = n as f32 / long as f32;
                let wide = ((thick as f32 * (1.0 - t)).ceil() as i32).max(1);
                for w in 0..wide {
                    let tone = if wide > 1 && w == wide - 1 { 0 } else if w == 0 && t < 0.7 { 2 } else { 1 };
                    self.set_rock(realm, px as i32 + w, top + n, under.root[tone]);
                }
                // A shadow on the earth beside it.
                let (sx, sy) = (px as i32 + wide, top + n);
                if n < shelf as i32 - 8 && (0..WORLD_W).contains(&sx) && sy < WORLD_H && self.color(sx, sy) >= OPAQUE && self.is_hanging(sx, sy) {
                    let under = self.color(sx, sy) & 0xFF_FFFF;
                    self.set_rock(realm, sx, sy, shade(under, 74));
                }
                // Thin ones part from it.
                if thick > 1 && n % 13 == 9 {
                    let way = if n / 13 % 2 == 0 { 1 } else { -1 };
                    for k in 1..7 - (t * 4.0) as i32 {
                        self.set_rock(realm, px as i32 + way * k, top + n + k * k / 4, under.root[1]);
                    }
                }
            }
        }
    }

    /// Pieces that broke off and float below the tips.
    fn drop_crumbs(&mut self, realm: Realm, under: &Under, crag: &Crag) {
        for (k, cone) in (0..).zip(&crag.cones) {
            let Some(&(x, _)) = cone.last() else { continue };
            let bottom = crag.smooth[crag.column(x as i32)] as i32 + cone.len() as i32;
            for n in 0..1 + (cone.len() > 140) as i32 * 2 {
                let r = hash(k, n, crag.seed + 16);
                let side = if (n + k) % 2 == 0 { 1 } else { -1 };
                let size = (4 + (r % 5) as i32 + (n == 0) as i32 * 2) as f32;
                let (cx, cy) = (x as i32 + side * (12 + n * 17 + (r >> 4) as i32 % 12), bottom + 2 - n * 26 + (r >> 9) as i32 % 12);
                for (dx, dy) in (-12..=12).flat_map(|dy| (-12..=12).map(move |dx| (dx, dy))) {
                    let round = (dx as f32).hypot(dy as f32 * 1.25) + (noise(cx + dx, cy + dy, 6, crag.seed + 17) - 0.5) * 6.0;
                    // Pointed below, as if it had been a part of the island.
                    if round + dy.max(0) as f32 * 0.2 > size || cy + dy >= WORLD_H || !self.is_sky(cx + dx, cy + dy) {
                        continue;
                    }
                    let level = 2.9 - (dx as f32 * 0.9 + dy as f32 * 1.3) / size * 1.5;
                    self.set_rock(realm, cx + dx, cy + dy, mix(pick(&under.pale, level), under.haze, 84));
                }
            }
        }
    }

    /// Where water reaches the edge it runs over it, and turns to mist before
    /// it gets anywhere.
    fn pour(&mut self, realm: Realm, crag: &Crag) {
        let wet: Vec<i32> = (crag.left..crag.left + crag.edge.len() as i32)
            .filter(|&x| {
                let edge = crag.edge[crag.column(x)];
                edge > 0 && self.depth[((edge - 1) * WORLD_W + x) as usize] > 0
            })
            .collect();
        let (Some(&from), Some(&to)) = (wet.first(), wet.last()) else { return };
        let middle = (from + to) as f32 / 2.0;
        let top = crag.smooth[crag.column(middle as i32)] as i32;
        const LONG: i32 = 186;
        for n in -12..LONG {
            let (y, t) = (top + n, n.max(0) as f32 / LONG as f32);
            // A little narrower after the edge, and then wider and wider.
            let half = (to - from) as f32 / 2.0 * (0.8 + t * t * 0.75);
            for x in (middle - half - 3.0) as i32..=(middle + half + 3.0) as i32 {
                let aside = (x as f32 - middle).abs() / half + (noise(x, y / 7, 4, 52) - 0.5) * 0.16;
                let edge = crag.edge[crag.column(x)];
                let fades = ((t - 0.5) / 0.5).max(0.0) + (aside - 0.55).max(0.0) * (0.3 + t);
                if y < edge || y >= WORLD_H || aside > 1.0 || bayer(x, y) as f32 / 16.0 < fades {
                    continue;
                }
                let i = (y * WORLD_W + x) as usize;
                if self.hanging[i] {
                    self.land[i] = FALLS;
                    self.depth[i] = 1 + (t * (FALLEN - 1) as f32) as u8;
                    self.warm[i] = climate(realm);
                }
            }
        }
    }

    /// A soft shade on the clouds far below.
    fn shade_clouds(&mut self, crag: &Crag) {
        let tip = |cone: &Vec<(f32, f32)>| cone.last().map_or(0.0, |&(x, _)| crag.smooth[crag.column(x as i32)] + cone.len() as f32);
        let low = crag.cones.iter().map(tip).fold(0.0, f32::max);
        let wide = crag.span.1 - crag.span.0;
        let (cx, cy, rx, ry) = (crag.span.0 + wide * 0.54, low - 6.0, wide * 0.42, 84.0);
        for y in (cy - ry) as i32..((cy + ry) as i32).min(WORLD_H) {
            for x in ((cx - rx) as i32).max(0)..((cx + rx) as i32).min(WORLD_W) {
                let round = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
                let soft = 1.0 - round + (noise(x, y, 46, 53) - 0.5) * 0.5;
                let steps = ((soft * 5.0 + bayer(x, y) as f32 / 16.0) as i32).clamp(0, 4) as u32;
                if steps > 0 && self.is_sky(x, y) {
                    self.land[(y * WORLD_W + x) as usize] = steps * 31;
                }
            }
        }
    }

    /// Low banks where the land steps down.
    pub(super) fn cut_banks(&mut self, map: &Map) {
        for (realm, island) in REALMS.map(|r| (r, r.island())) {
            for &(points, high) in island.banks {
                self.cut_bank(map, realm, island, points, high);
            }
        }
    }

    fn cut_bank(&mut self, map: &Map, realm: Realm, island: &Island, points: &[(f32, f32)], high: f32) {
        let under = under(realm);
        let at = |n: usize| {
            let p = points[n.min(points.len() - 1)];
            ((p.0 + island.at.0 as f32) * TILE as f32, (p.1 + island.at.1 as f32) * TILE as f32)
        };
        let (left, right) = (at(0).0, at(points.len()).0);
        for x in left as i32..right as i32 {
            let n = (0..points.len() - 1).rfind(|&n| at(n).0 <= x as f32).unwrap_or(0);
            let (a, b, c, d) = (at(n.saturating_sub(1)).1, at(n).1, at(n + 1).1, at(n + 2).1);
            let t = (x as f32 - at(n).0) / (at(n + 1).0 - at(n).0);
            let y = b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)));
            let y = (y + (noise(x, 0, 13, 54) - 0.5) * 5.0) as i32;
            let along = (x as f32 - left) / (right - left);
            let tall = high * (4.0 * along * (1.0 - along)).sqrt() + (noise(x, 3, 8, 55) - 0.5) * 2.0;
            let hangs = 2 + blade(x) / 2;
            for n in -1..tall as i32 + 4 {
                let py = y + n;
                let base = self.color(x, py);
                if tall < 2.0 || base < OPAQUE || !matches!(map.tile_at(x, py), Tile::Moss | Tile::Bloom) {
                    continue;
                }
                let color = if n >= tall as i32 {
                    shade(base & 0xFF_FFFF, 80)
                } else if n < hangs {
                    under.lip[if n < 1 { 3 } else { 1 }]
                } else {
                    // Broad stones, lit from the left, with a dark foot.
                    let block = noise(x, 5, 11, 56) * 3.4 + 0.5 - (n as f32 / tall) * 0.8;
                    let level = block - if n == hangs { 1.4 } else if n + 1 == tall as i32 { 1.6 } else { 0.0 };
                    pick(&under.earth, level + 0.4)
                };
                self.put(x, py, color);
            }
        }
    }
}
