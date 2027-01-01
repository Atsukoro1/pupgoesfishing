//! What he owns, and where he put it down.

use super::super::tailor::brush::*;
use super::hull::*;
use super::water::{EDGE, HATCH, STAGE, THICK, shore};
use crate::art_props::{CORAL, Tones, pick, roundness, tube};
use crate::canvas::{Canvas, bayer, mix, shade};
use pup_shared::look::{Slot, items};
use pup_shared::map::{hash, noise};
use pup_shared::room::{px, rods::ROOM};
use std::f32::consts::{PI, TAU};

const DARK: u32 = 0x171A30;
const IRON: Tones = [0x23283E, 0x363C54, 0x525A70, 0x7C8494, 0xB4B8BC];
const ROPE: Tones = [0x5A4044, 0x866052, 0xB48C64, 0xD9B680, 0xF4DCA8];
/// The old canvas of his sail.
const SAIL: Tones = [0x2A4552, 0x3A5F68, 0x55807E, 0x7BA397, 0xA9C6B0];
const CHALK: u32 = 0xF1E6D6;

fn put(c: &mut Canvas, x: i32, y: i32, tones: &Tones, level: f32) {
    c.set(x, y, pick(tones, level + (bayer(x, y) as f32 - 7.5) / 40.0));
}

/// A round piece of wood or iron between two points. `thick` is half of it.
fn bar(c: &mut Canvas, from: (f32, f32), to: (f32, f32), thick: f32, tones: &Tones, base: f32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy);
    let (left, right) = (from.0.min(to.0) - thick, from.0.max(to.0) + thick);
    let (top, low) = (from.1.min(to.1) - thick, from.1.max(to.1) + thick);
    for y in top.floor() as i32..=low.ceil() as i32 {
        for x in left.floor() as i32..=right.ceil() as i32 {
            let (px, py) = (x as f32 - from.0, y as f32 - from.1);
            let along = (px * dx + py * dy) / long;
            let mut across = (px * dy - py * dx) / long;
            // The light comes from above, or from the left if it stands.
            if dx.abs() > dy.abs() && dx > 0.0 || dx.abs() <= dy.abs() && dy < 0.0 {
                across = -across;
            }
            if (-0.5..=long + 0.5).contains(&along) && across.abs() <= thick {
                put(c, x, y, tones, base - across / thick.max(1.0) * 1.2);
            }
        }
    }
}

/// A rope that hangs between two points.
fn slack(c: &mut Canvas, from: (i32, i32), to: (i32, i32), sag: f32, tones: &Tones) {
    let steps = ((to.0 - from.0).abs().max((to.1 - from.1).abs()) as f32 + sag * 2.0) as i32 * 2;
    for n in 0..=steps {
        let t = n as f32 / steps as f32;
        let x = from.0 as f32 + (to.0 - from.0) as f32 * t;
        let y = from.1 as f32 + (to.1 - from.1) as f32 * t + sag * 4.0 * t * (1.0 - t);
        let (x, y) = (x.round() as i32, y.round() as i32);
        c.set(x, y, tones[if (x + y) % 3 == 0 { 3 } else { 2 }]);
        c.set(x, y + 1, tones[1]);
    }
}

/// What a picture that is laid over the room keeps the light from.
fn cast(c: &mut Canvas, (dx, dy): (i32, i32), thick: i32, draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(c.w, c.h);
    draw(&mut own);
    own.outline();
    for y in 0..c.h {
        for x in 0..c.w {
            if own.solid(x, y) && c.solid(x + dx, y + dy) {
                c.blend(x + dx, y + dy, DARK, thick);
            }
        }
    }
    c.draw(&own, 0, 0, false);
}

/// Everything on the wall and on the floor.
pub fn all(c: &mut Canvas) {
    moonbeam(c);
    chalk(c);
    footprints(c);
    porthole(c);
    rods(c);
    net(c);
    hammock(c);
    wheel(c);
    stove(c);
    fishes(c);
    pebble(c);
    place(c);
    lamp(c);
    shells(c);
    coil(c, px(ROOM.seats[2]));
    bucket(c, px(ROOM.seats[3]));
    way_out(c);
}

// --- above us ------------------------------------------------------------------------

/// A rod that dries: where its handle and its tip are, and which one it is of
/// those that one can buy.
fn rod(c: &mut Canvas, from: (i32, i32), to: (i32, i32), row: usize, hangs: i32) {
    let [wood, handle, bob] = items(Slot::Rod)[row].colors;
    let long = (to.0 - from.0).abs();
    let way = (to.0 - from.0).signum();
    // Its tip is soft and hangs down.
    let at = |k: i32| {
        let t = k as f32 / long as f32;
        (from.1 as f32 + (to.1 - from.1) as f32 * t + (t - 0.55).max(0.0).powi(2) * 20.0).round() as i32
    };
    cast(c, (2, 6), 105, |c| {
        for k in 0..=long {
            let (x, y) = (from.0 + way * k, at(k));
            let grip = k < 26;
            let color = if grip { handle } else { wood };
            let wrap = grip && k % 4 == 0 || !grip && k % 23 == 3;
            let thick = if k < 60 { 3 } else if k < 120 { 2 } else { 1 };
            for d in 0..thick {
                let light = [128, 100, 72][(d + (thick < 3) as i32).min(2) as usize - (thick == 1) as usize];
                c.set(x, y + d, shade(color, if wrap { light - 24 } else { light }));
            }
            if !grip && k % 23 == 3 && k > 40 {
                c.rect(x, y + thick, 1, 2, GOLD[2]);
            }
        }
        // The reel hangs below the handle.
        let (x, y) = (from.0 + way * 30, at(30) + 3);
        c.stamp(x - 3, y, &["..g...", ".GGGg.", "GGgkgd", "GgkKkd", ".gdkd.", "..dd.."], way < 0, |l, _, _| {
            Some(match l {
                'G' => GOLD[3],
                'g' => GOLD[2],
                'K' => GOLD[2],
                'k' => 0x3A2434,
                _ => GOLD[0],
            })
        });
        c.rect(from.0, from.1, 2, 3, GOLD[1]);
    });
    let (x, y) = (to.0, at(long));
    for k in 1..hangs {
        c.blend(x + way, y + k, CREAM[3], 190);
    }
    let y = y + hangs;
    part(c, |c| {
        c.rect(x + way - 1, y, 3, 2, bob);
        c.set(x + way - 1, y, mix(bob, 0xFFFFFF, 130));
        c.rect(x + way - 1, y + 2, 3, 2, CREAM[3]);
        c.set(x + way + 1, y + 3, CREAM[1]);
        c.set(x + way, y + 4, CREAM[2]);
    });
}

