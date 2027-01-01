//! The burrow itself: round and low, its walls quilted until no hard edge was
//! left, and the dark earth around it.

use super::cloth::*;
use crate::art_props::{Tones, pick};
use crate::canvas::{Canvas, LIT, bayer, mix};
use pup_shared::map::{hash, noise};

pub const W: i32 = 352;
pub const H: i32 = 240;
/// The middle of the floor, and how far the walls are from it.
pub const MID: (f32, f32) = (176.0, 150.0);
const ROUND: f32 = 161.0;
/// How much of its depth one sees of the floor, and how high the roof is.
const DEEP: f32 = 51.0;
const HIGH: f32 = 112.0;
/// How far the floor goes on towards the one who looks.
const NEAR: f32 = 76.0;
/// Where the lamp hangs.
pub const LAMP: (i32, i32) = (168, 52);
/// Half the width of the way out.
pub const OUT: i32 = 17;
const PATCH: (f32, f32) = (0.2, 0.225);

/// Felt that had another colour once.
const DUSTY: Tones = [0x472945, 0x66394D, 0x855257, 0xA56F63, 0xC8947C];

/// What the darkness around a room begins with.
const EVENING: u32 = 0x3B2C5A;

/// The point of the wall that is so far around and so high, in radians.
pub fn on_wall(around: f32, up: f32) -> (f32, f32) {
    let wide = up.cos().powf(0.55);
    (MID.0 + ROUND * wide * around.sin(), MID.1 - DEEP * wide * around.cos() - HIGH * up.sin())
}

/// The other way round: what one sees of the wall at a pixel.
fn wall_at(x: i32, y: i32) -> Option<(f32, f32)> {
    let across = (x as f32 - MID.0) / ROUND;
    let rise = MID.1 - y as f32;
    let (mut last, mut up) = (f32::MIN, 0.0f32);
    while up < 1.5 {
        let wide = up.cos().powf(0.55);
        let left = wide * wide - across * across;
        if left < 0.0 {
            return None;
        }
        let here = DEEP * left.sqrt() + HIGH * up.sin();
        if here >= rise {
            return (up > 0.0).then(|| ((across / wide).clamp(-1.0, 1.0).asin(), up));
        }
        if here < last {
            return None;
        }
        last = here;
        up += 0.006;
    }
    None
}

pub fn is_floor(x: i32, y: i32) -> bool {
    let (dx, dy) = ((x as f32 - MID.0) / ROUND, y as f32 - MID.1);
    if dx.abs() > 0.995 {
        return false;
    }
    if dy < 0.0 {
        return dx * dx + (dy / DEEP).powi(2) <= 1.0;
    }
    let sag = (x as f32 * 0.05).sin() * 1.6;
    dx.abs().powf(2.5) + (dy / (NEAR + sag)).powf(2.5) <= 1.0 || (x - MID.0 as i32).abs() < OUT
}

fn is_inside(x: i32, y: i32) -> bool {
    is_floor(x, y) || wall_at(x, y).is_some()
}

/// Whatever lies on the threshold gets lost in the evening outside.
pub fn into_the_evening(c: &mut Canvas) {
    for (x, y) in (222..H).flat_map(|y| (MID.0 as i32 - 56..MID.0 as i32 + 56).map(move |x| (x, y))) {
        let aside = ((x - MID.0 as i32).abs() - 27).max(0);
        let t = (y - 222) * 18 - aside * 11 + (bayer(x, y) - 8) * 5;
        if t > 236 {
            c.px[(y * W + x) as usize] = LIT | EVENING;
        } else {
            c.blend(x, y, EVENING, t.max(0));
        }
    }
}

/// How much light comes from the lamp, from 1.0 down to 0.0.
pub fn lamplight(x: i32, y: i32) -> f32 {
    let (dx, dy) = ((x - LAMP.0 - 14) as f32, (y - LAMP.1 - 40) as f32 * 1.15);
    (1.0 - dx.hypot(dy) / 190.0).max(0.0)
}

/// Whose turn it is among the cloths: mostly berries, some of the others.
fn cloth_of(n: i32, row: i32) -> &'static Tones {
    [&BERRY, &ROSE, &MOSS, &BERRY, &MUSTARD, &ROSE, &BERRY, &MOSS, &CREAM, &BERRY][(hash(n, row, 411) % 10) as usize]
}

