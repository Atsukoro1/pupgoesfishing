//! The gardener: a very old tortoise. What grew on his shell was never
//! planted; he just stood still for long enough.

use super::Pose;
use super::brush::{BLACK, WHITE, arm, chin, mouth, part, rows};
use crate::art_props::{MINT, PLUM, Tones, clouds, pick, roundness, tube};
use crate::canvas::{Canvas, LIT, shade};

const W: i32 = 58;
const H: i32 = 55;
const SKIN: u32 = 0xA9B682;
const PALE: u32 = 0xE9E3B8;
const STRAW: u32 = 0xEBC06A;
const BAND: u32 = 0xD0685E;
const BROW: u32 = 0xF6F1E6;
const SHELL: Tones = [0x54392F, 0x7A5040, 0xA06C4C, 0xC48E5C, 0xE2B87C];

pub fn draw(pose: Pose) -> Canvas {
    let mut c = Canvas::new(W, H);
    // He never hurries: his head comes out of the shell a little, or goes in.
    let up = match pose {
        Pose::Happy | Pose::TalkB => 1,
        Pose::Busy0 | Pose::Busy1 => -1,
        _ => 0,
    };
    let (hx, hy) = (16, 29 - up);
    shell(&mut c, pose);
    body(&mut c);
    chin(&mut c, hx + 3..hx + 15, hy + 13);
    head(&mut c, (hx, hy), pose);
    hat(&mut c, (hx, hy));
    arms(&mut c, pose);
    c
}

fn shell(c: &mut Canvas, pose: Pose) {
    // The tree first, its foot is behind the grass.
    let sway = (pose == Pose::Happy) as i32 as f32;
    part(c, true, |c| {
        tube(c, &PLUM, 30, |t| (45.0 + (t * 3.0).sin() * 1.2, 27.0 - t * 14.0, 1.4));
        let leaves = [(41.5 + sway, 12.0, 4.4), (49.0 + sway, 12.5, 4.4), (45.0 + sway, 8.0, 4.8), (45.5 + sway, 14.0, 4.0)];
        clouds(c, &leaves, &MINT, 871);
    });
    for (x, y) in [(42, 10), (49, 14), (47, 7), (44, 14)] {
        c.set(x + sway as i32, y, 0xF58A7A);
        c.set(x + 1 + sway as i32, y, 0xFFC0A0);
    }
    part(c, true, |c| {
        for (x, y) in (14..53).flat_map(|y| (8..60).map(move |x| (x, y))) {
            let (dx, dy) = ((x as f32 - 34.0) / 19.0, (y as f32 - 36.5) / 15.0);
            if dx * dx + dy * dy <= 1.0 {
                // Six-sided plates, each with a light middle, and a rim of small ones.
                let d = (dx * dx + dy * dy).sqrt();
                let level = if d > 0.86 {
                    let along = (dy.atan2(dx) * 4.1).rem_euclid(1.0);
                    roundness(dx, dy) * 0.5 + 2.2 - (along < 0.2) as i32 as f32 * 1.6
                } else {
                    let (px, py) = (x as f32 - 43.5, y as f32 - 36.0);
                    // The nearest middle of a honeycomb and the one after it.
                    let (mut a, mut b) = (99.0f32, 99.0f32);
                    for (q, r) in (-3..=3).flat_map(|r| (-3..=3).map(move |q| (q, r))) {
                        let (hx, hy) = (q as f32 * 10.0 + (r & 1) as f32 * 5.0, r as f32 * 8.6);
                        let far = ((px - hx).powi(2) + (py - hy).powi(2)).sqrt();
                        if far < a { (a, b) = (far, a) } else { b = b.min(far) }
                    }
                    roundness(dx, dy) * 0.8 + 0.5 - (b - a < 1.3) as i32 as f32 * 1.5 + (a < 2.4) as i32 as f32 * 0.8
                        - (d > 0.8) as i32 as f32 * 1.4
                };
                c.set(x, y, pick(&SHELL, level.max(0.0)));
            }
        }
    });
    // Moss and grass over its back.
    part(c, true, |c| {
        for x in 17..52 {
            let dx = (x as f32 - 34.0) / 19.0;
            let top = 36.5 - (1.0 - dx * dx).max(0.0).sqrt() * 15.0;
            let long = 3 + [0, 1, 2, 1, 0, 2, 3, 1][x as usize % 8] + (x > 38) as i32;
            for k in -1..long {
                let tone = if k < 1 { 3 } else if k == long - 1 { 1 } else { 2 };
                c.set(x, top as i32 + k, MINT[tone]);
            }
        }
    });
    for (x, y, color) in [(19, 28, 0xFFF3DC), (24, 23, 0xF6A8B4), (50, 29, 0xFFF3DC), (40, 23, 0xFFDC86), (47, 26, 0xF6A8B4)] {
        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            c.set(x + dx, y + dy, color);
        }
        c.set(x, y, 0xF2A83C);
    }
    // A lantern on a bent stick.
    part(c, true, |c| {
        c.line((34, 21), (34, 9), PLUM[2]);
        c.line((33, 8), (29, 8), PLUM[2]);
    });
    part(c, true, |c| {
        rows(c, (27, 10), &[('P', PLUM[2])], &[".PPP.", "P...P", "P...P", "P...P", ".PPP."]);
    });
    for (x, y, color) in [(28, 11, 0xFFD98A), (29, 11, 0xFFF2C2), (30, 11, 0xFFD98A), (28, 12, 0xFFF2C2), (29, 12, 0xFFFCE8), (30, 12, 0xFFE3A0), (28, 13, 0xFFC163), (29, 13, 0xFFE094), (30, 13, 0xFFC163)] {
        c.glow(x, y, LIT | color);
    }
}

