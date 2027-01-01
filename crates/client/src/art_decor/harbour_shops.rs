//! The five shops of the harbour. Each tells by its shape, and by what hangs
//! on it, what there is to buy: the tailor, the rod maker, the toy shop, the
//! shop for home and garden, and the tea house.

use super::garden::{BERRY, CREAM, GOLD, Pen, ROSE, ball, board, inks, paint, part, poly};
use super::garden_houses::chimney;
use super::harbour::{
    DARK, DRIFT, HONEY, PEACH, PLASTER, RED, SEA, STONES, TIMBER, WINE, beam, boards, cloth, crooked, entrance, footing,
    lit, moss, paper, plaster, puffs, round_window, shade_below, show_window, swing, tiles,
};
use crate::art_props::{APRICOT, CORAL, FUR, ICE, MINT, PLUM, Sprite, Tones, clouds, pick, sprite, tube};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::hash;
use std::f32::consts::{PI, TAU};

const WIDE: i32 = 140;
const HIGH: i32 = 152;
/// The row on which all of them stand.
const FOOT: i32 = 146;
const MID: i32 = 70;

/// Where light falls out of them: to the right of the foot, above it, and how
/// far it reaches.
pub const WINDOWS: [&[(i32, i32, i32)]; 5] = [
    &[(-20, 24, 62), (18, 16, 46), (-8, 70, 30)],
    &[(-8, 66, 50), (8, 18, 46)],
    &[(-16, 22, 64), (0, 72, 44), (26, 16, 44)],
    &[(-22, 24, 62), (17, 16, 46), (20, 76, 34)],
    &[(-24, 30, 74), (24, 30, 74), (0, -26, 72)],
];

pub fn draw(look: usize) -> Sprite {
    let mut c = Canvas::new(WIDE, HIGH);
    let (foot, shadow) = match look % 5 {
        0 => tailor(&mut c),
        1 => rod_maker(&mut c),
        2 => toy_shop(&mut c),
        3 => home_and_garden(&mut c),
        _ => tea_house(&mut c),
    };
    let mut it = sprite(c, (foot, FOOT), 0.0, shadow);
    it.roots.retain(|r| r.1 >= FOOT - 1);
    it
}

pub fn draw_moving(pen: &mut Pen, look: usize) {
    match look % 5 {
        0 => puffs(pen, (31, 100), 2.4, 26.0),
        1 => reel(pen),
        2 => kite(pen),
        3 => puffs(pen, (41, 101), 2.2, 24.0),
        _ => {
            puffs(pen, (-9, 28), 1.6, 22.0);
            puffs(pen, (30, 104), 2.6, 26.0);
        }
    }
}

const TOP_HAT: &[&str] = &["..4333.", "..4332.", "..4332.", "..bbbb.", "..4332.", "4433322", ".22211."];
const STRAW_HAT: &[&str] = &["...4433...", "..444332..", "..ccccbb..", "4443333322", ".22222211."];
const BERET: &[&str] = &["....2....", ".4433332.", "443333322", "433333222", ".2211122."];

