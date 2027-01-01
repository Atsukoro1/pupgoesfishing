//! The few rules by which everything in this room is painted.

use crate::canvas::{Canvas, bayer};
use crate::art_props::roundness;
use pup_shared::map::noise;

/// From the deepest shade to a spot in the sun.
pub type Ramp = [u32; 8];

pub const MOSS: Ramp = [0x1C2538, 0x223C42, 0x2D5547, 0x44714C, 0x668F51, 0x93AC5A, 0xC4CB72, 0xEEE6A2];
pub const EARTH: Ramp = [0x2B1D2E, 0x443038, 0x644540, 0x865F49, 0xA97D55, 0xCBA067, 0xE6C586, 0xF9E5B2];
pub const BARK: Ramp = [0x251A2E, 0x3A2739, 0x553A45, 0x755150, 0x99715C, 0xBE9670, 0xE0BD8E, 0xF7E0B4];
pub const STONE: Ramp = [0x2A2740, 0x40405A, 0x5D6272, 0x7E8688, 0xA0A79C, 0xC2C5AE, 0xE0DEC2, 0xF8F2D8];
pub const GREEN: Ramp = [0x182A3C, 0x1F4450, 0x2C6658, 0x46895F, 0x74AE6C, 0xA9CF82, 0xD8EBA4, 0xF6FAD4];
pub const HONEY: Ramp = [0x5A2C3C, 0x8A4A40, 0xB87240, 0xE09A48, 0xF6BE62, 0xFFDB8C, 0xFFF0BE, 0xFFFBE8];
pub const BLUSH: Ramp = [0x5A2A4A, 0x8E4662, 0xC0647A, 0xE48A92, 0xF6B0AC, 0xFFD2C6, 0xFFEBDC, 0xFFFAF0];
pub const CREAM: Ramp = [0x6A4A5C, 0x94707A, 0xBE9C94, 0xDEC4AC, 0xF2E0C4, 0xFCF1DA, 0xFFFAEC, 0xFFFFFF];
pub const CLAY: Ramp = [0x4A2438, 0x743848, 0xA05250, 0xC87058, 0xE29268, 0xF4B484, 0xFFD6A8, 0xFFEED0];
pub const WATER: Ramp = [0x1C2C4C, 0x27456A, 0x356C8A, 0x4E98A4, 0x7CC2B8, 0xB0E0CC, 0xDDF4DE, 0xFFFFF0];

/// The ground of the glasshouse is round; this is its middle and half its size.
pub const MID: (f32, f32) = (192.0, 160.0);
pub const HALF: (f32, f32) = (172.0, 86.0);

/// Steps of a ramp, with a little dither where one goes over into the next.
pub fn tone(ramp: &Ramp, level: f32, x: i32, y: i32) -> u32 {
    let level = level + (bayer(x, y) as f32 - 7.5) / 16.0 * 0.55 + 0.5;
    ramp[(level.max(0.0) as usize).min(7)]
}

/// Draws something on a sheet of its own and lays it over the rest with a dark rim.
pub fn part(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(c.w, c.h);
    draw(&mut own);
    own.outline();
    c.draw(&own, 0, 0, false);
}

pub fn each(c: &Canvas) -> impl Iterator<Item = (i32, i32)> + use<> {
    let (w, h) = (c.w, c.h);
    (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)))
}

/// Pixels of a box that touches the canvas.
pub fn within((cx, cy): (f32, f32), (rx, ry): (f32, f32)) -> impl Iterator<Item = (i32, i32, f32, f32)> {
    let (x0, x1, y0, y1) = ((cx - rx).floor() as i32, (cx + rx).ceil() as i32, (cy - ry).floor() as i32, (cy + ry).ceil() as i32);
    (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (x, y, (x as f32 - cx) / rx, (y as f32 - cy) / ry)))
        .filter(|p| p.2 * p.2 + p.3 * p.3 <= 1.0)
}