/// How a print changes the tone, `a` and `b` go from -1.0 to 1.0.
fn print(kind: u32, a: f32, b: f32) -> f32 {
    let on = match kind {
        0 => (a * 5.0 + 10.0).fract() < 0.34,
        1 => (b * 4.0 + 10.0).fract() < 0.34,
        2 => ((a * 2.0 + 10.0).fract() - 0.5).abs() < 0.17 && ((b * 2.0 + 10.0).fract() - 0.5).abs() < 0.17,
        3 => ((a * 2.5 + 10.0).fract() < 0.5) != ((b * 2.5 + 10.0).fract() < 0.5),
        4 => ((a + b) * 3.0 + 10.0).fract() < 0.34,
        _ => false,
    };
    if on { [0.9, -0.8, 1.1, -0.7, 0.8][kind as usize % 5] } else { 0.0 }
}

/// Diamonds, each of them a small cushion.
fn quilt(x: i32, y: i32, (around, up): (f32, f32)) -> u32 {
    let (u, v) = (around / PATCH.0, up / PATCH.1);
    let (p, q) = (u + v + (v * 1.7).sin() * 0.06, u - v + (u * 2.1).sin() * 0.06);
    let (a, b) = (p.fract_up() * 2.0 - 1.0, q.fract_up() * 2.0 - 1.0);
    let (n, row) = (p.floor() as i32, q.floor() as i32);
    let it = hash(n, row, 412);
    let edge = a.abs().max(b.abs());
    // The sides that look at the lamp are lit, and the seams lie deep.
    let side = ((LAMP.0 - x) as f32 / 60.0).clamp(-1.0, 1.0);
    let high = ((y - LAMP.1) as f32 / 40.0).clamp(-1.0, 1.0);
    let puff = ((a + b) * side * 0.5 + (a - b) * high * 0.55) * edge.powi(2) * 1.1 - (edge - 0.6).max(0.0) * 3.4;
    let light = lamplight(x, y);
    let level = 1.25 + light * 2.3 + puff + print(it / 16 % 11, a, b) * (0.3 + light * 0.45);
    let tones = cloth_of(n, row);
    let color = if edge > 0.93 { tones[0] } else { tone(tones, level, (x, y), 0.8) };
    mix(color, 0x33203F, ((0.5 - light) * 300.0).clamp(0.0, 140.0) as i32)
}

trait Part {
    fn fract_up(self) -> f32;
}

impl Part for f32 {
    /// What is left above the next lower whole number.
    fn fract_up(self) -> f32 {
        self - self.floor()
    }
}

/// Where the seams meet, every other time with a big button.
fn buttons(c: &mut Canvas) {
    for (p, q) in (-12..13i32).flat_map(|q| (-12..13i32).map(move |p| (p, q))) {
        let (u, v) = ((p + q) as f32 / 2.0, (p - q) as f32 / 2.0);
        let (around, up) = (u * PATCH.0, v * PATCH.1);
        if !(0.08..1.0).contains(&up) || around.abs() > 1.2 {
            continue;
        }
        let (x, y) = on_wall(around, up);
        let (x, y) = (x.round() as i32, y.round() as i32);
        if wall_at(x, y).is_none() || is_floor(x, y + 3) {
            continue;
        }
        let light = lamplight(x, y);
        let dim = |color: u32| mix(color, 0x33203F, ((0.62 - light) * 300.0).clamp(0.0, 150.0) as i32);
        c.ellipse(x as f32, y as f32, 1.9, 1.9, dim(0x3A1830));
        if (p + q).rem_euclid(2) == 0 && (p - q).rem_euclid(4) < 2 {
            let tones = [&CREAM, &MUSTARD, &ROSE, &MOSS][(hash(p, q, 417) % 4) as usize];
            piece(c, (x - 4, y - 4), (9, 9), |c| {
                c.stamp(2, 2, &[".444.", "43332", "42323", "43332", ".222."], false, |l, _, _| {
                    Some(dim(tones[l as usize - '0' as usize]))
                });
            });
        }
    }
}

