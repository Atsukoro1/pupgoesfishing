//! What lies under everything else: ground and moving water, the mist over
//! them and the light of the hour. All of it is painted for a piece of the
//! world as large as the screen and kept between frames. When the camera moves
//! only the new edge is painted, and the rest is renewed band by band, because
//! the water moves far slower than the screen is drawn.

use crate::canvas::{LIT, OPAQUE, bayer, mix, shade};
use crate::ground::{FALLEN, FALLS, Ground, SHADED};
use crate::light::{WATER_STEPS, around, lit_by, water, water_step};
use crate::mood::air_at;
use crate::pairs::Bgr;
use crate::theme::{OWN, SIDES, THIRD, of_side, side};
use crate::scene::{FOAM, Hour, MOON, Moon, View};
use pup_shared::map::hash;

pub const TEX: i32 = 128;
/// Deeper than this is only the heart of the harbour lake, see `third.rs`.
const HEART: i32 = 212;
const TEXELS: usize = (TEX * TEX) as usize;
/// Milliseconds until all water is painted anew, and all light, mist and
/// clouds. They move by a pixel in about this time.
const RENEWED_IN: [i32; 2] = [130, 420];

/// Soft noise that repeats every `TEX` pixels, for waves, clouds and fog.
pub struct Textures {
    pub waves: Box<[u8; TEXELS]>,
    pub clouds: Box<[u8; TEXELS]>,
}

/// Noise that tiles, with its own cell width and height.
fn tiling_noise(cw: i32, ch: i32, seed: u32) -> Vec<f32> {
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let at = |x: i32, y: i32| {
        hash(x.rem_euclid(TEX / cw), y.rem_euclid(TEX / ch), seed) as f32 / u32::MAX as f32
    };
    (0..TEX * TEX)
        .map(|i| {
            let (x, y) = (i % TEX, i / TEX);
            let (gx, gy) = (x / cw, y / ch);
            let tx = smooth((x % cw) as f32 / cw as f32);
            let ty = smooth((y % ch) as f32 / ch as f32);
            let top = at(gx, gy) + (at(gx + 1, gy) - at(gx, gy)) * tx;
            let bottom = at(gx, gy + 1) + (at(gx + 1, gy + 1) - at(gx, gy + 1)) * tx;
            top + (bottom - top) * ty
        })
        .collect()
}

fn blended(parts: &[(i32, i32, u32, f32)]) -> Box<[u8; TEXELS]> {
    let layers: Vec<_> =
        parts.iter().map(|&(w, h, seed, share)| (tiling_noise(w, h, seed), share)).collect();
    let mut out = Box::new([0; TEXELS]);
    for (i, texel) in out.iter_mut().enumerate() {
        *texel = (layers.iter().map(|(l, share)| l[i] * share).sum::<f32>() * 255.0) as u8;
    }
    out
}

impl Textures {
    pub fn new() -> Self {
        Textures {
            waves: blended(&[(32, 16, 1, 0.6), (16, 8, 2, 0.4)]),
            clouds: blended(&[(64, 64, 3, 0.55), (32, 32, 4, 0.3), (16, 16, 5, 0.15)]),
        }
    }
}

pub fn tex(t: &[u8; TEXELS], x: i32, y: i32) -> i32 {
    t[((y & (TEX - 1)) * TEX + (x & (TEX - 1))) as usize & (TEXELS - 1)] as i32
}

/// Everything that is the same for all pixels at one moment.
pub struct Painter<'a> {
    ground: &'a Ground,
    noise: &'a Textures,
    clock: i32,
    minute: f32,
    rain: f32,
    breath: f32,
    waters: [[u32; 6]; WATER_STEPS],
    /// Only at the lake.
    moon: Option<Moon>,
    night: i32,
    hour: &'a Hour,
    /// How thick mist lies on land and on water, from warm to cold.
    mist: [[f32; 256]; 2],
    cloudy: bool,
}

