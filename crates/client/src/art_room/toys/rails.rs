//! The railway: one line that runs around the whole room, half of it on the
//! floor and half of it over a bridge, and the train on it.

use super::kit::*;
use crate::art_props::{Tones, pick};
use crate::canvas::Canvas;
use std::cell::RefCell;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Where the line goes: a place on the floor, and how high above it.
const LINE: [(f32, f32, f32); 20] = [
    (300.0, 119.0, 44.0),
    (250.0, 119.0, 44.0),
    (192.0, 119.0, 44.0),
    (130.0, 119.0, 44.0),
    (80.0, 119.0, 44.0),
    (52.0, 122.0, 42.0),
    (39.0, 133.0, 32.0),
    (37.0, 150.0, 10.0),
    (38.0, 170.0, 0.0),
    (43.0, 186.0, 0.0),
    (64.0, 201.0, 0.0),
    (120.0, 207.0, 0.0),
    (192.0, 208.0, 0.0),
    (264.0, 207.0, 0.0),
    (316.0, 202.0, 0.0),
    (340.0, 189.0, 1.0),
    (348.0, 172.0, 9.0),
    (347.0, 153.0, 24.0),
    (343.0, 133.0, 39.0),
    (328.0, 121.0, 44.0),
];

/// How much of a length away from us one sees.
const DEEP: f32 = 0.7;
/// Half the way between the rails.
const GAUGE: f32 = 3.4;

/// A place of the line: x and y on the floor, height, and the direction there.
#[derive(Clone, Copy)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub up: f32,
    dir: P,
}

impl Spot {
    /// Where one sees a point beside the line, `v` to its right.
    fn beside(&self, v: f32) -> P {
        (self.x - self.dir.1 * v, self.y - self.up + self.dir.0 * v * DEEP)
    }
}

/// The line in steps of one pixel of its length.
fn line() -> &'static [Spot] {
    static ALL: OnceLock<Vec<Spot>> = OnceLock::new();
    ALL.get_or_init(|| {
        let n = LINE.len();
        let knot = |k: usize| [LINE[k % n].0, LINE[k % n].1, LINE[k % n].2];
        let mut fine: Vec<[f32; 3]> = Vec::new();
        for k in 0..n {
            let (a, b, c, d) = (knot(k + n - 1), knot(k), knot(k + 1), knot(k + 2));
            for s in 0..64 {
                let t = s as f32 / 64.0;
                fine.push(std::array::from_fn(|i| {
                    0.5 * (2.0 * b[i] + (c[i] - a[i]) * t + (2.0 * a[i] - 5.0 * b[i] + 4.0 * c[i] - d[i]) * t * t
                        + (3.0 * b[i] - a[i] - 3.0 * c[i] + d[i]) * t * t * t)
                }));
            }
        }
        let mut all: Vec<Spot> = Vec::new();
        let mut left = 0.0;
        for (k, p) in fine.iter().enumerate() {
            let q = fine[(k + 1) % fine.len()];
            let (dx, dy) = (q[0] - p[0], (q[1] - p[1]) / DEEP);
            let long = dx.hypot(dy).max(0.001);
            left += long;
            if left >= 1.0 {
                left -= 1.0;
                all.push(Spot { x: p[0], y: p[1], up: p[2].clamp(0.0, 44.0), dir: (dx / long, dy / long) });
            }
        }
        all
    })
}

pub fn spot(along: f32) -> Spot {
    let all = line();
    all[(along.max(0.0) as usize) % all.len()]
}