/// All that are ready lie in two slings of rope, as other roofs have beams.
fn rods(c: &mut Canvas) {
    let slings = [(126, 0), (256, 1)];
    rod(c, (296, 24), (102, 36), 3, 12);
    rod(c, (90, 33), (286, 29), 0, 22);
    rod(c, (305, 46), (112, 33), 5, 9);
    rod(c, (95, 42), (303, 52), 1, 9);
    rod(c, (292, 57), (88, 45), 4, 20);
    rod(c, (82, 56), (284, 48), 2, 12);
    rod(c, (309, 62), (118, 58), 6, 11);
    for (x, n) in slings {
        let low = 61 + n;
        cast(c, (1, 3), 90, |c| {
            for (side, dx) in [(0, -4), (1, 5)] {
                for y in 9..low {
                    let x = x + dx - side * ((y - 20).max(0) / 30);
                    c.rect(x, y, 2, 1, ROPE[if (y / 2) % 2 == 0 { 3 } else { 2 }]);
                }
            }
            for k in -4..=6 {
                let y = low + [0, 1, 2, 2, 3, 3, 3, 2, 2, 1, 0][(k + 4) as usize];
                c.rect(x + k, y, 1, 2, ROPE[if k % 3 == 0 { 3 } else { 2 }]);
            }
        });
    }
}

/// It hangs from the sling, so that he sees what his hands do.
fn lamp(c: &mut Canvas) {
    let (x, y) = LAMP;
    // A round of warm haze.
    for dy in -26..=26i32 {
        for dx in -26..=26i32 {
            let d = ((dx * dx + dy * dy) as f32).sqrt() / 26.0;
            let t = ((1.0 - d).max(0.0) * 120.0) as i32 + (bayer(x + dx, y + dy) - 8) * 3;
            if d < 1.0 && t > 10 {
                c.blend(x + dx, y + dy, 0xF6B564, t);
            }
        }
    }
    for k in 62..y - 14 {
        c.set(x, k, IRON[if k % 3 == 0 { 3 } else { 0 }]);
        c.set(x + 1, k, IRON[0]);
    }
    part(c, |c| {
        // The bow, the hood, and the tank.
        for (k, half) in [(-14, 2), (-13, 3), (-12, 3)] {
            c.set(x - half, y + k, GOLD[2]);
            c.set(x + half, y + k, GOLD[1]);
        }
        c.rect(x - 1, y - 15, 3, 1, GOLD[3]);
        for (k, half, level) in [(-10, 2, 3.0), (-9, 4, 2.6), (-8, 6, 2.0), (5, 5, 3.4), (6, 6, 2.6), (7, 6, 2.0), (8, 5, 1.4), (9, 3, 0.6)] {
            for dx in -half..=half {
                put(c, x + dx, y + k, &GOLD, level - dx as f32 * 0.24);
            }
        }
        flame(c, (x, y), 0);
    });
    for k in -6..4 {
        c.set(x - 6, y + k, GOLD[1]);
        c.set(x + 6, y + k, GOLD[0]);
    }
}

/// The glass of the lamp with the light in it.
pub fn flame(c: &mut Canvas, (x, y): (i32, i32), turn: i32) {
    let (lean, high) = [(0.0, 6.0), (0.5, 6.6), (-0.4, 5.4)][turn as usize % 3];
    for k in -7..5i32 {
        let half = [3, 4, 4, 5, 5, 5, 5, 5, 5, 4, 4, 3][(k + 7) as usize];
        for dx in -half..=half {
            let up = (2.0 - k as f32).max(0.0) / 9.0;
            let far = ((dx as f32 - lean * up * 3.0) / 3.6).hypot((k as f32 - 0.5) / high);
            let color = if far < 0.42 { 0xFFFCE8 } else if far < 0.8 { 0xFFE9A4 } else if far < 1.15 { 0xFFC766 } else { 0xF0A048 };
            c.glow(x + dx, y + k, color);
        }
    }
}

/// A piece of the net that he mends in winter, with its corks.
fn net(c: &mut Canvas) {
    let from = (48, 74);
    let top = |t: f32| (from.0 as f32 + 64.0 * t, from.1 as f32 - 44.0 * t + (t * PI).sin() * 15.0);
    for n in 0..=200 {
        let t = n as f32 / 200.0;
        let (x, y) = top(t);
        let long = ((t * PI).sin() * 26.0 + 5.0) as i32;
        for k in 0..long {
            let (px, py) = (x as i32 - k / 3, y as i32 + k);
            if (px + py).rem_euclid(6) == 0 || (px - py).rem_euclid(6) == 0 {
                let thread = tone(&[0x4E6470, 0x6F8484, 0x95A292], 2.4 - k as f32 / 12.0, px, py);
                c.set(px, py, thread);
            }
        }
    }
    for n in 0..=200 {
        let (x, y) = top(n as f32 / 200.0);
        c.set(x as i32, y as i32, ROPE[2]);
        c.set(x as i32, y as i32 + 1, ROPE[0]);
    }
    for n in 1..7 {
        let (x, y) = top(n as f32 / 7.0);
        let tones = if n == 3 { &CORAL } else { &ROPE };
        part(c, |c| ball(c, (x, y), (3.4, 2.8), tones, -0.9));
    }
}

// --- on the hull ---------------------------------------------------------------------

