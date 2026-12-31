//! What holds a pup: a golden birdcage with a cushion in it, and a leash with
//! its collar.

use crate::canvas::{Canvas, shade};
use pup_shared::hold::LONG;
use pup_shared::look::Look;
use pup_shared::proto::Dir;
use std::f32::consts::{FRAC_PI_2, PI};

pub const W: i32 = 52;
pub const H: i32 = 75;
/// The middle of the floor, where the pup stands.
pub const FEET: (i32, i32) = (26, 64);

/// Half the width of the cage and half its depth.
const RX: f32 = 21.0;
const RY: f32 = 7.0;
/// Where the bars bend inwards, and how high the roof is above that.
const WALL: f32 = 32.0;
const ROOF: f32 = 18.0;

const GOLD: [u32; 4] = [0xFFF1B8, 0xF9C95A, 0xD98F3C, 0x9C5A38];
const CUSHION: [u32; 4] = [0xE9C9F2, 0xCFA0E0, 0xA974C4, 0x7C4E9C];

/// Angles of the bars on the right of the front, seen from above. The left and
/// the back have the same; the middle stays free for the face.
const BARS: [f32; 3] = [0.16, 0.64, 1.13];

/// The half behind the pup, with the floor, or the half in front of it.
pub fn cage(front: bool) -> Canvas {
    let mut c = Canvas::new(W, H);
    let (cx, cy) = (FEET.0 as f32, FEET.1 as f32 - 2.0);
    let side = if front { 1.0 } else { -1.0 };
    // A point of the round wall, `up` pixels high, `wide` times its width.
    let at = |angle: f32, up: f32, wide: f32| {
        let (x, y) = (cx + RX * wide * angle.cos(), cy + side * RY * wide * angle.sin() - up);
        (x.round() as i32, y.round() as i32)
    };
    if !front {
        // The tray, the cushion on it, and its folds.
        c.ellipse(cx, cy + 4.0, RX + 1.0, RY + 1.0, GOLD[3]);
        c.ellipse(cx, cy, RX, RY, shade(CUSHION[3], 80));
        c.ellipse(cx, cy - 0.5, RX - 2.0, RY - 1.0, CUSHION[2]);
        c.ellipse(cx - 1.0, cy - 1.5, RX - 4.0, RY - 2.5, CUSHION[1]);
        c.ellipse(cx - 4.0, cy - 2.5, RX - 11.0, RY - 5.0, CUSHION[0]);
    }
    let ring = |c: &mut Canvas, up: f32, wide: f32, tall: i32, bright: bool| {
        for n in 0..=80 {
            let angle = PI * n as f32 / 80.0;
            let (x, y) = at(angle, up, wide);
            // The light comes from the upper left.
            let lit = 1 + (angle < PI * 0.62) as usize + (angle < PI * 0.2) as usize;
            for k in 0..tall {
                let tone = if !front { 3 } else if k == 0 && bright && angle > PI * 0.35 { lit - 1 } else { (lit + (k > 1) as usize).min(3) };
                c.set(x, y + k, GOLD[tone]);
            }
        }
    };
    ring(&mut c, 0.0, 1.0, if front { 5 } else { 1 }, true);
    for angle in BARS.iter().flat_map(|a| [*a, PI - a]) {
        let mut last = at(angle, 0.0, 1.0);
        for n in 1..=24 {
            // Straight up first, then along the roof.
            let (up, wide) = if n <= 4 {
                (WALL * n as f32 / 4.0, 1.0)
            } else {
                let t = (n - 4) as f32 / 20.0 * FRAC_PI_2;
                (WALL + ROOF * t.sin(), t.cos())
            };
            let next = at(angle, up, wide);
            let tone = if !front { 3 } else if angle > PI * 0.5 { 1 } else { 2 };
            c.line(last, next, GOLD[tone]);
            last = next;
        }
        if front {
            let (x, y) = at(angle, WALL * 0.86, 1.0);
            c.rect(x, y, 1, 9, GOLD[0]);
        }
    }
    ring(&mut c, WALL, 1.0, 2, true);
    if front {
        // The knob with the ring to carry it by, and a heart for a lock.
        let top = (cy - WALL - ROOF) as i32;
        let cx = cx as i32;
        c.rect(cx - 3, top - 1, 7, 3, GOLD[1]);
        c.rect(cx - 3, top - 1, 3, 1, GOLD[0]);
        c.rect(cx + 1, top + 1, 3, 1, GOLD[2]);
        c.stamp(cx - 3, top - 7, &["..ggg..", ".g...d.", ".g...d.", ".g...d.", "..gdd.."], false, |l, _, _| {
            Some(GOLD[if l == 'g' { 1 } else { 2 }])
        });
        c.outline();
        let heart = ["kkk.kkk", "krwkrrk", "krrrrrk", "krrrrdk", ".krrdk.", "..kdk..", "...k..."];
        c.stamp(cx - 3, cy as i32 + RY as i32 - 2, &heart, false, |l, _, _| {
            Some(match l {
                'k' => 0x4A2440,
                'w' => 0xFFE3EA,
                'd' => 0xB93A63,
                _ => 0xF0557C,
            })
        });
    } else {
        c.outline();
    }
    c
}

