//! What shines: lamps, candles, strings of lights, fireplaces and stoves.

use super::home::{CREAM, GOLD, HONEY, Pen, ROSEWOOD, candle_flame, flames, lit, paint, puff, slab, steam};
use super::home_seats::star;
use crate::art_props::{
    APRICOT, CORAL, FUR, ICE, LILAC, MINT, PLUM, SLATE, Sprite, Tones, pick, roundness, sprite, tube,
};
use crate::canvas::{Canvas, mix};
use pup_shared::map::hash;
use std::f32::consts::{PI, TAU};

const MOONLIGHT: Tones = [0xE0A070, 0xF6CB86, 0xFFE6A8, 0xFFF4C8, 0xFFFDEB];

// --- lamps --------------------------------------------------------------------------

pub fn lamp(look: usize) -> Sprite {
    match look {
        0 => paper_moon(),
        1 => bell_flower(),
        2 => jelly_lamp(),
        _ => star_lamp(),
    }
}

/// A moon of paper that has dozed off on its hook.
fn paper_moon() -> Sprite {
    let mut c = Canvas::new(40, 68);
    tube(&mut c, &PLUM, 130, |t| {
        let bend = ((t - 0.62).max(0.0) / 0.38 * PI).min(PI);
        (
            13.0 - (bend.cos() - 1.0) * 5.2 - (t * PI).sin() * 3.0,
            62.0 - t.min(0.8) * 68.0 - bend.sin() * 1.0 + (t - 0.9).max(0.0) * 30.0,
            1.5,
        )
    });
    for (dx, y) in [(-5, 62), (0, 63), (5, 62)] {
        c.line((13, 59), (13 + dx, y), PLUM[2]);
    }
    c.rect(9, 61, 9, 2, PLUM[1]);
    c.line((21, 12), (21, 14), GOLD[2]);
    let (cx, cy, r) = (21.5, 26.0, 11.5);
    for y in 13..40 {
        for x in 8..36 {
            let (dx, dy) = ((x as f32 - cx) / r, (y as f32 - cy) / r);
            if dx * dx + dy * dy > 1.0 {
                continue;
            }
            // Ribs of bamboo hold the paper.
            let rib = ((dy.asin() * 5.0 + 20.0).fract() < 0.22) as i32 as f32;
            let level = roundness(dx, dy) + 0.5 - rib;
            c.glow(x, y, pick(&MOONLIGHT, level));
        }
    }
    paint(
        &mut c,
        (16, 25),
        &MOONLIGHT,
        &[('e', lit(0xA85A5E)), ('r', lit(0xFFAE94))],
        &["e..e...e..e", ".ee.....ee.", "...........", "rr.......rr", "....e.e....", ".....e....."],
    );
    c.rect(18, 14, 7, 1, GOLD[2]);
    c.rect(19, 38, 6, 1, GOLD[2]);
    for (x, long) in [(20, 5), (21, 7), (22, 6), (23, 4)] {
        c.rect(x, 39, 1, long, CORAL[if x % 2 == 0 { 2 } else { 3 }]);
    }
    sprite(c, (16, 63), 0.0, 6)
}

fn bell_flower() -> Sprite {
    let mut c = Canvas::new(48, 66);
    let stem = |t: f32| {
        let a = PI + (t - 0.55).max(0.0) / 0.45 * PI * 0.92;
        if t < 0.55 {
            (15.0 + (t * PI * 1.8).sin() * 2.0, 60.0 - t * 66.0)
        } else {
            (26.0 + a.cos() * 11.0, 24.0 + a.sin() * 14.0)
        }
    };
    tube(&mut c, &MINT, 160, |t| (stem(t).0, stem(t).1, 1.9 - t * 0.7));
    for side in [-1.0f32, 1.0] {
        // Leaves around the foot.
        for n in 0..=30 {
            let t = n as f32 / 30.0;
            let (x, y) = (15.0 + side * (1.0 + t * 10.0), 60.0 - (t * PI * 0.8).sin() * 9.0);
            let half = (t * PI).sin() * 2.6 + 0.4;
            c.rect(
                (x - 0.5) as i32,
                (y - half) as i32,
                1,
                (half * 2.0) as i32 + 1,
                MINT[if side < 0.0 { 3 } else { 2 }],
            );
            c.set(x as i32, y as i32, MINT[1]);
        }
    }
    // Bells of different age hang from it.
    for (x, y, s) in [(9.0, 25.0, 0.62), (24.0, 13.0, 0.8), (36.0, 24.0, 1.24)] {
        bell(&mut c, x, y, s);
    }
    c.line((15, 27), (10, 24), MINT[2]);
    sprite(c, (15, 61), 0.0, 9)
}

