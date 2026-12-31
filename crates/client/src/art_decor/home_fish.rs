//! Where fish are shown: in tanks, where they swim, and on boards.

use super::home::{CREAM, GOLD, HONEY, Pen, ROSEWOOD, paint, paint_apart, planks, slab};
use crate::art_props::{CORAL, ICE, LILAC, MINT, SLATE, Sprite, pick, sprite, tube};
use crate::canvas::{Canvas, LIT, mix};
use pup_shared::map::hash;
use std::f32::consts::PI;

/// Water in the light, from the surface down.
const WATER: [u32; 5] = [0xC8F6EE, 0x92E2E2, 0x66C6DC, 0x4AA2CC, 0x3F7FB8];

fn water_at(t: f32, x: i32, y: i32) -> u32 {
    let level = t * 4.0 + ((x + y) & 1) as f32 * 0.4;
    WATER[(level as usize).min(4)]
}

// --- tanks --------------------------------------------------------------------------

pub fn tank(look: usize) -> Sprite {
    match look {
        0 => bowl(),
        1 => long_tank(),
        _ => column(),
    }
}

/// The water of a tank, measured from the foot: its middle, half its width at
/// a height, its lowest and highest row.
struct Water {
    half: fn(i32) -> i32,
    rows: (i32, i32),
}

const WATERS: [Water; 3] = [
    Water { half: |up| ((1.0 - ((up as f32 - 32.0) / 15.4).powi(2)).max(0.0).sqrt() * 17.0) as i32, rows: (18, 41) },
    Water { half: |_| 31, rows: (14, 42) },
    Water { half: |_| 14, rows: (13, 66) },
];

fn fill(c: &mut Canvas, look: usize, foot: (i32, i32)) {
    let water = &WATERS[look];
    let (low, high) = water.rows;
    for up in low..=high {
        let half = (water.half)(up);
        for dx in -half..=half {
            let t = (high - up) as f32 / (high - low) as f32;
            let (x, y) = (foot.0 + dx, foot.1 - up);
            // Slanted beams fall in from above.
            let beam = (dx + (high - up) / 2 + 60) % 13 < 3 && t < 0.75;
            let color = water_at(t, x, y);
            c.glow(
                x,
                y,
                if up == high {
                    0xF2FFFB
                } else if beam {
                    mix(color, 0xE6FFF8, 70)
                } else {
                    color
                },
            );
        }
    }
}

/// Weed from the bottom of a tank. It moves, so it is drawn with the fish.
fn weed(pen: &mut Pen, (right, up): (i32, i32), tall: i32, clock: u32, tones: [u32; 2]) {
    for k in 0..tall {
        let sway = (clock as f32 / 900.0 + right as f32 + k as f32 * 0.35).sin() * k as f32 / tall as f32 * 2.0;
        let x = right + sway.round() as i32;
        pen.glow(x, up + k, tones[(k % 4 == 1) as usize]);
        if k % 4 < 2 {
            pen.glow(x + if k % 8 < 4 { 1 } else { -1 }, up + k, tones[1]);
        }
    }
}

/// A bed of pebbles with something on it.
fn pebbles(c: &mut Canvas, foot: (i32, i32), up: i32, half: i32) {
    for dx in -half..=half {
        let tall = 2 + (hash(dx / 2, 1, 660) % 3) as i32 - (dx.abs() > half - 2) as i32;
        for k in 0..tall {
            let color = [CORAL[3], CREAM[3], LILAC[3], CREAM[4], CORAL[4]][hash(dx / 2, k / 2, 661) as usize % 5];
            c.glow(foot.0 + dx, foot.1 - up - k, if k == 0 { mix(color, 0x6A5BA0, 90) } else { color });
        }
    }
}

