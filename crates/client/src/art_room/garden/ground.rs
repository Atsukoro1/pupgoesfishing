//! Moss, the path that two hundred years have worn into it, and the stream.

use super::brush::*;
use crate::canvas::{Canvas, mix};
use pup_shared::map::{hash, noise};

/// How far a point is from a way, and how far along that way it is. Heights
/// count more, because one sees the ground from the front.
fn beside(way: &[(f32, f32, f32)], x: i32, y: i32) -> (f32, f32) {
    let far = |p: &(f32, f32, f32)| (p.0 - x as f32).hypot((p.1 - y as f32) * 1.55) - p.2;
    let (n, d) = way.iter().map(far).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 99.0));
    (d, n as f32 / way.len() as f32)
}

/// His round, from plant to plant, and back to the hollow.
pub fn round() -> impl Fn(f32) -> (f32, f32, f32) {
    curve([
        (196.0, 169.0, 15.0), (244.0, 166.0, 11.0), (290.0, 163.0, 10.0), (318.0, 176.0, 9.0), (314.0, 200.0, 9.0), (280.0, 217.0, 10.0),
        (230.0, 228.0, 12.0), (180.0, 229.0, 13.0), (128.0, 225.0, 11.0), (95.0, 210.0, 10.0), (87.0, 189.0, 10.0), (104.0, 171.0, 10.0),
        (146.0, 166.0, 11.0), (196.0, 169.0, 15.0),
    ])
}

pub fn stream() -> impl Fn(f32) -> (f32, f32, f32) {
    curve([
        (330.0, 114.0, 3.0), (329.0, 127.0, 5.0), (317.0, 140.0, 4.0), (300.0, 152.0, 4.0), (284.0, 168.0, 4.0), (279.0, 186.0, 5.0), (284.0, 204.0, 5.0),
        (294.0, 217.0, 4.5), (304.0, 228.0, 5.0), (316.0, 252.0, 6.0),
    ])
}

fn samples(way: impl Fn(f32) -> (f32, f32, f32), count: i32) -> Vec<(f32, f32, f32)> {
    (0..=count).map(|n| way(n as f32 / count as f32)).collect()
}

/// Where the sun falls through the leaves, and how much is left elsewhere.
pub fn light(x: i32, y: i32) -> f32 {
    const POOLS: [(f32, f32, f32, f32, f32); 6] = [
        (208.0, 152.0, 66.0, 26.0, 2.5), (142.0, 200.0, 46.0, 16.0, 2.2), (236.0, 199.0, 42.0, 15.0, 2.6), (306.0, 184.0, 26.0, 17.0, 2.2),
        (188.0, 232.0, 46.0, 10.0, 1.7), (70.0, 184.0, 26.0, 20.0, 0.8),
    ];
    let (fx, fy) = (x as f32, y as f32);
    let leaves = noise(x + y / 2, y * 2, 13, 81) * 0.65 + noise(x + y / 2, y * 2, 6, 82) * 0.35;
    let sun = POOLS.iter().map(|p| {
        let d = ((fx - p.0) / p.2).powi(2) + ((fy - p.1) / p.3).powi(2);
        ((1.15 - d + (leaves - 0.5) * 1.1) * 2.2).clamp(0.0, 1.0) * p.4
    }).fold(0.0, f32::max);
    let edge = ((fx - MID.0) / HALF.0).powi(2) + ((fy - MID.1) / HALF.1).powi(2);
    sun - 0.85 - (edge - 0.45).max(0.0) * 2.4
}

pub fn inside(x: i32, y: i32) -> bool {
    let (dx, dy) = ((x as f32 - MID.0) / HALF.0, (y as f32 - MID.1) / HALF.1);
    let gate = (x - 192).abs() < 19 && (200..254).contains(&y);
    dx * dx + dy * dy <= 1.0 || gate
}

