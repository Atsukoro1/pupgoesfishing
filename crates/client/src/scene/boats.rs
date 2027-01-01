//! Boats on the water: what they leave behind on it, the pups in them, and
//! their lanterns.

use super::{FOAM, Light, PupView, Scene, View, WALKER, Walker};
use crate::art_boat::{self, MIDDLE, SEAT};
use crate::canvas::Canvas;
use std::collections::HashMap;

/// A boat as it appears this frame.
pub struct BoatView {
    /// Its middle on the water.
    pub at: (i32, i32),
    pub heading: u8,
    /// A moment of the stroke, or `RESTS`.
    pub stroke: u8,
    /// The pups in it, as rows of the list of all pups.
    pub sitters: Vec<usize>,
    /// How far it is from its pixel, if it is between two.
    pub between: Option<(f32, f32)>,
    /// It rises by so much on the waves.
    pub bob: i32,
    /// Where its stern was, where it pointed there, and how far that has faded.
    pub wake: Vec<(f32, f32, (f32, f32), f32)>,
}

/// How a boat moves on the waves at a place.
pub fn bob(clock: u32, x: i32) -> i32 {
    ((clock as f32 / 760.0 + (x % 97) as f32).sin() > 0.1) as i32
}

/// The pictures of boats that were needed so far.
pub type Hulls = HashMap<(u8, u8), [Canvas; 2]>;

/// A boat with everybody in it is cut out of the picture in so many pieces, each
/// as large as a walking pup.
const PIECES: (i32, i32) = (3, 2);
/// The middle of the boat in there.
const INSIDE: (i32, i32) = (54, 64);

impl Scene {
    /// What lies on the water around the boats: their shadow, rings where the
    /// oars dip, and two lines that part behind them.
    pub(super) fn draw_keels(&mut self, cam: (i32, i32), view: &View) {
        let boats = std::mem::take(&mut self.boats);
        for b in &boats {
            let (sx, sy) = (b.at.0 - cam.0, b.at.1 - cam.1);
            let seen = |far: i32| sx > -far && sy > -far && sx < self.frame.w + far && sy < self.frame.h + far;
            if !seen(160) {
                continue;
            }
            for (i, &(x, y, (hx, hy), age)) in b.wake.iter().enumerate() {
                let strength = ((1.0 - age).max(0.0).powf(1.2) * 190.0) as i32;
                for side in [-1.0, 1.0] {
                    // In short strokes, like all light on these waves.
                    if (i as i32 + side as i32).rem_euclid(4) == 3 {
                        continue;
                    }
                    let wide = side * (5.0 + age * 11.0);
                    let (px, py) = ((x - hy * wide) as i32, (y + hx * wide * 0.6) as i32);
                    if self.water_depth(px, py) > 0 {
                        for (dx, part) in [(-1, 1), (0, 2), (1, 2), (2, 1)] {
                            self.frame.blend(px + dx - cam.0, py - cam.1, FOAM, strength * part / 2);
                        }
                    }
                }
            }
            // The dark water below it is as long as the boat.
            let (ax, ay) = pup_shared::boat::AHEAD[b.heading as usize % 8];
            let (half, flat) = (25.0, 7.5 + ay.abs() * 6.0);
            let wide = half * (ax.abs() * 0.5 + 0.5);
            for dy in -(flat as i32)..=flat as i32 + 2 {
                for dx in -(wide as i32)..=wide as i32 {
                    let (nx, ny) = (dx as f32 / wide, (dy as f32 - 1.0) / flat);
                    let d = nx * nx + ny * ny;
                    if d <= 1.0 && (d < 0.8 || (b.at.0 + dx + b.at.1 + dy) & 1 == 0) && self.water_depth(b.at.0 + dx, b.at.1 + dy) > 0 {
                        self.frame.blend(sx + dx, sy + dy, 0x0E2440, 96);
                    }
                }
            }
            let sway = (view.clock as f32 / 1500.0 + b.at.0 as f32).sin();
            self.ring(cam, b.at.0, b.at.1 + 2, wide + 3.0 + sway * 1.5, 54);
            for (dx, dy) in art_boat::dips(b.heading, b.stroke).into_iter().flatten() {
                self.ring(cam, b.at.0 + dx, b.at.1 + dy, 2.0 + (b.stroke % 4) as f32 * 1.4, 150 - (b.stroke % 4) as i32 * 30);
            }
        }
        self.boats = boats;
    }