fn body(c: &mut Canvas) {
    for x in [18, 28] {
        part(c, true, |c| {
            c.rect(x, 48, 6, 6, SKIN);
            for k in 0..3 {
                c.set(x + k * 2, 53, PALE);
            }
        });
    }
    part(c, true, |c| {
        let inks = [('S', SKIN), ('P', PALE), ('p', shade(PALE, 86)), ('E', SHELL[3]), ('e', SHELL[2])];
        rows(c, (17, 40), &inks, &[
            "...PPPPPPPPPP...",
            "..EPPPPPPPPPPE..",
            ".EEPPPPPPPPPPEE.",
            ".EEppppppppppEE.",
            ".EEPPPPPPPPPPEE.",
            ".EEPPPPPPPPPPEE.",
            ".EEppppppppppEE.",
            "..EPPPPPPPPPPE..",
            "..EEPPPPPPPPEE..",
            "...EEEEEEEEEE...",
        ]);
    });
}

fn head(c: &mut Canvas, (x, y): (i32, i32), pose: Pose) {
    part(c, true, |c| {
        let inks = [('M', SKIN), ('h', shade(SKIN, 120)), ('L', PALE), ('w', shade(SKIN, 84)), ('n', shade(PALE, 60))];
        rows(c, (x, y), &inks, &[
            "....MMMMMMMMMM....",
            "..MMMMMMMMMMMMMM..",
            ".MMhhMMMMMMMMMMMM.",
            ".MhMMMMMMMMMMMMMM.",
            "MMMMMMMMMMMMMMMMMM",
            "MMMMMMMMMMMMMMMMMM",
            "MMMMMMMLLLLMMMMMMM",
            "MwwMMLLLnLnLLMMwwM",
            "MMMMLLLLLLLLLLMMMM",
            ".MMLLLLLLLLLLLLMM.",
            ".MMLLLLLLLLLLLLMM.",
            "..MMLLLLLLLLLLMM..",
            "....MMMMMMMMMM....",
        ]);
    });
    // Heavy lids; he has seen everything and likes it still.
    for (at, left) in [(x + 2, true), (x + 12, false)] {
        let inks = [('K', BLACK), ('W', WHITE), ('D', shade(SKIN, 72)), ('C', 0x6A7A4A), ('B', BROW), ('b', shade(BROW, 88))];
        let eye: &[&str] = match pose {
            Pose::Blink => &["....", "....", "DDDD"],
            Pose::Happy => &["....", ".KK.", "K..K"],
            Pose::Busy0 | Pose::Busy1 => &["....", "DDDD", ".KC."],
            _ => &["DDDD", ".WK.", ".KC."],
        };
        rows(c, (at, y + 4), &inks, eye);
        let brow: [&str; 2] = if left { [".BBB.", "BBbbB"] } else { [".BBB.", "BbbBB"] };
        let high = matches!(pose, Pose::Happy | Pose::TalkB) as i32;
        rows(c, (at - if left { 1 } else { 0 }, y + 2 - high), &inks, &brow);
    }
    if matches!(pose, Pose::Idle | Pose::Blink | Pose::Busy0 | Pose::Busy1) {
        rows(c, (x + 5, y + 8), &[('m', shade(PALE, 62))], &["m......m", ".mmmmmm."]);
    } else {
        mouth(c, (x + 8, y + 8), 0, pose);
    }
    // A thin white beard.
    let open = (pose == Pose::TalkB) as i32;
    part(c, true, |c| rows(c, (x + 6, y + 12 + open), &[('B', BROW), ('b', shade(BROW, 86))], &[".BBBb.", "..Bb.."]));
}