/// A cushion of moss: how far up its side a point is.
pub fn cushions(x: i32, y: i32, wide: f32, seed: u32) -> f32 {
    let high = wide * 0.62;
    let (gx, gy) = ((x as f32 / wide).floor() as i32, (y as f32 / high).floor() as i32);
    let mut best = 0.0f32;
    let mut level = 0.0;
    for (i, j) in (-1..=1).flat_map(|j| (-1..=1).map(move |i| (gx + i, gy + j))) {
        let r = hash(i, j, seed);
        let (cx, cy) = ((i as f32 + (r % 97) as f32 / 97.0) * wide, (j as f32 + (r / 97 % 89) as f32 / 89.0) * high);
        let (dx, dy) = ((x as f32 - cx) / wide / 0.85, (y as f32 - cy) / high / 0.85);
        let near = 1.0 - dx * dx - dy * dy;
        if near > best {
            best = near;
            level = -dx * 0.6 - dy * 1.0;
        }
    }
    level
}

pub fn paint(c: &mut Canvas) {
    let (path, water) = (samples(round(), 240), samples(stream(), 160));
    let door = samples(curve([(192.0, 262.0, 13.0), (190.0, 244.0, 11.0), (188.0, 230.0, 10.0)]), 30);
    let trodden = |x: i32, y: i32| {
        let rough = (noise(x, y * 2, 7, 83) - 0.5) * 7.0 + (noise(x, y * 2, 3, 84) - 0.5) * 2.5;
        let gate = if y > 236 && (x - 192).abs() < 19 { -6.0 } else { 99.0 };
        beside(&path, x, y).0.min(beside(&door, x, y).0).min(gate) + rough
    };
    let (w, h) = (c.w, c.h);
    let bare: Vec<f32> = each(c).map(|(x, y)| if inside(x, y) { trodden(x, y) } else { 99.0 }).collect();
    let wet: Vec<f32> = each(c).map(|(x, y)| beside(&water, x, y).0 + (noise(x, y * 2, 6, 85) - 0.5) * 3.0).collect();
    let at = |v: &Vec<f32>, x: i32, y: i32| if x < 0 || y < 0 || x >= w || y >= h { 99.0 } else { v[(y * w + x) as usize] };
    for (x, y) in each(c) {
        if !inside(x, y) {
            continue;
        }
        let sun = light(x, y);
        let (b, s) = (at(&bare, x, y), at(&wet, x, y));
        let color = if s < 0.0 {
            // Water, darker under its upper bank, with the light on it in lines.
            let bank = (1..4).find(|k| at(&wet, x, y - k) >= 0.0).map_or(0.0, |k| 1.9 - k as f32 * 0.5);
            let line = (noise(x * 2, y, 5, 86) > 0.64) as i32 as f32 * 1.3;
            tone(&WATER, 3.5 + sun * 0.5 - bank + line, x, y)
        } else if s < 2.2 {
            tone(&EARTH, 1.7 + sun * 0.7 + (at(&wet, x, y - 1) < 0.0) as i32 as f32, x, y)
        } else if b < 0.0 {
            // The path lies lower than the moss.
            let bank = (1..4).find(|k| at(&bare, x, y - k) >= 0.0).map_or(0.0, |k| 2.0 - k as f32 * 0.5);
            let worn = (noise(x, y * 4, 14, 87) - 0.5) * 1.2 + (-b / 9.0).min(1.0) * 0.7;
            tone(&EARTH, 3.7 + sun * 0.95 + worn - bank, x, y)
        } else {
            let lip = (at(&bare, x, y + 1) < 0.0 || at(&wet, x, y + 1) < 2.2) as i32 as f32 * -0.9
                + (at(&bare, x, y - 1) < 0.0 || at(&wet, x, y - 1) < 2.2) as i32 as f32 * 1.1;
            let soft = cushions(x, y, 15.0, 88) * 0.75 + (noise(x, y * 2, 24, 89) - 0.5) * 1.1;
            tone(&MOSS, 3.65 + sun * 0.95 + soft + lip, x, y)
        };
        c.set(x, y, color);
    }
}

/// Blades of grass out of one root.
pub fn tuft(c: &mut Canvas, (x, y): (i32, i32), high: i32, lift: f32) {
    for n in 0..high / 2 + 2 {
        let r = hash(x + n, y, 120);
        let side = (n as f32 / (high / 2 + 1) as f32 - 0.5) * 2.0;
        let tall = high as f32 * (1.0 - side.abs() * 0.45) + (r % 3) as f32 - 1.0;
        for k in 0..=tall as i32 {
            let t = k as f32 / tall;
            let px = x as f32 + side * high as f32 * (0.28 + t * t * 0.5);
            c.set(px as i32, y - k, tone(&MOSS, 2.0 + t * 2.8 + lift, px as i32, y - k));
        }
    }
}