/// A roof like a big soft hat, and a scarf around the door.
fn tailor(c: &mut Canvas) -> (i32, i32) {
    let ends = (MID - 41, MID + 41);
    chimney(c, MID + 31, (50, 84), &RED);
    plaster(c, ends, (92, FOOT), &PLASTER);
    footing(c, ends, (FOOT - 6, FOOT), 841);
    for x in [ends.0, MID - 1, ends.1 - 3] {
        beam(c, (x, 96), (4, FOOT - 102));
    }
    beam(c, (ends.0, 102), (83, 4));
    shade_below(c, ends, 101, 9);
    // Hats on their stands.
    show_window(c, (35, 62), (113, 133), &TIMBER);
    c.rect(35, 132, 28, 2, TIMBER[1]);
    for (x, y) in [(40, 127), (49, 124), (58, 129)] {
        c.rect(x, y, 1, 133 - y, TIMBER[0]);
    }
    part(c, |c| c.stamp(37, 120, TOP_HAT, false, inks(&WINE, &CORAL)));
    part(c, |c| c.stamp(45, 117, BERET, false, inks(&SEA, &SEA)));
    part(c, |c| c.stamp(53, 125, STRAW_HAT, false, inks(&HONEY, &RED)));
    entrance(c, 88, FOOT, (8, 31), &SEA);
    // The roof is drawn up to a tip that has fallen over.
    part(c, |c| {
        tiles(c, (16, 102), &RED, 842, |t| {
            let half = 1.5 + t * 17.0 + t.powf(2.2) * 30.5;
            (MID as f32 - half, MID as f32 + half)
        });
        crooked(c, FOOT, |up| ((up - 84.0).max(0.0) / 46.0).powi(2) * 19.0, |_| 0.0);
    });
    moss(c, &[(20, 88, 20, 11), (33, 76, 12, 8), (98, 90, 18, 9)]);
    // A window under a small roof of its own.
    part(c, |c| plaster(c, (52, 70), (66, 84), &PLASTER));
    round_window(c, (61, 76), 5.0, &TIMBER);
    part(c, |c| tiles(c, (58, 69), &RED, 843, |t| (60.0 - t * 12.0, 62.0 + t * 12.0)));
    crooked(c, FOOT, |up| (up - 44.0).max(0.0).powf(1.5) * 0.008, |x| ((x - 70.0) / 46.0).powi(2) * -2.0 + 1.0);
    scarf(c);
    needle(c);
    (MID, 48)
}

/// As in a pincushion, with its thread still in it.
fn needle(c: &mut Canvas) {
    for n in 0..=60 {
        let t = n as f32 / 60.0;
        let (x, y) = (97.0 + t * 12.0 + (t * PI).sin() * 3.0, 17.0 + t * 22.0 - (t * PI).sin() * 5.0);
        c.set(x as i32, y as i32, CREAM[3]);
    }
    // It goes in on the left of the tip and comes out on the right.
    part(c, |c| tube(c, &GOLD, 12, |t| (69.0 + t * 6.0, 35.0 - t * 4.5, 0.8)));
    part(c, |c| tube(c, &GOLD, 24, |t| (88.0 + t * 9.0, 22.5 - t * 6.5, 0.9 + (t > 0.6) as i32 as f32 * 0.7)));
    c.rect(95, 17, 2, 1, GOLD[0]);
}

/// Warm, far too long, and worn by the door.
fn scarf(c: &mut Canvas) {
    const WAY: [(f32, f32); 7] =
        [(74.0, 136.0), (73.0, 124.0), (76.0, 113.0), (88.0, 108.5), (100.0, 112.0), (103.5, 121.0), (102.0, 129.0)];
    let at = |t: f32| {
        let t = t * (WAY.len() - 1) as f32;
        let n = (t as usize).min(WAY.len() - 2);
        let p = |k: i32| WAY[(n as i32 + k).clamp(0, WAY.len() as i32 - 1) as usize];
        let (a, b, c, d, u) = (p(-1), p(0), p(1), p(2), t - n as f32);
        let curve = |a: f32, b: f32, c: f32, d: f32| {
            b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a)))
        };
        (curve(a.0, b.0, c.0, d.0), curve(a.1, b.1, c.1, d.1))
    };
    part(c, |c| {
        for n in 0..=420 {
            let t = n as f32 / 420.0;
            let (x, y) = at(t);
            let tones = cloth((t * 20.99) as i32);
            for (dx, dy) in (-4..=4).flat_map(|dy| (-4..=4).map(move |dx: i32| (dx, dy))) {
                if dx * dx + dy * dy <= if t < 0.2 || t > 0.86 { 17 } else { 13 } {
                    let knit = (dx + dy * 2).rem_euclid(3) == 0;
                    c.set(x as i32 + dx, y as i32 + dy, pick(tones, 3.2 - (dx + dy) as f32 * 0.34 - knit as i32 as f32 * 0.5));
                }
            }
        }
        for (x0, y0) in [(71, 140), (99, 133)] {
            for k in 0..4 {
                c.rect(x0 + k * 2, y0, 1, 4, HONEY[3 - (k > 1) as usize]);
            }
        }
    });
}

/// How a rod looks that leans somewhere.
fn rod(c: &mut Canvas, from: (f32, f32), to: (f32, f32), tones: &Tones) {
    part(c, |c| {
        tube(c, tones, 90, |t| (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t, if t < 0.2 { 1.5 } else { 0.8 }));
        ball(c, (from.0 + 2.0, from.1 - 11.0), (2.4, 2.4), &GOLD, 0.3);
    });
}

