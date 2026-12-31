//! What stands along the walls of a room: tables, shelves, clocks and pianos.

use super::home::{
    CREAM, GOLD, HONEY, Pen, ROSEWOOD, candle_flame, lit, paint, paint_apart, planks, puff, round_top, slab, steam,
};
use crate::art_props::{APRICOT, BONE, CORAL, FUR, ICE, LILAC, MINT, PLUM, SLATE, Sprite, Tones, pick, sprite, tube};
use crate::canvas::{Canvas, mix};
use pup_shared::map::hash;
use std::f32::consts::{PI, TAU};

// --- tables -------------------------------------------------------------------------

pub fn table(look: usize) -> Sprite {
    match look {
        0 => round_table(),
        1 => tea_table(),
        _ => desk(),
    }
}

fn round_table() -> Sprite {
    let mut c = Canvas::new(46, 46);
    tube(&mut c, &HONEY, 40, |t| (22.0, 40.0 - t * 18.0, 2.6 + (t * PI * 2.0).sin() * 0.7));
    for (dx, dy) in [(-9.0, 0.0), (9.0, 0.0), (0.0, 1.5)] {
        tube(&mut c, &HONEY, 24, |t| (22.0 + dx * t, 36.0 + dy + t * 4.0, 1.9 - t * 0.7));
    }
    // The cloth: checks that hang in folds over the edge.
    let (cx, cy, rx, ry) = (22.0, 19.0, 19.0, 6.6);
    for x in 3..=41 {
        let dx = (x as f32 - cx) / rx;
        let half = (1.0 - dx * dx).max(0.0).sqrt() * ry;
        let fold = (dx.asin() * 6.0).sin();
        let hem = cy + half + 7.0 + fold * 1.4;
        for y in (cy - half) as i32..=hem as i32 {
            let on_top = y as f32 <= cy + half;
            let (u, v) = if on_top {
                (((dx * 14.0) as i32 + 20) / 3 % 2, ((y as f32 - cy) * 1.6) as i32 + 20)
            } else {
                (((dx.asin() * 13.0) as i32 + 30) / 3 % 2, y)
            };
            let check = u + (v / 3) % 2;
            let shadow = if on_top { 0 } else { 1 + (fold < -0.4) as usize };
            let tones = if check == 0 { &CREAM } else { &CORAL };
            let tone = [4, 3, 2][check as usize] - if check == 2 { shadow.min(1) } else { shadow };
            c.set(x, y, tones[tone]);
        }
        c.set(x, hem as i32, CREAM[3 + (fold > 0.0) as usize]);
        if on_edge(dx) {
            c.set(x, (cy + half) as i32, CREAM[4]);
        }
    }
    // Breakfast: a biscuit that somebody has tried, cocoa, and a flower.
    c.ellipse(15.0, 18.6, 6.4, 2.8, ICE[2]);
    c.ellipse(15.0, 18.0, 6.0, 2.5, ICE[4]);
    paint_apart(&mut c, (11, 14), &FUR, &[], &[".332...", "331332.", "2333132", ".22322."]);
    paint_apart(
        &mut c,
        (26, 13),
        &LILAC,
        &[('o', 0x7A4A44), ('p', 0xA86C58)],
        &[".ooop..", "4oopo33", "43333.2", "4333322", ".2221.."],
    );
    paint(
        &mut c,
        (20, 4),
        &CORAL,
        &[('g', MINT[2]), ('h', MINT[1]), ('v', ICE[3]), ('w', ICE[1]), ('y', GOLD[3])],
        &[".3.4.", "34343", ".3y2.", "..g..", "g.gh.", ".gg..", "..h..", ".vvw.", "vvvww", ".vww."],
    );
    sprite(c, (22, 40), 0.0, 14)
}

/// The front half of an edge that catches light.
fn on_edge(dx: f32) -> bool {
    dx.abs() < 0.9 && dx < 0.4
}

