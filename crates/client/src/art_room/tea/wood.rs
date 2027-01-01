//! Trunks, branches, bamboo and boards: whatever this house grew from.

use crate::art_props::{Tones, pick};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::{hash, noise};

pub const BARK: Tones = [0x2C1935, 0x4C2D42, 0x74474A, 0xA57053, 0xDCA777];
pub const BOARD: Tones = [0x4A2B40, 0x77484A, 0xA66F54, 0xCF9B68, 0xF0CA90];
pub const BAMBOO: Tones = [0x5B4438, 0x8C6C3E, 0xBC9748, 0xE0C069, 0xF8E7A2];
pub const DARK: u32 = 0x24142F;

pub fn places(x: i32, y: i32, w: i32, h: i32) -> impl Iterator<Item = (i32, i32)> {
    (y..y + h).flat_map(move |py| (x..x + w).map(move |px| (px, py)))
}

pub fn dither(x: i32, y: i32) -> f32 {
    (bayer(x, y) as f32 - 7.5) / 16.0
}

/// Smooth noise for places between pixels, about -0.5 to 0.5.
pub fn rough(x: f32, y: f32, seed: u32) -> f32 {
    noise((x * 8.0) as i32, (y * 8.0) as i32, 8, seed) - 0.5
}

/// Draws on a sheet of its own and lays it over the rest with a dark rim.
pub fn part(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(c.w, c.h);
    draw(&mut own);
    own.outline();
    c.draw(&own, 0, 0, false);
}

/// Darkens what is already there.
pub fn shade_at(c: &mut Canvas, x: i32, y: i32, t: f32) {
    if c.get(x, y) != 0 {
        // In steps, so that shadows have edges like everything else.
        let t = ((t * 5.0 + dither(x, y) * 0.9).round() / 5.0).clamp(0.0, 0.9);
        c.blend(x, y, DARK, (t * 256.0) as i32);
    }
}

/// A soft round shadow.
pub fn shadow(c: &mut Canvas, (cx, cy): (f32, f32), (rx, ry): (f32, f32), deep: f32) {
    for (x, y) in places((cx - rx) as i32, (cy - ry) as i32, rx as i32 * 2 + 2, ry as i32 * 2 + 2) {
        let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
        if d < 1.0 {
            shade_at(c, x, y, deep * (1.35 * (1.0 - d)).min(1.0));
        }
    }
}

pub type Knot = (f32, f32, f32);

/// A smooth line through points, each with its half width.
pub fn curve(points: &[Knot]) -> Vec<Knot> {
    let at = |n: i32| points[n.clamp(0, points.len() as i32 - 1) as usize];
    let mut out = Vec::new();
    for n in 0..points.len() as i32 - 1 {
        let (a, b, c, d) = (at(n - 1), at(n), at(n + 1), at(n + 2));
        let steps = ((c.0 - b.0).hypot(c.1 - b.1) * 1.4).max(2.0) as i32;
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let mix = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1), mix(a.2, b.2, c.2, d.2).max(0.6)));
        }
    }
    out.push(at(points.len() as i32 - 1));
    out
}

/// For every pixel of something round along a line: how far across it is (-1.0
/// to 1.0), how far along in pixels, its half width there and its direction.
pub fn around(c: &Canvas, points: &[Knot], mut paint: impl FnMut(i32, i32, f32, f32, f32, (f32, f32))) {
    let line = curve(points);
    let mut best = vec![(1.0f32, 0.0f32, 0.0f32, 0.0f32, (0.0f32, 0.0f32)); (c.w * c.h) as usize];
    let mut along = 0.0;
    for n in 0..line.len() {
        let (x, y, r) = line[n];
        let (a, b) = (line[n.saturating_sub(1)], line[(n + 1).min(line.len() - 1)]);
        let long = (b.0 - a.0).hypot(b.1 - a.1).max(0.01);
        let dir = ((b.0 - a.0) / long, (b.1 - a.1) / long);
        if n > 0 {
            along += (x - a.0).hypot(y - a.1);
        }
        for (px, py) in places((x - r) as i32 - 1, (y - r) as i32 - 1, r as i32 * 2 + 3, r as i32 * 2 + 3) {
            if px < 0 || py < 0 || px >= c.w || py >= c.h {
                continue;
            }
            let (dx, dy) = (px as f32 - x, py as f32 - y);
            let d = dx.hypot(dy) / r;
            let it = &mut best[(py * c.w + px) as usize];
            if d < it.0 {
                *it = (d, (dir.0 * dy - dir.1 * dx) / r, along, r, dir);
            }
        }
    }
    for (n, it) in best.iter().enumerate().filter(|(_, it)| it.0 < 1.0) {
        paint(n as i32 % c.w, n as i32 / c.w, it.1, it.2, it.3, it.4);
    }
}

