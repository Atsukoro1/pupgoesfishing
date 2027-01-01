//! The machine: what carries the railway, and what the railway sets going.

use super::kit::*;
use crate::art_props::Tones;
use crate::art_toys::{self, Moment};
use crate::canvas::{Canvas, shade};
use pup_shared::map::hash;
use pup_shared::toys::State;
use std::sync::OnceLock;

/// A book that lies: its back towards us.
fn book(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    for (px, py) in cells(x, y, w, h) {
        let k = py - y;
        let band = px == x + 4 || px == x + w - 5;
        let level = if k == 0 { 2.9 } else if k == h - 1 { 0.9 } else { 2.0 - k as f32 / h as f32 * 0.6 };
        c.set(px, py, if band && k > 0 && k < h - 1 { BRASS[1] } else { tone(tones, level - (px > x + w - 3) as i32 as f32 * 0.8, px, py) });
    }
}

/// A book that shows its pages.
fn pages(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    for (px, py) in cells(x, y, w, h) {
        let k = py - y;
        let edge = k == 0 || k == h - 1 || px == x;
        c.set(px, py, if edge { tone(tones, if k == 0 { 3.2 } else { 1.8 }, px, py) } else { CREAM[if k % 2 == 0 { 2 } else { 1 }] });
    }
}

/// What the bridge stands on.
pub fn piers(c: &mut Canvas) {
    let foot = 121;
    // A pile of books and a tin of paint.
    part(c, |c| {
        drum(c, 118.0, (88.0, 99.0), (9.0, 2.5), |_, v| if v > 0.25 && v < 0.75 { (RED, 0.0) } else { (STEEL, 0.0) }, &STEEL);
    });
    for (n, (w, h, tones)) in [(26, 6, &PLUM), (22, 5, &TEAL), (28, 7, &RED)].into_iter().enumerate() {
        let y = foot - [20, 14, 9][n];
        part(c, |c| book(c, (118 - w / 2 + n as i32, y), (w, h), tones));
    }
    // Pencils, tied together.
    for x in [186, 192, 198] {
        part(c, |c| pencil(c, x, 86, foot, [&RED, &YELLOW, &TEAL][((x - 186) / 6) as usize]));
    }
    c.rect(184, 99, 17, 3, CREAM[2]);
    c.rect(184, 101, 17, 1, CREAM[1]);
}

fn pencil(c: &mut Canvas, x: i32, top: i32, foot: i32, tones: &Tones) {
    for y in top..foot {
        let point = y - foot + 7;
        let half = if point > 0 { 2 - point / 3 } else { 2 };
        for dx in -half..=half {
            let level = [3.3, 2.8, 2.3, 1.7, 1.2][(dx + 2) as usize];
            let color = if point > 4 { DARK } else if point > 0 { tone(&RULER, level, x + dx, y) } else { tones[level as usize] };
            c.set(x + dx, y, color);
        }
    }
}

/// Rulers from pile to pile; the line lies on them.
pub fn bridge(c: &mut Canvas) {
    const Y: i32 = 79;
    let spans: [(i32, i32, i32, &Tones); 4] =
        [(62, 78, 0, &RULER), (132, 66, 1, &RED), (192, 70, 0, &RULER), (256, 72, 1, &TEAL)];
    // It throws a shadow on the wall.
    for (x, y) in cells(66, Y + 7, 256, 8) {
        dim(c, x, y, 130 - (y - Y - 7) * 12);
    }
    for (x, w, lift, tones) in spans {
        part(c, |c| {
            for (px, py) in cells(x, Y - 9 + lift, w, 16) {
                let k = (py - Y + 7 - lift).max(0);
                let n = px - x;
                let mark = k > 7 && n % 4 == 1 && k - 8 < if n % 20 == 1 { 4 } else { 2 };
                let level = if k < 7 { 3.0 } else if k == 7 { 3.9 } else if k == 13 { 1.2 } else { 2.5 };
                let end = n == w - 1 || n == 0;
                c.set(px, py, if mark { shade(tones[0], 80) } else { tone(tones, level - end as i32 as f32 * 0.8, px, py) });
            }
        });
        for sx in [x + 4, x + w - 5] {
            c.set(sx, Y + 4 + lift, STEEL[4]);
            c.set(sx + 1, Y + 4 + lift, STEEL[1]);
        }
    }
}