fn tea_table() -> Sprite {
    let mut c = Canvas::new(48, 40);
    for (x, side) in [(9.0, -1.0f32), (37.0, 1.0), (16.0, -0.6), (30.0, 0.6)] {
        let front = (side.abs() < 1.0) as i32 as f32;
        tube(&mut c, &ROSEWOOD, 24, |t| (x + side * (t * PI).sin() * 3.0, 24.0 + front * 2.0 + t * 7.0, 2.2 - t * 0.7));
    }
    round_top(&mut c, (23.0, 20.0), (20.0, 7.4), 3, &ROSEWOOD);
    // A round inlay under the pot.
    for n in 0..40 {
        let a = n as f32 / 40.0 * TAU;
        c.set((23.0 + a.cos() * 16.4) as i32, (20.0 + a.sin() * 5.4) as i32, GOLD[2]);
    }
    // The teapot is a fish, and pours from its mouth.
    paint_apart(
        &mut c,
        (12, 4),
        &MINT,
        &[('e', PLUM[0]), ('g', GOLD[3]), ('w', CREAM[4]), ('r', CORAL[2]), ('k', MINT[0])],
        &[
            "..........gg........",
            ".........3443.......",
            ".......44333322.....",
            ".33...4433333322..33",
            "33323433w333332222.2",
            ".32243333e333r2212.2",
            "..32333333332r3212.2",
            "...2333333333r22133.",
            "....33232323r22211..",
            ".....2222222222k....",
            "......22222111k.....",
        ],
    );
    for (x, y, tones) in [(5, 17, &LILAC), (30, 18, &CORAL)] {
        paint_apart(
            &mut c,
            (x, y),
            tones,
            &[('t', 0x9A5236), ('s', 0xD08A50), ('p', CREAM[4]), ('q', CREAM[2])],
            &["..tttsss...", "..4ttss33..", "..443332.3.", "..44333233.", "ppp133211pp", "qppppppppqq", "..qqqqqqq.."],
        );
    }
    sprite(c, (23, 32), 0.0, 17)
}

fn desk() -> Sprite {
    let mut c = Canvas::new(48, 50);
    let (left, right) = (4, 42);
    // Two stacks of drawers with room for legs between them.
    c.rect(16, 27, 15, 15, HONEY[0]);
    for x in [left + 1, right - 12] {
        planks(&mut c, (x, 25), (12, 18), &HONEY, 1, 20);
        for n in 0..3 {
            slab(&mut c, (x + 1, 27 + n * 5), (10, 4), &HONEY, 2);
            paint(&mut c, (x + 5, 28 + n * 5), &GOLD, &[], &["43", "11"]);
        }
        c.rect(x, 43, 2, 2, HONEY[0]);
        c.rect(x + 10, 43, 2, 2, HONEY[0]);
    }
    // One drawer does not close, because of what is in it.
    slab(&mut c, (30, 32), (12, 5), &HONEY, 3);
    paint(&mut c, (35, 34), &GOLD, &[], &["43", "11"]);
    paint(&mut c, (32, 28), &ICE, &[], &["3...3.", "33.33.", ".3432.", "..32..", "..32.."]);
    for y in 16..24 {
        for x in left..=right {
            let slope = (24 - y) / 4;
            if x < left + slope || x > right - slope {
                continue;
            }
            let grain = (y * 5 + x / 7 * 3) % 7 == 0;
            c.set(x, y, HONEY[if grain { 2 } else { 3 }]);
        }
    }
    c.rect(left, 16, right - left + 1, 1, HONEY[4]);
    c.rect(left, 24, right - left + 1, 2, HONEY[2]);
    c.rect(left, 24, right - left + 1, 1, HONEY[4]);
    c.rect(left, 26, right - left + 1, 1, HONEY[0]);
    // A letter that begins with a heart, ink and a feather, and a mushroom lamp.
    paint(
        &mut c,
        (17, 17),
        &CREAM,
        &[('h', CORAL[2]), ('i', LILAC[2])],
        &["..444444444.", "..4h4iiii444", ".44444444443", ".4iiiii4ii3.", "44444444443.", "3333333333.."],
    );
    paint(
        &mut c,
        (31, 6),
        &CORAL,
        &[('i', SLATE[1]), ('j', SLATE[2]), ('k', SLATE[4])],
        &[
            "......34", ".....343", "....3432", "...3342.", "...342..", "..3322..", "..32....", ".jik....", "jjiik...",
            "jjiii...", ".iii....",
        ],
    );
    paint(
        &mut c,
        (5, 6),
        &APRICOT,
        &[('l', lit(0xFFF4C8)), ('m', lit(0xFFD98A)), ('s', CREAM[3]), ('t', CREAM[1])],
        &[
            "...2222...",
            ".33433322.",
            "3443333221",
            "3333343321",
            "mlmlmlmlm.",
            "...lmm....",
            "...sst....",
            "...sst....",
            "...sst....",
            "..ssstt...",
            "..ssttt...",
        ],
    );
    sprite(c, (23, 44), 0.0, 18)
}

/// Over the cup or the pot.
pub fn draw_steam(pen: &mut Pen, look: usize, clock: u32) {
    match look {
        0 => steam(pen, (6, 28), clock, 0),
        1 => {
            steam(pen, (-11, 25), clock, 1);
            steam(pen, (13, 14), clock, 4);
        }
        _ => {}
    }
}

// --- shelves ------------------------------------------------------------------------

pub fn shelf(look: usize) -> Sprite {
    if look == 0 { bookcase() } else { boat_shelf() }
}

