//! What belongs to the lake of the harbour: the house of the boats, the small
//! lighthouse on its cape, and lanterns that float around the heart of it.

use super::Glow;
use super::garden::{CREAM, GOLD, Pen, ball, board, paint, part};
use super::harbour::{DRIFT, HONEY, PAPERS, RED, SEA, STONES, TIMBER, beam, boards, crooked, entrance, paper, round_window, shade_below};
use crate::art_keeper::{self, POSES};
use crate::art_props::{PLUM, Sprite, Tones, pick, roundness, sprite, tube};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::{Prop, hash};
use std::f32::consts::PI;

/// Colours of the lanterns on the water: honey, rose, coral.
const AFLOAT: [usize; 3] = [0, 2, 1];

pub fn is_of_the_lake(kind: Prop) -> bool {
    matches!(kind, Prop::Boathouse | Prop::Boatkeeper | Prop::Lighthouse | Prop::WaterLight)
}

pub fn looks(kind: Prop) -> usize {
    match kind {
        Prop::Boatkeeper => POSES.len(),
        Prop::WaterLight => AFLOAT.len(),
        _ => 1,
    }
}

pub fn draw(kind: Prop, look: usize) -> Sprite {
    match kind {
        Prop::Boathouse => boathouse(),
        Prop::Lighthouse => lighthouse(),
        Prop::Boatkeeper => {
            let art = art_keeper::draw(POSES[look % POSES.len()]);
            Sprite { art, foot: (art_keeper::W / 2, art_keeper::FOOT), sway: 0.0, shadow: 13, hover: (0, 0.0), roots: Vec::new() }
        }
        _ => water_light(look),
    }
}

pub fn lights(kind: Prop, look: usize) -> Vec<Glow> {
    let light = |x: i32, up: i32, radius: i32, color: [i32; 3]| Glow { at: (x, up), radius, color };
    match kind {
        Prop::Boathouse => vec![light(-27, 26, 62, [250, 164, 84]), light(4, 14, 44, [210, 130, 70])],
        Prop::Lighthouse => vec![light(0, 82, 150, [256, 196, 116]), light(0, 12, 42, [240, 160, 84])],
        Prop::WaterLight => vec![light(0, 6, 46, [[240, 170, 90], [230, 130, 150], [246, 140, 90]][look % 3])],
        _ => vec![],
    }
}

/// The light in the lantern room swells and sinks, slow as breath.
pub fn draw_moving(pen: &mut Pen, kind: Prop) {
    if kind != Prop::Lighthouse {
        return;
    }
    let t = (pen.it.clock as f32 / 5200.0).fract();
    let strong = ((t * 2.0 * PI).sin() * 0.5 + 0.5).powi(2);
    for (dx, dy) in (-3..=3).flat_map(|dy| (-16..=16).map(move |dx: i32| (dx, dy))) {
        let far = (dx.abs() as f32 / 16.0).hypot(dy as f32 / 2.6);
        if far < 1.0 {
            pen.blend(dx, 82 + dy, 0xFFF6CE, ((1.0 - far) * 190.0 * strong) as i32);
        }
    }
}