fn bowl() -> Sprite {
    let mut c = Canvas::new(48, 60);
    let foot = (23, 54);
    // A stand with three legs and a cloth.
    for x in [-1.0f32, 1.0] {
        tube(&mut c, &ROSEWOOD, 40, |t| {
            (23.0 + x * (8.0 + (t * PI).sin() * 3.0 + t * 2.0), 40.0 + t * 13.0, 1.9 - t * 0.6)
        });
    }
    tube(&mut c, &ROSEWOOD, 40, |t| (23.0, 40.0 + t * 14.0, 1.9 - t * 0.6));
    c.ellipse(23.0, 41.0, 15.0, 4.2, ROSEWOOD[0]);
    c.ellipse(23.0, 39.6, 15.0, 4.0, ROSEWOOD[2]);
    c.ellipse(23.0, 38.8, 14.0, 3.4, ROSEWOOD[4]);
    for up in 16..50 {
        let half = ((1.0 - ((up as f32 - 32.0) / 16.8).powi(2)).max(0.0).sqrt() * 18.6) as i32;
        let half = if up > 45 { 12 + (up - 45) / 2 } else { half };
        for dx in -half..=half {
            c.glow(foot.0 + dx, foot.1 - up, if up > 45 { 0xE6FBFF } else { 0xD2F0FA });
        }
    }
    for x in 12..35 {
        c.glow(x, 6, 0x9CC8E6);
        c.glow(x, 7, 0xB6DCEE);
    }
    fill(&mut c, 0, foot);
    pebbles(&mut c, foot, 18, 7);
    let mut it = sprite(c, foot, 0.0, 14);
    decorate(&mut it, 0);
    it
}

fn long_tank() -> Sprite {
    let mut c = Canvas::new(76, 66);
    let foot = (37, 60);
    // A chest with doors carries it.
    planks(&mut c, (5, 47), (65, 11), &HONEY, 2, 13);
    slab(&mut c, (4, 45), (67, 3), &HONEY, 3);
    c.rect(5, 48, 65, 1, HONEY[0]);
    for x in [6, 65] {
        c.rect(x, 58, 4, 3, HONEY[1]);
    }
    for x in [21, 52] {
        paint(&mut c, (x - 3, 51), &GOLD, &[], &[".33..3", "343333", ".22..2"]);
    }
    c.rect(4, 15, 67, 30, 0xD2F0FA);
    fill(&mut c, 1, foot);
    pebbles(&mut c, foot, 14, 31);
    // The lid with a lamp in it.
    slab(&mut c, (3, 11), (69, 4), &HONEY, 2);
    c.rect(10, 15, 55, 1, 0xFFF6D0);
    // A castle for one.
    let mut castle = Canvas::new(16, 20);
    paint(
        &mut castle,
        (1, 1),
        &CORAL,
        &[('d', 0x5A2C5C), ('g', GOLD[3])],
        &[
            "....g........",
            "....gg.......",
            "....1........",
            "..3.4.3......",
            "..33333......",
            "..43332......",
            "..43d32......",
            "..43d323.3.3.",
            "..433324343432",
            "..43332433332",
            ".343332433332",
            ".433332433d32",
            ".4333d2433d32",
            "44333d2433332",
        ],
    );
    castle.outline();
    c.draw(&castle, 53, 28, false);
    for y in 27..46 {
        for x in 52..69 {
            if c.get(x, y) >> 24 == 0xFF && c.get(x, y) != 0 && y < 45 {
                let p = c.get(x, y);
                c.glow(x, y, p);
            }
        }
    }
    let mut it = sprite(c, foot, 0.0, 34);
    decorate(&mut it, 1);
    it
}

fn column() -> Sprite {
    let mut c = Canvas::new(42, 86);
    let foot = (20, 80);
    for (y, half, tone) in [(68, 15.9, 2), (72, 16.9, 1), (76, 17.9, 2)] {
        c.ellipse(20.0, y as f32, half, 3.9, SLATE[tone]);
        c.ellipse(20.0, y as f32 - 1.0, half - 0.6, 3.4, SLATE[tone + 1]);
        c.rect(24 - half as i32, y + 1, 5, 1, SLATE[4]);
    }
    for up in 11..70 {
        let half = 16 - (up > 67) as i32;
        c.rect(20 - half, foot.1 - up, half * 2 + 1, 1, 0xD2F0FA);
    }
    fill(&mut c, 2, foot);
    pebbles(&mut c, foot, 13, 14);
    // A lid like the bell of a jelly.
    for y in 4..14 {
        for x in 2..39 {
            let (dx, dy) = ((x as f32 - 20.0) / 17.5, (y as f32 - 13.0) / 10.0);
            if dx * dx + dy * dy <= 1.0 {
                c.set(
                    x,
                    y,
                    if y > 11 {
                        LILAC[if x % 4 < 2 { 1 } else { 4 }]
                    } else {
                        pick(&LILAC, 3.4 - dx * 1.3 + dy * -1.0 - 0.6)
                    },
                );
            }
        }
    }
    let mut it = sprite(c, foot, 0.0, 17);
    decorate(&mut it, 2);
    it
}

