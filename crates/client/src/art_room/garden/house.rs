//! The glasshouse: panes of evening between the branches of the oldest tree,
//! which was there first.

use super::brush::*;
use super::ground::cushions;
use crate::art_props::{Tones, clouds};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::{hash, noise};

/// The dome over the ground.
const HIGH: f32 = 214.0;
pub const LEAVES: Tones = [0x1F4A5A, 0x2F7272, 0x529C82, 0x8CC898, 0xD3ECB4];
pub const SHADY: Tones = [0x1A2A42, 0x204450, 0x2C6060, 0x458070, 0x74A888];
pub const OUTSIDE: Tones = [0x241B3E, 0x2B2448, 0x302C50, 0x343A5A, 0x3E4C66];
pub const DARK: Tones = [0x17172E, 0x1B2338, 0x213444, 0x2A4A52, 0x3B665E];

/// The row where the ground ends and the glass begins.
pub fn sill(x: i32) -> f32 {
    let dx = (x as f32 - MID.0) / HALF.0;
    MID.1 - 68.0 * (1.0 - dx * dx).max(0.0).sqrt()
}

pub fn under_glass(x: i32, y: i32) -> bool {
    let (dx, dy) = ((x as f32 - MID.0) / HALF.0, (y as f32 - MID.1) / HIGH);
    dx * dx + dy * dy <= 1.0 && (y as f32) < sill(x).max(MID.1 - 60.0)
}

pub fn glass(c: &mut Canvas) {
    for (x, y) in each(c) {
        if !under_glass(x, y) {
            continue;
        }
        // The sun stands low behind the leaves, left of the middle.
        let (dx, dy) = ((x as f32 - 196.0) / 150.0, (y as f32 - 74.0) / 90.0);
        let near = 1.0 - (dx * dx + dy * dy).sqrt();
        let cloud = noise(x, y * 3, 34, 91) * 0.8 + noise(x, y * 3, 12, 92) * 0.3;
        let level = 2.1 + near * 2.0 + (cloud - 0.55) * 1.3 + (bayer(x, y) as f32 - 7.5) / 18.0;
        // Old glass, and every pane mirrors a little.
        let glint = ((x + y * 2 / 3).rem_euclid(58) < 4 || (x + y * 2 / 3).rem_euclid(58) == 7) && noise(x, y, 26, 106) > 0.5;
        let level = level + glint as i32 as f32;
        // `Chamber` puts the sky of the hour into these.
        c.glow(x, y, [0x2C2C50, 0x484878, 0x7A7AA8, 0xA8A8D0, 0xE0E0F8][(level.max(1.0) as usize).min(4)]);
    }
}

/// Bushes that look in from outside.
pub fn outside(c: &mut Canvas) {
    for (n, x) in (16..372).step_by(9).enumerate() {
        let (foot, r) = (sill(x), 9.0 + noise(x, 3, 20, 93) * 15.0);
        for (px, py, dx, dy) in within((x as f32, foot - r * 0.5), (r * 0.8, r)) {
            if under_glass(px, py) {
                let level = (-dx * 0.5 - dy * 0.8 + 0.2) * 1.2 + (bayer(px, py) as f32 - 7.5) / 16.0;
                c.set(px, py, [0x3D3F66, 0x53527C, 0x7A6A92][(level + 0.9).clamp(0.0, 2.0) as usize]);
            }
        }
        let _ = n;
    }
}

