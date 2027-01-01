//! The toy maker: a raccoon who has just pushed his goggles up. At work they
//! are down, and his eyes behind them are huge.

use super::Pose;
use super::brush::{BLACK, BLUSH, WHITE, arm, chin, eyes, mouth, part, rows, without_top};
use crate::canvas::{Canvas, shade};

const W: i32 = 54;
/// He sits on a stool, which belongs to the room: below him there is nothing.
const H: i32 = 58;
const FUR: u32 = 0x9890A6;
const PALE: u32 = 0xF3ECE4;
const DARK: u32 = 0x4A4060;
const MASK: u32 = 0x75688C;
const AMBER: u32 = 0xD98A3C;
const LEATHER: u32 = 0xA5654A;
const BRASS: u32 = 0xE0A648;
const GLASS: u32 = 0xA9DDE2;
const RED: u32 = 0xD95F54;
const STEEL: u32 = 0xC9D2DE;

pub fn draw(pose: Pose) -> Canvas {
    let mut c = Canvas::new(W, H);
    let works = matches!(pose, Pose::Busy0 | Pose::Busy1);
    // The head goes up with joy, and down to look closely.
    let up = match pose {
        Pose::Happy | Pose::TalkB => 1,
        Pose::Busy0 | Pose::Busy1 => -1,
        _ => 0,
    };
    let (hx, hy) = (17, 17 - up);
    tail(&mut c, pose);
    body(&mut c);
    ears(&mut c, (hx, hy));
    chin(&mut c, hx + 4..hx + 16, hy + 14);
    head(&mut c, (hx, hy), pose);
    if works {
        goggles(&mut c, (hx + 2, hy + 4), true);
    } else {
        goggles(&mut c, (hx + 2, hy - 3), false);
    }
    c.outline();
    legs(&mut c, pose);
    screwdriver(&mut c, (hx, hy));
    arms(&mut c, pose);
    // Room beside him, for the paws that he throws up when he is happy.
    let c = without_top(c, 8);
    let mut all = Canvas::new(c.w + 2, c.h);
    all.draw(&c, 1, 0, false);
    all
}

/// Bushy and striped, curled up beside him.
fn tail(c: &mut Canvas, pose: Pose) {
    let wag = matches!(pose, Pose::Happy | Pose::Busy1) as i32;
    part(c, true, |c| {
        const PATH: [(f32, f32, f32); 6] =
            [(30.0, 39.0, 2.0), (36.0, 42.5, 2.8), (41.5, 42.0, 3.6), (45.5, 37.0, 4.1), (46.0, 30.5, 3.9), (44.0, 25.0, 1.8)];
        for n in 0..=100 {
            let t = n as f32 / 100.0 * (PATH.len() - 1) as f32;
            let k = (t as usize).min(PATH.len() - 2);
            let (a, b, u) = (PATH[k], PATH[k + 1], t - k as f32);
            let mix = |a: f32, b: f32| a + (b - a) * u;
            let sway = (n as f32 / 100.0).powi(2) * wag as f32 * 2.0;
            let color = if n > 88 || (n / 11) % 2 == 0 { DARK } else { FUR };
            c.ellipse(mix(a.0, b.0) + sway, mix(a.1, b.1), mix(a.2, b.2), mix(a.2, b.2), color);
        }
    });
}

fn body(c: &mut Canvas) {
    part(c, false, |c| {
        let inks = [('S', FUR), ('P', PALE), ('L', LEATHER), ('l', shade(LEATHER, 118)), ('d', shade(LEATHER, 76)), ('B', BRASS)];
        rows(c, (19, 31), &inks, &[
            "...LPPPPPPPPL...",
            "..SSLPPPPPPLSS..",
            ".SSSlLLLLLLLSSS.",
            ".SSSLLLLLLLLSSS.",
            "..SSLddddddLSS..",
            "..SSLdLLBLdLSS..",
            "..SSLdLLLLdLSS..",
            "..SLLddddddLLS..",
            "..SLLLLLLLLLLS..",
            "...LLLLLLLLLL...",
        ]);
    });
}

/// His feet do not reach the floor.
fn legs(c: &mut Canvas, pose: Pose) {
    let kick = matches!(pose, Pose::Happy | Pose::Busy1 | Pose::TalkB) as i32;
    let inks = [('S', shade(FUR, 90)), ('s', shade(FUR, 74)), ('D', DARK), ('h', shade(DARK, 124)), ('p', 0x8A6A8E)];
    for (x, up) in [(18, kick), (29, 0)] {
        part(c, true, |c| rows(c, (x, 40 - up), &inks, &[".SSSS..", ".SSSs..", ".SSSs..", ".SSss..", "hhDDDD.", "hDppDDD", "DDppDDD", ".DDDDD."]));
    }
}

fn ears(c: &mut Canvas, (x, y): (i32, i32)) {
    const EAR: [&str; 7] = ["..PPP..", ".PMMPP.", "PMmmMPF", "PMmmmFF", "PFmmmFF", ".FFFFFF", "..FFFFF"];
    let inks = [('P', PALE), ('M', DARK), ('m', 0x9A6484), ('F', FUR)];
    c.stamp(x - 1, y - 5, &EAR, false, |l, _, _| inks.iter().find(|i| i.0 == l).map(|i| i.1));
    c.stamp(x + 14, y - 5, &EAR, true, |l, _, _| inks.iter().find(|i| i.0 == l).map(|i| shade(i.1, 92)));
}

