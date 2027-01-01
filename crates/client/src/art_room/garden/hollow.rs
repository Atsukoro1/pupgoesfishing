//! The place where he sleeps. It has the shape of his shell.

use super::brush::*;
use super::ground::{cushions, daisy, light, tuft};
use crate::canvas::Canvas;
use pup_shared::map::noise;

/// The middle of the lower edge of the dent, and half its width and height.
const DENT: (f32, f32) = (204.0, 145.0);
const SHELL: (f32, f32) = (36.0, 42.0);
/// Moss that somebody has lain on for two hundred years: dry, warm and golden.
const NEST: Ramp = [0x2A2438, 0x45363E, 0x675140, 0x8A7146, 0xAE944F, 0xCFB563, 0xE9D78C, 0xFBF0C0];

/// How far out of the dent a point is; 1.0 is its rim.
fn out(x: f32, y: f32) -> f32 {
    let (dx, dy) = ((x - DENT.0) / SHELL.0, y - DENT.1);
    let dy = if dy < 0.0 { dy / SHELL.1 } else { dy / 9.0 };
    (dx.abs().powf(2.2) + dy.abs().powf(2.0)).sqrt()
}

/// The bank of moss around it.
pub fn bank(c: &mut Canvas) {
    shadow(c, (202.0, 157.0), (74.0, 9.0), 0.5);
    for (x, y, size) in [(166, 96, 9), (186, 86, 8), (222, 88, 9), (240, 98, 8), (252, 112, 7), (152, 112, 7)] {
        tuft(c, (x, y), size, -0.4);
    }
    part(c, |c| {
        for (x, y) in each(c) {
            let (dx, dy) = ((x as f32 - 202.0) / 60.0, (y as f32 - 152.0) / 68.0);
            let rough = (noise(x, y, 11, 96) - 0.5) * 0.2 + (noise(x, y, 4, 97) - 0.5) * 0.1;
            if y > 158 || dx.abs() > 0.97 + rough * 0.8 - (dy * 0.5 + 0.1).max(0.0) || dx.abs().powf(2.4) + (-dy).max(0.0).powf(1.9) + rough > 1.0 {
                continue;
            }
            let level = 2.9 - dx * 0.9 - dy * 1.5 + cushions(x, y, 13.0, 98) * 1.0 + light(x, 146) * 0.45;
            c.set(x, y, tone(&MOSS, level, x, y));
        }
    });
    for (x, y) in each(c).filter(|p| (160..250).contains(&p.0) && (96..158).contains(&p.1)) {
        let (fx, fy) = (x as f32, y as f32);
        let d = out(fx, fy) + (noise(x, y, 7, 110) - 0.5) * 0.1 + (noise(x, y, 3, 112) - 0.5) * 0.05;
        if d > 1.06 {
            continue;
        }
        let (dx, dy) = ((fx - DENT.0) / SHELL.0, (fy - DENT.1 + 20.0) / 26.0);
        // The light falls in from the upper left, so the far side of a dent has it.
        let deep = 3.5 + (dx * 0.8 + dy * 0.9) * 1.9;
        let level = if d > 0.99 {
            1.2 + (dx + dy) * 1.0
        } else if d > 0.83 && fy < DENT.1 {
            // The small plates of the rim.
            let along = ((fy - DENT.1) / SHELL.1).atan2(dx) * 4.3;
            deep + 0.7 - (along.rem_euclid(1.0) < 0.2) as i32 as f32 * 1.7
        } else {
            let (mut a, mut b) = (99.0f32, 99.0f32);
            for (q, r) in (-3..=3).flat_map(|r| (-3..=3).map(move |q| (q, r))) {
                let far = (fx - DENT.0 - q as f32 * 19.0 - (r & 1) as f32 * 9.5).hypot((fy - DENT.1 + 17.0) * 1.12 - r as f32 * 16.5);
                if far < a { (a, b) = (far, a) } else { b = b.min(far) }
            }
            // What was a seam of the shell is a ridge here, lit on one side.
            let ridge = b - a;
            deep + if ridge < 1.7 { 1.2 } else if ridge < 3.6 { -1.1 } else { -0.3 + (ridge.min(10.0) - 6.0) * 0.06 }
        };
        let straw = (noise(x * 2 + y, y * 3, 4, 111) - 0.5) * 1.3;
        c.set(x, y, tone(&NEST, level + straw, x, y));
    }
    for x in [146, 153, 161, 170, 181, 224, 236, 247, 255, 260] {
        tuft(c, (x, 160 - x % 2), 4 + x % 3, 0.9);
    }
    for (n, (x, y)) in [(150, 122), (157, 106), (172, 95), (196, 89), (224, 94), (243, 107), (254, 128), (147, 140)].into_iter().enumerate() {
        daisy(c, (x, y), n);
    }
    // Straws that stick out of his bed.
    for (x, y, dx, dy) in [(168, 128, -5, -3), (239, 122, 5, -4), (241, 138, 6, -1), (176, 110, -3, -4), (228, 106, 3, -5), (169, 139, -6, 0)] {
        c.line((x, y), (x + dx, y + dy), NEST[5]);
        c.set(x + dx, y + dy, NEST[6]);
    }
}

/// The lip of the hollow, in front of his feet.
pub const LIP: (i32, i32) = (148, 161);

pub fn lip() -> Canvas {
    let mut c = Canvas::new(108, 24);
    part(&mut c, |c| {
        for (x, y) in each(c) {
            let dx = (x as f32 - 54.0) / 52.0;
            if dx.abs() >= 1.0 {
                continue;
            }
            let mid = 17.0 - dx.abs().powf(2.2) * 10.0;
            let half = 5.0 * (1.0 - dx.abs().powi(3)).sqrt() + (noise(x, 1, 5, 99) - 0.5) * 2.4;
            let t = (y as f32 - mid) / half;
            if t.abs() <= 1.0 {
                let level = 4.3 - t * 1.9 - dx * 0.5 + cushions(x, y, 9.0, 100) * 0.7;
                c.set(x, y, tone(&MOSS, level, x, y));
            }
        }
    });
    for (n, (x, y)) in [(14, 11), (29, 16), (82, 17), (95, 11)].into_iter().enumerate() {
        daisy(&mut c, (x, y), n + 1);
    }
    // His glasses, which he will look for, and his mug.
    part(&mut c, |c| c.stamp(24, 8, &[".ggg..ggg.", "gwbgggwbg.", "gbbg.gbbgg", ".gg...gg.."], false, |l, _, _| Some(match l { 'g' => 0xC8923C, 'w' => 0xFFFFFF, _ => 0xA8D0D8 })));
    part(&mut c, |c| c.stamp(77, 4, &["tttttt..", "665543.3", "655433.3", "655l433.", "65lll3..", "655l43..", ".5443..."], false, |l, _, _| Some(match l { 't' => 0x7A4A36, 'l' => GREEN[3], _ => CREAM[l as usize - '0' as usize - 1] })));
    c
}
