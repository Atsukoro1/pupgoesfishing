//! The rowing boats of the harbour, from eight sides. A boat has two halves: one
//! behind the pups with its floor, and the near side in front of them.

use crate::art_decor::{HONEY, RED, TIMBER, paper};
use crate::art_props::{FUR, Tones, pick};
use crate::art_pup;
use crate::canvas::Canvas;
use pup_shared::boat::AHEAD;

pub const W: i32 = 84;
pub const H: i32 = 72;
/// The middle of the boat on the water.
pub const MIDDLE: (i32, i32) = (42, 47);
/// So many pictures make one stroke of the oars.
pub const STROKE: u8 = 8;
/// The oars trail beside the boat.
pub const RESTS: u8 = STROKE;

/// Half the length and half the width, in pixels.
const LONG: f32 = 22.5;
const WIDE: f32 = 9.5;
/// How flat the world is seen.
const FLAT: f32 = 0.56;
const FLOOR: f32 = 2.0;
/// Where the oars are fastened, from the middle towards the bow.
const LOCKS: f32 = -2.0;

/// Half the width, from -1.0 at the stern to 1.0 at the bow.
fn half(u: f32) -> f32 {
    let (power, blunt) = if u > 0.0 { (2.1, 0.0) } else { (3.6, 2.2) };
    (WIDE - blunt) * (1.0 - u.abs().powf(power)).max(0.0).powf(0.72) + blunt * (1.0 - u.abs().powf(9.0))
}

/// How high the edge is above the water.
fn rim(u: f32) -> f32 {
    6.4 + u.abs().powf(2.6) * if u > 0.0 { 5.4 } else { 2.6 }
}

/// How a boat that points somewhere is seen: always to the right, and turned
/// round for the left.
struct Seen {
    ahead: (f32, f32),
}

impl Seen {
    /// The point so far along the boat, to its right and above the water, and how
    /// near it is.
    fn at(&self, along: f32, right: f32, up: f32) -> (f32, f32, f32) {
        let (cos, sin) = self.ahead;
        let (x, y) = (along * cos - right * sin, (along * sin + right * cos) * FLAT);
        (x + MIDDLE.0 as f32, y + MIDDLE.1 as f32 - up, y)
    }

    /// The side away from the viewer, or the right one on the screen.
    fn aside(&self) -> f32 {
        if self.ahead.1 > 0.1 { -1.0 } else if self.ahead.1 < -0.1 { 1.0 } else { -1.0 }
    }
}

/// A sheet where what is nearer hides what is further away.
struct Sheet {
    c: Canvas,
    near: Vec<f32>,
}

impl Sheet {
    fn new() -> Self {
        Sheet { c: Canvas::new(W, H), near: vec![f32::MIN; (W * H) as usize] }
    }

    fn dot(&mut self, (x, y, near): (f32, f32, f32), color: u32) {
        let (x, y) = (x.round() as i32, y.round() as i32);
        if (0..W).contains(&x) && (0..H).contains(&y) && near >= self.near[(y * W + x) as usize] {
            self.near[(y * W + x) as usize] = near;
            self.c.set(x, y, color);
        }
    }

    fn outlined(mut self) -> Canvas {
        self.c.outline();
        self.c
    }
}

/// The two halves of a boat with this heading, at a moment of its stroke.
pub fn halves(heading: u8, stroke: u8) -> [Canvas; 2] {
    let left = matches!(heading % 8, 3..=5);
    let (x, y) = AHEAD[heading as usize % 8];
    let seen = Seen { ahead: (x.abs(), y) };
    let both = [back(&seen, stroke), front(&seen, stroke)];
    if left { both.map(|c| mirrored(&c)) } else { both }
}

fn mirrored(c: &Canvas) -> Canvas {
    let mut other = Canvas::new(c.w, c.h);
    // The middle stays where it is.
    other.draw(c, 2 * MIDDLE.0 - c.w + 1, 0, true);
    other
}

/// Where the lantern hangs, from the middle of the boat: to the right, and up.
pub fn lantern(heading: u8) -> (i32, i32) {
    let (x, y) = AHEAD[heading as usize % 8];
    let seen = Seen { ahead: (x.abs(), y) };
    let (lx, ly) = hook(&seen, 1.0);
    let dx = lx as i32 - MIDDLE.0;
    (if matches!(heading % 8, 3..=5) { -dx } else { dx }, MIDDLE.1 - ly as i32 - 6)
}

