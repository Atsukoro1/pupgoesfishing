//! Rugs: flat on the ground, seen from above and in front.

use super::home::{CREAM, GOLD, HONEY, paint};
use crate::art_props::{APRICOT, CORAL, ICE, LILAC, MINT, Sprite, Tones, sprite};
use crate::canvas::Canvas;
use pup_shared::map::hash;
use std::f32::consts::PI;

const NIGHT: Tones = [0x231F5C, 0x35307E, 0x4C47A0, 0x7470C4, 0xA9A4E6];

/// The middle of a rug on its canvas, and half its size.
const MIDDLE: (f32, f32) = (26.0, 17.0);
const HALF: (f32, f32) = (23.0, 13.5);

pub fn rug(look: usize) -> Sprite {
    let mut c = Canvas::new(54, 36);
    match look {
        0 => braided(&mut c),
        1 => striped(&mut c),
        2 => fish(&mut c),
        3 => moon(&mut c),
        4 => paw(&mut c),
        _ => sunflower(&mut c),
    }
    // Wool is thick enough to have an edge.
    let before = c.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            if !before.solid(x, y) && before.solid(x, y - 1) {
                c.set(x, y, crate::canvas::shade(before.get(x, y - 1), 62));
            }
        }
    }
    sprite(c, (26, 32), 0.0, 0)
}

/// Every pixel around the middle, with its place from -1.0 to 1.0.
fn each(mut f: impl FnMut(i32, i32, f32, f32)) {
    for y in 1..34 {
        for x in 1..53 {
            f(x, y, (x as f32 - MIDDLE.0) / HALF.0, (y as f32 - MIDDLE.1) / HALF.1);
        }
    }
}

/// Plaits wound into a circle.
fn braided(c: &mut Canvas) {
    const RINGS: [(&Tones, usize); 7] =
        [(&CORAL, 3), (&CREAM, 3), (&LILAC, 2), (&CREAM, 4), (&APRICOT, 3), (&CORAL, 2), (&CREAM, 3)];
    each(|x, y, u, v| {
        let d = (u * u + v * v).sqrt();
        if d > 1.0 {
            return;
        }
        let ring = ((1.0 - d) * 7.0) as usize;
        let (tones, tone) = RINGS[ring.min(6)];
        // Strands cross each other, the longer the ring the more of them.
        let strands = (d * 26.0).ceil();
        let plait = ((v.atan2(u) / PI + 1.0) * strands + (1.0 - d) * 7.0).fract();
        c.set(x, y, tones[if plait < 0.34 { tone - 1 } else { tone }]);
    });
}

fn striped(c: &mut Canvas) {
    const BANDS: [(&Tones, usize); 9] = [
        (&MINT, 2),
        (&CREAM, 3),
        (&MINT, 3),
        (&CORAL, 2),
        (&CREAM, 4),
        (&CORAL, 2),
        (&MINT, 3),
        (&CREAM, 3),
        (&MINT, 2),
    ];
    each(|x, y, _, v| {
        let (left, right) = (x - 5, 47 - x);
        if v.abs() > 0.93 || left < -3 || right < -3 {
            return;
        }
        if left < 0 || right < 0 {
            // Fringes at both ends.
            if y % 2 == 0 {
                c.set(x, y, CREAM[if (x + y / 2) % 3 == 0 { 2 } else { 4 }]);
            }
            return;
        }
        let zigzag = ((x + 1) % 6 - 3).abs();
        let band = y - 5;
        let (tones, tone) = BANDS[(band / 3).clamp(0, 8) as usize];
        let teeth = (9..18).contains(&band) && (band - 12 == zigzag || band - 13 == zigzag);
        let weave = (x + y) % 2 == 0 && band % 3 == 2;
        c.set(x, y, if teeth { CORAL[1] } else { tones[tone - weave as usize] });
    });
}

fn fish(c: &mut Canvas) {
    each(|x, y, u, v| {
        // It looks to the left; the tail is its fringe.
        let body = ((u + 0.24) / 0.74).powi(2) + (v / 0.86).powi(2);
        let tail = u > 0.36 && v.abs() < (u - 0.36) * 1.5 + 0.12 && u < 0.98 - (1.0 - v.abs()) * 0.2;
        let fin = (u + 0.1).abs() < 0.3 && v.abs() > 0.7 && v.abs() < 0.99 - (u + 0.02).abs() * 0.5;
        if body > 1.0 {
            if tail || fin {
                let ray = (y * 2 + x) % 4 == 0;
                c.set(x, y, CORAL[if ray { 2 } else { 3 }]);
            }
            return;
        }
        let head = u < -0.52 + v * v * 0.16;
        let scale = {
            let row = (y + 40) / 4;
            let (sx, sy) = ((x + row % 2 * 3) % 6 - 3, (y + 40) % 4);
            sy == 3 - (sx.abs() > 1) as i32 - (sx.abs() > 2) as i32
        };
        let color = if body > 0.84 {
            ICE[4]
        } else if head {
            CREAM[3 + (v < 0.0) as usize]
        } else if scale {
            ICE[1]
        } else {
            [ICE[2], MINT[3], ICE[3]][((x + y) / 9 % 3) as usize]
        };
        c.set(x, y, color);
    });
    // A button for an eye, and a stitched smile.
    paint(c, (8, 11), &NIGHT, &[], &[".00.", "0040", "0000", ".00."]);
    paint(c, (5, 20), &CORAL, &[], &["2...", ".2.2", "..2."]);
    c.rect(12, 18, 3, 2, CORAL[3]);
}