/// Narrow and high, with a rod out of the upper window and a reel on the shed.
fn rod_maker(c: &mut Canvas) -> (i32, i32) {
    let low = (38, 76);
    // The shed with the reel, behind the corner of the tower.
    boards(c, (74, 108), (108, FOOT), &DRIFT, false, 851);
    footing(c, (74, 108), (FOOT - 5, FOOT), 852);
    beam(c, (105, 108), (4, FOOT - 113));
    shade_below(c, (74, 108), 110, 7);
    part(c, |c| tiles(c, (94, 111), &HONEY, 853, |t| (70.0, 101.0 + t * 13.0)));
    part(c, |c| {
        boards(c, low, (92, FOOT), &DRIFT, false, 854);
        footing(c, low, (FOOT - 6, FOOT), 855);
        for x in [low.0, low.1 - 3] {
            beam(c, (x, 96), (4, FOOT - 102));
        }
    });
    shade_below(c, low, 100, 9);
    entrance(c, 65, FOOT, (8, 31), &BERRY);
    // Rods lean under the overhanging floor.
    rod(c, (45.0, 142.0), (43.0, 103.0), &RED);
    rod(c, (50.0, 142.0), (51.0, 103.0), &SEA);
    // The upper floor is wider than the lower one.
    part(c, |c| {
        plaster(c, (33, 81), (62, 98), &PLASTER);
        for x in [33, 78] {
            beam(c, (x, 62), (4, 36));
        }
        beam(c, (33, 95), (49, 5));
    });
    for (x, side) in [(37, 1), (77, -1)] {
        for k in 0..12 {
            c.rect(x + side * k, 94 - k, 1, 2, TIMBER[1 + (side > 0) as usize]);
        }
    }
    for x in [38, 74] {
        part(c, |c| poly(c, &[(x as f32, 99.0), (x as f32 + 4.0, 99.0), (x as f32 + 2.0, 106.0)], |_, _| TIMBER[2]));
    }
    round_window(c, (57, 80), 9.0, &TIMBER);
    shade_below(c, (33, 81), 64, 7);
    // The big rod is fixed to a beam under the gable.
    part(c, |c| tiles(c, (14, 64), &HONEY, 856, |t| {
        let half = 2.5 + t * 20.0 + t.powf(2.6) * 9.0;
        (57.0 - half, 57.0 + half)
    }));
    moss(c, &[(27, 50, 15, 10), (74, 55, 12, 7)]);
    part(c, |c| ball(c, (57.0, 46.0), (6.4, 6.4), &TIMBER, 0.4));
    lit(c, (53, 61), (42, 50), |x, y| (x - 57).pow(2) + (y - 46).pow(2) <= 18);
    c.rect(57, 42, 1, 9, TIMBER[1]);
    part(c, |c| c.stamp(54, 7, &["..3..", ".343.", "..2..", "..2..", "..2..", "..1..", "..1.."], false, inks(&GOLD, &GOLD)));
    crooked(c, FOOT, |up| ((up / 130.0) * PI * 1.25).sin() * 2.6 - (up - 92.0).max(0.0) * 0.07, |_| 0.0);
    part(c, |c| {
        tube(c, &TIMBER, 220, |t| (66.0 + t * 52.0, 62.0 - t * 46.0 + t * t * 9.0 + t.powi(6) * 5.0, 2.3 - t * 1.5));
        ball(c, (76.0, 58.0), (4.2, 4.2), &GOLD, 0.2);
    });
    c.ellipse(76.0, 58.0, 1.4, 1.4, GOLD[0]);
    // Its line, a float and a wooden fish.
    c.line((118, 31), (118, 62), CREAM[3]);
    part(c, |c| ball(c, (118.0, 64.0), (3.4, 3.8), &CREAM, 0.2));
    for x in 115..=121 {
        for y in 64..69 {
            if c.get(x, y) != 0 && c.get(x, y) & 0xFF_FFFF != CREAM[0] && ((x - 118) as f32 / 3.4).powi(2) + ((y - 64) as f32 / 3.8).powi(2) <= 1.0 {
                c.set(x, y, CORAL[if x < 118 { 2 } else { 1 }]);
            }
        }
    }
    c.line((118, 69), (118, 74), CREAM[3]);
    part(c, |c| {
        c.stamp(
            109, 75,
            &[".....33.........", "...4333333....33", ".344433333322333", "34k43333322333.2", "3333333322222.22", ".222222222..1122", "....111.......11"],
            false, inks(&SEA, &SEA),
        )
    });
    rim_of_reel(c);
    (72, 40)
}