    pub(super) fn draw_boat(&mut self, cam: (i32, i32), view: &View, b: &BoatView, pups: &[PupView]) {
        let (x, y) = (b.at.0 - cam.0, b.at.1 - cam.1);
        if x < -80 || y < -80 || x > self.frame.w + 80 || y > self.frame.h + 80 {
            return;
        }
        let Some(part) = b.between else { return self.draw_crew(cam, view, b, pups) };
        // As for a walking pup: whatever changes is the boat.
        let corner = (x - INSIDE.0, y - INSIDE.1);
        let wide = PIECES.0 * WALKER.0;
        let place = |n: i32| (corner.0 + n % wide, corner.1 + n / wide);
        let all = 0..wide * PIECES.1 * WALKER.1;
        let before: Vec<u32> = all.clone().map(|n| self.frame.get(place(n).0, place(n).1)).collect();
        self.draw_crew(cam, view, b, pups);
        for piece in 0..PIECES.0 * PIECES.1 {
            let (left, top) = (piece % PIECES.0 * WALKER.0, piece / PIECES.0 * WALKER.1);
            let px: Vec<u32> = (0..WALKER.0 * WALKER.1)
                .map(|n| {
                    let n = (top + n / WALKER.0) * wide + left + n % WALKER.0;
                    let new = self.frame.get(place(n).0, place(n).1);
                    if new == before[n as usize] { 0 } else { new }
                })
                .collect();
            if px.iter().any(|p| *p != 0) {
                self.walkers.push(Walker { at: (corner.0 + left, corner.1 + top), part, px });
            }
        }
    }

    fn draw_crew(&mut self, cam: (i32, i32), view: &View, b: &BoatView, pups: &[PupView]) {
        let (x, y) = (b.at.0 - cam.0 - MIDDLE.0, b.at.1 - cam.1 - MIDDLE.1 - b.bob);
        let mut hulls = std::mem::take(&mut self.hulls);
        let halves = hulls.entry((b.heading, b.stroke)).or_insert_with(|| art_boat::halves(b.heading, b.stroke));
        self.frame.draw(&halves[0], x, y, false);
        let mut crew: Vec<&PupView> = b.sitters.iter().filter_map(|n| pups.get(*n)).collect();
        crew.sort_by_key(|p| p.y);
        // A line that goes out to the front lies over the side of the boat.
        let over = |p: &PupView| p.line.filter(|l| l.bobber.1 >= p.y - 12);
        for p in &crew {
            self.draw_pup(cam, view, &PupView { line: p.line.filter(|_| over(p).is_none()), ..**p });
        }
        self.frame.draw(&halves[1], x, y, false);
        for p in crew {
            if let Some(line) = over(p) {
                self.draw_line(cam, view.clock, p, line);
            }
        }
        self.hulls = hulls;
    }

    /// The lanterns at their bows.
    pub(super) fn boat_lights(&self) -> Vec<Light> {
        let light = |b: &BoatView| {
            let (dx, up) = art_boat::lantern(b.heading);
            Light { x: b.at.0 + dx, y: b.at.1 - up - b.bob, radius: 52, color: [230, 156, 82] }
        };
        self.boats.iter().map(light).collect()
    }

    /// Where the water shows them again, and how wide.
    pub(super) fn boat_mirrors(&self) -> Vec<(i32, i32, i32)> {
        let below = |b: &BoatView| {
            let (dx, up) = art_boat::lantern(b.heading);
            (b.at.0 + dx, b.at.1 + up / 3, 2)
        };
        self.boats.iter().map(below).collect()
    }
}

/// Pups in a boat sit this high.
pub fn seat(bob: i32) -> i32 {
    SEAT + bob
}
