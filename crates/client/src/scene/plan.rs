//! What the building mode shows in the picture: the tiles of the land, what
//! is about to be put down, and what is picked.

use super::place::{Area, Standing};
use super::{Breeze, Hour, Scene, View, each_pixel};
use crate::canvas::{OPAQUE, mix};
use crate::ground::WORLD_W;
use crate::light::lit_by;
use pup_shared::map::TILE;

/// What a frame shows of the plans of whoever builds.
#[derive(Default)]
pub struct Plan {
    /// The land that can be used.
    pub land: Area,
    /// A thing that is carried is not at its place.
    pub lifted: Option<u16>,
    /// What would be put down, and whether it can stand there.
    pub ghosts: Vec<(Standing, bool)>,
    /// Things with a bright outline.
    pub picked: Option<Standing>,
    /// Things and walls that would be taken away.
    pub doomed: Vec<Standing>,
    /// Tiles that would be painted, and whether they can be.
    pub brush: Option<(Area, bool)>,
}

const CREAM: u32 = 0xFFF6DC;
const HONEY: u32 = 0xFFD87A;
const ROSE: u32 = 0xF4567A;
const PLUM: u32 = 0x4A2C6E;

impl Scene {
    /// Fine dots around every tile, and a seam around all of the land. They
    /// lie on the ground, so that whatever stands there hides them.
    pub(super) fn draw_grid(&mut self, cam: (i32, i32), hour: &Hour) {
        let Some(land) = self.plan.as_ref().map(|p| p.land) else { return };
        let [left, top, right, bottom] = land;
        let (w, h) = (self.frame.w, self.frame.h);
        for y in top.max(cam.1)..=bottom.min(cam.1 + h - 1) {
            for x in left.max(cam.0)..=right.min(cam.0 + w - 1) {
                let edge = x == left || x == right || y == top || y == bottom;
                let (across, down) = (x.rem_euclid(TILE), y.rem_euclid(TILE));
                let strength = match (edge, across, down) {
                    (true, ..) if (x + y) % 8 < 5 => 170,
                    (true, ..) => 40,
                    (_, 0, 0) => 120,
                    (_, 0, n) | (_, n, 0) if n % 4 == 2 => 74,
                    _ => continue,
                };
                let (fx, fy) = (x - cam.0, y - cam.1);
                let under = self.frame.get(fx, fy);
                let warm = self.place.ground.warm[(y * WORLD_W + x) as usize] as i32;
                let seen = if under >= OPAQUE { lit_by(under, hour.at(warm)) } else { under & 0xFF_FFFF };
                // Dark dots on bright ground and in bright skies.
                let bright = (seen >> 16 & 255) * 3 + (seen >> 8 & 255) * 6 + (seen & 255) > 1750;
                self.frame.glow(fx, fy, mix(seen, if bright { PLUM } else { CREAM }, strength));
            }
        }
    }

    /// Everything of the plan that lies over the finished picture.
    pub(super) fn draw_plan(&mut self, cam: (i32, i32), view: &View) {
        let Some(plan) = self.plan.take() else { return };
        if let Some((area, allowed)) = plan.brush {
            self.draw_brush(cam, area, allowed);
        }
        for it in &plan.doomed {
            self.tint(cam, view, it, ROSE, 110);
            self.draw_outline(cam, view, it, [0xFFC2CE, ROSE]);
        }
        for (it, allowed) in &plan.ghosts {
            self.draw_ghost(cam, view, it, *allowed);
        }
        if let Some(it) = &plan.picked {
            // It breathes between two colours.
            let t = ((view.clock as f32 / 260.0).sin() * 128.0) as i32 + 128;
            let light = mix(CREAM, HONEY, t);
            self.draw_outline(cam, view, it, [light, light]);
        }
        self.plan = Some(plan);
    }