/// The middle of the reel, from the foot.
const REEL: (i32, i32) = (20, 20);
const REEL_WIDE: f32 = 14.0;

fn rim_of_reel(c: &mut Canvas) {
    let (x, y) = (72 + REEL.0, FOOT - REEL.1);
    let reach = REEL_WIDE as i32;
    part(c, |c| {
        for (dx, dy) in (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy))) {
            let far = ((dx * dx + dy * dy) as f32).sqrt();
            if far <= REEL_WIDE {
                let level = if far > REEL_WIDE - 3.0 { 3.0 - (dx + dy) as f32 / 12.0 } else { 0.4 };
                c.set(x + dx, y + dy, pick(&TIMBER, level));
            }
        }
    });
}

/// It turns slowly, as if somebody were winding line.
fn reel(pen: &mut Pen) {
    let (x, up) = REEL;
    let turn = pen.it.clock as f32 / 5200.0;
    for n in 0..6 {
        let a = (turn + n as f32 / 6.0) * TAU;
        for k in 3..(REEL_WIDE as i32 - 2) {
            let (dx, dy) = (a.cos() * k as f32, a.sin() * k as f32);
            let (px, pu) = (x + dx.round() as i32, up - dy.round() as i32);
            pen.set(px, pu, TIMBER[4]);
            pen.set(px + (a.sin().abs() > 0.7) as i32, pu + (a.sin().abs() <= 0.7) as i32, TIMBER[2]);
        }
    }
    for (dx, dy) in (-6..=6).flat_map(|dy| (-6..=6).map(move |dx: i32| (dx, dy))) {
        let d: i32 = dx * dx + dy * dy;
        let wound = (d as f32).sqrt() + (dx as f32).atan2(dy as f32) / TAU;
        if d <= 38 {
            let tone = if d <= 4 { GOLD[3 - (d > 1) as usize] } else { pick(&HONEY, 3.4 - (dx + dy) as f32 * 0.14 - (wound % 2.0 < 0.7) as i32 as f32) };
            pen.set(x + dx, up - dy, tone);
        }
    }
    let a = turn * TAU;
    let (hx, hy) = (x + (a.cos() * 9.0).round() as i32, up - (a.sin() * 9.0).round() as i32);
    for (dx, dy, tone) in [(0, 0, 3), (1, 0, 2), (0, 1, 4), (1, 1, 3)] {
        pen.set(hx + dx, hy + dy, CORAL[tone]);
    }
}

const TEDDY: &[&str] = &[".33...33.", ".3444332.", "..4k4k3..", "..44p43..", "...333...", ".3344332.", "3.34432.2", "..33332..", "..3...2..", ".33...22."];