/// A trunk or a branch, with bark that follows it.
pub fn limb(c: &mut Canvas, points: &[Knot], tones: &Tones, seed: u32, lift: f32) {
    part(c, |own| bark(own, points, tones, seed, lift));
}

/// The same without a rim, for limbs that have grown together.
pub fn bark(own: &mut Canvas, points: &[Knot], tones: &Tones, seed: u32, lift: f32) {
    let sheet = Canvas::new(own.w, own.h);
    around(&sheet, points, |x, y, s, l, r, (tx, ty)| {
        let (nx, ny) = (-ty * s, tx * s);
        let rise = (1.0 - s * s).max(0.0).sqrt();
        let light = -nx * 0.55 - ny * 0.95 + rise * 0.75;
        let mut level = 1.35 + light * 1.55 + lift;
        // Plates of bark with cracks between them.
        let wide = if r > 9.0 { 5.4 } else { 4.2 };
        let u = s.asin() * r + rough(l / 11.0, s * 1.5, seed) * 7.0;
        let row = (u / wide).floor();
        let (across, id) = (u / wide - row, row as i32);
        let cut = rough(l / 9.0 + id as f32 * 7.3, id as f32, seed + 1);
        if across < 0.24 && cut > -0.2 {
            level -= 1.0;
        } else if across < 0.5 && cut > -0.05 {
            level += 0.45;
        }
        // And some of the plates are broken across.
        if r > 6.0 && (l / 17.0 + hash(id, 3, seed) as f32 / 9e8).fract() < 0.07 {
            level -= 0.7;
        }
        level += rough(l / 15.0, s * 2.0, seed + 2) * 0.9 + dither(x, y) * 0.55;
        own.set(x, y, pick(tones, level));
    });
}

/// A cane of bamboo with its knots.
pub fn cane(c: &mut Canvas, from: (f32, f32), to: (f32, f32), r: f32, tones: &Tones, seed: u32) {
    let every = 19.0 + (hash(1, 1, seed) % 9) as f32;
    let first = (hash(2, 1, seed) % 17) as f32;
    let mut own = Canvas::new(c.w, c.h);
    around(c, &[(from.0, from.1, r), (to.0, to.1, r)], |x, y, s, l, _, (tx, ty)| {
        let light = -(-ty * s) * 0.7 - (tx * s) * 0.9;
        let k = (l + first) % every;
        let knot = if k < 1.0 { -1.7 } else if k < 2.2 { 1.1 } else if k > every - 2.0 { 0.5 } else { 0.0 };
        let streak = rough(l / 8.0, s * 4.0, seed) * 0.7;
        own.set(x, y, pick(tones, 2.35 + light * 1.5 + knot + streak + dither(x, y) * 0.3));
    });
    own.outline();
    c.draw(&own, 0, 0, false);
}

/// A string that sags between two points.
pub fn string(c: &mut Canvas, from: (i32, i32), to: (i32, i32), sag: f32, color: u32) {
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
    let mut last = from;
    for n in 0..=steps {
        let t = n as f32 / steps as f32;
        let at = |a: i32, b: i32| a as f32 + (b - a) as f32 * t;
        let next = (at(from.0, to.0).round() as i32, (at(from.1, to.1) + sag * 4.0 * t * (1.0 - t)).round() as i32);
        c.line(last, next, color);
        last = next;
    }
}