/// Sleepers of whatever was there, and two rails of brass.
pub fn draw(c: &mut Canvas) {
    let all = line();
    let woods: [&Tones; 7] = [&OAK, &COCOA, &OAK, &COCOA, &OAK, &RULER, &COCOA];
    // The shadow of the line on the floor.
    for s in all.iter().filter(|s| s.up < 3.0) {
        for v in -6..=6 {
            let (x, y) = s.beside(v as f32);
            let at = (x as i32 + 1, y as i32 + 2);
            if (at.0 + at.1) % 2 == 0 {
                c.blend(at.0, at.1, DARK, 46);
            }
        }
    }
    // Where it climbs it lies on a plank.
    for s in all.iter().filter(|s| s.up > 0.5 && s.dir.0.abs() < 0.9) {
        for v in -11i32..=11 {
            let (x, y) = s.beside(v as f32 * 0.5);
            let edge = v.abs() > 9;
            c.set(x as i32, y as i32, if edge { TIMBER[if v < 0 { 3 } else { 0 }] } else { TIMBER[1] });
        }
    }
    for (n, k) in (0..all.len()).step_by(9).enumerate() {
        // Here and there a pencil had to do.
        let tones = if n % 17 == 9 { &RED } else { woods[n % 7] };
        let (a, b) = (all[k].beside(-5.0), all[k].beside(5.0));
        let (left, top) = (a.0.min(b.0) as i32 - 4, a.1.min(b.1) as i32 - 4);
        let near = |p: P| (p.0 - left as f32, p.1 - top as f32);
        c.draw(&made(20, 20, |c| rod(c, near(a), near(b), 1.3, tones)), left, top, false);
    }
    for (side, v) in [(0, -GAUGE), (1, GAUGE)] {
        for s in all {
            let (x, y) = s.beside(v);
            let (x, y) = (x.round() as i32, y.round() as i32);
            c.set(x, y + 1, BRASS[0]);
            let shines = (s.x * 0.06 + s.y * 0.03 + side as f32 * 0.4).sin() > 0.55;
            c.set(x, y, pick(&BRASS, if shines { 4.0 } else { 2.9 }));
        }
    }
}

/// What a wagon is made of at a place: `u` along it, `v` to its right, `z` up.
type Body = fn(f32, f32, f32) -> Option<(Tones, f32)>;

fn wheels(u: f32, v: f32, z: f32, at: &[f32]) -> Option<(Tones, f32)> {
    at.iter().any(|a| (u - a).powi(2) + (z - 2.0).powi(2) < 5.0).then_some(())?;
    (v.abs() > 2.8 && v.abs() < 4.4).then_some((BRASS, -0.6))
}

/// A tin that once held tomatoes, a thimble and a matchbox.
fn engine(u: f32, v: f32, z: f32) -> Option<(Tones, f32)> {
    if let Some(w) = wheels(u, v, z, &[-5.5, 0.0, 5.0]) {
        return Some(w);
    }
    if (3.0..4.4).contains(&z) && u.abs() < 9.0 && v.abs() < 3.6 {
        return Some((STEEL, -1.2));
    }
    // The boiler, with two bands.
    if (-2.0..8.6).contains(&u) && v * v + (z - 7.6).powi(2) < 13.5 {
        let band = (u - 2.0).abs() < 0.8 || u > 7.4;
        return Some((if band { BRASS } else { RED }, 0.0));
    }
    let chimney = (u - 5.0).hypot(v);
    if z > 9.0 && (z < 14.0 && chimney < 1.5 || (14.0..15.6).contains(&z) && chimney < 2.5) {
        return Some((if z > 14.0 { BRASS } else { STEEL }, 0.0));
    }
    // The cab.
    if (-8.6..-2.0).contains(&u) && v.abs() < 4.0 && (4.0..12.6).contains(&z) {
        let window = (8.0..11.4).contains(&z) && (u + 5.4).abs() < 1.9 && v.abs() > 3.0;
        return Some(if window { (YELLOW, 2.0) } else { (TEAL, 0.0) });
    }
    ((-9.4..-1.2).contains(&u) && v.abs() < 5.0 && (12.6..14.0).contains(&z)).then_some((RED, 0.3))
}