/// Round like a drum, with a striped awning, and a kite over it.
fn toy_shop(c: &mut Canvas) -> (i32, i32) {
    let ends = (MID - 42, MID + 42);
    boards(c, ends, (92, FOOT), &SEA, true, 861);
    footing(c, ends, (FOOT - 5, FOOT), 862);
    for x in [ends.0, ends.1 - 3] {
        beam(c, (x, 96), (4, FOOT - 101));
    }
    show_window(c, (36, 76), (110, 134), &FUR);
    // What one wants to have: a bear, a ball, a boat, a top.
    part(c, |c| c.stamp(39, 124, TEDDY, false, inks(&FUR, &FUR)));
    part(c, |c| ball(c, (55.0, 129.0), (5.2, 5.2), &CORAL, 0.3));
    paint(c, |x, y| {
        let (dx, dy) = ((x - 55) as f32, (y - 129) as f32);
        (dx * dx + dy * dy <= 27.0 && (dx + dy * 0.3).abs() < 1.7).then(|| CREAM[if dy < 1.0 { 4 } else { 3 }])
    });
    part(c, |c| {
        poly(c, &[(69.0, 113.0), (69.0, 126.0), (63.0, 126.0)], |_, _| CREAM[4]);
        poly(c, &[(70.0, 116.0), (70.0, 126.0), (75.0, 126.0)], |_, _| CREAM[3]);
        c.stamp(62, 127, &["333333333333332", ".3222222222221.", "..22222222211.."], false, inks(&GOLD, &GOLD));
    });
    c.rect(36, 134, 41, 1, FUR[0]);
    entrance(c, 96, FOOT, (8, 31), &RED);
    // The roof.
    part(c, |c| {
        tiles(c, (43, 102), &WINE, 863, |t| {
            let round = (1.0 - (1.0 - t).powf(2.1)).max(0.0).powf(0.7);
            let half = 4.0 + round * 42.0 + t.powf(8.0) * 5.0;
            (MID as f32 - half, MID as f32 + half)
        });
        // Its rows bend around the dome.
        crooked(c, 102, |_| 0.0, |x| ((x - 70.0) / 46.0).powi(2) * 15.0);
    });
    moss(c, &[(90, 78, 18, 9), (25, 84, 15, 10)]);
    round_window(c, (MID, 74), 10.0, &HONEY);
    // Its bars make a star.
    for a in [PI * 0.25, PI * 0.75] {
        for k in -9..=9 {
            let (dx, dy) = ((a.cos() * k as f32).round() as i32, (a.sin() * k as f32).round() as i32);
            c.set(MID + dx, 74 + dy, HONEY[1]);
        }
    }
    part(c, |c| ball(c, (MID as f32, 74.0), (3.0, 3.0), &HONEY, 0.8));
    awning(c, (30, 110), (98, 113));
    shade_below(c, (34, 106), 114, 5);
    part(c, |c| {
        c.rect(MID - 1, 33, 2, 11, TIMBER[2]);
        ball(c, (MID as f32, 33.0), (2.6, 2.6), &GOLD, 0.6);
    });
    crooked(c, FOOT, |up| (up / 104.0 * PI).sin() * -1.6 + (up - 80.0).max(0.0) * 0.05, |x| ((x - 70.0) / 46.0).powi(2) * -1.6 + 0.8);
    (MID, 48)
}

/// Cloth in stripes with a scalloped edge.
fn awning(c: &mut Canvas, (left, right): (i32, i32), (top, foot): (i32, i32)) {
    part(c, |c| {
        for y in top..=foot + 4 {
            let t = (y - top) as f32 / (foot - top) as f32;
            let spread = (t.min(1.0) * 4.0) as i32;
            for x in left - spread..=right + spread {
                let along = (x - left + spread) as f32 / (right - left + spread * 2 + 1) as f32 * 11.0;
                let (n, u) = (along as i32, along.fract());
                if y > foot && (u - 0.5).abs() > 0.5 - ((y - foot) as f32 / 5.0).powi(2) * 0.5 {
                    continue;
                }
                let tones = if n % 2 == 0 { &CORAL } else { &CREAM };
                let level = 3.7 - t * 0.8 - (x - left) as f32 / (right - left) as f32 * 0.9 - (y == foot) as i32 as f32 * 1.1;
                c.set(x, y, pick(tones, level));
            }
        }
    });
}

