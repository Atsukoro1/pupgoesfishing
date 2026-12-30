//! Draws one frame of the world: the sky below, ground, moving water,
//! everything standing on it from back to front, weather and creatures, and
//! finally the light of the hour.

use crate::art_props::{self, FALL, SLEEPER_CHIMNEY, SLEEPER_NOSE, Sprite, watcher_eye};
use crate::art_pup;
use crate::art_toys;
use crate::canvas::{Canvas, LIT, OPAQUE, bayer, mix, shade};
use crate::ground::{Ground, SHADED, WORLD_H, WORLD_W};
use crate::light::{WATER_STEPS, around, daylight, lit_by, sky, water};
use pup_shared::map::{H, Map, Prop, TILE, Tile, W, hash, noise};
use pup_shared::rules;

/// A pup as it appears this frame.
pub struct PupView<'a> {
    pub x: i32,
    pub y: i32,
    pub art: &'a Canvas,
    pub sitting: bool,
    pub line: Option<LineView>,
    /// Number of the emote shown over the head.
    pub emote: Option<u8>,
    pub prize: Option<Prize<'a>>,
    /// Breathing out: head and shoulders sink by a pixel.
    pub exhaling: bool,
}

/// A fish that jumps out of the water and is held up.
#[derive(Clone, Copy)]
pub struct Prize<'a> {
    pub art: &'a Canvas,
    /// Seconds since it was caught, and how long it is shown.
    pub age: f32,
    pub lasts: f32,
    /// Where it left the water.
    pub from: Option<(i32, i32)>,
}

/// A toy as it appears this frame.
pub struct ToyView {
    pub x: i32,
    pub y: i32,
    pub art: Canvas,
    /// Pixels above the ground.
    pub lift: i32,
    /// Half the width of its shadow.
    pub shadow: i32,
    /// Notes rise from it.
    pub music: bool,
}

/// Whoever and whatever moves about, for drawing from back to front.
#[derive(Clone, Copy)]
enum Mover<'a> {
    Pup(&'a PupView<'a>),
    Toy(&'a ToyView),
}

impl Mover<'_> {
    fn y(&self) -> i32 {
        match self {
            Mover::Pup(p) => p.y,
            Mover::Toy(t) => t.y,
        }
    }
}

/// Seconds until a cast lands on the water, and until a fish is in the hand.
const FLIGHT: f32 = 0.42;
const JUMP: f32 = 0.5;

#[derive(Clone, Copy)]
pub struct LineView {
    pub bobber: (i32, i32),
    /// Rod, handle and bobber colours.
    pub colors: [u32; 3],
    pub biting: bool,
    /// Seconds since the cast began.
    pub age: f32,
}

pub struct View {
    /// World position of the middle of the screen.
    pub centre: (i32, i32),
    /// Runs on for animation, in milliseconds.
    pub clock: u32,
    /// Unix time in milliseconds, for what everybody sees at the same moment.
    pub now_ms: u64,
    /// Minute of the day at the lake.
    pub minute: f32,
    /// 0.0 dry to 1.0 raining, so that rain can fade in.
    pub rain: f32,
    /// The player's own feet; trees in front of them turn see-through.
    pub me: Option<(i32, i32)>,
    /// Where the player clicked to walk, and how far the mark has faded.
    pub mark: Option<((i32, i32), f32)>,
}

struct Light {
    x: i32,
    y: i32,
    radius: i32,
    color: [i32; 3],
}

/// Something that never moves from its place.
struct Standing {
    sprite: usize,
    kind: Option<Prop>,
    look: usize,
    flip: bool,
    x: i32,
    y: i32,
}

impl Standing {
    /// Things to sit on are drawn before whoever sits on them.
    fn front(&self) -> i32 {
        match self.kind {
            Some(Prop::Cushion) => self.y - 14,
            Some(Prop::MoonBench) => self.y - 16,
            _ => self.y,
        }
    }
}

/// The light at one moment, for the cold and the warm side.
struct Hour {
    cold: [i32; 3],
    warm: [i32; 3],
    /// 0.0 by day to 1.0 in the middle of the night.
    dark: f32,
}

const TEX: i32 = 128;
/// The moon that lies in the lake.
const MOON: (i32, i32, i32) = (780, 574, 92);
/// The whale carries a light of its own, a little dimmer than the day.
const GHOST: [i32; 3] = [226, 232, 256];
const WHALE_EVERY_MS: u64 = 9 * 60 * 1000;
const WHALE_TAKES_MS: u64 = 150 * 1000;

pub struct Scene {
    pub map: Map,
    pub frame: Canvas,
    ground: Ground,
    sprites: Vec<Sprite>,
    /// Sorted by y.
    standing: Vec<Standing>,
    lilies: Vec<Canvas>,
    floating: Vec<(usize, i32, i32)>,
    whale: Canvas,
    lamps: Vec<Light>,
    fires: Vec<(i32, i32)>,
    sleeper: (i32, i32),
    /// Soft noise that repeats every `TEX` pixels, for waves, clouds and fog.
    waves: Vec<u8>,
    clouds: Vec<u8>,
    glow: Vec<[i32; 3]>,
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

fn blended(parts: &[(i32, i32, u32, f32)]) -> Vec<u8> {
    let layers: Vec<_> =
        parts.iter().map(|&(w, h, seed, share)| (tiling_noise(w, h, seed), share)).collect();
    (0..(TEX * TEX) as usize)
        .map(|i| (layers.iter().map(|(l, share)| l[i] * share).sum::<f32>() * 255.0) as u8)
        .collect()
}

fn tex(t: &[u8], x: i32, y: i32) -> i32 {
    t[((y & (TEX - 1)) * TEX + (x & (TEX - 1))) as usize] as i32
}

const FOAM: u32 = 0xF4FBF6;

impl Scene {
    pub fn new(width: i32, height: i32) -> Self {
        let map = Map::lake();
        let ground = Ground::paint(&map);
        const KINDS: [Prop; 23] = [
            Prop::CloudTree, Prop::Bush, Prop::Willow, Prop::BoneTree, Prop::Mushroom, Prop::Spiral, Prop::Tuft,
            Prop::Rock, Prop::Crystal, Prop::Watcher, Prop::Rib, Prop::Skull, Prop::Lantern, Prop::Sign,
            Prop::Fire, Prop::Cushion, Prop::MoonBench, Prop::PaperBoat, Prop::Door, Prop::Stairs,
            Prop::MoonTree, Prop::Sleeper, Prop::Islet,
        ];
        let mut sprites: Vec<Sprite> = Vec::new();
        let first: Vec<usize> = KINDS
            .iter()
            .map(|&kind| {
                sprites.extend((0..art_props::looks(kind)).map(|look| art_props::draw(kind, look)));
                sprites.len() - art_props::looks(kind)
            })
            .collect();
        let first_reed = sprites.len();
        const REEDS: usize = 4;
        sprites.extend((0..REEDS).map(art_props::reeds));

        let mut standing = Vec::new();
        let (mut lamps, mut fires, mut sleeper) = (Vec::new(), Vec::new(), (0, 0));
        for o in &map.objects {
            let look = o.look as usize % art_props::looks(o.kind);
            let kind = KINDS.iter().position(|k| *k == o.kind).unwrap_or(0);
            let sprite = first[kind] + look;
            standing.push(Standing { sprite, kind: Some(o.kind), look, flip: o.flip, x: o.x, y: o.y });
            let (colour, size) = (look / 3, look as i32 % 3);
            let mut light = |dx: i32, up: i32, radius: i32, color: [i32; 3]| {
                let dx = if o.flip { -dx } else { dx };
                lamps.push(Light { x: o.x + dx, y: o.y - up, radius, color });
            };
            match o.kind {
                Prop::Lantern => light(0, 30, 80, [[256, 170, 84], [256, 146, 150], [84, 186, 270], [160, 130, 280]][look]),
                Prop::Sleeper => {
                    sleeper = (o.x, o.y);
                    light(-3, 14, 56, [256, 176, 84]);
                    light(41, 14, 60, [256, 176, 84]);
                }
                Prop::Mushroom => {
                    let color = if colour == 2 { [210, 130, 200] } else { [230, 160, 90] };
                    light(0, [10, 30, 44][size as usize], [22, 42, 86][size as usize], color);
                }
                Prop::Crystal => light(0, 12 + size * 14, 28 + size * 24, [[60, 140, 200], [130, 96, 210]][colour]),
                Prop::BoneTree => light(0, 34 + size * 24, 30 + size * 20, [50, 110, 140]),
                Prop::Spiral => {
                    let color = if colour == 4 { [70, 120, 180] } else { [170, 150, 80] };
                    light(2, 40 + size * 20, 30 + size * 12, color);
                }
                Prop::Willow => light(0, 40, 72, [170, 150, 80]),
                Prop::MoonTree => light(0, 74, 150, [230, 196, 250]),
                Prop::MoonBench => light(0, 12, 46, [210, 170, 90]),
                Prop::Door => light(0, 26, 64, [230, 120, 170]),
                Prop::Stairs => light(48, 34, 70, [90, 170, 220]),
                Prop::Skull => light(3, 22, 40, [70, 110, 200]),
                Prop::PaperBoat => light(28, 32, 48, [240, 180, 90]),
                Prop::Fire => fires.push((o.x, o.y)),
                _ => {}
            }
        }

        let mut floating = Vec::new();
        for ty in 0..H {
            for tx in 0..W {
                let r = hash(tx, ty, 93);
                let (x, y) = (tx * TILE, ty * TILE);
                let clear = (-1..=1).all(|d| map.tile(tx, ty + d).is_water())
                    && (-1..=2).all(|d| map.tile(tx + d, ty).is_water());
                let warm = ground.warm[(y * WORLD_W + x) as usize] > 128;
                let pick = (r / 7) as usize % 4 + if warm { 0 } else { 4 };
                match map.tile(tx, ty) {
                    Tile::Reeds => {
                        // Reeds stand together in clumps.
                        let thick = noise(tx, ty, 3, 99);
                        for k in 0..if thick > 0.56 { 2 } else { (thick > 0.4) as i32 } {
                            let jump = hash(tx, ty + k * 100, 94) as i32 & 0xFFFF;
                            let v = (jump / 200) as usize % REEDS;
                            standing.push(Standing {
                                sprite: first_reed + v,
                                kind: None,
                                look: v,
                                flip: jump % 2 == 0,
                                x: x + 2 + jump % 12,
                                y: y + 6 + jump / 16 % 10,
                            });
                        }
                        if clear && r % 6 == 0 {
                            floating.push((pick, x, y));
                        }
                    }
                    // Pads and ice drift together in fields, with open water between.
                    Tile::Shallow | Tile::Deep if clear => {
                        let field = noise(tx, ty, 7, 98) > if warm { 0.7 } else { 0.62 };
                        let over_moon = (x - MOON.0).pow(2) + (y - MOON.1).pow(2) < (MOON.2 + 14).pow(2);
                        if field && !over_moon && r % if warm { 4 } else { 3 } == 0 {
                            floating.push((pick, x + r as i32 / 32 % 9 - 4, y + r as i32 / 512 % 9 - 4));
                        }
                    }
                    _ => {}
                }
            }
        }
        standing.sort_by_key(|s| (s.front(), s.x));

        Scene {
            map,
            frame: Canvas::new(width, height),
            ground,
            sprites,
            standing,
            lilies: (0..8).map(art_props::lily).collect(),
            floating,
            whale: art_props::whale(),
            lamps,
            fires,
            sleeper,
            waves: blended(&[(32, 16, 1, 0.6), (16, 8, 2, 0.4)]),
            clouds: blended(&[(64, 64, 3, 0.55), (32, 32, 4, 0.3), (16, 16, 5, 0.15)]),
            glow: vec![[0; 3]; (width * height) as usize],
        }
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        self.frame = Canvas::new(width, height);
        self.glow = vec![[0; 3]; (width * height) as usize];
    }