/// Weed and light on the glass, for the still picture. This weed keeps to the
/// back of the tank, because other weed moves in front of it.
fn decorate(it: &mut Sprite, look: usize) {
    let foot = it.foot;
    let pen = &mut Pen::still(&mut it.art, foot);
    for &(place, tall, tones) in WEEDS[look] {
        weed(pen, place, tall, 5_000, tones.map(|tone| mix(tone, WATER[3], 130)));
    }
    shine(pen, look);
}

const GREEN: [u32; 2] = [0x3E9C84, 0x7ACC96];
const RED: [u32; 2] = [0xC4587E, 0xF08CA0];

/// What grows in the tanks: its place, its height and its colours.
type Weed = ((i32, i32), i32, [u32; 2]);
const WEEDS: [&[Weed]; 3] = [
    &[((-9, 20), 13, GREEN), ((9, 20), 7, RED)],
    &[((-27, 17), 20, GREEN), ((-22, 17), 13, RED), ((9, 17), 10, GREEN)],
    &[((-10, 16), 26, GREEN), ((9, 16), 17, RED)],
];

pub fn draw_tank_life(pen: &mut Pen, look: usize, clock: u32, fish: Option<&Canvas>) {
    for &(place, tall, tones) in WEEDS[look] {
        weed(pen, place, tall, clock, tones);
    }
    if let Some(fish) = fish {
        let (at, reach, step) = [((0, 30), (3.0, 2.0), 2), ((-1, 29), (5.0, 1.4), 1), ((0, 40), (1.6, 17.0), 2)][look];
        swim(pen, fish, at, reach, step, clock, &WATERS[look]);
    }
    let (low, high) = WATERS[look].rows;
    for n in 0..if look == 2 { 7 } else { 4 } {
        let life = (high - low) * (70 + n * 9);
        let now = clock as i32 + n * 977;
        let t = now % life;
        let from = [8, 12, 0][look] + (hash(n, now / life, 662) % 5) as i32 - 2;
        let up = low + 4 + t * (high - low - 5) / life;
        let x = from + ((t as f32 / 260.0).sin() * 1.3) as i32;
        pen.glow(x, up, 0xF4FFFF);
        if n % 2 == 0 {
            pen.glow(x + 1, up, 0xC8F4F6);
            pen.glow(x, up - 1, 0xC8F4F6);
        }
    }
    shine(pen, look);
}

/// The glass shines over everything behind it.
fn shine(pen: &mut Pen, look: usize) {
    let (low, high) = WATERS[look].rows;
    let edge = |up: i32| (WATERS[look].half)(up);
    for k in 0..(high - low) * 2 / 5 {
        let up = high - 4 - k;
        let x = 3 - edge(up) + [2, 1, 0][look];
        pen.glow(x, up, 0xF4FFFF);
        if k > 1 && k < (high - low) / 4 {
            pen.glow(x + 2, up, 0xD8F8FA);
        }
    }
}

/// A pixel of the fish made `step` times smaller, 0 where it is mostly empty.
fn shrunk(fish: &Canvas, x: i32, y: i32, step: i32) -> u32 {
    if step == 1 {
        return fish.get(x, y);
    }
    let block = || (0..step * step).map(|n| fish.get(x * step + n % step, y * step + n / step)).filter(|p| *p >= LIT);
    let count = block().count() as i32;
    if count * 2 < step * step {
        return 0;
    }
    // The darkest pixel of a block says most: eyes and outlines stay.
    let light = |p: u32| (p >> 16 & 255) + (p >> 8 & 255) * 2 + (p & 255);
    let dark = block().min_by_key(|p| light(*p)).unwrap_or(0);
    let bright = block().max_by_key(|p| light(*p)).unwrap_or(0);
    LIT | mix(bright, dark, if light(bright) > light(dark) * 3 { 176 } else { 110 })
}