/// It pulls at its string over the roof.
fn kite(pen: &mut Pen) {
    let clock = pen.it.clock;
    let (sx, sy) = (swing(clock, 5300.0, 4.0), swing(clock, 3700.0, 3.0));
    let (x, up) = (37.0 + sx, 124.0 + sy);
    let from = (1.0, 113.0);
    for n in 0..=60 {
        let t = n as f32 / 60.0;
        let hang = (t * PI).sin() * 2.0;
        pen.set((from.0 + (x - from.0) * t).round() as i32, (from.1 + (up - 9.0 - from.1) * t - hang).round() as i32, CREAM[2]);
    }
    // Long and leaning, in four colours.
    let inside = |px: f32, pu: f32, grow: f32| {
        let (dx, dy) = (px - x - (pu - up) * 0.3, pu - up);
        let long = if dy > 0.0 { 8.0 } else { 13.0 };
        ((dx.abs() / (7.5 + grow) + dy.abs() / (long + grow)) <= 1.0).then_some((dx, dy))
    };
    for (px, pu) in (-16..=16).flat_map(|dy| (-14..=14).map(move |dx| (x as i32 + dx, up as i32 + dy))) {
        if let Some((dx, dy)) = inside(px as f32, pu as f32, 0.0) {
            let tones = match (dx < 0.0, dy > 0.0) {
                (true, true) => &GOLD,
                (false, true) => &CORAL,
                (true, false) => &CORAL,
                _ => &GOLD,
            };
            let spar = dx.abs() < 0.6 || dy.abs() < 0.6;
            pen.set(px, pu, if spar { CREAM[4] } else { tones[if dx < 0.0 { 3 } else { 2 }] });
        } else if inside(px as f32, pu as f32, 1.7).is_some() {
            pen.set(px, pu, DARK);
        }
    }
    // The tail with its bows.
    let tip = (x - 3.9, up - 13.0);
    for n in 0..26 {
        let t = n as f32 / 26.0;
        let px = tip.0 - t * 10.0 + (t * 9.0 - clock as f32 / 420.0).sin() * 2.4 * t;
        let pu = tip.1 - t * 15.0;
        pen.set(px.round() as i32, pu.round() as i32, CREAM[3]);
        if n % 8 == 7 {
            for (dx, dy) in [(-2, 1), (-2, 0), (-1, 0), (1, 0), (2, 0), (2, -1), (-2, -1), (2, 1)] {
                pen.set(px.round() as i32 + dx, pu.round() as i32 + dy, [ICE[3], ROSE[3], MINT[3]][n / 8 % 3]);
            }
        }
    }
}