/// Open to the water, under a striped roof with an oar on it. Inside hang ropes
/// and a ring, and more oars stand in a corner.
fn boathouse() -> Sprite {
    let mut c = Canvas::new(92, 86);
    let (mid, foot) = (46, 80);
    let (left, right) = (mid - 29, mid + 29);
    // The back of it, in shade, and lit by its lantern from the left.
    paint(&mut c, |x, y| {
        ((left + 2..right - 1).contains(&x) && (40..foot - 5).contains(&y)).then(|| {
            let plank = (x - left) / 7;
            let seam = (x - left) % 7 == 0;
            let light = 2.5 - (x - left) as f32 / 30.0 - (y - 40) as f32 / 60.0 + (hash(plank, 1, 861) % 4) as f32 * 0.14;
            pick(&[PLUM[0], TIMBER[0], TIMBER[1], TIMBER[2], TIMBER[3]], if seam { light - 1.1 } else { light + (bayer(x, y) - 8) as f32 / 40.0 })
        })
    });
    // Oars in the corner.
    for (x, lean, tones) in [(right - 10, 1.6, &SEA), (right - 16, 0.6, &RED)] {
        part(&mut c, |c| tube(c, &HONEY, 40, |t| (x as f32 + lean * t, foot as f32 - 7.0 - t * 31.0, 0.8)));
        part(&mut c, |c| ball(c, (x as f32 + lean, 44.0), (2.2, 5.4), tones, 0.3));
    }
    // A ring to throw, red and white.
    part(&mut c, |c| {
        for (dx, dy) in (-7..=7).flat_map(|dy| (-7..=7).map(move |dx| (dx, dy))) {
            let far = (dx as f32).hypot(dy as f32);
            if (3.1..=6.9).contains(&far) {
                let red = (dx > 0) == (dy > 0) && dx != 0 && dy != 0;
                let level = 3.4 - (dx + dy) as f32 * 0.16 - ((far - 5.0).abs() - 1.0).max(0.0);
                c.set(mid - 3 + dx, 55 + dy, pick(if red { &RED } else { &CREAM }, level));
            }
        }
    });
    // A coil of rope on its nail.
    part(&mut c, |c| {
        for (dx, dy) in (-6..=6).flat_map(|dy| (-4..=4).map(move |dx| (dx, dy))) {
            let far = (dx as f32 / 4.0).hypot(dy as f32 / 6.0);
            if (0.45..=1.0).contains(&far) {
                c.set(mid - 18 + dx, 57 + dy, pick(&HONEY, if (dx + dy * 2).rem_euclid(4) == 0 { 1.0 } else { 2.9 - dx as f32 * 0.2 }));
            }
        }
    });
    // A low counter of driftwood, with a cushion for whoever waits.
    part(&mut c, |c| boards(c, (left + 4, left + 27), (foot - 12, foot - 3), &DRIFT, false, 862));
    part(&mut c, |c| board(c, (left + 2, foot - 15), (28, 4), &TIMBER));
    // The posts in front and the beam on them.
    for x in [left, right - 4] {
        part(&mut c, |c| beam(c, (x, 38), (5, foot - 38)));
        part(&mut c, |c| board(c, (x - 1, foot - 3), (7, 4), &STONES));
    }
    part(&mut c, |c| beam(c, (left - 2, 39), (right - left + 5, 4)));
    shade_below(&mut c, (left - 2, right + 2), 42, 9);
    // The roof: cloth in broad stripes, drawn up to a ridge, with a hem of
    // small waves.
    part(&mut c, |c| {
        let (top, low) = (13, 41);
        for y in top..=low + 4 {
            let t = ((y - top) as f32 / (low - top) as f32).min(1.0);
            let half = 25.0 + t.powf(1.5) * 10.5;
            for x in (mid as f32 - half).round() as i32..=(mid as f32 + half).round() as i32 {
                let u = (x - mid) as f32 / half;
                // Nine stripes, each with a wave at its end.
                let stripe = ((u + 1.0) * 4.5 * 0.999).floor();
                let across = ((u + 1.0) * 4.5).fract();
                if y as f32 > low as f32 + 3.6 - (across - 0.5).abs() * (across - 0.5).abs() * 15.0 {
                    continue;
                }
                let sag = (across - 0.5).abs() * 1.3;
                let level = 3.5 - u * 0.9 - t * 0.5 - sag + if y < top + 2 { 0.8 } else { 0.0 }
                    - if y == low { 1.5 } else { 0.0 } + (bayer(x, y) - 8) as f32 / 34.0;
                c.set(x, y, pick(if stripe as i32 % 2 == 0 { &RED } else { &CREAM }, level));
            }
        }
    });
    part(&mut c, |c| beam(c, (mid - 26, 11), (53, 3)));
    // The oar on it says from far away what there is to have.
    part(&mut c, |c| tube(c, &HONEY, 90, |t| (mid as f32 - 21.0 + t * 38.0, 33.0 - t * 17.0, 1.2)));
    part(&mut c, |c| {
        tube(c, &SEA, 40, |t| (mid as f32 + 12.0 + t * 13.0, 18.3 - t * 5.8, 1.2 + (t * PI).sin() * 2.6));
    });
    c.line((mid + 15, 17), (mid + 23, 13), SEA[4]);
    part(&mut c, |c| ball(c, (mid as f32 - 21.5, 33.3), (2.2, 1.9), &HONEY, -0.4));
    crooked(&mut c, foot, |_| 0.0, |x| ((x - 46.0) / 40.0).powi(2) * -1.6 + 1.0);
    // Its lantern hangs at the corner.
    c.rect(left - 2, 44, 1, 3, TIMBER[0]);
    paper(&mut c, (left - 2, 46), 4.4, 0);
    let mut it = sprite(c, (mid, foot), 0.0, 0);
    it.roots.clear();
    it
}