/// The way down on the right: thick books in piles, like stairs.
pub fn books(c: &mut Canvas) {
    // Where each pile stands, how wide it is, and its books from below.
    type Pile<'a> = (i32, i32, &'a [(i32, &'a Tones)]);
    let steps: [Pile; 5] = [
        (130, 38, &[(12, &PLUM), (9, &NIGHT), (10, &COCOA), (11, &PLUM)]),
        (143, 36, &[(9, &NIGHT), (11, &RED), (12, &ROOF)]),
        (157, 38, &[(10, &ROOF), (11, &TEAL)]),
        (171, 40, &[(11, &PLUM)]),
        (184, 36, &[(4, &NIGHT)]),
    ];
    for (n, (ground, w, pile)) in steps.into_iter().enumerate() {
        let mut y = ground;
        for (k, &(h, tones)) in pile.iter().enumerate() {
            let shift = ((n * 3 + k * 5) % 5) as i32 - 2;
            y -= h;
            let left = 349 - w / 2 + shift;
            part(c, |c| {
                if k + 1 == pile.len() {
                    // The cover of the topmost, seen from above.
                    for (x, py) in cells(left, y - 10, w, 11) {
                        c.set(x, py, tone(tones, if py == y - 10 { 2.7 } else { 2.0 }, x, py));
                    }
                }
                if (n + k) % 3 == 1 { pages(c, (left, y), (w, h), tones) } else { book(c, (left, y), (w, h), tones) }
            });
        }
    }
}

/// A biscuit tin with a hole for the train.
pub fn tin() -> Canvas {
    made(48, 52, |c| {
        drum(c, 24.0, (14.0, 39.0), (21.0, 9.0), |dx, v| {
            if !(0.12..0.9).contains(&v) {
                return (BRASS, 0.0);
            }
            let wave = ((dx.asin() * 9.0).sin() * 0.1 + 0.5 - v).abs() < 0.07;
            (if wave { CREAM } else { NIGHT }, 0.3)
        }, &NIGHT);
        // The lid has a rim.
        hoop(c, (24.0, 13.5), (21.5, 9.5), 2.5, &BRASS);
        // The hole, cut with tin snips.
        for (x, y) in cells(14, 24, 21, 26) {
            let (dx, dy) = ((x as f32 + 0.5 - 24.0) / 9.5, (y as f32 + 0.5 - 36.0) / 11.0);
            let jag = (hash(x / 2, y / 3, 92) % 3) as f32 * 0.03;
            if dx.abs() < 1.0 + jag && (dy > 0.0 || dx * dx + dy * dy < 1.0 + jag) {
                let edge = dx.abs() > 0.86 || dy < 0.0 && dx * dx + dy * dy > 0.78;
                c.set(x, y, if edge { STEEL[if dx < 0.0 { 1 } else { 3 }] } else { shade(DARK, 70) });
            }
        }
    })
}

const HUB: P = (30.0, 30.0);

/// The fork of a bicycle that holds the wheel, and the spoon it fills from.
pub fn fork() -> Canvas {
    made(60, 62, |c| {
        rod_of(c, &[(30.0, 26.0), (26.0, 44.0), (20.0, 60.0)], 1.7, &RED);
        rod_of(c, &[(30.0, 26.0), (35.0, 44.0), (41.0, 60.0)], 1.7, &RED);
        ball(c, (30.5, 26.0), (3.4, 3.4), &BRASS, 0.3);
    })
}

/// A wheel with spoons on its rim, turned by `turn` of the way to the next.
fn wheel(turn: f32) -> Canvas {
    made(62, 62, |c| {
        let on = |a: f32, r: f32| (HUB.0 + a.cos() * r, HUB.1 + a.sin() * r);
        let step = std::f32::consts::TAU / 8.0;
        for n in 0..16 {
            let a = (n as f32 / 2.0 + turn) * step;
            let (p, q) = (on(a + 0.25, 2.0), on(a, 22.0));
            c.line((p.0 as i32, p.1 as i32), (q.0 as i32, q.1 as i32), STEEL[3]);
        }
        hoop(c, HUB, (23.5, 23.5), 2.6, &STEEL);
        for n in 0..8 {
            let a = (n as f32 + turn) * step;
            let (p, q) = (on(a, 22.0), on(a + 0.1, 27.0));
            rod(c, p, q, 1.1, &STEEL);
            // On the way up every spoon carries a marble.
            let up = a.rem_euclid(std::f32::consts::TAU);
            if up > 1.7 && up < 5.9 {
                let m = on(a + 0.13, 26.5);
                ball(c, m, (2.6, 2.6), if n % 2 == 0 { &RED } else { &YELLOW }, 0.6);
            } else {
                let m = on(a + 0.1, 26.5);
                ball(c, m, (2.4, 2.0), &STEEL, 0.5);
            }
        }
        ball(c, HUB, (4.0, 4.0), &BRASS, 0.2);
    })
}

/// Half a pipe down from the wheel, and a long spoon back to it. Between them
/// the marbles fall through a game for two.
pub fn gutters() -> Canvas {
    made(60, 52, |c| {
        part(c, |c| rod(c, (4.0, 5.0), (38.0, 15.0), 2.2, &BRASS));
        part(c, |c| rod(c, (10.0, 7.0), (10.0, 46.0), 1.2, &TIMBER));
        let mut state = State::new(2).unwrap();
        if let State::Table(table) = &mut state {
            for column in [3, 2, 3, 4, 3, 1, 4, 2, 5, 0, 4] {
                table.board.play(column, 0, 0);
            }
        }
        let art = art_toys::draw(&state, Moment::default());
        c.draw(&art, 18, 12, false);
    })
}

/// The box that plays when the train goes by: pins on a roller, and a comb.
pub fn music_box() -> Canvas {
    made(64, 40, |c| {
        // The lid is open.
        part(c, |c| {
            for (x, y) in cells(5, 1, 54, 13) {
                let edge = !(8..56).contains(&x) || y < 4;
                let quilt = (x + y) % 8 == 0 || (x - y).rem_euclid(8) == 0;
                c.set(x, y, if edge { tone(&OAK, 2.9 - (y > 2) as i32 as f32 * 0.6, x, y) } else { tone(&RED, 2.0 - quilt as i32 as f32 * 0.8, x, y) });
            }
        });
        part(c, |c| {
            // One looks into it from above.
            c.rect(4, 12, 56, 12, 0x3A1E34);
            for x in [4, 57] {
                c.rect(x, 12, 3, 12, OAK[2]);
            }
            board(c, (3, 23), (58, 16), &OAK);
            c.rect(3, 23, 58, 2, OAK[4]);
            // Old inlay: a wave of brass.
            for x in 10..54 {
                let y = 31 + ((x as f32 * 0.45).sin() * 2.6) as i32;
                c.rect(x, y, 1, 2, BRASS[if x % 7 < 4 { 3 } else { 2 }]);
            }
            for x in [3, 56] {
                c.rect(x, 25, 5, 2, BRASS[2]);
                c.rect(x, 36, 5, 2, BRASS[1]);
            }
        });
        // The comb.
        for x in (12..50).step_by(2) {
            c.rect(x, 20, 1, 3, STEEL[3]);
        }
        c.rect(11, 21, 40, 2, STEEL[2]);
    })
}

/// The roller with its pins; it turns only for the train.
fn roller(turn: i32) -> Canvas {
    made(44, 12, |c| {
        for (x, y) in cells(1, 1, 42, 9) {
            let k = (y as f32 - 5.0) / 4.5;
            let row = y + turn;
            let pin = hash(x / 2, row.rem_euclid(24), 95) % 7 == 0 && x % 2 == 0;
            let end = !(3..41).contains(&x);
            let level = 2.9 - k * 1.3 - k.abs() * 0.7;
            c.set(x, y, if end { tone(&STEEL, level, x, y) } else if pin { BRASS[4] } else { tone(&BRASS, level, x, y) });
        }
    })
}

/// What turns and rolls.
pub fn moving(ms: u32) -> Vec<(Canvas, i32, i32)> {
    const STEP: u32 = 1600;
    let turn = (ms % STEP) as f32 / STEP as f32;
    static TURNS: OnceLock<[Canvas; 8]> = OnceLock::new();
    let turns = TURNS.get_or_init(|| std::array::from_fn(|n| wheel(n as f32 / 8.0)));
    let mut all = vec![(turns[(turn * 8.0) as usize % 8].clone(), 262 - 30, 125)];
    // A marble on its way.
    for k in 0..2u32 {
        let t = ((ms % STEP) + k * STEP) as f32 / (2 * STEP) as f32;
        let at = if t < 0.75 {
            (276.0 + t / 0.75 * 36.0, 82.0 + t / 0.75 * 11.0)
        } else {
            (313.0, 93.0 + (t - 0.75) * 40.0)
        };
        let m = made(7, 7, |c| ball(c, (3.5, 3.5), (2.5, 2.5), if k == 0 { &RED } else { &YELLOW }, 0.6));
        all.push(super::rails::standing(&m, at.0 as i32 - 3, at.1 as i32 - 3, 134));
    }
    // The train has touched the lever: a song, as long as it can be heard.
    let plays = super::rails::near_box(ms);
    let turn = if plays { (ms / 140) as i32 } else { 0 };
    all.push(super::rails::standing(&roller(turn), 53 - 22, 240 - 29, 241));
    if plays {
        for n in 0..3u32 {
            let age = ((ms + n * 700) % 2100) as f32 / 2100.0;
            let note = made(9, 10, |c| {
                let ink = [&YELLOW, &TEAL, &RED][n as usize][3];
                rows(c, (1, 1), &[('n', ink)], &["..nnnn", "..n..n", "..n..n", "..n..n", "nnn.nn", "nn..nn"]);
            });
            if age < 0.8 || ms / 90 % 2 == 0 {
                let x = 40.0 + n as f32 * 9.0 + (age * 7.0 + n as f32).sin() * 4.0;
                all.push(super::rails::standing(&note, x as i32, (192.0 - age * 26.0) as i32, 241));
            }
        }
    }
    all
}