impl<'a> Painter<'a> {
    pub fn new(ground: &'a Ground, noise: &'a Textures, view: &View, hour: &'a Hour) -> Self {
        // Mist: always a little on the cold side, everywhere in the morning.
        let morning = around(view.minute, 6.2, 2.2) + view.rain * 0.22;
        let mist = |share: f32| {
            std::array::from_fn(|cold| {
                let cold = if cold == 255 - OWN as usize { ((1.0 - THIRD.air) * 255.0) as usize } else { cold };
                let amount = morning * share + (cold as i32 - 120).max(0) as f32 / 135.0 * 0.5;
                if amount < 0.03 { 0.0 } else { amount }
            })
        };
        Painter {
            ground,
            noise,
            clock: view.clock as i32,
            minute: view.minute,
            rain: view.rain,
            breath: (view.clock as f32 / 900.0).sin() * 3.0,
            waters: water(view.minute, view.rain),
            moon: None,
            night: (hour.dark * 256.0) as i32,
            hour,
            mist: [mist(0.7), mist(1.5)],
            cloudy: hour.cloud_shadow() > 0,
        }
    }

    /// At the lake the moon lies in the water.
    pub fn with_moon(mut self, view: &View) -> Self {
        self.moon = Some(Moon::of(view));
        self
    }

    /// Paints ground and water of a row from the world position on.
    pub fn colors(&self, x0: i32, y: i32, color: &mut [u32]) {
        let from = (y * self.ground.w + x0) as usize;
        let land = &self.ground.land[from..][..color.len()];
        let depth = &self.ground.depth[from..][..color.len()];
        let warm = &self.ground.warm[from..][..color.len()];
        for (n, out) in color.iter_mut().enumerate() {
            *out = if land[n] >= OPAQUE {
                land[n]
            } else if land[n] == FALLS && depth[n] > 0 {
                self.falling(x0 + n as i32, y, depth[n] as i32, warm[n] as i32)
            } else if depth[n] > 0 {
                self.water(x0 + n as i32, y, depth[n] as i32, warm[n] as i32, land[n] == SHADED)
            } else {
                0
            };
        }
    }

    /// Works out what lies over the same row.
    fn veils(&self, x0: i32, y: i32, mist: &mut [u8], tone: &mut [u8], air: &mut [u8]) {
        let from = (y * self.ground.w + x0) as usize;
        let land = &self.ground.land[from..][..mist.len()];
        let depth = &self.ground.depth[from..][..mist.len()];
        let warm = &self.ground.warm[from..][..mist.len()];
        let drift = self.clock / 240;
        for (n, mist) in mist.iter_mut().enumerate() {
            let x = x0 + n as i32;
            let warm = warm[n] as i32;
            let amount = self.mist[(depth[n] > 0) as usize][(255 - warm) as usize & 255];
            let sky = land[n] < OPAQUE && depth[n] == 0;
            *mist = if amount > 0.0 && !sky {
                let n = tex(&self.noise.clouds, (x + drift + y / 2) / 2, y - x / 5) + (bayer(x, y) - 8) / 2;
                let thick = ((n - 100).max(0) / 9 * 9) as f32;
                ((thick * amount) as i32).min(150) as u8
            } else {
                0
            };
            tone[n] = self.tone(x, y, warm);
            air[n] = air_at(self.noise, self.clock, x, y, warm);
        }
    }

    /// Which light of `Tones` falls on a point.
    fn tone(&self, x: i32, y: i32, warm: i32) -> u8 {
        let dither = bayer(x, y) - 8;
        let side = side(warm, dither) as u8;
        if !self.cloudy {
            return side;
        }
        // Shadows of clouds. Slanted, or the edges of the noise show as
        // upright lines.
        let drift = self.clock / 150;
        let n = (tex(&self.noise.clouds, (x * 2 + y + drift) / 11, (y * 3 - x + drift / 2) / 14)
            + tex(&self.noise.clouds, (x - y * 2 + drift / 2) / 6 + 71, (y + x) / 5 + 23))
            / 2;
        side + if n + dither / 3 > 136 { SIDES as u8 } else { 0 }
    }