fn hat(c: &mut Canvas, (x, y): (i32, i32)) {
    part(c, true, |c| {
        let inks = [('S', STRAW), ('s', shade(STRAW, 84)), ('h', shade(STRAW, 130)), ('R', BAND), ('r', shade(BAND, 82))];
        rows(c, (x - 5, y - 7), &inks, &[
            ".........hhhhhSSSSS.........",
            "........hhSSsSSSsSSS........",
            "........hSSSSSSSSSSs........",
            "........RRRRRRRRRRrr........",
            "...hhhhhRRRRRRRRRRrrSSSSS...",
            ".hhhSSsSSSSSSSSSSSSSSSsSSSS.",
            "hSSsSSSSsSSSSsSSSSsSSSSsSSSs",
            ".sssssSSSSSSSSSSSSSSSSssss..",
        ]);
    });
}

fn arms(c: &mut Canvas, pose: Pose) {
    if let Pose::Busy0 | Pose::Busy1 = pose {
        // A seedling in one hand, and a can to water it in the other.
        let tips = pose == Pose::Busy1;
        part(c, true, |c| {
            let inks = [('P', 0xC8705A), ('p', shade(0xC8705A, 78)), ('G', MINT[3]), ('g', MINT[2])];
            rows(c, (12, 39), &inks, &[".G.g.", "GGgG.", "..g..", "PPPPp", "PPPpp", ".PPp."]);
        });
        part(c, true, |c| {
            let inks = [('B', 0x6E9CC0), ('b', 0xA9CDE0), ('d', 0x4B7399)];
            rows(c, (20, 42), &inks, if tips {
                &["....bbBdd.", "...bBBBBdd", "b.bBBBBd.d", "bbbBBBd.d.", "bb..Bddd.."]
            } else {
                &["....dddd..", "b..bbBBd.d", "bb.bBBBd.d", ".bbBBBBdd.", "...BBBBd.."]
            });
        });
        if tips {
            for (x, y) in [(18, 42), (19, 44), (17, 40)] {
                c.set(x, y, 0xC9ECF4);
            }
        }
        part(c, true, |c| c.rect(12, 45, 5, 3, SKIN));
        part(c, true, |c| {
            c.rect(31, 42, 3, 3, SKIN);
            c.rect(29, 43, 3, 3, SKIN);
        });
        return;
    }
    let wave = match pose {
        Pose::Happy => 2,
        Pose::TalkB => 1,
        _ => 0,
    };
    arm(c, (14, 42), SKIN, SKIN, true);
    if wave == 0 {
        arm(c, (32, 42), SKIN, SKIN, false);
    } else {
        part(c, true, |c| {
            c.rect(31, 43, 4, 3, SKIN);
            c.rect(33, 42 - wave, 4, 4, SKIN);
            c.rect(34, 38 - wave * 2, 3, 5, SKIN);
        });
    }
}