/// An open tin of sardines with a biscuit in it.
fn tender(u: f32, v: f32, z: f32) -> Option<(Tones, f32)> {
    if let Some(w) = wheels(u, v, z, &[-4.0, 4.0]) {
        return Some(w);
    }
    let rim = u.abs() > 6.2 || v.abs() > 3.4;
    if u.abs() < 7.4 && v.abs() < 4.6 && (3.0..if rim { 7.6 } else { 5.0 }).contains(&z) {
        return Some((SKY, 0.0));
    }
    let round = (u * 0.8).hypot(v);
    (round < 3.6 && (5.0..9.0).contains(&z)).then_some((COCOA, 1.0))
}

/// A matchbox full of marbles.
fn truck(u: f32, v: f32, z: f32) -> Option<(Tones, f32)> {
    if let Some(w) = wheels(u, v, z, &[-4.0, 4.0]) {
        return Some(w);
    }
    if u.abs() < 7.0 && v.abs() < 4.2 && (3.0..7.6).contains(&z) {
        return Some((YELLOW, 0.0));
    }
    for (at, tones) in [(-4.0, RED), (0.2, TEAL), (4.2, PLUM)] {
        if (u - at).powi(2) + v * v + (z - 8.4).powi(2) < 6.4 {
            return Some((tones, 0.8));
        }
    }
    None
}

/// A cup without a handle, with a lantern, always the last.
fn last(u: f32, v: f32, z: f32) -> Option<(Tones, f32)> {
    if let Some(w) = wheels(u, v, z, &[-3.0, 3.0]) {
        return Some(w);
    }
    let far = u.hypot(v);
    if (u + 2.0).hypot(v) < 1.4 && z > 5.0 && z < 14.5 {
        return Some(if z > 11.4 { (RED, 2.0) } else { (BRASS, 0.0) });
    }
    let wide = 3.4 + (z - 3.0) * 0.32;
    (far < wide && (3.0..10.0).contains(&z) && (far > wide - 1.3 || z < 7.0)).then_some(if (6.0..7.6).contains(&z) { (SKY, 0.4) } else { (CREAM, 0.0) })
}

/// The row of its picture where a wagon touches the rails.
const MIDDLE: i32 = 20;

/// In how many directions a wagon is painted.
const WAYS: usize = 48;

thread_local! {
    /// Every wagon in every direction that was seen so far.
    static SEEN: RefCell<[[Option<Canvas>; WAYS]; 4]> = const { RefCell::new([const { [const { None }; WAYS] }; 4]) };
}

/// A wagon of the train in the nearest direction that is painted.
fn turned(n: usize, at: Spot, gate: Option<f32>) -> Canvas {
    let way = (at.dir.1.atan2(at.dir.0) / TAU * WAYS as f32).round() as i32;
    let (sin, cos) = (way as f32 / WAYS as f32 * TAU).sin_cos();
    let at = Spot { dir: (cos, sin), ..at };
    if gate.is_some() {
        return wagon(TRAIN[n], at, gate);
    }
    SEEN.with_borrow_mut(|seen| {
        let place = &mut seen[n][way.rem_euclid(WAYS as i32) as usize];
        place.get_or_insert_with(|| wagon(TRAIN[n], at, None)).clone()
    })
}

const TRAIN: [Body; 4] = [engine, tender, truck, last];

/// Looks at a wagon from the front and a little above, whichever way it goes.
/// Nothing of it is seen that is still behind `gate`, a row of the floor.
fn wagon(body: Body, at: Spot, gate: Option<f32>) -> Canvas {
    const R: i32 = 15;
    let mut c = Canvas::new(R * 2, R * 2 + 6);
    let (cos, sin) = at.dir;
    let seen = |x: f32, y: f32, z: f32| {
        let (gx, gy) = (x, y / DEEP);
        body(gx * cos + gy * sin, -gx * sin + gy * cos, z)
    };
    for (px, py) in cells(1, 1, c.w - 2, c.h - 2) {
        let (x, y) = ((px - R) as f32 + 0.5, (py - MIDDLE) as f32 + 0.5);
        let mut z = 17.0;
        while z > 0.0 {
            let (gx, gy) = (x, y + z);
            if gate.is_none_or(|g| at.y + gy > g)
                && let Some((tones, lift)) = seen(gx, gy, z)
            {
                let top = seen(gx, gy, z + 1.2).is_none();
                let left = seen(gx - 1.2, gy, z).is_none();
                let right = seen(gx + 1.2, gy, z).is_none();
                let level = 1.9 + lift + top as i32 as f32 * 1.1 + left as i32 as f32 * 0.5 - right as i32 as f32 * 0.7;
                if lift >= 2.0 {
                    c.glow(px, py, pick(&tones, level));
                } else {
                    c.set(px, py, pick(&tones, level));
                }
                break;
            }
            z -= 0.5;
        }
    }
    c.outline();
    c
}

