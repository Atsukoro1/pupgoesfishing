//! The boat itself: a hull that lies upside down. It is seen from its stern,
//! which is cut away, towards the bow, where all planks meet.
//!
//! A cut across the boat is an arch. `s` says which one: 0.0 is at the bow,
//! 1.0 the one that is cut open, and what is above 1.0 is its thickness.

use crate::canvas::{Canvas, bayer};
use pup_shared::map::{hash, noise};

pub const WIDE: i32 = 384;
pub const HIGH: i32 = 256;
pub const MID: i32 = WIDE / 2;
/// Where the bow touches the ground.
pub const BOW: f32 = 104.0;
/// The flame of the lamp, and the door of the stove.
pub const LAMP: (i32, i32) = (173, 84);
pub const FIRE: (i32, i32) = (297, 151);
pub const PANE: (i32, i32) = (229, 76);
/// How many planks there are from the ground to the keel.
const PLANKS: f32 = 9.0;
/// Where the ribs are, and how thick.
const RIBS: [(f32, f32); 5] = [(0.10, 4.0), (0.24, 5.0), (0.42, 6.0), (0.66, 7.0), (0.93, 9.0)];

pub type Ramp = [u32; 8];
/// Tarred on the inside for forty years: night blue where no light comes,
/// then brown, then honey next to the lamp.
pub const TAR: Ramp = [0x20253C, 0x2C3149, 0x3F3B4F, 0x59494F, 0x775A50, 0x9A7354, 0xC2935F, 0xE9BE80];
/// Planks that were walked on with wet feet.
pub const DECK: Ramp = [0x2B2E46, 0x40394F, 0x5C4852, 0x7D5F57, 0x9C785F, 0xBC946E, 0xD8B283, 0xF0D2A0];

pub fn tone(ramp: &[u32], level: f32, x: i32, y: i32) -> u32 {
    let n = (level + (bayer(x, y) as f32 - 7.5) / 30.0).floor();
    ramp[(n.max(0.0) as usize).min(ramp.len() - 1)]
}

/// How much light falls on a point, from 0.0 to about 4.0.
pub fn lum(x: i32, y: i32) -> f32 {
    let from = |(lx, ly): (i32, i32), reach: f32, strong: f32| {
        let d = ((x - lx) as f32).hypot((y - ly) as f32 * 1.1) / reach;
        (1.0 - d).max(0.0) * strong
    };
    from((LAMP.0 - 4, LAMP.1 + 18), 150.0, 3.5) + from(FIRE, 76.0, 1.7)
}

/// Half the width of an arch on the ground, where that is, and where its top is.
fn arch(s: f32) -> (f32, f32, f32) {
    if s > 1.0 {
        let out = s - 1.0;
        return (180.0 + out * 110.0, BOW + 152.0 + out * 40.0, -20.0 - out * 130.0);
    }
    (180.0 * (1.0 - (1.0 - s).powf(2.6)), BOW + 152.0 * s, 18.0 - 38.0 * s)
}

/// How far from the middle the hull is at a height of the picture.
pub fn half(s: f32, y: f32) -> f32 {
    let (wide, ground, top) = arch(s);
    let up = ((ground - y) / (ground - top)).clamp(0.0, 1.0);
    wide * (1.0 - up.powi(3)).powf(0.6)
}

/// Which arch stands on the ground there.
pub fn depth(y: f32) -> f32 {
    ((y - BOW) / 152.0).max(0.0)
}

#[derive(Clone, Copy, PartialEq)]
pub enum At {
    Outside,
    /// The thickness of the planks where the boat is cut, from 0.0 to 1.0.
    Cut(f32),
    /// On which arch, and how far up from the ground to the keel.
    Hull(f32, f32),
    Floor,
}

pub fn at(x: i32, y: i32) -> At {
    let (dx, y) = ((x as f32 + 0.5 - MID as f32).abs(), y as f32);
    let near = depth(y);
    if y >= BOW && dx < half(near, y) - 0.01 {
        return At::Floor;
    }
    let (mut low, mut high) = (near, 1.2);
    if dx > half(1.1, y) {
        return At::Outside;
    }
    for _ in 0..18 {
        let s = (low + high) / 2.0;
        if half(s, y) < dx { low = s } else { high = s }
    }
    if low > 1.0 {
        return At::Cut((low - 1.0) * 10.0);
    }
    let (_, ground, top) = arch(low);
    let up = ((ground - y) / (ground - top)).clamp(0.0, 1.0);
    // Planks are as wide at the bilge, where the arch turns, as at the sides.
    let turn = up - 0.10 * (up * std::f32::consts::PI).sin();
    At::Hull(low, turn)
}

