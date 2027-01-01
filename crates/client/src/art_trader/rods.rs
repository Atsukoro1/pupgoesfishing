//! The rod maker: an old otter with a grey muzzle, a woollen cap and a jumper
//! that somebody knitted for him. He sits on the edge of his floor with his feet
//! and his tail in the lake, and winds thread around the rod on his knees.

use super::Pose;
use crate::canvas::{Canvas, shade};

const W: i32 = 84;
const H: i32 = 58;
/// The middle lies between this column and the one before it.
const MID: i32 = 42;
/// The row of the edge on which he sits, and the one of the water below it.
const SEAT: i32 = H - 13;
const WATER: i32 = SEAT + 3;

const FUR: u32 = 0x9A6850;
const GREY: u32 = 0xE9DFD8;
const INK: u32 = 0x2A2232;
const EYE: u32 = 0x6A5A86;
const PINK: u32 = 0xE9919C;
const WOOL: [u32; 4] = [0xC9A79C, 0xEBCFB8, 0xFBE6D2, 0xFFF8EA];
const YOKE: [u32; 2] = [0x356A72, 0x528E8A];
const CAP: [u32; 4] = [0x86303F, 0xB04A49, 0xD2705A, 0xEFA57A];
const GOLD: [u32; 3] = [0xB9783A, 0xF0B850, 0xFFDC86];
/// As the painted rod that he sells.
const ROD: [u32; 3] = [0x24465F, 0x3D7FA6, 0x7FB4CC];
/// What is below the water leans towards this.
const LAKE: u32 = 0x1F4A62;

pub fn draw(pose: Pose) -> Canvas {
    let busy = matches!(pose, Pose::Busy0 | Pose::Busy1);
    let nod = if busy { 1 } else if pose == Pose::Happy { -1 } else { 0 };
    let body = SEAT - 12;
    let head = body - 13 + nod;

    let mut c = Canvas::new(W, H);
    let over = |c: &mut Canvas, draw: &dyn Fn(&mut Canvas)| {
        let mut own = Canvas::new(W, H);
        draw(&mut own);
        own.outline();
        c.draw(&own, 0, 0, false);
    };
    over(&mut c, &tail);
    over(&mut c, &|c| jumper(c, body));
    over(&mut c, &legs);
    over(&mut c, &|c| floats(c, SEAT - 2));
    over(&mut c, &|c| face(c, head, pose));
    over(&mut c, &|c| cap(c, head));
    whiskers(&mut c, head);
    over(&mut c, &|c| rod(c, if pose == Pose::Busy1 { 7 } else { 5 }));
    over(&mut c, &|c| arms(c, body, pose));
    sink(&mut c);
    c
}

/// Both halves of a picture of which only the left one is written down.
fn both(c: &mut Canvas, y: i32, half: &[&str], color: impl Fn(char, i32, i32) -> Option<u32>) {
    for (dy, row) in half.iter().enumerate() {
        let wide = row.len() as i32;
        c.stamp(MID - wide, y + dy as i32, &[row], false, |l, dx, _| color(l, dx - wide, dy as i32));
        c.stamp(MID, y + dy as i32, &[row], true, |l, dx, _| color(l, wide - 1 - dx, dy as i32));
    }
}

/// Long and thick. It hangs over the edge, and its tip comes up again.
fn tail(c: &mut Canvas) {
    for n in 0..=60 {
        let t = n as f32 / 60.0;
        let (x, y) = (MID as f32 + 5.0 + t * 25.0, SEAT as f32 - 3.0 + (t * 2.5).sin() * 12.5 - t.powi(3) * 9.0);
        let r = 4.0 - t * 0.9 - t.powi(4) * 1.9;
        for py in (y - r) as i32..=(y + r).round() as i32 {
            for px in (x - r) as i32..=(x + r).round() as i32 {
                let (dx, dy) = (px as f32 - x, py as f32 - y);
                if dx * dx + dy * dy <= r * r {
                    c.set(px, py, shade(FUR, if dy > r * 0.3 { 74 } else if dy < -r * 0.45 { 110 } else { 92 }));
                }
            }
        }
    }
}

/// Short legs over the edge, and broad feet with webs.
fn legs(c: &mut Canvas) {
    both(c, SEAT - 3, &[".FFFFF.", "FFFFFF.", "FFFFFF.", ".FFFF..", ".FFFF..", ".FFFF..", ".FFFF..", ".FFFF..", "FFFFFF.", "FFFFFF.", "TFTFTF."], |l, x, dy| {
        let inner = (-2..=1).contains(&x) || x == 5 || x == -3;
        let level = if dy == 0 { 112 } else if l == 'T' { 70 } else if inner { 82 } else { 96 };
        Some(shade(FUR, level))
    });
}