/// Small flowers in the moss: white, pink or yellow.
pub fn daisy(c: &mut Canvas, (x, y): (i32, i32), n: usize) {
    let petal = [0xFFF6E4, 0xF6B0AC, 0xFFE08A][n % 3];
    c.set(x, y + 2, MOSS[1]);
    for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
        c.set(x + dx, y + dy, if dy == 1 || dx == 1 { mix(petal, 0x6A5A7A, 60) } else { petal });
    }
    c.set(x, y, if n % 3 == 2 { 0xC87838 } else { 0xF2B040 });
}

/// A leaf of fern with leaflets on both sides.
fn frond(c: &mut Canvas, (x, y): (f32, f32), (dx, dy): (f32, f32), lift: f32) {
    let long = dx.hypot(dy);
    for n in 0..=long as i32 {
        let t = n as f32 / long;
        let (px, py) = (x + dx * t, y + dy * (t * 1.75).sin());
        let wide = ((1.0 - t) * long * 0.2 + 1.0) * (0.35 + t).min(1.0);
        if n % 2 == 0 {
            for k in 1..=wide as i32 {
                let (qx, qy) = (px as i32 + k * dx.signum() as i32 / 2, k);
                c.set(qx, py as i32 - qy, tone(&GREEN, 3.9 - k as f32 * 0.1 + lift, qx, py as i32));
                c.set(qx, py as i32 + qy, tone(&GREEN, 2.5 - k as f32 * 0.1 + lift, qx, py as i32));
            }
        }
        c.set(px as i32, py as i32, tone(&GREEN, 2.0 + lift, px as i32, py as i32));
    }
}

pub fn fern(c: &mut Canvas, (x, y): (i32, i32), size: f32, lift: f32) {
    for (dx, dy, l) in [(-1.0f32, -0.45f32, -0.4f32), (1.0, -0.5, -0.5), (-0.75, -0.9, 0.0), (0.8, -0.95, 0.0), (-0.25, -1.15, 0.4), (0.3, -1.1, 0.3)] {
        part(c, |c| frond(c, (x as f32, y as f32), (dx * size, dy * size), lift + l));
    }
}

/// His feet are round, and he has gone this way more often than anybody can count.
fn steps(c: &mut Canvas) {
    let way = round();
    for n in 0..58 {
        let t = n as f32 / 58.0;
        let ((x, y, _), (tx, ty, _)) = (way(t), way((t + 0.01).min(1.0)));
        let (ax, ay) = (tx - x, ty - y);
        let far = ax.hypot(ay).max(0.01);
        let side = if n % 2 == 0 { 4.2 } else { -4.2 };
        let (px, py) = ((x - ay / far * side) as i32, (y + ax / far * side * 0.7) as i32);
        if hash(n, 3, 121) % 7 > 4 {
            continue;
        }
        for (dx, dy) in [(-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 0), (2, 1)] {
            c.blend(px + dx, py + dy, EARTH[1], 110);
        }
        for dx in [-1, 1] {
            c.blend(px + dx + 1, py - 1, EARTH[1], 80);
        }
        c.blend(px, py + 2, EARTH[6], 90);
        c.blend(px + 1, py + 2, EARTH[6], 90);
    }
}