    /// How warm a place is, how near the fire and how near the star whale,
    /// from 0.0 to 1.0. The music follows these.
    pub fn surroundings(&self, (x, y): (i32, i32), now_ms: u64) -> [f32; 3] {
        let near = |px: i32, py: i32, reach: f32| (1.0 - ((px - x) as f32).hypot((py - y) as f32) / reach).max(0.0);
        let i = y.clamp(0, WORLD_H - 1) * WORLD_W + x.clamp(0, WORLD_W - 1);
        [
            self.ground.warm[i as usize] as f32 / 255.0,
            self.fires.iter().map(|f| near(f.0, f.1, 230.0)).fold(0.0, f32::max),
            Self::whale_at(now_ms).map_or(0.0, |w| near(w.0, w.1, 900.0)),
        ]
    }

    /// World position of the top left corner of the screen.
    pub fn camera(&self, centre: (i32, i32)) -> (i32, i32) {
        let fit = |c: i32, view: i32, world: i32| (c - view / 2).clamp(0, (world - view).max(0));
        (fit(centre.0, self.frame.w, WORLD_W), fit(centre.1, self.frame.h, WORLD_H))
    }

    pub fn render(&mut self, view: &View, pups: &[PupView], toys: &[ToyView]) {
        let cam = self.camera(view.centre);
        let hour = Hour::of(view);
        self.draw_ground(cam, view, &hour);
        self.draw_fish_shadows(cam, view.clock, &hour);
        self.draw_glints(cam, view.clock, &hour);
        self.draw_floating(cam, view.clock);
        self.draw_ripples(cam, view, pups);
        self.draw_mark(cam, view);
        self.draw_whale(cam, view, true);
        self.draw_standing(cam, view, pups, toys);
        self.draw_whale(cam, view, false);
        self.draw_smoke(cam, view.clock);
        self.draw_fog(cam, view, &hour);
        self.draw_jellies(cam, view.clock);
        self.draw_drifting(cam, view);
        self.light_up(cam, view, &hour, pups, toys);
        self.draw_rain(cam, view);
        self.draw_notes(cam, view, toys);
        self.draw_overhead(cam, view, pups);
    }

    fn draw_ground(&mut self, cam: (i32, i32), view: &View, hour: &Hour) {
        let t = view.clock as i32;
        let (slow, fast, down) = (t / 210, t / 150, t / 500);
        let breath = (t as f32 / 900.0).sin() * 3.0;
        let waters = water(view.minute, view.rain);
        let heavens = sky(view.minute);
        let moon = Moon::of(view);
        let night = (hour.dark * 256.0) as i32;
        for sy in 0..self.frame.h {
            let y = sy + cam.1;
            for sx in 0..self.frame.w {
                let x = sx + cam.0;
                let i = (y * WORLD_W + x) as usize;
                let land = self.ground.land[i];
                if land >= OPAQUE {
                    self.frame.px[(sy * self.frame.w + sx) as usize] = land;
                    continue;
                }
                let depth = self.ground.depth[i] as i32;
                if depth == 0 {
                    let color = self.sky_at(sx + cam.0 * 3 / 5, sy + cam.1 * 3 / 5, t, &heavens, night);
                    self.frame.glow(sx, sy, color);
                    continue;
                }

                // Slow marbled currents, like ink in water.
                let a = tex(&self.clouds, x + slow, y * 2 + down);
                let b = tex(&self.waves, (x - fast + y / 3) / 2 + 37, y - down);
                let current = a * 5 + b * 2 + depth * 2;
                let band = current / 170;
                let warm = self.ground.warm[i] as i32;
                let step = (warm * (WATER_STEPS as i32 - 1) + (bayer(x, y) - 8) * 12 + 128) / 255;
                let tones = &waters[step.clamp(0, WATER_STEPS as i32 - 1) as usize];
                let level = depth + (b - 128) / 7 + (bayer(x, y) - 8) / 2;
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
                let sheen = tex(&self.clouds, (x + y) / 3 + down * 2, (y - x / 2) / 2 + 40) - 128;
                if sheen > 0 {
                    let oil = mix(0x74E0CE, 0xF9A9C4, (warm * 2 - 128).clamp(0, 256));
                    color = mix(color, oil, sheen);
                }
                let mut shining = 0;

                // The moon lies deep below, bent by the waves above it.
                if let Some((light, strength)) = moon.at(x + (b - 128) / 14, y + (a - 128) / 18) {
                    color = mix(color, light, strength);
                    shining = shining.max(strength * night / 256);
                }

                // Foam that comes and goes along the shore, and glows at night.
                let foam = depth as f32 - 7.0 - breath - (b - 128) as f32 / 14.0;
                if depth < 5 || (0.0..3.4).contains(&foam) {
                    color = mix(color, FOAM, if depth < 5 { 190 } else { 120 });
                    shining = shining.max(night * 150 / 256);
                }
                if land == SHADED {
                    color = shade(color, 70);
                }
                if shining > 0 {
                    let dark = lit_by(color, hour.at(warm));
                    let tint = if warm > 128 { 0xFFC2DE } else { 0x8CF6F0 };
                    self.frame.glow(sx, sy, mix(dark, mix(color, tint, 90), shining));
                } else {
                    self.frame.set(sx, sy, color);
                }
            }
        }
    }