/// A flower that hangs down, with light in its cup.
fn bell(c: &mut Canvas, x: f32, y: f32, s: f32) {
    const PETAL: Tones = [0x7A46A8, 0xA468D0, 0xC994EA, 0xE8C4F8, 0xFCEBFF];
    let long = 14.0 * s;
    for py in y as i32..=(y + long + 2.0) as i32 {
        let t = (py as f32 - y) / long;
        let half = (1.6 + (t * PI * 0.62).sin() * 5.4 + (t - 0.75).max(0.0) * 9.0) * s;
        for px in (x - half) as i32..=(x + half) as i32 {
            let dx = (px as f32 - x) / half;
            let hem = 1.0 + (dx * PI * 2.5).cos() * 0.1;
            if t > hem {
                continue;
            }
            let rib = (dx * 2.5).fract().abs() < 0.16;
            let inside = t > 0.62 && dx.abs() < 0.5;
            let level = 1.6 + t * 1.8 - dx * 0.9 - rib as i32 as f32 * 0.7;
            let color = if inside {
                mix(0xFFF6D8, pick(&PETAL, level), (dx.abs() * 300.0) as i32)
            } else {
                pick(&PETAL, level)
            };
            c.glow(px, py, color);
        }
    }
    c.ellipse(x, y, 2.4 * s, 1.6 * s, MINT[2]);
    for k in 0..(4.0 * s) as i32 {
        c.glow(x as i32, (y + long) as i32 + k, if k == (4.0 * s) as i32 - 1 { 0xFFC25A } else { 0xFFF6D8 });
    }
}

/// Half the width of the glass at a height above the foot.
fn glass(up: i32) -> f32 {
    let t = (up - 13) as f32 / 34.0;
    6.6 - (t - 0.35).abs() * 4.6 + (t * PI).sin() * 1.4
}

/// What the jelly of the lamp swims in. It covers where the jelly was before.
fn warm_water(pen: &mut Pen) {
    for up in 13..48 {
        let half = glass(up);
        for dx in -9..=9i32 {
            let across = dx as f32 / half;
            if across.abs() > 1.0 {
                continue;
            }
            let t = (up - 13) as f32 / 34.0;
            let deep = [0x2C4FA8, 0x3F78CC, 0x5AA8E4, 0x86D6F6, 0xC4F2FF]
                [((1.0 - t) * 3.2 + 0.9 - (across + 0.5).abs() * 0.4) as usize % 5];
            pen.glow(dx, up, if (0.62..0.86).contains(&-across) { 0xE4FBFF } else { deep });
        }
    }
}

/// A small jelly lives in warm water and never gets to the top.
fn jelly_lamp() -> Sprite {
    let mut c = Canvas::new(26, 64);
    let foot = (12, 58);
    warm_water(&mut Pen::still(&mut c, foot));
    for y in 0..13 {
        let half = 4 + (y * y) / 24;
        for x in -half..=half {
            c.set(12 + x, 46 + y, pick(&PLUM, 2.8 - x as f32 / half as f32 * 1.4));
        }
    }
    c.rect(8, 45, 9, 1, GOLD[3]);
    c.rect(7, 56, 11, 1, GOLD[2]);
    paint(
        &mut c,
        (8, 3),
        &PLUM,
        &[('g', GOLD[3]), ('h', GOLD[4])],
        &["....h....", "...hgg...", "....g....", "..33222..", ".3332221.", ".3322221.", "333222211"],
    );
    let mut it = sprite(c, foot, 0.0, 7);
    draw_lamp_life(&mut Pen::still(&mut it.art, foot), 2, 9_000);
    it
}

/// It fell from the sky and was put on a pole.
fn star_lamp() -> Sprite {
    let mut c = Canvas::new(38, 70);
    tube(&mut c, &ROSEWOOD, 90, |t| (18.0 + (t * PI * 3.0).sin() * 0.8, 64.0 - t * 38.0, 1.6));
    for (dx, y) in [(-7.0, 0.5), (7.0, 0.5), (0.0, 1.0)] {
        tube(&mut c, &ROSEWOOD, 20, |t| (18.0 + dx * t, 60.0 + y + (t * t) * 3.4, 1.5 - t * 0.6));
    }
    // Its tail winds around the pole.
    for n in 0..150 {
        let t = n as f32 / 150.0;
        let a = t * TAU * 2.2 + 0.6;
        if a.cos() < -0.12 {
            continue;
        }
        let (x, y) = (18.0 + a.sin() * (6.5 - t * 3.4), 31.0 + t * 24.0 + a.cos() * 1.2);
        let color = mix(0xFFF4C8, 0xF08C9C, (t * 256.0) as i32);
        c.glow(x as i32, y as i32, color);
        if t < 0.7 {
            c.glow(x as i32, y as i32 + 1, mix(color, 0xE86A9A, 90));
        }
    }
    star(&mut c, (18.0, 19.0), 15.5, &MOONLIGHT);
    paint(
        &mut c,
        (13, 17),
        &MOONLIGHT,
        &[('e', lit(0x9A5058)), ('r', lit(0xFFA890))],
        &["..e.....e..", ".e.e...e.e.", "...........", "rr..e.e..rr", "....eee...."],
    );
    paint(&mut c, (15, 27), &GOLD, &[], &["444332", ".3322.", "..21.."]);
    sprite(c, (18, 65), 0.0, 7)
}

