//! Cloth, wool and padding, of which everything in the burrow is made.

use crate::art_props::{Tones, pick, roundness};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::hash;

pub const BERRY: Tones = [0x451A35, 0x722842, 0xA23D4D, 0xCB6260, 0xEC9A80];
pub const ROSE: Tones = [0x5C2E4C, 0x894861, 0xB46C78, 0xD79790, 0xF4C9B4];
pub const MUSTARD: Tones = [0x693638, 0x9C5E34, 0xCD903E, 0xEABC60, 0xFDE29C];
pub const MOSS: Tones = [0x2C3A40, 0x465A4A, 0x6B7D54, 0x98A468, 0xCBCD90];
pub const CREAM: Tones = [0x7E5870, 0xB48A8C, 0xDDB9A4, 0xF5DEC0, 0xFFF6E2];
pub const FELT: Tones = [0x4C2C42, 0x6C414A, 0x8C5950, 0xAB765C, 0xCB9A74];
pub const ROOT: Tones = [0x2C1C33, 0x4A303E, 0x6C4947, 0x93694F, 0xBE9468];
pub const IRON: Tones = [0x231C36, 0x363050, 0x504C70, 0x77769A, 0xABAEC8];
pub const LEAF: Tones = [0x6A2A35, 0xA2452F, 0xD26F35, 0xEFA24C, 0xFFD684];

/// All pixels of a picture of this size.
pub fn grid(w: i32, h: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)))
}

/// A tone between two of them as a pattern of dots; `soft` 0.0 has none.
pub fn tone(tones: &Tones, level: f32, (x, y): (i32, i32), soft: f32) -> u32 {
    pick(tones, level + (bayer(x, y) as f32 - 7.5) / 16.0 * soft)
}

/// Draws on a small sheet whose corner lies at a point, and lays it down with a
/// dark rim.
pub fn piece(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(w, h);
    draw(&mut own);
    own.outline();
    c.draw(&own, x, y, false);
}

/// A ball of wool, wound in three directions.
pub fn wool(c: &mut Canvas, (cx, cy): (i32, i32), r: i32, tones: &Tones, seed: u32) {
    let size = r * 2 + 5;
    piece(c, (cx - r - 2, cy - r - 2), (size, size), |c| {
        let m = (r + 2) as f32;
        let turn = (hash(seed as i32, 3, 9) % 628) as f32 / 100.0;
        for (x, y) in grid(size, size) {
            let (dx, dy) = ((x as f32 - m) / (r as f32 + 0.4), (y as f32 - m) / (r as f32 + 0.4));
            let d = dx * dx + dy * dy;
            if d > 1.0 {
                continue;
            }
            // The uppermost of three bands of threads that cross each other.
            let band = (0..3).find_map(|n| {
                let a = turn + n as f32 * 1.15;
                let along = dx * a.cos() + dy * a.sin();
                let across = -dx * a.sin() + dy * a.cos() + along * along * 0.42 - 0.12 * n as f32;
                (n == 2 || across.abs() < 0.44 - n as f32 * 0.02).then_some((n, across))
            });
            let (n, across) = band.unwrap_or((2, dy));
            let thread = (across * r as f32 / 2.7 + 50.0).fract();
            let edge = n < 2 && across.abs() > 0.38;
            let level = roundness(dx, dy) * 0.86 + 0.35 - if thread < 0.38 { 0.9 } else { 0.0 } - if edge { 0.7 } else { 0.0 };
            c.set(x, y, pick(tones, level));
        }
    });
}

/// How the long scarf lies somewhere: hanging, or flat on the floor.
#[derive(Clone, Copy, PartialEq)]
pub enum Lies {
    Hangs,
    Flat,
}

/// The colours of its stripes, the same as around the door outside.
pub fn stripe(n: i32) -> &'static Tones {
    [&MUSTARD, &MUSTARD, &MUSTARD, &CREAM, &MOSS, &CREAM][n.rem_euclid(6) as usize]
}

/// A way through some points without corners, as many small steps.
pub fn through(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let at = |n: i32| points[n.clamp(0, points.len() as i32 - 1) as usize];
    let mut way = Vec::new();
    for n in 0..points.len() as i32 - 1 {
        let (a, b, c, d) = (at(n - 1), at(n), at(n + 1), at(n + 2));
        let steps = ((c.0 - b.0).hypot(c.1 - b.1) * 2.0).max(1.0) as i32;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let blend = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            way.push((blend(a.0, b.0, c.0, d.0), blend(a.1, b.1, c.1, d.1)));
        }
    }
    way.push(at(points.len() as i32 - 1));
    way
}

/// A piece of the long scarf. `from` is how much of it came before; gives how
/// long it is at the end of this piece.
pub fn scarf(c: &mut Canvas, from: f32, half: f32, lies: Lies, points: &[(f32, f32)]) -> f32 {
    let way = through(points);
    let squash = if lies == Lies::Flat { 0.68 } else { 1.0 };
    // For every pixel the nearest step: how far along and how far across.
    let mut near = vec![(f32::MAX, 0.0f32, 0.0f32); (c.w * c.h) as usize];
    let mut long = from;
    for pair in way.windows(2) {
        let (dx, dy) = (pair[1].0 - pair[0].0, (pair[1].1 - pair[0].1) / squash);
        let step = dx.hypot(dy).max(0.001);
        long += step;
        let reach = half as i32 + 2;
        let (mx, my) = (pair[1].0 as i32, pair[1].1 as i32);
        for (x, y) in (my - reach..=my + reach).flat_map(|y| (mx - reach..=mx + reach).map(move |x| (x, y))) {
            if x < 0 || y < 0 || x >= c.w || y >= c.h {
                continue;
            }
            let (ex, ey) = (x as f32 - pair[1].0, (y as f32 - pair[1].1) / squash);
            let d = ex.hypot(ey);
            let it = &mut near[(y * c.w + x) as usize];
            if d < it.0 {
                *it = (d, long + (ex * dx + ey * dy) / step, (ex * -dy + ey * dx) / step);
            }
        }
    }
    let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < c.w && y < c.h && near[(y * c.w + x) as usize].0 <= half;
    let mut own = Canvas::new(c.w, c.h);
    for (x, y) in grid(c.w, c.h) {
        if !on(x, y) {
            continue;
        }
        let (_, along, across) = near[(y * c.w + x) as usize];
        let v = along + across.abs() * 0.8;
        let tones = stripe((v / 6.0).floor() as i32);
        let mesh = v.rem_euclid(3.0) < 1.0;
        let middle = across.abs() < 0.6;
        // Light on the edges that look up and to the left.
        let rim = (!on(x, y - 1) || !on(x - 1, y)) as i32 as f32 * 0.8 - (!on(x, y + 1) || !on(x + 1, y)) as i32 as f32 * 1.0;
        let level = 2.95 + rim - mesh as i32 as f32 * 0.75 - middle as i32 as f32 * 0.5;
        own.set(x, y, pick(tones, level));
    }
    if lies == Lies::Flat {
        // It is thick, and lies in a little shadow.
        for (x, y) in grid(own.w, own.h) {
            if c.solid(x, y) && !own.solid(x, y) && (own.solid(x, y - 2) || own.solid(x, y - 3) || own.solid(x - 2, y - 2)) {
                c.blend(x, y, 0x2E1838, 96);
            }
        }
    }
    own.outline();
    c.draw(&own, 0, 0, false);
    long
}