    /// Clouds and stars far below the island. They move less than the ground
    /// when the camera moves, which makes the island float.
    fn sky_at(&self, x: i32, y: i32, t: i32, tones: &[u32; 5], night: i32) -> u32 {
        let r = hash(x, y, 95);
        if night > 60 && r % 330 == 0 {
            let twinkle = (t as f32 / 600.0 + (r >> 12) as f32).sin() > -0.4;
            return if twinkle { [0xFFFFFF, 0xCFE0FF, 0xFFE3F2][(r >> 20) as usize % 3] } else { tones[4] };
        }
        let drift = t / 420;
        let a = tex(&self.clouds, (x + drift + y / 3) / 2, y - x / 4);
        let b = tex(&self.clouds, (x - y / 2) / 4 + 50, (y + x / 5) / 2 - drift / 2);
        let v = a * 3 + b * 4;
        let level = (v - 480) as f32 / 170.0 + (bayer(x, y) - 8) as f32 / 40.0;
        tones[(level.max(0.0) as usize).min(4)]
    }

    fn water_depth(&self, x: i32, y: i32) -> u8 {
        let inside = (0..WORLD_W).contains(&x) && (0..WORLD_H).contains(&y);
        if inside { self.ground.depth[(y * WORLD_W + x) as usize] } else { 0 }
    }

    fn is_warm(&self, x: i32, y: i32) -> bool {
        let (x, y) = (x.clamp(0, WORLD_W - 1), y.clamp(0, WORLD_H - 1));
        self.ground.warm[(y * WORLD_W + x) as usize] > 128
    }

    /// Fish gliding under the surface: dark by day, softly glowing at night.
    fn draw_fish_shadows(&mut self, cam: (i32, i32), clock: u32, hour: &Hour) {
        for n in 0..46 {
            let part = |k: i32| hash(n, k, 96) as f32 / u32::MAX as f32;
            let home = (260.0 + part(1) * 1000.0, 270.0 + part(2) * 520.0);
            let t = clock as f32 / (5200.0 + part(3) * 5000.0) + part(4) * 9.0;
            let (rx, ry) = (40.0 + part(5) * 70.0, 14.0 + part(6) * 26.0);
            let (x, y) = (home.0 + t.sin() * rx, home.1 + (t * 1.7).cos() * ry);
            let (vx, vy) = (t.cos() * rx, -(t * 1.7).sin() * 1.7 * ry);
            let speed = (vx * vx + vy * vy).sqrt().max(0.01);
            let (ux, uy) = (vx / speed, vy / speed);
            // A few are far too big for this lake.
            let half = if n % 15 == 0 { 17 } else { 4 + (part(7) * 6.0) as i32 };
            let wiggle = (clock as f32 / if half > 12 { 420.0 } else { 160.0 } + part(8) * 6.0).sin();
            let tint = [0x9FF3E4, 0xF7B8DC, 0xBFC2FF][n as usize % 3];
            let reach = half * 3 / 2 + 2;
            for py in y as i32 - reach..=y as i32 + reach {
                for px in x as i32 - reach..=x as i32 + reach {
                    // Position along the body from the nose back, and across it.
                    let (dx, dy) = (px as f32 - x, py as f32 - y);
                    let along = -(dx * ux + dy * uy) / half as f32;
                    let across = dy * ux - dx * uy - wiggle * (along + 1.0) * 0.12 * half as f32;
                    let thick = match along {
                        a if a.abs() <= 1.0 => (1.0 - a * a).sqrt() * half as f32 * 0.34 + 0.3,
                        a if (1.0..1.5).contains(&a) => (a - 0.9) * half as f32 * 0.7,
                        _ => 0.0,
                    };
                    let (fx, fy) = (px - cam.0, py - cam.1);
                    if across.abs() < thick && self.water_depth(px, py) > 40 && self.frame.solid(fx, fy) {
                        if hour.dark > 0.35 {
                            let under = self.frame.get(fx, fy);
                            let base = if under < OPAQUE { under } else { lit_by(under, hour.cold) };
                            self.frame.glow(fx, fy, mix(base & 0xFF_FFFF, tint, (hour.dark * 92.0) as i32));
                        } else {
                            self.frame.blend(fx, fy, 0x2A2560, 66);
                        }
                    }
                }
            }
        }
    }

    /// Light on the waves: short flat strokes that grow and shrink again, in
    /// drifting groups with calm water between them.
    fn draw_glints(&mut self, cam: (i32, i32), clock: u32, hour: &Hour) {
        const CELL: (i32, i32) = (19, 7);
        let t = clock as i32;
        let night = (hour.dark * 150.0) as i32;
        for gy in cam.1 / CELL.1 - 1..=(cam.1 + self.frame.h) / CELL.1 + 1 {
            for gx in cam.0 / CELL.0 - 1..=(cam.0 + self.frame.w) / CELL.0 + 1 {
                let r = hash(gx, gy, 110) as i32 & 0xFF_FFFF;
                let life = 2600 + r % 2400;
                let (turn, age) = ((t + r) / life, (t + r) % life);
                let r = hash(gx + turn * 57, gy, 111) as i32 & 0xFF_FFFF;
                let group = tex(&self.clouds, gx * 7 + t / 900, gy * 5 - t / 1400);
                if group < 122 + r % 30 {
                    continue;
                }
                let swell = (age as f32 / life as f32 * std::f32::consts::PI).sin();
                let half = (swell * (2 + r / 32 % 6) as f32).round() as i32;
                let x = gx * CELL.0 + r / 512 % CELL.0 + age / 700;
                let y = gy * CELL.1 + r / 16_384 % CELL.1;
                // A second stroke hangs under one end of the first.
                let under = if r & 1 == 0 { 1..=half + 1 } else { -half - 1..=-1 };
                let strokes = (-half..=half).map(|dx| (dx, 0, 116)).chain(under.map(|dx| (dx, 1, 58)));
                for (dx, dy, strength) in strokes {
                    let (px, py) = (x + dx, y + dy);
                    let (fx, fy) = (px - cam.0, py - cam.1);
                    let open = self.water_depth(px, py) > 20
                        && self.ground.land[(py * WORLD_W + px) as usize] != SHADED;
                    if half == 0 || !open || !self.frame.solid(fx, fy) {
                        continue;
                    }
                    let under = self.frame.get(fx, fy);
                    let lit = mix(under & 0xFF_FFFF, FOAM, strength);
                    if under < OPAQUE || night > 0 {
                        let tint = if self.is_warm(px, py) { 0xFFD2E4 } else { 0xA6F4F2 };
                        let base = if under < OPAQUE { under } else { lit_by(lit, hour.at(self.ground.warm[(py * WORLD_W + px) as usize] as i32)) };
                        self.frame.glow(fx, fy, mix(base & 0xFF_FFFF, tint, night * strength / 116));
                    } else {
                        self.frame.set(fx, fy, lit);
                    }
                }
            }
        }
    }

    fn draw_floating(&mut self, cam: (i32, i32), clock: u32) {
        for &(kind, x, y) in &self.floating {
            let drift = ((clock as f32 / 1700.0 + x as f32).sin() * 1.3).round() as i32;
            self.frame.draw(&self.lilies[kind], x - cam.0 + drift - 6, y - cam.1 - 4, false);
        }
    }

    fn ring(&mut self, cam: (i32, i32), x: i32, y: i32, radius: f32, strength: i32) {
        let steps = (radius * 7.0) as i32 + 6;
        for i in 0..steps {
            let angle = i as f32 / steps as f32 * std::f32::consts::TAU;
            let px = x + (angle.cos() * radius).round() as i32;
            let py = y + (angle.sin() * radius * 0.5).round() as i32;
            if self.water_depth(px, py) > 0 {
                self.frame.blend(px - cam.0, py - cam.1, FOAM, strength);
            }
        }
    }