/// Living ribs, and thin twigs around them.
pub fn ribs(c: &mut Canvas) {
    part(c, |c| {
        for (up, half, flat) in [(34.0, 172.0, 62.0), (74.0, 158.0, 52.0), (116.0, 130.0, 42.0)] {
            for x in (192 - half as i32)..=(192 + half as i32) {
                let dx: f32 = (x as f32 - 192.0) / half;
                let y = MID.1 - up - flat * (1.0 - dx * dx).max(0.0).sqrt() + (x as f32 * 0.14).sin() * 1.2;
                c.set(x, y as i32, BARK[4]);
                c.set(x, y as i32 + 1, BARK[2]);
            }
        }
    });
    for (foot, lean, seed) in [(30.0, 0.50, 1.0), (118.0, 0.30, 2.0), (152.0, 0.2, 3.0), (236.0, -0.1, 4.0), (278.0, 0.16, 5.0), (318.0, 0.34, 6.0), (350.0, 0.46, 7.0)] {
        let base = sill(foot as i32) + 3.0;
        let way = move |t: f32| {
            let over = (t * 1.35).sin().powi(2);
            let x = foot + (192.0 - foot) * over * (0.45 + lean) + (t * 9.0 + seed).sin() * 2.2;
            (x, base - t * (base + 12.0), 3.6 - t * 1.3 + (0.08 - t).max(0.0) * 40.0)
        };
        part(c, |c| branch(c, &BARK, 200, |_, _| -0.3, 0.0, way));
        // They are alive: leaves come out of them wherever they like.
        for n in 1..9 {
            let (x, y, _) = way(n as f32 * 0.085 + (seed * 0.7).fract() * 0.05);
            let side = if (n + seed as i32) % 2 == 0 { 1 } else { -1 };
            leaf(c, (x as i32 + side * 2, y as i32), side, n % 3 == 0);
        }
    }
}

/// A small leaf on a twig.
pub fn leaf(c: &mut Canvas, (x, y): (i32, i32), side: i32, large: bool) {
    let rows: &[&str] = if large { &["..444.", ".45543", "243332", ".2221."] } else { &[".44.", "2443", ".22."] };
    let w = rows[0].len() as i32;
    part(c, |c| c.stamp(if side > 0 { x } else { x - w + 1 }, y - rows.len() as i32 + 1, rows, side < 0, |l, _, _| Some(GREEN[l as usize - '0' as usize])));
}

/// Soil and low moss all along the foot of the glass.
pub fn border(c: &mut Canvas) {
    for (x, y) in each(c) {
        let top = sill(x) - 5.0 - noise(x, 0, 9, 94) * 7.0;
        let dx = (x as f32 - MID.0) / HALF.0;
        if dx.abs() <= 1.0 && y as f32 >= top && (y as f32) < sill(x) + 5.0 {
            let t = (y as f32 - top) / 12.0;
            c.set(x, y, tone(&MOSS, 3.9 - t * 3.0 + cushions(x, y, 9.0, 95) * 0.8 - dx.abs() * 1.2, x, y));
        }
    }
}

