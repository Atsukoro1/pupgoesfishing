//! The boatkeeper of the harbour: a big old pelican with the cap of a captain
//! and a rope over his shoulder. He is drawn by the same hand as the traders in
//! the shops and has the same poses.

use crate::canvas::{Canvas, shade};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    Idle,
    Blink,
    TalkA,
    TalkB,
    Happy,
    /// He coils his rope, two pictures in turn.
    Busy0,
    Busy1,
}

/// In the order of the looks of `Prop::Boatkeeper`.
pub const POSES: [Pose; 7] = [Pose::Idle, Pose::Blink, Pose::TalkA, Pose::TalkB, Pose::Happy, Pose::Busy0, Pose::Busy1];

pub const W: i32 = 60;
pub const H: i32 = 58;
/// The middle lies between this column and the one before it.
const MID: i32 = 30;
pub const FOOT: i32 = H - 2;

/// Feathers, from the shade to the light.
const DOWN: [u32; 4] = [0xA79CB8, 0xD0C4D2, 0xEFE4E2, 0xFFFAF0];
/// The tips of his wings.
const TIPS: [u32; 3] = [0x3A3450, 0x544C6C, 0x746C8C];
const BILL: [u32; 4] = [0xB9683F, 0xE0924C, 0xF5B865, 0xFFDA94];
const POUCH: [u32; 3] = [0xC4604E, 0xE58A5E, 0xF6AE7C];
const FEET: [u32; 2] = [0xC8693E, 0xEB9650];
const NAVY: [u32; 4] = [0x1D2646, 0x2B3A63, 0x3E5384, 0x5C76A6];
const GOLD: [u32; 3] = [0xB9783A, 0xF0B850, 0xFFDC86];
const ROPE: [u32; 3] = [0x8C6648, 0xC49A68, 0xE8C894];
const INK: u32 = 0x2A2232;
const EYE: u32 = 0x6A5A86;
const PINK: u32 = 0xF0A49C;

/// What he does on his own. Somebody who comes near is greeted.
pub fn pose_at(clock: u32, near: bool) -> Pose {
    let t = clock % 14_000;
    match () {
        _ if near && t % 5_000 < 1_300 => Pose::Happy,
        _ if t % 3_700 < 140 => Pose::Blink,
        _ if !near && (6_000..11_000).contains(&t) => if t / 520 % 2 == 0 { Pose::Busy0 } else { Pose::Busy1 },
        _ => Pose::Idle,
    }
}

pub fn draw(pose: Pose) -> Canvas {
    let busy = matches!(pose, Pose::Busy0 | Pose::Busy1);
    let nod = if busy { 1 } else if pose == Pose::Happy { -1 } else { 0 };
    let head = FOOT - 42 + nod;

    let mut c = Canvas::new(W, H);
    let mut over = |draw: &dyn Fn(&mut Canvas)| {
        let mut own = Canvas::new(W, H);
        draw(&mut own);
        own.outline();
        c.draw(&own, 0, 0, false);
    };
    over(&feet);
    over(&body);
    over(&|c| wing(c, -1, if busy { 2 } else { 0 }));
    over(&|c| wing(c, 1, match pose { Pose::Happy => 3, Pose::TalkB => 1, _ if busy => 2, _ => 0 }));
    if !busy {
        over(&shoulder_rope);
    }
    over(&|c| {
        face(c, head);
        eyes(c, head, pose);
    });
    over(&|c| bill(c, head + 8, pose));
    over(&|c| cap(c, head - 7));
    if busy {
        over(&|c| coil(c, pose == Pose::Busy1));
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

fn feet(c: &mut Canvas) {
    both(c, FOOT - 3, &["...FF..", "...FF..", "FFFFFF.", "F.FF.F."], |_, x, dy| Some(FEET[(dy < 3 && x < 3) as usize]));
}

/// Round and heavy, with a short neck.
fn body(c: &mut Canvas) {
    for y in FOOT - 31..=FOOT - 3 {
        let t = (y - (FOOT - 31)) as f32 / 28.0;
        // Narrow at the neck, full at the belly, and round below.
        let half = 6.0 + 7.6 * (t * 1.75).min(1.0).powf(0.8) - (t - 0.72).max(0.0).powi(2) * 46.0;
        for x in (MID as f32 - half).round() as i32..(MID as f32 + half).round() as i32 {
            let u = (x as f32 + 0.5 - MID as f32) / half;
            let light = 2.9 - (u + 0.25).abs() * 1.5 - t * 0.9;
            // Small feathers on the belly.
            let feather = t > 0.45 && (x + y / 3 % 2 * 2) % 4 == 0 && y % 3 == 0;
            c.set(x, y, DOWN[(light - feather as i32 as f32 * 0.8).round().clamp(0.0, 3.0) as usize]);
        }
    }
}

/// A wing. It hangs at his side, or is held out, in front of him, or up.
fn wing(c: &mut Canvas, side: i32, how: usize) {
    let way: &[(f32, f32)] = match how {
        0 => &[(11.0, 29.0), (14.5, 21.0), (14.0, 12.0), (11.5, 7.0)],
        1 => &[(11.0, 29.0), (16.0, 24.0), (20.0, 21.0), (23.5, 22.0)],
        2 => &[(11.0, 28.0), (15.5, 21.0), (12.5, 15.0), (6.5, 14.0)],
        _ => &[(11.0, 28.0), (16.5, 29.0), (19.5, 34.5), (20.5, 40.0)],
    };
    let steps = 48;
    for n in 0..=steps {
        let t = n as f32 / steps as f32;
        let at = t * (way.len() - 1) as f32;
        let k = (at as usize).min(way.len() - 2);
        let (a, b, u) = (way[k], way[k + 1], at - k as f32);
        let (x, up) = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
        let r = 3.9 - (t - 0.35).abs() * 2.6;
        let (cx, cy) = (MID as f32 + side as f32 * x - 0.5, FOOT as f32 - up);
        for py in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for px in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let (dx, dy) = (px as f32 - cx, py as f32 - cy);
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let lit = (dx + dy * 0.6) / r < -0.25;
                c.set(px, py, if t > 0.7 { TIPS[if lit { 2 } else { (t < 0.9) as usize }] } else {
                    DOWN[if lit { 3 } else if side < 0 { 2 } else { 1 }]
                });
            }
        }
    }
}

