//! What moves while nobody does anything: the light that the water throws on
//! the hull, small waves, smoke, the fire. And once in a while something very
//! big swims by below the planks.

use super::hull::{self, At, FIRE, HIGH, LAMP, MID, WIDE, at};
use super::things::{MUG, embers, flame};
use super::water::{EDGE, THICK, wet};
use crate::canvas::{Canvas, LIT, bayer};
use pup_shared::map::hash;
use pup_shared::room::{px, rods::ROOM};
use std::f32::consts::TAU;
use std::sync::OnceLock;

type Picture = (Canvas, i32, i32);
/// Pictures of everything that goes round and round, and how long one stays.
const FRAMES: usize = 8;
const STEP_MS: u32 = 190;
/// How often the big one comes, and how long it takes to swim by.
const COMES_MS: u32 = 52_000;
const SWIMS_MS: u32 = 11_000;

pub fn living(back: &Canvas, ms: u32) -> Vec<Picture> {
    static TURNS: OnceLock<Vec<[Picture; 5]>> = OnceLock::new();
    let turns = TURNS.get_or_init(|| {
        let mut bare = Canvas::new(WIDE, HIGH);
        hull::paint(&mut bare);
        (0..FRAMES).map(|n| [glimmer(back, &bare, n), steam(back, n), smoke(back, n), fire(n), light(n)]).collect()
    });
    let mut all = turns[(ms / STEP_MS) as usize % FRAMES].to_vec();
    all.extend(big_one(back, ms));
    all
}

/// A piece of the room in which some pixels have another colour mixed in. It
/// lies behind everybody, so its `y` is 0, and it starts at the top.
fn over(back: &Canvas, (x, y, w, h): (i32, i32, i32, i32), tint: impl Fn(i32, i32) -> Option<(u32, i32)>) -> Picture {
    let mut c = Canvas::new(w, y + h);
    for py in y.max(0)..y + h {
        for px in 0..w {
            let there = back.get(x + px, py);
            if there >= LIT && let Some((color, t)) = tint(x + px, py) {
                // In steps, as everything else here is painted.
                let t = (t + bayer(x + px, py) * 5 / 2) / 38 * 38;
                if t > 0 {
                    c.px[(py * w + px) as usize] = there;
                    c.blend(px, py, color, t);
                }
            }
        }
    }
    (c, x, 0)
}

fn glimmer(back: &Canvas, bare: &Canvas, n: usize) -> Picture {
    let p = n as f32 / FRAMES as f32 * TAU;
    let feet = (px(ROOM.trader).0, EDGE + THICK + 2);
    over(back, (12, 62, 200, 183), |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let warm = 1.0 - ((fx - LAMP.0 as f32).hypot(fy - 130.0) / 74.0).min(1.0);
        if wet(x, y) {
            // Rings around his feet, or where they were a moment ago.
            let far = (fx - feet.0 as f32).hypot((fy - feet.1 as f32) * 2.3);
            for k in 0..2 {
                let out = (n as f32 / FRAMES as f32 + k as f32) * 17.0 + 10.0;
                if (far - out).abs() < 0.9 && hash(x / 4, k, 81) % 4 > 0 {
                    return Some((0xB8D8C8, (118.0 - out * 2.2) as i32));
                }
            }
            let dash = (x + (hash(y, 1, 82) % 9) as i32) / 9;
            let h = hash(dash, y, 83);
            let on = (h / 64) as usize % FRAMES;
            if h % 13 == 0 && (on + n) % FRAMES < 3 {
                let strong = if (on + n) % FRAMES == 1 { 150 } else { 80 };
                return Some(if warm > 0.35 { (0xF2B868, strong) } else if x < 70 { (0x94A4E6, strong) } else { (0x6BA4A8, strong - 20) });
            }
            return None;
        }
        // Ribbons of light that bend and break.
        let At::Hull(_, up) = at(x, y) else { return None };
        let near = 1.0 - up / 0.5;
        if near <= 0.0 || x > MID || bare.get(x, y) != back.get(x, y) {
            return None;
        }
        let v = (fy * 0.62 + (fx * 0.15 + p).sin() * 1.7 + (fx * 0.06 - p).sin() * 1.3).sin();
        let here = (fx * 0.19 - p + fy * 0.21).sin() + 0.4;
        let t = (v - 0.74) * here.min(1.0) * near.min(0.6) * (1.0 - warm * 0.5) * 380.0;
        (t > 6.0).then_some((if warm > 0.3 { 0xF6C888 } else { 0x8FB4D8 }, t as i32))
    })
}