/// The evening looks in, and the moon.
fn porthole(c: &mut Canvas) {
    let (x, y) = PANE;
    let all = || (-17..=17i32).flat_map(|dy| (-17..=17i32).map(move |dx| (dx, dy)));
    let far = |dx: i32, dy: i32| ((dx * dx + dy * dy) as f32).sqrt();
    cast(c, (3, 4), 110, |c| {
        for (dx, dy) in all() {
            let d = far(dx, dy);
            if d <= 15.4 {
                let bolt = (0..8).any(|n| {
                    let a = (n as f32 + 0.5) / 8.0 * TAU;
                    (a.cos() * 13.3 - dx as f32).hypot(a.sin() * 13.3 - dy as f32) < 1.1
                });
                let level = 2.1 - (dx * 2 + dy * 3) as f32 / 26.0 + bolt as i32 as f32 * 1.3 - (d < 12.0) as i32 as f32 * 1.2;
                put(c, x + dx, y + dy, &GOLD, level);
            }
        }
    });
    for (dx, dy) in all().filter(|p| far(p.0, p.1) <= 10.6) {
        let tones = [0x2E2A60, 0x4C4A8C, 0x7478B4, 0xA0A8D8, 0xD0D6F4];
        let level = 1.0 + (dy + 10) as f32 / 7.5 + (bayer(dx + 32, dy + 32) as f32 - 7.5) / 12.0;
        let rim = far(dx, dy) > 9.6;
        c.glow(x + dx, y + dy, tones[if rim { 0 } else { (level as usize).min(4) }]);
        let moon = far(dx + 2, dy + 2) <= 4.2 && far(dx - 1, dy + 4) > 3.9;
        if moon {
            c.glow(x + dx, y + dy, 0xFFF6DC);
        }
    }
    // Light on the glass.
    for k in 0..5 {
        c.glow(x + 3 + k, y + 7 - k, 0xE4E8FA);
    }
    c.rect(x - 18, y - 3, 4, 7, GOLD[1]);
    c.rect(x - 18, y - 3, 4, 1, GOLD[3]);
    c.rect(x - 18, y + 4, 4, 1, GOLD[0]);
}

/// From the porthole to the pebble, and to nothing else.
fn moonbeam(c: &mut Canvas) {
    for y in PANE.1..118 {
        let t = (y - PANE.1) as f32 / (118 - PANE.1) as f32;
        let (left, right) = (PANE.0 as f32 - 10.0 - t * 48.0, PANE.0 as f32 + 8.0 - t * 30.0);
        for x in left as i32..right as i32 {
            let soft = ((x as f32 - left).min(right - x as f32) / 4.0).min(1.0);
            let t = ((46.0 - t * 10.0) * soft) as i32 + (bayer(x, y) - 8) * 2;
            c.blend(x, y, 0xA9B8F4, t.max(0));
        }
    }
}

/// His pebble. It lies at the best place, where the boat begins.
fn pebble(c: &mut Canvas) {
    let (x, y) = (MID, 115);
    shadow(c, (x + 1, y), (14, 4));
    // The end of a pile, with rope around it.
    part(c, |c| {
        for py in y - 13..=y {
            for dx in -7..=7i32 {
                let bow = (dx.abs() > 5) as i32 + (dx.abs() > 6) as i32;
                if py <= y - bow {
                    let ring = (y - 8..y - 3).contains(&py);
                    let level = if ring { 2.9 - ((py + dx / 3) % 2) as f32 } else { 2.3 - (hash(dx, py / 5, 61) % 3) as f32 * 0.4 };
                    put(c, x + dx, py, if ring { &ROPE } else { &TIMBER }, level - dx as f32 * 0.13);
                }
            }
        }
        for dx in -6..=6 {
            c.set(x + dx, y - 14, TIMBER[4]);
        }
    });
    part(c, |c| {
        ball(c, (x as f32, y as f32 - 16.0), (9.0, 3.6), &RED, 0.6);
        // Where it has been lying for so long.
        c.rect(x - 4, y - 18, 8, 1, RED[0]);
        for side in [-1, 1] {
            c.rect(x + side * 9 - (side < 0) as i32, y - 15, 2, 2, GOLD[2]);
            c.set(x + side * 9, y - 13, GOLD[1]);
        }
    });
    part(c, |c| {
        c.stamp(x - 4, y - 23, &["..3443..", ".3444w3.", "34443333", "24wwww32", "12233321", ".111111."], false, |l, _, _| {
            Some(match l {
                '1' => 0x54608A,
                '2' => 0x7080A8,
                '3' => 0x95A6C8,
                '4' => 0xBECCE2,
                _ => 0xF8F8FF,
            })
        });
    });
}

/// He sleeps over the water, as he did on the boat.
fn hammock(c: &mut Canvas) {
    let (from, to) = ((40.0, 95.0), (106.0, 82.0));
    let edge = |t: f32| (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t + (t * PI).sin() * 29.0);
    // It is over the water, so that is where its shadow is.
    for y in 152..186 {
        for x in 40..112 {
            let d = ((x - 74) as f32 / 36.0).powi(2) + ((y - 166) as f32 / 12.0).powi(2);
            if d < 1.0 && c.solid(x, y) && at(x, y) == At::Floor {
                c.blend(x, y, 0x101830, ((1.0 - d) * 150.0) as i32 + (bayer(x, y) - 8) * 3);
            }
        }
    }
    for (x, y) in [(36, 92), (109, 79)] {
        part(c, |c| c.rect(x, y, 3, 4, IRON[3]));
    }
    for n in 0..5 {
        let side = n as f32 / 4.0;
        for ((ax, ay), t) in [((38.0, 94.0), 0.13 + side * 0.03), ((109.0, 82.0), 0.87 - side * 0.03)] {
            let (x, y) = edge(t);
            c.line((ax as i32, ay as i32), (x as i32, (y - 2.0 + side * 9.0) as i32), ROPE[if n % 2 == 0 { 2 } else { 1 }]);
        }
    }
    cast(c, (3, 7), 120, |c| {
        for n in 0..=300 {
            let t = n as f32 / 300.0;
            if !(0.12..=0.88).contains(&t) {
                continue;
            }
            let (x, y) = edge(t);
            let deep = ((t - 0.12) / 0.76 * PI).sin().powf(0.6) * 13.0 + 4.0;
            for k in 0..deep as i32 {
                let v = k as f32 / deep;
                // The side behind, then what bulges out towards us.
                let fold = ((t * 46.0 + v * 2.0).sin() * 0.45) * (1.0 - (t - 0.5).abs());
                let level = if v < 0.28 { 0.5 } else { 2.9 - (v - 0.28) * 2.6 + fold };
                put(c, x as i32, y as i32 + k, &SAIL, level);
            }
        }
    });
    // A pillow, flat from one head.
    part(c, |c| {
        let (x, y) = edge(0.27);
        for n in 0..16 {
            for k in 0..6 {
                let (px, py) = (x as i32 - 5 + n, y as i32 - 3 + k + n / 4);
                if !matches!((n, k), (0 | 15, 0 | 5)) {
                    let stripe = n % 5 == 2;
                    c.set(px, py, if stripe { CORAL[2] } else { CREAM[if k < 2 { 3 } else if k < 4 { 2 } else { 1 }] });
                }
            }
        }
    });
    // A blanket that was knitted by the same hands as his jumper. He threw it
    // back when he got up, and one corner nearly hangs in the water.
    part(c, |c| {
        for n in 0..=180 {
            let t = 0.42 + n as f32 / 180.0 * 0.40;
            let (x, y) = edge(t);
            let u = (n as f32 / 180.0 * 30.0) as i32;
            let long = 15 + (((t - 0.42) * 26.0).sin() * 2.0) as i32 + (u - 20).max(0);
            for k in -2..long {
                let row = k + 2 - (t * 6.0) as i32;
                let band = row.rem_euclid(9);
                let tones = match band {
                    0 | 1 => &SEA,
                    5 => &CORAL,
                    _ => &CREAM,
                };
                let fold = (u as f32 * 0.55 + k as f32 * 0.12).sin() * 0.7;
                put(c, x as i32 - (k - 12).max(0) / 7, y as i32 + k, tones, 2.3 + fold - (k as f32 / long as f32) * 1.1 + (k < 0) as i32 as f32);
            }
            // Its fringe.
            if u % 2 == 0 {
                c.rect(x as i32 - (long - 12).max(0) / 7, y as i32 + long, 1, 2, CREAM[2]);
            }
        }
    });
}