/// Across his chest, with a coil of it at his hip.
fn shoulder_rope(c: &mut Canvas) {
    for n in 0..=26 {
        let t = n as f32 / 26.0;
        let (x, y) = (MID - 9 + (t * 19.0) as i32, FOOT - 28 + (t * 17.0 + (t * 3.1).sin() * 2.0) as i32);
        c.rect(x, y, 2, 3, ROPE[1]);
        c.set(x, y, ROPE[2]);
        if n % 3 == 0 {
            c.rect(x, y + 1, 1, 2, ROPE[0]);
        }
    }
    for (dx, dy) in (-5..=5).flat_map(|dy| (-4..=4).map(move |dx| (dx, dy))) {
        let far = (dx as f32 / 3.9).hypot(dy as f32 / 5.2);
        if (0.42..=1.0).contains(&far) {
            let ring = (far * 5.0 + (dx - dy) as f32 * 0.35).rem_euclid(2.0) < 0.9;
            c.set(MID + 10 + dx, FOOT - 9 + dy, ROPE[if ring { 0 } else if dx + dy < 0 { 2 } else { 1 }]);
        }
    }
}

const HEAD: [&str; 14] = [
    "....DDDDD",
    "..DDDDDDD",
    ".DDDDDDDD",
    ".DDDDDDDD",
    "DDDDDDDDD",
    "DDDDDDDDD",
    "DDDDDDDDD",
    "DDDDDDDDD",
    "DDDDDDDDD",
    "DDDDDDDDD",
    ".DDDDDDDD",
    ".DDDDDDDD",
    "..DDDDDDD",
    "....DDDDD",
];

fn face(c: &mut Canvas, y: i32) {
    both(c, y, &HEAD, |_, x, dy| {
        Some(match (x, dy) {
            (8, _) | (7, 9..) | (_, 13) => DOWN[1],
            (..-3, ..5) => DOWN[3],
            _ => DOWN[2],
        })
    });
    // A little tuft behind each cheek that has never lain flat.
    both(c, y + 9, &["D.........", ".DD.......", "..D......."], |_, x, _| Some(DOWN[if x > 0 { 1 } else { 2 }]));
}

fn eyes(c: &mut Canvas, y: i32, pose: Pose) {
    // Bare skin around them, as pelicans have, and brows of an old man.
    both(c, y + 4, &[".PPPP...", "PPPPPP..", "PPPPPP..", "PPPPPP..", "PPPPPP..", ".PPPP..."], |_, x, dy| {
        Some(if dy == 5 || x == 7 { shade(PINK, 90) } else { PINK })
    });
    let up = (pose == Pose::Happy) as i32;
    both(c, y + 2 - up, &["...WWW..", ".WWWW...", "WW......"], |_, _, _| Some(DOWN[3]));
    match pose {
        Pose::Blink => both(c, y + 7, &[".KKK..."], |_, _, _| Some(shade(PINK, 46))),
        Pose::Happy => both(c, y + 5, &[".KK....", "K..K..."], |_, _, _| Some(INK)),
        _ => {
            let down = matches!(pose, Pose::Busy0 | Pose::Busy1) as i32;
            for x in [MID - 6, MID + 4] {
                c.rect(x, y + 5 + down, 2, 3 - down, INK);
                c.rect(x, y + 8, 2, 1, EYE);
                c.set(x, y + 5 + down, 0xFFFDF4);
            }
        }
    }
}

