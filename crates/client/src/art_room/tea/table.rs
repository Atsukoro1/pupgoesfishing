//! The one table: a round board on a quilt of patches, with warm coals below.

use super::wood::{BOARD, DARK, dither, part, places, rough};
use super::{DECK, TABLE};
use super::things::{CREAM, FOX, OCHRE, PLUM, ROSE, TEAL};
use crate::art_props::{Tones, pick};
use crate::canvas::{Canvas, mix};
use pup_shared::map::hash;
use std::f32::consts::TAU;

pub const W: i32 = 164;
pub const H: i32 = 78;
/// Where the middle of the board is on the picture.
const MID: (f32, f32) = (82.0, 39.0);
/// The board, the edge of the table, and the hem on the floor.
const TOP: (f32, f32) = (49.0, 14.0);
const EDGE: (f32, f32) = (64.0, 20.0);
const HEM: (f32, f32) = (77.0, 22.0);
const LOW: f32 = 15.0;

const CLOTH: [&Tones; 6] = [&FOX, &OCHRE, &CREAM, &TEAL, &PLUM, &ROSE];
const PATCHES: i32 = 16;

/// The colour of the quilt at an angle, `out` from the board (0.0) over the
/// edge of the table (1.0) to the hem (2.0).
fn quilt(a: f32, out: f32, x: i32, y: i32) -> u32 {
    let turn = a / TAU * PATCHES as f32;
    let ring = if out < 1.28 { 0 } else { 1 };
    let n = (turn + ring as f32 * 0.45).floor() as i32;
    let across = (turn + ring as f32 * 0.45).rem_euclid(1.0);
    let kind = hash(n.rem_euclid(PATCHES), ring, 951) as usize;
    let cloth = CLOTH[(n.rem_euclid(PATCHES) as usize * 5 + ring as usize * 2 + kind % 2) % CLOTH.len()];
    // Folds run down from the edge and get deeper on the way.
    let fold = (a * 15.0 + rough(a * 3.0, 0.0, 952) * 5.0).sin();
    let deep = ((out - 0.9) * 1.3).clamp(0.0, 1.0);
    let mut level = if out < 1.0 { 3.0 } else { 2.55 - (out - 1.0) * 0.9 } + fold * deep * 1.2 - a.cos() * 0.5;
    if out > 0.9 && out < 1.1 {
        level += 0.7;
    }
    let inner = if ring == 0 { out / 1.28 } else { (out - 1.28) / 0.72 };
    let seam = across < 0.045 || inner < 0.07 && ring == 1;
    let (u, v) = ((across * 11.0) as i32, (inner * 9.0) as i32);
    let figure = match kind / 2 % 6 {
        0 => (u + v) % 4 == 0,
        1 => u % 3 == 1 && v % 3 == 1,
        2 => v % 3 == 0,
        3 => (u / 2 + v / 2) % 2 == 0,
        4 => u % 3 == 0,
        _ => false,
    };
    if seam {
        level -= 0.9;
    } else if figure {
        level += if kind % 3 == 0 { -0.9 } else { 1.0 };
    }
    pick(cloth, level + dither(x, y) * 0.45)
}

fn on_ring(a: f32, (rx, ry): (f32, f32), down: f32) -> (f32, f32) {
    (MID.0 + a.cos() * rx, MID.1 + a.sin() * ry + down)
}

fn paint() -> Canvas {
    let mut c = Canvas::new(W, H);
    // Wherever a fold lifts the hem, one sees the light of the coals.
    for (x, y) in places(0, MID.1 as i32 + 10, W, H) {
        let d = ((x as f32 - MID.0) / (HEM.0 + 2.0)).hypot((y as f32 - MID.1 - LOW) / (HEM.1 + 3.0));
        if d < 1.0 {
            c.glow(x, y, if d < 0.965 { 0xFFC862 } else { 0xF08A42 });
        }
    }
    part(&mut c, |c| {
        for step in 0..=90 {
            let out = 2.0 - step as f32 / 45.0;
            for n in 0..1500 {
                let a = n as f32 / 1500.0 * TAU;
                let p = if out > 1.0 {
                    // The cloth stands away from the table where it folds.
                    let t = out - 1.0;
                    let fold = (a * 15.0 + rough(a * 3.0, 0.0, 952) * 5.0).sin() * 2.1 * t;
                    let wide = t.powf(1.5);
                    let at = |e: f32, h: f32| e + (h - e) * wide + fold;
                    on_ring(a, (at(EDGE.0, HEM.0), at(EDGE.1, HEM.1)), LOW * t)
                } else {
                    let at = |i: f32, e: f32| i + (e - i) * out;
                    on_ring(a, (at(TOP.0 - 3.0, EDGE.0), at(TOP.1 - 2.0, EDGE.1)), 0.0)
                };
                let (x, y) = (p.0.round() as i32, p.1.round() as i32);
                c.set(x, y, quilt(a, out, x, y));
            }
        }
    });
    board(&mut c);
    c
}

