//! Furniture that grows, and what else he looks after.

use super::brush::*;
use super::house::leaf;
use crate::art_props::{self, CORAL, cap};
use crate::canvas::{Canvas, LIT};
use pup_shared::map::{Prop, hash};
use std::f32::consts::{PI, TAU};

/// A thing of the game, with its foot on a point.
pub fn put(c: &mut Canvas, kind: Prop, look: usize, (x, y): (i32, i32), shade: i32) {
    let it = art_props::draw(kind, look);
    if it.shadow > 0 {
        shadow(c, (x as f32 + 2.0, y as f32), (it.shadow as f32 + 5.0, 4.5), 0.6);
    }
    c.draw(&shaded(it.art, shade), x - it.foot.0, y - it.foot.1, false);
}

fn twig(c: &mut Canvas, ramp: &Ramp, lift: f32, steps: i32, path: impl Fn(f32) -> (f32, f32, f32)) {
    branch(c, ramp, steps, |_, _| lift, 0.0, path);
}

/// A chair as it grows: `s` is 1.0 when it is ripe. The seat is where one sits.
pub fn chair(c: &mut Canvas, (x, seat): (f32, f32), s: f32, lift: f32) {
    let (w, leg, back) = (11.0 * s, 8.0 * s, 31.0 * s);
    let thick = (1.9 * s).max(0.9);
    part(c, |c| {
        // Two shoots that found each other at the top.
        for side in [-1.0f32, 1.0] {
            twig(c, &BARK, lift + 0.5, 90, |t| {
                let y = seat + leg * 0.2 - t * (back + leg * 0.2);
                (x + side * w * (0.86 + (t * PI).sin() * 0.22) * (1.0 - t.powi(5)), y, thick * (1.15 - t * 0.35))
            });
        }
        if s > 0.5 {
            twig(c, &BARK, lift - 0.3, 50, |t| (x + (t * 5.0).sin() * 1.6 * s, seat - t * back * 0.9, thick * 0.7));
            twig(c, &BARK, lift - 0.3, 50, |t| (x - w * 0.9 + t * w * 1.8, seat - back * 0.52 - (t * PI).sin() * 3.0 * s, thick * 0.6));
        }
    });
    // Legs that are roots.
    part(c, |c| {
        for (dx, out) in [(-0.8f32, -1.4f32), (0.8, 1.4), (-0.35, -0.5), (0.4, 0.6)] {
            twig(c, &BARK, lift, 40, |t| (x + w * (dx + (out - dx) * t * t), seat + 2.0 * s + t * leg, thick * (1.1 - t * 0.5)));
        }
    });
    part(c, |c| {
        for (px, py, dx, dy) in within((x, seat + 1.0), (w * 1.12, (4.6 * s).max(1.6))) {
            c.set(px, py, tone(&MOSS, 4.6 - dx * 0.9 - dy * 1.5 + lift, px, py));
        }
    });
}

/// A pot of clay that he has turned himself.
fn clay(c: &mut Canvas, (x, foot): (i32, i32), (half, high): (i32, i32), lift: f32) {
    part(c, |c| {
        for (px, py) in (foot - high..=foot).flat_map(|y| (x - half..=x + half).map(move |x| (x, y))) {
            let t = (py - foot + high) as f32 / high as f32;
            let wide = half as f32 * (1.0 - t * t * 0.3) + 0.3;
            let across = (px - x) as f32 / wide;
            if across.abs() <= 1.0 {
                c.set(px, py, tone(&CLAY, 3.9 - (across + 0.35).abs() * 2.4 + lift, px, py));
            }
        }
    });
    part(c, |c| {
        for (px, py) in (foot - high - 2..=foot - high).flat_map(|y| (x - half - 1..=x + half + 1).map(move |x| (x, y))) {
            let across = (px - x) as f32 / (half + 1) as f32;
            c.set(px, py, tone(&CLAY, 5.0 - (across + 0.35).abs() * 2.4 + lift - (py == foot - high) as i32 as f32, px, py));
        }
    });
}

