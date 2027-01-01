//! The tailor: a hedgehog lady who keeps her pins where a hedgehog has room
//! for them. A measuring tape, small round glasses, and a scarf on her needles
//! that she has been knitting for years. She sits in her chair.

use super::Pose;
use crate::canvas::{Canvas, shade};
use std::f32::consts::{PI, TAU};

const W: i32 = 56;
const H: i32 = 54;
/// The middle lies between this column and the one before it.
const MID: i32 = 28;
const FOOT: i32 = H - 2;

const SKIN: u32 = 0xF6DDBB;
const SNOUT: u32 = 0xFFF1DC;
const PAW: u32 = 0xEBB79C;
const PINK: u32 = 0xF0A09A;
const INK: u32 = 0x2A2232;
const EYE: u32 = 0x6A5A86;
/// Spines from the root to the tip.
const SPINES: [u32; 4] = [0x54344A, 0x7C4F58, 0xB07C68, 0xF1D3A8];
const DRESS: [u32; 4] = [0x356A72, 0x528E8A, 0x80B4A2, 0xB8D8BC];
const LINEN: [u32; 3] = [0xDDBFB4, 0xFBE6D2, 0xFFF8EA];
const TAPE: [u32; 3] = [0xB98034, 0xF2C04E, 0xFFE08C];
const CORAL: [u32; 3] = [0xB04A49, 0xE0705F, 0xF8B09A];

