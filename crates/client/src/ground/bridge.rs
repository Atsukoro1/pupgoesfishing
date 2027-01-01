//! The bridges between the islands: planks, what hangs below them and their
//! shadow on the clouds, and the ropes on both sides.

use super::*;
use crate::art_props::{Sprite, sprite};
use crate::canvas::Canvas;
use crate::theme::of_isle;
use pup_shared::map::land::{Bridge, bridges};

/// Pixels from one plank to the next.
const PLANK: f32 = 6.0;
/// The ropes are drawn in pieces so long, each as far back as it is.
pub const ROPE_LONG: f32 = 12.0;
/// From one post to the next, about.
const SPAN: f32 = 46.0;
/// How far below and beside a bridge its shadow lies on the clouds.
const SHADOW: (f32, f32) = (14.0, 62.0);
/// Two strands, and the dark between them.
const ROPE: [u32; 3] = [0xF3DDBE, 0xD3AC8C, 0x8C6070];

/// The island that the nearer half of a bridge belongs to.
fn made_by(b: &Bridge, along: f32) -> Realm {
    b.ends[(along * 2.0 > b.long()) as usize]
}

/// The climate over a plank. Who walks over a bridge comes out of the mist step
/// by step; only to the third island the last step is a small jump, because it
/// lies beside the others and not between them.
fn air_over(b: &Bridge, along: f32) -> u8 {
    let t = (along / b.long()).clamp(0.0, 1.0);
    let smooth = t * t * (3.0 - 2.0 * t);
    match b.ends {
        [Realm::Magic, end] | [end, Realm::Magic] => {
            let far = if b.ends[0] == Realm::Magic { smooth } else { 1.0 - smooth };
            let own = end == Realm::Third && far > 0.62;
            if own { climate(end) } else { of_isle(far) }
        }
        _ => climate(made_by(b, along)),
    }
}

/// Near its ends a bridge has the colours of the island there. Plank by plank
/// they turn into those of the other one.
fn between<const N: usize>(b: &Bridge, along: f32, of: &Sides<N>, n: usize) -> u32 {
    let plank = (along / PLANK).floor();
    let uneven = (hash(plank as i32, 3, 76) % 256) as f32 / 256.0 - 0.5;
    let t = (((plank + 0.5) * PLANK / b.long() - 0.22) / 0.56 + uneven * 0.22).clamp(0.0, 1.0);
    let [from, to] = b.ends.map(|r| of.at(n, warm_of(climate(r))));
    let color = mix(from, to, (t * 256.0) as i32);
    if !b.ends.contains(&Realm::Magic) {
        return color;
    }
    // Lilac lies between the warm and the cold, as on the isles.
    let light = ((color >> 16 & 255) * 3 + (color >> 8 & 255) * 6 + (color & 255)) as i32 / 10;
    mix(color, shade(0xB48CD0, light * 100 / 160), ((0.5 - (t - 0.5).abs()) * 300.0) as i32)
}

impl Ground {
    pub(super) fn hang_bridges(&mut self, map: &Map) {
        for b in &map.bridges {
            self.throw_shadow(b);
        }
        for b in &map.bridges {
            self.lay_planks(b);
        }
    }

    /// All pixels that a bridge could be on, or something so far beside it.
    fn around(b: &Bridge, (dx, dy): (f32, f32)) -> impl Iterator<Item = (i32, i32)> {
        // No bridge is wider than this, seen along the rows or the columns.
        const BESIDE: f32 = 46.0;
        let (from, to) = ((b.from.0 + dx, b.from.1 + dy), (b.to.0 + dx, b.to.1 + dy));
        let level = (to.0 - from.0).abs() > (to.1 - from.1).abs();
        // It goes from left to right, or up and down. At every step its middle
        // is known.
        let turned = move |p: (f32, f32)| if level { p } else { (p.1, p.0) };
        let (a, z, by) = (turned(from).0, turned(to).0, turned((dx, dy)).1);
        let (long, wide) = if level { (WORLD_W, WORLD_H) } else { (WORLD_H, WORLD_W) };
        let steps = (a.min(z) as i32 - 10).max(0)..(a.max(z) as i32 + 10).min(long);
        steps.flat_map(move |n| {
            let middle = turned(b.point(((n as f32 - a) / (z - a)).clamp(0.0, 1.0), 0.0)).1 + by;
            let beside = ((middle - BESIDE) as i32).max(0)..((middle + BESIDE) as i32).min(wide);
            beside.map(move |m| if level { (n, m) } else { (m, n) })
        })
    }

    fn throw_shadow(&mut self, b: &Bridge) {
        for (x, y) in Self::around(b, SHADOW).filter(|&(x, y)| self.is_open(x, y)).collect::<Vec<_>>() {
            let (t, side) = b.at(x as f32 - SHADOW.0, y as f32 - SHADOW.1);
            // Soft at the sides and where the islands throw theirs.
            let rough = noise(x, y, 11, 77) * 9.0;
            let inside = (b.half(t) + 3.0 - side.abs() - rough).min((t * b.long()).min((1.0 - t) * b.long()) * 0.5);
            let steps = ((inside + bayer(x, y) as f32 * 0.5) / 7.0).clamp(0.0, 3.0) as u32;
            let there = &mut self.land[(y * WORLD_W + x) as usize];
            *there = (*there).max(steps * 46);
        }
    }

