//! Maple, the tea lady: a red panda with the softest tail of the harbour. She
//! lies on the branch above her table and pours from up there, and whoever
//! sits below gets the tip of her tail on the nose.

use super::Pose;
use super::brush::{BLACK, BLUSH, WHITE, chin, mouth, part, rows, without_top};
use crate::canvas::{Canvas, bayer, shade};

const W: i32 = 108;
/// From her ears down to the floor below the table.
const H: i32 = 150;
const FUR: u32 = 0xD0623C;
const PALE: u32 = 0xFFF1E2;
const DARK: u32 = 0x5A2F3A;
const RINGS: u32 = 0xEFA062;
const SEA: u32 = 0x6FAFA4;
const POT: u32 = 0x86C6BA;
const TEA: u32 = 0xC9783C;
/// The tea falls into the cup that stands here.
const CUP: (i32, i32) = (18, 107);

pub fn draw(pose: Pose) -> Canvas {
    let mut c = Canvas::new(W, H);
    let pours = matches!(pose, Pose::Busy0 | Pose::Busy1);
    let up = matches!(pose, Pose::Happy | Pose::TalkB) as i32;
    tail(&mut c, pose);
    body(&mut c);
    far_arm(&mut c, pose);
    pouring_arm(&mut c, pours);
    let (hx, hy) = (32, 15 - up + pours as i32);
    let mut own = Canvas::new(W, H);
    ears(&mut own, (hx, hy));
    head(&mut own, (hx, hy), pose);
    own.outline();
    c.draw(&own, 0, 0, false);
    chin(&mut c, hx + 3..hx + 17, hy + 15);
    if pours {
        stream(&mut c, pose == Pose::Busy1);
    }
    without_top(c, 7)
}

/// Discs along a path, each point with its half width.
fn along(path: &[(f32, f32, f32)], mut dab: impl FnMut(f32, f32, f32, f32)) {
    for n in 0..=160 {
        let t = n as f32 / 160.0;
        let at = t * (path.len() - 1) as f32;
        let k = (at as usize).min(path.len() - 2);
        let u = at - k as f32;
        let get = |i: i32| path[(k as i32 + i).clamp(0, path.len() as i32 - 1) as usize];
        let (o, a, b, d) = (get(-1), get(0), get(1), get(2));
        let mix = |o: f32, a: f32, b: f32, d: f32| {
            0.5 * (2.0 * a + (b - o) * u + (2.0 * o - 5.0 * a + 4.0 * b - d) * u * u + (3.0 * a - o - 3.0 * b + d) * u * u * u)
        };
        dab(mix(o.0, a.0, b.0, d.0), mix(o.1, a.1, b.1, d.1), a.2 + (b.2 - a.2) * u, t);
    }
}

/// It hangs down from the branch and is never quite still.
fn tail(c: &mut Canvas, pose: Pose) {
    let sway = match pose {
        Pose::Happy => 4.0,
        Pose::Busy1 | Pose::TalkB => 2.0,
        Pose::Busy0 => -1.0,
        _ => 0.0,
    };
    let path = [
        (84.0, 27.0, 4.0), (93.0, 29.0, 5.2), (97.5, 38.0, 6.2), (96.0, 50.0, 7.0), (92.0, 62.0, 7.2), (91.0, 73.0, 6.4),
        (94.0, 82.0, 4.4), (98.5, 87.0, 2.0),
    ];
    let mut own = Canvas::new(W, H);
    along(&path, |x, y, r, t| {
        let x = x + sway * t * t;
        let ring = ((t * 11.0) as i32) % 2 == 0;
        let color = if t > 0.86 { DARK } else if ring { FUR } else { RINGS };
        for py in (y - r) as i32..=(y + r) as i32 + 1 {
            for px in (x - r) as i32..=(x + r) as i32 + 1 {
                let (dx, dy) = ((px as f32 - x) / r, (py as f32 - y) / r);
                if dx * dx + dy * dy <= 1.0 {
                    // Light from the left, and fur that ends in tips.
                    let level = -dx * 1.5 - dy * 0.3 + (bayer(px, py) as f32 - 8.0) / 22.0;
                    let light = if level > 0.85 { 120 } else if level < -0.95 { 66 } else if level < -0.35 { 84 } else { 100 };
                    own.set(px, py, shade(color, light));
                }
            }
        }
    });
    own.outline();
    c.draw(&own, 0, 0, false);
}