/// Small, a little crooked, with a house light for a door and a great warm one
/// on top.
fn lighthouse() -> Sprite {
    let mut c = Canvas::new(64, 112);
    let (cx, foot) = (32, 106);
    let half = |y: i32| 7.4 + (y - 38) as f32 / 62.0 * 6.2;
    // White plaster with two bands of old red.
    part(&mut c, |c| {
        for y in 36..=foot - 4 {
            let half = half(y);
            for x in (cx as f32 - half).round() as i32..=(cx as f32 + half).round() as i32 {
                let u = (x - cx) as f32 / half;
                let bow = y as f32 + (1.0 - u * u) * 2.4;
                let red = (50.0..62.0).contains(&bow) || (75.0..87.0).contains(&bow);
                let worn = hash(x / 2, y / 2, 871) % 13 == 0;
                let level = 3.9 - (u + 0.4).abs() * 2.1 + (bayer(x, y) - 8) as f32 / 30.0 - worn as i32 as f32 * 0.7;
                c.set(x, y, pick(if red { &RED } else { &CREAM }, level));
            }
        }
    });
    round_window(&mut c, (cx + 1, 68), 3.0, &TIMBER);
    // It stands on rocks.
    for (x, y, rx, ry) in [(cx - 13, foot - 3, 8.0, 5.5), (cx + 14, foot - 3, 8.5, 6.0), (cx - 1, foot, 9.0, 3.0)] {
        part(&mut c, |c| ball(c, (x as f32, y as f32), (rx, ry), &STONES, -0.1));
    }
    entrance(&mut c, cx - 1, foot - 2, (5, 20), &SEA);
    // The gallery, and the room of the light.
    part(&mut c, |c| board(c, (cx - 12, 35), (25, 4), &TIMBER));
    for x in (cx - 11..=cx + 11).step_by(5) {
        c.rect(x, 29, 1, 6, TIMBER[2]);
    }
    c.rect(cx - 12, 28, 25, 1, TIMBER[3]);
    part(&mut c, |c| {
        for (x, y) in (18..35).flat_map(|y| (cx - 6..=cx + 6).map(move |x| (x, y))) {
            let (dx, dy) = ((x - cx) as f32 / 6.5, (y as f32 - 26.0) / 8.0);
            c.glow(x, y, pick(&PAPERS[0], roundness(dx * 0.8, dy * 0.8) + 1.5));
        }
    });
    for x in [cx - 6, cx - 2, cx + 2, cx + 6] {
        c.rect(x, 18, 1, 17, TIMBER[1]);
    }
    part(&mut c, |c| {
        for y in 6..=18 {
            let t = (y - 6) as f32 / 12.0;
            let half = 0.6 + t.powf(0.8) * 9.4;
            for x in (cx as f32 - half).round() as i32..=(cx as f32 + half).round() as i32 {
                let u = (x - cx) as f32 / half.max(1.0);
                c.set(x, y, pick(&RED, 3.6 - (u + 0.4).abs() * 1.6 - if y == 18 { 1.3 } else { 0.0 } - (y % 4 == 1) as i32 as f32 * 0.6));
            }
        }
    });
    part(&mut c, |c| ball(c, (cx as f32, 4.5), (2.2, 2.2), &GOLD, 0.6));
    crooked(&mut c, foot, |up| ((up - 10.0).max(0.0) / 96.0 * PI).sin() * 1.7, |_| 0.0);
    let mut it = sprite(c, (cx, foot), 0.0, 17);
    it.roots.retain(|r| r.1 >= foot - 1);
    it
}

/// A lantern of paper on a small float of wood, between two leaves.
fn water_light(look: usize) -> Sprite {
    let tones: &Tones = &PAPERS[AFLOAT[look % AFLOAT.len()]];
    let mut c = Canvas::new(32, 26);
    let (cx, water) = (16, 21);
    for (dx, dy) in [(-7, -1), (7, 0)] {
        part(&mut c, |c| ball(c, ((cx + dx) as f32, (water - 1 + dy) as f32), (5.4, 2.3), &SEA, 0.5));
    }
    part(&mut c, |c| ball(c, (cx as f32, 19.6), (7.4, 2.5), &TIMBER, 0.8));
    part(&mut c, |c| {
        for (x, y) in (5..19).flat_map(|y| (cx - 6..=cx + 6).map(move |x| (x, y))) {
            let (dx, dy) = ((x - cx) as f32 / 5.4, (y as f32 - 12.0) / 6.6);
            if dx.powi(4) + dy.powi(4) <= 1.0 {
                let fold = (x + 2 - cx) % 4 == 0;
                c.glow(x, y, pick(tones, 3.9 - (dx + 0.2).abs() * 1.5 - dy.abs() * 0.9 - fold as i32 as f32 * 0.5));
            }
        }
        c.rect(cx - 4, 5, 9, 1, TIMBER[3]);
        c.rect(cx - 5, 18, 11, 1, TIMBER[2]);
    });
    let mut it = sprite(c, (cx, water), 0.0, 0);
    it.roots.clear();
    it.hover = (water + 4, 1.0);
    it
}