// --- what he works with --------------------------------------------------------------

/// He steered with it for forty years. Now it winds line.
fn wheel(c: &mut Canvas) {
    let (x, y) = WHEEL;
    shadow(c, (x + 2, 142), (22, 5));
    for (from, to) in [((x + 9, y), (x + 15, 139)), ((x - 9, y), (x - 15, 139))] {
        cast(c, (3, 2), 80, |c| bar(c, (from.0 as f32, from.1 as f32), (to.0 as f32, to.1 as f32), 2.0, &TIMBER, 1.9));
    }
    part(c, |c| bar(c, (x as f32 - 13.0, 132.0), (x as f32 + 13.0, 132.0), 1.5, &TIMBER, 2.0));
    let all = || (-28..=28i32).flat_map(|dy| (-28..=28i32).map(move |dx| (dx, dy)));
    cast(c, (5, 5), 100, |c| {
        for n in 0..8 {
            let (sin, cos) = ((n as f32 + 0.3) / 8.0 * TAU).sin_cos();
            let (ax, ay) = (x as f32, y as f32);
            bar(c, (ax + cos * 6.0, ay + sin * 6.0), (ax + cos * 20.0, ay + sin * 20.0), 1.1, &TIMBER, 2.9);
            // Smooth from his paws.
            bar(c, (ax + cos * 20.0, ay + sin * 20.0), (ax + cos * 26.0, ay + sin * 26.0), 1.5, &TIMBER, 3.3);
            ball(c, (ax + cos * 26.0, ay + sin * 26.0), (1.9, 1.9), &TIMBER, 1.0);
        }
        for (dx, dy) in all() {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if (15.6..=20.6).contains(&d) {
                let seam = ((dy as f32).atan2(dx as f32) / TAU * 8.0 + 0.2).rem_euclid(1.0) < 0.05;
                let brass = (17.6..18.6).contains(&d);
                let level = 2.9 - (dx + dy) as f32 / 22.0 - seam as i32 as f32 * 1.6 - (d < 16.6) as i32 as f32;
                put(c, x + dx, y + dy, if brass { &GOLD } else { &TIMBER }, if brass { level - 0.8 } else { level });
            }
        }
    });
    // The line on its hub, coral as his cap.
    part(c, |c| {
        for (dx, dy) in all() {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d <= 9.4 {
                let wound = (d + (dx as f32).atan2(dy as f32) / TAU * 2.0).rem_euclid(2.0) < 0.9;
                put(c, x + dx, y + dy, &CORAL, 2.8 - (dx + dy) as f32 * 0.1 - wound as i32 as f32 * 0.9);
            }
        }
    });
    part(c, |c| ball(c, (x as f32, y as f32), (3.2, 3.2), &GOLD, 0.2));
}
pub const WHEEL: (i32, i32) = (258, 106);

/// A buoy that came loose in a storm. He cut a door into it.
fn stove(c: &mut Canvas) {
    let (x, y, r) = (FIRE.0 + 2, 147, 18.0f32);
    shadow(c, (x, 171), (27, 7));
    // A sheet of iron keeps the sparks off the planks.
    part(c, |c| {
        for py in 164..174 {
            let half = 24 - (py - 169i32).abs() / 2;
            for px in x - half..=x + half {
                put(c, px, py, &IRON, if py > 172 { 0.6 } else { 1.9 - (hash(px / 3, py, 63) % 5 == 0) as i32 as f32 });
            }
        }
    });
    // The pipe, with a knee, out through the planks.
    cast(c, (5, 3), 100, |c| {
        for py in 62..y - 14 {
            for dx in -3..=3 {
                let seam = (py - 62) % 24 == 20;
                put(c, x + dx, py, &IRON, 2.5 - dx as f32 * 0.5 + seam as i32 as f32);
            }
        }
        for px in x - 3..x + 27 {
            for k in 0..7 {
                let py = 62 - (px - x) / 3 + k;
                put(c, px, py, &IRON, 3.2 - k as f32 * 0.45 - ((px - x) == 3) as i32 as f32);
            }
        }
    });
    part(c, |c| c.rect(x + 24, 48, 3, 15, IRON[3]));
    for (dx, long) in [(-13, 22), (13, 22), (0, 24)] {
        part(c, |c| bar(c, (x as f32 + dx as f32 * 0.7, y as f32 + 12.0), (x as f32 + dx as f32, (y + long) as f32), 1.7, &IRON, 2.0));
    }
    part(c, |c| {
        for py in -18..=18i32 {
            for px in -18..=18i32 {
                let (dx, dy) = (px as f32 / r, py as f32 / r);
                if dx * dx + dy * dy > 1.0 {
                    continue;
                }
                // Its stripe goes around it, and is seen from above.
                let bow = (1.0 - dx * dx).sqrt() * 4.0;
                let band = (-7.0..1.0).contains(&(py as f32 - bow + 3.0));
                let rust = noise(px + 40, py * 2 + 40, 5, 64) > 0.72;
                let level = roundness(dx, dy) * 0.8 + 0.3 - rust as i32 as f32 * 0.7;
                let tones = if band && !rust { &CREAM } else if rust { &HONEY } else { &RED };
                put(c, x + px, y + py, tones, if rust { level * 0.6 } else { level });
            }
        }
    });
    // The eye by which it was chained, now the handle of its lid.
    part(c, |c| {
        c.rect(x - 7, y - 18, 15, 3, IRON[2]);
        c.rect(x - 7, y - 18, 15, 1, IRON[3]);
    });
    // The door stands open a little.
    let (fx, fy) = (FIRE.0 - 2, FIRE.1 + 1);
    part(c, |c| c.ellipse(fx as f32, fy as f32, 8.6, 7.6, IRON[1]));
    embers(c, (fx, fy), 0);
    c.rect(fx - 9, fy + 8, 19, 2, IRON[3]);
    c.rect(fx - 9, fy + 10, 19, 1, IRON[0]);
}