/// Everything below the water has its colour, and there are rings around it.
fn sink(c: &mut Canvas) {
    for y in WATER..H {
        for x in 0..W {
            if c.solid(x, y) {
                c.blend(x, y, LAKE, 104 + (y - WATER) * 14);
            }
        }
    }
    for x in 1..W - 1 {
        if c.solid(x, WATER) && c.solid(x, WATER - 1) {
            c.set(x, WATER, 0x9CCFC2);
        }
    }
}

const BODY: [&str; 12] = [
    "..JJJJJJ",
    ".JJJJJJJ",
    ".YYYYYYY",
    ".YYYYYYY",
    ".YYYYYYY",
    "JJJJJJJJ",
    "JJJJJJJJ",
    "JJJJJJJJ",
    "JJJJJJJJ",
    "BBBBBBBB",
    "FFFFFFFF",
    ".FFFFFFF",
];

fn jumper(c: &mut Canvas, y: i32) {
    both(c, y, &BODY, |l, x, dy| {
        let side = if x > 5 { 0 } else if x < -4 { 2 } else { 1 };
        Some(match l {
            // Little teeth of blue wool around the shoulders.
            'Y' if dy == 3 || (x.rem_euclid(3) == 1) != (dy == 4) => YOKE[(side > 0) as usize],
            'B' => [0x3A2434, 0x5E3A40, 0x7A5048][side],
            'F' => shade(FUR, [78, 90, 96][side]),
            // Plaits that run down the front.
            _ if dy > 4 && matches!(x.rem_euclid(5), 1) => WOOL[side],
            _ if dy > 4 && (x + dy).rem_euclid(5) == 2 => WOOL[side],
            _ => WOOL[side + 1],
        })
    });
    c.rect(MID - 1, y + 9, 3, 1, GOLD[1]);
}

/// They hang on his belt, as others carry keys.
fn floats(c: &mut Canvas, y: i32) {
    for (x, top, low) in [(-11, CAP[2], WOOL[3])] {
        c.set(MID + x + 1, y, 0xF4F2FA);
        c.rect(MID + x, y + 1, 3, 2, top);
        c.rect(MID + x, y + 3, 3, 1, low);
        c.set(MID + x + 1, y + 4, low);
        c.set(MID + x, y + 1, shade(top, 130));
        c.set(MID + x + 2, y + 3, shade(low, 78));
    }
}

/// Where the rod is so far from his middle: it lies across his knees, and its
/// tip bends.
fn rod_at(x: i32) -> i32 {
    SEAT - 6 - (x as f32 * 0.36 - (x - 16).max(0) as f32 * 0.3).round() as i32
}

/// It has its rings already, and he binds the next one with coral thread.
fn rod(c: &mut Canvas, wound: i32) {
    for x in -26..=36 {
        let (px, y) = (MID + x, rod_at(x));
        let grip = x < -11;
        let tones = if grip { [0x7A5048, 0xCA9F7A, 0xE2C09A] } else { ROD };
        c.set(px, y, tones[if x % 3 == 0 && grip { 1 } else { 2 }]);
        if x < 20 {
            c.set(px, y + 1, tones[if x % 3 == 0 && grip { 0 } else { 1 }]);
        }
        if (11..11 + wound).contains(&x) {
            c.rect(px, y - 1, 1, 3, CAP[[3, 1][(x % 2) as usize]]);
        }
    }
    for x in [2, 23, 31] {
        c.rect(MID + x, rod_at(x) + 1 + (x < 20) as i32, 1, 2, GOLD[1]);
    }
    c.rect(MID - 26, rod_at(-26), 2, 2, GOLD[1]);
    c.stamp(MID - 10, rod_at(-9) + 2, &["GGg.", "GgkD", "gkDD", ".DD."], false, |l, _, _| {
        Some(match l {
            'G' => GOLD[2],
            'g' => GOLD[1],
            'k' => INK,
            _ => GOLD[0],
        })
    });
}

/// An arm along a few points, with the paw at the last one.
fn limb(c: &mut Canvas, way: &[(i32, i32)], dark: bool) {
    for pair in way.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
        for n in 0..=steps {
            let (x, y) = (from.0 + (to.0 - from.0) * n / steps, from.1 + (to.1 - from.1) * n / steps);
            c.rect(x, y, 3, 3, WOOL[if dark { 1 } else { 2 }]);
            c.set(x, y, WOOL[if dark { 2 } else { 3 }]);
            c.set(x + 2, y + 2, WOOL[if dark { 0 } else { 1 }]);
        }
    }
    let (x, y) = way[way.len() - 1];
    c.rect(x, y, 4, 3, FUR);
    c.rect(x, y, 3, 1, shade(FUR, 114));
    c.rect(x, y + 2, 4, 1, shade(FUR, 82));
}