/// Swims to and fro around a place, and turns at the ends.
fn swim(pen: &mut Pen, fish: &Canvas, at: (i32, i32), reach: (f32, f32), step: i32, clock: u32, water: &Water) {
    let t = clock as f32 / 1000.0;
    let pace = if reach.1 > 8.0 { 0.42 } else { 0.55 };
    let speed = (t * pace).cos();
    let (dx, dy) = ((t * pace).sin() * reach.0, (t * if reach.1 > 8.0 { 0.23 } else { 0.9 }).sin() * reach.1);
    // Fish are drawn looking to the left. They turn quickly, and are narrow
    // while they do.
    let wide = (speed.abs() * 8.0).clamp(0.5, 1.0) * if speed > 0.0 { -1.0 } else { 1.0 };
    let (w, h) = (fish.w / step, fish.h / step);
    let half = (w as f32 * wide.abs() / 2.0) as i32;
    for px in -half..=half {
        let col = (px as f32 / wide + w as f32 / 2.0) as i32;
        let tail = col as f32 / w as f32;
        let wag = ((t * 6.0 - tail * 4.0).sin() * tail * tail * 1.7 / step as f32).round() as i32;
        let x = at.0 + dx.round() as i32 + px;
        for row in 0..h {
            let up = at.1 + dy.round() as i32 + h / 2 - row + wag;
            let wet = up >= water.rows.0 && up < water.rows.1 && x.abs() < (water.half)(up);
            if wet {
                pen.copy(x, up, shrunk(fish, col, row, step));
            }
        }
    }
}

// --- boards -------------------------------------------------------------------------

pub fn trophy(look: usize) -> Sprite {
    if look == 0 { shield() } else { easel() }
}

/// The middle of the fish above the foot.
const BOARD: [(i32, i32); 2] = [(0, 32), (0, 34)];

fn shield() -> Sprite {
    let mut c = Canvas::new(68, 64);
    let foot = (33, 58);
    tube(&mut c, &ROSEWOOD, 60, |t| (33.0, 57.0 - t * 16.0, 2.4 - (t * PI).sin() * 0.6));
    c.ellipse(33.0, 57.0, 9.9, 2.9, ROSEWOOD[1]);
    c.ellipse(33.0, 56.0, 9.6, 2.6, ROSEWOOD[3]);
    // An oval cut across a tree: bark, then the wood with its rings.
    let (cx, cy) = (33.0, 26.0);
    for y in 3..52 {
        for x in 2..66 {
            let (dx, dy) = ((x as f32 - cx) / 30.0, (y as f32 - cy) / 19.5);
            let d = (dx * dx + dy * dy).sqrt() + ((dy.atan2(dx) * 5.0).sin() + (dy.atan2(dx) * 3.0).cos()) * 0.012;
            if d > 1.0 {
                continue;
            }
            let ring = (d * 7.0).fract() < 0.16;
            let color = match d {
                d if d > 0.93 => pick(&ROSEWOOD, 1.6 - dx - dy),
                d if d > 0.87 => pick(&HONEY, 3.6 - (dx + dy) * -0.9),
                _ => {
                    HONEY[if ring {
                        2
                    } else if dx + dy < -0.5 {
                        4
                    } else {
                        3
                    }]
                }
            };
            c.set(x, y, color);
        }
    }
    paint(
        &mut c,
        (24, 43),
        &GOLD,
        &[],
        &["4444444444444444443", "4331133113311331132", "4311331133113311332", "3222222222222222221"],
    );
    // Leaves grew out of it again.
    paint(
        &mut c,
        (6, 4),
        &MINT,
        &[],
        &[
            "..33.....",
            ".3443.33.",
            ".34323443",
            "..322332.",
            "...2222..",
            "....2....",
            "....21...",
            ".....2...",
            ".....21..",
            "......2..",
            "......2..",
        ],
    );
    sprite(c, foot, 0.0, 12)
}