/// A soft shadow on the ground.
pub fn shadow(c: &mut Canvas, at: (f32, f32), half: (f32, f32), thick: f32) {
    for (x, y, dx, dy) in within(at, half) {
        if c.solid(x, y) {
            let t = (1.0 - (dx * dx + dy * dy).sqrt()) * 2.0 * thick;
            let step = (t.min(thick) * 4.0 + (bayer(x, y) as f32 - 7.5) / 16.0).round() / 4.0;
            c.blend(x, y, 0x1C1634, (step * 256.0) as i32);
        }
    }
}

/// A round body of a ramp.
pub fn ball(c: &mut Canvas, at: (f32, f32), half: (f32, f32), ramp: &Ramp, lift: f32) {
    for (x, y, dx, dy) in within(at, half) {
        c.set(x, y, tone(ramp, roundness(dx, dy) * 1.25 + lift, x, y));
    }
}

/// Bark or skin along a path: streaks run the way it grows. `path` gives x, y
/// and half its width; `coat` covers what looks up.
pub fn branch(
    c: &mut Canvas, ramp: &Ramp, steps: i32, lift: impl Fn(f32, f32) -> f32, coat: f32, path: impl Fn(f32) -> (f32, f32, f32),
) {
    let mut long = 0.0;
    let mut last = path(0.0);
    for n in 0..=steps {
        let t = n as f32 / steps as f32;
        let (cx, cy, r) = path(t);
        long += (cx - last.0).hypot(cy - last.1);
        last = (cx, cy, r);
        let (from, to) = (path((t - 0.02).max(0.0)), path((t + 0.02).min(1.0)));
        let (ax, ay) = (to.0 - from.0, to.1 - from.1);
        let far = ax.hypot(ay).max(0.001);
        // Across the branch, towards the light in the upper left.
        let (mut nx, mut ny) = (-ay / far, ax / far);
        if nx * 0.6 + ny * 0.8 > 0.0 {
            (nx, ny) = (-nx, -ny);
        }
        for (x, y, dx, dy) in within((cx, cy), (r, r)) {
            let side = dx * nx + dy * ny;
            let streak = noise((side * r * 2.0) as i32 + 90, (long * 0.3) as i32, 3, 101);
            let crack = (r > 4.0 && streak < 0.3) as i32 as f32 * 1.1;
            let up = coat - 1.0 - side * ny * 1.3 + (noise(x, y, 6, 102) - 0.5) * 1.5;
            let color = if coat > 0.0 && up > 0.35 {
                tone(&MOSS, 2.2 + up * 1.4 + lift(x as f32, y as f32), x, y)
            } else {
                tone(ramp, 3.0 + side * 2.1 + (streak - 0.5) * 1.1 - crack + lift(x as f32, y as f32), x, y)
            };
            c.set(x, y, color);
        }
    }
}

/// A smooth way through points, at 0.0 to 1.0.
pub fn curve<const N: usize>(points: [(f32, f32, f32); N]) -> impl Fn(f32) -> (f32, f32, f32) {
    move |t| {
        let at = t.clamp(0.0, 1.0) * (N - 1) as f32;
        let n = (at as usize).min(N - 2);
        let t = at - n as f32;
        let p = |k: i32| points[(n as i32 + k).clamp(0, N as i32 - 1) as usize];
        let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
        let mixed = |a: f32, b: f32, c: f32, d: f32| {
            0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
        };
        (mixed(a.0, b.0, c.0, d.0), mixed(a.1, b.1, c.1, d.1), mixed(a.2, b.2, c.2, d.2).max(0.5))
    }
}

/// Darkens a picture that stands in the shade.
pub fn shaded(mut art: Canvas, t: i32) -> Canvas {
    for (x, y) in each(&art) {
        if art.solid(x, y) {
            art.blend(x, y, 0x1E1A3A, t);
        }
    }
    art
}