pub fn draw(pose: Pose) -> Canvas {
    let busy = matches!(pose, Pose::Busy0 | Pose::Busy1);
    let happy = pose == Pose::Happy;
    // She bends over her work, and grows a little when she is glad.
    let nod = if busy { 1 } else if happy { -1 } else { 0 };
    let body = FOOT - 18;
    let head = body - 11 + nod;

    let mut c = Canvas::new(W, H);
    spines(&mut c, head);
    dress(&mut c, body);
    c.outline();
    needle(&mut c, head);
    let mut over = |draw: &dyn Fn(&mut Canvas)| {
        let mut own = Canvas::new(W, H);
        draw(&mut own);
        own.outline();
        c.draw(&own, 0, 0, false);
    };
    over(&|c| pin(c, (-9, head - 6), CORAL));
    over(&|c| pin(c, (3, head - 9), TAPE));
    over(&socks);
    over(&|c| scarf(c, body));
    over(&|c| needles(c, body, pose));
    over(&|c| arms(c, body, pose));
    over(&ears(head));
    tape(&mut c, body, busy);
    // Only the chin has a rim: above it the face lies softly in the spines.
    let mut own = Canvas::new(W, H);
    face(&mut own, head, pose);
    let bare = own.clone();
    own.outline();
    for y in 0..head + 10 {
        for x in 0..W {
            own.px[(y * W + x) as usize] = bare.get(x, y);
        }
    }
    c.draw(&own, 0, 0, false);
    if busy {
        thread(&mut c, body, pose == Pose::Busy1);
    }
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

/// A coat of spines that lies around head and back, the front rows on the
/// ones behind.
fn spines(c: &mut Canvas, head: i32) {
    let (mx, my) = (MID as f32 - 0.5, head as f32 + 6.5);
    // From the outermost row to the one around the face.
    for (row, (reach, count)) in [(16.2, 25), (13.0, 21), (10.2, 17)].into_iter().enumerate() {
        c.ellipse(mx, my + 1.0, reach - 4.0, reach - 4.5, SPINES[0]);
        for n in 0..count {
            let a = PI / 2.0 + TAU * (n as f32 + 0.5 + row as f32 * 0.5) / count as f32;
            let (dx, dy) = (a.cos(), a.sin());
            let long = reach - dy.max(0.0) * 1.8;
            let lit = dx * -0.55 + dy * -0.75;
            for k in 0..=18 {
                let t = k as f32 / 18.0;
                let far = long - 6.5 * (1.0 - t);
                let (x, y) = (mx + dx * far, my + dy * far * 0.97);
                let tone = match t {
                    0.84.. if row == 0 || lit > 0.3 => 3,
                    0.84.. => 2,
                    0.5.. => 1 + (lit > 0.45) as usize,
                    _ => (lit > -0.2) as usize,
                };
                let thick = (1.0 - t) * 1.5;
                for (ox, oy) in [(0.0, 0.0), (-dy * thick, dx * thick), (dy * thick, -dx * thick)] {
                    c.set((x + ox).round() as i32, (y + oy).round() as i32, SPINES[tone]);
                }
            }
        }
    }
}

fn pin(c: &mut Canvas, (x, y): (i32, i32), color: [u32; 3]) {
    c.rect(MID + x, y, 3, 3, color[1]);
    c.rect(MID + x, y, 2, 1, color[2]);
    c.rect(MID + x + 2, y + 1, 1, 2, color[0]);
    c.set(MID + x + 1, y + 3, 0xF4F2FA);
    c.set(MID + x + 1, y + 4, 0xB9B4CC);
}

/// A needle with a thread in it sticks out of the spines.
fn needle(c: &mut Canvas, head: i32) {
    let (x, y) = (MID + 9, head - 3);
    for (n, color) in [0x9C96B4, 0xC9C4D8, 0xE6E4EE, 0xF4F2FA, 0xF4F2FA, 0xE6E4EE, 0xF4F2FA].into_iter().enumerate() {
        let n = n as i32;
        c.set(x + n * 3 / 4, y - n, color);
        c.set(x + n * 3 / 4 + 1, y - n, shade(color, 62));
    }
    for (dx, dy) in [(6, -5), (7, -5), (8, -4), (9, -3), (9, -2), (8, -1), (8, 0), (9, 1), (10, 2)] {
        c.set(x + dx, y + dy, CORAL[1]);
    }
}

/// Round ears in front of the spines.
fn ears(y: i32) -> impl Fn(&mut Canvas) {
    move |c| {
        both(c, y - 3, &[".EEE......", "EEIIE.....", "EIIIE.....", "EIIIE.....", "EEIE......", ".EEE......"], |l, x, _| {
            Some(match l {
                'I' => PINK,
                _ if x > 0 => SPINES[1],
                _ => SPINES[2],
            })
        })
    }
}

const FACE: [&str; 13] = [
    "...FFFF..",
    "..FFFFFF.",
    ".FFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    "FFFFFFFFF",
    ".FFFFFFFF",
    "..FFFFFFF",
    "....FFFFF",
];

fn face(c: &mut Canvas, y: i32, pose: Pose) {
    both(c, y, &FACE, |_, x, dy| {
        Some(match (x, dy) {
            (-6..=-3, 1) | (-7..=-5, 2) => shade(SKIN, 114),
            (8, _) | (7, 8..) | (_, 12) | (5.., 11) => shade(SKIN, 86),
            _ => SKIN,
        })
    });
    // The pointed snout, seen from its tip.
    both(c, y + 8, &["..LL", ".LLL", "LLLL", ".LLL", ".LLL"], |_, _, _| Some(SNOUT));
    both(c, y + 7, &["NN", "NN", ".N"], |_, _, _| Some(INK));
    c.set(MID - 1, y + 7, 0x8E7F96);
    let line = shade(SNOUT, 74);
    c.set(MID - 2, y + 10, line);
    c.set(MID + 1, y + 10, line);
    c.rect(MID - 1, y + 11, 2, 1, line);
    match pose {
        Pose::TalkA => c.rect(MID - 1, y + 11, 2, 1, 0x4A1F33),
        Pose::TalkB | Pose::Happy => {
            c.rect(MID - 1, y + 10, 2, 1, 0x4A1F33);
            c.rect(MID - 1, y + 11, 2, 1, 0xD9637A);
        }
        _ => {}
    }

    // Glasses, with the eyes behind them.
    both(c, y + 4, &[".GGGG...", "GggggGGG", "GggggG..", "GggggG..", "GggggG..", ".GGGG..."], |l, x, dy| {
        Some(match l {
            'g' => 0xFFF3DF,
            _ if dy < 2 => 0xC98A3E,
            _ if x == 5 || x == 6 => 0x8C4B46,
            _ => 0xA9633F,
        })
    });
    let lids = shade(SKIN, 46);
    match pose {
        Pose::Blink => both(c, y + 7, &["KKKK..."], |_, _, _| Some(lids)),
        Pose::Happy => both(c, y + 6, &[".KK....", "K..K..."], |_, _, _| Some(INK)),
        // She looks down at her paws.
        Pose::Busy0 | Pose::Busy1 => both(c, y + 6, &["K..K...", ".KK...."], |_, _, _| Some(INK)),
        _ => {
            both(c, y + 5, &[".KK....", ".KK....", ".KK....", ".CC...."], |l, _, _| Some(if l == 'K' { INK } else { EYE }));
            c.set(MID - 6, y + 5, 0xFFFDF4);
            c.set(MID + 4, y + 5, 0xFFFDF4);
        }
    }
    let cheeks: &[&str] = if pose == Pose::Happy { &["PPP......", ".PP......"] } else { &[".PP......"] };
    both(c, y + if pose == Pose::Happy { 9 } else { 10 }, cheeks, |_, _, _| Some(PINK));
}

/// She sits: the dress lies over her knees.
const DRESS_ROWS: [&str; 14] = [
    "..DDDDD",
    ".DDDDAA",
    ".DDDDAA",
    ".DDDDAA",
    ".DDDAAA",
    ".DDDAAA",
    ".BBBBBB",
    ".DDDDAAAA",
    "DDDDDAAAAA",
    "DDDDDDAAAAA",
    "DDDDDDAAAAA",
    "DDDDDDAAAAA",
    "DDDDDDAAAAA",
    "HHHHHHAAAAA",
];

fn dress(c: &mut Canvas, y: i32) {
    both(c, y, &DRESS_ROWS, |l, x, dy| {
        let dark = x > 4 || dy == 13;
        Some(match l {
            'A' => LINEN[if dark { 0 } else { 1 + (x < -1) as usize }],
            'B' => LINEN[if x > 3 { 0 } else { 2 }],
            'H' => DRESS[2 + (x < 0) as usize],
            _ if dark => DRESS[0],
            _ if x < -4 && (dy < 4 || (7..10).contains(&dy)) => DRESS[2],
            _ => DRESS[1],
        })
    });
}

/// Her feet, in socks that do not match, one of them mended.
fn socks(c: &mut Canvas) {
    both(c, FOOT - 6, &[".SSSS.....", "SSSSSS....", "SSSSSS....", "SSTTSS....", "SSTTSS....", "SSSSSS....", ".SSSS....."], |l, x, dy| {
        let wool = if x < 0 { [0xA86336, 0xD29342, 0xEDBC62] } else { [0x465A4A, 0x6B7D54, 0x98A468] };
        Some(match l {
            'T' if x > 0 => CORAL[1],
            _ if dy == 1 => LINEN[1],
            _ if dy == 6 || x == 9 || x == -5 => wool[0],
            _ if dy < 3 => wool[2],
            _ => wool[1],
        })
    });
}

/// Around the neck, with a mark for every thumb. It lies on her sleeves.
fn tape(c: &mut Canvas, y: i32, busy: bool) {
    for (x, long) in if busy { [(-6, 3), (4, 3)] } else { [(-6, 9), (4, 7)] } {
        for dy in 0..=long {
            let marked = dy % 3 == 2;
            c.set(MID + x, y + dy, if marked { 0x7A4A3C } else { TAPE[if x < 0 { 2 } else { 1 }] });
            c.set(MID + x + 1, y + dy, TAPE[if x < 0 { 1 } else { 0 }]);
        }
    }
    for x in -4..4 {
        c.set(MID + x, y + 1 + (-3..3).contains(&x) as i32, TAPE[(x < 2) as usize]);
    }
}

fn limb(c: &mut Canvas, from: (i32, i32), to: (i32, i32), dark: bool) {
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
    for n in 0..=steps {
        let (x, y) = (from.0 + (to.0 - from.0) * n / steps, from.1 + (to.1 - from.1) * n / steps);
        c.rect(x, y, 3, 3, DRESS[if dark { 0 } else { 1 }]);
        if !dark {
            c.set(x, y, DRESS[2]);
        }
    }
    c.rect(to.0, to.1, 3, 3, PAW);
    c.rect(to.0, to.1 + 2, 3, 1, shade(PAW, 84));
}

fn arms(c: &mut Canvas, y: i32, pose: Pose) {
    let left = (MID - 8, y + 2);
    let right = (MID + 5, y + 2);
    match pose {
        Pose::TalkB => {
            limb(c, right, (MID + 10, y), true);
            limb(c, left, (MID - 7, y + 6), false);
        }
        Pose::Happy => {
            limb(c, right, (MID + 1, y + 2), true);
            limb(c, left, (MID - 4, y + 2), false);
        }
        Pose::Busy0 | Pose::Busy1 => {
            let up = (pose == Pose::Busy1) as i32;
            limb(c, left, (MID - 8, y + 5 + up), false);
            limb(c, right, (MID + 5, y + 6 - up), true);
        }
        _ => {
            limb(c, right, (MID + 4, y + 6), true);
            limb(c, left, (MID - 7, y + 6), false);
        }
    }
}

/// The end of the long scarf, as it comes from her needles.
fn scarf(c: &mut Canvas, y: i32) {
    const WOOL: [[u32; 2]; 3] = [[0xCD903E, 0xEABC60], [0xDDB9A4, 0xF5DEC0], [0x6B7D54, 0x98A468]];
    for (dx, dy) in (7..20).flat_map(|dy| (-5..6i32).map(move |dx| (dx, dy))) {
        let v = dy + dx.abs() * 4 / 5;
        let wool = WOOL[if v < 11 { 0 } else if v < 15 { 1 } else if v < 19 { 2 } else { 1 }];
        c.set(MID + dx, y + dy, wool[(v % 3 > 0 && dx < 4) as usize]);
    }
}

/// Two needles that cross under her nose.
fn needles(c: &mut Canvas, y: i32, pose: Pose) {
    let (a, b) = match pose {
        Pose::Busy0 => (0, 2),
        Pose::Busy1 => (2, -1),
        _ => (1, 1),
    };
    for (from, to) in [((MID - 14, y + a), (MID + 4, y + 8)), ((MID + 14, y + b), (MID - 4, y + 8))] {
        c.line(from, to, 0xF6E6C4);
        c.rect(from.0 - 1, from.1 - 1, 2, 2, CORAL[1]);
    }
}

/// The wool that runs over her paw.
fn thread(c: &mut Canvas, y: i32, up: bool) {
    let lift = up as i32;
    for (dx, dy) in [(8, 6 - lift), (9, 5 - lift), (10, 5), (11, 6), (12, 8), (12, 10), (13, 12), (13, 14)] {
        c.set(MID + dx, y + dy, TAPE[1]);
    }
}