fn easel() -> Sprite {
    let mut c = Canvas::new(70, 72);
    let foot = (34, 66);
    tube(&mut c, &HONEY, 90, |t| (34.0, 62.0 - t * 58.0, 1.4));
    for side in [-1.0f32, 1.0] {
        tube(&mut c, &HONEY, 90, |t| (34.0 + side * (18.0 - t * 16.0), 65.0 - t * 58.0, 1.6));
    }
    // The canvas shows the lake in the evening.
    let (left, top, w, h) = (5, 13, 58, 38);
    slab(&mut c, (left, top), (w, h), &GOLD, 2);
    c.rect(left + 2, top + 2, w - 4, h - 4, GOLD[1]);
    for y in top + 3..top + h - 3 {
        for x in left + 3..left + w - 3 {
            let t = (y - top - 3) as f32 / (h - 6) as f32;
            let stroke = hash(x / 5, y / 2, 663) % 5;
            let color = if t < 0.4 {
                [0xF7A98E, 0xFBC4A0, 0xFFDDB4][(t * 7.0 + (stroke == 0) as i32 as f32 * 0.6) as usize % 3]
            } else {
                let wave = (x as f32 * 0.4 + y as f32 * 1.7).sin() > 0.86;
                if wave {
                    0xBDEBE4
                } else {
                    [0x86D0D6, 0x6CB4D6, 0x6C94CC][((t - 0.4) * 4.6 + (stroke == 0) as i32 as f32 * 0.5) as usize % 3]
                }
            };
            c.set(x, y, color);
        }
    }
    paint(&mut c, (48, 18), &CREAM, &[('m', 0xFFF6D8)], &[".mmm.", "mmmmm", "mmmmm", ".mmm."]);
    slab(&mut c, (3, 51), (62, 3), &HONEY, 3);
    // Brushes, and a paw that got into the paint.
    paint_apart(
        &mut c,
        (47, 44),
        &HONEY,
        &[('c', CORAL[2]), ('d', CORAL[1]), ('l', LILAC[3]), ('m', LILAC[2]), ('s', ICE[4])],
        &["cd....l.", "cc...lm.", "ss..ss..", ".3..3...", ".43.3...", "..34...."],
    );
    paint(&mut c, (9, 41), &CREAM, &[], &[".4.4.4.", "4.....4", "..444..", ".44444.", "..4.4.."]);
    paint(
        &mut c,
        (54, 59),
        &HONEY,
        &[('c', CORAL[2]), ('m', MINT[2]), ('l', LILAC[2]), ('g', GOLD[3])],
        &["..44443..", ".4c44m433", "44444443.", "4g4.4l43.", ".333333.."],
    );
    sprite(c, foot, 0.0, 16)
}

/// Fish on a board keep still, nearly always.
pub fn draw_fish_on_board(pen: &mut Pen, look: usize, clock: u32, fish: Option<&Canvas>) {
    let Some(fish) = fish else { return };
    let (right, up) = BOARD[look];
    let awake = look == 0 && clock % 11_000 < 1_300;
    let mut each = |draw: &mut dyn FnMut(&mut Pen, i32, i32, u32)| {
        for col in 0..fish.w {
            let tail = (col as f32 / fish.w as f32 - 0.5).max(0.0) * 2.0;
            let flap = if awake { ((clock as f32 / 60.0).sin() * tail * 3.0).round() as i32 } else { 0 };
            for row in 0..fish.h {
                let pixel = fish.get(col, row);
                if pixel >= LIT {
                    draw(pen, right + col - fish.w / 2, up + fish.h / 2 - row + flap, pixel);
                }
            }
        }
    };
    // Its shadow falls on the wood first.
    if look == 0 {
        each(&mut |pen, x, y, _| pen.set(x + 1, y - 2, HONEY[1]));
    }
    each(&mut |pen, x, y, pixel| pen.set(x, y, pixel));
}
