//! The floor of planks, and the water that has come in under the hull.

use super::hull::{At, DECK, HIGH, LAMP, MID, WIDE, at, depth, half, lum, tone};
use crate::canvas::{Canvas, mix};
use pup_shared::map::{hash, noise};

/// The last row of the planks on which he sits, and how thick they are.
pub const EDGE: i32 = 144;
pub const THICK: i32 = 4;
/// The landing stage across the water: from, to, its back and its front.
pub const STAGE: (i32, i32, i32, i32) = (106, 214, 191, 207);

/// The cover of his hatch floats beside it: from, to, its back and its front.
pub const HATCH: (i32, i32, i32, i32) = (140, 180, 211, 229);

pub const DEEP: [u32; 8] = [0x141E38, 0x182B47, 0x1D3B58, 0x265168, 0x356C78, 0x528E8C, 0x86B9A6, 0xD2E8C4];

/// Where the slip comes out of the water at a height of the picture.
pub fn shore(y: i32) -> i32 {
    let down = (y - EDGE) as f32 / (HIGH - EDGE) as f32;
    (209.0 - 40.0 * down.max(0.0).powf(1.3)) as i32 + [0, 1, 1, 0, -1, 0][(y / 9) as usize % 6]
}

pub fn on_stage(x: i32, y: i32) -> bool {
    (STAGE.0..STAGE.1).contains(&x) && (STAGE.2..STAGE.3).contains(&y)
}

pub fn wet(x: i32, y: i32) -> bool {
    y >= EDGE && x < shore(y) && at(x, y) == At::Floor && !on_stage(x, y) && !on_hatch(x, y)
}

fn on_hatch(x: i32, y: i32) -> bool {
    (HATCH.0..HATCH.1).contains(&x) && (HATCH.2..HATCH.3).contains(&y)
}

pub fn paint(c: &mut Canvas) {
    for y in 0..HIGH {
        for x in 0..WIDE {
            if at(x, y) != At::Floor {
                continue;
            }
            let out = shore(y) - x;
            let color = if wet(x, y) {
                // One sees the planks go down, until it is too deep.
                let clear = ((1.0 - out as f32 / 46.0).max(0.0) * 150.0) as i32;
                let lake = lake(x, y);
                if out == 1 { mix(lake, 0xBFE0D0, 120) } else { mix(lake, mix(deck(x, y), 0x2F6A74, 110), clear) }
            } else {
                let moss = (1.0 - (-out) as f32 / 13.0).clamp(0.0, 1.0) * (noise(x, y, 6, 45) + 0.35);
                let green = if on_stage(x, y) || y < EDGE { 0 } else { (moss * 150.0) as i32 };
                mix(deck(x, y), 0x3E6660, green)
            };
            c.set(x, y, color);
        }
    }
    faces(c);
    foot(c);
}

fn deck(x: i32, y: i32) -> u32 {
    let stage = on_stage(x, y);
    // Boards are a little wider the nearer they are.
    let (n, down, high) = if stage {
        ((y - STAGE.2) / 8 + 50, (y - STAGE.2) % 8, 8)
    } else {
        let far = (((y - 100) as f32 / 9.0 + 1.0).powf(0.93) * 100.0) as i32;
        let before = (((y - 101) as f32 / 9.0 + 1.0).powf(0.93) * 100.0) as i32;
        let after = (((y - 99) as f32 / 9.0 + 1.0).powf(0.93) * 100.0) as i32;
        (far / 100, if after / 100 > far / 100 { 7 } else if before / 100 < far / 100 { 0 } else { 3 }, 8)
    };
    let along = x + (hash(n, 2, 41) % 97) as i32;
    let (board, along) = (along / 97, along % 97);
    let own = (hash(n, board, 42) % 100) as f32 / 100.0 - 0.5;
    let grain = noise(x, y * 6 + n * 31, 14, 43) - 0.5;
    let mut level = 2.35 + lum(x, y) * 1.05 + own * 0.8 + grain * 0.9;
    if down == high - 1 || along == 0 {
        level -= 1.5;
    } else if down == 0 {
        level += 0.5;
    }
    // It gets dark where the hull comes down.
    let wall = half(depth(y as f32), y as f32) - (x - MID).abs() as f32;
    level -= (1.0 - wall / 15.0).max(0.0) * 1.6;
    tone(&DECK, level + slip(x, y), x, y)
}