/// The bent pole at the bow; the lantern hangs at its end.
fn hook(seen: &Seen, t: f32) -> (f32, f32) {
    let u = 0.8;
    let (x, y, _) = seen.at(u * LONG, seen.aside() * half(u) * 0.9, rim(u) - 2.0);
    // From the front it hangs beside the pups and not before them.
    let bow = t.powf(3.0) * if seen.ahead.1 > 0.9 { 10.5 } else { 6.5 };
    (x + bow, y - 20.0 * (t * 1.25).min(1.0) + (t - 0.8).max(0.0) * 9.0)
}

fn hang_lantern(c: &mut Canvas, seen: &Seen) {
    let mut pole = Canvas::new(W, H);
    crate::art_props::tube(&mut pole, &TIMBER, 60, |t| {
        let (x, y) = hook(seen, t);
        (x, y, 1.0)
    });
    pole.outline();
    c.draw(&pole, 0, 0, false);
    let (x, y) = hook(seen, 1.0);
    paper(c, (x as i32, y as i32), 3.6, 0);
}

/// Goes along the side wall of one half of the boat. `show` gets the place from
/// stern to bow, how high it is, and how much it is turned to the light.
fn walls(seen: &Seen, near: bool, mut show: impl FnMut(f32, f32, f32, (f32, f32, f32))) {
    let (cos, sin) = seen.ahead;
    for n in 0..=560 {
        let u = n as f32 / 280.0 - 1.0;
        let slope = (half((u + 0.01).min(1.0)) - half((u - 0.01).max(-1.0))) / (0.02 * LONG);
        for side in [-1.0f32, 1.0] {
            // Away from the boat, one pixel long.
            let (ax, ay) = (-slope, side);
            let long = ax.hypot(ay);
            let (nx, ny) = ((ax * cos - ay * sin) / long, (ax * sin + ay * cos) / long);
            if (ny > 0.0) != near {
                continue;
            }
            let high = (rim(u) * 3.0) as i32;
            for k in 0..=high {
                let up = k as f32 / 3.0;
                // The side leans out.
                let wide = half(u) * (0.8 + 0.2 * up / rim(u));
                show(u, up, nx, seen.at(u * LONG * (0.93 + 0.07 * up / rim(u)), side * wide, up));
            }
        }
    }
}

fn back(seen: &Seen, stroke: u8) -> Canvas {
    let mut c = Canvas::new(W, H);
    if seen.ahead.1.abs() < 0.9 {
        oar(&mut c, seen, stroke, -1.0);
    }
    let mut hull = Sheet::new();
    for n in 0..=400 {
        let u = n as f32 / 200.0 - 1.0;
        let wide = half(u) * 0.84;
        for k in 0..=80 {
            let v = (k as f32 / 40.0 - 1.0) * wide;
            let seam = (v + 20.0).rem_euclid(3.4) < 0.9;
            hull.dot(seen.at(u * LONG * 0.94, v, FLOOR), if seam { TIMBER[1] } else { TIMBER[2] });
        }
    }
    walls(seen, false, |u, up, nx, at| {
        if up >= FLOOR {
            let edge = up > rim(u) - 1.0;
            let level = if edge { 3.9 } else { 1.9 + nx * 0.9 - (rim(u) - up) * 0.12 };
            hull.dot((at.0, at.1, at.2 + 0.4), pick(if edge { &FUR } else { &TIMBER }, level));
        }
    });
    // Benches from side to side.
    for along in [-13.0f32, -2.0, 12.0] {
        for n in 0..=24 {
            let a = along + n as f32 / 4.8 - 2.5;
            let wide = half(a / LONG) * 0.93;
            for k in 0..=90 {
                let v = (k as f32 / 45.0 - 1.0) * wide;
                let at = seen.at(a, v, 4.6);
                hull.dot((at.0, at.1 + 1.0, at.2 + 0.3), FUR[0]);
                hull.dot((at.0, at.1, at.2 + 0.5), FUR[if n > 15 { 2 } else { 3 }]);
            }
        }
    }
    c.draw(&hull.outlined(), 0, 0, false);
    if seen.ahead.1 <= 0.1 {
        hang_lantern(&mut c, seen);
    }
    c
}