/// The round board that keeps the quilt in its place, thick and much used.
fn board(c: &mut Canvas) {
    for (x, y) in places(0, MID.1 as i32 - 20, W, 44) {
        let (dx, dy) = ((x as f32 - MID.0) / (TOP.0 + 2.0), (y as f32 - MID.1 - 4.0) / (TOP.1 + 1.0));
        if dx * dx + dy * dy < 1.0 && dy > 0.0 {
            c.blend(x, y, DARK, 110);
        }
    }
    part(c, |c| {
        for thick in (0..4).rev() {
            for (x, y) in places(0, MID.1 as i32 - 20, W, 44) {
                let (dx, dy) = ((x as f32 - MID.0) / TOP.0, (y as f32 - MID.1 - thick as f32) / TOP.1);
                let d = dx * dx + dy * dy;
                if d > 1.0 {
                    continue;
                }
                let level = if thick > 0 {
                    2.3 - thick as f32 * 0.35 - dx
                } else if d > 0.9 {
                    3.6 - dx * 0.5
                } else {
                    // Rings of a big old tree; the light of the kettle comes from the left.
                    let ring = ((dx * 1.06 + 0.13).hypot(dy * 1.06 - 0.1) * 11.0 + rough(dx * 3.0, dy * 3.0, 953) * 1.4).fract();
                    3.05 - (dx + 0.25).abs() * 0.7 - (ring < 0.2) as i32 as f32 * 0.55 + rough(dx * 9.0, dy * 9.0, 954) * 0.5
                };
                c.set(x, y, pick(&BOARD, level + dither(x, y) * 0.4));
            }
        }
    });
}

/// The warm light of the coals, where the hem does not reach the floor.
pub fn glow(c: &mut Canvas) {
    let (cx, cy) = (TABLE.0 as f32, TABLE.1 as f32 + LOW);
    for (x, y) in places(TABLE.0 - 130, DECK, 260, 104) {
        let d = ((x as f32 - cx) / 128.0).hypot((y as f32 - cy) / 50.0);
        let t = ((1.0 - d) * 1.9).clamp(0.0, 1.0);
        let t = ((t * 4.0 + dither(x, y)).round() / 4.0).clamp(0.0, 1.0);
        let near = 1.0 - ((x as f32 - cx) / 92.0).hypot((y as f32 - cy - 10.0) / 31.0);
        if near + dither(x, y) * 0.16 > 0.12 && c.get(x, y) != 0 {
            c.blend(x, y, 0xFFC27A, if near > 0.34 { 66 } else { 38 });
        }
        if t > 0.0 && c.get(x, y) != 0 {
            let p = c.get(x, y) & 0xFF_FFFF;
            c.set(x, y, mix(p, 0xFF9A4A, (t * 84.0) as i32));
        }
    }
}

/// Two halves, so that nothing of it is ever seen through.
pub fn front() -> Vec<(Canvas, i32, i32)> {
    let mut whole = paint();
    super::things::on_table(&mut whole, (MID.0 as i32, MID.1 as i32));
    let cut = |top: i32, h: i32| {
        let mut c = Canvas::new(W, h);
        for (x, y) in places(0, 0, W, h) {
            let p = whole.get(x, y + top);
            c.px[(y * W + x) as usize] = p;
        }
        c
    };
    let (left, top) = (TABLE.0 - MID.0 as i32, TABLE.1 - MID.1 as i32);
    vec![(cut(0, 40), left, top + 40), (cut(40, H - 40), left, top + H)]
}