/// The oldest tree. It carries the house.
pub fn tree(c: &mut Canvas) {
    shadow(c, (92.0, 156.0), (78.0, 15.0), 0.55);
    part(c, |c| {
        branch(c, &BARK, 300, |_, _| -1.3, 0.0, curve([(90.0, 60.0, 13.0), (66.0, 24.0, 9.0), (50.0, -10.0, 7.0)]));
        // The bough over the whole room comes down as its right wall.
        branch(c, &BARK, 900, |_, y| 0.1 - (30.0 - y).max(0.0) * 0.012, 0.62, curve([
            (92.0, 70.0, 15.0), (118.0, 37.0, 13.0), (164.0, 18.0, 10.5), (218.0, 11.0, 9.0), (274.0, 18.0, 8.0), (322.0, 46.0, 7.0), (348.0, 92.0, 6.5), (357.0, 138.0, 7.5), (360.0, 162.0, 9.0), (362.0, 172.0, 13.0),
        ]));
        branch(c, &BARK, 600, |_, _| -0.3, 0.5, curve([
            (84.0, 74.0, 13.0), (58.0, 50.0, 9.5), (38.0, 76.0, 7.5), (27.0, 118.0, 6.5), (25.0, 148.0, 7.5), (24.0, 162.0, 9.0), (22.0, 172.0, 13.0),
        ]));
        let roots: [&[(f32, f32, f32)]; 7] = [
            &[(78.0, 122.0, 9.0), (50.0, 138.0, 7.0), (30.0, 142.0, 3.0)],
            &[(104.0, 124.0, 9.0), (128.0, 138.0, 7.0), (146.0, 136.0, 3.0)],
            &[(72.0, 128.0, 11.0), (54.0, 150.0, 8.0), (38.0, 158.0, 3.0)],
            &[(74.0, 134.0, 12.0), (68.0, 154.0, 8.0), (62.0, 168.0, 3.0)],
            &[(92.0, 134.0, 12.0), (96.0, 154.0, 8.0), (90.0, 166.0, 3.0)],
            // Pups have sat on this one for as long as anybody knows.
            &[(98.0, 128.0, 12.0), (112.0, 148.0, 9.0), (132.0, 156.0, 6.5), (152.0, 152.0, 5.0), (164.0, 158.0, 2.5)],
            &[(84.0, 130.0, 14.0), (80.0, 152.0, 8.0), (78.0, 160.0, 4.0)],
        ];
        for way in roots {
            let way: Vec<_> = way.to_vec();
            let n = way.len();
            let all: [(f32, f32, f32); 5] = std::array::from_fn(|k| way[k.min(n - 1)]);
            let whole = curve(all);
            let end = (n - 1) as f32 / 4.0;
            branch(c, &BARK, 260, |_, y| -0.3 - (y - 150.0).max(0.0) * 0.03, 0.35, move |t| whole(t * end));
        }
        trunk(c);
    });
    for (x, y, dx, dy) in within((131.0, 150.5), (10.0, 2.6)) {
        c.set(x, y, tone(&BARK, 6.1 - dx.abs() * 1.3 - dy * 0.8, x, y));
    }
    notches(c);
    // Somebody rents the hole.
    part(c, |c| for (x, y, dx, dy) in within(NEST, (8.5, 9.5)) {
        c.set(x, y, tone(&BARK, 4.4 - dx * 1.4 - dy * 1.2, x, y));
    });
    for (x, y, dx, dy) in within(NEST, (6.4, 7.4)) {
        c.set(x, y, tone(&BARK, 0.2 + (dy + dx * 0.4).max(0.0) * 1.1, x, y));
    }
    c.stamp(83, 71, &["..444..", ".45443.", "4544432", "4kk4kk2", "444y432", "4566532", "4655652", "3566532"], false, |l, _, _| Some(match l { 'k' => 0x3A2342, 'y' => 0xF2B040, _ => CREAM[l as usize - '0' as usize - 1] }));
    for (x, y, dx, dy) in [(80, 79, 4, 1), (84, 80, 6, -1), (88, 79, 5, 1)] {
        c.line((x, y), (x + dx, y + dy), EARTH[6]);
    }
}

/// The hole in the trunk.
pub const NEST: (f32, f32) = (86.5, 74.5);

fn trunk(c: &mut Canvas) {
    for (x, y) in each(c).filter(|p| (0..162).contains(&p.1) && (30..140).contains(&p.0)) {
        let (fx, fy) = (x as f32, y as f32);
        let mid = 88.0 - ((fy - 40.0) / 120.0 * 2.6).sin() * 7.0;
        let flare = ((fy - 112.0).max(0.0) / 40.0).powi(2);
        let slim = (60.0 - fy).max(0.0) * 0.09;
        let (left, right) = (19.0 - slim + flare * 16.0 + (fy * 0.11).sin() * 1.5, 20.0 - slim + flare * 15.0 + (fy * 0.09 + 1.0).sin() * 1.5);
        let across = if fx < mid { (fx - mid) / left } else { (fx - mid) / right };
        let foot = 158.0 - across * across * 14.0;
        if across.abs() > 1.0 || fy > foot {
            continue;
        }
        // Bark in long plates that lean with the trunk.
        let turn = across.asin() * 22.0 + 60.0 + (fy * 0.05).sin() * 3.0;
        let plates = noise((turn * 2.0) as i32, (fy * 0.28) as i32, 7, 103);
        let fine = noise((turn * 3.0) as i32, (fy * 0.5) as i32, 3, 104);
        let crack = ((plates - 0.5).abs() < 0.045) as i32 as f32 * 1.7;
        let level = 3.6 - (across + 0.3).abs() * 2.3 + (plates - 0.5) * 1.6 + (fine - 0.5) * 1.1 - crack - (70.0 - fy).max(0.0) * 0.012;
        let moss = noise(x, y * 2, 12, 105) + (fy - 120.0) / 90.0 - across * 0.25;
        c.set(x, y, if moss > 0.86 && fy > 122.0 {
            tone(&MOSS, 3.0 - across * 1.4 + (fine - 0.5) * 2.0, x, y)
        } else {
            tone(&BARK, level, x, y)
        });
    }
}