pub fn draw_lamp_life(pen: &mut Pen, look: usize, clock: u32) {
    let now = clock as f32 / 1000.0;
    match look {
        2 => {
            warm_water(pen);
            let up = 28 + ((now * 0.45).sin() * 11.0) as i32;
            let pulse = (now * 2.4).sin() > 0.2;
            // Threads first, then the bell.
            for n in 0..3 {
                for k in 0..6 {
                    let wave = ((k as f32 * 0.8 + now * 3.0 + n as f32).sin() * 0.9).round() as i32;
                    pen.glow((n - 1) * 2 + wave, up - k, 0xF7B6E6);
                }
            }
            let wide = if pulse { [2, 3, 4, 4] } else { [1, 3, 3, 4] };
            for (row, half) in wide.into_iter().enumerate() {
                for dx in -half..=half {
                    let color = if dx < 0 && row < 3 {
                        0xFFFFFF
                    } else if row == 3 && dx % 2 != 0 {
                        0xE68AD0
                    } else {
                        0xFFD6F2
                    };
                    pen.glow(dx, up + 3 - row as i32, color);
                }
            }
            for n in 0..3 {
                let life = 2300 + n * 400;
                let age = (clock as i32 + n * 900) % life;
                let up = 14 + age * 32 / life;
                pen.glow((hash(n, 1, 640) % 7) as i32 - 3, up, 0xE9FCFF);
            }
        }
        3 => {
            // Sparks around the star, one after the other.
            for n in 0..4 {
                let turn = (clock as i32 + n * 370) / 1480;
                let age = (clock as i32 + n * 370) % 1480;
                let a = (hash(n, turn, 641) % 628) as f32 / 100.0;
                let (x, y) = ((a.cos() * 16.0) as i32, 45 + (a.sin() * 15.0) as i32);
                if age < 500 {
                    pen.glow(x, y, 0xFFFFF0);
                    if (120..380).contains(&age) {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            pen.glow(x + dx, y + dy, 0xFFDB84);
                        }
                    }
                }
            }
        }
        _ => {
            // Dust that is gold for as long as it is in the light.
            let (right, up) = if look == 0 { (6, 14) } else { (20, 20) };
            for n in 0..3 {
                let age = (clock as i32 + n * 1300) % 3900;
                let x = right + ((age as f32 / 600.0 + n as f32 * 2.0).sin() * 5.0) as i32;
                pen.blend(x, up - age / 330, 0xFFF0B8, 230 - age / 20);
            }
        }
    }
}

// --- candles ------------------------------------------------------------------------

pub fn candles(look: usize) -> Sprite {
    let (c, foot, shadow) = match look {
        0 => saucer_candles(),
        1 => cup_candles(),
        _ => candle_arms(),
    };
    let mut it = sprite(c, foot, 0.0, shadow);
    for (n, place) in wicks(look).iter().enumerate() {
        candle_flame(&mut Pen::still(&mut it.art, foot), *place, None, n as i32);
    }
    it
}

fn wicks(look: usize) -> &'static [(i32, i32)] {
    match look {
        0 => &[(-6, 13), (0, 18), (6, 10)],
        1 => &[(-9, 10), (0, 17), (9, 9)],
        _ => &[(-9, 25), (0, 30), (9, 25)],
    }
}

pub fn draw_candle_flames(pen: &mut Pen, look: usize, clock: u32) {
    for (n, place) in wicks(look).iter().enumerate() {
        candle_flame(pen, *place, Some(clock), n as i32);
    }
}

/// A candle from its lower end, with wax that has run down.
fn candle(c: &mut Canvas, (x, bottom): (i32, i32), (half, tall): (i32, i32), tones: &Tones, seed: i32) {
    for dx in -half..=half {
        let level = 3.4 - dx as f32 / half as f32 * 1.1;
        c.rect(x + dx, bottom - tall, 1, tall + (dx.abs() < half) as i32, pick(tones, level));
        // Light from the flame shines through the upper end.
        let warm = 2 + (hash(dx, seed, 642) % 3) as i32;
        for y in 0..warm {
            c.glow(x + dx, bottom - tall + y, mix(0xFFF0C0, tones[3], y * 70));
        }
        let run = (hash(dx, seed, 643) % 5) as i32;
        if run > 2 {
            c.rect(x + dx, bottom - tall + 2, 1, run + 1, tones[4]);
        }
    }
    c.set(x, bottom - tall - 1, PLUM[0]);
}

fn saucer_candles() -> (Canvas, (i32, i32), i32) {
    let mut c = Canvas::new(34, 34);
    c.ellipse(16.0, 25.0, 12.9, 3.8, ICE[1]);
    c.ellipse(16.0, 24.2, 12.9, 3.6, ICE[4]);
    c.ellipse(16.0, 24.2, 11.0, 2.7, ICE[3]);
    puff(&mut c, (15.0, 24.5), (9.0, 2.4), &CREAM, 0.6);
    candle(&mut c, (16, 24), (3, 13), &CREAM, 1);
    candle(&mut c, (10, 25), (2, 9), &CORAL, 2);
    candle(&mut c, (22, 25), (3, 6), &LILAC, 3);
    // A biscuit was left here for later.
    paint(&mut c, (2, 25), &FUR, &[], &[".33.", "3143", ".22."]);
    (c, (16, 28), 12)
}

/// Teacups full of wax, on top of each other.
fn cup_candles() -> (Canvas, (i32, i32), i32) {
    let mut c = Canvas::new(38, 34);
    let foot = (17, 28);
    let cup = |c: &mut Canvas, x: i32, y: i32, tones: &Tones, flower: u32| {
        c.ellipse(x as f32, y as f32 + 0.5, 6.0, 1.8, tones[4]);
        c.ellipse(x as f32, y as f32 + 1.2, 6.0, 1.6, tones[2]);
        paint(
            c,
            (x - 4, y - 7),
            tones,
            &[('w', lit(0xFFF0C0)), ('f', flower)],
            &["4wwwwwww2..", "44wwwww3233", "443f3332..2", "44fff33222.", ".43f3322...", "..33322...."],
        );
    };
    cup(&mut c, 17, 21, &MINT, CORAL[2]);
    cup(&mut c, 8, 27, &CORAL, CREAM[4]);
    cup(&mut c, 26, 28, &LILAC, GOLD[3]);
    (c, foot, 13)
}