/// A label on a stick, with the face of whoever will get the chair: he
/// forgets names.
fn face(c: &mut Canvas, (x, y): (i32, i32), fur: u32, ear: u32) {
    part(c, |c| {
        c.rect(x + 3, y + 7, 1, 6, BARK[5]);
        c.rect(x, y, 7, 7, CREAM[4]);
        c.rect(x, y + 6, 7, 1, CREAM[2]);
    });
    c.stamp(x + 1, y + 1, &["e...e", "fffff", "fkfkf", "fffff", ".fkf."], false, |l, _, _| Some(match l { 'e' => ear, 'f' => fur, _ => 0x2A2232 }));
}

/// The nursery: a chair in four ages.
pub fn nursery(c: &mut Canvas) {
    for (x, y, r) in [(89, 168, 10.0), (57, 175, 11.0), (43, 190, 13.0), (68, 208, 16.0)] {
        shadow(c, (x as f32 + 2.0, y as f32), (r, 4.5), 0.65);
    }
    // First two leaves.
    clay(c, (89, 168), (5, 6), -0.3);
    part(c, |c| twig(c, &GREEN, 0.3, 14, |t| (89.0 + t, 160.0 - t * 5.0, 0.7)));
    leaf(c, (90, 155), 1, false);
    leaf(c, (88, 156), -1, false);
    // Then something that could become a seat.
    clay(c, (57, 176), (6, 7), -0.5);
    chair(c, (57.0, 162.0), 0.42, -0.2);
    leaf(c, (58, 148), 1, true);
    // Then it gets a back.
    clay(c, (42, 191), (8, 8), -0.3);
    chair(c, (42.0, 175.0), 0.62, 0.0);
    leaf(c, (43, 156), 1, true);
    leaf(c, (34, 169), -1, false);
    // This one will have to come out of its pot soon.
    clay(c, (68, 209), (10, 9), 0.1);
    chair(c, (68.0, 190.0), 0.84, 0.4);
    leaf(c, (70, 164), 1, true);
    leaf(c, (58, 176), -1, true);
    part(c, |c| for (x, to) in [(60.0, 56.0), (76.0, 81.0)] {
        twig(c, &BARK, 0.4, 20, |t| (x + (to - x) * t, 200.0 + t * 11.0, 1.1));
    });
    face(c, (84, 203), 0xE8954A, 0xB05A3C);
}

/// A wreath of pointed petals.
fn petals(c: &mut Canvas, (x, y): (f32, f32), r: f32, count: f32, turn: f32, lift: f32) {
    for (px, py, dx, dy) in within((x, y), (r, r)) {
        let along = (dy.atan2(dx) / TAU * count + turn).rem_euclid(1.0) - 0.5;
        let d = dx.hypot(dy);
        let wide = (1.0 - ((d - 0.66) / 0.36).powi(2)).max(0.0).sqrt() * 0.47;
        if along.abs() < wide || d < 0.6 {
            let crease = (along.abs() < 0.08 && d < 0.85) as i32 as f32 * 0.9;
            c.set(px, py, tone(&HONEY, 4.4 - dx * 0.9 - dy * 1.3 - along * 2.2 - crease - (1.0 - d) * 1.6 + lift, px, py));
        }
    }
}

fn stalk(c: &mut Canvas, foot: (f32, f32), head: (f32, f32), bend: f32, thick: f32) {
    part(c, |c| twig(c, &GREEN, 0.0, 120, |t| {
        (foot.0 + (head.0 - foot.0) * t + (t * PI).sin() * bend, foot.1 + (head.1 - foot.1) * t, thick * (1.2 - t * 0.4))
    }));
}

fn blade(c: &mut Canvas, (x, y): (f32, f32), (dx, dy): (f32, f32), wide: f32, lift: f32) {
    part(c, |c| {
        for n in 0..=60 {
            let t = n as f32 / 60.0;
            let (cx, cy) = (x + dx * t, y + dy * (t * PI * 0.62).sin() / 0.93);
            let half = (t * PI).sin().powf(0.7) * wide;
            for k in -(half as i32)..=half as i32 {
                let side = k as f32 / wide;
                c.set(cx as i32, cy as i32 + k, tone(&GREEN, 3.0 - side * 1.6 - (k == 0) as i32 as f32 * 1.0 + lift, cx as i32, cy as i32 + k));
                c.set(cx as i32 + 1, cy as i32 + k, tone(&GREEN, 3.0 - side * 1.6 - (k == 0) as i32 as f32 * 1.0 + lift, cx as i32 + 1, cy as i32 + k));
            }
        }
    });
}