/// How long the cage falls before it is down.
const FALL_MS: i32 = 420;

/// How far the cage is above the ground `age` milliseconds after it came down,
/// `None` while it is out of sight.
pub fn fall(age: i32) -> Option<i32> {
    match age {
        a if a < -FALL_MS => None,
        a if a < 0 => {
            let t = (a + FALL_MS) as f32 / FALL_MS as f32;
            Some(((1.0 - t * t) * 150.0) as i32)
        }
        // It hops once more.
        a if a < 200 => Some(a * (200 - a) / 2500),
        _ => Some(0),
    }
}

/// The same after it was opened.
pub fn rise(age: i32) -> i32 {
    ((age as f32 / 700.0).powi(2) * 190.0) as i32
}

/// Leash and collar: light, colour and shade.
const TINTS: [[u32; 3]; 5] = [
    [0xFF9DB0, 0xEC4F74, 0x7E2450],
    [0x9CF0EA, 0x2FB6B8, 0x175A74],
    [0xFFE9A0, 0xF0A83C, 0x8A4A2C],
    [0xE4C4FF, 0xA26BE0, 0x4E2C86],
    [0xD4F3A0, 0x74BE50, 0x2E6644],
];

/// Every pup has a leash of its own colour.
pub fn tint(look: &Look) -> [u32; 3] {
    let sum = look.colors.iter().fold(0u32, |sum, c| sum.wrapping_mul(31).wrapping_add(*c));
    TINTS[(sum >> 7) as usize % TINTS.len()]
}

/// One of two pups with a leash between them: where its feet are, and how it
/// stands there.
#[derive(Clone, Copy)]
pub struct End {
    pub x: i32,
    pub y: i32,
    pub lift: i32,
    pub sits: bool,
    pub dir: Dir,
}

/// The collar of one pup and the leash to the paw of the other one.
pub fn bind(c: &mut Canvas, by: End, held: End, tint: [u32; 3]) {
    let way = match held.dir {
        Dir::Down => Some(0),
        Dir::Up => None,
        Dir::Left => Some(-1),
        Dir::Right => Some(1),
    };
    let neck = (held.x, held.y - held.lift - if held.sits { 8 } else { 10 });
    let side = (held.x - by.x).signum();
    let hand = (by.x + side * 7, by.y - by.lift - if by.sits { 7 } else { 9 });
    let end = (neck.0 - side * 4, neck.1 + 1);
    let far = ((end.0 - hand.0) as f32).hypot((end.1 - hand.1) as f32);
    // It never lies on the ground.
    let sag = ((LONG as f32 - far) * 0.3).clamp(0.0, 7.0);
    collar(c, neck, way, tint);
    leash(c, hand, end, sag, tint);
}

/// The collar around a neck; `way` is where the tag hangs, 0 for a pup seen
/// from behind.
fn collar(c: &mut Canvas, (x, y): (i32, i32), way: Option<i32>, tint: [u32; 3]) {
    let half: i32 = if way == Some(0) || way.is_none() { 4 } else { 3 };
    for dx in -half..=half {
        let low = (dx.abs() < half - 1) as i32;
        c.set(x + dx, y + low - 1, tint[if dx < 0 { 0 } else { 1 }]);
        c.set(x + dx, y + low, tint[1]);
        c.set(x + dx, y + low + 1, tint[2]);
    }
    if let Some(way) = way {
        let x = x + way * 3;
        c.rect(x - 1, y + 2, 3, 3, 0x6E3E2C);
        c.rect(x - 1, y + 2, 2, 2, 0xFFE08A);
        c.set(x, y + 3, 0xE59A3C);
    }
}

/// The leash from a paw to a collar. It hangs through when there is some left.
fn leash(c: &mut Canvas, hand: (i32, i32), neck: (i32, i32), sag: f32, tint: [u32; 3]) {
    let (dx, dy) = ((neck.0 - hand.0) as f32, (neck.1 - hand.1) as f32);
    let steps = ((dx.abs().max(dy.abs()) + sag * 2.0) * 1.5).max(1.0) as i32;
    let point = |n: i32| {
        let t = n as f32 / steps as f32;
        let y = hand.1 as f32 + dy * t + t * (1.0 - t) * 4.0 * sag;
        ((hand.0 as f32 + dx * t).round() as i32, y.round() as i32)
    };
    for n in 0..=steps {
        let (x, y) = point(n);
        c.set(x, y + 1, tint[2]);
        c.set(x + 1, y + 1, tint[2]);
    }
    for n in 0..=steps {
        let (x, y) = point(n);
        c.set(x, y, tint[if n * 3 < steps { 0 } else { 1 }]);
    }
    // The loop around the paw.
    c.stamp(hand.0 - 2, hand.1 - 1, &[".tt.", "t..d", "t..d", ".dd."], false, |l, _, _| Some(tint[if l == 't' { 1 } else { 2 }]));
}