/// Three arms like young ferns.
fn candle_arms() -> (Canvas, (i32, i32), i32) {
    let mut c = Canvas::new(34, 46);
    let foot = (16, 40);
    tube(&mut c, &GOLD, 60, |t| (16.0, 39.0 - t * 20.0, 1.2 + ((t * 9.0).sin() * 0.5).max(0.0)));
    c.ellipse(16.0, 39.0, 7.0, 2.4, GOLD[1]);
    c.ellipse(16.0, 38.0, 6.6, 2.0, GOLD[3]);
    for side in [-1.0f32, 1.0] {
        tube(&mut c, &GOLD, 50, |t| {
            (16.0 + side * (t * PI * 0.5).sin() * 9.0, 28.0 + (t * PI).sin() * 3.6 - t * 5.0, 1.0)
        });
        tube(&mut c, &GOLD, 24, |t| {
            let a = t * TAU * 0.8;
            (16.0 + side * (4.0 + a.sin() * 2.0), 34.0 - a.cos() * 2.0, 0.8)
        });
    }
    for (x, bottom, tall, tones) in [(7, 22, 7, &CORAL), (25, 22, 7, &CORAL), (16, 18, 8, &CREAM)] {
        c.rect(x - 3, bottom, 7, 1, GOLD[4]);
        c.rect(x - 2, bottom + 1, 5, 1, GOLD[2]);
        candle(&mut c, (x, bottom), (1, tall), tones, x);
    }
    (c, foot, 8)
}

// --- strings of lights ----------------------------------------------------------------

/// Half the way between the poles. Garlands that stand twice as far apart
/// share a pole.
const SPAN: i32 = 24;

/// How high the string hangs above the ground.
fn string_at(dx: i32) -> i32 {
    let t = dx as f32 / SPAN as f32;
    32 + (t * t * 10.0).round() as i32
}

pub fn garland(look: usize) -> Sprite {
    let mut c = Canvas::new(62, 58);
    let foot = (30, 52);
    for x in [-SPAN, SPAN] {
        for up in 0..45 {
            let wobble = ((up as f32 * 0.16).sin() * 0.9).round() as i32;
            c.rect(foot.0 + x + wobble * (up < 40) as i32, foot.1 - up, 2, 1, PLUM[1]);
            c.set(foot.0 + x + wobble * (up < 40) as i32, foot.1 - up, PLUM[if up % 7 == 0 { 4 } else { 3 }]);
        }
        let top = foot.1 - 46;
        match look {
            0 => paint(&mut c, (foot.0 + x - 1, top - 1), &GOLD, &[], &[".43.", "4332", "3321", ".21."]),
            1 => paint(
                &mut c,
                (foot.0 + x - 1, top - 2),
                &GOLD,
                &[('l', lit(0xFFF4C8))],
                &["..l..", ".lll.", "lllll", ".lll.", "..l.."],
            ),
            _ => paint(&mut c, (foot.0 + x - 1, top - 1), &MINT, &[], &["33.3", "4332", ".32.", ".21."]),
        }
    }
    let mut it = sprite(c, foot, 0.0, 0);
    for dx in -SPAN + 2..=SPAN - 1 {
        let y = foot.1 - string_at(dx);
        it.art.set(foot.0 + dx, y, PLUM[0]);
        it.art.set(foot.0 + dx, y + 1, PLUM[1]);
    }
    draw_garland_lights(&mut Pen::still(&mut it.art, foot), look, 0);
    it
}