fn head(c: &mut Canvas, (x, y): (i32, i32), pose: Pose) {
    let inks = [('M', FUR), ('h', shade(FUR, 116)), ('L', PALE), ('D', MASK), ('N', BLACK)];
    part(c, false, |c| {
        rows(c, (x - 1, y), &inks, &[
            ".......MMMMMMMM.......",
            "....MMhhhhhMMMMMMM....",
            "...MhhhhMMMMMMMMMMM...",
            "..MhhMMMMMMMMMMMMMMM..",
            "..MMMLLLMMMDMMMLLLMM..",
            ".MMLLLLLLMDDMLLLLLLMM.",
            ".MLDDDDDDDDDDDDDDDDLM.",
            ".MDDDDDDDDDDDDDDDDDDM.",
            ".MDDDDDDDDLLDDDDDDDDM.",
            "MLDDDDDDDLLLLDDDDDDDLM",
            "LLDDDDDDLLNNLLDDDDDDLL",
            ".LLDDDDLLLNNLLLDDDDLL.",
            "...LLLLLLLLLLLLLLLL...",
            ".....LLLLLLLLLLLL.....",
        ]);
    });
    rows(c, (x + 6, y - 2), &inks, &["...M..M.", ".MhMMMM."]);
    eyes(c, [(x + 4, y + 7), (x + 13, y + 7)], AMBER, DARK, pose);
    if pose == Pose::Happy {
        for dx in [2, 3, 16, 17] {
            c.set(x + dx, y + 11, BLUSH);
        }
        // Eyes that laugh are light on the dark mask.
        for at in [x + 4, x + 13] {
            rows(c, (at, y + 8), &[('P', PALE)], &[".P.", "P.P"]);
        }
    }
    mouth(c, (x + 9, y + 12), shade(PALE, 68), pose);
}

/// Two thick lenses on a strap; down before the eyes they make them huge.
fn goggles(c: &mut Canvas, (x, y): (i32, i32), down: bool) {
    let inks = [
        ('B', BRASS), ('b', shade(BRASS, 72)), ('H', shade(BRASS, 140)), ('G', GLASS), ('g', shade(GLASS, 82)),
        ('W', WHITE), ('S', shade(LEATHER, 66)), ('K', BLACK), ('C', AMBER),
    ];
    part(c, true, |c| {
        rows(c, (x - 2, y + 3), &inks, &["SSSSSSSSSSSSSSSSSSSS", "SSSSSSSSSSSSSSSSSSSS"]);
        let lens: &[&str] = if down {
            &[".HHHB..", "HGWWGB.", "HWWKKGB", "BGKKKGb", "BGKCCgb", ".BGCgb.", "..bbb.."]
        } else {
            &["..HHB..", ".HGGGB.", "HGWWGGB", "BGWGGGb", "BGGGGgb", ".BGggb.", "..bbb.."]
        };
        rows(c, (x, y), &inks, lens);
        rows(c, (x + 9, y), &inks, lens);
        rows(c, (x + 7, y + 3), &inks, &["BB"]);
    });
}

/// Behind the ear.
fn screwdriver(c: &mut Canvas, (x, y): (i32, i32)) {
    part(c, true, |c| {
        let inks = [('R', RED), ('r', shade(RED, 124)), ('Y', BRASS), ('S', STEEL)];
        rows(c, (x + 18, y - 3), &inks, &["....rR", "...rRR", "..rRR.", ".YRR..", "SY...."]);
    });
}

/// A duck of tin, half finished.
fn duck(c: &mut Canvas, at: (i32, i32)) {
    part(c, true, |c| {
        let inks = [('Y', 0xF6CB55), ('y', 0xFFE79A), ('O', 0xE8804A), ('K', BLACK), ('B', 0x5FA8B8)];
        rows(c, at, &inks, &["..yYY....", ".OYKY....", "OOYYY..Y.", "..yYYYYYY", "..YBBBYY.", "..YYYYYY.", "...O..O.."]);
    });
}

fn arms(c: &mut Canvas, pose: Pose) {
    let paw = |c: &mut Canvas, x: i32, y: i32| {
        c.rect(x, y, 4, 3, DARK);
        c.rect(x, y, 3, 1, shade(DARK, 118));
    };
    if let Pose::Busy0 | Pose::Busy1 = pose {
        // He winds up a tin duck.
        duck(c, (20, 33));
        part(c, true, |c| {
            let inks = [('S', STEEL), ('s', shade(STEEL, 78))];
            rows(c, (29, 34), &inks, if pose == Pose::Busy0 { &[".SS", "SSS", ".ss"] } else { &["...", "SSS", "..."] });
        });
        part(c, true, |c| {
            c.rect(17, 35, 3, 3, FUR);
            paw(c, 18, 37);
        });
        part(c, true, |c| {
            c.rect(34, 35, 3, 3, FUR);
            paw(c, 32, 35 + (pose == Pose::Busy1) as i32);
        });
        return;
    }
    let (left, right) = match pose {
        Pose::Happy => (true, true),
        Pose::TalkB => (false, true),
        _ => (false, false),
    };
    for (x, side, raised) in [(18, -1, left), (33, 1, right)] {
        if !raised {
            if side < 0 {
                duck(c, (10, 33));
            }
            arm(c, (if side < 0 { 17 } else { 33 }, 33), FUR, DARK, side < 0);
            continue;
        }
        part(c, true, |c| {
            {
                let high = if pose == Pose::Happy { 4 } else { 2 };
                for k in 0..=3 {
                    c.rect(x + side * k, 33 - k * high / 4, 3, 3, FUR);
                }
                paw(c, x + side * 4 - (side < 0) as i32, 31 - high);
            }
        });
    }
}