/// Books from left to right: width, height and colour. A height of 0 leaves a gap.
fn books(c: &mut Canvas, (x, floor): (i32, i32), row: &[(i32, i32, &Tones, usize)]) {
    let mut at = x;
    for &(w, h, tones, tone) in row {
        if h > 0 {
            c.rect(at, floor - h, w, h, tones[tone]);
            c.rect(at, floor - h, 1, h, tones[tone + 1]);
            c.rect(at + w - 1, floor - h, 1, h, tones[tone - 1]);
            // A band of gold on the wide ones.
            if w > 2 {
                c.rect(at + 1, floor - h + 2, w - 2, 1, GOLD[3]);
                c.rect(at + 1, floor - 3, w - 2, 1, GOLD[3]);
            }
        }
        at += w;
    }
}

fn bookcase() -> Sprite {
    let mut c = Canvas::new(42, 70);
    let (left, right) = (5, 35);
    for x in left..=right {
        let d = (x as f32 - 20.0) / 15.5;
        let top = 12 + (d * d * 4.0) as i32;
        c.rect(x, top, 1, 64 - top, PLUM[0]);
        c.rect(x, top, 1, 2, HONEY[4]);
        c.rect(x, top + 2, 1, 2, HONEY[2]);
        c.set(x, top + 4, HONEY[1]);
    }
    for (x, tone) in [(left, 3), (right - 2, 2)] {
        c.rect(x, 15, 3, 48, HONEY[tone]);
        c.rect(x, 15, 1, 48, HONEY[tone + 1]);
        c.rect(x + 2, 15, 1, 48, HONEY[tone - 1]);
    }
    for floor in [30, 43, 56] {
        c.rect(left + 3, floor, right - left - 5, 2, HONEY[3]);
        c.rect(left + 3, floor, right - left - 5, 1, HONEY[4]);
        c.rect(left + 3, floor + 2, right - left - 5, 1, 0x2C1838);
    }
    slab(&mut c, (left - 1, 59), (right - left + 3, 5), &HONEY, 2);
    c.rect(left, 64, 4, 2, HONEY[1]);
    c.rect(right - 3, 64, 4, 2, HONEY[1]);
    books(
        &mut c,
        (8, 30),
        &[
            (3, 9, &CORAL, 2),
            (2, 8, &CREAM, 2),
            (3, 10, &MINT, 2),
            (2, 7, &LILAC, 2),
            (9, 0, &ICE, 0),
            (3, 9, &ICE, 2),
            (2, 10, &APRICOT, 2),
        ],
    );
    // A snow globe with a very small tree.
    paint(
        &mut c,
        (19, 21),
        &ICE,
        &[('g', MINT[1]), ('w', 0xFFFFFF), ('b', HONEY[3]), ('d', HONEY[1])],
        &[".34433.", "34w33w2", "33wg332", "3wggg32", "3444442", ".bbbbd.", "bbbbbdd"],
    );
    // One book leans on the others; a fish made of glass.
    books(
        &mut c,
        (8, 43),
        &[(2, 9, &LILAC, 2), (3, 10, &LILAC, 1), (2, 8, &CORAL, 3), (14, 0, &ICE, 0), (3, 9, &CORAL, 1)],
    );
    for n in 0..9 {
        c.rect(16 + n / 3, 42 - n, 3, 1, APRICOT[2]);
        c.set(16 + n / 3, 42 - n, APRICOT[4]);
    }
    paint(
        &mut c,
        (20, 37),
        &MINT,
        &[('e', PLUM[0]), ('s', HONEY[2])],
        &[".333..3", "3e43333", "3333322", ".222..2", "..s....", ".sss..."],
    );
    // Below lie the big ones, with an apple on them.
    c.rect(8, 53, 12, 3, ICE[2]);
    c.rect(8, 53, 12, 1, ICE[3]);
    c.rect(9, 50, 10, 3, CORAL[2]);
    c.rect(9, 50, 10, 1, CORAL[3]);
    c.rect(17, 51, 2, 1, CREAM[4]);
    c.rect(18, 54, 2, 1, CREAM[4]);
    paint(&mut c, (11, 45), &CORAL, &[('g', MINT[2])], &["..g..", ".32g.", "34322", "33221", ".221."]);
    books(&mut c, (22, 56), &[(3, 10, &MINT, 1), (2, 9, &CREAM, 3), (3, 10, &APRICOT, 2), (2, 8, &LILAC, 3)]);
    // A plant that has outgrown its pot.
    paint(
        &mut c,
        (22, 4),
        &MINT,
        &[('c', CORAL[2]), ('d', CORAL[3]), ('b', CORAL[1])],
        &[
            "...33..22....",
            ".33433.332...",
            "3344333322.2.",
            ".2.23432.2232",
            "..dddccb..332",
            "...dccb...2.2",
            "...dccb..32..",
        ],
    );
    paint(&mut c, (31, 11), &MINT, &[], &["2..", "32.", ".3.", "33.", ".23", ".3.", "32.", ".2.", ".33", "..2"]);
    // And a paper boat.
    paint(
        &mut c,
        (9, 5),
        &LILAC,
        &[('w', 0xFFF9EC)],
        &["....w....", "...ww3...", "..www33..", "w.www33.3", "wwwww3333", ".wwww333."],
    );
    sprite(c, (20, 65), 0.0, 15)
}