/// Clocks: one that goes, one that is not quite awake, and a bud.
pub fn clocks(c: &mut Canvas) {
    shadow(c, (274.0, 148.0), (34.0, 7.0), 0.6);
    // The bud.
    stalk(c, (300.0, 146.0), (306.0, 104.0), 4.0, 1.5);
    part(c, |c| {
        for (x, y, dx, dy) in within((306.0, 98.0), (5.0, 7.5)) {
            let green = dy > -0.1 + (dx * 7.0).cos() * 0.25;
            c.set(x, y, tone(if green { &GREEN } else { &HONEY }, 3.8 - dx * 1.6 - dy * 0.8, x, y));
        }
    });
    // Half open: the dial looks out between the petals.
    stalk(c, (284.0, 148.0), (282.0, 94.0), -5.0, 1.7);
    part(c, |c| for n in 0..5 {
        let a = PI * (1.1 + n as f32 * 0.2);
        ball(c, (281.0 + a.cos() * 6.5, 86.0 + a.sin() * 6.0), (3.4, 5.4), &HONEY, -0.3);
    });
    part(c, |c| ball(c, (281.0, 86.0), (6.0, 5.6), &CREAM, 0.4));
    c.line((281, 86), (281, 82), 0x3A2342);
    c.line((281, 86), (284, 85), 0x3A2342);
    part(c, |c| for n in 0..4 {
        let a = PI * (0.14 + n as f32 * 0.24);
        ball(c, (281.0 + a.cos() * 7.4, 89.0 + a.sin() * 5.4), (3.6, 4.4), &HONEY, 0.2);
    });
    // And the one by which he waters.
    stalk(c, (262.0, 150.0), (259.0, 80.0), 7.0, 2.0);
    for (turn, r, lift) in [(0.5, 20.0, -0.9), (0.0, 17.5, 0.3)] {
        part(c, |c| petals(c, (259.0, 73.0), r, 13.0, turn, lift));
    }
    part(c, |c| ball(c, (259.0, 73.0), (9.6, 9.6), &CREAM, 0.6));
    for (x, y) in [(259, 66), (259, 80), (252, 73), (266, 73)] {
        c.set(x, y, 0x8A4A40);
    }
    c.line((259, 73), (259, 67), 0x3A2342);
    c.line((259, 73), (263, 75), 0x3A2342);
    c.set(259, 73, 0xC0647A);
    for (at, to, wide, lift) in [((262.0, 148.0), (-18.0, -20.0), 3.6, 0.2), ((264.0, 146.0), (15.0, -26.0), 3.6, -0.4), ((285.0, 148.0), (-13.0, -12.0), 3.0, 0.4), ((286.0, 147.0), (13.0, -18.0), 3.0, 0.0), ((301.0, 147.0), (11.0, -14.0), 2.6, -0.2)] {
        blade(c, at, to, wide, lift);
    }
}

