//! What goes on around the big sleeper while it is scratched: petals fall from
//! its garden, the lanterns swing, the chimney puffs, and by the dock small
//! fish jump.

use super::place::Standing;
use super::Scene;
use crate::art_sleeper::{CHIMNEY, Pose};
use crate::canvas::{Canvas, shade};
use pup_shared::map::{H, Map, Prop, TILE, Tile, W, hash};

/// The sleeper at one moment.
#[derive(Default)]
pub struct NapView {
    pub shape: Pose,
    /// Milliseconds since the hind paw came down, for the last few times, and a
    /// number for each.
    pub thumps: Vec<(i32, i32)>,
    /// Milliseconds since it sighed for joy.
    pub glad: Option<i32>,
    /// Nobody dreams with an open eye.
    pub awake: bool,
}

/// The fish hear of a thump a little later, and are in the air for so long.
const HEARS_MS: i32 = 180;
const LEAP_MS: i32 = 640;
/// Lanterns further away hang still.
const SHAKES: i32 = 150;
/// As far as a petal falls in this time, in milliseconds.
const FALLS_MS: i32 = 2200;

/// Where fish jump for the sleeper at `at`: in the water that is seen first from
/// there, and beside the dock that is closest. There is room for a leap.
pub(super) fn waters(map: &Map, at: (i32, i32)) -> Vec<(i32, i32)> {
    // A screen is wider than it is high.
    let far = |a: (i32, i32), b: (i32, i32)| ((a.0 - b.0) * 9).pow(2) + ((a.1 - b.1) * 16).pow(2);
    let open = |x: i32, y: i32| {
        let tile = map.tile_at(x, y);
        tile.is_water() && tile != Tile::Reeds
    };
    let tiles = || (0..W * H).map(|i| (i % W * TILE + TILE / 2, i / W * TILE + TILE / 2));
    let dock = tiles().filter(|&(x, y)| map.tile_at(x, y) == Tile::Dock).min_by_key(|&to| far(to, at));
    let mut all: Vec<_> = tiles().filter(|&(x, y)| (-24..=24).step_by(8).all(|dx| open(x + dx, y) && open(x + dx, y - 12))).collect();
    let mut found: Vec<(i32, i32)> = Vec::new();
    for from in [Some(at), dock].into_iter().flatten() {
        all.sort_by_key(|&to| far(to, from));
        for _ in 0..3 {
            let apart = |to: &&(i32, i32)| found.iter().all(|other| (other.0 - to.0).pow(2) + (other.1 - to.1).pow(2) >= 32 * 32);
            let next = all.iter().find(apart).copied();
            found.extend(next);
        }
    }
    found
}

/// Where a fish jumps at a thump, in one of these waters. Not at every one.
pub fn jump_at(waters: &[(i32, i32)], n: i32) -> Option<(i32, i32)> {
    let r = hash(n, 1, 611) as usize;
    (n % 2 == 0 && !waters.is_empty()).then(|| waters[r / 16 % waters.len()])
}

impl Scene {
    /// How far a lantern hangs to one side, in pixels at its top.
    pub(super) fn swing_of(&self, it: &Standing) -> f32 {
        let Some(at) = self.place.sleeper.filter(|_| it.kind() == Some(Prop::Lantern) && !self.nap.thumps.is_empty()) else { return 0.0 };
        let far = (it.x - at.0).abs().max((it.y - at.1).abs());
        if far > SHAKES {
            return 0.0;
        }
        let swing = |&(age, n): &(i32, i32)| {
            // One thump pushes it there, and the next one back.
            let side = if n % 2 == 0 { 1.0 } else { -1.0 };
            side * (age as f32 / 1120.0 * std::f32::consts::TAU).sin() * (-age as f32 / 800.0).exp() * 2.4
        };
        self.nap.thumps.iter().filter(|t| t.0 >= 0).map(swing).sum()
    }

    /// Petals that come loose at every thump and sail down, and the dust under
    /// the paw. `x`, `y` is the foot of the sleeper on the frame.
    pub(super) fn draw_petals(&mut self, x: i32, y: i32) {
        const COLORS: [u32; 4] = [0xFFF8EC, 0xF58FB4, 0xE8688E, 0xFFC4DA];
        for &(age, n) in &self.nap.thumps {
            if (0..320).contains(&age) {
                let t = age as f32 / 320.0;
                for (side, far) in [(1.0, 6.0), (1.0, 11.0), (-1.0, 9.0)] {
                    let (px, py) = (x as f32 + 54.0 + side * (far + t * 9.0), y as f32 + 1.0 - t * 3.0);
                    puff(&mut self.frame, (px, py), 2.6 - t * 1.4, ((1.0 - t) * 200.0) as i32, |_, _| true);
                }
            }
            for k in 0..6 {
                let r = hash(n, k, 612) as i32 & 0xFF_FFFF;
                let late = age - r % 260;
                let falls = FALLS_MS + r / 64 % 700;
                if !(0..falls + 500).contains(&late) {
                    continue;
                }
                let t = (late as f32 / falls as f32).min(1.0);
                // From the rim of the garden, a little up first, down to the grass.
                let from = (r / 512 % 72 - 32) as f32;
                let rim = -72.0 + (from - 2.0).powi(2) * 0.012;
                let ground = 2.0 + (r / 4096 % 7) as f32;
                let sway = (late as f32 / 300.0 + r as f32).sin() * 5.0 * (t * 3.0).min(1.0) * (1.0 - t * t);
                let px = x + (from + sway + t * ((r / 128 % 25) as f32 - 9.0)).round() as i32;
                let py = y + (rim + (ground - rim) * t * (0.35 + 0.65 * t) - (t * 9.0).min(1.0) * (1.0 - t) * 7.0).round() as i32;
                let color = COLORS[(r / 32) as usize % 4];
                // It turns as it falls, and lies flat in the end.
                let (dx, dy) = if t < 1.0 && (late / 190 + r) % 3 == 0 { (0, 1) } else { (1, 0) };
                self.frame.set(px, py, color);
                self.frame.set(px + dx, py + dy, color);
                self.frame.set(px + 1, py + 1, shade(color, 72));
            }
        }
    }

