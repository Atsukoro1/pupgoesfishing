//! What makes the room breathe. All of it is slow, as he is.

use super::brush::*;
use super::ground::{round, stream};
use crate::canvas::Canvas;
use pup_shared::map::hash;
use std::f32::consts::TAU;

/// Something small: picture, x of its left edge, y of its foot.
type Piece = (Canvas, i32, i32);

/// In front of everything.
const NEAR: i32 = 250;

/// On the ground or on a wall: in front of what is further back, and behind
/// every pup that stands further down.
const HERE: i32 = 0;

/// Draws into a small box whose upper left corner is at a point of the room.
/// The picture reaches down to `foot`, or ends where the box does.
fn piece((x, y): (i32, i32), (w, h): (i32, i32), foot: i32, draw: impl FnOnce(&mut Canvas)) -> Piece {
    let mut own = Canvas::new(w, h);
    draw(&mut own);
    if foot == HERE {
        return (own, x, y + h);
    }
    let mut c = Canvas::new(w, foot - y);
    c.draw(&own, 0, 0, false);
    (c, x, foot)
}

/// How far something is that takes `every` milliseconds, from 0.0 to 1.0.
fn part_of(ms: u32, every: u32, late: u32) -> f32 {
    (ms.wrapping_add(late) % every) as f32 / every as f32
}

pub fn all(ms: u32) -> Vec<Piece> {
    let mut all = Vec::new();
    water(&mut all, ms);
    clock(&mut all, ms);
    snails(&mut all, ms);
    steam(&mut all, ms);
    pollen(&mut all, ms);
    petal(&mut all, ms);
    lodger(&mut all, ms);
    all
}

/// Specks that float through the beams and light up in them.
fn pollen(all: &mut Vec<Piece>, ms: u32) {
    for n in 0..18 {
        let r = |k: i32| (hash(n, k, 140) % 1000) as f32 / 1000.0;
        let t = part_of(ms, 14_000 + (r(1) * 9_000.0) as u32, (r(2) * 20_000.0) as u32);
        let y = 44.0 + r(3) * 90.0 + t * 26.0;
        let x = [122.0, 122.0, 154.0, 214.0][n as usize % 4] + y * 0.52 + (r(4) - 0.5) * 26.0 + (t * TAU * 1.5 + n as f32).sin() * 5.0;
        let seen = (t * TAU / 2.0).sin();
        if seen < 0.3 {
            continue;
        }
        let large = n % 5 == 0 && seen > 0.7;
        all.push(piece((x as i32, y as i32), (3, 3), NEAR, |c| {
            c.glow(1, 1, if seen > 0.6 { 0xFFF4C4 } else { 0xF2CC78 });
            if large {
                for (dx, dy) in [(0, 1), (2, 1), (1, 0), (1, 2)] {
                    c.glow(dx, dy, 0xE8C070);
                }
            }
        }));
    }
}

/// The skin of a snail, from dark to light.
const SKIN: [u32; 4] = [0xA87C70, 0xCFA488, 0xEBCBA4, 0xFFF0D0];

/// A snail looks right. Its house, and on it what it has to bring somewhere.
fn snail(c: &mut Canvas, long: bool, load: usize) {
    let (shell, load): (&Ramp, &[&str]) = [(&BLUSH, [".gg.", "g...", ".rr.", "rRr."].as_slice()), (&HONEY, &["....", "wwwww", "wvrvw", "wwwww"]), (&GREEN, &["....", "bbb.", "bBbb", "bbb."])][load % 3];
    part(c, |c| c.stamp(4, 2, load, false, |l, _, _| Some(match l { 'g' => GREEN[4], 'r' => 0xE85A70, 'R' => 0xFFB0B0, 'w' => 0xFFF6E4, 'v' => 0xD8C4B0, 'B' => 0xFFFFFF, _ => 0x8CC4D0 })));
    let reach = long as i32;
    part(c, |c| {
        c.stamp(9 + reach, 5, &[".k.k.", ".4.4.", ".4.3.", ".554.", "55654", "4p554", ".443.", ".43.."], false, |l, _, _| Some(match l { 'k' => 0x2A2232, 'p' => 0xF0A0A0, _ => SKIN[l as usize - '3' as usize] }));
        c.stamp(1 - reach, 12, if long { &["..555555555555.", "444444444444444"] } else { &["..5555555555.", "4444444444444"] }, false, |l, _, _| Some(SKIN[l as usize - '3' as usize]));
    });
    part(c, |c| c.stamp(3, 6, &["..444..", ".45543.", "4532432", "4524232", "3433322", ".32221."], false, |l, _, _| Some(shell[l as usize - '0' as usize])));
    c.rect(3, 12, 8, 1, SKIN[2]);
}