/// A table that came up after rain.
pub fn table() -> Canvas {
    let mut c = Canvas::new(62, 44);
    let (x, top) = (31.0, 19.0);
    part(&mut c, |c| {
        twig(c, &CREAM, 0.0, 60, |t| (x + (t * 3.0).sin(), 38.0 - t * 15.0, 7.5 - t * 2.0 + (0.2 - t).max(0.0) * 9.0));
    });
    part(&mut c, |c| {
        // Gills below the edge, then the flat cap.
        for (px, py, dx, dy) in within((x, top + 3.5), (26.0, 9.0)) {
            let gill = ((dx * 34.0).sin() > 0.3) as i32 as f32;
            c.set(px, py, tone(&CREAM, 2.6 - gill * 1.3 - dx * 0.8 - dy * 0.4, px, py));
        }
    });
    part(&mut c, |c| {
        for (px, py, dx, dy) in within((x, top), (27.0, 9.4)) {
            let rim = dx * dx + dy * dy > 0.82 && dy > 0.0;
            c.set(px, py, tone(&BLUSH, 3.9 - dx * 0.9 - dy * 0.5 - rim as i32 as f32 * 1.5, px, py));
        }
        for (sx, sy, r) in [(12.0, 16.0, 3.4), (22.0, 12.6, 2.2), (47.0, 22.0, 3.4), (34.0, 25.0, 2.6), (19.0, 24.0, 2.2), (51.0, 15.5, 2.0)] {
            for (px, py, _, dy) in within((sx, sy), (r, r * 0.55)) {
                c.set(px, py, CREAM[if dy < 0.0 { 6 } else { 5 }]);
            }
        }
    });
    // Grass stands around the stem.
    for (x, size) in [(21, 6), (26, 4), (31, 5), (37, 4), (42, 6)] {
        super::ground::tuft(&mut c, (x, 43), size, 0.9);
    }
    // Somebody has had tea here, and a young one grows at the foot.
    let cup = |c: &mut Canvas, x: i32, y: i32, ramp: &Ramp| {
        let ramp = *ramp;
        part(c, |c| c.stamp(x, y, &[".22222..", "4333322.", "43322.2.", ".4332...", "55555555"], false, move |l, _, _| Some(ramp[l as usize - '0' as usize + 1])));
        c.rect(x + 1, y, 5, 1, 0x8A4A40);
    };
    cup(&mut c, 37, 11, &GREEN);
    cup(&mut c, 15, 14, &CREAM);
    part(&mut c, |c| {
        c.rect(52, 34, 2, 6, CREAM[4]);
        c.rect(53, 34, 1, 6, CREAM[3]);
    });
    let mut small = Canvas::new(62, 44);
    cap(&mut small, 53.0, 34.0, 5.0, 4.6, 2.0, &CORAL, 0xFFE9B8);
    part(&mut c, |c| c.draw(&small, 0, 0, false));
    c
}

/// A lamp is a fruit. The one beside it needs some weeks more.
pub fn fruit(c: &mut Canvas, (x, y): (i32, i32), ripe: bool) {
    let (fx, fy) = (x as f32, y as f32);
    if ripe {
        let mut own = Canvas::new(c.w, c.h);
        for (px, py, dx, dy) in within((fx, fy), (8.4, 11.0)) {
            // Narrow at the top, like a pear.
            let wide = if dy < 0.1 { 0.5 + (dy + 1.0) * 0.46 } else { 1.0 };
            if dx.abs() <= wide * (1.0 - dy.max(0.0).powi(3) * 0.2) {
                let heart = 1.0 - (dx * dx * 1.6 + (dy - 0.3).powi(2) * 1.4);
                let rib = ((dx / wide * 4.4).sin().abs() < 0.16) as i32 as f32 * 1.1;
                own.glow(px, py, LIT | tone(&HONEY, 3.2 + heart * 3.6 - rib - dx * 0.5, px, py));
            }
        }
        own.outline();
        c.draw(&own, 0, 0, false);
    } else {
        part(c, |c| ball(c, (fx, fy), (4.0, 5.4), &GREEN, 0.4));
        c.glow(x - 1, y + 2, 0xE8F0A0);
        c.glow(x, y + 3, 0xFFF2B0);
        c.glow(x, y + 2, 0xFFF2B0);
    }
    let top = y - if ripe { 11 } else { 5 };
    part(c, |c| c.stamp(x - 4, top - 1, &["....5....", "..44433..", ".4433322.", "4.3.3.2.2"], false, |l, _, _| Some(GREEN[l as usize - '0' as usize])));
}