fn moon(c: &mut Canvas) {
    each(|x, y, u, v| {
        let d = (u * u + v * v).sqrt();
        if d > 1.0 {
            return;
        }
        let fringe = ((v.atan2(u) / PI + 1.0) * 30.0) as i32 % 2 == 0;
        if d > 0.9 {
            if d < 0.95 || fringe {
                c.set(x, y, CREAM[if fringe { 4 } else { 2 }]);
            }
            return;
        }
        let crescent = {
            let near = |mx: f32, r: f32| ((u - mx) * 1.7).powi(2) + (v * 1.0).powi(2) < r * r;
            near(-0.12, 0.66) && !near(0.14, 0.58)
        };
        let color = if crescent {
            GOLD[if u + v < -0.5 { 4 } else { 3 }]
        } else if (0.80..0.85).contains(&d) {
            GOLD[2]
        } else if (x + y * 3) % 11 == 0 && y % 2 == 0 {
            NIGHT[2]
        } else {
            NIGHT[if v > 0.35 { 0 } else { 1 }]
        };
        c.set(x, y, color);
    });
    for (x, y) in [(33, 11), (38, 18), (31, 22), (12, 17)] {
        paint(c, (x - 1, y - 1), &GOLD, &[], &[".4.", "434", ".4."]);
    }
    for (x, y) in [(27, 16), (36, 24), (17, 8), (41, 13)] {
        c.set(x, y, 0xEFE9FF);
    }
}

fn paw(c: &mut Canvas) {
    /// The pads, seen from above: middle and half size.
    const PADS: [(f32, f32, f32, f32); 5] = [
        (0.0, 0.42, 0.48, 0.46),
        (-0.72, -0.08, 0.22, 0.32),
        (-0.28, -0.6, 0.22, 0.34),
        (0.28, -0.6, 0.22, 0.34),
        (0.72, -0.08, 0.22, 0.32),
    ];
    each(|x, y, u, v| {
        let near = |grow: f32| {
            PADS.iter().any(|p| ((u - p.0) / (p.2 + grow)).powi(2) + ((v - p.1) / (p.3 + grow * 1.5)).powi(2) <= 1.0)
        };
        let tuft = hash(x / 2, y / 2, 630) % 3;
        if near(0.0) {
            c.set(x, y, CORAL[if tuft == 0 { 2 } else { 3 }]);
        } else if near(0.03) {
            c.set(x, y, CORAL[1]);
        } else if near(0.17 + tuft as f32 * 0.018) {
            // Long wool around the pads.
            c.set(x, y, CREAM[if tuft == 0 { 2 } else { 3 + (v < 0.0 || tuft == 1) as usize }]);
        }
    });
    // Light on the pads.
    for (dx, dy) in [(-8, 3), (-18, -4), (-8, -11), (5, -11), (15, -4)] {
        c.rect(26 + dx, 17 + dy, 3, 1, CORAL[4]);
    }
}

fn sunflower(c: &mut Canvas) {
    each(|x, y, u, v| {
        let (d, angle) = ((u * u + v * v).sqrt(), v.atan2(u));
        let petal = |turn: f32, long: f32| {
            let p = ((angle + turn) * 7.0 / PI).rem_euclid(1.0) - 0.5;
            let wide = ((long - d) / 0.42).clamp(0.0, 1.0).sqrt() * 0.5;
            (d < long && p.abs() < wide).then_some(p.abs())
        };
        let color = if d < 0.42 {
            // Seeds in their spirals.
            let seed = ((angle * 5.0 / PI + d * 9.0).rem_euclid(1.0) < 0.5) ^ ((d * 16.0) as i32 % 2 == 0);
            HONEY[if d > 0.36 { 1 } else { seed as usize }]
        } else if let Some(p) = petal(0.0, 1.0) {
            GOLD[if p < 0.1 && d < 0.8 {
                2
            } else if v < 0.1 || d > 0.85 {
                4
            } else {
                3
            }]
        } else if petal(PI / 14.0, 0.94).is_some() {
            GOLD[if d < 0.62 { 1 } else { 2 }]
        } else {
            return;
        };
        c.set(x, y, color);
    });
    // Somebody small sits on it.
    paint(c, (29, 13), &CORAL, &[('b', 0x3B2147)], &["b22.", "2b22", "222b"]);
}