/// Strips of wood across the slip, so that one does not fall with wet feet.
/// It was green here before he was born.
fn slip(x: i32, y: i32) -> f32 {
    if y < STAGE.3 + THICK {
        return 0.0;
    }
    let out = shore(y) - x;
    match (out + 60).rem_euclid(17) {
        _ if !(-26..44).contains(&out) => 0.0,
        0 => 1.9,
        1 | 2 => 1.2,
        3 | 4 => -1.5,
        _ => 0.0,
    }
}

fn lake(x: i32, y: i32) -> u32 {
    let out = (shore(y) - x) as f32;
    let drift = noise(x, y * 4, 22, 51);
    // The slip goes on below the water, until one does not see it any more.
    let mut level = 1.1 + (drift - 0.5) * 1.6 + (1.0 - out / 54.0).max(0.0) * 2.2;
    level += lum(x, y) * 0.22;
    // Small waves.
    let wave = noise(x + y, y * 9, 13, 53);
    level += if wave > 0.80 { 1.0 } else if wave < 0.16 { -0.7 } else { 0.0 };
    // The evening comes in where the water does.
    let wall = half(depth(y as f32), y as f32) - (x - MID).abs() as f32;
    if x < MID {
        level += (1.0 - wall / 46.0).max(0.0) * 1.7;
    }
    let under = [(EDGE + THICK, -60, 400), (STAGE.3 + THICK, STAGE.0, STAGE.1), (HATCH.3, HATCH.0, HATCH.1)];
    for (top, left, right) in under {
        if (left..right).contains(&x) && y >= top {
            level -= (1.0 - (y - top) as f32 / 9.0).max(0.0) * 1.3;
        }
    }
    let base = tone(&DEEP, level, x, y);
    // The lamp hangs upside down in the water, in pieces.
    let d = (x - LAMP.0 + 3) as f32 + ((y / 2) as f32 * 1.9).sin() * 3.0;
    let glint = noise(x, y * 7, 9, 52) + (1.0 - d.abs() / 15.0).max(0.0) * 0.75;
    if glint > 1.06 && y > EDGE + 12 {
        return if glint > 1.28 { 0xFFE2A0 } else { mix(base, 0xE9A558, 170) };
    }
    base
}

/// The sides of the planks that one sees above the water.
fn faces(c: &mut Canvas) {
    for x in 0..WIDE {
        for (top, left, right) in [(EDGE, 0, shore(EDGE)), (STAGE.3, STAGE.0, shore(STAGE.3))] {
            for k in 0..THICK {
                if (left..right).contains(&x) && at(x, top + k) == At::Floor {
                    let joint = hash(x / 3, top, 44) % 9 == 0;
                    let level = [3.4, 2.1, 1.4, 0.2][k as usize] + lum(x, top) * 0.5 - joint as i32 as f32;
                    c.set(x, top + k, tone(&DECK, level, x, top + k));
                }
            }
        }
    }
}

/// The gunwale, on which the boat lies now. On the left it is over the water,
/// and the light of the evening comes in under it.
fn foot(c: &mut Canvas) {
    for y in BOW_ROW..HIGH {
        let edge = half(depth(y as f32), y as f32);
        for k in -3..9 {
            for side in [-1, 1] {
                let x = MID + side * (edge as i32 - k) - (side < 0) as i32;
                let over = side < 0 && y > EDGE;
                let level = [1.4, 2.6, 3.2, 1.8][(k + 3).clamp(0, 3) as usize];
                match k {
                    ..=0 => c.set(x, y, tone(&DECK, level + lum(x, y) * 0.8, x, y)),
                    1 if over => c.set(x, y, 0x10162C),
                    2..=3 if over => c.glow(x, y, if k == 2 { 0xB9C4F2 } else { 0x7F92D8 }),
                    _ if over => c.blend(x, y, 0x8FA0E0, 120 - k * 12),
                    _ => {}
                }
            }
        }
    }
}
const BOW_ROW: i32 = 106;