/// How tall pups were. The oldest notches have nearly grown over.
fn notches(c: &mut Canvas) {
    const PAW: &[&str] = &[".o.o.", "o...o", ".ooo.", ".ooo."];
    for (n, (x, y, colour)) in [
        (70, 146, 0), (84, 142, 0), (76, 137, 0), (88, 133, 0xC0647A), (73, 129, 0x7CC2B8), (87, 124, 0xFFDB8C), (75, 119, 0xC9A0E0), (88, 115, 0xF6B0AC), (74, 109, 0xFFF0BE),
    ].into_iter().enumerate() {
        let (fresh, wide) = (n as i32, 8 + (n as i32 * 5) % 3);
        for k in 0..wide {
            let end = k == 0 || k == wide - 1;
            c.blend(x + k, y, BARK[0], 190);
            if !end {
                c.blend(x + k, y + 1, if n > 2 { BARK[7] } else { BARK[4] }, 110 + fresh * 16);
                c.blend(x + k, y + 2, BARK[6], fresh * 20);
                c.blend(x + k, y - 1, BARK[1], 140);
            }
        }
        if colour > 0 {
            c.stamp(if n % 2 == 0 { x - 7 } else { x + wide + 2 }, y - 2, PAW, false, |_, _, _| Some(colour));
        }
    }
}

/// A strand that hangs down, with leaves on both sides.
pub fn vine(c: &mut Canvas, (x, y): (i32, i32), long: i32, flowers: bool, ramp: &Ramp) {
    for k in 0..long {
        let px = x + ((k as f32 * 0.13 + x as f32).sin() * 2.2) as i32;
        c.set(px, y + k, ramp[2]);
        if k % 4 == 1 {
            let side = if k / 4 % 2 == 0 { 1 } else { -1 };
            let near = (k * 3 / long) as usize;
            for (dx, dy, l) in [(1, 0, 4), (2, 0, 3), (1, 1, 2), (2, 1, 2), (1, -1, 4)] {
                c.set(px + dx * side, y + k + dy, ramp[l + (near > 1) as usize]);
            }
        }
        if flowers && k > long / 3 && k % 5 == 3 {
            for (dx, dy, l) in [(0, 0, 5), (1, 0, 4), (-1, 0, 4), (0, 1, 3), (0, -1, 6)] {
                c.set(px + dx, y + k + dy, BLUSH[l]);
            }
        }
    }
}

/// A heap of leaves: its middle, its size and how it is seen.
fn heap(c: &mut Canvas, (x, y): (f32, f32), (rx, ry): (f32, f32), tones: &Tones, seed: u32) {
    let balls: Vec<(f32, f32, f32)> = (0..9).map(|n| {
        let r = |k: i32| (hash(n, k, seed) % 1000) as f32 / 1000.0;
        let a = n as f32 * 2.4 + r(1);
        let far = (n as f32 / 9.0).sqrt();
        let size = ry * (0.62 - far * 0.2 + r(2) * 0.12);
        (x - a.cos() * far * rx * 0.75, y - a.sin() * far * ry * 0.6, size.max(4.0))
    }).collect();
    part(c, |c| clouds(c, &balls, tones, seed));
}