/// An old boat stood on its end, full of jars.
fn boat_shelf() -> Sprite {
    let mut c = Canvas::new(48, 72);
    let cx = 21.0;
    let half = |y: i32, grow: f32| {
        let t = ((y - 3) as f32 / 40.0).clamp(0.0, 1.0);
        (t.powf(0.62) * PI / 2.0).sin() * 16.0 - ((y - 44).max(0) as f32 / 22.0).powi(2) * 2.6 + grow
    };
    for y in 3..67 {
        let (out, inside) = (half(y, 0.0), half(y + 2, -3.6));
        for x in (cx - out).round() as i32..=(cx + out).round() as i32 {
            let d = x as f32 - cx;
            let color = if d.abs() < inside && y > 8 && y < 65 {
                mix(0x2A2358, 0x3D3474, ((d / inside + 1.0) * 128.0) as i32)
            } else if d.abs() > out - 1.4 {
                ICE[if d < 0.0 { 4 } else { 1 }]
            } else {
                ICE[if d < 0.0 { 3 } else { 2 }]
            };
            c.set(x, y, color);
        }
    }
    for floor in [26, 39, 52, 64] {
        let wide = half(floor, -3.0) as i32;
        c.rect(21 - wide, floor, wide * 2 + 1, 2, HONEY[2]);
        c.rect(21 - wide, floor, wide * 2 + 1, 1, HONEY[4]);
        c.rect(21 - wide, floor + 2, wide * 2 + 1, 1, 0x1E1A48);
    }
    // The name of the boat was a fish.
    paint(&mut c, (18, 11), &GOLD, &[], &[".33..3", "343333", "33333.", ".22..2"]);
    let jar = |c: &mut Canvas, x: i32, floor: i32, h: i32, lid: &Tones, fill: (u32, u32)| {
        c.rect(x + 1, floor - h, 6, 2, lid[2]);
        c.rect(x + 1, floor - h, 5, 1, lid[4]);
        for y in floor - h + 2..floor {
            for px in x..x + 8 {
                let glass = px == x || px == x + 7 || y == floor - 1;
                let color =
                    if glass { mix(fill.1, 0xDDF4FF, 110) } else { mix(fill.0, fill.1, (y - floor + h) * 256 / h) };
                c.glow(px, y, color);
            }
        }
        c.glow(x + 1, floor - h + 3, 0xFFFFFF);
        c.glow(x + 1, floor - h + 4, 0xFFFFFF);
    };
    // Fireflies, a slice of moon, sweets and a very small sea.
    jar(&mut c, 13, 26, 10, &CORAL, (0x4A4A8E, 0x6E6AA8));
    jar(&mut c, 26, 39, 10, &GOLD, (0x3A3A86, 0x5A4E9E));
    paint(&mut c, (28, 32), &GOLD, &[('m', lit(0xFFF0BE))], &[".mm.", "mm..", "mm..", ".mm."]);
    jar(&mut c, 8, 52, 9, &LILAC, (0xF7C6D6, 0xEE9DB0));
    for (x, y, color) in [
        (10, 47, 0xFFFFFF),
        (12, 48, 0xFFE08E),
        (10, 49, 0x9CE0D0),
        (13, 50, 0xFFFFFF),
        (11, 50, 0xC9A4F0),
        (13, 46, 0x9CE0D0),
    ] {
        c.glow(x, y, color);
        c.glow(x + 1, y, color);
    }
    jar(&mut c, 26, 52, 10, &MINT, (0x9CE4DC, 0x4A9CC8));
    paint(&mut c, (28, 47), &CORAL, &[], &["22.2", "2222", "...."]);
    books(&mut c, (23, 26), &[(2, 8, &CORAL, 2), (3, 9, &LILAC, 2), (2, 7, &CREAM, 2)]);
    books(
        &mut c,
        (8, 39),
        &[(3, 10, &APRICOT, 2), (3, 9, &CORAL, 2), (2, 10, &MINT, 2), (3, 8, &CREAM, 3), (2, 9, &LILAC, 1)],
    );
    // The logbook, a shell and a bottle with a letter.
    books(&mut c, (17, 52), &[(3, 9, &ROSEWOOD, 2), (2, 8, &ICE, 2)]);
    c.rect(8, 61, 11, 3, MINT[1]);
    c.rect(8, 61, 11, 1, MINT[3]);
    c.rect(9, 58, 9, 3, APRICOT[2]);
    c.rect(9, 58, 9, 1, APRICOT[4]);
    paint(&mut c, (21, 57), &CORAL, &[], &[".343.", "34332", "32322", ".222.", "..1.."]);
    paint(
        &mut c,
        (28, 55),
        &MINT,
        &[('w', CREAM[4]), ('k', HONEY[2])],
        &["..k..", "..3..", ".332.", "3ww32", "3ww32", "3ww22", "33222", "22221"],
    );
    // Its oar.
    tube(&mut c, &HONEY, 80, |t| (42.0 - t * 3.0, 66.0 - t * 44.0, 1.0));
    for y in 12..27 {
        let w = if y < 15 { y - 12 } else { 2 };
        c.rect(39 - w, y, w * 2 + 1, 1, CORAL[if y > 21 { 3 } else { 2 }]);
        c.set(39 - w, y, CORAL[4]);
    }
    sprite(c, (21, 66), 0.0, 15)
}