    /// Water that falls through the sky, in long threads that turn white.
    fn falling(&self, x: i32, y: i32, fallen: i32, warm: i32) -> u32 {
        let dither = bayer(x, y) - 8;
        let down = y - self.clock / 20;
        let threads = tex(&self.noise.waves, x * 7, down / 3) * 2 + tex(&self.noise.clouds, x * 9 + 40, down / 2);
        let tones = &self.waters[water_step(warm, 0)];
        let level = threads / 3 + dither + fallen * 48 / FALLEN as i32;
        let color = tones[match level { ..=108 => 2, ..=140 => 1, _ => 0 }];
        // It breaks at the edge, and below it is more and more mist.
        let white = if fallen == 1 { 120 } else { fallen * 130 / FALLEN as i32 };
        OPAQUE | mix(color, FOAM, white)
    }

    fn water(&self, x: i32, y: i32, depth: i32, warm: i32, shaded: bool) -> u32 {
        let t = self.clock;
        let (slow, fast, down) = (t / 210, t / 150, t / 500);
        let dither = bayer(x, y) - 8;
        // Slow marbled currents, like ink in water.
        let a = tex(&self.noise.clouds, x + slow, y * 2 + down);
        let b = tex(&self.noise.waves, (x - fast + y / 3) / 2 + 37, y - down);
        let current = a * 5 + b * 2 + depth * 2;
        let band = current / 170;
        let tones = &self.waters[water_step(warm, dither)];
        // Everything that shines on the water is as warm as the air there.
        let feels = if warm == OWN as i32 { 200 } else { warm };
        let level = depth + (b - 128) / 7 + dither / 2;
        let mut color = tones[match level {
            ..=22 => 0,
            ..=54 => 1,
            ..=98 => 2,
            ..=144 => 3,
            ..=206 => 4,
            _ => 5,
        }];
        if band % 2 == 0 {
            color = shade(color, 107);
        }
        // A shimmer of oil in wide patches.
        let sheen = tex(&self.noise.clouds, (x + y) / 3 + down * 2, (y - x / 2) / 2 + 40) - 128;
        if sheen > 0 {
            let oil = mix(0x74E0CE, 0xF9A9C4, (feels * 2 - 128).clamp(0, 256));
            color = mix(color, oil, sheen);
        }
        let mut shining = 0;
        if warm == OWN as i32 && depth > HEART {
            (color, shining) = self.heart(x, y, depth - HEART, (a, b), color);
        }

        // The moon lies deep below, bent by the waves above it.
        if (x - MOON.0).abs() < MOON.2 + 20
            && (y - MOON.1).abs() < MOON.2 + 20
            && let Some((light, strength)) = self.moon.as_ref().and_then(|m| m.at(x + (b - 128) / 14, y + (a - 128) / 18))
        {
            color = mix(color, light, strength);
            shining = strength * self.night / 256;
        }

        // Foam that comes and goes along the shore, and glows at night.
        if depth < 24 {
            let foam = depth as f32 - 7.0 - self.breath - (b - 128) as f32 / 14.0;
            if depth < 5 || (0.0..3.4).contains(&foam) {
                color = mix(color, FOAM, if depth < 5 { 190 } else { 120 });
                shining = shining.max(self.night * 150 / 256);
            }
        }
        if shaded {
            color = shade(color, 70);
        }
        if shining > 0 {
            let dark = lit_by(color, self.hour.at(warm));
            let tint = if feels > 128 { 0xFFC2DE } else { 0x8CF6F0 };
            LIT | mix(dark, mix(color, tint, 90), shining)
        } else {
            OPAQUE | color
        }
    }
}