/// Low and broad, with a meadow on its roof and a little house in it.
fn home_and_garden(c: &mut Canvas) -> (i32, i32) {
    let ends = (MID - 45, MID + 45);
    // The house on the roof.
    chimney(c, 110, (52, 74), &PEACH);
    part(c, |c| {
        plaster(c, (74, 106), (58, 92), &PLASTER);
        for x in [74, 103] {
            beam(c, (x, 58), (4, 34));
        }
    });
    shade_below(c, (74, 106), 66, 5);
    round_window(c, (90, 74), 6.0, &TIMBER);
    part(c, |c| tiles(c, (38, 65), &WINE, 871, |t| (88.0 - t * 19.0 - t * t * 2.0, 92.0 + t * 19.0 + t * t * 2.0)));
    // Trees and flowers beside it.
    part(c, |c| {
        tube(c, &PLUM, 40, |t| (42.0 + (t * PI).sin() * 1.5, 88.0 - t * 22.0, 1.9));
        clouds(c, &[(37.0, 58.0, 7.5), (48.0, 59.0, 7.0), (42.0, 52.0, 7.5), (43.0, 63.0, 6.5)], &MINT, 872);
    });
    for (x, y) in [(38, 55), (46, 60), (41, 64), (50, 56)] {
        part(c, |c| ball(c, (x as f32, y as f32), (1.6, 1.6), &APRICOT, 0.8));
    }
    for (x, y, tones) in [(57, 69, &GOLD), (62, 76, &CREAM), (67, 73, &ROSE), (28, 76, &CREAM)] {
        c.line((x, y), (x, 88), MINT[1]);
        c.set(x - 1, y + 9, MINT[2]);
        c.set(x + 1, y + 7, MINT[2]);
        part(c, |c| c.stamp(x - 2, y - 3, &[".34.", "34y3", "3yy2", ".32."], false, inks(tones, tones)));
    }
    // The wall below.
    plaster(c, ends, (94, FOOT), &PEACH);
    footing(c, ends, (FOOT - 6, FOOT), 873);
    for x in [ends.0, 66, ends.1 - 3] {
        beam(c, (x, 100), (4, FOOT - 106));
    }
    shade_below(c, ends, 103, 9);
    // Lamps, a clock and a plant for the house.
    show_window(c, (34, 61), (113, 133), &TIMBER);
    part(c, |c| {
        c.stamp(36, 121, &["..44..", ".4443.", "444333", "...1..", "...1..", "...1..", "...1..", "...1..", "...1..", "..111."], false, inks(&CORAL, &CORAL));
    });
    part(c, |c| {
        ball(c, (48.0, 125.5), (4.2, 4.2), &CREAM, 0.6);
        c.rect(48, 123, 1, 3, DARK);
        c.rect(48, 125, 3, 1, DARK);
        c.rect(45, 130, 7, 2, TIMBER[2]);
    });
    part(c, |c| {
        ball(c, (57.5, 122.5), (4.4, 4.2), &MINT, 0.5);
        c.stamp(54, 127, &["3333332", ".33322.", ".33322.", "..322.."], false, inks(&RED, &RED));
    });
    entrance(c, 87, FOOT, (8, 31), &HONEY);
    // A lamp on a hook beside the door.
    part(c, |c| c.stamp(104, 108, &["22222..", "2...2..", "....2.."], false, inks(&TIMBER, &TIMBER)));
    paper(c, (105, 111), 4.2, 0);
    // Green all along the edge of the roof, and tiles under it.
    part(c, |c| tiles(c, (88, 102), &WINE, 874, |t| (MID as f32 - 47.0 - t * 6.0, MID as f32 + 47.0 + t * 6.0)));
    for n in 0..30 {
        let r = hash(n, 1, 875);
        let (x, y) = (MID - 47 + n * 94 / 29, 86 + (r % 4) as i32);
        part(c, |c| ball(c, (x as f32, y as f32), (4.4, 3.6), &MINT, (r >> 4 & 3) as f32 * 0.25 - 0.2));
    }
    for n in 0..13 {
        let r = hash(n, 2, 875);
        let (x, y) = (MID - 44 + n * 7 + (r % 4) as i32, 84 + (r >> 4) as i32 % 5);
        let tones = [&ROSE, &CREAM, &GOLD][(r >> 8) as usize % 3];
        c.stamp(x, y, &[".4.", "4y3", ".3."], false, inks(tones, tones));
    }
    // Ivy that has found its way down.
    for (x, long) in [(28, 30), (32, 19), (70, 13), (110, 24), (106, 12), (75, 9)] {
        for k in 0..long {
            let y = 91 + k;
            let sway = ((k as f32 * 0.45 + x as f32).sin() * 1.3) as i32;
            c.set(x + sway, y, MINT[1]);
            if k % 3 != 2 && k + 2 < long {
                let side = if k % 2 == 0 { 1 } else { -1 };
                c.set(x + sway + side, y, MINT[3]);
                c.set(x + sway + side * 2, y, MINT[2]);
                c.set(x + sway + side, y + 1, MINT[1]);
            }
        }
    }
    crooked(c, FOOT, |up| (up - 46.0).max(0.0) * -0.035, |x| ((x - 70.0) / 50.0).powi(2) * -1.4 + 0.7);
    (MID, 52)
}