/// What burns behind the bars of the stove.
pub fn embers(c: &mut Canvas, (x, y): (i32, i32), turn: u32) {
    for dy in -6..=6i32 {
        for dx in -7..=7i32 {
            let d = (dx as f32 / 7.2).hypot(dy as f32 / 6.4);
            if d > 1.0 {
                continue;
            }
            if dx.abs() == 4 || dx == 0 {
                c.set(x + dx, y + dy, IRON[0]);
                continue;
            }
            let lick = (dx as f32 * 1.1 + turn as f32 * TAU / 8.0).sin() * 0.16;
            let heat = 1.25 - d + dy as f32 / 9.0 + lick + (hash(dx / 2, dy / 2 + turn as i32 / 2, 65) % 10) as f32 / 26.0;
            let tones = [0x7A2A34, 0xC8482E, 0xF27C34, 0xFFB44C, 0xFFE28C];
            c.glow(x + dx, y + dy, tones[((heat * 2.9).max(0.0) as usize).min(4)]);
        }
    }
}

/// Supper hangs in the smoke: two, one for him and one for whoever comes.
fn fishes(c: &mut Canvas) {
    slack(c, (303, 92), (336, 101), 5.0, &ROPE);
    for (x, y) in [(313, 101), (324, 103)] {
        c.line((x, y - 4), (x, y), ROPE[3]);
        cast(c, (4, 3), 90, |c| {
            let tones = &HONEY;
            c.stamp(x - 4, y, &["2.....1", "32...21", ".32.21.", "..321..", ".33321.", ".34321.", "3433211", "3433211", "3433211", "3443211", "343321.", ".3k321.", ".33321.", "..321..", "...1..."], false, inks(tones, tones));
        });
    }
}

// --- the edge ------------------------------------------------------------------------

/// The top of his mug.
pub const MUG: (i32, i32) = (132, EDGE - 11);

/// Where he sits, every day at the same place. His mug is still warm.
fn place(c: &mut Canvas) {
    let (x, y) = (px(ROOM.trader).0, EDGE);
    // The line that comes from the wheel to his paws, or to where they were.
    let (from, to) = ((WHEEL.0 - 6, WHEEL.1 - 8), (x + 13, y - 9));
    for n in 0..=160 {
        let t = n as f32 / 160.0;
        let (lx, ly) = (from.0 as f32 + (to.0 - from.0) as f32 * t, from.1 as f32 + (to.1 - from.1) as f32 * t + t * (1.0 - t) * 26.0);
        c.set(lx.round() as i32, ly.round() as i32, CORAL[3]);
    }
    // A sail, folded many times, with a hollow in the middle.
    cast(c, (1, 2), 90, |c| {
        for dx in -14..=14i32 {
            let sunk = ((1.0 - (dx as f32 / 11.0).powi(2)).max(0.0) * 2.6) as i32;
            let long = 9 - sunk + (dx % 9 == 0) as i32;
            for k in 0..long {
                let layer = k % 3 == 2;
                let level = if k == 0 { 3.8 } else if layer { 1.0 } else { 2.7 - k as f32 * 0.12 };
                put(c, x + dx, y - 7 + sunk + k, &SAIL, level - (dx.abs() > 12) as i32 as f32 * 0.8);
            }
        }
    });
    // A bobbin that his line runs over.
    part(c, |c| {
        c.rect(x + 8, y - 12, 6, 2, TIMBER[4]);
        c.rect(x + 9, y - 10, 4, 5, CORAL[2]);
        c.rect(x + 9, y - 10, 1, 5, CORAL[3]);
        c.rect(x + 9, y - 8, 4, 1, CORAL[1]);
        c.rect(x + 8, y - 5, 6, 2, TIMBER[3]);
    });
    // The mug.
    part(c, |c| {
        c.stamp(MUG.0 - 3, MUG.1, &[".333332..", "3kkkkk2..", "4333322dd", "4333322.d", "4333322.d", "3dddd22dd", "3333221..", ".22211..."], false, inks(&SAIL, &SAIL))
    });
    // Varnish, and a brush in it.
    part(c, |c| {
        let (x, y) = (99, y - 2);
        bar(c, (x as f32 + 4.0, y as f32 - 8.0), (x as f32 + 8.0, y as f32 - 17.0), 0.8, &ROPE, 3.0);
        c.rect(x, y - 9, 8, 9, IRON[2]);
        c.rect(x, y - 9, 2, 9, IRON[3]);
        c.rect(x, y - 9, 8, 2, 0xA8582E);
        c.rect(x + 5, y - 7, 1, 4, 0xA8582E);
    });
}

/// What is left of lunch: shells, and the flat stone to open them on.
fn shells(c: &mut Canvas) {
    let (x, y) = (STAGE.0 + 4, STAGE.3 - 4);
    shadow(c, (x + 8, y + 1), (15, 4));
    part(c, |c| ball(c, (x as f32 + 15.0, y as f32 - 1.0), (6.5, 3.4), &IRON, 1.0));
    for (dx, dy, open) in [(-1, -2, false), (5, -4, true), (1, -6, true), (8, -1, false), (4, 0, true), (-3, 1, true)] {
        part(c, |c| {
            let rows: &[&str] = if open { &[".3333.", "3bcdb3", "1bccb1", ".1111."] } else { &[".233..", "233332", "122221", "..11.."] };
            c.stamp(x + dx, y + dy, rows, dx % 2 == 0, inks(&[0x1E2444, 0x2E3860, 0x46548A, 0x7484B4, 0xA8B8D8], &CREAM));
        });
    }
}