/// The floor is of felt, in some large pieces that are sewn together.
fn felt(x: i32, y: i32) -> u32 {
    let light = lamplight(x, y);
    let (fx, fy) = (x as f32, y as f32);
    let fold = (noise(x, y * 2, 46, 413) - 0.5) * 0.7;
    let nap = (noise(x, y * 3, 7, 414) - 0.5) * 0.35;
    // Light falls in a pool before her chair.
    let pool = (1.0 - ((fx - 196.0) / 110.0).hypot((fy - 166.0) / 44.0)).max(0.0);
    let level = 0.95 + light * 1.9 + pool * 1.5 + fold + nap;
    let seams = [
        fy - 196.0 - (fx * 0.021).sin() * 7.0 - fx * 0.03,
        (fx - 118.0 - (fy * 0.06).sin() * 4.0 + (fy - 196.0) * 0.5) * if fy < 200.0 { 1.0 } else { 99.0 },
        (fx - 236.0 + (fy * 0.05).sin() * 5.0 - (fy - 200.0) * 0.4) * if fy > 203.0 { 1.0 } else { 99.0 },
    ];
    let piece_of = (seams[0] > 0.0) as usize * 2 + if seams[0] > 0.0 { seams[2] > 0.0 } else { seams[1] > 0.0 } as usize;
    let tones = [&FELT, &FELT, &DUSTY, &FELT][piece_of];
    let near = seams.iter().fold(f32::MAX, |m: f32, s| m.min(s.abs()));
    let along = if seams[0].abs() == near { x } else { y };
    if near < 0.6 {
        return tone(tones, level - 1.3, (x, y), 0.4);
    }
    if (2.0..3.0).contains(&near) && along.rem_euclid(7) < 4 {
        return tone(&ROSE, level + 0.2, (x, y), 0.4);
    }
    tone(tones, level + piece_of as f32 * 0.08, (x, y), 0.6)
}

/// How far every pixel is from the inside of the burrow.
fn distances() -> Vec<i32> {
    let mut far: Vec<i32> = grid(W, H).map(|(x, y)| if is_inside(x, y) { 0 } else { 9_999 }).collect();
    // Two sweeps with steps of 5 to the side and 7 aslant.
    for back in [false, true] {
        for n in 0..W * H {
            let n = if back { W * H - 1 - n } else { n };
            let (x, y) = (n % W, n / W);
            let s = if back { 1 } else { -1 };
            for (dx, dy, cost) in [(s, 0, 5), (0, s, 5), (s, s, 7), (-s, s, 7)] {
                let (px, py) = (x + dx, y + dy);
                if px >= 0 && py >= 0 && px < W && py < H {
                    far[n as usize] = far[n as usize].min(far[(py * W + px) as usize] + cost);
                }
            }
        }
    }
    far
}