/// Small things in the moss, in groups, with quiet moss between them.
pub fn scatter(c: &mut Canvas) {
    steps(c);
    // The smallest one has just been watered, and the can dripped all the way home.
    for (x, y, dx, dy) in within((94.0, 171.0), (10.0, 3.4)) {
        if dx * dx + dy * dy < 0.5 + noise(x, y, 3, 122) * 0.5 {
            c.blend(x, y, 0x2A2A44, 120);
        }
    }
    for (x, y) in [(92, 170), (98, 172)] {
        c.rect(x, y, 3, 1, WATER[5]);
    }
    for (x, y, wide) in [(106, 171, 3), (114, 169, 2), (121, 172, 3), (131, 168, 2), (139, 171, 2), (148, 167, 3), (157, 170, 2), (165, 168, 3), (174, 171, 2), (181, 168, 2)] {
        c.rect(x, y, wide, 2, EARTH[1]);
        c.set(x, y, WATER[5]);
    }
    for (x, y, size) in [
        (108, 184, 5), (112, 210, 6), (160, 214, 5), (176, 188, 5), (262, 186, 5), (268, 208, 6), (258, 180, 4), (246, 214, 5), (216, 184, 4), (274, 142, 6), (252, 150, 7),
        (322, 190, 5), (330, 160, 7), (344, 158, 8), (316, 152, 5), (26, 164, 8), (34, 150, 7), (118, 150, 6), (104, 158, 5), (78, 190, 5), (76, 216, 6), (142, 236, 5), (242, 237, 5), (286, 232, 5), (106, 228, 5),
    ] {
        tuft(c, (x, y), size, light(x, y) * 0.5 + 0.2);
    }
    for (n, (x, y)) in [
        (252, 190), (258, 193), (249, 196), (264, 199), (204, 190), (209, 187), (112, 190), (108, 205), (318, 208), (326, 196), (322, 156), (330, 152), (28, 174), (266, 148), (270, 152), (150, 218), (156, 216), (246, 206),
    ].into_iter().enumerate() {
        daisy(c, (x, y), n * 5 / 3);
    }
    // Pebbles at the edges of the path.
    for (x, y) in [(150, 176), (236, 176), (262, 158), (114, 218), (152, 232), (252, 234), (246, 222), (94, 198), (262, 226)] {
        c.rect(x, y, 3, 2, STONE[4]);
        c.rect(x, y, 2, 1, STONE[5]);
        c.rect(x, y + 2, 3, 1, EARTH[1]);
    }
    // Petals that have come down.
    for (x, y) in [(186, 172), (230, 168), (146, 170), (132, 222), (204, 226), (276, 218), (238, 188), (96, 186)] {
        c.set(x, y, BLUSH[5]);
        c.set(x + 1, y, BLUSH[4]);
    }
}

/// Under the root the stream finds its way out again.
pub fn drain(c: &mut Canvas) {
    for (x, y, _, dy) in within((305.0, 227.0), (7.0, 4.6)) {
        c.set(x, y, if dy < -0.55 { BARK[0] } else { WATER[if dy < 0.1 { 1 } else { 2 }] });
    }
    for (x, y) in [(300, 224), (303, 225), (307, 228), (302, 229)] {
        c.rect(x, y, 3, 1, WATER[5]);
    }
    for (x, y) in [(298, 231), (313, 228)] {
        tuft(c, (x, y), 5, 0.3);
    }
}

/// Where the water comes from: a hollow branch.
pub fn spring(c: &mut Canvas) {
    for (x, y, dx, dy) in within((328.0, 128.0), (11.0, 4.6)) {
        c.set(x, y, tone(&EARTH, 1.4, x, y));
        if dx * dx + dy * dy < 0.72 {
            c.set(x, y, tone(&WATER, 2.6 - dy * 1.2, x, y));
        }
    }
    part(c, |c| branch(c, &BARK, 90, |_, _| -0.1, 0.5, |t| (358.0 - t * 28.0, 90.0 + t * 14.0 + (t * 3.0).sin() * 1.5, 5.4 - t * 0.8)));
    for (x, y, dx, dy) in within((330.0, 105.0), (3.2, 3.8)) {
        c.set(x, y, if dx + dy < 0.2 { BARK[0] } else { BARK[1] });
    }
    for y in 107..128 {
        let bow = ((127 - y) as f32 / 9.0).powi(2) * 0.5;
        let x = 325 + bow as i32;
        c.set(x, y, WATER[5]);
        c.set(x + 1, y, WATER[if y % 3 == 0 { 6 } else { 4 }]);
        c.set(x + 2, y, WATER[3]);
    }
    for (x, y) in [(322, 127), (324, 126), (328, 127), (331, 128), (321, 129)] {
        c.set(x, y, WATER[6]);
    }
}