/// A picture that is seen somewhere above the place where it belongs: below it
/// there is nothing.
pub fn standing(art: &Canvas, left: i32, top: i32, foot: i32) -> (Canvas, i32, i32) {
    let mut c = Canvas::new(art.w, (foot - top).max(1));
    c.draw(art, 0, 0, false);
    (c, left, foot)
}

/// How many pixels the train goes in a second, and where it is hidden.
const SPEED: f32 = 26.0;
/// The front of the biscuit tin, as a row of the floor.
pub const TIN: f32 = 168.0;

fn head(ms: u32) -> f32 {
    let long = line().len() as f32;
    (ms as f32 / 1000.0 * SPEED) % long + long
}

/// How near the train is to the way to the door, from 0.0 to 1.0.
pub fn near_door(ms: u32) -> f32 {
    let on = |along: f32| {
        let at = spot(along);
        at.y > 200.0 && (128.0..214.0).contains(&at.x)
    };
    (0..8).filter(|n| on(head(ms) + 14.0 - *n as f32 * 12.0)).count().min(4) as f32 / 4.0
}

/// Whether it has just gone by the music box.
pub fn near_box(ms: u32) -> bool {
    (0..12).map(|n| spot(head(ms) - n as f32 * 20.0)).any(|at| at.y > 195.0 && (60.0..90.0).contains(&at.x))
}

/// The whole train at a moment, with its steam.
pub fn train(ms: u32) -> Vec<(Canvas, i32, i32)> {
    let head = head(ms);
    let mut all = Vec::new();
    for n in 0..TRAIN.len() {
        let at = spot(head - n as f32 * 18.5);
        let tunnel = at.x < 60.0 && at.y > 140.0 && at.y < 186.0;
        if tunnel && at.y < TIN - 8.0 {
            continue;
        }
        let art = turned(n, at, tunnel.then_some(TIN));
        let top = (at.y - at.up) as i32 - MIDDLE;
        let low = (0..art.h).rev().find(|y| (0..art.w).any(|x| art.solid(x, *y))).unwrap_or(0);
        all.push(standing(&art, at.x as i32 - art.w / 2, top, (at.y as i32 + 3).max(top + low + 1)));
    }
    all
}

/// Puffs over the chimney, where the train has just been.
pub fn steam(ms: u32) -> Vec<(Canvas, i32, i32)> {
    let long = line().len() as f32;
    let mut all = Vec::new();
    for n in 0..4u32 {
        let age = ((ms + n * 300) % 1200) as f32 / 1200.0;
        let at = spot((ms as f32 - age * 1200.0) / 1000.0 * SPEED % long + long + 5.0);
        if at.x < 62.0 && at.y > 138.0 && at.y < 182.0 {
            continue;
        }
        let r = 1.2 + age * 2.6;
        let mut c = Canvas::new(10, 10);
        disc(&mut c, (5.0, 5.0), (r, r), |dx, dy, _, _| if dx + dy < 0.0 { 0xFFF6EA } else { 0xD9CBE6 });
        if age > 0.6 {
            for (x, y) in cells(0, 0, 10, 10) {
                if (x + y) % 2 == 0 {
                    c.px[(y * 10 + x) as usize] = 0;
                }
            }
        }
        let y = at.y - at.up - 20.0 - age * 11.0;
        all.push(standing(&c, at.x as i32 - 5 + (age * 4.0) as i32, y as i32, at.y as i32 + 4));
    }
    all
}