/// She does not sit on the branch, she has melted over it.
fn body(c: &mut Canvas) {
    let mut own = Canvas::new(W, H);
    along(&[(52.0, 27.0, 7.6), (60.0, 26.5, 8.6), (70.0, 26.0, 9.2), (80.0, 26.0, 10.4), (86.0, 28.5, 8.6)], |x, y, r, _| {
        own.ellipse(x, y, r, r, FUR);
    });
    // The belly hangs over, in tufts.
    for x in 50..92 {
        let low = 35 + ((x as f32 * 0.9).sin() * 1.3 + ((x - 50) as f32 / 42.0 * 3.14).sin() * 4.0) as i32;
        own.rect(x, 30, 1, low - 30, FUR);
    }
    let shape = own.clone();
    for y in 0..46 {
        for x in 40..100 {
            if !shape.solid(x, y) {
                continue;
            }
            let top = (0..y).rev().take_while(|py| shape.solid(x, *py)).count() as i32;
            let tuft = ((x * 7 + y) % 5) as f32 * 0.3;
            let down = top as f32 + (bayer(x, y) as f32 - 8.0) / 12.0 + tuft;
            own.set(x, y, match down {
                d if d < 1.6 => shade(FUR, 126),
                d if d < 5.0 => shade(FUR, 110),
                d if d < 11.0 => FUR,
                d if d < 14.5 => shade(FUR, 78),
                d if d < 16.5 => shade(FUR, 58),
                _ => DARK,
            });
        }
    }
    own.outline();
    c.draw(&own, 0, 0, false);
    // Some of the fur on her back never lies flat.
    for (x, y) in [(60, 19), (66, 20), (71, 18), (64, 25), (70, 24), (59, 26)] {
        c.line((x, y), (x + 2, y + 1), shade(FUR, 128));
        c.set(x + 3, y + 1, shade(FUR, 86));
    }
    // A kerchief, and its knot at her neck.
    part(c, true, |c| {
        for y in 18..35 {
            let x = 52 + (y - 18) / 7;
            c.rect(x, y, 4, 1, if (y - 18) % 5 == 2 { shade(PALE, 92) } else if y < 24 { shade(SEA, 122) } else { SEA });
        }
        rows(c, (54, 13), &[('S', SEA), ('s', shade(SEA, 74)), ('h', shade(SEA, 134))], &[".hSS..", "hSSSS.", "SSs.hS", ".SSSSs", "...Ss."]);
    });
    // One hind leg is tucked in, with the sole of its foot on the blanket.
    part(c, true, |c| {
        c.ellipse(73.0, 38.0, 6.8, 3.2, DARK);
        c.rect(67, 36, 5, 1, shade(DARK, 134));
        for x in [67, 69, 71] {
            c.set(x, 39, shade(DARK, 60));
        }
        c.ellipse(81.0, 30.5, 8.6, 8.0, FUR);
        c.ellipse(78.5, 27.0, 5.0, 3.8, shade(FUR, 116));
        for (x, y) in [(75, 37), (78, 38), (81, 38), (84, 38), (87, 36)] {
            c.rect(x, y, 1, 2, FUR);
        }
    });
}

fn far_arm(c: &mut Canvas, pose: Pose) {
    part(c, true, |c| {
        let path = match pose {
            // It waves from up there.
            Pose::TalkB => [(58.0, 31.0, 4.6), (62.0, 39.0, 4.0), (67.0, 42.0, 4.2)],
            Pose::Happy => [(58.0, 31.0, 4.6), (60.0, 41.0, 4.0), (60.0, 48.0, 4.2)],
            // Or is a pillow for her chin.
            _ => [(59.0, 32.0, 4.6), (55.0, 36.0, 4.0), (47.0, 36.5, 4.0)],
        };
        along(&path, |x, y, r, _| c.ellipse(x, y, r, r * 0.95, DARK));
        let (x, y, _) = path[2];
        c.rect(x as i32 - 3, y as i32 - 2, 4, 1, shade(DARK, 130));
    });
}

fn ears(c: &mut Canvas, (x, y): (i32, i32)) {
    const EAR: [&str; 8] = ["PP.....", "PPPP...", "PDDPPP.", "PDDDPPF", "PPDDDFF", "PPPDFFF", ".PPFFFF", "..FFFFF"];
    let inks = [('P', PALE), ('D', DARK), ('F', FUR)];
    c.stamp(x - 2, y - 5, &EAR, false, |l, _, _| inks.iter().find(|i| i.0 == l).map(|i| i.1));
    c.stamp(x + 15, y - 5, &EAR, true, |l, _, _| inks.iter().find(|i| i.0 == l).map(|i| shade(i.1, 94)));
}