fn front(seen: &Seen, stroke: u8) -> Canvas {
    let mut hull = Sheet::new();
    walls(seen, true, |u, up, nx, at| {
        let down = rim(u) - up;
        let (tones, seam): (&Tones, bool) = if down < 3.6 { (&RED, false) } else { (&FUR, (3.6..4.6).contains(&down) || up < 0.7) };
        let level = match down {
            d if d < 0.9 => 4.0,
            _ => 2.7 - nx * 1.2 - seam as i32 as f32 * 1.5,
        };
        hull.dot(at, pick(tones, level));
    });
    let mut c = hull.outlined();
    oar(&mut c, seen, stroke, 1.0);
    if seen.ahead.1.abs() >= 0.9 {
        oar(&mut c, seen, stroke, -1.0);
    }
    if seen.ahead.1 > 0.1 {
        hang_lantern(&mut c, seen);
    }
    c
}

/// Where the blade of an oar is at a moment of the stroke: how far it points
/// ahead, in parts of a turn, and how high it is above the water.
fn swing(stroke: u8) -> (f32, f32) {
    if stroke >= STROKE {
        return (-0.19, 0.5);
    }
    // Forward through the air, and back through the water.
    let t = stroke as f32 / STROKE as f32 * std::f32::consts::TAU;
    (-t.cos() * 0.1, if t.sin() > 0.1 { 1.0 + t.sin() * 3.6 } else { -0.6 })
}

fn oar(c: &mut Canvas, seen: &Seen, stroke: u8, side: f32) {
    let (turn, up) = swing(stroke);
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    let lock = half(LOCKS / LONG);
    let at = |far: f32| {
        let t = far / 15.0;
        let (x, y, _) = seen.at(LOCKS + sin * far, side * (lock + cos * far), rim(0.0) + 0.6 + (up - rim(0.0)) * t);
        (x, y)
    };
    let mut own = Canvas::new(W, H);
    crate::art_props::tube(&mut own, &HONEY, 50, |t| {
        let far = -4.0 + t * 20.0;
        let (x, y) = at(far);
        (x, y, if t > 0.72 { 1.9 } else { 0.8 })
    });
    own.outline();
    c.draw(&own, 0, 0, false);
}

/// Pups sit this high above the water.
pub const SEAT: i32 = 3;

/// A pup in a boat: its picture, and where its feet are from the middle.
pub struct Sitter<'a> {
    pub art: &'a Canvas,
    pub at: (i32, i32),
}

/// Draws a boat with everybody in it; the middle of it is at a point of the
/// sheet.
pub fn draw(c: &mut Canvas, (x, y): (i32, i32), halves: &[Canvas; 2], sitters: &mut [Sitter]) {
    c.draw(&halves[0], x - MIDDLE.0, y - MIDDLE.1, false);
    sitters.sort_by_key(|s| s.at.1);
    for s in sitters.iter() {
        c.draw(s.art, x + s.at.0 - art_pup::FEET.0, y + s.at.1 - SEAT - art_pup::FEET.1, false);
    }
    c.draw(&halves[1], x - MIDDLE.0, y - MIDDLE.1, false);
}

/// Where the blades dip into the water at this moment, from the middle of the
/// boat. Nowhere while they are in the air.
pub fn dips(heading: u8, stroke: u8) -> Option<[(i32, i32); 2]> {
    let (turn, up) = swing(stroke);
    if up > 0.0 {
        return None;
    }
    let (x, y) = AHEAD[heading as usize % 8];
    let seen = Seen { ahead: (x, y) };
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    Some([-1.0, 1.0].map(|side| {
        let (x, y, _) = seen.at(LOCKS + sin * 15.0, side * (half(0.0) + cos * 15.0), 0.0);
        (x as i32 - MIDDLE.0, y as i32 - MIDDLE.1)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boats_fit_on_their_sheets_and_stand_in_the_middle() {
        for (heading, stroke) in (0..8).flat_map(|h| (0..=STROKE).map(move |s| (h, s))) {
            for c in halves(heading, stroke) {
                let edge = (0..W).any(|x| c.solid(x, 0) || c.solid(x, H - 1)) || (0..H).any(|y| c.solid(0, y) || c.solid(W - 1, y));
                assert!(!edge, "heading {heading} at {stroke} is cut off");
            }
            let (x, up) = lantern(heading);
            let lit = halves(heading, stroke).iter().any(|c| c.solid(MIDDLE.0 + x, MIDDLE.1 - up));
            assert!(lit, "the light of heading {heading} is beside its lantern");
        }
    }
}