/// Fireflies in their jar.
pub fn draw_shelf_lights(pen: &mut Pen, look: usize, clock: u32) {
    if look != 1 {
        return;
    }
    for n in 0..4 {
        let t = clock as f32 / 900.0 + n as f32 * 1.9;
        let (dx, dy) = ((t.sin() * 2.4).round() as i32, ((t * 1.31).cos() * 2.4).round() as i32);
        if hash(clock as i32 / 420, n, 632) % 4 > 0 {
            pen.glow(-4 + dx, 44 + dy, 0xFFF3A0);
        }
    }
}

// --- clocks -------------------------------------------------------------------------

pub fn clock(look: usize) -> Sprite {
    let mut c = Canvas::new(32, 76);
    if look == 0 {
        pup_clock(&mut c)
    } else {
        crooked_clock(&mut c)
    }
    let mut it = sprite(c, (15, 71), 0.0, 9);
    draw_clockwork(&mut Pen::still(&mut it.art, it.foot), look, 0);
    it
}

/// The top has ears and listens.
fn pup_clock(c: &mut Canvas) {
    for (x, flip) in [(5, false), (19, true)] {
        let rows = ["..33...", ".3443..", ".34r33.", "33rr333", "33rr333", "333r333"];
        let turned: Vec<String> = rows.iter().map(|r| r.chars().rev().collect()).collect();
        let rows: Vec<&str> = if flip { turned.iter().map(String::as_str).collect() } else { rows.to_vec() };
        paint(c, (x, 2), &HONEY, &[('r', CORAL[2])], &rows);
    }
    for y in 6..28 {
        for x in 4..=26 {
            let (dx, dy) = ((x as f32 - 15.0) / 11.5, (y as f32 - 17.0) / 11.0);
            if dx.abs() <= 1.0 && (dx.abs().powi(3) + dy.abs().powi(3)) <= 1.0 {
                c.set(x, y, pick(&HONEY, 3.0 - dx * 0.9 - dy * 0.9));
            }
        }
    }
    planks(c, (8, 27), (15, 31), &HONEY, 2, 15);
    c.rect(8, 27, 1, 31, HONEY[4]);
    c.rect(22, 27, 1, 31, HONEY[1]);
    slab(c, (5, 57), (21, 12), &HONEY, 2);
    slab(c, (4, 55), (23, 3), &HONEY, 3);
    paint(c, (12, 60), &HONEY, &[], &[".0.0.0.", "0.....0", "..000..", ".00000.", "..000.."]);
    c.rect(5, 69, 4, 2, HONEY[1]);
    c.rect(22, 69, 4, 2, HONEY[1]);
    c.ellipse(15.0, 17.0, 8.4, 8.4, GOLD[2]);
    c.rect(10, 9, 5, 1, GOLD[4]);
    slab(c, (10, 29), (11, 25), &GOLD, 2);
}

/// Time has pulled it a little out of shape.
fn crooked_clock(c: &mut Canvas) {
    let lean = |y: i32| ((y as f32 - 12.0) / 58.0 * PI * 1.1).sin() * 2.6;
    for y in 8..69 {
        let half = match y {
            ..16 => 2.0 + (y - 8) as f32 * 1.35,
            16..32 => 11.0,
            32..34 => 12.4,
            34..58 => 7.4,
            58..60 => 11.4,
            _ => 10.4,
        };
        let cx = 15.0 + lean(y);
        for x in (cx - half).round() as i32..=(cx + half).round() as i32 {
            let dx = (x as f32 - cx) / half;
            let ledge = matches!(y, 32 | 58);
            let roof = y < 16;
            let tiles = roof && (x + y / 3 * 2) % 4 == 0;
            let level = 2.7 - dx * 1.1 + ledge as i32 as f32 * 1.4 - tiles as i32 as f32;
            c.set(x, y, pick(if roof { &CORAL } else { &LILAC }, level));
        }
    }
    for (x, y) in [(5, 69), (21, 69)] {
        puff(c, (x as f32 + 2.0, y as f32), (2.6, 2.4), &GOLD, 0.0);
    }
    let at = |y: i32| (15.0 + lean(y)).round() as i32;
    c.ellipse(at(24) as f32, 24.0, 8.0, 8.0, GOLD[2]);
    c.rect(at(17) - 4, 16, 5, 1, GOLD[4]);
    for y in 35..57 {
        c.rect(at(y) - 5, y, 11, 1, GOLD[if y == 35 { 4 } else { 2 }]);
    }
    paint(c, (at(63) - 3, 61), &GOLD, &[], &["...4...", "..443..", "4443322", ".43322.", ".3...2."]);
    // A star came to rest on its roof.
    paint(
        c,
        (at(8) - 4, 1),
        &GOLD,
        &[('l', lit(0xFFF8D6)), ('m', lit(0xFFDB84))],
        &["....l...", "...lm...", "lllllmmm", ".llmmm..", "..lmm...", ".ll..m.."],
    );
}