    fn draw_ripples(&mut self, cam: (i32, i32), view: &View, pups: &[PupView]) {
        for p in pups {
            if let Some(Prize { age, from: Some(at), .. }) = p.prize {
                self.splash(cam, at, age);
            }
            let Some(line) = p.line.filter(|l| l.age >= FLIGHT) else { continue };
            self.splash(cam, line.bobber, line.age - FLIGHT);
            let span = if line.biting { 500 } else { 2400 };
            for k in 0..2 {
                let t = ((view.clock + k * span / 2) % span) as f32 / span as f32;
                let reach = if line.biting { 13.0 } else { 9.0 };
                self.ring(cam, line.bobber.0, line.bobber.1 + 1, 2.0 + t * reach, ((1.0 - t) * 190.0) as i32);
            }
        }
        let drops = (view.rain * 90.0) as i32;
        for n in 0..drops {
            let life = 900;
            let turn = view.clock as i32 / life + n;
            let t = ((view.clock as i32 + n * 71) % life) as f32 / life as f32;
            let r = hash(n, turn, 97) as i32 & 0xFF_FFFF;
            let (x, y) = (cam.0 + r % self.frame.w, cam.1 + r / 700 % self.frame.h);
            // Rings close in and let go of a drop, because this rain rises.
            self.ring(cam, x, y, 1.0 + (1.0 - t) * 5.0, (t * 170.0) as i32);
        }
    }

    /// Something broke the surface `age` seconds ago: two wide rings, and
    /// drops that fly up and fall back.
    fn splash(&mut self, cam: (i32, i32), (x, y): (i32, i32), age: f32) {
        const LASTS: f32 = 0.6;
        if !(0.0..LASTS).contains(&age) {
            return;
        }
        let t = age / LASTS;
        self.ring(cam, x, y, 3.0 + t * 15.0, ((1.0 - t) * 230.0) as i32);
        self.ring(cam, x, y, 2.0 + t * 8.0, ((1.0 - t) * 230.0) as i32);
        for n in 0..9 {
            let side = (n - 4) as f32;
            let up = 16.0 + (hash(n, x, 112) % 9) as f32;
            let (dx, dy) = (side * 3.2 * t, -(t * (1.0 - t)) * 4.0 * up);
            let (px, py) = (x + dx.round() as i32 - cam.0, y + dy.round() as i32 - cam.1);
            self.frame.set(px, py, FOAM);
            if n % 2 == 0 {
                self.frame.blend(px, py + 1, FOAM, 150);
            }
        }
    }

    /// Four corners that close in on the place the player walks to.
    fn draw_mark(&mut self, cam: (i32, i32), view: &View) {
        let Some(((x, y), t)) = view.mark else { return };
        let (x, y) = (x - cam.0, y - cam.1);
        let far = 4 + ((1.0 - t) * 5.0) as i32;
        let strength = ((1.0 - t) * 400.0).min(230.0) as i32;
        for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (cx, cy) = (x + sx * far, y + sy * (far * 2 / 3));
            for (dx, dy) in [(0, 0), (-sx, 0), (-2 * sx, 0), (0, -sy)] {
                self.frame.blend(cx + dx, cy + dy + 1, 0x2C1650, strength / 2);
                self.frame.blend(cx + dx, cy + dy, 0xFFFBE8, strength);
            }
        }
    }

    fn draw_standing(&mut self, cam: (i32, i32), view: &View, pups: &[PupView], toys: &[ToyView]) {
        let mut order: Vec<Mover> = toys.iter().map(Mover::Toy).chain(pups.iter().map(Mover::Pup)).collect();
        order.sort_by_key(Mover::y);
        let mut next = order.into_iter().peekable();
        let standing = std::mem::take(&mut self.standing);
        let (top, bottom) = (cam.1 - 110, cam.1 + self.frame.h + 150);
        for s in &standing {
            while let Some(m) = next.next_if(|m| m.y() <= s.front()) {
                self.draw_mover(cam, view, m);
            }
            if s.y > top && s.y < bottom && s.x > cam.0 - 110 && s.x < cam.0 + self.frame.w + 110 {
                self.draw_prop(cam, view, s);
            }
        }
        for m in next {
            self.draw_mover(cam, view, m);
        }
        self.standing = standing;
    }

    fn draw_mover(&mut self, cam: (i32, i32), view: &View, mover: Mover) {
        match mover {
            Mover::Pup(p) => self.draw_pup(cam, view, p),
            Mover::Toy(t) => {
                let (x, y) = (t.x - cam.0, t.y - cam.1);
                self.shadow(x + 1, y, (t.shadow - t.lift / 4).max(3));
                self.frame.draw(&t.art, x - art_toys::FOOT.0, y - art_toys::FOOT.1 - t.lift, false);
            }
        }
    }

