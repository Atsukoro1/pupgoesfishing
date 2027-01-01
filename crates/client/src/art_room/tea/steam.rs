//! What the kettle dreams of, and everything else in the room that moves.

use super::wood::{dither, rough};
use super::{HORIZON, MOON};
use crate::canvas::Canvas;
use pup_shared::map::hash;

/// Pictures a second. Nobody is in a hurry here.
const STEP_MS: u32 = 160;
/// How long the steam keeps one shape in mind.
const DREAM_MS: u32 = 7_200;
/// The tip of the spout.
const SPOUT: (f32, f32) = (167.0, 35.0);

const FISH: [&str; 15] = [
    "............#####...........",
    "..........##########........",
    ".........#############......",
    "##.....#################....",
    "####..###################...",
    ".#########################..",
    "..########+#################",
    "..#######+##################",
    "..########+#################",
    ".#########################..",
    "####..###################...",
    "##.....#################....",
    ".........#############......",
    "..........#########.........",
    ".............###............",
];
const PUP: [&str; 18] = [
    "..............#######.......",
    "...........#############....",
    "..........###############...",
    ".........#################..",
    ".........###.#########.###..",
    ".........###.##+###+##.###..",
    ".........###.#########.###..",
    ".........###.####+####.###..",
    "..........#..#########..#...",
    "..............#######.......",
    ".##..........#########......",
    "####........##########......",
    "####.......###########......",
    ".####.....############......",
    "..####################......",
    "....##################......",
    "........####..###..###......",
    "........####..###..###......",
];
const BOAT: [&str; 15] = [
    ".............##.............",
    "............####............",
    "...........######...........",
    "..........########..........",
    ".........##########.........",
    "........############........",
    ".......##############.......",
    "##....################....##",
    "####.##################.####",
    "############################",
    ".##########################.",
    "..########################..",
    "...######################...",
    "....####################....",
    "......################......",
];

pub fn living(ms: u32) -> Vec<(Canvas, i32, i32)> {
    vec![steam(ms), water(ms), coals(ms), cup(ms), jar(ms)]
}

/// It leaves the spout as a thread and ends as something one remembers.
fn steam(ms: u32) -> (Canvas, i32, i32) {
    let now = ms / STEP_MS * STEP_MS;
    let (left, top) = (150, 0);
    let mut c = Canvas::new(110, 44);
    let t = now as f32 / 1000.0;
    // The thread.
    for n in 0..70 {
        let u = n as f32 / 69.0;
        let x = SPOUT.0 + 1.0 + u * 8.0 + (u * 7.0 - t * 2.2).sin() * (0.4 + u * 2.4);
        let y = SPOUT.1 - 2.0 - u * 16.0;
        let r = 1.0 + u * 2.6;
        for dy in -4i32..=4 {
            for dx in -4i32..=4 {
                let d = (dx as f32).hypot(dy as f32) / r;
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if d < 1.0 && dither(px, py + now as i32 / 160) + 0.5 > d * 0.5 + u * 0.42 {
                    c.glow(px - left, py - top, if d < 0.5 { 0xFFF4EC } else { 0xDCC4DE });
                }
            }
        }
    }
    // The dream.
    let (which, age) = (now / DREAM_MS % 3, (now % DREAM_MS) as f32 / DREAM_MS as f32);
    let shape: &[&str] = [&FISH[..], &PUP[..], &BOAT[..]][which as usize];
    let there = (age * 5.0).min((1.0 - age) * 3.0).clamp(0.0, 1.0);
    let (ox, oy) = (176.0 + age * 26.0, 16.0 - age * 7.0 + (t * 1.1).sin());
    for (v, row) in shape.iter().enumerate() {
        for (u, dot) in row.chars().enumerate().filter(|(_, d)| *d != '.') {
            let wave = ((v as f32 * 0.7 + t * 2.0).sin() * (1.2 - there * 0.6)).round();
            let (x, y) = (ox as i32 + u as i32 + wave as i32, oy as i32 + v as i32);
            let puff = rough(u as f32 / 3.0 - t * 0.8, v as f32 / 3.0, 971);
            let solid = |du: i32, dv: i32| {
                shape.get((v as i32 + dv) as usize).and_then(|r| r.as_bytes().get((u as i32 + du) as usize)).is_some_and(|b| *b != b'.')
            };
            let edge = !solid(-1, 0) || !solid(1, 0) || !solid(0, -1) || !solid(0, 1);
            let thick = there * 1.25 + puff * 0.5 - if edge { 0.35 } else { 0.0 };
            if dot == '+' && there > 0.6 || dither(x, y) + 0.5 > thick {
                continue;
            }
            let bright = !solid(0, -2) || !solid(-2, 0) || puff > 0.2;
            c.glow(x - left, y - top, if bright { 0xFFF4EC } else if puff < -0.15 { 0xC9AED4 } else { 0xE6D0E2 });
        }
    }
    (c, left, 44)
}

