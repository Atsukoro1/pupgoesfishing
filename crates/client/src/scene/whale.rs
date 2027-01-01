//! The star whale in the air, and its pool of night in the water below. By day
//! the pool is as dark as the lake is at night, and when the lake is dark
//! itself, starlight lies in it.

use super::{Hour, Scene, View};
use crate::art_props::smooth;
use crate::backdrop::tex;
use crate::canvas::{LIT, OPAQUE, bayer, mix};
use crate::ground::FALLS;
use crate::light::lit_by;
use pup_shared::map::hash;
use pup_shared::whale::{POOL, Whale};

/// The whale carries a light of its own, a little dimmer than the day.
const GHOST: [i32; 3] = [226, 232, 256];
/// How much of it is seen, and how much before the player, who may fish behind it.
const SEEN: (i32, i32) = (196, 76);
/// So far around the player it is thinner.
const WINDOW: f32 = 34.0;
/// The light in the pool by day, on the cold and on the warm side.
const MIDNIGHT: [[i32; 3]; 2] = [[62, 74, 152], [80, 84, 158]];
/// The minute of the day when the fish of the other half begin to bite.
const DUSK: f32 = 17.0 * 60.0;
/// How much of the pool is a soft edge.
const EDGE: f32 = 0.2;
/// Small fish that follow the whale.
const FOLLOWERS: i32 = 7;

/// A fish was landed in the pool, and the whale answers.
#[derive(Clone, Copy)]
pub struct AnswerView {
    /// The float that its stars fall to.
    pub to: (i32, i32),
    /// From 0 to 4.
    pub rarity: u8,
    /// Seconds since then.
    pub age: f32,
}

/// The pool in this frame.
#[derive(Clone, Copy)]
pub(super) struct Pool {
    whale: Whale,
    /// From 0, where it is darker than the lake, to 256, where it is lighter.
    light: i32,
    /// How much starlight is in it, from 0 by day to 256 in the evening.
    starry: i32,
}

impl Pool {
    pub fn new(whale: Whale, hour: &Hour, minute: f32) -> Self {
        // One turns into the other within minutes, or it would jump.
        let light = ((hour.dark - 0.4) / 0.2 * 256.0).clamp(0.0, 256.0) as i32;
        let evening = ((minute - DUSK) / 15.0 * 256.0).clamp(0.0, 256.0) as i32;
        Pool { whale, light, starry: light.max(evening) }
    }

    /// Whether it may reach this row.
    pub fn crosses(&self, y: i32) -> bool {
        (y - self.whale.pool().1).abs() <= POOL.1 as i32
    }

    /// Whether a pixel of the water belongs to it.
    pub fn holds(&self, x: i32, y: i32) -> bool {
        self.depth(x, y).is_some()
    }

    /// How deep in the pool a pixel is, if it belongs to it. The edge is woven.
    fn depth(&self, x: i32, y: i32) -> Option<f32> {
        Some(self.whale.depth(x, y)).filter(|depth| depth * 16.0 > EDGE * bayer(x, y) as f32)
    }
}

impl Scene {
    /// Paints the pool on the water. Everything else in the water comes later.
    pub(super) fn draw_pool(&mut self, cam: (i32, i32), view: &View, hour: &Hour) {
        let Some(pool) = self.pool else { return };
        let (px, py) = pool.whale.pool();
        let (left, right) = ((px - POOL.0 as i32).max(cam.0), (px + POOL.0 as i32).min(cam.0 + self.frame.w - 1).min(self.place.ground.w - 1));
        let (top, bottom) = ((py - POOL.1 as i32).max(cam.1), (py + POOL.1 as i32).min(cam.1 + self.frame.h - 1).min(self.place.ground.h - 1));
        let drift = view.clock as i32 / 260;
        for (x, y) in (top..=bottom).flat_map(|y| (left.max(0)..=right).map(move |x| (x, y))) {
            let Some(depth) = pool.depth(x, y).filter(|_| self.is_open(x, y)) else { continue };
            let warm = self.place.ground.warm[self.place.ground.index(x, y)] as i32;
            let under = self.frame.get(x - cam.0, y - cam.1);
            let weave = (bayer(x, y) - 8) as f32 / 16.0;
            // A river of stars runs through it.
            let haze = tex(&self.noise.clouds, x + drift, y * 2 - x / 2) + tex(&self.noise.clouds, (x - drift) / 2 + 40, y + 31);
            let haze = (haze - 236) as f32 / 90.0 + depth * 0.9;
            let base = if under < OPAQUE { under & 0xFF_FFFF } else { lit_by(under, hour.at(warm)) };
            // Two steps from the lake to the pool.
            let inside = ((depth / EDGE + weave) * 2.0).clamp(1.0, 2.0) as i32;
            let midnight = std::array::from_fn(|c| MIDNIGHT[0][c] + (MIDNIGHT[1][c] - MIDNIGHT[0][c]) * warm / 255);
            let water = mix(mix(base, lit_by(under, midnight), inside * 128), mix(base, 0x7C98F4, inside * 46), pool.light);
            let by_day = (haze * 2.0 + weave).clamp(0.0, 2.0) as i32 * 26;
            let by_night = (haze * 3.0 + depth * 1.6 + weave).clamp(0.0, 4.0) as i32 * (22 + pool.light * 7 / 256);
            let color = mix(mix(water, 0x5A6BD8, by_day), mix(water, 0xC4DCFF, by_night), pool.starry);
            self.frame.glow(x - cam.0, y - cam.1, color);
        }
        self.draw_water_stars(cam, view.clock, pool);
    }