    /// Music that can be seen: notes that sway upwards.
    fn draw_notes(&mut self, cam: (i32, i32), view: &View, toys: &[ToyView]) {
        const NOTES: [[&str; 6]; 2] = [
            ["..nn.", "..n.n", "..n..", ".nn..", "nnn..", ".n..."],
            [".nnnn", ".n..n", ".n..n", "nn.nn", "nn.nn", "....."],
        ];
        for t in toys.iter().filter(|t| t.music) {
            for n in 0..3 {
                let life = 2400;
                let clock = view.clock as i32 + n * life / 3 + t.x * 31;
                let (age, turn) = (clock % life, clock / life);
                let r = hash(n, turn, 121) as i32 & 0xFFFF;
                let sway = (age as f32 / 260.0 + r as f32).sin() * 3.0;
                let (x, y) = (t.x - cam.0 + r % 27 - 15 + sway as i32, t.y - cam.1 - 26 - age / 70);
                if age > life * 9 / 10 {
                    continue;
                }
                let color = [0xFFE08A, 0xF7A8C4, 0x9CF0EA][(r / 32) as usize % 3];
                let rows = &NOTES[(r / 128) as usize % 2];
                for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    self.frame.stamp(x + dx, y + dy, rows, false, |_, _, _| Some(0x3A2C4E));
                }
                self.frame.stamp(x, y, rows, false, |_, _, _| Some(color));
            }
        }
    }

    fn shadow(&mut self, x: i32, y: i32, half: i32) {
        let ry = (half as f32 * 0.38).max(2.0);
        for dy in -(ry as i32)..=ry as i32 {
            for dx in -half..=half {
                let d = (dx * dx) as f32 / (half * half) as f32 + (dy * dy) as f32 / (ry * ry);
                if d <= 1.0 && (d < 0.75 || (x + dx + y + dy) & 1 == 0) {
                    self.frame.blend(x + dx, y + dy, 0x2C1650, 84);
                }
            }
        }
    }

    fn draw_prop(&mut self, cam: (i32, i32), view: &View, it: &Standing) {
        let (x, y) = (it.x, it.y);
        let (sx, sy) = (x - cam.0, y - cam.1);
        let shadow = self.sprites[it.sprite].shadow;
        if shadow > 0 {
            self.shadow(sx + shadow / 5, sy - 1, shadow);
        }
        let s = &self.sprites[it.sprite];
        let foot = if it.flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
        let (left, up) = (sx - foot, sy - s.foot.1);
        // See-through while the player stands behind it.
        let faded = s.art.h > 40
            && !matches!(it.kind, Some(Prop::Islet | Prop::Rib))
            && view.me.is_some_and(|(mx, my)| {
                my < y - 4 && my - 8 > y - s.art.h && (mx - x).abs() < s.art.w / 2 - 4
            });
        let wind = view.clock as f32 / 1000.0;
        let gust = 0.75 + (wind * 0.37 + x as f32 * 0.004).sin() * 0.35 + view.rain * 0.5;
        let lift = ((wind * 1.1 + x as f32 * 0.7).sin() * s.hover.1).round() as i32;
        let split = s.hover.0 + lift;
        for row in lift.min(0)..s.art.h {
            // The hovering part moves as one, the rows at its edge stretch.
            let from = if row < split { row - lift } else { row };
            let height = (s.foot.1 - row).max(0) as f32 / s.art.h as f32;
            let wave = (wind * 1.5 + x as f32 * 0.03 + row as f32 * 0.05).sin();
            let shift = (wave * gust * s.sway * height * height).round() as i32;
            for col in 0..s.art.w {
                let p = s.art.get(if it.flip { s.art.w - 1 - col } else { col }, from);
                if p < LIT {
                    continue;
                }
                let (px, py) = (left + col + shift, up + row);
                match (faded, p >= OPAQUE) {
                    (true, _) => self.frame.blend(px, py, p & 0xFF_FFFF, 96),
                    (_, true) => self.frame.set(px, py, p & 0xFF_FFFF),
                    _ => self.frame.glow(px, py, p),
                }
            }
        }
        // Blades of the ground itself grow over the feet.
        for &(col, row) in &s.roots {
            let wx = x - foot + if it.flip { s.art.w - 1 - col } else { col };
            let wy = y - s.foot.1 + row;
            let soil = (wy + 2).clamp(0, WORLD_H - 1) * WORLD_W + wx.clamp(0, WORLD_W - 1);
            let soil = self.ground.land[soil as usize];
            let wild = matches!(self.map.tile_at(wx, wy + 2), Tile::Moss | Tile::Bloom);
            if soil < OPAQUE || faded || !wild {
                continue;
            }
            for k in 0..(hash(wx, y, 108) % 5) as i32 - 1 {
                self.frame.set(wx - cam.0, wy - cam.1 - k, shade(soil & 0xFF_FFFF, 94 + k * 9));
            }
        }
        match it.kind {
            Some(Prop::Fire) => self.draw_flames(sx, sy - 11, view),
            Some(Prop::Watcher) => self.draw_eye(cam, view, it),
            Some(Prop::Islet) if it.look == 3 => {
                self.draw_fall(sx + if it.flip { -FALL.0 } else { FALL.0 }, sy + FALL.1 + lift, view.clock);
            }
            Some(Prop::PaperBoat) => {
                let sway = (view.clock as f32 / 1400.0).sin();
                self.ring(cam, x, y - 1, 25.0 + sway * 2.0, 110);
                self.ring(cam, x, y - 1, 31.0 - sway * 2.0, 60);
            }
            _ => {}
        }
    }

    /// Water that pours off an islet and turns to mist.
    fn draw_fall(&mut self, x: i32, y: i32, clock: u32) {
        for dx in -5..=5i32 {
            let long = 74 + (hash(dx, 1, 109) % 26) as i32;
            for dy in 0..long {
                let run = (dy * 2 - clock as i32 / 14 + dx * 23).rem_euclid(26);
                let t = 220 - dy * 220 / long;
                let color = if run < 7 { 0xFFFFFF } else if dx.abs() > 3 { 0xA4E2E8 } else { 0x86D6E0 };
                self.frame.blend(x + dx + (dy as f32 * 0.05).sin() as i32, y + dy, color, t);
            }
        }
    }

    /// The eye of a standing stone: it opens now and then, always when the
    /// player comes near, and looks at them.
    fn draw_eye(&mut self, cam: (i32, i32), view: &View, it: &Standing) {
        let (x, eye) = (it.x, watcher_eye(it.look, it.flip));
        let (ex, ey) = (x + eye.0, it.y + eye.1);
        let me = view.me.map(|(mx, my)| ((mx - ex) as f32, (my - 16 - ey) as f32));
        let far = me.map_or(f32::MAX, |(dx, dy)| (dx * dx + dy * dy).sqrt());
        let clock = view.clock as i32 + x * 37;
        let awake = far < 110.0 || hash(clock / 5000, x, 104) % 3 == 0;
        if !awake || clock % 3700 < 140 {
            return;
        }
        let (lx, ly) = match me {
            Some((dx, dy)) if far < 320.0 => (dx / far.max(1.0) * 2.6, dy / far.max(1.0) * 1.3),
            _ => ((clock as f32 / 1900.0).sin() * 2.6, 0.0),
        };
        for dy in -4..=4i32 {
            for dx in -7..=7i32 {
                let (fx, fy) = (dx as f32 / 6.8, dy as f32 / 4.3);
                if fx * fx + fy * fy > 1.0 {
                    continue;
                }
                let (ix, iy) = (dx as f32 - lx, dy as f32 - ly);
                let d = ix * ix + iy * iy;
                let color = match d {
                    d if d < 2.2 => 0x1B1238,
                    d if d < 11.0 => 0x6FF0E6,
                    d if d < 15.0 => 0x3A8FB8,
                    _ => 0xF4F0FF,
                };
                self.frame.glow(ex - cam.0 + dx, ey - cam.1 + dy, color);
            }
        }
        self.frame.glow(ex - cam.0 + lx as i32 - 1, ey - cam.1 + ly as i32 - 1, 0xFFFFFF);
    }

    fn draw_flames(&mut self, x: i32, y: i32, view: &View) {
        let t = view.clock as i32 / 85;
        let strength = 1.0 - view.rain * 0.45;
        for dx in -5..=5i32 {
            let flicker = (hash(dx.div_euclid(2), t, 98) % 7) as f32;
            let tall = ((12.0 - (dx * dx) as f32 * 0.42 + flicker) * strength) as i32;
            for dy in 0..tall.max(0) {
                let heat = dy as f32 / tall as f32 + dx.abs() as f32 * 0.09;
                let color = match heat {
                    h if h < 0.28 => 0xFFF6C8,
                    h if h < 0.52 => 0xFFD257,
                    h if h < 0.78 => 0xF79436,
                    _ => 0xE65C7E,
                };
                self.frame.glow(x + dx, y - dy, color);
            }
        }
        for n in 0..5 {
            let life = 1500;
            let age = (view.clock as i32 + n * 317) % life;
            let r = hash(n, (view.clock as i32 + n * 317) / life, 99) as i32 & 0xFFFF;
            let drift = r % 13 - 6 + ((age as f32 / 180.0 + n as f32).sin() * 2.0) as i32;
            self.frame.glow(x + drift, y - 12 - age / 46, if age < 800 { 0xFFD257 } else { 0xE86A9A });
        }
    }

    fn draw_pup(&mut self, cam: (i32, i32), view: &View, p: &PupView) {
        let (x, y) = (p.x - cam.0, p.y - cam.1);
        if x < -160 || y < -160 || x > self.frame.w + 160 || y > self.frame.h + 160 {
            return;
        }
        self.shadow(x, y, 8);
        let behind = p.line.is_some_and(|l| l.bobber.1 < p.y - 12);
        if let Some(line) = p.line.filter(|_| behind) {
            self.draw_line(cam, view.clock, p, line);
        }
        let (left, top) = (x - art_pup::FEET.0, y - art_pup::FEET.1);
        self.frame.draw(p.art, left, top, false);
        if p.exhaling {
            // Everything above the belly moves down over it.
            for row in (0..art_pup::FEET.1 - 5).rev() {
                for col in 0..p.art.w {
                    if p.art.solid(col, row) {
                        let (px, py) = (left + col, top + row + 1);
                        self.frame.set(px, py, p.art.get(col, row) & 0xFF_FFFF);
                    }
                }
            }
        }
        if let Some(line) = p.line.filter(|_| !behind) {
            self.draw_line(cam, view.clock, p, line);
        }
    }

    fn draw_line(&mut self, cam: (i32, i32), clock: u32, p: &PupView, line: LineView) {
        let [rod, handle, float] = line.colors;
        let (bx, by) = (line.bobber.0 - cam.0, line.bobber.1 - cam.1);
        let (px, py) = (p.x - cam.0, p.y - cam.1);
        let (dx, dy) = ((bx - px) as f32, (by - py) as f32);
        let far = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / far, dy / far);
        let hand = (px + (ux * 7.0) as i32, py - if p.sitting { 7 } else { 9 } + (uy * 2.0) as i32);
        let tug = if line.biting { (clock as i32 / 70) % 2 * 2 } else { 0 };
        // The rod swings back over the shoulder before it throws.
        let flying = (line.age / FLIGHT).clamp(0.0, 1.0);
        let swing = ((flying - 0.1) * 3.0).clamp(-0.3, 1.0);
        let tip = (hand.0 + (ux * 24.0 * swing) as i32, hand.1 - 17 + (uy * 11.0 * swing) as i32 + tug);
        let tip = if swing < 1.0 { (tip.0, tip.1 - 5) } else { tip };
        self.frame.line((hand.0, hand.1 + 1), (tip.0, tip.1 + 1), shade(rod, 42));
        self.frame.line(hand, tip, rod);
        let grip = (hand.0 + (tip.0 - hand.0) / 4, hand.1 + (tip.1 - hand.1) / 4);
        self.frame.line(hand, grip, handle);

        let air = ((flying - 0.3) / 0.7).clamp(0.0, 1.0);
        let (bx, by) = if air < 1.0 {
            let (fx, fy) = ((bx - tip.0) as f32 * air, (by - tip.1) as f32 * air);
            (tip.0 + fx as i32, tip.1 + fy as i32 - ((air * (1.0 - air)) * 96.0) as i32 + 3)
        } else {
            (bx, by)
        };

        // The line hangs in a curve, tight during a bite.
        let sag = if line.biting { 1.0 } else { 7.0 * air };
        let steps = far as i32 + 10;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = tip.0 as f32 + (bx - tip.0) as f32 * t;
            let y = tip.1 as f32 + (by - 3 - tip.1) as f32 * t + (t * (1.0 - t)) * 4.0 * sag;
            self.frame.blend(x.round() as i32, y.round() as i32, 0xF6F3E6, 150);
        }
        let dip = if air < 1.0 {
            0
        } else if line.biting {
            (clock as i32 / 90) % 3
        } else {
            ((clock as f32 / 520.0 + p.x as f32).sin() * 0.9).round() as i32
        };
        let y = by + dip;
        self.frame.rect(bx - 1, y - 4, 3, 2, float);
        self.frame.rect(bx - 1, y - 2, 3, 2, 0xFFFDF4);
        self.frame.set(bx - 1, y - 4, shade(float, 124));
        self.frame.set(bx, y - 5, shade(float, 60));
        if air < 1.0 {
            return;
        }
        self.frame.blend(bx - 1, y, 0x123049, 110);
        self.frame.blend(bx, y, 0x123049, 110);
        self.frame.blend(bx + 1, y, 0x123049, 110);
    }

    /// Where the whale of stars is, and whether it swims to the left. It
    /// crosses the sky now and then, at the same moment for everybody.
    pub fn whale_at(now_ms: u64) -> Option<(i32, i32, bool)> {
        let (turn, into) = (now_ms / WHALE_EVERY_MS, now_ms % WHALE_EVERY_MS);
        if into > WHALE_TAKES_MS {
            return None;
        }
        let r = hash(turn as i32, 0, 105) as i32 & 0xFFFF;
        let leftwards = r % 2 == 1;
        let t = into as f32 / WHALE_TAKES_MS as f32;
        let along = (t * (WORLD_W + 440) as f32) as i32 - 220;
        let x = if leftwards { WORLD_W - along } else { along };
        Some((x, 300 + r / 2 % 480 + ((t * 9.0).sin() * 34.0) as i32, leftwards))
    }

    fn draw_whale(&mut self, cam: (i32, i32), view: &View, shadow: bool) {
        let Some((x, y, leftwards)) = Self::whale_at(view.now_ms) else {
            return;
        };
        let swim = view.clock as f32 / 900.0;
        for col in 0..self.whale.w {
            let tail = 1.0 - col as f32 / self.whale.w as f32;
            let bend = ((swim - col as f32 * 0.016).sin() * tail * tail * 11.0) as i32;
            let px = x - cam.0 + if leftwards { self.whale.w / 2 - col } else { col - self.whale.w / 2 };
            if !(0..self.frame.w).contains(&px) {
                continue;
            }
            for row in 0..self.whale.h {
                let p = self.whale.get(col, row);
                if p < LIT {
                    continue;
                }
                let py = y - cam.1 + row + bend - self.whale.h / 2;
                if shadow {
                    let (gx, gy) = (px, y - cam.1 + 130 + (row + bend) / 2);
                    if (gx + gy) & 1 == 0 && self.frame.get(gx, gy) >= OPAQUE {
                        self.frame.blend(gx, gy, 0x1E1A4E, 80);
                    }
                } else if p < OPAQUE {
                    self.frame.glow(px, py, p);
                } else if self.frame.solid(px, py) {
                    self.shimmer(px, py, lit_by(p, GHOST), 196);
                }
            }
        }
    }

    /// Jellyfish that swim through the air of the cold side.
    fn draw_jellies(&mut self, cam: (i32, i32), clock: u32) {
        for n in 0..9 {
            let part = |k: i32| hash(n, k, 106) as f32 / u32::MAX as f32;
            let t = clock as f32 / (9000.0 + part(1) * 7000.0) + part(2) * 7.0;
            let x = 620.0 + part(3) * 780.0 + t.sin() * 70.0;
            let y = 90.0 + part(4) * 480.0 + (t * 1.3).cos() * 40.0;
            let (x, y) = (x as i32, y as i32);
            if self.is_warm(x, y) {
                continue;
            }
            // Bells pump: narrow while they push, wide while they glide.
            let beat = (clock as f32 / 620.0 + part(5) * 6.0).sin();
            let (rx, ry) = (7.0 + beat * 1.2, 6.0 - beat * 0.8);
            let tones: [u32; 3] = if n % 2 == 0 { [0xE6FBFF, 0x9FE4FF, 0x5AA8EE] } else { [0xFBEFFF, 0xDAB4FF, 0x9A78EC] };
            let (fx, fy) = (x - cam.0, y - cam.1 + (beat * 2.0) as i32);
            if fx < -20 || fy < -30 || fx > self.frame.w + 20 || fy > self.frame.h + 20 {
                continue;
            }
            for dy in -8..=16i32 {
                for dx in -10..=10i32 {
                    let (nx, ny) = (dx as f32 / rx, dy as f32 / ry);
                    if dy <= 1 && nx * nx + ny * ny <= 1.0 {
                        let rim = nx * nx + ny * ny > 0.6 || dy == 1;
                        let (color, t) = if rim { (tones[1], 220) } else { (tones[2], 130) };
                        self.shimmer(fx + dx, fy + dy, color, t);
                    } else if dy > 1 && dx % 3 == 0 && dx.abs() < 7 {
                        let wave = ((dy as f32 * 0.5 - clock as f32 / 300.0 + dx as f32).sin() * 1.4) as i32;
                        self.shimmer(fx + dx + wave, fy + dy, tones[1], 210 - dy * 12);
                    }
                }
            }
            self.shimmer(fx - 3, fy - 3, tones[0], 256);
            self.shimmer(fx - 2, fy - 4, tones[0], 256);
        }
    }

    /// Mixes in a colour that shines by itself.
    fn shimmer(&mut self, x: i32, y: i32, color: u32, t: i32) {
        if self.frame.solid(x, y) {
            let under = self.frame.get(x, y) & 0xFF_FFFF;
            self.frame.glow(x, y, mix(under, color, t));
        }
    }

    fn draw_smoke(&mut self, cam: (i32, i32), clock: u32) {
        let (hx, hy) = self.sleeper;
        let mut sources = vec![(hx + SLEEPER_CHIMNEY.0, hy + SLEEPER_CHIMNEY.1, 3.6)];
        sources.extend(self.fires.iter().map(|f| (f.0, f.1 - 32, 2.0)));
        for (x, y, size) in sources {
            for n in 0..7 {
                let life = 5600.0;
                let t = ((clock as f32 + n as f32 * life / 7.0) % life) / life;
                let cx = x as f32 + t * 13.0 + (t * 7.0 + n as f32).sin() * 2.5 - cam.0 as f32;
                let cy = y as f32 - t * 38.0 - cam.1 as f32;
                let r = size * (0.5 + t);
                for py in (cy - r) as i32..=(cy + r) as i32 {
                    for px in (cx - r) as i32..=(cx + r) as i32 {
                        let (dx, dy) = (px as f32 - cx, py as f32 - cy);
                        if dx * dx + dy * dy <= r * r {
                            self.frame.blend(px, py, 0xFBE9F2, ((1.0 - t) * 110.0) as i32);
                        }
                    }
                }
            }
        }
        // The sleeper dreams.
        for n in 0..3 {
            let life = 5400;
            let age = (clock as i32 + n * life / 3) % life;
            let size = 3 + age / 1500;
            let x = hx + SLEEPER_NOSE.0 + age / 260 + ((age as f32 / 700.0).sin() * 3.0) as i32 - cam.0;
            let y = hy + SLEEPER_NOSE.1 - age / 110 - cam.1;
            if age > life - 500 && age / 60 % 2 == 0 {
                continue;
            }
            for k in 0..=size {
                for (px, py) in [(x + k, y), (x + k, y + size), (x + size - k, y + k)] {
                    self.frame.glow(px, py, 0xFFF4DE);
                }
            }
        }
    }

    /// Mist: always a little on the cold side, everywhere in the morning.
    fn draw_fog(&mut self, cam: (i32, i32), view: &View, hour: &Hour) {
        let morning = around(view.minute, 6.2, 2.2) + view.rain * 0.22;
        let drift = view.clock as i32 / 240;
        for sy in 0..self.frame.h {
            for sx in 0..self.frame.w {
                let (x, y) = (sx + cam.0, sy + cam.1);
                let i = (y * WORLD_W + x) as usize;
                let cold = 255 - self.ground.warm[i] as i32;
                let water = self.ground.depth[i] > 0;
                if !water && self.ground.land[i] < OPAQUE {
                    continue;
                }
                // By day it only lies on the cold side.
                let amount = morning * if water { 1.5 } else { 0.7 } + (cold - 120).max(0) as f32 / 135.0 * 0.5;
                if amount < 0.03 {
                    continue;
                }
                let n = tex(&self.clouds, (x + drift + y / 2) / 2, y - x / 5) + (bayer(x, y) - 8) / 2;
                let thick = ((n - 100).max(0) / 9 * 9) as f32;
                let t = (thick * amount) as i32;
                if t > 0 {
                    let mut color = if cold > 128 { 0xD3E4FA } else { 0xFBE6EC };
                    // Mist over a glow does not get its darkness later.
                    if self.frame.get(sx, sy) < OPAQUE {
                        color = lit_by(color, hour.at(255 - cold));
                    }
                    self.frame.blend(sx, sy, color, t.min(150));
                }
            }
        }
    }

    /// Petals and seeds on the warm side; snow that rises on the cold side.
    fn draw_drifting(&mut self, cam: (i32, i32), view: &View) {
        for n in 0..70 {
            let (x, y) = self.wander(cam, view.clock, n, (0.010, 0.006), 100);
            let (wx, wy) = (x + cam.0, y + cam.1);
            if n < 26 && self.is_warm(wx, wy) {
                let color = [0xFFC9D2, 0xFFF1DC, 0xFFE08E][n as usize % 3];
                self.frame.set(x, y, color);
                if (view.clock / 260 + n as u32) % 3 != 0 {
                    self.frame.set(x + 1, y, shade(color, 86));
                }
            }
            let (x, y) = self.wander(cam, view.clock, n, (0.003, -0.011), 107);
            if !self.is_warm(x + cam.0, y + cam.1) && self.frame.solid(x, y) {
                self.shimmer(x, y, 0xF4FBFF, 210);
                if n % 4 == 0 {
                    self.shimmer(x + 1, y, 0xF4FBFF, 150);
                    self.shimmer(x, y + 1, 0xF4FBFF, 150);
                }
            }
        }
    }

    /// A drifting point that stays in the world while the camera moves.
    fn wander(&self, cam: (i32, i32), clock: u32, n: i32, speed: (f32, f32), seed: u32) -> (i32, i32) {
        let (w, h) = (self.frame.w + 40, self.frame.h + 40);
        let r = hash(n, 0, seed) as i32 & 0xFF_FFFF;
        let t = clock as f32;
        let sway = (t / 900.0 + n as f32 * 1.7).sin() * 7.0;
        let x = r % w + (t * speed.0) as i32 + sway as i32 - cam.0;
        let y = r / 1000 % h + (t * speed.1) as i32 + (sway * 0.5) as i32 - cam.1;
        (x.rem_euclid(w) - 20, y.rem_euclid(h) - 20)
    }

    fn light_up(&mut self, cam: (i32, i32), view: &View, hour: &Hour, pups: &[PupView], toys: &[ToyView]) {
        // Shadows of clouds in the daytime.
        let cloudy = ((1.0 - hour.dark * 2.5) * 26.0).max(0.0) as i32;
        let drift = view.clock as i32 / 150;
        let steps: [[i32; 3]; 16] = std::array::from_fn(|n| hour.at(n as i32 * 17));
        for sy in 0..self.frame.h {
            for sx in 0..self.frame.w {
                let (x, y) = (sx + cam.0, sy + cam.1);
                // Slanted, or the edges of the noise show as upright lines.
                let n = (tex(&self.clouds, (x * 2 + y + drift) / 11, (y * 3 - x + drift / 2) / 14)
                    + tex(&self.clouds, (x - y * 2 + drift / 2) / 6 + 71, (y + x) / 5 + 23))
                    / 2;
                let under = cloudy > 0 && n + (bayer(x, y) - 8) / 3 > 136;
                let less = if under { cloudy } else { 0 };
                let warm = self.ground.warm[(y * WORLD_W + x) as usize] as i32;
                let [r, g, b] = steps[((warm + bayer(x, y) - 8) / 16).clamp(0, 15) as usize];
                self.glow[(sy * self.frame.w + sx) as usize] = [r - less, g - less, b - less / 2];
            }
        }

        if hour.dark > 0.05 {
            let flicker = (hash(view.clock as i32 / 110, 0, 101) % 9) as i32;
            let pulse = |l: &Light| 1.0 + (view.clock as f32 / 1100.0 + l.x as f32).sin() * 0.07;
            let mut lights: Vec<Light> = self
                .lamps
                .iter()
                .map(|l| Light { color: l.color.map(|c| (c as f32 * pulse(l)) as i32), ..*l })
                .chain(self.fires.iter().map(|&(x, y)| Light {
                    x,
                    y: y - 14,
                    radius: 116 + flicker,
                    color: [300, 164, 92],
                }))
                .collect();
            for line in pups.iter().filter_map(|p| p.line) {
                let (x, y) = line.bobber;
                lights.push(Light { x, y, radius: 17, color: [120, 96, 70] });
            }
            // Pups stay easy to see in the dark.
            lights.extend(pups.iter().map(|p| Light { x: p.x, y: p.y - 16, radius: 36, color: [92, 84, 96] }));
            lights.extend(toys.iter().map(|t| Light { x: t.x, y: t.y - 10, radius: 44, color: [150, 120, 92] }));
            for l in &mut lights {
                l.color = l.color.map(|c| (c as f32 * hour.dark) as i32);
            }
            lights.iter().for_each(|l| self.shine(cam, l));
            self.draw_fireflies(cam, view, hour.dark);
        }

        for (p, g) in self.frame.px.iter_mut().zip(&self.glow) {
            *p = OPAQUE | if *p >= OPAQUE { lit_by(*p, *g) } else { *p };
        }
    }

    /// Adds a round light in soft steps.
    fn shine(&mut self, cam: (i32, i32), l: &Light) {
        let (cx, cy) = (l.x - cam.0, l.y - cam.1);
        let (w, h) = (self.frame.w, self.frame.h);
        let tall = l.radius * 4 / 5;
        for y in (cy - tall).max(0)..(cy + tall).min(h) {
            for x in (cx - l.radius).max(0)..(cx + l.radius).min(w) {
                let (dx, dy) = ((x - cx) as f32, (y - cy) as f32 * 1.25);
                let near = 1.0 - (dx * dx + dy * dy).sqrt() / l.radius as f32;
                if near <= 0.0 {
                    continue;
                }
                let level = (near * near * 1.15 * 7.0 + bayer(x + cam.0, y + cam.1) as f32 / 16.0).floor() / 7.0;
                let g = &mut self.glow[(y * w + x) as usize];
                for c in 0..3 {
                    g[c] += (l.color[c] as f32 * level) as i32;
                }
            }
        }
    }

    fn draw_fireflies(&mut self, cam: (i32, i32), view: &View, dark: f32) {
        let count = ((dark - 0.35).max(0.0) * 80.0 * (1.0 - view.rain)) as i32;
        for n in 0..count {
            let (x, y) = self.wander(cam, view.clock, n, (0.003, -0.002), 102);
            let blink = (view.clock as f32 / 700.0 + n as f32 * 2.3).sin();
            let (wx, wy) = (x + cam.0, y + cam.1);
            let inside = (0..WORLD_W).contains(&wx) && (0..WORLD_H).contains(&wy);
            if blink < -0.1 || !inside || self.water_depth(wx, wy) > 90 {
                continue;
            }
            let (color, body) =
                if self.is_warm(wx, wy) { ([170, 150, 50], 0xFFF6A8) } else { ([50, 150, 170], 0xB8FFF6) };
            self.shine(cam, &Light { x: wx, y: wy, radius: 11, color });
            self.frame.glow(x, y, body);
        }
    }

    /// Bites, prizes and emotes, drawn after the light so they are easy to see.
    fn draw_overhead(&mut self, cam: (i32, i32), view: &View, pups: &[PupView]) {
        for p in pups {
            let (x, y) = (p.x - cam.0, p.y - cam.1 - if p.sitting { 34 } else { 36 });
            if let Some(Prize { art: fish, age, lasts, from }) = p.prize {
                // Jumps out of the water in an arc, hangs in the air and
                // sinks away.
                let jump = (age / JUMP).min(1.0);
                let sink = ((age - lasts + 0.3) / 0.3).max(0.0);
                let top = y - 26 + (sink * 8.0) as i32;
                let (fx, fy) = from.map_or((x, y - 6), |f| (f.0 - cam.0, f.1 - cam.1));
                let arc = (jump * (1.0 - jump)) * 4.0 * 30.0;
                let px = fx + ((x - fx) as f32 * jump).round() as i32;
                let py = fy + ((top - fy) as f32 * jump - arc).round() as i32;
                if jump >= 1.0 {
                    for n in 0..6 {
                        let angle = n as f32 * 1.05 + view.clock as f32 / 700.0;
                        let (sx, sy) = (angle.cos() * 25.0, angle.sin() * 13.0);
                        self.frame.set(x + sx as i32, top + sy as i32, 0xFFF3B8);
                    }
                }
                self.frame.draw(fish, px - fish.w / 2, py - fish.h / 2, jump < 1.0 && fx > x);
            } else if p.line.is_some_and(|l| l.biting) {
                let hop = (view.clock as i32 / 90 % 4 - 2).abs();
                self.bubble(x, y - 4 - hop, 4);
            } else if let Some(n) = p.emote {
                let hop = (view.clock as i32 / 220 % 2).abs();
                self.bubble(x, y - 4 - hop, n);
            }
        }
    }

    fn bubble(&mut self, x: i32, y: i32, emote: u8) {
        const ICONS: [[&str; 7]; 8] = [
            [".......", ".rr.rr.", "rrrrrrr", "rrrrrrr", ".rrrrr.", "..rrr..", "...r..."],
            [".......", ".k...k.", ".k...k.", ".......", "k.....k", ".k...k.", "..kkk.."],
            [".......", ".k...k.", "k.k.k.k", ".......", ".kkkkk.", ".krrrk.", "..kkk.."],
            [".......", ".k...k.", ".k...k.", ".b...b.", ".bkkkb.", ".k...k.", "......."],
            ["..ooo..", "..ooo..", "..ooo..", "...o...", ".......", "...o...", "...o..."],
            ["..bbb..", ".b...b.", ".....b.", "...bb..", "...b...", ".......", "...b..."],
            ["bbbb...", "..b....", ".b.....", "bbbb...", "....bbb", ".....b.", "....bbb"],
            [".......", "tt...tt", "ttttttt", ".ttttt.", "ttttttt", "tt...tt", "......."],
        ];
        let Some(icon) = ICONS.get(emote as usize) else { return };
        let (left, top) = (x - 7, y - 15);
        self.frame.rect(left + 1, top - 1, 12, 14, 0x3A3348);
        self.frame.rect(left - 1, top + 1, 16, 10, 0x3A3348);
        self.frame.rect(left, top, 14, 12, 0x3A3348);
        self.frame.rect(left + 1, top, 12, 12, 0xFFFDF4);
        self.frame.rect(left, top + 1, 14, 10, 0xFFFDF4);
        for n in 0..3 {
            self.frame.rect(left + 5 + n, top + 12 + n, 5 - n * 2, 1, 0xFFFDF4);
            self.frame.set(left + 4 + n, top + 12 + n, 0x3A3348);
            self.frame.set(left + 10 - n, top + 12 + n, 0x3A3348);
        }
        self.frame.stamp(left + 3, top + 2, icon, false, |l, _, _| {
            Some(match l {
                'r' => 0xE2574C,
                'b' => 0x4F86C6,
                'o' => 0xF08A3C,
                't' => 0xC9A06A,
                _ => 0x3A3348,
            })
        });
    }

    /// Rain that falls up: slow drops let go of the lake and rise.
    fn draw_rain(&mut self, cam: (i32, i32), view: &View) {
        let count = (view.rain * 170.0) as i32;
        let (w, h) = (self.frame.w + 60, self.frame.h + 40);
        for n in 0..count {
            let r = hash(n, 0, 103) as i32 & 0xFF_FFFF;
            let rise = (view.clock as f32 * (0.10 + (n % 5) as f32 * 0.014)) as i32;
            let y = (r / 900 - rise - cam.1).rem_euclid(h) - 20;
            let sway = ((view.clock as f32 / 900.0 + n as f32).sin() * 3.0) as i32;
            let x = (r % w + sway - cam.0).rem_euclid(w) - 30;
            let color = [0xE3F1FF, 0xFFDCEB, 0xD9CCFF][n as usize % 3];
            let long = 3 + n % 4;
            for k in 0..long {
                self.frame.blend(x, y + k, color, 190 - k * 150 / long);
            }
            self.frame.blend(x - 1, y + 1, color, 90);
            self.frame.blend(x + 1, y + 1, color, 90);
        }
    }
}