/// How far inside of an arch a point is, in pixels across it.
fn inside(s: f32, x: i32, y: i32) -> f32 {
    let (dx, y) = ((x as f32 + 0.5 - MID as f32).abs(), y as f32);
    let slope = half(s, y + 0.5) - half(s, y - 0.5);
    (half(s, y) - dx) / (1.0 + slope * slope).sqrt()
}

pub fn paint(c: &mut Canvas) {
    planks(c);
    for (s, thick) in &RIBS[..4] {
        rib(c, *s, *thick);
    }
    stem(c);
}

fn planks(c: &mut Canvas) {
    for y in 0..HIGH {
        for x in 0..WIDE {
            let At::Hull(s, up) = at(x, y) else { continue };
            let n = (up * PLANKS) as i32;
            let across = up * PLANKS - n as f32;
            let side = (x > MID) as i32;
            let along = (s * 420.0) as i32;
            // One plank is as dark as it got in its years.
            let butt = (along + (hash(n, side, 11) % 150) as i32) / 150;
            let own = (hash(n * 7 + butt, side, 12) % 100) as f32 / 100.0 - 0.5;
            let grain = noise(along, (up * PLANKS * 14.0) as i32, 9, 13);
            let mut level = 1.75 + lum(x, y) * 1.1 - up * 0.9 + own * 0.9 + (grain - 0.5) * 0.9;
            // Each plank lies over the next one, so its lower edge has shade.
            level += if across > 0.86 { -1.5 } else if across < 0.16 { 0.6 } else { 0.0 };
            // Far in the bow there is little room for light.
            level -= (0.1 - s).max(0.0) * 6.0;
            c.set(x, y, tone(&TAR, level, x, y));
        }
    }
}

fn rib(c: &mut Canvas, s: f32, thick: f32) {
    let (_, ground, _) = arch(s);
    for y in 0..=ground as i32 {
        for x in 0..WIDE {
            let d = inside(s, x, y);
            if !(-1.0..thick + 5.0).contains(&d) {
                continue;
            }
            let light = lum(x, y);
            if d >= thick {
                // What it keeps the light from.
                c.blend(x, y, 0x171A30, 130 - ((d - thick) * 24.0) as i32);
                continue;
            }
            let k = d / thick;
            let grain = noise(x + y, x - y, 5, 21) - 0.5;
            let edge = if d < 0.0 { -2.2 } else if k > 0.8 { 1.3 } else if k > 0.62 { 0.5 } else if k < 0.2 { -0.7 } else { 0.0 };
            let level = 2.3 + light * 0.95 + edge + grain * 0.7;
            c.set(x, y, tone(&TAR, if d > thick - 1.0 && light < 0.4 { level - 0.5 } else { level }, x, y));
        }
    }
}

/// The stem, and the keel that comes from it over our heads.
fn stem(c: &mut Canvas) {
    for y in 0..BOW as i32 + 3 {
        let wide = 6.0 + (1.0 - y as f32 / 34.0).max(0.0) * 9.0;
        for x in MID - wide as i32 - 4..MID + wide as i32 + 4 {
            let d = (x as f32 + 0.5 - MID as f32) / wide;
            if d.abs() > 1.0 {
                c.blend(x, y, 0x171A30, 110);
                continue;
            }
            let grain = noise(x * 5, y, 9, 31) - 0.5;
            let edge = if d < -0.75 { 1.0 } else if d > 0.7 { -1.1 } else { 0.0 };
            c.set(x, y, tone(&TAR, 2.2 + lum(x, y) + edge + grain * 1.1, x, y));
        }
    }
}

/// The rib next to us and the thickness of the planks, which frame it all.
pub fn frame(c: &mut Canvas) {
    rib(c, RIBS[4].0, RIBS[4].1);
    for y in 0..HIGH {
        for x in 0..WIDE {
            match at(x, y) {
                At::Cut(out) => {
                    let level = if out < 0.15 { 0.0 } else if out < 0.36 { 3.4 } else if out < 0.8 { 1.8 } else { 2.9 };
                    c.set(x, y, tone(&TAR, level + lum(x, y) * 0.4, x, y));
                    // What grows on a boat that nobody turns over again.
                    let tuft = hash(x / 5, y / 7, 14) % 5 == 0 && !(70..WIDE - 70).contains(&x) && y > 8;
                    if out > 0.9 && tuft {
                        let side = if x < MID { -1 } else { 1 };
                        for k in 0..3 + (hash(x, y, 15) % 4) as i32 {
                            c.set(x + side * (k / 2), y - k, [0x2C4450, 0x3A5A5A, 0x55766A][(k as usize / 2).min(2)]);
                        }
                    }
                }
                _ => {}
            }
        }
    }
}