    /// Water of a lake that nothing of the ground covers. What falls from the
    /// island stays as it is.
    fn is_open(&self, x: i32, y: i32) -> bool {
        let ground = &self.place.ground;
        let i = ground.index(x, y);
        ground.has(x, y) && ground.depth[i] > 0 && ground.land[i] < OPAQUE && ground.land[i] != FALLS
    }

    /// Stars lie still in the water, and are seen while the pool is over them.
    fn draw_water_stars(&mut self, cam: (i32, i32), clock: u32, pool: Pool) {
        const CELL: (i32, i32) = (13, 9);
        let (px, py) = pool.whale.pool();
        let (wide, tall) = (POOL.0 as i32 / CELL.0 + 1, POOL.1 as i32 / CELL.1 + 1);
        for gy in py / CELL.1 - tall..=py / CELL.1 + tall {
            for gx in px / CELL.0 - wide..=px / CELL.0 + wide {
                let r = hash(gx, gy, 130) as i32 & 0xFF_FFFF;
                if r % 100 > 42 + pool.starry * 24 / 256 {
                    continue;
                }
                let (x, y) = (gx * CELL.0 + r / 100 % CELL.0, gy * CELL.1 + r / 3000 % CELL.1);
                let shine = (clock as f32 / 700.0 + (r % 628) as f32 / 100.0).sin() * 0.3 + 0.7;
                let shine = shine * (pool.whale.depth(x, y) * 5.0).clamp(0.0, 1.0);
                let color = [0xFFFFFF, 0xD8E6FF, 0xFFE7A0, 0xFFD062][r as usize / 7 % 4];
                let large = r / 11 % if pool.starry > 128 { 4 } else { 6 } == 0;
                let mut dot = |dx: i32, dy: i32, part: f32| {
                    if self.is_open(x + dx, y + dy) && pool.holds(x + dx, y + dy) {
                        self.shimmer(x + dx - cam.0, y + dy - cam.1, color, (shine * part * 256.0) as i32);
                    }
                };
                dot(0, 0, 1.0);
                if large {
                    [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().for_each(|(dx, dy)| dot(dx, dy, 0.5));
                }
            }
        }
    }

    /// Small fish that swim along with the whale.
    pub(super) fn draw_followers(&mut self, cam: (i32, i32), clock: u32, hour: &Hour) {
        let Some(Pool { whale, .. }) = self.pool else { return };
        let (px, py) = whale.pool();
        let ahead = if whale.leftwards { -1.0 } else { 1.0 };
        for n in 0..FOLLOWERS {
            let part = |k: i32| hash(n, k, 131) as f32 / u32::MAX as f32;
            let t = clock as f32 / (3600.0 + part(1) * 2600.0) + n as f32 * 0.9;
            let (rx, ry) = (30.0 + part(2) * 55.0, 10.0 + part(3) * 20.0);
            let at = (px as f32 + t.sin() * rx, py as f32 + (t * 1.3 + part(4) * 6.0).cos() * ry);
            // They look ahead, even when they fall back a little.
            let (hx, hy) = (ahead * (1.6 + t.cos() * ahead), (t * 1.3 + part(4) * 6.0).sin() * -0.5);
            let long = hx.hypot(hy).max(0.01);
            let wiggle = (clock as f32 / 130.0 + n as f32).sin();
            let tint = [0x9FF3E4, 0xF7B8DC, 0xBFC2FF][n as usize % 3];
            self.fish_shadow(cam, hour, at, (hx / long, hy / long), 4 + n % 3, wiggle, (tint, 0, 1.0));
        }
    }

    /// The whale itself, over everything that stands on the ground.
    pub(super) fn draw_whale(&mut self, cam: (i32, i32), view: &View) {
        let Some(Pool { whale: Whale { x, y, leftwards }, .. }) = self.pool else { return };
        let swim = view.clock as f32 / 900.0;
        // The edge of the window is woven, in four steps.
        let seen = |px: i32, py: i32| {
            let Some((mx, my)) = view.me else { return SEEN.0 };
            let (dx, dy) = ((px + cam.0 - mx) as f32, (py + cam.1 - my + 14) as f32);
            let far = (dx * dx + dy * dy) / (WINDOW * WINDOW) * 6.0 - 2.0 + bayer(px + cam.0, py + cam.1) as f32 / 16.0;
            SEEN.1 + (SEEN.0 - SEEN.1) * far.clamp(0.0, 4.0) as i32 / 4
        };
        for col in 0..self.whale.w {
            let tail = 1.0 - col as f32 / self.whale.w as f32;
            let bend = ((swim - col as f32 * 0.016).sin() * tail * tail * 11.0) as i32;
            let px = x - cam.0 + if leftwards { self.whale.w / 2 - col } else { col - self.whale.w / 2 };
            if !(0..self.frame.w).contains(&px) {
                continue;
            }
            for row in 0..self.whale.h {
                let p = self.whale.get(col, row);
                let py = y - cam.1 + row + bend - self.whale.h / 2;
                if (LIT..OPAQUE).contains(&p) {
                    self.frame.glow(px, py, p);
                } else if p >= OPAQUE && self.frame.solid(px, py) {
                    self.shimmer(px, py, lit_by(p, GHOST), seen(px, py));
                }
            }
        }
        for answer in &view.answers {
            self.draw_answer(cam, (x, y), answer);
        }
    }

    /// A few stars that come off the whale and fall to a float.
    fn draw_answer(&mut self, cam: (i32, i32), (x, y): (i32, i32), answer: &AnswerView) {
        const FALLS: f32 = 1.1;
        for n in 0..4 + answer.rarity as i32 * 2 {
            let t = (answer.age - n as f32 * 0.14) / FALLS;
            if !(0.0..1.25).contains(&t) {
                continue;
            }
            let r = hash(n, answer.to.0, 132) as i32 & 0xFFFF;
            let from = (x + r % 90 - 45, y + 14 + r / 90 % 12);
            let to = (answer.to.0 + r / 7 % 17 - 8, answer.to.1 + r / 130 % 9 - 4);
            let color = [0xFFE7A0, 0xFFFFFF, 0xD8E6FF][n as usize % 3];
            let at = |t: f32| {
                let t = t.clamp(0.0, 1.0);
                let sway = (t * 7.0 + n as f32).sin() * 5.0 * (1.0 - t);
                let fall = smooth(t) * 0.5 + t * t * 0.5;
                (from.0 + ((to.0 - from.0) as f32 * t + sway) as i32 - cam.0, from.1 + ((to.1 - from.1) as f32 * fall) as i32 - cam.1)
            };
            // Three pixels behind it, and a small flash in the water.
            for k in (0..4).rev().filter(|_| t < 1.0) {
                let (sx, sy) = at(t - k as f32 * 0.03);
                self.shimmer(sx, sy, color, 256 - k * 60);
            }
            let (sx, sy) = at(t);
            let long = if t < 1.0 { 1 } else { 2 - ((t - 1.0) * 8.0) as i32 };
            for d in 1..=long {
                for (dx, dy) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
                    self.shimmer(sx + dx, sy + dy, color, 200 / d);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pup_shared::map::{Map, TILE, Tile};

    #[test]
    fn what_is_painted_is_what_counts() {
        let whale = Whale { x: 700, y: 400, leftwards: false };
        let pool = Pool { whale, light: 0, starry: 0 };
        for (x, y) in (380..620).flat_map(|y| (560..840).map(move |x| (x, y))) {
            let depth = whale.depth(x, y);
            assert!(!pool.holds(x, y) || depth > 0.0, "{x} {y} is painted");
            assert!(pool.holds(x, y) || depth <= EDGE, "{x} {y} is not painted");
        }
    }

    #[test]
    fn the_sky_between_the_islands_stays_as_it_is() {
        let scene = Scene::new(240, 140);
        let (map, ground) = (&scene.place.map, &scene.place.ground);
        let mut water = 0;
        for (x, y) in (0..ground.h).flat_map(|y| (0..ground.w).map(move |x| (x, y))) {
            // A stream ends with the rim of the island and not with a tile.
            let sky = || (-TILE..=TILE).step_by(TILE as usize).all(|dy| map.tile_at(x, y + dy) == Tile::Void);
            assert!(!scene.is_open(x, y) || !sky(), "the pool is seen in the sky at {x} {y}");
            water += scene.is_open(x, y) as i32;
        }
        assert!(water > 100_000);
    }

    #[test]
    fn no_pool_comes_to_an_isle() {
        let now = (1_800_000_000_000u64..).step_by(1000).find(|now| pup_shared::whale::at(*now).is_some()).unwrap();
        let mut scene = Scene::new(240, 140);
        assert!(scene.surroundings((400, 400), now)[2] >= 0.0 && scene.place.map.whale(now).is_some());
        scene.show_isle(Map::of_isle(&pup_shared::isle::Isle::new(3), 1));
        assert!(scene.place.map.whale(now).is_none());
        assert_eq!(scene.surroundings((400, 400), now)[2..], [0.0; 3]);
    }
}