/// Everything that does not stand or hang in it.
pub fn shell() -> Canvas {
    let mut c = Canvas::new(W, H);
    let far = distances();
    let at = |x: i32, y: i32| far[(y.clamp(0, H - 1) * W + x.clamp(0, W - 1)) as usize];
    for (x, y) in grid(W, H) {
        let d = at(x, y) as f32 / 5.0;
        if d == 0.0 {
            let color = match wall_at(x, y) {
                Some(p) if !is_floor(x, y) => quilt(x, y, p),
                _ => felt(x, y),
            };
            c.set(x, y, color);
            continue;
        }
        // A thick padded roll where the burrow is cut open, tied with cord.
        let thick = 11.0 + ((y - 140) as f32 / 70.0).clamp(0.0, 1.0) * 3.0;
        if d <= thick {
            let across = d / thick * 2.0 - 1.0;
            let (gx, gy) = ((at(x + 2, y) - at(x - 2, y)) as f32, (at(x, y + 2) - at(x, y - 2)) as f32);
            let long = gx.hypot(gy).max(1.0);
            let (nx, ny) = (gx / long * across, gy / long * across);
            let (lx, ly) = ((LAMP.0 - x) as f32, (LAMP.1 + 50 - y) as f32);
            let away = lx.hypot(ly).max(1.0);
            let place = (y as f32 - 118.0).atan2((x as f32 - MID.0) * 0.72) * 4.3 + 40.35;
            let (n, along) = (place.floor() as i32, place.fract());
            let tones = [&BERRY, &ROSE, &MOSS, &BERRY, &MUSTARD, &ROSE, &MOSS][n.rem_euclid(7) as usize];
            let tied = along.min(1.0 - along);
            let crease = if tied < 0.035 { 1.8 } else { (0.16 - tied).max(0.0) * 7.0 * (0.4 + across.abs()) };
            let facing = (nx * lx + ny * ly) / away;
            let round = (1.0 - across * across).max(0.0).sqrt();
            let level = 0.35 + facing * 1.5 + round * 0.9 + lamplight(x, y) * 1.5 - crease + print(n as u32 % 5 * 2, along * 2.0, across) * 0.3;
            let color = if d <= 1.0 || d > thick - 1.0 { 0x23142E } else { mix(tone(tones, level, (x, y), 0.8), 0x33203F, 50) };
            c.set(x, y, color);
            continue;
        }
        // Earth, that gets lost in the evening.
        let border = x.min(y).min(W - 1 - x).min(H - 1 - y) as f32;
        let deep = (((d - thick) / 20.0).max(1.0 - border / 12.0) + (bayer(x, y) as f32 - 7.5) / 24.0).clamp(0.0, 1.0);
        let clod = noise(x, y, 11, 415) + noise(x, y, 5, 416) * 0.4;
        let soil = if clod > 0.95 { 0x50394F } else if clod < 0.42 { 0x38253F } else { 0x432E4A };
        let p = mix(soil, EVENING, (deep * 256.0) as i32);
        c.px[(y * W + x) as usize] = LIT | p;
    }
    buttons(&mut c);
    way_out(&mut c);
    // The wall stands on the floor: a deep shadow in the corner between them.
    for x in 0..W {
        for y in 60..MID.1 as i32 + 30 {
            let (dx, dy) = ((x as f32 - MID.0) / ROUND, (y as f32 - MID.1) / DEEP);
            let d = (dx * dx + dy.min(0.0).powi(2)).sqrt();
            if d <= 1.0 && is_floor(x, y) {
                let t = ((d - 0.86) / 0.14 * 150.0) as i32 + (bayer(x, y) - 8) * 3;
                c.blend(x, y, 0x2A1538, t.clamp(0, 170));
            }
        }
    }
    c
}

/// One leaves the burrow through the cuff of a sleeve.
fn way_out(c: &mut Canvas) {
    let mid = MID.0 as i32;
    for y in 214..H {
        // Towards the door it gets dark.
        for x in mid - OUT..mid + OUT {
            c.blend(x, y, 0x2A1538, ((y - 216) * 7 + (bayer(x, y) - 8) * 3).clamp(0, 190));
        }
    }
    // A knitted mat, and the cuff on both sides of it.
    piece(c, (mid - 17, 220), (34, 18), |c| {
        for (x, y) in grid(32, 16) {
            let border = x < 3 || x > 28 || y < 2 || y > 13;
            let diamond = ((x - 16).abs() + (y - 8).abs() * 2).rem_euclid(10) < 3;
            let tones = if border || diamond { &CREAM } else { &BERRY };
            let mesh = (x + (y % 2) * 2) % 4 == 0;
            c.set(x + 1, y + 1, pick(tones, 2.6 - mesh as i32 as f32 * 0.8 - y as f32 * 0.06));
        }
    });
    for (left, mirror) in [(mid - OUT - 14, false), (mid + OUT - 2, true)] {
        piece(c, (left - 1, 213), (19, 32), |c| {
            for (x, y) in grid(16, 29) {
                let bow = 1.0 - ((x as f32 - 7.5) / 8.5).powi(2);
                if (y as f32) < 4.0 - bow * 4.0 {
                    continue;
                }
                // Ribs, with two bands of another wool.
                let tones = if (7..10).contains(&y) || (13..16).contains(&y) { &CREAM } else { &MOSS };
                let rib = [0.9, 0.2, -1.0][(x % 3) as usize];
                let level = 0.5 + rib * 0.75 + bow * 1.3 + if y < 4 { 0.7 } else { 0.0 } - y as f32 * 0.03;
                c.set(if mirror { 16 - x } else { x + 1 }, y + 1, pick(tones, level));
            }
        });
    }
}