impl Hour {
    fn of(view: &View) -> Self {
        let sun = daylight(view.minute);
        let dull = [1.0 - view.rain * 0.2, 1.0 - view.rain * 0.17, 1.0 - view.rain * 0.08];
        let side = |tint: [f32; 3]| std::array::from_fn(|c| (sun[c] * dull[c] * tint[c]) as i32);
        let bright = (sun[0] * dull[0] + sun[1] * dull[1] + sun[2] * dull[2]) / 750.0;
        Hour {
            cold: side([0.84, 0.93, 1.06]),
            warm: side([1.03, 0.99, 0.94]),
            dark: (1.0 - bright).clamp(0.0, 0.6) / 0.6,
        }
    }

    /// The light where the ground is `warm`, from 0 to 255.
    fn at(&self, warm: i32) -> [i32; 3] {
        std::array::from_fn(|c| self.cold[c] + (self.warm[c] - self.cold[c]) * warm / 255)
    }
}

/// The reflection of a moon that is not in the sky, in its real phase.
struct Moon {
    /// Cosine of the phase: 1.0 new, -1.0 full.
    phase: f32,
    waxing: bool,
    strength: f32,
    /// Dark side, seas, bright side and rim.
    tones: [u32; 4],
}

impl Moon {
    fn of(view: &View) -> Self {
        const DAY: [u32; 4] = [0x7466C4, 0xC3A2F0, 0xF3CFFA, 0xFFE9FF];
        const NIGHT: [u32; 4] = [0x5A4E9A, 0xE6D2EC, 0xFFF3D8, 0xFFFFFF];
        let age = rules::moon_age(view.now_ms);
        let night = around(view.minute, 0.0, 6.5).max(around(view.minute, 24.0, 6.5));
        let night = (night * 2.4).min(1.0);
        Moon {
            phase: (age * std::f32::consts::TAU).cos(),
            waxing: age < 0.5,
            strength: 0.5 + night * 0.5,
            tones: std::array::from_fn(|n| mix(DAY[n], NIGHT[n], (night * 256.0) as i32)),
        }
    }