/// The hands and the pendulum. One turn of the long hand takes a minute here,
/// because time passes quickly in dreams.
pub fn draw_clockwork(pen: &mut Pen, look: usize, clock: u32) {
    let (cx, up) = if look == 0 { (0, 54) } else { (2, 47) };
    let face = if look == 0 { &CREAM } else { &ICE };
    for dy in -6..=6i32 {
        for dx in -6..=6i32 {
            let d = dx * dx + dy * dy;
            if d <= 40 {
                let mark = d > 24 && (dx == 0 || dy == 0);
                let color = if mark {
                    PLUM[2]
                } else if d > 32 {
                    face[2]
                } else if dx - dy < -3 {
                    face[4]
                } else {
                    face[3]
                };
                pen.glow(cx + dx, up + dy, color);
            }
        }
    }
    // The still picture shows ten past ten.
    let minutes = clock as f32 / 60_000.0 + 0.17;
    let hours = clock as f32 / 720_000.0 + 0.846;
    let turn = pen.turn;
    for (part, long, color) in [(hours, 6, CORAL[1]), (minutes, 9, PLUM[0])] {
        let angle = part * TAU;
        for n in 0..=long {
            let far = n as f32 * 0.5;
            // Hands go the right way round on a clock that is turned, too.
            let right = (angle.sin() * far).round() as i32 * turn;
            pen.glow(cx + right, up + (angle.cos() * far).round() as i32, color);
        }
    }
    pen.glow(cx, up, GOLD[3]);
    // Behind the glass of the case.
    let swing = (clock as f32 / 1000.0 * PI).sin();
    let (top, bottom) = if look == 0 { (41, 18) } else { (35, 15) };
    let middle = |up: i32| {
        if look == 0 { 0 } else { ((((71 - up) as f32 - 12.0) / 58.0 * PI * 1.1).sin() * 2.6).round() as i32 }
    };
    for y in bottom..=top {
        for dx in -4..=4 {
            let shine = (dx + y) % 13 == 0;
            pen.set(
                middle(y) + dx,
                y,
                if shine {
                    PLUM[2]
                } else if y == top {
                    0x2A1838
                } else {
                    PLUM[0]
                },
            );
        }
    }
    let long = top - bottom - 5;
    for n in 0..=long {
        let dx = (swing * 2.6 * n as f32 / long as f32).round() as i32;
        pen.set(middle(top - n) + dx, top - n, GOLD[2]);
    }
    let (x, y) = (middle(bottom + 4) + (swing * 2.6).round() as i32, bottom + 4);
    if look == 0 {
        for (dx, dy, tone) in
            [(-1, 1, 4), (0, 1, 4), (1, 1, 3), (-1, 0, 4), (0, 0, 3), (1, 0, 2), (-1, -1, 3), (0, -1, 2), (1, -1, 1)]
        {
            pen.glow(x + dx, y + dy, GOLD[tone]);
        }
    } else {
        // Its pendulum is a fish that would rather swim.
        for (dx, dy, tone) in [
            (-2, 0, 3),
            (-1, 1, 4),
            (-1, 0, 3),
            (-1, -1, 2),
            (0, 1, 3),
            (0, 0, 2),
            (0, -1, 2),
            (1, 0, 2),
            (2, 1, 2),
            (2, -1, 1),
        ] {
            pen.glow(x + dx, y + dy, CORAL[tone]);
        }
    }
}

// --- pianos -------------------------------------------------------------------------

pub fn piano(look: usize) -> Sprite {
    let c = if look == 0 { cottage_piano() } else { night_piano() };
    let foot = (c.w / 2 - 1, c.h - 5);
    let mut it = sprite(c, foot, 0.0, 22);
    let art = &mut it.art;
    draw_keys(&mut Pen::still(art, foot), None);
    for (n, (x, up)) in candle_places(look).iter().enumerate() {
        candle_flame(&mut Pen::still(art, foot), (*x, *up), None, n as i32);
    }
    it
}