fn arms(c: &mut Canvas, y: i32, pose: Pose) {
    let (left, right) = ((MID - 9, y + 2), (MID + 6, y + 2));
    limb(c, &[left, (MID - 13, y + 5), (MID - 17, rod_at(-15) - 2)], false);
    match pose {
        Pose::TalkB => limb(c, &[right, (MID + 9, y + 5), (MID + 13, y + 4)], true),
        // So big it was.
        Pose::Happy => limb(c, &[right, (MID + 10, y + 1), (MID + 13, y - 5)], true),
        // Over the rod and under it.
        Pose::Busy0 => limb(c, &[right, (MID + 8, y + 5), (MID + 11, rod_at(13))], true),
        Pose::Busy1 => limb(c, &[right, (MID + 9, y + 3), (MID + 14, rod_at(15) - 4)], true),
        _ => limb(c, &[right, (MID + 8, y + 5), (MID + 10, rod_at(12) - 1)], true),
    }
}

const HEAD: [&str; 14] = [
    "...FFFFFF",
    "..FFFFFFF",
    ".FFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    ".FFFFFFFF",
    "...FFFFFF",
];

fn face(c: &mut Canvas, y: i32, pose: Pose) {
    both(c, y + 3, &[".EEE.......", "EIIE.......", "EIIE.......", ".EE........"], |l, x, _| {
        Some(if l == 'I' { PINK } else { shade(FUR, if x > 0 { 80 } else { 100 }) })
    });
    both(c, y, &HEAD, |_, x, dy| {
        Some(match (x, dy) {
            (8, _) | (7, 8..) | (_, 13) => shade(FUR, 84),
            _ => FUR,
        })
    });
    // Everything around the nose has gone grey.
    both(c, y + 8, &["...LLL", ".LLLLL", "LLLLLL", "LLLLLL", ".LLLLL", "..LLLL"], |_, x, dy| {
        Some(if x == 5 || dy == 5 { shade(GREY, 88) } else { GREY })
    });
    both(c, y + 7, &["NN", "NN", ".N"], |_, _, _| Some(INK));
    c.set(MID - 1, y + 7, 0x8E7F96);
    let line = shade(GREY, 66);
    both(c, y + 10, &["m..", ".mm"], |_, _, _| Some(line));
    match pose {
        Pose::TalkA => c.rect(MID - 1, y + 11, 2, 1, 0x4A1F33),
        Pose::TalkB | Pose::Happy => {
            c.rect(MID - 1, y + 11, 2, 1, 0x4A1F33);
            c.rect(MID - 1, y + 12, 2, 1, 0xD9637A);
        }
        _ => {}
    }
    // Bushy brows over kind eyes.
    let up = (pose == Pose::Happy) as i32;
    both(c, y + 3 - up, &["..BB....", ".BBB....", "BB......"], |_, _, _| Some(GREY));
    match pose {
        Pose::Blink => both(c, y + 7, &[".KK...."], |_, _, _| Some(shade(FUR, 30))),
        Pose::Happy => both(c, y + 6, &[".KK....", "K..K..."], |_, _, _| Some(INK)),
        _ => {
            // At work he looks along the rod.
            let side = -(matches!(pose, Pose::Busy0 | Pose::Busy1) as i32);
            for x in [MID - 6 + side, MID + 4 + side] {
                c.rect(x, y + 5, 2, 3, INK);
                c.rect(x, y + 8, 2, 1, EYE);
            }
            c.set(MID - 6 + side, y + 5, 0xFFFDF4);
            c.set(MID + 4 + side, y + 5, 0xFFFDF4);
        }
    }
    if pose == Pose::Happy {
        both(c, y + 9, &["PP......."], |_, _, _| Some(PINK));
    }
}

const WOOLLY: [&str; 8] = [
    ".....RRRR",
    "...RRRRRR",
    "..RRRRRRR",
    ".RRRRRRRR",
    ".RRRRRRRR",
    ".RRRRRRRR",
    "BBBBBBBBB",
    "BBBBBBBBB",
];

fn cap(c: &mut Canvas, y: i32) {
    both(c, y - 6, &WOOLLY, |l, x, dy| {
        let side = if x > 5 { 0 } else if x < -3 { 2 } else { 1 };
        let rib = x.rem_euclid(3) == 0;
        Some(if l == 'B' {
            CAP[(side + 1 - rib as usize).min(3)]
        } else if (-6..=-3).contains(&x) && (2..=3).contains(&dy) {
            CAP[3]
        } else {
            CAP[if rib && dy > 1 { side.saturating_sub(1) } else { side }]
        })
    });
    // A fly that he tied himself.
    c.stamp(MID + 3, y - 4, &["..g", ".gG", "TG.", "TT."], false, |l, _, _| {
        Some(match l {
            'g' => GOLD[2],
            'G' => GOLD[1],
            _ => ROD[2],
        })
    });
}

fn whiskers(c: &mut Canvas, y: i32) {
    for (x, side) in [(MID - 7, -1), (MID + 6, 1)] {
        for (dy, rise) in [(9, 0), (11, 1)] {
            for k in 0..5 {
                c.set(x + side * k, y + dy + rise * k / 3, shade(GREY, 104));
            }
        }
    }
}