/// The moon breaks on the waves.
fn water(ms: u32) -> (Canvas, i32, i32) {
    let turn = ms as i32 / 420;
    let (left, top) = (MOON.0 - 36, HORIZON);
    let mut c = Canvas::new(72, 34);
    for n in 0..9 {
        let life = (turn + n) / 3;
        let y = 2 + (hash(n, life, 972) % 30) as i32;
        let wide = 6 + y / 2;
        let x = 36 + (hash(n, life, 973) % (wide as u32 * 2)) as i32 - wide;
        // Not where the branch and the railing are; they are in front of it.
        if (y + top) < 86 && (y + top) > 72 - (x + left - 284) / 5 {
            for dx in 0..3 + (hash(n, life, 974) % 4) as i32 {
                c.glow(x + dx, y, if (turn + n) % 3 == 1 { 0xFFFBEA } else { 0xF9DFC0 });
            }
        }
    }
    (c, left, top + 34)
}

fn coals(ms: u32) -> (Canvas, i32, i32) {
    let turn = ms as i32 / 320;
    let mut c = Canvas::new(31, 3);
    for x in 0..31 {
        let hot = hash(x / 2, turn / 2 + hash(x / 2, 0, 975) as i32 % 3, 976) % 5;
        if hot != 1 {
            c.glow(x, hot as i32 % 2, [0xE8553C, 0xFF8A3C, 0xFFC052, 0xFFE79A, 0xFF6E3C][hot as usize]);
        }
    }
    (c, 139 - 15, 72)
}

/// The cup that was just filled.
fn cup(ms: u32) -> (Canvas, i32, i32) {
    let now = ms / STEP_MS;
    let mut c = Canvas::new(16, 38);
    for n in 0..26 {
        let u = n as f32 / 26.0;
        let x = 8.0 + (u * 6.0 - now as f32 * 0.35).sin() * (0.5 + u * 2.0);
        let y = 26 - n;
        for dx in 0..2 {
            if dither(x as i32 + dx, y + now as i32) + 0.5 > u * 0.9 + dx as f32 * 0.25 {
                c.glow(x as i32 + dx, y, if u < 0.4 { 0xFFF4EC } else { 0xDCC4DE });
            }
        }
    }
    // Above the half of the table that is behind it, see `table::front`.
    (c, super::TABLE.0 - 48, 150)
}

/// Fireflies that like the company.
fn jar(ms: u32) -> (Canvas, i32, i32) {
    let mut c = Canvas::new(60, 40);
    let t = ms as f32 / 1000.0;
    for n in 0..4 {
        let n = n as f32;
        if (t * 1.7 + n * 2.1).sin() > -0.2 {
            let (x, y) = (30.0 + (t * 0.5 + n * 1.9).sin() * 24.0, 20.0 + (t * 0.37 + n * 2.7).cos() * 15.0);
            c.glow(x as i32, y as i32, 0xFFF3A8);
            c.glow(x as i32 + 1, y as i32, 0xE8B850);
        }
    }
    (c, 196, 186)
}