/// A wisp that rises from a point and bends, `t` of the way up.
fn wisp(x: f32, t: f32, n: usize, wide: f32, (from, seed): (f32, f32)) -> f32 {
    let p = n as f32 / FRAMES as f32 * TAU;
    let mid = from + (t * 5.0 - p + seed).sin() * (1.0 + t * 3.6);
    (1.0 - (x - mid).abs() / (wide * (0.5 + t))).max(0.0) * (t * 6.0).min(1.0) * (1.0 - t)
}

/// He has hardly left his tea.
fn steam(back: &Canvas, n: usize) -> Picture {
    let (x, y) = MUG;
    over(back, (x - 9, y - 24, 18, 24), |px, py| {
        let t = (y - py) as f32 / 24.0;
        let a = wisp(px as f32, t, n, 1.7, (x as f32 - 1.0, 0.0)) + wisp(px as f32, t, n, 1.5, (x as f32 + 2.0, 2.4));
        (a > 0.12).then_some((0xFFF0DC, (a * 120.0) as i32))
    })
}

/// The knee of the pipe has not been tight for years.
fn smoke(back: &Canvas, n: usize) -> Picture {
    over(back, (286, 2, 44, 54), |x, y| {
        let t = (56 - y) as f32 / 54.0;
        let a = wisp(x as f32, t, n, 4.0, (306.0, 0.0)) + wisp(x as f32, t, n, 3.0, (311.0, 2.0));
        (a > 0.1 && at(x, y) != At::Outside).then_some((0x8C8CA4, (a * 96.0) as i32))
    })
}

fn fire(n: usize) -> Picture {
    let mut c = Canvas::new(20, FIRE.1 + 10);
    embers(&mut c, (10, FIRE.1 + 1), n as u32);
    (c, FIRE.0 - 12, 0)
}

fn light(n: usize) -> Picture {
    let mut c = Canvas::new(14, LAMP.1 + 7);
    flame(&mut c, (7, LAMP.1), [0, 1, 0, 2, 1, 0, 1, 2][n]);
    (c, LAMP.0 - 7, 0)
}

/// He says that it got away. It lives under his floor.
fn big_one(back: &Canvas, ms: u32) -> Option<Picture> {
    let t = (ms % COMES_MS) as f32 / SWIMS_MS as f32;
    if t >= 1.0 {
        return None;
    }
    // Out from under the hull on the left, below the stage, and away.
    let way = |t: f32| (4.0 + t * 176.0, 160.0 + t * t * 96.0);
    let ((x, y), (nx, ny)) = (way(t), way(t + 0.01));
    let (ax, ay) = (nx - x, (ny - y) * 1.25);
    let long = ax.hypot(ay);
    let (ax, ay) = (ax / long, ay / long);
    let beat = ms as f32 / 420.0;
    Some(over(back, (x as i32 - 56, y as i32 - 44, 112, 88), |px, py| {
        if !wet(px, py) {
            return None;
        }
        let (dx, dy) = (px as f32 - x, (py as f32 - y) * 1.25);
        let along = (dx * ax + dy * ay) / 50.0;
        let bend = (along * 2.6 + beat).sin() * (0.9 - along).max(0.0) * 3.4;
        let across = (dy * ax - dx * ay - bend).abs();
        let half = if along > -0.62 {
            (1.0 - ((along - 0.19) / 0.81).powi(2)).max(0.0).powf(0.7) * 13.0 + 1.2
        } else {
            1.2 + (-0.62 - along) * 34.0
        };
        let fin = (along - 0.1).abs() < 0.13 && across < 13.0 + 7.0 * (0.23 - along);
        if !(-1.0..=1.0).contains(&along) || across > half && !fin {
            return None;
        }
        // Pale, as everything is that lives so deep. Its back is dark.
        let side = (dy * ax - dx * ay - bend) / half.max(1.0);
        if (along - 0.66).abs() < 0.03 && (side + 0.25).abs() < 0.16 {
            return Some((0xFFE2A0, 220));
        }
        let rim = across > half - 1.3;
        Some(match side {
            _ if rim || fin && across > half => (0x0A1228, 150),
            s if s < -0.35 => (0x24506A, 130),
            s if s < 0.25 => (0x3E7C8C, 120),
            _ => (0x78AEA8, 110),
        })
    }))
}