/// They bring things to where he wanted them last week.
fn snails(all: &mut Vec<Piece>, ms: u32) {
    for (n, start) in [0.19f32, 0.6, 0.85].into_iter().enumerate() {
        let t = (start + part_of(ms, 900_000, 0)).fract();
        let way = round();
        let ((x, y, r), (ahead, _, _)) = (way(t), way((t + 0.01).fract()));
        // At the outer edge, where nobody steps on them.
        let (x, y) = (x as i32, (y + if y > 195.0 { r * 0.55 } else { -r * 0.6 }) as i32);
        let long = (ms / 700 + n as u32) % 2 == 0;
        let mut own = Canvas::new(17, 15);
        snail(&mut own, long, n);
        all.push(piece((x - 8, y - 14), (17, 15), y + 1, |c| c.draw(&own, 0, 0, ahead < x as f32)));
    }
}

/// Drops, rings in the basin, and light that runs down the stream.
fn water(all: &mut Vec<Piece>, ms: u32) {
    let step = (ms / 170 % 6) as i32;
    all.push(piece((314, 109), (28, 26), HERE, |c| {
        for k in 0..4 {
            c.set(12, (k * 6 + step) % 18, WATER[7]);
            c.set(13, (k * 6 + step + 3) % 18, WATER[6]);
        }
        for (x, y, dx, dy) in within((12.0, 19.0), (2.0 + step as f32 * 1.3, 1.0 + step as f32 * 0.5)) {
            if dx * dx + dy * dy > 0.6 && y > 17 {
                c.set(x, y, WATER[if step < 4 { 6 } else { 5 }]);
            }
        }
    }));
    let way = stream();
    for n in 0..9 {
        let t = 0.12 + (n as f32 / 9.0 + part_of(ms, 21_000, 0)).fract() * 0.76;
        let (x, y, r) = way(t);
        let (x, y) = ((x + (n as f32 * 2.4).sin() * r * 0.5) as i32, y as i32);
        // Not over the stones that lie in it.
        if super::STONES.iter().any(|s| ((x as f32 - s.0.0) / (s.1.0 + 2.0)).powi(2) + ((y as f32 - s.0.1 - 1.0) / (s.1.1 + 4.0)).powi(2) < 1.0) || y > 216 {
            continue;
        }
        all.push(piece((x - 1, y), (4, 2), HERE, |c| {
            c.rect(0, 0, if (ms / 340 + n) % 3 == 0 { 4 } else { 2 }, 1, WATER[6]);
            c.set(1, 1, WATER[5]);
        }));
    }
}

/// A ladybird walks around the dial once a minute. It is the small hand.
fn clock(all: &mut Vec<Piece>, ms: u32) {
    let a = part_of(ms, 60_000, 0) * TAU - TAU / 4.0;
    let (x, y) = ((259.0 + a.cos() * 7.6) as i32, (73.0 + a.sin() * 7.6) as i32);
    all.push(piece((x - 1, y - 1), (3, 3), HERE, |c| {
        c.rect(0, 0, 3, 2, 0xD8485A);
        c.set(1, 0, 0x3A2342);
        c.set(if ms / 400 % 2 == 0 { 0 } else { 2 }, 2, 0x3A2342);
    }));
}

/// Somebody's tea is still warm.
fn steam(all: &mut Vec<Piece>, ms: u32) {
    for n in 0..2 {
        let t = part_of(ms, 2_600, n * 1_300);
        let x = 147.0 + (t * 5.0 + n as f32 * 2.0).sin() * 2.0;
        if t < 0.85 {
            all.push(piece((x as i32, 178 - (t * 13.0) as i32), (2, 3), 212, |c| {
                c.set(0, 1, if t < 0.5 { 0xF2E0C4 } else { 0xB89CA0 });
                if t < 0.6 {
                    c.set(1, 0, 0xDEC4AC);
                }
            }));
        }
    }
}

/// Now and then a petal comes down from the roof.
fn petal(all: &mut Vec<Piece>, ms: u32) {
    for (n, x, every) in [(0, 146.0, 17_000), (1, 244.0, 23_000), (2, 86.0, 29_000)] {
        let t = part_of(ms, every, n * 9_000) * 2.2;
        if t < 1.0 {
            let (px, py) = ((x + t * 26.0 + (t * 15.0).sin() * 6.0) as i32, (20.0 + t * 160.0) as i32);
            all.push(piece((px, py), (3, 2), NEAR, |c| {
                let turned = (t * 15.0).cos() > 0.0;
                c.set(0, turned as i32, BLUSH[5]);
                c.set(1, 0, BLUSH[6]);
                c.set(1, 1, BLUSH[4]);
                c.set(2, !turned as i32, BLUSH[4]);
            }));
        }
    }
}

/// The bird in the hole opens its eyes sometimes, and looks who is there.
fn lodger(all: &mut Vec<Piece>, ms: u32) {
    if ms % 11_000 < 2_600 {
        let side = (ms % 11_000 > 1_300) as i32;
        all.push(piece((84, 73), (5, 2), HERE, |c| {
            for x in [0, 3] {
                c.rect(x, 0, 2, 2, 0x3A2342);
                c.set(x + side, 0, 0xFFFFFF);
            }
        }));
    }
}