/// Long and broad, resting on his chest, with the big soft pouch below it.
fn bill(c: &mut Canvas, y: i32, pose: Pose) {
    let open = match pose {
        Pose::TalkA => 1,
        Pose::TalkB | Pose::Happy => 3,
        _ => 0,
    };
    let long = 16;
    // The pouch is wider than the bill, and sinks when he opens it.
    for dy in 3..long + open {
        let t = (dy - 3) as f32 / (long + open - 4) as f32;
        let half = (2.6 + (t * 1.9).min(1.0) * 3.6 - (t - 0.45).max(0.0).powi(2) * 15.0 + open as f32 * 0.35).round() as i32;
        for x in -half..half {
            let level = if x < -half + 2 { 2 } else if x >= half - 2 || dy > long + open - 4 { 0 } else { 1 };
            c.set(MID + x, y + dy, POUCH[level]);
        }
    }
    // Between the two it is dark.
    if open > 0 {
        for dy in 6..long - 1 + open {
            let half = if dy > long - 3 { 2 } else { 3 + (open > 1 && dy > 8) as i32 };
            c.rect(MID - half, y + dy, half * 2, 1, 0x5A2434);
        }
        if open > 1 {
            c.rect(MID - 1, y + long - 1, 2, 2, 0xD9637A);
        }
    }
    for dy in 0..long - open {
        let half = match dy {
            0 => 1,
            1..=3 => 2,
            _ if dy > long - open - 3 => 1,
            _ => if dy < 7 { 2 } else { 3 },
        };
        for x in -half..half {
            let level = if x == half - 1 { 1 } else if x == -half { 3 } else { 2 };
            c.set(MID + x, y + dy, BILL[level]);
        }
        if dy > 3 && dy < long - open - 3 {
            c.set(MID, y + dy, BILL[1]);
        }
    }
    // The hook at its end.
    c.rect(MID - 1, y + long - open - 2, 2, 2, BILL[0]);
    c.set(MID - 1, y + 2, BILL[0]);
}

const CAP: [&str; 9] = [
    "....WWWWWW",
    "..WWWWWWWW",
    ".WWWWWWWWW",
    "WWWWWWWWWW",
    ".WWWWWWWWW",
    "..NNNNNNNN",
    "..GGGGGGGG",
    ".NNNNNNNNN",
    "..NNNNNNN.",
];

/// The soft white top of a captain's cap sits a little askew.
fn cap(c: &mut Canvas, y: i32) {
    both(c, y, &CAP, |l, x, dy| {
        Some(match l {
            'W' => DOWN[if x > 5 || dy == 4 { 1 } else if x < -3 && dy < 3 { 3 } else { 2 }],
            'G' => GOLD[if x > 4 { 0 } else { 1 }],
            _ if dy == 7 => NAVY[if x < -3 { 3 } else if x > 5 { 1 } else { 2 }],
            _ if dy == 8 => NAVY[0],
            _ => NAVY[if x < -4 { 2 } else { 1 }],
        })
    });
    // An anchor on its front.
    c.stamp(MID - 3, y, &["..gG..", "..GG..", ".GGGG.", "G.GG.D", "GGGGDD", ".GGDD."], false, |l, _, _| {
        Some(GOLD[match l { 'g' => 2, 'G' => 1, _ => 0 }])
    });
}

/// The rope in front of him, one more turn of it in every second picture.
fn coil(c: &mut Canvas, more: bool) {
    let (cx, cy) = (MID as f32 - 0.5, FOOT as f32 - 11.0);
    let turns = if more { 3 } else { 2 };
    for (dx, dy) in (-7..=7).flat_map(|dy| (-10..=10).map(move |dx: i32| (dx, dy))) {
        let far = (dx as f32 / 9.4).hypot(dy as f32 / 5.4);
        if (0.45..=1.0).contains(&far) {
            let strand = ((far - 0.45) * 2.0 * turns as f32 + dx as f32 * 0.06).fract();
            let twist = (dx * 2 + dy * 3).rem_euclid(5) == 0;
            let tone = if strand < 0.24 || twist { 0 } else if dy < 0 { 2 } else { 1 };
            c.set((cx + dx as f32).round() as i32, (cy + dy as f32) as i32, ROPE[tone]);
        }
    }
    // Its loose end.
    for k in 0..if more { 5 } else { 9 } {
        c.rect(MID + 8 + (k / 3) % 2, FOOT - 9 + k, 2, 1, ROPE[1 + (k % 2) as usize]);
    }
}