pub fn draw_garland_lights(pen: &mut Pen, look: usize, clock: u32) {
    const BULBS: [[u32; 3]; 4] = [
        [0xFFF6D0, 0xFFC25A, 0xE8803C],
        [0xFFE6EA, 0xF78CA4, 0xC4587E],
        [0xE4FFF4, 0x86E0C0, 0x3E9C94],
        [0xF4ECFF, 0xBE9CF6, 0x7A5CB2],
    ];
    let count = if look == 0 { 7 } else { 5 };
    for n in 0..count {
        let dx = (n * 2 + 1 - count) * (SPAN - 4) / count;
        let up = string_at(dx) - 1;
        // Each has a breath of its own, and hardly one is ever dark.
        let breath = ((clock as f32 / 700.0 + n as f32 * 2.3).sin() + 1.0) * 0.5;
        let [light, body, rim] = BULBS[(n as usize + look) % 4];
        let dim = |color: u32| mix(color, if look == 1 { 0xE8A050 } else { rim }, (breath * 90.0) as i32);
        match look {
            0 => {
                pen.set(dx, up, PLUM[1]);
                pen.set(dx + 1, up, PLUM[1]);
                for (y, from, to) in [(1, 0, 1), (2, -1, 2), (3, -1, 2), (4, -1, 2), (5, 0, 1)] {
                    for x in from..=to {
                        let color = if x < 1 && (2..4).contains(&y) {
                            light
                        } else if x == 2 || y > 4 {
                            rim
                        } else {
                            body
                        };
                        pen.glow(dx + x, up - y, dim(color));
                    }
                }
            }
            1 => {
                // Moons and stars cut from paper, on threads.
                pen.set(dx, up - 1, 0xD9B07C);
                pen.set(dx, up - 2, 0xD9B07C);
                let rows: &[&str] = if n % 2 == 0 {
                    &["...l...", "..lll..", "lllllmm", ".lllmm.", ".ll.mm.", ".l...m."]
                } else {
                    &["..ll...", ".ll....", "lll....", "lll....", ".llm.m.", "..mmm.."]
                };
                stamp(pen, (dx - 3, up - 3), rows, |c| dim(if c == 'l' { 0xFFF4C0 } else { 0xF9C46A }));
            }
            _ => {
                // Jellies hang on to it with all their arms.
                stamp(pen, (dx - 2, up - 1), &[".lll.", "lllbb", "bbbbr"], |c| {
                    dim(match c {
                        'l' => light,
                        'b' => body,
                        _ => rim,
                    })
                });
                let runs = (clock / 260) as i32 + n;
                for k in 0..5 {
                    for (arm, x) in [(0, -2), (1, 0), (2, 2)] {
                        if k < 3 + (arm + n) % 3 {
                            pen.glow(
                                dx + x + (k == 2) as i32,
                                up - 4 - k,
                                dim(if (runs - k + arm) % 5 == 0 {
                                    light
                                } else if k < 2 {
                                    body
                                } else {
                                    rim
                                }),
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Rows of letters from their upper left corner.
fn stamp(pen: &mut Pen, (right, up): (i32, i32), rows: &[&str], color: impl Fn(char) -> u32) {
    for (dy, row) in rows.iter().enumerate() {
        for (dx, letter) in row.chars().enumerate().filter(|(_, letter)| *letter != '.') {
            pen.glow(right + dx as i32, up - dy as i32, color(letter));
        }
    }
}

// --- fireplaces -----------------------------------------------------------------------

/// Round field stones with dark joints, the light on their upper left.
fn stones(x: i32, y: i32, tones: &Tones) -> u32 {
    let (cx, cy) = (x.div_euclid(7), y.div_euclid(6));
    let (mut near, mut next, mut at, mut stone) = (f32::MAX, f32::MAX, (0.0, 0.0), 0);
    for gy in cy - 1..=cy + 1 {
        for gx in cx - 1..=cx + 1 {
            let r = hash(gx, gy, 644);
            let shift = gy.rem_euclid(2) * 3;
            let (dx, dy) =
                ((x - gx * 7 - shift) as f32 - (r % 4) as f32, ((y - gy * 6) as f32 - (r >> 8) as f32 % 3.0) * 1.2);
            let d = (dx * dx + dy * dy).sqrt();
            if d < near {
                (next, near, at, stone) = (near, d, (dx, dy), r >> 16);
            } else {
                next = next.min(d);
            }
        }
    }
    if next - near < 1.0 {
        return tones[0];
    }
    pick(tones, 2.5 - (at.0 + at.1) * 0.24 + (stone % 3) as f32 * 0.35)
}

const FIELD: Tones = [0x5E3A5E, 0x94648A, 0xBE8FA4, 0xDDB6B8, 0xF6DBD0];

pub fn fireplace(look: usize) -> Sprite {
    if look == 0 { stone_hearth() } else { fish_oven() }
}

/// Where the fire burns, from the foot.
fn fire_of(look: usize) -> ((i32, i32), i32, i32) {
    if look == 0 { ((0, 6), 6, 11) } else { ((0, 6), 6, 9) }
}

/// The dark inside, with the glow of embers on the logs.
fn embers(c: &mut Canvas, (x, floor): (i32, i32), half: i32, tall: i32) {
    for y in floor - tall..=floor {
        for dx in -half..=half {
            let up = (floor - y) as f32 / tall as f32;
            let across = dx as f32 / half as f32;
            if up > 0.45 && across * across + ((up - 0.45) / 0.55).powi(2) > 1.0 {
                continue;
            }
            let heat = (1.15 - up - across.abs() * 0.5).clamp(0.0, 1.0);
            c.glow(x + dx, y, mix(0x34163C, 0xB8485A, (heat * 230.0) as i32));
        }
    }
    for (from, to) in [((x - 6, floor - 1), (x + 5, floor - 3)), ((x - 5, floor - 4), (x + 6, floor - 1))] {
        c.line(from, to, PLUM[2]);
        c.line((from.0, from.1 + 1), (to.0, to.1 + 1), PLUM[0]);
    }
    for dx in [-4, -1, 2, 5] {
        c.glow(x + dx, floor, 0xFFB04C);
        c.glow(x + dx + 1, floor, 0xF07A3C);
    }
}

fn stone_hearth() -> Sprite {
    let mut c = Canvas::new(56, 80);
    let foot = (27, 73);
    for y in 4..73 {
        let half = match y {
            ..8 => 13.0,
            8..36 => 10.5 + ((y - 8) as f32 / 28.0).powi(3) * 7.0,
            _ => 20.0,
        };
        for x in (27.0 - half).round() as i32..=(27.0 + half).round() as i32 {
            let across = (x as f32 - 27.0) / half;
            let color = stones(x, y, &FIELD);
            c.set(
                x,
                y,
                if y == 4 {
                    FIELD[4]
                } else if across > 0.7 {
                    mix(color, FIELD[0], 90)
                } else {
                    color
                },
            );
        }
    }
    c.rect(15, 8, 25, 1, FIELD[0]);
    embers(&mut c, (27, 67), 12, 25);
    // A ring of flat stones around the opening.
    for n in 0..=44 {
        let a = PI * n as f32 / 44.0;
        let (x, y) = (27.0 - a.cos() * 13.6, 55.5 - a.sin() * 15.2);
        let joint = n % 5 == 0;
        c.rect(
            x as i32 - 1,
            y as i32 - 1,
            3,
            3,
            FIELD[if joint {
                1
            } else if a < 1.7 {
                4
            } else {
                3
            }],
        );
    }
    for (x, tone) in [(12, 4), (40, 3)] {
        for y in 55..68 {
            c.rect(x, y, 3, 1, FIELD[if y % 5 == 0 { 1 } else { tone }]);
        }
    }
    // The hearthstone reaches out over the floor.
    c.rect(4, 68, 47, 5, FIELD[2]);
    c.rect(4, 68, 47, 2, FIELD[4]);
    c.rect(4, 72, 47, 1, FIELD[1]);
    for x in [15, 29, 42] {
        c.rect(x, 69, 1, 4, FIELD[1]);
    }
    // The mantel, and what has collected on it.
    slab(&mut c, (3, 36), (49, 5), &HONEY, 2);
    c.rect(3, 41, 49, 1, 0x4A2A4E);
    for x in [9, 24, 37] {
        c.rect(x, 38, 5, 1, HONEY[1]);
    }
    paint(
        &mut c,
        (20, 21),
        &GOLD,
        &[('p', FUR[2]), ('q', FUR[4]), ('b', ICE[3]), ('n', PLUM[0]), ('r', CORAL[2])],
        &[
            "3444444444443",
            "4bbbbbbbbbbb2",
            "4bbpp...ppbb2",
            "4bbpppppppbb2",
            "4bbnpppppnbb2",
            "4bbpqqnqqpbb2",
            "4bbbqqqqqbbb2",
            "4brrrrrrrrrb2",
            "4bppqqqqqppb2",
            "3222222222221",
        ]
        .map(|row| row.replace('.', "b"))
        .each_ref()
        .map(String::as_str),
    );
    paint(
        &mut c,
        (6, 26),
        &CORAL,
        &[('w', CREAM[4]), ('g', MINT[2]), ('h', MINT[1])],
        &["..w.w..", ".w3w3w.", "..g.g..", "..ghg..", "...h...", ".4332..", "443332.", "433322.", ".3322..", ".2222.."],
    );
    candle(&mut c, (40, 35), (1, 6), &CREAM, 4);
    candle(&mut c, (45, 35), (2, 3), &LILAC, 6);
    // Stockings: one got a fish, one a bone.
    paint(
        &mut c,
        (5, 41),
        &CORAL,
        &[('w', CREAM[4]), ('f', ICE[3]), ('e', ICE[2])],
        &["f..f...", ".ff....", ".fe....", "wwwww..", "wwwww..", ".3332..", ".3332..", ".33322.", ".333333", "..33332"],
    );
    paint(
        &mut c,
        (43, 41),
        &MINT,
        &[('w', CREAM[4]), ('b', CREAM[4]), ('d', CREAM[2])],
        &["..bb.b.", "..bbdb.", "...b...", ".wwwww.", ".wwwww.", ".2221..", ".2221..", "222221.", "222222.", ".2222.."],
    );
    let mut it = sprite(c, foot, 0.0, 22);
    let (at, half, tall) = fire_of(0);
    flames(&mut Pen::still(&mut it.art, foot), at, half, tall, None, 645);
    for place in MANTEL {
        candle_flame(&mut Pen::still(&mut it.art, foot), place, None, 0);
    }
    it
}

/// The candles above the stone fireplace.
const MANTEL: [(i32, i32); 2] = [(13, 45), (18, 42)];

/// A tiled fish that keeps the fire in its mouth.
fn fish_oven() -> Sprite {
    let mut c = Canvas::new(60, 76);
    let foot = (29, 70);
    // A chimney between the back fins.
    for y in 4..26 {
        let bend = ((y - 4) as f32 / 22.0 * PI).sin() * 2.0;
        for x in 0..9 {
            c.set(32 + x + bend as i32, y, if y % 6 == 0 { ICE[0] } else { pick(&ICE, 3.0 - x as f32 * 0.24) });
        }
    }
    slab(&mut c, (31, 4), (11, 3), &GOLD, 2);
    // Fins at its sides rest on the floor.
    const FIN: [&str; 11] = [
        "......44", ".....434", "....4333", "...43323", "..433233", ".4332332", ".4323322", ".4323232", ".3232322",
        "..3.2.22", "......2.",
    ];
    let shade: Tones = [CORAL[0], CORAL[0], CORAL[1], CORAL[2], CORAL[2]];
    let turned = FIN.map(|row| row.chars().rev().collect::<String>());
    paint(&mut c, (1, 55), &CORAL, &[], &FIN);
    paint(&mut c, (50, 55), &shade, &[], &turned.each_ref().map(String::as_str));
    let (cx, cy) = (29.0, 47.0);
    for y in 16..70i32 {
        for x in 5..54i32 {
            let (dx, dy) = ((x as f32 - cx) / 23.0, (y as f32 - cy) / if y < 47 { 29.0 } else { 40.0 });
            if dx * dx + dy * dy > 0.996 {
                continue;
            }
            // Tiles overlap like scales; no two were fired alike.
            let row = (y + 60).div_euclid(6);
            let across = x + row % 2 * 4 + 40;
            let (sx, sy) = (across.rem_euclid(8) - 4, (y + 60).rem_euclid(6));
            let edge = sy >= 5 - (sx.abs() * sx.abs()) / 5;
            let r = hash(across.div_euclid(8), row, 646);
            let glaze = [&MINT, &ICE, &MINT, &LILAC, &ICE, &MINT][r as usize % 6];
            let shine = sx == -2 && sy == 1;
            let level = roundness(dx, dy) * 0.62 + 1.2 + shine as i32 as f32 * 1.4 - edge as i32 as f32 * 1.5;
            c.set(x, y, pick(glaze, level));
        }
    }
    // Lips of coral around the fire.
    c.ellipse(29.0, 56.0, 16.4, 13.0, CORAL[0]);
    c.ellipse(28.6, 55.6, 15.6, 12.4, CORAL[2]);
    c.ellipse(28.2, 55.0, 14.8, 11.6, CORAL[3]);
    c.ellipse(29.0, 56.4, 13.0, 10.4, CORAL[1]);
    c.rect(12, 64, 35, 6, CREAM[2]);
    embers(&mut c, (29, 64), 12, 19);
    c.rect(8, 65, 43, 5, CREAM[3]);
    c.rect(8, 65, 43, 1, CREAM[4]);
    c.rect(8, 69, 43, 1, CREAM[1]);
    for x in [18, 29, 40] {
        c.rect(x, 66, 1, 3, CREAM[1]);
    }
    // Happy, shut eyes.
    for x in [13, 38] {
        paint(&mut c, (x, 34), &PLUM, &[], &["1......1", ".1....1.", "..1111.."]);
        paint(&mut c, (x + 1, 38), &CORAL, &[], &[".222..", "2222.."]);
    }
    let mut it = sprite(c, foot, 0.0, 23);
    let (at, half, tall) = fire_of(1);
    flames(&mut Pen::still(&mut it.art, foot), at, half, tall, None, 645);
    it
}

pub fn draw_hearth(pen: &mut Pen, look: usize, clock: u32) {
    let (at, half, tall) = fire_of(look);
    flames(pen, at, half, tall, Some(clock), 645);
    for n in 0..3 {
        // Sparks that stay inside.
        let age = (clock as i32 + n * 430) % 1290;
        let r = hash(n, (clock as i32 + n * 430) / 1290, 647) as i32 & 0xFFFF;
        pen.glow(at.0 + r % 13 - 6, at.1 + 3 + age / 100, if age < 700 { 0xFFD257 } else { 0xE86A7A });
    }
    if look == 0 {
        for (n, place) in MANTEL.into_iter().enumerate() {
            candle_flame(pen, place, Some(clock), n as i32 + 60);
        }
    } else {
        steam(pen, (7, 66), clock / 2, 7);
    }
}

// --- stoves -------------------------------------------------------------------------

pub fn stove(look: usize) -> Sprite {
    if look == 0 { iron_stove() } else { tiled_stove() }
}

fn iron_stove() -> Sprite {
    let mut c = Canvas::new(40, 76);
    let foot = (18, 70);
    // The pipe with its little hat.
    for y in 9..42 {
        for x in 0..6 {
            let ring = y == 20 || y == 32;
            c.set(
                20 + x - ring as i32 + (ring && x > 3) as i32 * 2,
                y,
                pick(&SLATE, 3.4 - x as f32 * 0.5 + ring as i32 as f32 * 0.8),
            );
        }
    }
    paint(
        &mut c,
        (17, 3),
        &SLATE,
        &[],
        &["....444.....", "..44333322..", "443333222211", "...3...1....", "...3...1...."],
    );
    for x in [9.0, 27.0] {
        let side = if x < 18.0 { -1.0 } else { 1.0 };
        tube(&mut c, &SLATE, 24, |t| (x + side * (t * PI).sin() * 2.4, 62.0 + t * 7.0, 2.0 - t * 0.5));
        c.rect(x as i32 - 2, 69, 5, 2, SLATE[3]);
    }
    for y in 41..66 {
        let t = (y - 41) as f32 / 24.0;
        let half = 9.0 + (t * PI).sin() * 4.4;
        for x in (18.0 - half).round() as i32..=(18.0 + half).round() as i32 {
            let dx = (x as f32 - 18.0) / half;
            let rib = matches!(y, 44 | 62);
            c.set(x, y, pick(&SLATE, 2.8 - dx * 1.6 - t * 0.6 + rib as i32 as f32));
        }
    }
    c.ellipse(18.0, 41.0, 13.0, 4.0, SLATE[1]);
    c.ellipse(18.0, 40.0, 13.0, 3.8, SLATE[3]);
    c.ellipse(17.0, 39.6, 10.6, 2.8, SLATE[2]);
    // A door that smiles, with the fire behind it.
    c.ellipse(18.0, 54.0, 7.6, 6.8, SLATE[4]);
    c.ellipse(18.0, 54.2, 6.8, 6.0, SLATE[0]);
    for y in 49..60 {
        for x in 12..25 {
            let (dx, dy) = ((x as f32 - 18.0) / 5.8, (y as f32 - 54.4) / 5.0);
            if dx * dx + dy * dy <= 1.0 {
                c.glow(x, y, mix(0xFFD257, 0xE0563C, ((1.0 - dy) * 110.0) as i32));
            }
        }
    }
    for x in [14, 18, 22] {
        c.rect(x, 48, 1, 12, SLATE[1]);
    }
    c.rect(26, 53, 2, 3, GOLD[3]);
    // Wood for the evening, and the kettle.
    paint(
        &mut c,
        (28, 63),
        &HONEY,
        &[],
        &["...332..", "..34431.", "..33321.", ".332331.", "34434431", "33233321", ".21.221."],
    );
    paint(
        &mut c,
        (6, 26),
        &CORAL,
        &[('h', PLUM[1]), ('w', CREAM[4])],
        &[
            "...hhhhhh.....",
            "..h......h....",
            "..h..33..h....",
            ".h..2222..h...",
            "...333322.....",
            "4.33w333222...",
            "443333w3322222",
            ".433w333322.22",
            "..33333w322222",
            "..3333333222..",
            "...22222221...",
        ],
    );
    sprite(c, foot, 0.0, 14)
}

/// Warm tiles, a loaf in the oven and a pie on top.
fn tiled_stove() -> Sprite {
    let mut c = Canvas::new(46, 78);
    let foot = (22, 72);
    // Narrow above, wide below, every tile with a small picture.
    for (left, top, w, h) in [(9, 14, 27, 26), (5, 38, 35, 31)] {
        for y in 0..h {
            for x in 0..w {
                let (tx, ty) = (x % 9, y % 9);
                let joint = tx == 8 || ty == 8;
                let across = x as f32 / w as f32;
                let n = hash(x / 9 + left, y / 9 + top, 648) % 3;
                let picture = match n {
                    0 => (tx - 4).abs() + (ty - 4).abs() == 2 || (tx, ty) == (4, 4),
                    1 => matches!(
                        (tx, ty),
                        (2, 3) | (3, 2) | (4, 2) | (5, 3) | (3, 4) | (4, 4) | (2, 4) | (6, 2) | (6, 4)
                    ),
                    _ => ty == 4 + ((tx % 4) - 2).abs() - 1,
                };
                let color = if joint {
                    CREAM[1]
                } else if picture {
                    ICE[1]
                } else {
                    pick(&CREAM, 4.3 - across * 1.5 - (ty > 6) as i32 as f32 * 0.4)
                };
                c.set(left + x, top + y, color);
            }
        }
    }
    slab(&mut c, (7, 11), (31, 4), &MINT, 2);
    slab(&mut c, (3, 38), (39, 4), &MINT, 2);
    c.rect(5, 42, 35, 1, CREAM[0]);
    slab(&mut c, (3, 68), (39, 5), &MINT, 1);
    // A crown of leaves, and a pie that cools up here.
    paint(
        &mut c,
        (11, 3),
        &APRICOT,
        &[('c', CREAM[4]), ('d', CREAM[2]), ('j', CORAL[1])],
        &[
            "........................",
            ".....3443443432.........",
            "...4334j3443j34322......",
            "..34j33443j3443j3322....",
            "..c4cc4cc4cc3c3cc3cd....",
            "...ccccccccccccccdd.....",
            "....cccccccccccddd......",
            ".....ddddddddddd........",
        ],
    );
    // The oven with a loaf in it, then the fire.
    let arch = |c: &mut Canvas, x: i32, floor: i32, half: i32, tall: i32| {
        for y in 0..=tall {
            let round = ((tall - y) as f32 / (half as f32 * 0.9)).min(1.0);
            let wide = (half as f32 * (1.0 - (1.0 - round).powi(2)).sqrt()) as i32;
            c.rect(x - wide - 1, floor - y, wide * 2 + 3, 1, MINT[if y > tall - 3 { 3 } else { 2 }]);
            c.rect(x - wide + 1, floor - y, (wide * 2 - 1).max(0), 1, 0x3E1C40);
        }
    };
    arch(&mut c, 22, 35, 8, 13);
    for y in 26..36 {
        for x in 16..29 {
            if c.get(x, y) & 0xFF_FFFF == 0x3E1C40 {
                c.glow(x, y, mix(0x3E1C40, 0xC2583E, (y - 25) * 18));
            }
        }
    }
    puff(&mut c, (22.0, 32.5), (6.0, 3.4), &APRICOT, -0.2);
    for x in [19, 22, 25] {
        c.line((x, 30), (x - 1, 32), APRICOT[4]);
    }
    arch(&mut c, 22, 64, 9, 17);
    let mut it = sprite(c, foot, 0.0, 19);
    embers(&mut it.art, (22, 64), 7, 14);
    flames(&mut Pen::still(&mut it.art, foot), STOVE_FIRE, 4, 6, None, 649);
    it
}

const STOVE_FIRE: (i32, i32) = (0, 11);

pub fn draw_stove_life(pen: &mut Pen, look: usize, clock: u32) {
    if look == 1 {
        flames(pen, STOVE_FIRE, 4, 6, Some(clock), 649);
        steam(pen, (-2, 68), clock, 2);
        return;
    }
    // The light behind the bars moves, and the kettle sings.
    for n in 0..5 {
        let r = hash(n, clock as i32 / 160, 650);
        let (dx, up) = ([-3, -1, 1, 3, 5][n as usize] - 1, 12 + (r % 5) as i32);
        pen.glow(dx, up, 0xFFF2B4);
        pen.glow(dx, up - 1, 0xFFD257);
    }
    steam(pen, (-14, 41), clock, 3);
}