    /// Its colour and how strongly it shows at a point of the lake.
    fn at(&self, x: i32, y: i32) -> Option<(u32, i32)> {
        let (dx, dy) = (x - MOON.0, y - MOON.1);
        let d2 = dx * dx + dy * dy;
        if d2 > (MOON.2 + 10).pow(2) {
            return None;
        }
        if d2 > MOON.2 * MOON.2 {
            return Some((0xE8D9F6, (self.strength * 46.0) as i32));
        }
        let (u, v) = (dx as f32 / MOON.2 as f32, dy as f32 / MOON.2 as f32);
        let edge = (1.0 - v * v).max(0.0).sqrt() * self.phase;
        let bright = if self.waxing { u > edge } else { u < -edge };
        if !bright {
            return Some((self.tones[0], (self.strength * 90.0) as i32));
        }
        // Seas and craters.
        const CRATERS: [(f32, f32, f32); 9] = [
            (-0.42, -0.3, 0.3), (-0.1, -0.5, 0.17), (-0.62, 0.22, 0.2), (-0.2, 0.18, 0.13), (0.35, -0.35, 0.24),
            (0.5, 0.25, 0.28), (0.1, 0.55, 0.2), (-0.38, 0.62, 0.12), (0.2, 0.0, 0.1),
        ];
        let pit = CRATERS.iter().any(|&(cx, cy, r)| {
            let (px, py) = (u - cx, v - cy);
            px * px + py * py < r * r
        });
        let tone = if pit { 1 } else if d2 > (MOON.2 - 5).pow(2) { 3 } else { 2 };
        Some((self.tones[tone], (self.strength * if pit { 176.0 } else { 208.0 }) as i32))
    }
}