    fn lay_planks(&mut self, b: &Bridge) {
        let mut edge = Vec::new();
        for (x, y) in Self::around(b, (0.0, 0.0)) {
            let (t, side) = b.at(x as f32 + 0.5, y as f32 + 0.5);
            let along = t * b.long();
            let plank = (along / PLANK).floor() as i32;
            // No two planks are cut to the same length.
            let ragged = (hash(plank, (side > 0.0) as i32, 78) % 4) as f32 - 1.0;
            if !(0.0..1.0).contains(&t) || side.abs() > b.half(t) + ragged {
                continue;
            }
            let r = hash(plank, 1, 79);
            let wood = between(b, along, &WOOD, r as usize % 4);
            let knot = hash((side / 5.0) as i32, plank, 72) % 11 == 0;
            let bound = (b.half(t) - 5.0 - side.abs()).abs() < 1.0;
            let color = match along.rem_euclid(PLANK) {
                // The cord that holds the planks, seen between them.
                v if v < 1.0 => if bound { ROPE[2] } else { shade(between(b, along, &GAP, 0), 92) },
                v if bound && (2.0..4.0).contains(&v) => ROPE[(v < 3.0) as usize],
                v if v < 2.0 => shade(wood, 116),
                v if v >= 5.0 => shade(wood, 88),
                _ if knot => shade(wood, 90),
                _ => wood,
            };
            self.put(x, y, color);
            // Every plank lies in one light.
            self.warm[(y * WORLD_W + x) as usize] = air_over(b, (plank as f32 + 0.5) * PLANK);
            edge.push((x, y, t));
        }
        // What can be seen below its near edge.
        for (x, y, t) in edge {
            let warm = warm_of(climate(made_by(b, t * b.long())));
            let (wood, gap) = (between(b, t * b.long(), &WOOD, 3), between(b, t * b.long(), &GAP, 0));
            if y + 1 >= WORLD_H || !self.is_open(x, y + 1) {
                continue;
            }
            // Moss or ice has grown on it where the land is near.
            let near = (1.0 - t.min(1.0 - t) / 0.34).clamp(0.0, 1.0);
            let r = hash(x / 2, y / 24, 80);
            let hangs = if r % 5 < 2 { (near * (3 + r / 8 % 13) as f32) as i32 } else { 0 };
            for n in 1..=4 + hangs {
                if y + n >= WORLD_H || !self.is_open(x, y + n) {
                    break;
                }
                let color = match n {
                    1 => shade(wood, 84),
                    2 | 3 => shade(wood, 62),
                    4 => shade(gap, 80),
                    _ => MOSS.at(if x % 2 == 0 { 1 } else { 3 }, warm),
                };
                self.land[((y + n) * WORLD_W + x) as usize] = OPAQUE | color;
            }
        }
    }

    /// Whether there is nothing but sky, perhaps with a shadow on it.
    fn is_open(&self, x: i32, y: i32) -> bool {
        let i = (y * WORLD_W + x) as usize;
        self.land[i] < OPAQUE && self.depth[i] == 0
    }
}

/// How many pieces the rope on one side of a bridge has.
pub fn pieces(b: &Bridge) -> u8 {
    (b.long() / ROPE_LONG).ceil() as u8
}

/// A piece of the ropes beside bridge `n`, and where its foot is in the world.
pub fn rope(n: u8, right: bool, piece: u8) -> (Sprite, (i32, i32)) {
    let b = &bridges()[n as usize];
    let hand = if right { 1.0 } else { -1.0 };
    let long = b.long();
    let span = long / (long / SPAN).round().max(1.0);
    let at = |along: f32| {
        let t = along / long;
        b.point(t, hand * (b.half(t) - 1.0))
    };
    let (from, to) = (piece as f32 * ROPE_LONG, ((piece + 1) as f32 * ROPE_LONG).min(long));
    let (a, z) = (at(from), at(to));
    let foot = ((a.0 + z.0) as i32 / 2, a.1.max(z.1) as i32);
    let (w, h) = (48, 64);
    let mut c = Canvas::new(w, h);
    let on = |x: f32, y: f32| (x.floor() as i32 - foot.0 + w / 2, y.floor() as i32 - foot.1 + h - 6);
    let steps = ((to - from) * 2.0) as i32;
    for k in 0..steps {
        let along = from + k as f32 / 2.0;
        let (gx, gy) = at(along);
        let u = (along / span).fract();
        let high = 17.0 - 5.5 * 4.0 * u * (1.0 - u);
        // Cords from the upper rope to the planks.
        if (along % (span / 4.0)) < 0.5 && u > 0.05 {
            for up in 0..high as i32 {
                let (x, y) = on(gx, gy - up as f32);
                c.set(x, y, ROPE[2]);
            }
        }
        for (up, twist) in [(high, 0), (high * 0.5, 2)] {
            let (x, y) = on(gx, gy - up);
            let strand = (along / 1.5) as usize + twist;
            c.set(x, y, ROPE[strand % 2]);
            if twist == 0 {
                c.set(x, y + 1, ROPE[1 + strand % 2]);
            }
        }
    }
    // A post stands where two hanging pieces meet.
    for k in 1..(long / span).round() as i32 {
        let along = k as f32 * span;
        if along < from || along >= to {
            continue;
        }
        let (gx, gy) = at(along);
        for up in -2..20 {
            for dx in 0..4 {
                let (x, y) = on(gx - 1.5 + dx as f32, gy - up as f32);
                let wood = between(b, along, &WOOD, if dx < 2 { 2 } else { 3 });
                let wound = (15..18).contains(&up);
                c.set(x, y, if wound { ROPE[(up % 2) as usize] } else { shade(wood, [100, 92, 80, 62][dx as usize] + if up == 19 { 30 } else { 0 }) });
            }
        }
    }
    let mut s = sprite(c, (w / 2, h - 6), 0.0, 0);
    s.roots.clear();
    (s, foot)
}