impl Painter<'_> {
    /// The heart of the harbour lake is a deep blue. Wide soft lights drift over
    /// it, and far below something sparkles now and then. Returns the colour and
    /// how much it shines by itself.
    fn heart(&self, x: i32, y: i32, inside: i32, (a, b): (i32, i32), color: u32) -> (u32, i32) {
        let t = self.clock;
        let dither = bayer(x, y) - 8;
        let color = mix(color, 0x15173F, (inside * 4).min(158));
        let near = inside.min(24);
        let other = tex(&self.noise.clouds, x * 2 / 3 - t / 260 + 90, y + y / 2 + t / 420);
        let level = ((a + other + b / 4 - 300 + dither * 2) / 15).clamp(0, 3) * near / 8;
        let mut lit = (mix(color, 0x5CC3CC, level * 5), self.night * level / 60);
        let r = hash(x, y, 154) as i32 & 0xFF_FFFF;
        if r % 149 == 0 {
            let strong = ((t as f32 / (900.0 + (r / 149 % 900) as f32) + r as f32 * 0.001).sin() * 1.7 - 0.7).max(0.0);
            let strong = (strong * near as f32 * 9.0) as i32;
            lit = (mix(lit.0, [0xBFF6EE, 0xFFE3B8][(r >> 18) as usize & 1], strong), lit.1.max(self.night * strong / 256));
        }
        lit
    }
}

/// The light of the hour for every value `Painter::tone` gives.
pub type Tones = [Bgr; SIDES * 2];

pub fn tones(hour: &Hour) -> Tones {
    let less = hour.cloud_shadow();
    std::array::from_fn(|n| {
        let [r, g, b] = hour.at(of_side(n % SIDES));
        let less = if n < SIDES { 0 } else { less };
        [b - less / 2, g - less, r - less, 0].map(|c| c as i16)
    })
}

/// A piece of the world that is kept. A point of the world always has the
/// same place in it, whatever the camera does: its coordinates go around.
pub struct Backdrop {
    w: i32,
    h: i32,
    /// World position of the top left corner, `None` when nothing is painted.
    corner: Option<(i32, i32)>,
    /// Clock, minute and rain when it was last painted.
    moment: (i32, f32, f32),
    /// The rows where the next bands of water and of light begin.
    next: [i32; 2],
    /// Parts of the world that look different now.
    stale: Vec<[i32; 4]>,
    /// Colours of ground and water, 0 where there is only sky.
    color: Vec<u32>,
    mist: Vec<u8>,
    tone: Vec<u8>,
    /// Beams of light and mist of the atmosphere, see `air_at`.
    air: Vec<u8>,
}

impl Backdrop {
    pub fn new(w: i32, h: i32) -> Self {
        let size = (w * h) as usize;
        Backdrop { w, h, corner: None, moment: (0, 0.0, 0.0), next: [0; 2], stale: Vec::new(), color: vec![0; size], mist: vec![0; size], tone: vec![0; size], air: vec![0; size] }
    }

    /// These pixels of the ground have changed: left, top, right, bottom.
    pub fn forget(&mut self, area: [i32; 4]) {
        self.stale.push(area);
    }

    pub fn forget_all(&mut self) {
        self.corner = None;
    }

    /// Paints what came into view and what has changed, and renews a band.
    pub fn follow(&mut self, cam: (i32, i32), painter: &Painter) {
        let (w, h) = (self.w, self.h);
        let (clock, minute, rain) = std::mem::replace(&mut self.moment, (painter.clock, painter.minute, painter.rain));
        // After a break, such as a tab in the background, nothing fits anymore.
        if (painter.clock - clock).abs() > 700 || (painter.minute - minute).abs() > 2.0 || (painter.rain - rain).abs() > 0.2 {
            self.corner = None;
        }
        let stale = std::mem::take(&mut self.stale);
        let old = self.corner.replace(cam);
        let Some(old) = old.filter(|o| (o.0 - cam.0).abs() < w && (o.1 - cam.1).abs() < h) else {
            (cam.1..cam.1 + h).for_each(|y| self.fill(cam.0, cam.0 + w, y, painter, [true; 2]));
            return;
        };
        for y in cam.1..cam.1 + h {
            if y < old.1 || y >= old.1 + h {
                self.fill(cam.0, cam.0 + w, y, painter, [true; 2]);
            } else {
                self.fill(cam.0, old.0, y, painter, [true; 2]);
                self.fill(old.0 + w, cam.0 + w, y, painter, [true; 2]);
            }
        }
        for [left, top, right, bottom] in stale {
            for y in top.max(cam.1)..bottom.min(cam.1 + h) {
                self.fill(left.max(cam.0), right.min(cam.0 + w), y, painter, [true; 2]);
            }
        }
        for (n, time) in RENEWED_IN.into_iter().enumerate() {
            let from = self.next[n];
            // After a late picture the water catches up slowly: the next one
            // must not be late as well.
            let to = from + h * (painter.clock - clock).abs().min(34) / time + 1;
            for row in from..to.min(h) {
                self.fill(cam.0, cam.0 + w, cam.1 + (row - cam.1).rem_euclid(h), painter, [n == 0, n == 1]);
            }
            self.next[n] = if to >= h { 0 } else { to };
        }
    }