/// From the water to the stove, and from there to his place: two feet with
/// webs, and a tail that drags behind.
fn footprints(c: &mut Canvas) {
    let way = [(186.0, 232.0), (206.0, 214.0), (226.0, 196.0), (262.0, 180.0), (244.0, 160.0), (216.0, 150.0), (186.0, 138.0)];
    let long = 12;
    for pair in 0..way.len() - 1 {
        let (a, b): ((f32, f32), (f32, f32)) = (way[pair], way[pair + 1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let steps = (dx.hypot(dy * 1.4) / long as f32).round().max(1.0) as i32;
        for n in 0..steps {
            let t = n as f32 / steps as f32;
            let side = if (n + pair as i32) % 2 == 0 { 1.0 } else { -1.0 };
            let (x, y) = (a.0 + dx * t, a.1 + dy * t);
            let (ox, oy) = (-dy / dx.hypot(dy) * 4.6 * side, dx / dx.hypot(dy) * 3.0 * side);
            // It dries on the way.
            let wet = 140 - (pair as i32 * 12 + n * 3);
            let (px, py) = ((x + ox) as i32, (y + oy) as i32);
            let print = ["t.t.t", "xxxxx", "xxxxx", ".xxx."];
            for (ky, row) in print.iter().enumerate() {
                for (kx, l) in row.chars().enumerate().filter(|(_, l)| *l != '.') {
                    c.blend(px + kx as i32 - 2, py + ky as i32 - 2, 0x2A3A5A, if l == 't' { wet / 2 } else { wet });
                }
            }
            for k in 0..3 {
                c.blend(px - 1 + k, py - 1, 0xC8D8E8, wet / 3 + 20);
            }
            for k in 0..5 {
                let t = (n as f32 + k as f32 / 9.0) / steps as f32;
                c.blend((a.0 + dx * t) as i32, (a.1 + dy * t) as i32, 0x1E2A48, wet * 2 / 3);
            }
        }
    }
}

/// The one that got away. There was not enough floor for it, so its tail goes
/// up the wall.
fn chalk(c: &mut Canvas) {
    let mut dot = |x: f32, y: f32, seed: i32| {
        let (x, y) = (x.round() as i32, y.round() as i32);
        // Many paws have walked over it.
        let worn = noise(x, y, 11, 66) * if x < 226 { 0.9 } else { 1.3 } + noise(x * 3, y * 3, 7, 67) * 0.3;
        if at(x, y) == At::Outside || worn > 1.18 {
            return;
        }
        c.blend(x, y, CHALK, 226 - (worn * 70.0) as i32 - seed);
    };
    let back = |t: f32| 206.0 - (t * PI).sin().max(0.0).powf(0.75) * 26.0 - t * 12.0;
    let belly = |t: f32| 206.0 + (t * PI).sin().max(0.0).powf(0.8) * 27.0 - t * 14.0;
    let x = |t: f32| 202.0 + t * 141.0;
    for n in 0..=460 {
        let t = n as f32 / 460.0;
        for k in 0..2 {
            dot(x(t), back(t) + k as f32, k * 60);
            dot(x(t), belly(t) + k as f32, k * 60);
        }
    }
    // The tail on the planks of the hull.
    let (root, high, low) = ((343.0, 188.0), (348.0, 126.0), (368.0, 186.0));
    for n in 0..=200 {
        let t = n as f32 / 200.0;
        let bow = (t * PI).sin();
        for k in 0..2 {
            let k = k as f32;
            dot(root.0 + (high.0 - root.0) * t - bow * 5.0 + k, root.1 + (high.1 - root.1) * t, 0);
            dot(root.0 + 2.0 + (low.0 - root.0) * t, root.1 + 5.0 + (low.1 - root.1) * t + bow * 6.0 + k, 0);
            dot(high.0 + (low.0 - high.0) * t - bow * 8.0 + k, high.1 + (low.1 - high.1) * t + bow * 6.0, 0);
        }
    }
    // A mouth that says no.
    for n in 0..=26 {
        let t = n as f32 / 26.0;
        dot(203.0 + t * 12.0, 206.0 - (t * PI).sin() * 2.0 + t * 3.0, -40);
    }
    // A gill, an eye with a look in it, a fin, scales that he soon gave up.
    for n in 0..=90 {
        let t = n as f32 / 90.0;
        let a = (t - 0.5) * 2.2;
        dot(236.0 + a.cos() * 9.0, 203.0 + a.sin() * 21.0, 0);
        let a = t * TAU;
        dot(222.0 + a.cos() * 4.0, 199.0 + a.sin() * 3.4, 0);
        dot(262.0 + t * 46.0, 176.0 - (t * PI).sin() * 9.0 - t * 2.0, 30);
        dot(262.0 + t * 20.0, 216.0 + (t * PI).sin() * 4.0, 20);
    }
    for (row, count) in [(0, 4), (1, 3), (2, 2)] {
        for k in 0..count {
            for n in 0..=18 {
                let a = (n as f32 / 18.0 - 0.5) * 2.6;
                dot(256.0 + k as f32 * 13.0 + row as f32 * 6.0 + a.cos() * 5.0, 192.0 + row as f32 * 10.0 + a.sin() * 5.0, 60);
            }
        }
    }
    for (dx, dy) in [(0, 0), (1, 0), (0, 1)] {
        dot(222.0 + dx as f32, 199.0 + dy as f32, 0);
    }
    // How long it was. He stopped counting.
    for n in 0..11 {
        for k in 0..4 {
            dot(222.0 + n as f32 * 10.0, 238.0 + k as f32 - (n % 5 == 0) as i32 as f32 * 2.0, 20);
        }
    }
}

// --- to sit on, and the way out ------------------------------------------------------

/// The rope of his anchor. Its end is somewhere else.
fn coil(c: &mut Canvas, (x, y): (i32, i32)) {
    shadow(c, (x + 1, y + 1), (18, 6));
    // The loose end, with a knot in it.
    part(c, |c| {
        tube(c, &ROPE, 90, |t| (x as f32 + 8.0 + t * 26.0, y as f32 + 2.0 + (t * 5.0).sin() * 2.6, 1.6));
        ball(c, (x as f32 + 33.0, y as f32 - 1.0), (3.2, 2.6), &ROPE, 0.0);
    });
    for (n, dy) in [(0, 0), (1, -4), (2, -8)] {
        let (cx, cy, rx, ry) = (x as f32 + [0.0, 1.0, -0.5][n], (y - 2 + dy) as f32, 15.0 - n as f32 * 0.8, 6.4 - n as f32 * 0.3);
        part(c, |c| {
            for py in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 4 {
                for px in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
                    let dx = (px as f32 - cx) / rx;
                    if dx.abs() > 1.0 {
                        continue;
                    }
                    let low = cy + (1.0 - dx * dx).sqrt() * ry;
                    let high = cy - (1.0 - dx * dx).sqrt() * ry;
                    let k = py as f32 - low;
                    if (py as f32) < high || k > 3.4 {
                        continue;
                    }
                    let level = if k > -0.6 {
                        // Three strands, twisted.
                        let twist = (px + py * 2 + n as i32 * 2).rem_euclid(5) == 0;
                        2.9 - k * 0.5 - dx * 0.9 - twist as i32 as f32 * 1.3
                    } else {
                        let d = dx.hypot((py as f32 - cy) / ry);
                        let round = (d * 2.9 + 0.2).fract();
                        if d < 0.22 { 0.0 } else if round < 0.24 { 1.0 } else { 3.2 - dx * 0.5 }
                    };
                    put(c, px, py, &ROPE, level);
                }
            }
        });
    }
}

/// It had a hole. As a seat it is as good as new.
fn bucket(c: &mut Canvas, (x, y): (i32, i32)) {
    shadow(c, (x + 2, y + 2), (15, 5));
    part(c, |c| {
        for py in y - 11..=y + 1 {
            let half = 9 + (py - y + 11) / 4;
            for px in x - half..=x + half {
                let across = (px - x) as f32 / half as f32;
                let bow = ((1.0 - across * across).max(0.0).sqrt() * 2.6) as i32;
                let hoop = [y - 8, y - 2].contains(&py);
                let stave = (px - x).rem_euclid(5) == 0 && !hoop;
                put(c, px, py + bow, if hoop { &IRON } else { &DRIFT }, 2.6 - across * 1.5 - stave as i32 as f32 * 1.1 + hoop as i32 as f32 * 0.6);
            }
        }
        for dy in -3..=3i32 {
            for dx in -9..=9i32 {
                if (dx as f32 / 9.4).hypot(dy as f32 / 3.6) <= 1.0 {
                    let crack = dx == 3 && dy > -2 || dx == 4 && dy < 0;
                    put(c, x + dx, y - 11 + dy, &DRIFT, if crack { 0.0 } else { 3.1 - (dx.rem_euclid(5) == 0) as i32 as f32 * 0.8 - (dy == 3) as i32 as f32 });
                }
            }
        }
    });
    // Its handle hangs down.
    for n in 0..=24 {
        let a = n as f32 / 24.0 * PI;
        c.set(x + (a.cos() * 11.0) as i32, y - 3 + (a.sin() * 6.0) as i32, IRON[3]);
    }
}

/// A mat of knotted rope, and a plank to the grass outside. Left and right of
/// it is the board against which the boat leans.
fn way_out(c: &mut Canvas) {
    let (x, _) = px(ROOM.door);
    let gap = (x - 20, x + 20);
    for py in 244..HIGH {
        for px in 6..WIDE - 6 {
            if (gap.0..gap.1).contains(&px) || at(px, py) == At::Outside {
                continue;
            }
            let k = py - 244;
            let grain = noise(px, py * 6, 13, 68) - 0.5;
            let level = [0.0, 4.2, 3.4, 2.5, 2.4, 2.3, 0.6, 2.0, 1.9, 1.8, 1.6, 1.4][k as usize] + grain * 0.9 + lum(px, py) * 0.5;
            let joint = px % 118 == 40 && k > 0;
            c.set(px, py, tone(&TAR, if joint { 0.5 } else { level }, px, py));
        }
    }
    for px in gap.0..gap.1 {
        for py in 244..HIGH {
            let board = (py - 244) / 6;
            let level = if (py - 244) % 6 == 5 { 0.8 } else { 2.7 + (noise(px, py * 5, 11, 69 + board as u32) - 0.5) };
            c.set(px, py, tone(&DECK, level, px, py));
        }
    }
    for side in [gap.0 - 4, gap.1 - 1] {
        part(c, |c| bar(c, (side as f32 + 2.0, 238.0), (side as f32 + 2.0, 256.0), 2.4, &TIMBER, 2.3));
    }
    let (mx, my) = (x, 242);
    shadow(c, (mx + 1, my + 2), (20, 7));
    part(c, |c| {
        for dy in -6..=6i32 {
            for dx in -17..=17i32 {
                let d = (dx as f32 / 17.5).powi(4) + (dy as f32 / 6.6).powi(4);
                if d <= 1.0 {
                    // Strands that go over and under each other.
                    let (a, b) = ((dx + dy * 2).rem_euclid(8), (dx - dy * 2).rem_euclid(8));
                    let over = (dx + 32) / 4 % 2 == (dy + 32) / 2 % 2;
                    let level = if a < 2 && over || b < 2 && !over { 3.6 } else if a < 3 || b < 3 { 2.5 } else { 1.2 };
                    put(c, mx + dx, my + dy, &ROPE, if d > 0.62 { 2.9 - ((dx + dy) % 3 == 0) as i32 as f32 } else { level });
                }
            }
        }
    });
}

// --- in front ------------------------------------------------------------------------

/// A trap for eels that caught one in all its life. Rods wait in it for a new
/// ring or a new handle.
pub fn trap() -> (Canvas, i32, i32) {
    let (w, h) = (52, 96);
    let mut c = Canvas::new(w, h);
    for (foot, tip, row) in [((22i32, 66i32), (9i32, 22i32), 1usize), ((30, 66), (38, 12), 6), ((26, 66), (24, 30), 4), ((33, 66), (47, 26), 2)] {
        let [wood, handle, bob] = items(Slot::Rod)[row].colors;
        part(&mut c, |c| {
            for k in 0..=60 {
                let t = k as f32 / 60.0;
                let (x, y) = (foot.0 as f32 + (tip.0 - foot.0) as f32 * t.powf(1.4), foot.1 as f32 + (tip.1 - foot.1) as f32 * t);
                let color = if t < 0.3 { handle } else { wood };
                c.rect(x as i32, y as i32, 1, 2, shade(color, 112));
                if t < 0.75 {
                    c.rect(x as i32 + 1, y as i32, 1, 2, shade(color, 80));
                }
                if k % 14 == 9 && t > 0.3 {
                    c.set(x as i32 - 1, y as i32, GOLD[2]);
                }
            }
        });
        let (x, y) = (tip.0 + (tip.0 - foot.0).signum() * 2, tip.1 + 2);
        for k in 0..8 {
            c.set(x, y + k, CREAM[3]);
        }
        part(&mut c, |c| {
            c.rect(x - 1, y + 8, 3, 2, bob);
            c.rect(x - 1, y + 10, 3, 2, CREAM[3]);
        });
    }
    part(&mut c, |c| {
        for y in 56..h - 1 {
            let t = (y - 56) as f32 / (h - 57) as f32;
            // A wide mouth, a neck, and a belly.
            let half = if t < 0.16 { 15.0 - t * 30.0 } else { 10.5 + ((t - 0.16) / 0.84 * PI * 0.8).sin() * 7.5 };
            for x in (28.0 - half) as i32..=(28.0 + half) as i32 {
                let across = (x as f32 - 28.0) / half;
                let bow = ((1.0 - across * across).max(0.0).sqrt() * 3.0) as i32;
                let (row, post) = ((y - bow) / 2, ((across.asin() + 2.0) * 7.0) as i32);
                let over = (row + post) % 2 == 0;
                let hoop = [56, 57, 62, 76, 77].contains(&(y - bow + 3));
                let level = if hoop { 3.2 } else if over { 2.7 } else { 1.5 } - across * 1.1;
                if y - bow + 3 < h {
                    put(c, x, y, if hoop { &TIMBER } else { &ROPE }, level);
                }
            }
        }
    });
    (c, 351 - 28, 252)
}

/// Reeds that came in with the lake, and the post that his boat was tied to.
pub fn reeds() -> (Canvas, i32, i32) {
    let (w, h) = (92, 104);
    let mut c = Canvas::new(w, h);
    part(&mut c, |c| {
        bar(c, (64.0, 62.0), (64.0, 104.0), 4.4, &TIMBER, 1.5);
        c.ellipse(64.0, 62.0, 4.4, 1.9, TIMBER[3]);
        for n in 0..4 {
            slack(c, (60, 70 + n * 2), (68, 70 + n * 2), 1.0, &ROPE);
        }
    });
    slack(&mut c, (68, 76), (91, 92), 5.0, &ROPE);
    let blades: [(i32, i32, f32); 11] = [(8, 72, -5.0), (13, 92, 3.0), (18, 60, -7.0), (22, 80, 7.0), (27, 50, 11.0), (4, 48, -3.0), (33, 66, 5.0), (38, 40, 12.0), (44, 30, 10.0), (30, 34, -9.0), (50, 20, 7.0)];
    for (n, (x, long, lean)) in blades.into_iter().enumerate() {
        part(&mut c, |c| {
            for k in 0..long {
                let t = k as f32 / long as f32;
                let px = x as f32 + lean * t * t;
                let half = if t > 0.86 { 0 } else { 1 };
                let tones = &SAIL;
                c.set(px as i32, h - 1 - k, pick(tones, 0.7 + t * 1.7));
                if half > 0 {
                    c.set(px as i32 + 1, h - 1 - k, pick(tones, 0.1 + t * 1.3));
                }
            }
            if n % 3 == 1 {
                let (px, top) = (x as f32 + lean * 0.9, h - long);
                c.rect(px as i32 - 1, top + 2, 3, 12, TIMBER[2]);
                c.rect(px as i32 - 1, top + 2, 1, 11, TIMBER[3]);
                c.rect(px as i32, top - 3, 1, 5, SAIL[2]);
            }
        });
    }
    (c, 12, HIGH)
}

/// So that the slip and the stage know of each other.
pub fn posts(c: &mut Canvas) {
    for x in [STAGE.0 + 3, STAGE.0 + 27, shore(STAGE.3) - 8] {
        let y = STAGE.3 + THICK;
        part(c, |c| bar(c, (x as f32, y as f32), (x as f32, y as f32 + 5.0), 2.0, &TIMBER, 1.6));
        for k in 0..9 {
            c.blend(x - 3 + k % 7, y + 7 + k / 3, 0x0E1830, 120);
        }
    }
}

const PAINT: Ramp = [0x22323F, 0x2C4650, 0x3A5F62, 0x4F7D76, 0x6C9A88, 0x93B89E, 0xB9D2B4, 0xDDE8CC];

/// The cover of the hatch, which came off when the boat was turned over. It
/// floats now, tied to the stage.
pub fn hatch(c: &mut Canvas) {
    let (left, right, top, low) = HATCH;
    for x in left..right {
        for k in 0..3 {
            c.blend(x, low + k, 0x0C1428, 130 - k * 36);
        }
    }
    part(c, |c| {
        for y in top + 1..low - 1 {
            for x in left + 1..right - 1 {
                let (n, across) = ((x - left) / 7, (x - left) % 7);
                let own = (hash(n, 4, 71) % 10) as f32 / 12.0 - 0.3;
                let grain = noise(x * 6, y, 11, 72) - 0.5;
                // Its front side is as thick as the boards are.
                let face = y > low - 4;
                let level = if face { 1.3 } else { 2.5 + lum(x, y) + own + grain + (y == top + 1) as i32 as f32 * 0.5 };
                let level = level - if across == 6 { 1.4 } else { 0.0 } + if across == 0 { 0.4 } else { 0.0 };
                // There is still some of the green paint on it.
                let paint = noise(x, y * 2, 7, 73) + (n % 2) as f32 * 0.12;
                let tones: &[u32] = if paint > 0.42 && !face { &PAINT } else { &DECK };
                c.set(x, y, tone(tones, level + 0.4, x, y));
            }
        }
        // Two strips hold it together.
        for y in [top + 3, low - 8] {
            for x in left + 2..right - 2 {
                c.set(x, y, tone(&DECK, 3.9, x, y));
                c.set(x, y + 1, tone(&DECK, 2.9, x, y));
                c.set(x, y + 2, tone(&DECK, 0.9, x, y));
            }
            for x in [left + 4, left + 18, right - 6] {
                c.set(x, y, IRON[3]);
            }
        }
    });
    // A ring to lift it by, and the rope that holds it.
    c.stamp(right - 13, low - 13, &[".ii.", "i..i", "i..d", ".dd."], false, |l, _, _| Some(IRON[if l == 'i' { 4 } else { 2 }]));
    slack(c, (left + 2, top + 5), (left - 4, STAGE.3 - 2), 2.0, &ROPE);
}