/// Leaves under the roof, close and dark at the edge, light where the sun is.
pub fn canopy(c: &mut Canvas) {
    part(c, |c| {
        for (x, y, long) in [(136, 22, 20), (176, 12, 14), (250, 14, 22), (300, 34, 18), (338, 66, 22), (48, 52, 22), (28, 80, 20)] {
            vine(c, (x, y), long, x != 48 && x != 250, &GREEN);
        }
    });
    for (n, (at, half, tones)) in (0..).zip([
        ((20.0, 34.0), (34.0, 26.0), &DARK), ((368.0, 40.0), (30.0, 28.0), &DARK), ((6.0, 84.0), (14.0, 20.0), &DARK), ((380.0, 92.0), (14.0, 22.0), &DARK),
        ((56.0, 12.0), (34.0, 20.0), &SHADY), ((326.0, 12.0), (32.0, 20.0), &SHADY), ((36.0, 52.0), (18.0, 13.0), &SHADY), ((350.0, 62.0), (16.0, 13.0), &SHADY),
        ((110.0, 6.0), (24.0, 15.0), &SHADY), ((282.0, 2.0), (24.0, 14.0), &SHADY), ((150.0, 0.0), (26.0, 13.0), &LEAVES), ((234.0, -3.0), (28.0, 13.0), &LEAVES), ((76.0, 30.0), (15.0, 10.0), &LEAVES), ((312.0, 30.0), (13.0, 9.0), &LEAVES),
    ]) {
        heap(c, at, half, tones, 1310 + n);
    }
    // A few blossoms, where there is light enough.
    for (x, y) in [(136, 8), (143, 3), (160, 7), (222, 5), (231, 2), (246, 6), (72, 27), (82, 31), (310, 27), (318, 32), (104, 12)] {
        for (dx, dy, l) in [(0, -1, 6), (-1, 0, 5), (1, 0, 4), (0, 1, 3), (0, 0, 7)] {
            c.set(x + dx, y + dy, BLUSH[l]);
        }
    }
}

/// Light in soft beams.
pub fn beams(c: &mut Canvas) {
    for (x0, half, thick, end) in [(122.0, 17.0, 1.0, 150.0), (154.0, 5.0, 0.7, 158.0), (214.0, 9.0, 0.8, 192.0), (236.0, 4.0, 0.6, 186.0)] {
        for (x, y) in each(c) {
            let off = ((x as f32 - y as f32 * 0.52 - x0) / half).abs();
            if off < 1.0 && (y as f32) < end && c.solid(x, y) {
                let glass = c.get(x, y) < crate::canvas::OPAQUE;
                let fade = ((end - y as f32) / 46.0).min(1.0) * ((y as f32 - 20.0) / 40.0).clamp(0.0, 1.0);
                let t = ((1.0 - off.powi(4)) * thick * fade * 2.6 + (bayer(x, y) as f32 - 7.5) / 16.0).round().max(0.0);
                if glass {
                    let p = c.get(x, y);
                    if p & 255 > p >> 16 & 255 {
                        c.blend(x, y, 0xF0F0FF, (t * 34.0) as i32);
                    }
                } else {
                    c.blend(x, y, 0xFFCF70, (t * 24.0) as i32);
                }
            }
        }
    }
}

/// The garden around the house. By night one sees little of it.
pub fn around(c: &mut Canvas) {
    for (n, (at, half)) in (0..).zip([
        ((26.0, 120.0), (26.0, 26.0)), ((360.0, 124.0), (24.0, 26.0)), ((18.0, 168.0), (20.0, 20.0)), ((368.0, 170.0), (20.0, 22.0)), ((36.0, 204.0), (26.0, 20.0)), ((350.0, 206.0), (28.0, 20.0)),
        ((76.0, 228.0), (30.0, 17.0)), ((312.0, 230.0), (32.0, 17.0)), ((130.0, 242.0), (30.0, 13.0)), ((254.0, 242.0), (32.0, 13.0)),
        ((38.0, 238.0), (34.0, 16.0)), ((346.0, 238.0), (34.0, 16.0)), ((12.0, 218.0), (16.0, 24.0)), ((372.0, 218.0), (16.0, 24.0)), ((96.0, 250.0), (30.0, 9.0)), ((288.0, 250.0), (30.0, 9.0)),
        ((30.0, 60.0), (28.0, 30.0)), ((354.0, 62.0), (28.0, 32.0)), ((70.0, 20.0), (30.0, 22.0)), ((318.0, 20.0), (30.0, 22.0)),
    ]) {
        heap(c, at, half, &OUTSIDE, 1340 + n);
    }
}