/// Open to the water, under a wide roof with lifted corners.
fn tea_house(c: &mut Canvas) -> (i32, i32) {
    let ends = (MID - 46, MID + 46);
    chimney(c, MID + 30, (46, 70), &STONES);
    // The room: light, a shelf with pots, a counter with a kettle.
    for y in 88..=FOOT - 8 {
        for x in ends.0..=ends.1 {
            let (dx, dy) = ((x - MID) as f32 / 62.0, (y - 110) as f32 / 46.0);
            let near = 1.0 - (dx * dx + dy * dy).sqrt();
            c.glow(x, y, pick(&[0x8A3F42, 0xB9604A, 0xE08E54, 0xF8B86C, 0xFFDC98], 0.6 + near * 4.2 + (bayer(x, y) - 8) as f32 / 18.0));
        }
    }
    for (from, to) in [(ends.0 + 6, MID - 18), (MID + 16, ends.1 - 6)] {
        c.rect(from, 118, to - from, 2, TIMBER[1]);
        c.rect(from, 117, to - from, 1, TIMBER[3]);
    }
    for (x, tones) in [(33, &SEA), (41, &ROSE), (88, &CREAM), (96, &RED), (105, &SEA)] {
        part(c, |c| c.stamp(x - 3, 110, &["..33..", ".3333.", "343322", "333322", ".3322."], false, inks(tones, tones)));
    }
    part(c, |c| board(c, (MID - 20, 124), (38, 15), &TIMBER));
    part(c, |c| board(c, (MID - 22, 122), (42, 4), &FUR));
    part(c, |c| {
        tube(c, &DRIFT, 24, |t| (MID as f32 - 5.0 + t * 6.0, 117.0 - t * 5.0, 1.2));
        ball(c, (MID as f32 - 9.0, 117.0), (6.0, 4.8), &DRIFT, -0.2);
        c.rect(MID - 11, 111, 4, 2, DRIFT[3]);
    });
    for x in [MID + 4, MID + 11] {
        part(c, |c| c.stamp(x, 118, &["4444", "3332", ".22."], false, inks(&CREAM, &CREAM)));
    }
    // Two lanterns inside.
    for x in [MID - 31, MID + 29] {
        c.rect(x, 90, 1, 6, TIMBER[0]);
    }
    // A floor of boards, one step above the terrace.
    part(c, |c| {
        boards(c, (ends.0 - 4, ends.1 + 4), (FOOT - 8, FOOT), &FUR, true, 881);
        c.rect(ends.0 - 4, FOOT - 8, 101, 1, FUR[4]);
        for y in FOOT - 3..=FOOT {
            for x in ends.0 - 4..=ends.1 + 4 {
                c.blend(x, y, DARK, 90);
            }
        }
    });
    for x in [ends.0, MID - 25, MID + 22, ends.1 - 3] {
        part(c, |c| beam(c, (x, 90), (4, FOOT - 97)));
    }
    // Short curtains, with the cup that everybody knows.
    for (n, x) in (ends.0 + 5..ends.1 - 10).step_by(14).enumerate() {
        let long = 15 + (n as i32 * 5) % 3;
        part(c, |c| {
            for (dx, dy) in (0..long).flat_map(|dy| (0..12).map(move |dx| (dx, dy))) {
                let fold = [0.5, 0.2, 0.0, -0.3, 0.2, 0.4, 0.0, -0.3, 0.1, 0.2, -0.2, -0.7][dx as usize];
                c.set(x + dx, 92 + dy, pick(&SEA, 2.4 + fold - dy as f32 * 0.03 - (dy == long - 1) as i32 as f32));
            }
        });
        if n == 1 || n == 4 {
            c.stamp(x + 2, 99, &["..4..4..", "...4..4.", "........", "444444..", "44444444", "444444..", ".4444..."], false, |_, _, _| Some(CREAM[4]));
        }
    }
    shade_below(c, (ends.0, ends.1), 90, 4);
    // The roof: a small one on a big one.
    part(c, |c| plaster(c, (MID - 24, MID + 24), (52, 66), &PLASTER));
    lit(c, (MID - 20, MID + 20), (56, 62), |x, _| (x - MID).rem_euclid(8) > 1);
    part(c, |c| tiles(c, (62, 94), &RED, 882, |t| {
        let half = 26.0 + t * 20.0 + t.powf(3.0) * 11.0;
        (MID as f32 - half, MID as f32 + half)
    }));
    moss(c, &[(14, 84, 22, 10), (94, 78, 16, 9), (50, 64, 14, 6)]);
    part(c, |c| tiles(c, (32, 54), &RED, 883, |t| {
        let half = 15.0 + t * 12.0 + t.powf(3.0) * 7.0;
        (MID as f32 - half, MID as f32 + half)
    }));
    part(c, |c| board(c, (MID - 17, 29), (35, 4), &WINE));
    for (x, turned) in [(MID - 22, false), (MID + 15, true)] {
        part(c, |c| c.stamp(x, 24, &["33.....", "333....", ".3333..", "..33332", "...2222"], turned, inks(&WINE, &WINE)));
    }
    // Corners that are lifted to the sky.
    crooked(c, FOOT, |_| 0.0, |x| -(((x - 70.0) / 57.0).abs().powf(3.2)) * 8.0);
    // The rows of the pillars stay straight.
    for x in [ends.0 - 7, ends.1 + 7] {
        c.rect(x, 86, 1, 5, TIMBER[1]);
        paper(c, (x, 90), 5.0, if x < MID { 0 } else { 1 });
    }
    for x in [MID - 31, MID + 31] {
        paper(c, (x, 100), 4.0, 2);
    }
    (MID, 54)
}