fn candle_places(look: usize) -> &'static [(i32, i32)] {
    if look == 0 { &[(-18, 35), (18, 35)] } else { &[(-15, 32)] }
}

/// The first key from the foot, and how far above it.
const KEYS: (i32, i32) = (-17, 17);

/// Twelve white keys; one of them may be held down.
fn draw_keys(pen: &mut Pen, down: Option<i32>) {
    for n in 0..12 {
        for dx in 0..3 {
            let x = KEYS.0 + n * 3 + dx;
            let low = down == Some(n);
            for dy in 0..4 {
                let seam = dx == 2;
                let black =
                    dy > 1 && !matches!(n % 7, 2 | 6) && dx == 2 || dy > 1 && !matches!(n % 7, 0 | 3) && dx == 0;
                let color = if black && dx == 2 {
                    PLUM[0]
                } else if low {
                    [CREAM[2], CREAM[1]][seam as usize]
                } else if dy == 0 {
                    CREAM[2]
                } else {
                    CREAM[4 - seam as usize * 2]
                };
                pen.set(x, KEYS.1 + dy, color);
            }
        }
    }
}

fn cottage_piano() -> Canvas {
    let mut c = Canvas::new(52, 58);
    let (left, w) = (4, 43);
    // The tall back with its panels.
    c.rect(left, 15, w, 38, ROSEWOOD[1]);
    planks(&mut c, (left, 15), (w, 20), &ROSEWOOD, 2, 43);
    for (x, wide) in [(left + 2, 9), (left + 32, 9)] {
        slab(&mut c, (x, 18), (wide, 14), &ROSEWOOD, 2);
        c.rect(x + 1, 19, wide - 2, 12, ROSEWOOD[1]);
    }
    c.rect(left - 1, 12, w + 2, 2, ROSEWOOD[4]);
    c.rect(left - 1, 14, w + 2, 1, ROSEWOOD[2]);
    c.rect(left - 1, 15, w + 2, 1, ROSEWOOD[0]);
    // A song about a fish, open at the best place.
    paint(
        &mut c,
        (17, 17),
        &CREAM,
        &[('n', PLUM[1]), ('l', LILAC[3]), ('f', CORAL[2])],
        &[
            ".444444344444..",
            "44n4444344nn444",
            "4lnlnll3llnln34",
            "4nn4n443444nn34",
            "4llnnll3lllll34",
            "4444444344f44f4",
            "4lnlnll3lffflf4",
            "4nnnn443444ff44",
            "4llllll3lfffff4",
            "444444434f444f4",
        ],
    );
    c.rect(15, 27, 20, 2, ROSEWOOD[3]);
    c.rect(15, 29, 20, 1, ROSEWOOD[0]);
    // The keyboard stands out from it.
    c.rect(left, 32, w, 3, ROSEWOOD[3]);
    c.rect(left, 32, w, 1, ROSEWOOD[4]);
    c.rect(left, 35, w, 5, ROSEWOOD[0]);
    c.rect(left, 38, w, 3, ROSEWOOD[2]);
    c.rect(left, 38, w, 1, ROSEWOOD[3]);
    c.rect(left, 41, w, 1, 0x331632);
    for x in [left, left + w - 4] {
        slab(&mut c, (x, 32), (4, 9), &ROSEWOOD, 2);
        tube(&mut c, &ROSEWOOD, 24, |t| (x as f32 + 1.5, 41.0 + t * 11.0, 1.9 - (t * PI).sin() * 0.7));
    }
    slab(&mut c, (left + 6, 43), (31, 8), &ROSEWOOD, 1);
    c.rect(left + 1, 51, w - 2, 2, ROSEWOOD[0]);
    for x in [22, 26] {
        c.rect(x, 49, 2, 3, GOLD[3]);
        c.set(x + 1, 51, GOLD[1]);
    }
    // Candles on brass arms.
    for x in [7, 43] {
        c.rect(x - 1, 19, 3, 5, CREAM[4]);
        c.rect(x + 1, 19, 1, 5, CREAM[2]);
        c.rect(x - 2, 24, 5, 1, GOLD[3]);
        c.rect(x - 1, 25, 3, 1, GOLD[1]);
    }
    // On the lid: a pup in a frame, and a fish that keeps the time.
    paint(
        &mut c,
        (8, 3),
        &GOLD,
        &[('p', FUR[2]), ('q', FUR[4]), ('b', ICE[2]), ('n', PLUM[0])],
        &["3333333", "3b.b.b2", "3pbbbp2", "3ppppp2", "3npqnp2", "3pqnqp2", "3bqqqb2", "2222222"],
    );
    paint(
        &mut c,
        (35, 2),
        &HONEY,
        &[('g', GOLD[3])],
        &["...3...", "..3g2..", "..3g2..", ".33g22.", ".33g22.", ".3ggg2.", "333g222", "333g222", "2222221"],
    );
    paint(
        &mut c,
        (19, 1),
        &MINT,
        &[('p', CORAL[3]), ('q', CORAL[2]), ('y', GOLD[3]), ('v', CREAM[4]), ('w', CREAM[3]), ('u', CREAM[1])],
        &[
            "...pq......",
            "..pyqq.pq..",
            ".3.pq.pyqq.",
            "433.2..pq22",
            ".3433343322",
            "..23333322.",
            "...vvwwu...",
            "...vwwwu...",
            "...vvwwu...",
            "....vwu....",
        ],
    );
    c
}