pub fn lamps(c: &mut Canvas) {
    part(c, |c| {
        twig(c, &BARK, 0.0, 120, |t| (128.0 + t * 42.0, 28.0 + (t * 2.6).sin() * 12.0 + t * 8.0, 2.4 - t * 1.4));
        twig(c, &BARK, 0.0, 40, |t| (158.0 + t * 2.0, 42.0 + t * 14.0, 0.8));
        twig(c, &BARK, 0.0, 30, |t| (140.0 - t * 2.0, 38.0 + t * 9.0, 0.7));
    });
    leaf(c, (168, 41), 1, true);
    leaf(c, (150, 39), 1, true);
    leaf(c, (147, 39), -1, false);
    fruit(c, (160, 67), true);
    fruit(c, (138, 51), false);
    part(c, |c| twig(c, &BARK, 0.0, 50, |t| (52.0 + (t * 4.0).sin() * 2.0, 56.0 + t * 34.0, 1.3 - t * 0.5)));
    leaf(c, (54, 72), 1, true);
    fruit(c, (51, 100), true);
}

/// Flat stones to step on.
pub fn stone(c: &mut Canvas, (x, y): (f32, f32), (rx, ry): (f32, f32), lift: f32) {
    shadow(c, (x + 1.0, y + 2.5), (rx + 2.5, ry + 1.5), 0.6);
    part(c, |c| {
        for (px, py, dx, dy) in within((x, y + 2.0), (rx, ry)) {
            c.set(px, py, tone(&STONE, 1.9 - dx * 0.8 + lift - dy * 0.2, px, py));
        }
        for (px, py, dx, dy) in within((x, y), (rx, ry)) {
            let vein = pup_shared::map::noise(px, py * 2, 4, x as u32) - 0.5;
            c.set(px, py, tone(&STONE, 4.5 - dx * 0.8 - dy * 0.9 + vein * 1.5 + lift, px, py));
        }
    });
    for n in 0..5 {
        // Moss takes them back.
        let a = hash(n, 1, x as u32) as f32 % 6.28;
        let (px, py) = ((x + a.cos() * rx * 0.9) as i32, (y + a.sin() * ry * 0.9) as i32);
        c.rect(px - 1, py, 3, 1, MOSS[4]);
        c.set(px, py - 1, MOSS[5]);
    }
}

/// His first can. It has been a pot for a hundred years now.
pub fn old_can(c: &mut Canvas, (x, y): (i32, i32)) {
    const TIN: Ramp = [0x23304A, 0x344A68, 0x4A6C88, 0x6A92A4, 0x94B8BC, 0xC0DAD2, 0xE4F2E4, 0xFFFFFF];
    shadow(c, (x as f32 + 1.0, y as f32), (12.0, 3.6), 0.6);
    part(c, |c| {
        twig(c, &TIN, 0.0, 30, |t| (x as f32 - 5.0 - t * 9.0, y as f32 - 3.0 - t * 8.0, 1.3));
        c.rect(x - 16, y - 13, 4, 3, TIN[4]);
        twig(c, &TIN, -0.3, 50, |t| (x as f32 + 5.0 + (t * PI).sin() * 5.0, y as f32 - 10.0 + t * 8.0, 0.9));
    });
    part(c, |c| for (px, py) in (y - 11..=y).flat_map(|y| (x - 6..=x + 6).map(move |x| (x, y))) {
        let across = (px - x) as f32 / 6.5;
        let rust = (pup_shared::map::noise(px, py, 4, 130) > 0.66) as i32;
        c.set(px, py, tone(if rust == 1 { &CLAY } else { &TIN }, 3.9 - (across + 0.35).abs() * 2.4 - (py == y - 6) as i32 as f32, px, py));
    });
    for (dx, dy, n) in [(-3, -17, 0), (2, -20, 1), (5, -15, 0)] {
        c.line((x + dx / 2, y - 12), (x + dx, y + dy), GREEN[3]);
        part(c, |c| {
            c.rect(x + dx - 1, y + dy - 2, 3, 3, BLUSH[4 + n]);
            c.set(x + dx - 1, y + dy - 2, BLUSH[6]);
        });
        c.set(x + dx, y + dy - 1, HONEY[5]);
    }
    leaf(c, (x + 1, y - 12), 1, false);
    leaf(c, (x - 1, y - 12), -1, false);
}