    fn draw_brush(&mut self, cam: (i32, i32), [left, top, right, bottom]: Area, allowed: bool) {
        let color = if allowed { CREAM } else { ROSE };
        for y in top..bottom {
            for x in left..right {
                let (dx, dy) = ((x - left).min(right - 1 - x), (y - top).min(bottom - 1 - y));
                let strength = match (dx.min(dy), dx + dy) {
                    (_, 0) => continue,
                    (0, _) | (_, 2) => 220,
                    _ => 58,
                };
                self.frame.blend(x - cam.0, y - cam.1, color, strength);
            }
        }
    }

    /// Mixes a colour into the picture of a thing.
    fn tint(&mut self, cam: (i32, i32), view: &View, it: &Standing, color: u32, strength: i32) {
        let s = self.sprites.get(it.picture);
        let frame = &mut self.frame;
        each_pixel(s, it, cam, &Breeze::over(it, s, view), |x, y, _| frame.blend(x, y, color, strength));
    }

    /// A line around the picture of a thing, the first colour inside.
    fn draw_outline(&mut self, cam: (i32, i32), view: &View, it: &Standing, colors: [u32; 2]) {
        let s = self.sprites.get(it.picture);
        // Room for two more pixels on every side.
        let (w, h) = (s.art.w + 12, s.art.h + 16);
        let foot = if it.flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
        let (left, top) = (it.x - cam.0 - foot - 6, it.y - cam.1 - s.foot.1 - 8);
        let mut near = vec![0u8; (w * h) as usize];
        each_pixel(s, it, cam, &Breeze::over(it, s, view), |x, y, _| {
            let (x, y) = (x - left, y - top);
            if (2..w - 2).contains(&x) && (2..h - 2).contains(&y) {
                near[(y * w + x) as usize] = 3;
            }
        });
        for ring in [2, 1] {
            for i in (w..w * (h - 1)).filter(|i| (1..w - 1).contains(&(i % w))) {
                let beside = [i - 1, i + 1, i - w, i + w].iter().any(|&n| near[n as usize] == ring + 1);
                if near[i as usize] == 0 && beside {
                    near[i as usize] = ring;
                }
            }
        }
        for (i, ring) in (0..).zip(near).filter(|(_, ring)| (1..3).contains(ring)) {
            let color = colors[2 - ring as usize];
            self.frame.blend(left + i % w, top + i / w, color, if ring == 2 { 256 } else { 90 });
        }
    }

    /// A thing that can be seen through, reddish where it cannot stand.
    fn draw_ghost(&mut self, cam: (i32, i32), view: &View, it: &Standing, allowed: bool) {
        const MARGIN: i32 = 20;
        let s = self.sprites.get(it.picture);
        let (w, h) = (s.art.w + MARGIN * 2, s.art.h + MARGIN * 2);
        let foot = if it.flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
        let shadow = s.shadow;
        let (sx, sy) = (it.x - cam.0, it.y - cam.1);
        let (left, top) = (sx - foot - MARGIN, sy - s.foot.1 - MARGIN);
        for dx in -shadow..=shadow {
            for dy in -shadow / 3..=shadow / 3 {
                if dx * dx + dy * dy * 9 <= shadow * shadow {
                    self.frame.blend(sx + dx, sy - 1 + dy, 0x2C1650, 60);
                }
            }
        }
        let place = |i: i32| (left + i % w, top + i / w);
        let before: Vec<u32> = (0..w * h).map(|i| self.frame.get(place(i).0, place(i).1)).collect();
        let s = self.sprites.get(it.picture);
        let frame = &mut self.frame;
        each_pixel(s, it, cam, &Breeze::over(it, s, view), |x, y, p| frame.set(x, y, p & 0xFF_FFFF));
        self.draw_what_moves(cam, view, it);
        for (i, before) in (0..).zip(before) {
            let (x, y) = place(i);
            let now = self.frame.get(x, y);
            if now & 0xFF_FFFF != before & 0xFF_FFFF {
                let color = if allowed { now } else { mix(now, ROSE, 130) };
                self.frame.set(x, y, mix(before, color, 168));
            }
        }
    }
}
