//! The lake beyond the open side. Everything cool in it is painted in five
//! steps of brightness, because the game puts the sky of the hour there.

use super::wood::{dither, places, rough};
use super::{HORIZON, MOON, WIDE};
use crate::canvas::Canvas;
use pup_shared::map::hash;

/// From dark to light; the game tells them apart by their brightness.
pub const SKY: [u32; 5] = [0x241E58, 0x5A4A96, 0x8A76BE, 0xB8A4DC, 0xE6DAF6];
const MOONLIGHT: [u32; 4] = [0xE9C7B4, 0xF9DFC0, 0xFFF1D2, 0xFFFBEA];

pub fn sky(level: f32) -> u32 {
    SKY[level.clamp(0.0, 4.0) as usize]
}

pub fn paint(c: &mut Canvas, foot: i32) {
    for (x, y) in places(0, 0, WIDE, foot) {
        let (dx, dy) = ((x - MOON.0) as f32, (y - MOON.1) as f32);
        let near = (1.0 - dx.hypot(dy) / 74.0).max(0.0);
        let level = if y < HORIZON {
            let up = (HORIZON - y) as f32 / HORIZON as f32;
            let cloud = rough(x as f32 / 34.0 + 3.0, y as f32 / 6.0, 931) + rough(x as f32 / 13.0, y as f32 / 3.5, 932) * 0.4;
            let bank = if cloud > 0.16 { 0.85 } else if cloud > 0.06 { 0.3 } else { 0.0 };
            3.7 - up * 3.3 + near * 1.3 + bank * (1.0 - up * 0.4)
        } else {
            let down = (y - HORIZON) as f32 / (foot - HORIZON) as f32;
            let wave = rough(x as f32 / 15.0, y as f32 / 2.2, 933);
            2.75 - down * 1.9 + near * 0.9 + if wave > 0.2 { 1.0 } else if wave < -0.26 { -0.8 } else { 0.0 }
        };
        c.glow(x, y, sky(level + dither(x, y) * 0.9));
    }
    far_shore(c);
    moon(c, foot);
    for n in 0..26 {
        let (x, y) = ((hash(n, 1, 934) % WIDE as u32) as i32, (hash(n, 2, 934) % 40) as i32);
        if (x - MOON.0).pow(2) + (y - MOON.1).pow(2) > 700 {
            c.glow(x, y, 0xFFF6DC);
            if n % 6 == 0 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    c.glow(x + dx, y + dy, SKY[3]);
                }
            }
        }
    }
}

/// Hills in the mist, and one island with a light that somebody left on.
fn far_shore(c: &mut Canvas) {
    for x in 0..WIDE {
        let back = 5.0 + rough(x as f32 / 30.0, 0.0, 935) * 9.0 + rough(x as f32 / 9.0, 0.0, 936) * 2.0;
        let front = 1.5 + rough(x as f32 / 22.0, 4.0, 937) * 9.0;
        for up in 0..back.max(0.0) as i32 {
            c.glow(x, HORIZON - 1 - up, SKY[2]);
        }
        for up in 0..front.max(0.0) as i32 {
            c.glow(x, HORIZON - 1 - up, SKY[1]);
        }
    }
    let (cx, cy) = (262, HORIZON + 1);
    for dx in -17i32..=17 {
        let t = dx as f32 / 17.0;
        let up = ((1.0 - t * t) * 5.0 + rough(dx as f32 / 3.0, 1.0, 938) * 3.0) as i32;
        for dy in -up..=1 {
            c.glow(cx + dx, cy + dy, SKY[if dy == -up { 1 } else { 0 }]);
        }
        // It stands on its head in the water.
        for dy in 2..2 + up / 2 {
            if (dy + dx / 3) % 2 == 0 {
                c.glow(cx + dx, cy + dy, SKY[1]);
            }
        }
    }
    for (x, y, r) in [(-7, -8, 4), (2, -10, 5), (9, -6, 3)] {
        for (px, py) in places(cx + x - r, cy + y - r, r * 2 + 1, r * 2 + 1) {
            let d = (px - cx - x).pow(2) + (py - cy - y).pow(2);
            if d <= r * r + 1 {
                c.glow(px, py, SKY[(d < r * r / 2 && py < cy + y) as usize]);
            }
        }
    }
    c.glow(cx - 2, cy - 3, 0xFFE2A0);
    c.glow(cx - 2, cy - 2, 0xFFC878);
    c.glow(cx - 2, cy + 4, 0xE8A878);
}

fn moon(c: &mut Canvas, foot: i32) {
    let (mx, my) = MOON;
    for (x, y) in places(mx - 20, my - 20, 41, 41) {
        let (dx, dy) = ((x - mx) as f32, (y - my) as f32);
        let d = dx.hypot(dy);
        if d <= 14.3 {
            let sea = [(-4.0, -3.0, 4.2), (4.5, 3.5, 3.6), (3.0, -6.0, 2.2), (-3.0, 7.0, 2.4), (-9.0, 3.0, 1.8)];
            let spot = sea.iter().any(|s| (dx - s.0).hypot(dy - s.1) < s.2);
            let level = 3.0 - (d > 12.6 && dx + dy > 0.0) as i32 as f32 - spot as i32 as f32 * 1.2 + dither(x, y) * 0.4;
            c.glow(x, y, MOONLIGHT[level.clamp(0.0, 3.0) as usize]);
        } else if d < 18.0 + dither(x, y) * 4.0 {
            c.glow(x, y, SKY[4]);
        }
    }
    // Its way over the water, towards the room.
    for y in HORIZON..foot {
        let down = (y - HORIZON) as f32;
        let wide = 4.0 + down * 0.42 + (hash(0, y, 939) % 6) as f32;
        let aside = (hash(1, y, 939) % 7) as f32 - 3.0;
        for x in (mx as f32 - wide * 1.6) as i32..(mx as f32 + wide * 1.6) as i32 {
            let off = ((x - mx) as f32 - aside).abs() / wide;
            let piece = hash((x + y * 3) / 5, y, 940) % 8;
            if off < 1.0 && piece as f32 > 1.0 + off * 6.0 && y % 3 != 2 {
                c.glow(x, y, MOONLIGHT[if off < 0.45 { 2 } else { 1 } - (down > 26.0) as usize]);
            }
        }
    }
}