/// A small grand piano, painted inside like the sky.
fn night_piano() -> Canvas {
    let mut c = Canvas::new(56, 60);
    // The lid, propped up; stars are on its inside.
    for y in 2..32 {
        for x in 6..54 {
            let (u, v) = ((x - 6) as f32 / 46.0, (y - 2) as f32 / 29.0);
            let top = 0.62 - (u * PI * 0.62).sin() * 0.62 + (u - 0.8).max(0.0) * 1.2;
            if v < top || u > 0.985 {
                continue;
            }
            let edge = v < top + 0.07 || u > 0.95;
            let night =
                [0x2A2466, 0x3E3486, 0x5E46A4, 0x8E5CB8][((v * 3.4 + ((x + y) % 2) as f32 * 0.3) as usize).min(3)];
            let star = hash(x, y, 633) % 23 == 0;
            if edge {
                c.set(x, y, BONE[if u < 0.6 { 4 } else { 3 }]);
            } else if star {
                c.glow(x, y, 0xFFF4D0);
            } else {
                c.set(x, y, night);
            }
        }
    }
    paint(
        &mut c,
        (37, 7),
        &GOLD,
        &[('m', lit(0xFFF0BE))],
        &["..mmm.", ".mm...", "mm....", "mm....", ".mm..m", "..mmm."],
    );
    // Strings under it.
    for y in 28..33 {
        c.rect(6, y, 46, 1, if y % 2 == 0 { GOLD[2] } else { ROSEWOOD[0] });
    }
    // The body.
    for x in 4..=52 {
        let d = (x as f32 - 28.0) / 25.0;
        for y in 32..46 {
            let level = 3.6 - d * 0.8 - (y - 32) as f32 * 0.08;
            c.set(x, y, pick(&BONE, level));
        }
    }
    c.rect(4, 32, 49, 1, BONE[4]);
    c.rect(4, 37, 49, 5, PLUM[0]);
    c.rect(4, 42, 49, 1, BONE[4]);
    c.rect(4, 45, 49, 1, BONE[1]);
    for x in [4, 47] {
        slab(&mut c, (x, 34), (6, 11), &BONE, 3);
    }
    for (x, half) in [(8.0, 2.0), (48.0, 2.0)] {
        tube(&mut c, &BONE, 30, |t| (x, 45.0 + t * 8.0, half - t * 0.7));
        c.rect(x as i32 - 1, 53, 3, 2, GOLD[3]);
    }
    tube(&mut c, &BONE, 30, |t| (28.0, 45.0 + t * 5.0, 1.6));
    for x in [25, 28, 31] {
        c.rect(x, 50, 1, 3, GOLD[2]);
        c.set(x, 53, GOLD[4]);
    }
    // Vines painted in gold.
    for x in 11..46 {
        c.set(x, 33 + (x % 6 / 3), GOLD[2]);
        if x % 6 == 1 {
            c.set(x, 34, MINT[2]);
        }
    }
    paint(
        &mut c,
        (10, 24),
        &CREAM,
        &[('g', GOLD[3]), ('h', GOLD[1])],
        &[".43.", ".43.", ".43.", ".42.", "gggh", ".gh.", "gggh"],
    );
    c
}

/// Now and then the piano remembers a tune.
pub fn draw_music(pen: &mut Pen, look: usize, clock: u32) {
    const TUNE: [i32; 16] = [0, 4, 7, 4, 9, 7, 4, -1, 2, 5, 9, 5, 7, 4, 0, -1];
    const BEAT: u32 = 380;
    let plays = clock / (BEAT * 16) % 3 == 0;
    let beat = clock / BEAT;
    let key = TUNE[beat as usize % 16];
    if plays && key >= 0 && clock % BEAT < 300 {
        draw_keys(pen, Some(key));
        let x = KEYS.0 + key * 3 + 1;
        let age = (clock % BEAT) as i32 / 60;
        for (dx, dy) in [(0, 0), (0, 1), (0, 2), (1, 2), (-1, 0)] {
            pen.glow(x + dx, KEYS.1 + 7 + age + dy, [0xFFE08A, 0xF7A8C4, 0x9CF0EA][beat as usize % 3]);
        }
    }
    for (n, place) in candle_places(look).iter().enumerate() {
        candle_flame(pen, *place, Some(clock), n as i32 + 40);
    }
}