    /// Paints a piece of a row: the colours, what lies over them, or both.
    fn fill(&mut self, mut x: i32, end: i32, y: i32, painter: &Painter, [colors, veils]: [bool; 2]) {
        while x < end {
            let col = x.rem_euclid(self.w);
            let long = (end - x).min(self.w - col);
            let from = (y.rem_euclid(self.h) * self.w + col) as usize;
            let to = from + long as usize;
            if colors {
                painter.colors(x, y, &mut self.color[from..to]);
            }
            if veils {
                painter.veils(x, y, &mut self.mist[from..to], &mut self.tone[from..to], &mut self.air[from..to]);
            }
            x += long;
        }
    }

    /// Where the two parts of a row of the screen are kept.
    fn parts(&self, y: i32) -> [std::ops::Range<usize>; 2] {
        let (left, _) = self.corner.unwrap_or_default();
        let row = (y.rem_euclid(self.h) * self.w) as usize;
        let split = row + left.rem_euclid(self.w) as usize;
        [split..row + self.w as usize, row..split]
    }

    /// Copies a row of the world onto a row of the screen.
    pub fn copy_colors(&self, y: i32, to: &mut [u32]) {
        let [a, b] = self.parts(y);
        let (left, right) = to.split_at_mut(a.len());
        left.copy_from_slice(&self.color[a]);
        right.copy_from_slice(&self.color[b]);
    }

    /// Strength of the mist along a row, from left to right.
    pub fn mist(&self, y: i32) -> [&[u8]; 2] {
        self.parts(y).map(|part| &self.mist[part])
    }

    /// Numbers of the light along a row, from left to right.
    pub fn tone(&self, y: i32) -> [&[u8]; 2] {
        self.parts(y).map(|part| &self.tone[part])
    }

    pub fn air(&self, y: i32) -> [&[u8]; 2] {
        self.parts(y).map(|part| &self.air[part])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pup_shared::map::Map;

    #[test]
    fn what_is_kept_is_what_would_be_painted() {
        let (ground, noise) = (Ground::paint(&Map::lake()), Textures::new());
        let view = View {
            corner: (0, 0), clock: 41_300, now_ms: 1_795_400_300_000, minute: 1300.0, rain: 0.5, me: None, mark: None, deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader: None
        };
        let hour = Hour::of(&view);
        let painter = Painter::new(&ground, &noise, &view, &hour).with_moon(&view);
        let (w, h) = (90, 70);
        let mut kept = Backdrop::new(w, h);
        // Steps in all directions, one of them farther than the screen is wide.
        for cam in [(700, 964), (703, 962), (690, 984), (690, 985), (1540, 1120), (1541, 1080), (1240, 60)] {
            kept.follow(cam, &painter);
            let mut fresh = Backdrop::new(w, h);
            fresh.follow(cam, &painter);
            for y in cam.1..cam.1 + h {
                let read = |b: &Backdrop| {
                    let mut row = vec![0; w as usize];
                    b.copy_colors(y, &mut row);
                    (row, b.mist(y).concat(), b.tone(y).concat(), b.air(y).concat())
                };
                assert_eq!(read(&kept), read(&fresh), "row {y} at {cam:?}");
            }
        }
    }
}
