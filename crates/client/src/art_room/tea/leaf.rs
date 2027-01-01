//! Leaves: on the bamboo, in bunches on the line, and close before one's nose.

use super::wood::{dither, part, string};
use crate::art_props::{Tones, pick};
use crate::canvas::Canvas;
use pup_shared::map::hash;

pub const GREEN: Tones = [0x1E3A4A, 0x2F5E58, 0x55875C, 0x93B568, 0xDCE39A];
pub const NEAR: Tones = [0x1A1230, 0x2A2448, 0x3A3C62, 0x4C5C78, 0x6E8A92];
/// Mint, buds of roses, lemon leaves and lavender.
const BUNCHES: [Tones; 4] = [
    [0x2C5A56, 0x3F8070, 0x66AC88, 0xA0D2A0, 0xE0F4C8],
    [0x7A2E58, 0xB04C6E, 0xE0788C, 0xF6A8A8, 0xFFDCD0],
    [0x4E6A3C, 0x7C9646, 0xB0C25C, 0xDCE48C, 0xF8F8C8],
    [0x4E3A7C, 0x7456A4, 0xA080CC, 0xC8ACE6, 0xEEDCFA],
];

/// A long leaf from its stem, in a direction.
pub fn leaf(c: &mut Canvas, (x, y): (f32, f32), turn: f32, long: f32, tones: &Tones) {
    let steps = (long * 2.0) as i32;
    for n in 0..=steps {
        let t = n as f32 / steps as f32;
        // It bends under its own weight.
        let a = turn + (t * t) * 0.5 * turn.cos().signum();
        let (px, py) = (x + a.cos() * long * t, y + a.sin() * long * t);
        let half = (t * std::f32::consts::PI).sin().powf(0.7) * (long * 0.13).max(1.0) * (1.0 - t * 0.35);
        for k in -8i32..=8 {
            let off = k as f32 / 2.0;
            if off.abs() <= half {
                let (qx, qy) = ((px - a.sin() * off) as i32, (py + a.cos() * off) as i32);
                let level = if off * a.cos() < -0.4 { 3.0 } else if off.abs() < 0.5 { 2.4 } else { 1.6 } - t * 0.7;
                c.set(qx, qy, pick(tones, level + dither(qx, qy) * 0.5));
            }
        }
    }
}

/// Some leaves that hang from one point.
pub fn sprig(c: &mut Canvas, at: (f32, f32), turns: &[f32], long: f32, tones: &Tones) {
    part(c, |c| {
        for (n, turn) in turns.iter().enumerate() {
            let long = long * (0.8 + (hash(n as i32, at.1 as i32, 982) % 10) as f32 / 28.0);
            leaf(c, at, *turn, long, tones);
        }
    });
}

/// A line with bunches of tea that dries above the jars.
pub fn drying_line(c: &mut Canvas, from: (i32, i32), to: (i32, i32)) {
    string(c, from, to, 5.0, 0x8A6A58);
    for n in 0..4 {
        let t = (n as f32 + 1.6) / 5.2;
        let x = from.0 as f32 + (to.0 - from.0) as f32 * t;
        let y = from.1 as f32 + (to.1 - from.1) as f32 * t + 20.0 * t * (1.0 - t);
        let tones = &BUNCHES[n as usize];
        let (x, y) = (x as i32, y as i32);
        part(c, |c| {
            // Stems above the ribbon; below it the leaves stand apart.
            for (dx, up) in [(-1, 2), (0, 3), (1, 1)] {
                c.rect(x + dx, y + 2 - up, 1, up, 0x9A8258);
            }
            let long = 15 + n % 2 * 2;
            for d in 2..long {
                let t = d as f32 / long as f32;
                let half = (1.0 + (t * 2.6).sin() * 5.2) as i32 - (hash(d / 2, n, 983) % 2) as i32;
                for dx in -half..=half {
                    let gap = hash((dx + 20) / 2, d / 3, 984 + n as u32) % 6 == 0 && d > 6;
                    let tip = d > long - 4 && hash(dx, n, 985) % 2 == 0;
                    if tip || gap && dx.abs() == half {
                        continue;
                    }
                    let lit = 2.4 - dx as f32 * 0.22 + ((hash(dx + 9, d / 2, 986) % 5) as f32 - 2.0) * 0.55 - gap as i32 as f32;
                    c.set(x + dx, y + d, pick(tones, lit));
                }
            }
            c.rect(x - 1, y + 2, 3, 2, [0xCB5D43, 0xF7E6D0, 0xD9A345, 0xF7E6D0][n as usize]);
        });
    }
}