/// The low wall in front is a root that goes around the room.
pub fn rim(c: &mut Canvas) {
    let way = |t: f32| {
        let a = std::f32::consts::PI * (-0.04 + t * 1.08);
        (MID.0 - a.cos() * (HALF.0 - 2.0), MID.1 + a.sin() * (HALF.1 - 1.0) + (t * 40.0).sin() * 1.3)
    };
    for (from, to) in [(0.0, 0.448), (1.0, 0.552)] {
        let at = move |t: f32, shift: f32| {
            let (x, y) = way(from + (to - from) * t);
            (x, y + shift + (t * 17.0 + shift).sin() * 1.6)
        };
        part(c, |c| branch(c, &BARK, 500, |x, _| -0.9 - ((x - 192.0).abs() / 180.0) * 0.7, 0.55, move |t| {
            let (x, y) = at(t, 2.0);
            (x, y, 5.0 + (t * 23.0).sin() * 0.7)
        }));
        part(c, |c| branch(c, &BARK, 500, |x, _| -0.2 - ((x - 192.0).abs() / 180.0) * 0.9, 0.8, move |t| {
            let (x, y) = at(t, -2.5);
            (x, y, 3.2 + (t * 19.0).cos() * 0.5)
        }));
    }
    // Two shoots at the way out.
    for side in [-1.0f32, 1.0] {
        part(c, |c| branch(c, &BARK, 120, |_, _| -0.1, 0.3, |t| (192.0 + side * (24.0 - t * 3.0 + (t * 4.0).sin() * 2.0), 252.0 - t * 30.0, 4.6 - t * 2.8)));
        leaf(c, (192 + side as i32 * 22, 222), side as i32, true);
        leaf(c, (192 + side as i32 * 21, 224), -side as i32, false);
    }
}

/// Towards the edge of the picture everything goes over into the dark.
pub fn dissolve(c: &mut Canvas, (left, top): (i32, i32), size: (i32, i32)) {
    for (x, y) in each(c) {
        let (px, py) = (x + left, y + top);
        let near = px.min(size.0 - 1 - px).min((py + 2) * 3 / 2).min((size.1 - 1 - py) * 2);
        if near < 15 && near < bayer(x, y) && !((px - 192).abs() < 20 && py > 200) {
            c.px[(y * c.w + x) as usize] = 0;
        }
    }
}

/// Leaves in front of the house, close to whoever looks in.
pub fn before(left: bool) -> Canvas {
    let mut c = Canvas::new(104, 74);
    let leaves: &[(f32, f32, f32, f32, f32)] = if left {
        &[(20.0, 76.0, -16.0, -44.0, 8.0), (30.0, 78.0, -6.0, -62.0, 9.0), (44.0, 78.0, 14.0, -44.0, 9.0), (26.0, 78.0, -22.0, -22.0, 8.0), (52.0, 78.0, 32.0, -26.0, 8.0)]
    } else {
        &[(84.0, 76.0, 16.0, -46.0, 8.0), (74.0, 78.0, 4.0, -60.0, 9.0), (62.0, 78.0, -16.0, -40.0, 9.0), (80.0, 78.0, 22.0, -22.0, 8.0), (52.0, 78.0, -32.0, -24.0, 8.0)]
    };
    for &(x, y, dx, dy, wide) in leaves {
        part(&mut c, |c| {
            let long = dx.hypot(dy);
            let (ux, uy) = (dx / long, dy / long);
            for (px, py) in each(c) {
                let (qx, qy) = (px as f32 - x, py as f32 - y);
                let t = (qx * ux + qy * uy) / long;
                // Leaves bend over at their tips.
                let side = qx * -uy + qy * ux - (t * t) * dx.signum() * 7.0;
                let half = wide * (t.clamp(0.0, 1.0) * 3.14).sin().powf(0.65) * if t > 0.7 { 0.9 } else { 1.0 };
                if (0.0..=1.0).contains(&t) && side.abs() <= half {
                    let rib = side.abs() < 0.8;
                    let vein = ((t * 11.0 - side.abs() * 0.16).fract() < 0.18) as i32 as f32;
                    let level = 1.2 + t * 1.6 - side / wide * dx.signum() * 0.7 + rib as i32 as f32 * 0.9 - vein * 0.5 + (half - side.abs() < 1.2 && t > 0.3) as i32 as f32 * 0.7;
                    c.set(px, py, tone(&GREEN, level - 0.5, px, py));
                }
            }
        });
    }
    c
}