    /// The chimney puffs along, and the last puff of a good scratch is a heart.
    pub(super) fn draw_puffs(&mut self, cam: (i32, i32)) {
        let Some(at) = self.place.sleeper else { return };
        let (x, y) = ((at.0 + CHIMNEY.0 - cam.0) as f32, (at.1 + CHIMNEY.1 - cam.1) as f32);
        for &(age, n) in self.nap.thumps.iter().filter(|t| (0..2600).contains(&t.0)) {
            let t = age as f32 / 2600.0;
            let side = (hash(n, 9, 613) % 9) as f32 - 4.0;
            let rise = 1.0 - (1.0 - t).powi(2);
            let to = (x + side * t + t * 12.0 + (t * 6.0 + n as f32).sin() * 2.0, y - 2.0 - rise * 46.0);
            puff(&mut self.frame, to, 3.0 + rise * 4.5, ((1.0 - t) * 190.0) as i32, |_, _| true);
        }
        if let Some(age) = self.nap.glad.filter(|age| (500..5200).contains(age)) {
            let t = (age - 500) as f32 / 4700.0;
            let rise = 1.0 - (1.0 - t).powi(2);
            let to = (x + (t * 5.0).sin() * 3.0 + t * 6.0, y - 4.0 - rise * 40.0);
            let heart = |dx: f32, dy: f32| {
                let (dx, dy) = (dx * 1.25, 0.18 - dy * 1.25);
                let rim = dx * dx + dy * dy - 1.0;
                rim * rim * rim - dx * dx * dy * dy * dy <= 0.0
            };
            puff(&mut self.frame, to, 5.0 + rise * 7.0, ((1.0 - t * t) * 215.0) as i32, heart);
        }
    }

    /// Small fish that jump out of the water, and the rings they leave.
    pub(super) fn draw_leaps(&mut self, cam: (i32, i32)) {
        if self.nap.thumps.is_empty() || self.place.sleeper.is_none() {
            return;
        }
        for (age, n) in self.nap.thumps.clone() {
            let Some((x, y)) = jump_at(&self.place.waters, n) else { continue };
            let age = age - HEARS_MS;
            let way = if hash(n, 2, 611) % 2 == 0 { 1 } else { -1 };
            self.splash(cam, (x, y), age as f32 / 1000.0);
            self.splash(cam, (x + way * 19, y + 1), (age - LEAP_MS) as f32 / 1000.0);
            if !(0..LEAP_MS).contains(&age) {
                continue;
            }
            let t = age as f32 / LEAP_MS as f32;
            let (fx, fy) = (x + way * (t * 19.0) as i32 - cam.0, y - (t * (1.0 - t) * 4.0 * 17.0) as i32 - cam.1);
            // Nose up, level, and nose down.
            let steep = if t < 0.34 { 1 } else if t < 0.62 { 0 } else { -1 };
            self.frame.draw(&small_fish(steep), fx - 9, fy - 8, way < 0);
        }
    }
}

/// A small silver fish in the air, looking right.
fn small_fish(steep: i32) -> Canvas {
    let mut c = Canvas::new(18, 16);
    for (x, tall) in (4..).zip([2, 1, 0, 1, 2, 2, 2, 1, 1, 0]) {
        let y = 8 - ((x - 8) * steep * 3) / 4;
        for dy in -tall..=tall {
            c.set(x, y + dy, [0x4F7FB0, 0xA9CBE4, 0xFFF1DE][(dy.signum() + 1) as usize]);
        }
        if x == 11 {
            c.set(x, y, 0x2A2560);
        }
    }
    c.outline();
    c
}

/// A little cloud, of whatever form `inside` says between -1.0 and 1.0.
fn puff(c: &mut Canvas, (cx, cy): (f32, f32), r: f32, strength: i32, inside: impl Fn(f32, f32) -> bool) {
    for y in (cy - r) as i32..=(cy + r) as i32 {
        for x in (cx - r) as i32..=(cx + r) as i32 {
            let (dx, dy) = ((x as f32 - cx) / r, (y as f32 - cy) / r);
            if dx * dx + dy * dy <= 1.0 && inside(dx, dy) {
                c.blend(x, y, 0xFBE9F2, strength);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fish_jump_only_out_of_water() {
        let map = Map::lake();
        let waters = waters(&map, pup_shared::sleeper::on(&map).unwrap());
        println!("{waters:?}");
        assert!(waters.len() == 6);
        for (x, y) in &waters {
            assert!((-21..=21).all(|dx| map.tile_at(x + dx, *y).is_water()), "no water around {x}, {y}");
        }
        assert!((0..40).filter_map(|n| jump_at(&waters, n)).count() == 20);
        assert!(jump_at(&[], 0).is_none());
    }
}