fn head(c: &mut Canvas, (x, y): (i32, i32), pose: Pose) {
    let inks = [('M', FUR), ('h', shade(FUR, 118)), ('L', PALE), ('D', shade(FUR, 74)), ('N', BLACK)];
    part(c, false, |c| {
        rows(c, (x - 1, y), &inks, &[
            ".......MMMMMMMM.......",
            "....MMhhhhhMMMMMMM....",
            "...MhhhhMMMMMMMMMMM...",
            "..MhhLLLMMMMMMLLLMMM..",
            "..MMLLLLMMMMMMLLLLMM..",
            ".MMMMMMMMMMMMMMMMMMMM.",
            ".MMMMMMMMMMMMMMMMMMMM.",
            ".LMMMMMMMMMMMMMMMMMML.",
            ".LLMMMMMMLLLLMMMMMMLL.",
            "LLLMDDDMLLLLLLMDDDMLLL",
            "LLLLDDDLLLNNLLLDDDLLLL",
            ".LLLLDDLLLNNLLLDDLLLL.",
            "...LLLDLLLLLLLLDLLL...",
            ".....LLLLLLLLLLLL.....",
        ]);
    });
    eyes(c, (x + 4, x + 13, y + 6), pose);
    let wide: &[i32] = if pose == Pose::Happy { &[1, 2, 17, 18] } else { &[1, 18] };
    for &dx in wide {
        c.set(x + dx, y + 9, BLUSH);
    }
    mouth(c, (x + 9, y + 12), shade(PALE, 68), pose);
    // A flower behind the ear.
    part(c, true, |c| {
        let inks = [('E', 0xFFF6EE), ('e', 0xF6C9CF), ('Y', 0xF6C455)];
        rows(c, (x + 2, y - 1), &inks, &[".EE.", "EYYE", "EYYe", ".ee."]);
    });
}

/// Always a little sleepy. While she pours she looks down at the cup.
fn eyes(c: &mut Canvas, (left, right, y): (i32, i32, i32), pose: Pose) {
    let lid = shade(FUR, 46);
    for x in [left, right] {
        let eye: &[&str] = match pose {
            Pose::Blink => &["...", "...", "DDD"],
            Pose::Happy => &["...", ".K.", "K.K"],
            Pose::Busy0 | Pose::Busy1 => &["...", "DDD", "KKK", "KKC"],
            _ => &["DDD", "WKK", "KKK", "CCC"],
        };
        rows(c, (x, y), &[('W', WHITE), ('K', BLACK), ('C', 0x6E4A66), ('D', lid)], eye);
    }
}

/// It reaches down with the pot.
fn pouring_arm(c: &mut Canvas, pours: bool) {
    let pot = [('P', POT), ('p', shade(POT, 145)), ('d', shade(POT, 76)), ('Y', 0xF2C25A), ('F', 0xF08E86), ('H', 0xB98A4A)];
    part(c, true, |c| {
        if pours {
            rows(c, (18, 46), &pot, &[
                "........HHHH..",
                "......YH....H.",
                ".....YYd....H.",
                "....dddPPP..H.",
                "...pPPPPPPPdH.",
                "..pPPFFPPPPPd.",
                ".pPPPFFPPPPdd.",
                ".PPPPPPPPPPd..",
                "PPPPPPPPPdd...",
                "PP..ddPPdd....",
                "P.............",
            ]);
        } else {
            rows(c, (17, 48), &pot, &[
                ".....HHHHHH...",
                "....H..YY..H..",
                "....H.YYYY.H..",
                "....Hdddddd...",
                "PP.pPPPPPPPdd.",
                ".PPPPPPPPPPPd.",
                ".PPPPPFFPPPPdd",
                "..PPPPFFPPPPdd",
                "...PPPPPPPPdd.",
                "....PPPPPddd..",
                ".....dddddd...",
            ]);
        }
    });
    part(c, true, |c| {
        along(&[(46.0, 31.0, 4.8), (37.5, 35.0, 4.2), (30.0, 42.5, 3.7)], |x, y, r, _| c.ellipse(x, y, r, r, DARK));
        c.ellipse(28.0, 45.5, 4.3, 3.3, DARK);
        c.rect(25, 45, 3, 1, shade(DARK, 128));
        c.line((33, 35), (36, 33), shade(DARK, 118));
    });
}

/// Long and thin, and not a drop beside the cup.
fn stream(c: &mut Canvas, odd: bool) {
    let bright = shade(TEA, 138);
    for y in 57..CUP.1 {
        let x = CUP.0;
        let wave = (y + odd as i32 * 3) % 7;
        c.glow(x, y, if wave < 2 { 0xFFE7B4 } else if wave < 5 { bright } else { TEA });
        if y < 88 {
            c.set(x + 1, y, shade(TEA, 84));
        }
    }
    let y = CUP.1;
    for (dx, dy) in if odd { [(-3, -2), (3, -1), (1, -4)] } else { [(-2, -3), (2, -3), (-4, -1)] } {
        c.glow(CUP.0 + dx, y + dy, bright);
    }
}
