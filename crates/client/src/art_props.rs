//! Everything that grows, stands or sleeps on the island.

use crate::art_decor;
use crate::canvas::{Canvas, bayer, mix};
use pup_shared::map::{LARGE, MEDIUM, Prop, SIZES, SMALL, hash, noise};
use std::f32::consts::{PI, TAU};

pub struct Sprite {
    pub art: Canvas,
    /// The point on the canvas that stands on the ground.
    pub foot: (i32, i32),
    /// How far the top moves in the wind, in pixels.
    pub sway: f32,
    /// Half width of the shadow on the ground, 0 for none.
    pub shadow: i32,
    /// Rows above the first number float up and down by the second.
    pub hover: (i32, f32),
    /// Lowest pixels that touch the ground. Blades of it grow over them, so
    /// that nothing looks cut off and put down.
    pub roots: Vec<(i32, i32)>,
}

/// How many different pictures there are of a kind.
pub fn looks(kind: Prop) -> usize {
    let sizes = SIZES as usize;
    match kind {
        Prop::CloudTree => 4 * sizes,
        Prop::Bush | Prop::Spiral => 5 * sizes,
        Prop::Mushroom => 3 * sizes,
        Prop::BoneTree => sizes,
        Prop::Crystal => 2 * sizes,
        Prop::Tuft | Prop::Islet => 8,
        Prop::Rock | Prop::Watcher | Prop::Rib | Prop::Lantern | Prop::Cushion => 4,
        Prop::Willow | Prop::Skull | Prop::Sign | Prop::Fire | Prop::MoonBench | Prop::PaperBoat
        | Prop::Door | Prop::Stairs | Prop::MoonTree | Prop::Sleeper => 1,
        _ => art_decor::looks(kind),
    }
}

/// From dark to light.
pub(crate) type Tones = [u32; 5];

pub(crate) const CORAL: Tones = [0x8E3A62, 0xBE5872, 0xE48284, 0xF8B09A, 0xFFDFC2];
pub(crate) const APRICOT: Tones = [0x9C4A4E, 0xCE7650, 0xEFA35F, 0xFACB88, 0xFFF0C6];
pub(crate) const LILAC: Tones = [0x55408A, 0x7A5CB2, 0xA384D3, 0xCDB0EA, 0xF3DFF9];
pub(crate) const MINT: Tones = [0x22566C, 0x338585, 0x58AE94, 0x93D3AA, 0xD8F2C6];
pub(crate) const ICE: Tones = [0x3A4C86, 0x5B7DB8, 0x86ADD8, 0xB7D8EE, 0xEDFAFF];
pub(crate) const SLATE: Tones = [0x23264A, 0x343B63, 0x4B5680, 0x6C7AA5, 0x99A9CB];
pub(crate) const BONE: Tones = [0x6C6C98, 0x9797BC, 0xC2C5DC, 0xE3E7F1, 0xFFFFFF];
pub(crate) const PLUM: Tones = [0x3B2147, 0x573460, 0x7A4D7C, 0xA3719B, 0xCF9DBB];
pub(crate) const FUR: Tones = [0x9A4F60, 0xC8786A, 0xE7A37D, 0xF8C99C, 0xFFE9C9];

pub fn draw(kind: Prop, look: usize) -> Sprite {
    // For plants that come in colours and sizes.
    let (colour, size) = (look / SIZES as usize, (look % SIZES as usize) as u8);
    let leaves = [&CORAL, &APRICOT, &LILAC, &MINT, &ICE][colour.min(4)];
    match kind {
        Prop::CloudTree => cloud_tree(leaves, size, colour as u32),
        Prop::Bush => bush(leaves, size, colour as u32),
        Prop::Willow => willow(),
        Prop::Mushroom => mushroom(leaves, [0xFFE9B8, 0xFFE9B8, 0xFFD6EE][colour.min(2)], size),
        Prop::Spiral => spiral(leaves, [0xFFF0B4, 0xFFF0B4, 0xBDF6FF, 0xFFE8A8, 0xE9D2FF][colour.min(4)], size),
        Prop::Tuft => tuft(look),
        Prop::Rock => rock(look),
        Prop::Lantern => lantern(look),
        Prop::Sign => sign(),
        Prop::Crystal => crystal([&ICE, &LILAC][colour.min(1)], size),
        Prop::BoneTree => bone_tree(size),
        Prop::Watcher => watcher(look),
        Prop::Rib => rib(look),
        Prop::Skull => skull(),
        Prop::Door => door(),
        Prop::Stairs => stairs(),
        Prop::MoonTree => moon_tree(),
        Prop::Fire => fire(),
        Prop::Cushion => cushion(look),
        Prop::MoonBench => moon_bench(),
        Prop::Sleeper => sleeper(),
        Prop::PaperBoat => paper_boat(),
        Prop::Islet => islet(look),
        _ => art_decor::draw(kind, look),
    }
}

pub fn sprite(mut art: Canvas, foot: (i32, i32), sway: f32, shadow: i32) -> Sprite {
    art.outline();
    Sprite { art, foot, sway, shadow, hover: (0, 0.0), roots: Vec::new() }.rooted(6)
}

impl Sprite {
    fn hovering(mut self, rows: i32, by: f32) -> Self {
        self.hover = (rows, by);
        self
    }

    /// Takes every column that ends at most `reach` pixels above the foot.
    fn rooted(mut self, reach: i32) -> Self {
        let lowest = |x: i32| (0..self.art.h).rev().find(|&y| self.art.solid(x, y));
        self.roots = (0..self.art.w)
            .filter_map(|x| Some((x, lowest(x)?)))
            .filter(|&(_, y)| y >= self.foot.1 - reach)
            .collect();
        self
    }

    fn afloat(mut self) -> Self {
        self.roots.clear();
        self
    }
}

pub(crate) fn pick(tones: &Tones, level: f32) -> u32 {
    tones[(level.max(0.0) as usize).min(4)]
}

/// How light a round body is `dx`, `dy` from its middle (1.0 at the rim), from
/// 0.0 to about 5.0. The light comes from the top left.
pub(crate) fn roundness(dx: f32, dy: f32) -> f32 {
    let rise = (1.0 - dx * dx - dy * dy).max(0.0).sqrt();
    (-dx * 0.45 - dy * 0.72 + rise * 0.52 + 0.62) * 2.9
}

/// Paints round clouds, later ones in front, with a curl drawn on each.
pub(crate) fn clouds(c: &mut Canvas, balls: &[(f32, f32, f32)], tones: &Tones, seed: u32) {
    for (n, &(bx, by, r)) in balls.iter().enumerate() {
        let turn = hash(n as i32, 5, seed) as f32 / u32::MAX as f32;
        let hand = if n % 2 == 0 { 1.0 } else { -1.0 };
        for y in (by - r).floor() as i32..=(by + r).ceil() as i32 {
            for x in (bx - r).floor() as i32..=(bx + r).ceil() as i32 {
                let (dx, dy) = ((x as f32 - bx) / r, (y as f32 - by) / r * 1.12);
                let d = (dx * dx + dy * dy).sqrt();
                if d > 1.0 {
                    continue;
                }
                let mut level = roundness(dx, dy);
                let curl = (dy.atan2(dx) * hand / TAU + d * 1.7 + turn).rem_euclid(1.0);
                if curl < 0.16 && d > 0.16 && d < 0.86 {
                    level -= 1.0;
                }
                // A dark rim where one cloud lies on another.
                if d > 0.93 && dy > -0.35 {
                    level -= 1.3;
                }
                c.set(x, y, pick(tones, level));
            }
        }
    }
}

/// A tube along a path; `path` gives x, y and half width for 0.0 to 1.0.
pub(crate) fn tube(c: &mut Canvas, tones: &Tones, steps: i32, path: impl Fn(f32) -> (f32, f32, f32)) {
    for n in 0..=steps {
        let t = n as f32 / steps as f32;
        let (cx, cy, r) = path(t);
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let (dx, dy) = ((x as f32 - cx) / r, (y as f32 - cy) / r);
                if dx * dx + dy * dy <= 1.0 {
                    let level = 2.2 - dx * 1.9 + if (n / 5) % 3 == 0 { -0.5 } else { 0.0 };
                    c.set(x, y, pick(tones, level));
                }
            }
        }
    }
}

pub(crate) fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// A trunk from the ground at `y` 0.0 up to `top`, with a lazy bend.
fn bent_trunk(c: &mut Canvas, x: f32, bottom: f32, top: f32, bend: f32, half: (f32, f32)) {
    tube(c, &PLUM, ((bottom - top) * 2.0) as i32, |t| {
        let flare = (0.12 - t).max(0.0) * 22.0;
        (
            x + (t * PI * 1.6).sin() * bend,
            bottom - (bottom - top) * t,
            half.0 + (half.1 - half.0) * t + flare,
        )
    });
}

fn cloud_tree(tones: &Tones, size: u8, seed: u32) -> Sprite {
    let flip = |balls: &[(f32, f32, f32)], w: f32| -> Vec<(f32, f32, f32)> {
        balls.iter().map(|b| if seed % 2 == 1 { (w - b.0, b.1, b.2) } else { *b }).collect()
    };
    let bend = if seed % 2 == 1 { -1.0 } else { 1.0 };
    match size {
        SMALL => {
            let mut c = Canvas::new(48, 54);
            bent_trunk(&mut c, 24.0, 49.0, 28.0, 2.0 * bend, (2.4, 1.6));
            let balls = [(27.0, 11.0, 8.0), (14.0, 19.0, 8.5), (35.0, 21.0, 8.0), (23.0, 24.0, 10.0)];
            clouds(&mut c, &flip(&balls, 48.0), tones, 1000 + seed);
            sprite(c, (24, 49), 1.0, 12)
        }
        MEDIUM => {
            let mut c = Canvas::new(76, 82);
            bent_trunk(&mut c, 38.0, 77.0, 34.0, 3.5 * bend, (3.4, 2.0));
            for (dx, dy) in [(-16.0, 42.0), (17.0, 40.0)] {
                let from = 38.0 + bend * 2.0;
                tube(&mut c, &PLUM, 40, |t| (from + dx * t, 54.0 + (dy - 54.0) * smooth(t), 1.8 - t * 0.6));
            }
            let balls = [
                (33.0, 13.0, 9.5), (47.0, 17.0, 11.5), (21.0, 26.0, 13.0), (58.0, 32.0, 12.5), (39.0, 32.0, 14.5),
                (16.0, 41.0, 8.5),
            ];
            clouds(&mut c, &flip(&balls, 76.0), tones, 1010 + seed);
            sprite(c, (38, 77), 1.4, 19)
        }
        _ => {
            let mut c = Canvas::new(118, 116);
            bent_trunk(&mut c, 59.0, 110.0, 50.0, 5.0 * bend, (5.6, 3.4));
            for (dx, from, to) in [(-32.0, 80.0, 58.0), (30.0, 76.0, 54.0), (-14.0, 68.0, 44.0)] {
                let x = 59.0 + bend * 3.5;
                tube(&mut c, &PLUM, 70, |t| (x + dx * t, from + (to - from) * smooth(t), 2.9 - t * 1.3));
            }
            let balls = [
                (52.0, 17.0, 12.0), (71.0, 18.0, 13.0), (34.0, 26.0, 14.5), (89.0, 31.0, 14.0), (58.0, 31.0, 17.0),
                (19.0, 41.0, 12.5), (102.0, 48.0, 11.5), (76.0, 45.0, 15.5), (38.0, 47.0, 16.0), (58.0, 53.0, 11.0),
                (14.0, 54.0, 7.5), (91.0, 56.0, 8.0),
            ];
            clouds(&mut c, &flip(&balls, 118.0), tones, 1020 + seed);
            sprite(c, (59, 110), 1.5, 30)
        }
    }
}

/// The same clouds close to the ground, with a few berries of light.
fn bush(tones: &Tones, size: u8, seed: u32) -> Sprite {
    let (w, h, balls): (i32, i32, &[(f32, f32, f32)]) = if size == SMALL {
        (32, 24, &[(10.0, 13.0, 6.5), (21.0, 12.0, 7.5), (15.0, 17.0, 6.5), (25.0, 17.0, 4.5)])
    } else {
        (54, 32, &[
            (26.0, 13.0, 10.5), (13.0, 19.0, 9.0), (40.0, 18.0, 9.5), (22.0, 23.0, 8.0), (33.0, 24.0, 7.5),
            (46.0, 24.0, 5.0), (7.0, 24.0, 4.5),
        ])
    };
    let mut c = Canvas::new(w, h);
    clouds(&mut c, balls, tones, 1040 + seed);
    let foot = h - 5;
    for y in foot + 1..h {
        for x in 0..w {
            c.px[(y * w + x) as usize] = 0;
        }
    }
    for n in 0..size as i32 * 3 + 3 {
        let (x, y) = (5 + hash(n, 1, seed + 90) as i32 % (w - 10), 6 + hash(n, 2, seed + 90) as i32 % (h - 13));
        if c.solid(x, y) && c.solid(x + 1, y + 1) {
            c.glow(x, y, 0xFFF9E4);
            c.set(x + 1, y, tones[4]);
            c.set(x, y + 1, tones[1]);
        }
    }
    sprite(c, (w / 2, foot), 0.3, w / 2 - 5)
}

/// Curtains of leaves with a bead of light at the end of every other strand.
fn willow() -> Sprite {
    let mut c = Canvas::new(112, 108);
    bent_trunk(&mut c, 56.0, 102.0, 36.0, 6.0, (5.4, 3.4));
    let (cx, crown, wide) = (54.0, 40.0, 46.0);
    let mut beads = Vec::new();
    for x in 4..104 {
        let dx = (x as f32 - cx) / wide;
        if dx.abs() >= 1.0 {
            continue;
        }
        let top = crown - 32.0 * (1.0 - dx * dx).sqrt() - (dx * 11.0).cos().abs() * 2.5;
        for y in top as i32..104 {
            // Strands fan out over the crown, then hang straight.
            let spread = if (y as f32) < crown {
                let d = (crown - y as f32) / 32.0;
                dx / (1.0 - d * d).max(0.05).sqrt()
            } else {
                dx
            };
            let place = (spread + (y as f32 * 0.09 + spread * 4.0).sin() * 0.02 + 1.0) * 11.5;
            let (strand, across) = (place.floor() as i32, place.fract());
            let r = hash(strand, 3, 71);
            // Shorter in the middle, where the trunk shows.
            let hang = ((dx.abs() / 0.7).min(1.0) * PI / 2.0).sin() * 28.0 - (dx.abs() - 0.7).max(0.0) * 74.0;
            let end = 52.0 + hang + (r % 24) as f32;
            let left = (end - y as f32) / 9.0;
            if (across - 0.5).abs() > left.min(0.5) {
                if left <= 0.0 {
                    break;
                }
                continue;
            }
            if across > 0.4 && left < 0.16 && r % 2 == 0 {
                beads.push((x, y));
            }
            let leaf = (y + strand * 3) % 7 == 0;
            // Clumps of leaves catch the light.
            let clump = (noise(x + strand * 5, y, 12, 72) - 0.5) * 2.6;
            let level = 3.5 - (y as f32 - 8.0) / 34.0 - dx * 0.8 + clump + match across {
                a if a < 0.34 => 0.7,
                a if a > 0.78 => -1.3,
                _ => 0.0,
            } - leaf as i32 as f32 * 0.8;
            c.set(x, y, pick(&MINT, level));
        }
    }
    for (x, y) in beads {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            c.glow(x + dx, y + dy, 0xFFEFB0);
        }
    }
    sprite(c, (56, 102), 2.2, 30)
}

/// The hat of a mushroom. `peak` 2.0 is round, less is pointed, more is flat.
pub(crate) fn cap(c: &mut Canvas, x: f32, y: f32, wide: f32, high: f32, peak: f32, tones: &Tones, light: u32) {
    // The glowing underside first, then the dome over it.
    for py in 0..c.h {
        for px in 0..c.w {
            let (dx, dy) = ((px as f32 - x) / (wide - 1.5), (py as f32 - y) / (high * 0.32).max(1.5));
            if dx * dx + dy * dy <= 1.0 {
                let gill = (dx.abs() * wide * 0.4).fract() < 0.35;
                c.glow(px, py, if gill { mix(light, tones[1], 130) } else { light });
            }
        }
    }
    for py in 0..=y as i32 {
        for px in 0..c.w {
            let (dx, dy) = ((px as f32 - x) / wide, (py as f32 - y) / high);
            if dx * dx + dy.abs().powf(peak) <= 1.0 {
                let rim = py == y as i32;
                c.set(px, py, pick(tones, roundness(dx, dy * 0.9 + 0.1) - rim as i32 as f32));
            }
        }
    }
    let spots = [(-0.5, -0.4, 2.6), (0.08, -0.7, 2.0), (0.52, -0.36, 2.4), (0.0, -0.28, 1.5), (-0.78, -0.13, 1.3), (-0.2, -0.75, 1.0)];
    for (dx, dy, r) in spots {
        let r = r * wide / 24.0;
        if r < 0.8 {
            continue;
        }
        let (sx, sy) = (x + dx * wide, y + dy * high);
        for py in (sy - r) as i32..=(sy + r) as i32 {
            for px in (sx - r) as i32..=(sx + r) as i32 {
                let (ex, ey) = (px as f32 - sx, (py as f32 - sy) * 1.25);
                if ex * ex + ey * ey <= r * r && c.solid(px, py) {
                    c.glow(px, py, light);
                }
            }
        }
    }
}

fn mushroom(tones: &Tones, light: u32, size: u8) -> Sprite {
    const STEM: Tones = [0xA97C94, 0xCFA3A8, 0xEBC9BC, 0xFBE6D2, 0xFFF8EA];
    match size {
        SMALL => {
            let mut c = Canvas::new(34, 26);
            for (x, foot, up, wide) in [(9.0, 20.0, 7.0, 6.0), (26.0, 21.0, 5.0, 4.5), (17.0, 22.0, 12.0, 7.5)] {
                tube(&mut c, &STEM, 24, |t| (x, foot - t * up, 1.7 - t * 0.5));
                cap(&mut c, x, foot - up, wide, wide * 0.85, 1.7, tones, light);
            }
            sprite(c, (17, 22), 0.3, 10)
        }
        MEDIUM => {
            // Slender, with a pointed hat.
            let mut c = Canvas::new(46, 66);
            tube(&mut c, &STEM, 90, |t| (22.0 + (t * PI).sin() * 3.0, 60.0 - t * 34.0, 3.2 - t * 1.1));
            cap(&mut c, 22.5, 27.0, 17.0, 22.0, 1.45, tones, light);
            tube(&mut c, &STEM, 40, |t| (35.0 + t * 2.0, 60.0 - t * 14.0, 1.9 - t * 0.6));
            cap(&mut c, 37.0, 46.0, 7.0, 8.0, 1.5, tones, light);
            sprite(c, (24, 60), 0.6, 13)
        }
        _ => {
            // Wide enough to sit under.
            let mut c = Canvas::new(108, 98);
            tube(&mut c, &STEM, 150, |t| {
                let flare = (0.16 - t).max(0.0) * 16.0;
                (52.0 + (t * PI).sin() * 3.0, 91.0 - t * 48.0, 7.0 - t * 2.4 + flare)
            });
            for x in 40..65 {
                // A torn skirt around the stem.
                let edge = 60 + (hash(x / 2, 1, 73) % 4) as i32;
                for y in 57 - (x - 52).pow(2) / 60..edge - (x - 52).pow(2) / 40 {
                    c.set(x, y, STEM[if (x + y) % 5 == 0 { 2 } else { 3 }]);
                }
            }
            cap(&mut c, 53.0, 42.0, 48.0, 33.0, 2.4, tones, light);
            tube(&mut c, &STEM, 40, |t| (82.0 + t * 3.0, 91.0 - t * 17.0, 2.6 - t * 0.7));
            cap(&mut c, 85.0, 74.0, 11.0, 11.0, 1.7, tones, light);
            tube(&mut c, &STEM, 30, |t| (31.0 - t * 2.0, 92.0 - t * 8.0, 1.7 - t * 0.5));
            cap(&mut c, 29.0, 84.0, 6.0, 5.5, 1.7, tones, light);
            sprite(c, (52, 91), 0.3, 30)
        }
    }
}

/// A stem that ends in a big curl.
fn spiral(tones: &Tones, light: u32, size: u8) -> Sprite {
    let s = [0.72, 1.0, 1.42][size as usize % 3];
    let mut c = Canvas::new((52.0 * s) as i32, (88.0 * s) as i32);
    tube(&mut c, tones, (130.0 * s) as i32, |t| ((22.0 - smooth(t) * 13.0) * s, (83.0 - t * 59.0) * s, (4.6 - t * 1.7) * s));
    let curl = |t: f32| {
        let a = PI + t * 2.7 * TAU * 0.62;
        let r = 16.0 * (1.0 - t).powf(0.8);
        ((25.0 + a.cos() * r) * s, (24.0 + a.sin() * r) * s)
    };
    tube(&mut c, tones, (190.0 * s) as i32, |t| {
        let (x, y) = curl(t);
        (x, y, (2.9 - t * 1.3) * s)
    });
    if size == LARGE {
        // A young frond unrolls halfway up.
        tube(&mut c, tones, 120, |t| {
            let a = -PI / 2.0 + t * TAU * 1.15;
            let r = 9.5 * (1.0 - t).powf(0.7);
            (30.0 + a.cos() * r + t * 7.0, 76.0 - a.sin() * r - t * 4.0, 2.4 - t * 0.9)
        });
    }
    let bead = |c: &mut Canvas, x: f32, y: f32| {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            c.glow(x as i32 + dx, y as i32 + dy, light);
        }
    };
    let (x, y) = curl(1.0);
    bead(&mut c, x, y);
    // Drops of light along the outside.
    for n in 1..7 {
        let a = PI + n as f32 * 0.62;
        let r = 20.5 - n as f32 * 0.9;
        bead(&mut c, (25.0 + a.cos() * r) * s, (24.0 + a.sin() * r) * s);
    }
    let foot = ((22.0 * s) as i32, (83.0 * s) as i32);
    sprite(c, foot, 1.3, (10.0 * s) as i32)
}

/// Low plants. Without an outline, because they belong to the ground.
/// 0 to 3 are warm grass and flowers, 4 to 7 frosted grass and snowdrops.
fn tuft(look: usize) -> Sprite {
    const WARM: Tones = [0x9A4A66, 0xBE6278, 0xE08C8C, 0xF8BFA2, 0xFFEBCD];
    const COLD: Tones = [0x33427A, 0x4C619C, 0x7892C4, 0xB4CDEA, 0xF2FAFF];
    let mut c = Canvas::new(32, 24);
    let cold = look >= 4;
    let tones = if cold { &COLD } else { &WARM };
    let flowers = look % 4 >= 2;
    let seed = 500 + look as u32;
    let count = if flowers { 7 } else { 11 };
    for n in 0..count {
        let r = hash(n, 1, seed);
        let side = (n as f32 - (count - 1) as f32 / 2.0) / (count as f32 / 2.0);
        let tall = if flowers { 5.0 } else { 9.0 } + (1.0 - side.abs()) * 5.0 + (r % 4) as f32;
        let x0 = 15.5 + side * 6.0;
        for k in 0..=tall as i32 {
            let t = k as f32 / tall;
            let x = (x0 + side * 7.0 * t * t) as i32;
            c.set(x, 21 - k, tones[(t * 3.6) as usize]);
            if t < 0.35 {
                c.set(x + 1, 21 - k, tones[0]);
            }
        }
        if !flowers && r % 3 == 0 {
            // Feathery seed heads.
            let (x, y) = ((x0 + side * 7.0) as i32, 21 - tall as i32);
            for (dx, dy) in [(0, 0), (0, -1), (1, -1), (0, -2)] {
                c.set(x + dx, y + dy, tones[4]);
            }
        }
    }
    if flowers && !cold {
        let (petal, heart) = if look % 2 == 0 { (0xFFF3E0, 0xFFC24A) } else { (0xFFD07A, 0xE8703C) };
        for (x, y) in [(8, 12), (16, 7), (23, 11), (13, 15), (20, 16)] {
            c.line((15 + (x - 15) / 3, 20), (x, y + 1), WARM[0]);
            for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                c.set(x + dx, y + dy, petal);
            }
            c.set(x, y, heart);
        }
    } else if flowers {
        // Snowdrops hang their lit heads.
        for (x, y, side) in [(7, 9, -1), (15, 5, 1), (24, 9, 1), (12, 13, -1), (20, 13, 1)] {
            c.line((15 + (x - 15) / 3, 20), (x - side * 2, y - 1), COLD[1]);
            c.set(x - side, y - 2, COLD[1]);
            for (dx, dy) in [(0, -1), (-1, 0), (0, 0), (1, 0), (-1, 1), (1, 1)] {
                c.glow(x + dx, y + dy, if dy == 1 { 0xFFFFFF } else { 0xB6ECFF });
            }
        }
    }
    Sprite { art: c, foot: (15, 21), sway: 1.0, shadow: 0, hover: (0, 0.0), roots: Vec::new() }.rooted(1)
}

/// One boulder with flat faces and something soft growing on its top.
fn boulder(c: &mut Canvas, cx: f32, cy: f32, rx: f32, ry: f32, tones: &Tones, cover: &Tones, seed: u32) {
    for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 {
        for x in (cx - rx) as i32 - 1..=(cx + rx) as i32 + 1 {
            let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
            let rough = noise(x, y, 5, seed) - 0.5;
            if dx.abs().powf(2.6) + dy.abs().powf(2.2) + rough * 0.35 > 1.0 {
                continue;
            }
            // Faces: the top, the left and the right.
            let bend = (noise(x, 0, 6, seed + 1) - 0.5) * 0.5;
            let top = -0.12 + dx * 0.28 + bend;
            let level = if dy < top { 3.4 } else if dx < -0.05 + bend + dy * 0.3 { 2.3 } else { 1.1 };
            let edge = (dy - top).abs() < 0.9 / ry;
            let soft = -0.45 + (noise(x, 0, 4, seed + 2) - 0.5) * 0.7;
            let color = if dy < soft {
                pick(cover, 3.6 - (dy + 1.0) * 2.0 + rough)
            } else {
                pick(tones, level + edge as i32 as f32 * 0.8 + rough * 0.8)
            };
            c.set(x, y, color);
        }
    }
}

/// 0 and 1 are warm, 2 and 3 cold; the odd ones are small.
fn rock(look: usize) -> Sprite {
    let (tones, cover) = if look < 2 { (&PLUM, &CORAL) } else { (&SLATE, &BONE) };
    let seed = 520 + look as u32 * 5;
    if look % 2 == 0 {
        let mut c = Canvas::new(46, 30);
        boulder(&mut c, 19.0, 14.0, 13.0, 11.0, tones, cover, seed);
        boulder(&mut c, 34.0, 19.0, 8.0, 6.5, tones, cover, seed + 9);
        sprite(c, (21, 25), 0.0, 17)
    } else {
        let mut c = Canvas::new(26, 18);
        boulder(&mut c, 10.0, 8.5, 6.5, 6.0, tones, cover, seed);
        boulder(&mut c, 19.0, 11.0, 4.0, 3.6, tones, cover, seed + 9);
        sprite(c, (12, 14), 0.0, 9)
    }
}

/// A jellyfish of light on a string.
fn lantern(variant: usize) -> Sprite {
    let mut c = Canvas::new(24, 56);
    let tones: Tones = [
        [0xC9603C, 0xF0913F, 0xFFBE5C, 0xFFE08E, 0xFFF9DC],
        [0xC4587E, 0xEE86A0, 0xFFB3B8, 0xFFD8CE, 0xFFF6EC],
        [0x3A6FC4, 0x55A6E6, 0x86D6F6, 0xBDF2FF, 0xF4FFFF],
        [0x6A4CC8, 0x9674EA, 0xBEA2FA, 0xDFCDFF, 0xFAF4FF],
    ][variant];
    // The string and its peg.
    for y in 20..50 {
        let x = 12 + ((y as f32 * 0.23).sin() * 1.3) as i32;
        c.set(x, y, PLUM[2 + (y % 3 == 0) as usize]);
    }
    c.rect(10, 49, 5, 3, PLUM[1]);
    c.rect(11, 48, 3, 1, PLUM[3]);
    for (n, x) in [5, 8, 11, 14, 17].into_iter().enumerate() {
        for y in 14..24 + (n as i32 * 7) % 5 {
            let wave = ((y as f32 * 0.6 + n as f32 * 2.0).sin() * 1.2).round() as i32;
            if (y + n as i32) % 5 != 4 {
                c.glow(x + wave, y, tones[if y < 19 { 2 } else { 1 }]);
            }
        }
    }
    for y in 0..18 {
        for x in 0..24 {
            let (dx, dy) = ((x as f32 - 11.5) / 9.0, (y as f32 - 11.0) / if y <= 11 { 9.0 } else { 4.5 });
            if dx * dx + dy * dy <= 1.0 {
                let frill = y > 11 && (x + 1) % 4 == 0;
                c.glow(x, y, if frill { tones[1] } else { pick(&tones, roundness(dx, dy) + 0.6) });
            }
        }
    }
    sprite(c, (12, 51), 0.8, 5).hovering(40, 1.8)
}

/// A board cut into the shape of a fish.
fn sign() -> Sprite {
    let mut c = Canvas::new(40, 38);
    tube(&mut c, &PLUM, 60, |t| (19.0 + (t * PI).sin() * 1.5, 33.0 - t * 28.0, 1.8));
    for y in 4..24i32 {
        for x in 1..39 {
            let (dx, dy) = ((x as f32 - 22.0) / 14.0, (y as f32 - 14.0) / 7.5);
            let tail = x < 11 && (y - 14).abs() <= (12 - x) * 3 / 4 + 1 && x > 2;
            if dx * dx + dy * dy <= 1.0 || tail {
                let grain = (y * 3 + (x / 7) * 2) % 8 == 0;
                c.set(x, y, pick(&FUR, 3.2 - dy * 1.1 - grain as i32 as f32));
            }
        }
    }
    c.set(30, 12, PLUM[0]);
    c.set(31, 12, PLUM[0]);
    c.set(30, 13, PLUM[0]);
    for (x, y) in [(24, 10), (23, 12), (23, 14), (23, 16), (24, 18)] {
        c.set(x, y, FUR[1]);
    }
    for x in [16, 19] {
        c.set(x, 14, FUR[0]);
        c.set(x, 17, FUR[1]);
    }
    sprite(c, (19, 33), 0.0, 7)
}

/// A six-sided crystal: `lean` from upright, its length and half width.
pub(crate) fn prism(c: &mut Canvas, base: (f32, f32), lean: f32, long: f32, half: f32, tones: &Tones, edge: u32) {
    let (ax, ay) = (lean.sin(), -lean.cos());
    let tip = half * 2.3;
    let ridge = -half * 0.2;
    let reach = (long + half) as i32 + 2;
    for y in base.1 as i32 - reach..=base.1 as i32 + 3 {
        for x in base.0 as i32 - reach..=base.0 as i32 + reach {
            let (dx, dy) = (x as f32 - base.0, y as f32 - base.1);
            let along = dx * ax + dy * ay;
            let across = -dx * ay + dy * ax;
            if along < -2.0 || along > long {
                continue;
            }
            let narrow = ((long - along) / tip).min(1.0);
            let (left, right) = (ridge + (-half - ridge) * narrow, ridge + (half - ridge) * narrow);
            if across < left || across > right {
                continue;
            }
            let end = (narrow < 1.0) as i32 as f32;
            let split = ridge + (half * 0.55 - ridge) * narrow;
            let level = match across {
                a if a < ridge => 3.0,
                a if a < split => 2.0,
                _ => 0.9,
            } + end * 0.9;
            let deep = (1.0 - along / long).clamp(0.0, 1.0).powi(2);
            let color = mix(pick(tones, level), tones[0], (deep * 150.0) as i32);
            // Light runs up the edges.
            if (across - ridge).abs() < 0.55 && along > long * 0.12 {
                c.glow(x, y, mix(edge, tones[2], (deep * 256.0) as i32));
            } else {
                c.set(x, y, color);
            }
        }
    }
}

fn crystal(tones: &Tones, size: u8) -> Sprite {
    let edge = if tones[4] == ICE[4] { 0xE4FFFF } else { 0xFFECFF };
    // Foot, lean, length and half width; the ones in front come last.
    let (w, h, shards): (i32, i32, &[(f32, f32, f32, f32, f32)]) = match size {
        SMALL => (36, 34, &[(16.0, 27.0, -0.12, 23.0, 3.8), (21.0, 28.0, 0.5, 14.0, 2.8), (12.0, 28.0, -0.7, 9.0, 2.2)]),
        MEDIUM => (62, 62, &[
            (37.0, 53.0, 0.42, 34.0, 4.6), (27.0, 54.0, -0.1, 47.0, 6.4), (19.0, 55.0, -0.6, 24.0, 4.0),
            (36.0, 56.0, 0.16, 20.0, 4.0), (45.0, 56.0, 0.85, 13.0, 2.8),
        ]),
        _ => (100, 98, &[
            (62.0, 87.0, 0.34, 58.0, 6.6), (34.0, 87.0, -0.46, 46.0, 6.0), (48.0, 89.0, -0.08, 80.0, 9.6),
            (66.0, 90.0, 0.7, 34.0, 5.2), (30.0, 90.0, -0.86, 25.0, 4.2), (57.0, 91.0, 0.14, 34.0, 6.2),
            (40.0, 92.0, -0.24, 21.0, 4.6), (76.0, 91.0, 0.95, 16.0, 3.4),
        ]),
    };
    let mut c = Canvas::new(w, h);
    for &(x, y, lean, long, half) in shards {
        // A thin dark seam keeps neighbours apart.
        prism(&mut c, (x, y + 1.0), lean, long + 1.6, half + 1.0, &[tones[0]; 5], tones[0]);
        prism(&mut c, (x, y), lean, long, half, tones, edge);
    }
    let foot = (w / 2, shards.iter().map(|s| s.1 as i32).max().unwrap_or(h - 6));
    for y in foot.1 + 1..h {
        for x in 0..w {
            c.px[(y * w + x) as usize] = 0;
        }
    }
    sprite(c, foot, 0.0, w * 3 / 8)
}

fn bone_tree(size: u8) -> Sprite {
    let (w, h, long, half, last) = match size {
        SMALL => (50, 56, 15.0, 2.3, 3),
        MEDIUM => (84, 90, 24.0, 3.7, 4),
        _ => (124, 126, 34.0, 5.6, 5),
    };
    let seed = 1003 + size as u32 * 17;
    let mut c = Canvas::new(w, h);
    let (x0, y0) = (w as f32 / 2.0, h as f32 - 7.0);
    // Roots reach out over the ground.
    for (dx, dy) in [(-3.6, 0.6), (3.4, 0.9), (1.2, 1.5)] {
        tube(&mut c, &BONE, 60, |t| {
            (x0 + dx * half * t, y0 - half * 1.6 * (1.0 - t).powi(2) + dy * t, half * (0.8 - t * 0.6))
        });
    }
    let mut tips = Vec::new();
    let mut todo = vec![(x0, y0, -PI / 2.0, long, half, 0)];
    while let Some((x, y, angle, long, half, depth)) = todo.pop() {
        let part = |k: i32| hash(x as i32 * 7 + depth, y as i32 * 3 + k, seed) as f32 / u32::MAX as f32;
        let bend = (part(1) - 0.5) * 0.7;
        let (mut ex, mut ey) = (x, y);
        let steps = (long * 2.0) as i32;
        for n in 0..=steps {
            let t = n as f32 / steps as f32;
            let a = angle + bend * t;
            ex += a.cos() * 0.5;
            ey += a.sin() * 0.5;
            let r = (half * (1.0 - t * 0.35)).max(0.55);
            for py in (ey - r).round() as i32..=(ey + r).round() as i32 {
                for px in (ex - r).round() as i32..=(ex + r).round() as i32 {
                    let bark = half > 2.0 && (py + (noise(px * 3, py, 6, seed) * 5.0) as i32) % 9 == 0;
                    let level = 3.0 - (px as f32 - ex) / r * 1.3 - bark as i32 as f32;
                    c.set(px, py, pick(&BONE, level));
                }
            }
        }
        if depth == last {
            tips.push((ex as i32, ey as i32));
            continue;
        }
        let spread = 0.4 + part(2) * 0.34;
        for side in [-1.0, 1.0] {
            let turn = angle + bend + side * spread;
            todo.push((ex, ey, turn, long * (0.62 + part(3) * 0.14), half * 0.62, depth + 1));
        }
    }
    for (x, y) in tips {
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            c.glow(x + dx, y + dy, 0xB4F4FF);
        }
    }
    sprite(c, (w / 2, h - 6), 1.0, w / 7 + 2)
}

/// How tall each watcher is, and how far its top leans.
const WATCHERS: [(i32, f32); 4] = [(62, 2.5), (52, -3.0), (45, 3.5), (57, -1.5)];

/// Where the eye of a watcher is, from its foot.
pub fn watcher_eye(look: usize, flip: bool) -> (i32, i32) {
    let (tall, lean) = WATCHERS[look % 4];
    let x = (lean * 0.62) as i32;
    (if flip { -x } else { x }, -tall * 31 / 50)
}

fn watcher(look: usize) -> Sprite {
    let mut c = Canvas::new(42, 74);
    let (tall, lean) = WATCHERS[look % 4];
    let seed = 540 + look as u32 * 3;
    let (foot, eye) = (68, watcher_eye(look, false));
    let (ex, ey) = (21 + eye.0, foot + eye.1);
    for y in foot - tall..=foot {
        let t = (y - foot + tall) as f32 / tall as f32;
        // Narrow and round at the top, heavy at the bottom, worn at the sides.
        let crown = (1.0 - (1.0 - (t / 0.2).min(1.0)).powi(2)).sqrt();
        let half = (9.0 + t * 4.5) * crown;
        let middle = 20.5 + lean * (1.0 - t);
        let worn = |side: i32| (noise(y, side, 7, seed) - 0.5) * 3.4;
        // One shoulder has broken off.
        let chip = if t < 0.24 { (0.24 - t) * 16.0 } else { 0.0 };
        let (left, right) = (middle - half - worn(0), middle + half + worn(40) - chip);
        for x in left.round() as i32..=right.round() as i32 {
            let across = (x as f32 - middle) / half.max(1.0);
            let rough = noise(x, y, 5, seed + 1) - 0.5;
            let face = if across < -0.45 { 3.9 } else if across < 0.42 { 2.8 } else { 1.7 };
            let mut level = face + (0.35 - t) * 1.1 + rough * 1.3;
            let (dx, dy) = ((x - ex) as f32, (y - ey) as f32 * 1.15);
            let ring = (dx * dx + dy * dy).sqrt();
            // Rings carved around the eye.
            if ring > 8.0 && ring < 21.0 && ring % 4.0 < 1.0 {
                level -= 1.0;
            }
            let snow = t < 0.09 + (noise(x, 0, 4, seed + 2) - 0.5) * 0.14;
            c.set(x, y, if snow { BONE[3 + (across < 0.2) as usize] } else { pick(&SLATE, level) });
        }
    }
    // The closed lid; the open eye is drawn over it.
    c.ellipse(ex as f32, ey as f32, 6.5, 4.2, SLATE[1]);
    for dx in -5..=5i32 {
        c.set(ex + dx, ey + 1 + (dx.abs() < 4) as i32, SLATE[0]);
    }
    boulder(&mut c, 8.0, 65.0, 5.0, 4.0, &SLATE, &BONE, seed + 5);
    boulder(&mut c, 35.0, 66.0, 4.0, 3.0, &SLATE, &BONE, seed + 6);
    sprite(c, (21, 68), 0.0, 15)
}

/// A pair of ribs that lean towards each other over the way.
fn rib(look: usize) -> Sprite {
    let s = [0.86, 1.0, 0.96, 0.8][look % 4];
    let mut c = Canvas::new(116, 100);
    for side in [-1.0f32, 1.0] {
        // The last pair has lost the end of one of them.
        let end = if look == 3 && side > 0.0 { 0.52 } else { 1.0 };
        tube(&mut c, &BONE, 300, |t| {
            let t = t * end;
            let a = t * PI * 0.46;
            let thick = (6.4 * (1.0 - t).powf(0.75) + 1.0) * (1.0 + (t * 40.0).sin() * 0.03);
            (58.0 + side * (a.cos().powf(0.8) * 48.0 - 2.0) * s, 93.0 - a.sin() * 84.0 * s, thick * s)
        });
        for n in 0..3 {
            // Cracks and pits.
            let t = 0.12 + n as f32 * 0.2;
            let a = t * PI * 0.46;
            let (x, y) = (58.0 + side * (a.cos().powf(0.8) * 48.0 - 2.0) * s, 93.0 - a.sin() * 84.0 * s);
            c.line((x as i32 - 2, y as i32), (x as i32 + 1, y as i32 + 2), BONE[0]);
        }
    }
    let mut it = sprite(c, (58, 93), 0.0, 0);
    // Snow lies where they enter the ground.
    it.roots.retain(|r| r.1 >= 90);
    it
}

/// The head of a star whale, half sunk into the ground.
fn skull() -> Sprite {
    let mut c = Canvas::new(92, 58);
    // The long jaw first, then the round back of the head.
    for x in 4..60 {
        let t = (x - 4) as f32 / 56.0;
        let top = 38.0 - smooth(t) * 24.0;
        let bottom = 47.0 - t * 5.0;
        for y in top as i32..=bottom as i32 {
            let d = (y as f32 - top) / (bottom - top);
            let groove = (d - 0.42).abs() < 0.05 && t < 0.72 && t > 0.1;
            c.set(x, y, pick(&BONE, 3.9 - d * 2.6 - groove as i32 as f32 * 1.6));
        }
        // The lower jaw, with a dark gap above it.
        for y in bottom as i32 + 1..53 {
            c.set(x, y, if y < bottom as i32 + 3 { SLATE[0] } else { pick(&BONE, 1.9 - t) });
        }
    }
    for y in 0..53 {
        for x in 36..92 {
            let (dx, dy) = ((x as f32 - 63.0) / 24.0, (y as f32 - 30.0) / 23.0);
            if dx * dx + dy * dy <= 1.0 {
                let pit = noise(x, y, 6, 560) > 0.72;
                c.set(x, y, pick(&BONE, roundness(dx, dy) + 0.6 - pit as i32 as f32 * 0.8));
            }
        }
    }
    // The empty eye still holds a bit of sky.
    c.ellipse(53.0, 31.0, 7.6, 6.6, BONE[0]);
    for y in 24..39 {
        for x in 44..63 {
            let (dx, dy) = ((x as f32 - 53.0) / 6.4, (y as f32 - 31.5) / 5.4);
            if dx * dx + dy * dy <= 1.0 {
                let star = (x * 7 + y * 13) % 29 == 0;
                c.glow(x, y, if star { 0xDFF6FF } else { mix(0x17133C, 0x3E3A8C, ((dy + 1.0) * 128.0) as i32) });
            }
        }
    }
    c.line((70, 12), (74, 20), BONE[0]);
    c.line((74, 20), (71, 26), BONE[0]);
    c.line((74, 20), (79, 23), BONE[1]);
    // Snow on the crown.
    for x in 48..84i32 {
        let lid = 7 + (x - 63).pow(2) / 26;
        for y in lid..lid + 2 + (noise(x, 0, 4, 561) * 4.0) as i32 {
            if c.solid(x, y) {
                c.set(x, y, 0xFFFFFF);
            }
        }
    }
    sprite(c, (50, 52), 0.0, 40)
}

/// A door that stands alone, with the night behind it.
fn door() -> Sprite {
    let mut c = Canvas::new(60, 76);
    let inside = |x: i32, y: i32, grow: f32| {
        let dx = (x as f32 - 24.0) / (13.0 + grow);
        let top = (y as f32 - 24.0) / (16.0 + grow);
        dx.abs() <= 1.0 && y < 71 && (y >= 24 || dx * dx + top * top <= 1.0)
    };
    for y in 0..72 {
        for x in 0..60 {
            if inside(x, y, 0.0) {
                let depth = (y as f32 - 8.0) / 62.0 + (noise(x, y, 8, 51) - 0.5) * 0.5;
                let sky = [0x1A1240, 0x3A2378, 0x7A3E9E, 0xD9689C, 0xFFB98E];
                let level = depth * 4.6 + bayer(x, y) as f32 / 18.0 - 0.4;
                let star = hash(x, y, 52) % 41 == 0 && depth < 0.6;
                c.glow(x, y, if star { 0xFFFBE8 } else { pick(&sky, level) });
            } else if inside(x, y, 4.0) {
                let level = if x < 24 { 3.4 } else { 1.8 } - (y % 9 == 0) as i32 as f32;
                c.set(x, y, pick(&BONE, level));
            }
        }
    }
    // The leaf of the door, open to the right.
    for x in 38..54 {
        let t = (x - 38) as f32 / 16.0;
        let top = 21.0 - t * 4.0 - (t * PI * 0.5).cos() * 1.0;
        for y in top as i32..(71.0 + t * 3.0) as i32 {
            let edge = x == 38 || x >= 52 || y < top as i32 + 2 || (y - 21) % 17 == 0;
            c.set(x, y, if edge { PLUM[1] } else { PLUM[2 + (x % 5 == 0) as usize] });
        }
    }
    c.glow(50, 48, 0xFFE08E);
    c.glow(50, 49, 0xFFE08E);
    sprite(c, (24, 71), 0.0, 15)
}

/// Steps of floating stone that lead up into the sky.
fn stairs() -> Sprite {
    let mut c = Canvas::new(136, 104);
    for n in (0..7).rev() {
        let size = 1.0 - n as f32 * 0.045;
        let (cx, cy) = (18.0 + n as f32 * 16.5, 84.0 - n as f32 * 11.5);
        let (rx, ry) = (14.0 * size, 5.0 * size);
        let mut step = Canvas::new(136, 104);
        for y in cy as i32 - 6..cy as i32 + 20 {
            for x in cx as i32 - 16..=cx as i32 + 16 {
                let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                let rough = (noise(x, 0, 3, 570 + n as u32) - 0.5) * 5.0;
                let deep = (y as f32 - cy) - ry * (1.0 - dx * dx).max(0.0).sqrt();
                if dx.abs() <= 1.0 && deep > 0.0 && deep < (1.0 - dx.abs()) * 11.0 * size + 2.0 + rough * 0.4 {
                    step.set(x, y, pick(&SLATE, 3.0 - dx * 1.4 - deep * 0.16));
                }
                if dx * dx + dy * dy <= 1.0 {
                    let crack = hash(x / 5, y / 2 + n, 53) % 5 == 0;
                    step.set(x, y, ICE[if crack || dy > 0.6 { 3 } else { 4 }]);
                }
            }
        }
        // A thin light runs around the edge.
        for k in 0..60 {
            let a = k as f32 / 60.0 * PI;
            step.glow((cx + a.cos() * rx) as i32, (cy + a.sin() * ry) as i32, 0xC9F7FF);
        }
        step.outline();
        c.draw(&step, 0, 0, false);
    }
    Sprite { art: c, foot: (18, 88), sway: 0.0, shadow: 14, hover: (76, 1.6), roots: Vec::new() }
}

/// The white tree on the island that holds a moon of its own.
fn moon_tree() -> Sprite {
    let mut c = Canvas::new(148, 150);
    let (cx, cy) = (74.0, 62.0);
    bent_trunk(&mut c, 74.0, 143.0, 98.0, 0.0, (8.5, 6.5));
    // Over the plum trunk of the other trees comes a white bark.
    for y in 0..150 {
        for x in 0..148 {
            if c.solid(x, y) {
                let grain = noise(x * 2, y / 3, 4, 54);
                c.set(x, y, pick(&BONE, 3.2 - (x as f32 - 74.0) / 5.0 + grain - 0.5));
            }
        }
    }
    // Two arms close to a ring.
    for side in [-1.0, 1.0] {
        tube(&mut c, &BONE, 330, |t| {
            let a = PI / 2.0 - side * t * PI * 0.94;
            (cx + a.cos() * 37.0, cy + a.sin() * 37.0, 6.0 - t * 3.6)
        });
    }
    // Threads of light hang from the ring.
    for n in 0..23 {
        let x = 20 + n * 5;
        let long = 30 + (hash(n, 1, 55) % 34) as i32;
        let from = 30 + ((x - 74).abs() / 3);
        if (x - 74).abs() < 30 && n % 2 == 0 {
            continue;
        }
        for y in from..from + long {
            match (y + n * 3) % 7 {
                0 => c.glow(x, y, 0xF6E9FF),
                1..=4 => c.set(x, y, LILAC[1 + (y % 2) as usize]),
                _ => {}
            }
        }
    }
    let crown = [
        (74.0, 14.0, 13.0), (52.0, 18.0, 13.0), (97.0, 18.0, 13.5), (33.0, 32.0, 13.0), (115.0, 32.0, 13.0),
        (24.0, 49.0, 10.0), (124.0, 50.0, 10.0), (63.0, 25.0, 10.0), (86.0, 25.0, 10.0),
    ];
    clouds(&mut c, &crown, &LILAC, 56);
    for y in 0..150 {
        for x in 0..148 {
            let (dx, dy) = ((x as f32 - cx) / 17.0, (y as f32 - cy) / 17.0);
            if dx * dx + dy * dy <= 1.0 {
                let pit = noise(x, y, 7, 57) > 0.62;
                let level = roundness(dx, dy) + 1.0 - pit as i32 as f32;
                c.glow(x, y, pick(&[0xC9A9E6, 0xE6C6EC, 0xFCE3E2, 0xFFF4DC, 0xFFFFF4], level));
            }
        }
    }
    sprite(c, (74, 143), 0.8, 34)
}

fn fire() -> Sprite {
    let mut c = Canvas::new(34, 24);
    for y in 6..21 {
        for x in 0..34 {
            let (dx, dy) = ((x as f32 - 16.5) / 14.0, (y as f32 - 8.0) / 12.0);
            if dx * dx + dy * dy <= 1.0 {
                c.set(x, y, pick(&PLUM, 2.6 - dx * 1.6 - dy * 1.4));
            }
        }
    }
    c.ellipse(16.5, 8.5, 13.0, 4.6, PLUM[0]);
    c.ellipse(16.5, 9.0, 10.0, 3.0, 0xE8703C);
    c.ellipse(16.5, 9.0, 6.0, 1.8, 0xFFC25A);
    for x in [6, 11, 16, 21, 26] {
        let y = 15 - ((x - 16) * (x - 16)) / 40;
        c.glow(x, y, 0xFFC98A);
        c.glow(x, y + 1, 0xE88484);
    }
    sprite(c, (16, 20), 0.0, 13)
}

fn cushion(variant: usize) -> Sprite {
    let mut c = Canvas::new(26, 18);
    let tones = [&MINT, &LILAC, &APRICOT, &CORAL][variant];
    for (rx, ry, y, lift) in [(10.5, 5.5, 9.5, 0.0), (9.0, 4.0, 7.5, 0.8)] {
        for py in 0..18 {
            for px in 0..26 {
                let (dx, dy) = ((px as f32 - 12.5) / rx, (py as f32 - y) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    c.set(px, py, pick(tones, roundness(dx, dy) + lift - 0.4));
                }
            }
        }
    }
    c.rect(12, 7, 2, 1, tones[0]);
    for x in [2, 22] {
        c.rect(x, 11, 2, 3, 0xFFE9C9);
    }
    sprite(c, (12, 14), 0.0, 10)
}

/// A crescent lying on its back, soft enough to sit on.
fn moon_bench() -> Sprite {
    let mut c = Canvas::new(52, 34);
    for y in 0..32 {
        for x in 0..52 {
            let (dx, dy) = ((x as f32 - 25.5) / 22.0, (y as f32 - 6.0) / 22.0);
            let (hx, hy) = ((x as f32 - 25.5) / 19.5, (y as f32 + 1.0) / 18.0);
            if dx * dx + dy * dy <= 1.0 && hx * hx + hy * hy > 1.0 {
                let level = 3.6 - dy * 2.4 - dx * 0.9 - (noise(x, y, 5, 58) > 0.66) as i32 as f32;
                c.glow(x, y, pick(&[0xD79A6A, 0xF0C07C, 0xFBDD98, 0xFFF0BE, 0xFFFBE4], level));
            }
        }
    }
    sprite(c, (25, 28), 0.0, 18)
}

fn paper_boat() -> Sprite {
    let mut c = Canvas::new(74, 50);
    let paper = |c: &mut Canvas, x: i32, y: i32, base: u32| {
        // Faint lines of writing.
        let line = (y + x / 9) % 5 == 0 && hash(x / 6, y / 5, 59) % 4 != 0;
        c.set(x, y, if line { mix(base, 0x8E7FC0, 120) } else { base });
    };
    for y in 4..34 {
        let half = (y - 4) * 17 / 30;
        for x in 37 - half..=37 + half {
            paper(&mut c, x, y, if x < 37 { 0xFFF9EC } else { 0xDDD0EA });
        }
    }
    for y in 22..44 {
        let t = (y - 22) as f32 / 22.0;
        let half = (33.0 - t * 14.0) as i32;
        for x in 37 - half..=37 + half {
            let dip = ((37 - x).abs() as f32 / 33.0 * 9.0) as i32;
            if y < 31 - dip {
                continue;
            }
            paper(&mut c, x, y, if x < 37 { 0xF6E8F0 } else { 0xC4B4DE });
        }
    }
    c.line((37, 31), (37, 43), 0xA795CC);
    // A lantern at the bow.
    c.line((66, 24), (66, 14), PLUM[1]);
    c.ellipse(66.0, 11.5, 2.6, 3.0, 0xFFE08E);
    for (dx, dy) in [(-1, 0), (0, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, 1)] {
        c.glow(66 + dx, 11 + dy, 0xFFF4C8);
    }
    sprite(c, (37, 42), 0.0, 0).hovering(50, 1.2).afloat()
}

/// Where smoke and sleepy letters rise from the sleeper, from its foot.
pub const SLEEPER_CHIMNEY: (i32, i32) = (28, -84);
pub const SLEEPER_NOSE: (i32, i32) = (-40, -44);

fn sleeper() -> Sprite {
    let mut c = Canvas::new(172, 110);
    // A crooked chimney behind the back.
    tube(&mut c, &PLUM, 60, |t| (114.0 + (t * PI).sin() * 3.0, 44.0 - t * 26.0, 4.2));
    c.rect(109, 13, 12, 4, PLUM[3]);
    c.rect(109, 16, 12, 1, PLUM[0]);
    let body = |x: i32, y: i32, cx: f32, cy: f32, rx: f32, ry: f32| {
        let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
        (dx * dx + dy * dy <= 1.0).then_some((dx, dy))
    };
    // Fur lies in long strokes that follow the round of the body.
    let fur = |dx: f32, dy: f32, x: i32, y: i32| {
        let stroke = (dx * dx * 5.0 - dy * 9.0 + noise(x, y, 13, 60) * 2.2).rem_euclid(1.0);
        roundness(dx, dy) - if stroke < 0.16 { 0.9 } else { 0.0 }
    };
    // The tail, curled up behind.
    for y in 0..110 {
        for x in 0..172 {
            for (cx, cy, rx, ry, extra) in [(146.0, 62.0, 17.0, 24.0, 0.0), (152.0, 40.0, 12.0, 15.0, 1.2)] {
                if let Some((dx, dy)) = body(x, y, cx, cy, rx, ry) {
                    c.set(x, y, pick(&FUR, fur(dx, dy, x, y) + extra));
                }
            }
        }
    }
    for y in 0..106 {
        for x in 0..172 {
            if let Some((dx, dy)) = body(x, y, 88.0, 70.0, 64.0, 42.0) {
                c.set(x, y, pick(&FUR, fur(dx, dy, x, y)));
            }
        }
    }
    // A garden on the back.
    for y in 0..60 {
        for x in 50..140 {
            if let Some((_, dy)) = body(x, y, 88.0, 70.0, 63.0, 42.0) {
                let edge = -0.66 + (noise(x, 0, 9, 61) - 0.5) * 0.34;
                if dy < edge {
                    let level = 2.0 + (edge - dy) * 7.0 + (hash(x / 2, y / 2, 62) % 3) as f32 * 0.5;
                    c.set(x, y, pick(&MINT, level));
                }
            }
        }
    }
    for (x, y, color) in [(70, 34, 0xFFE9C9), (80, 31, 0xF8B09A), (92, 30, 0xFFF1DC), (101, 33, 0xF2A7C8), (62, 40, 0xF2A7C8)] {
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            c.set(x + dx, y + dy, color);
        }
        c.glow(x, y, 0xFFC24A);
    }
    // A hind paw and a front paw.
    for (cx, cy, rx, ry) in [(134.0, 99.0, 17.0, 7.0), (62.0, 101.0, 16.0, 6.0)] {
        for y in 80..110 {
            for x in 30..160 {
                if let Some((dx, dy)) = body(x, y, cx, cy, rx, ry) {
                    c.set(x, y, pick(&FUR, roundness(dx, dy) + 0.9 - (dx > 0.3 && (dx * 9.0) as i32 % 3 == 0) as i32 as f32));
                }
            }
        }
    }
    // The head rests on the paw.
    let ear = |c: &mut Canvas, x0: f32, lean: f32| {
        for y in 34..66 {
            let t = (y - 34) as f32 / 32.0;
            let half = 2.0 + t * 9.0;
            let middle = x0 + lean * (1.0 - t);
            for x in (middle - half) as i32..=(middle + half) as i32 {
                let inner = ((x as f32 - middle) / half).abs() < 0.45 && t > 0.25;
                c.set(x, y, if inner { CORAL[2] } else { FUR[1 + (x as f32 <= middle) as usize] });
            }
        }
    };
    ear(&mut c, 28.0, -5.0);
    ear(&mut c, 60.0, 6.0);
    for y in 0..110 {
        for x in 0..110 {
            if let Some((dx, dy)) = body(x, y, 44.0, 76.0, 30.0, 23.0) {
                c.set(x, y, pick(&FUR, fur(dx, dy, x, y) + 0.4));
            }
        }
    }
    for y in 0..110 {
        for x in 0..110 {
            if let Some((dx, dy)) = body(x, y, 44.0, 87.0, 17.0, 11.0) {
                c.set(x, y, pick(&FUR, roundness(dx, dy) * 0.6 + 2.3));
            }
        }
    }
    c.ellipse(44.0, 81.5, 5.0, 3.2, 0x3B2147);
    c.rect(41, 80, 3, 1, 0xA3719B);
    c.line((44, 85), (44, 88), 0x7A4D7C);
    for (from, to) in [((38, 88), (40, 90)), ((40, 90), (43, 89)), ((45, 89), (48, 90)), ((48, 90), (50, 88))] {
        c.line(from, to, 0x7A4D7C);
    }
    // Closed, happy eyes and rosy cheeks.
    for x0 in [23, 56] {
        for dx in 0..10 {
            let y = 73 + ((dx as f32 - 4.5).powi(2) * -0.13 + 2.6) as i32;
            c.set(x0 + dx, y, 0x3B2147);
            c.set(x0 + dx, y + 1, 0x3B2147);
        }
    }
    for x in [22.0, 66.0] {
        c.ellipse(x, 82.0, 4.5, 2.6, 0xF08E86);
    }
    // A round door in the belly, a step and two round windows.
    c.ellipse(104.0, 88.0, 12.5, 15.5, PLUM[1]);
    c.ellipse(104.0, 88.0, 10.5, 13.5, 0xC75C72);
    for x in [99, 104, 109] {
        for y in 74..102 {
            if c.get(x, y) & 0xFF_FFFF == 0xC75C72 {
                c.set(x, y, 0x9E4262);
            }
        }
    }
    c.glow(111, 89, 0xFFE08E);
    c.glow(111, 90, 0xFFE08E);
    c.rect(92, 101, 25, 5, 0xF6CDA8);
    c.rect(92, 101, 25, 1, 0xFFE6C8);
    for (x, y, r) in [(83.0f32, 78.0f32, 6.5f32), (127.0, 74.0, 7.5)] {
        c.ellipse(x, y, r + 1.8, r + 1.8, PLUM[1]);
        for py in (y - r) as i32..=(y + r) as i32 {
            for px in (x - r) as i32..=(x + r) as i32 {
                let (dx, dy) = (px as f32 - x, py as f32 - y);
                if dx * dx + dy * dy <= r * r {
                    let bar = dx.abs() < 0.6 || dy.abs() < 0.6;
                    c.glow(px, py, if bar { 0xB9683F } else if dy < -r * 0.3 { 0xFFF4C8 } else { 0xFFD27A });
                }
            }
        }
    }
    // Everything below the ground line goes.
    for y in 106..110 {
        for x in 0..172 {
            c.px[(y * 172 + x) as usize] = 0;
        }
    }
    sprite(c, (86, 104), 0.0, 66).hovering(48, 0.9)
}

/// Glass reeds with beads of light, standing in the water.
pub fn reeds(variant: usize) -> Sprite {
    let mut c = Canvas::new(24, 38);
    let seed = 300 + variant as u32;
    for i in 0..5 {
        let r = hash(i, 0, seed);
        let x = 7 + i * 5 / 2;
        let tall = 13 + (r % 17) as i32;
        // The outer blades of a clump bend outwards.
        let lean = (i - 2) * 2 + (r >> 8) as i32 % 3 - 1;
        let bud = (r >> 16) % 5 < 2;
        for n in 0..=tall {
            let t = n as f32 / tall as f32;
            let px = x + (t * t * lean as f32).round() as i32;
            let tone = (t * 2.7) as usize;
            c.set(px, 35 - n, MINT[1 + tone]);
            if t < 0.7 && !bud {
                c.set(px + 1, 35 - n, MINT[tone]);
            }
        }
        if bud {
            let light = if (r >> 20) % 2 == 0 { 0xFFE6A8 } else { 0xFFC2D6 };
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2), (0, 3)] {
                c.glow(x + lean + dx, 33 - tall + dy, light);
            }
        }
    }
    // No outline: a whole bed of outlined stems would look like a fence.
    Sprite { art: c, foot: (12, 35), sway: 2.0, shadow: 0, hover: (0, 0.0), roots: Vec::new() }
}

/// Pads lie flat on the warm water; on the cold side they are sheets of ice.
pub fn lily(variant: usize) -> Canvas {
    let mut c = Canvas::new(34, 22);
    if variant >= 4 {
        let seed = 70 + variant as u32;
        let size = [1.0, 0.62, 0.8, 0.42][variant - 4];
        for y in 0..22 {
            for x in 0..34 {
                let (dx, dy) = ((x as f32 - 16.5) / (15.0 * size), (y as f32 - 9.0) / (7.5 * size));
                let ragged = (noise(x, y, 6, seed) - 0.5) * 0.9;
                let inside = |up: f32| {
                    let up = (y as f32 - 9.0 - up) / (7.5 * size);
                    dx * dx + up * up + ragged < 0.86
                };
                if inside(0.0) {
                    let crack = (x + y * 2 + variant as i32 * 5) % 17 == 0;
                    let light = noise(x, y, 5, seed + 1) > 0.45 && dy < 0.4;
                    c.set(x, y, if crack { ICE[2] } else { ICE[3 + light as usize] });
                } else if inside(2.6) {
                    c.set(x, y, ICE[1]);
                }
            }
        }
        return c;
    }
    let pads: &[(f32, f32, f32)] = match variant {
        0 => &[(8.0, 8.0, 5.6), (18.0, 12.0, 4.0)],
        1 => &[(11.0, 9.0, 7.0)],
        2 => &[(7.0, 6.0, 4.0), (17.0, 10.0, 5.4)],
        _ => &[(13.0, 10.0, 6.0), (23.0, 6.0, 3.4)],
    };
    for &(x, y, r) in pads {
        c.ellipse(x, y, r, r * 0.6, MINT[1]);
        c.ellipse(x - 0.5, y - 0.5, r - 1.2, (r - 1.2) * 0.55, MINT[2]);
        for n in 0..16 {
            // A curl on the pad.
            let t = n as f32 / 16.0;
            let (a, far) = (t * TAU * 1.2, (1.0 - t) * (r - 2.0));
            c.set((x + a.cos() * far) as i32, (y + a.sin() * far * 0.55) as i32, MINT[1]);
        }
    }
    if variant % 2 == 1 {
        let (x, y) = (pads[0].0 as i32, pads[0].1 as i32 - 3);
        for (dx, dy, color) in [
            (-3, 0, 0xE884A8), (3, 0, 0xE884A8), (-2, -1, 0xF7AFC4), (2, -1, 0xF7AFC4), (-2, 0, 0xF7AFC4),
            (2, 0, 0xF7AFC4), (-1, -2, 0xFFDCE6), (1, -2, 0xFFDCE6), (0, -3, 0xFFDCE6), (-1, 0, 0xFFDCE6),
            (1, 0, 0xFFDCE6), (-1, 1, 0xF7AFC4), (0, 1, 0xF7AFC4), (1, 1, 0xF7AFC4), (0, -2, 0xFFF3F6),
        ] {
            c.set(x + dx, y + dy, color);
        }
        for (dx, dy) in [(0, 0), (0, -1), (-1, -1), (1, -1)] {
            c.glow(x + dx, y + dy, 0xFFE58E);
        }
    }
    c
}

/// Where water falls off the third islet, from its foot.
pub const FALL: (i32, i32) = (-14, 5);

/// A piece of land adrift in the sky, each with something of its own on it.
fn islet(look: usize) -> Sprite {
    let wide = [48.0, 34.0, 17.0, 42.0, 46.0, 32.0, 16.0, 30.0][look % 8];
    let cold = look >= 4;
    let (top, rock) = if cold { (&ICE, &SLATE) } else { (&CORAL, &PLUM) };
    let seed = 400 + look as u32 * 7;
    let mut c = Canvas::new(124, 210);
    let (cx, cy) = (62.0, 128.0);
    let high = wide * 0.3;
    for x in 0..124 {
        let dx = (x as f32 - cx) / wide;
        if dx.abs() >= 1.0 {
            continue;
        }
        let round = (1.0 - dx * dx).sqrt();
        let ragged = (noise(x, 0, 8, seed) - 0.5) * 3.0;
        let (back, front) = (cy - high * round + ragged * 0.5, cy + high * round * 0.9 + ragged);
        // Hanging rock, longest in the middle.
        let spike = noise(x, 0, 7, seed + 1) * 0.6 + noise(x, 0, 3, seed + 2) * 0.4;
        let long = wide * 1.25 * (1.0 - dx.abs().powf(1.3)) * (0.35 + spike * 0.85);
        for n in 0..long as i32 {
            let t = n as f32 / long;
            let layer = (n + (noise(x, 0, 20, seed + 3) * 12.0) as i32) % 8 == 0;
            let level = 3.1 - dx * 1.4 - t * 1.7 + layer as i32 as f32 * 0.8 + (spike - 0.5) * 1.4;
            c.set(x, front as i32 + n, pick(rock, level));
        }
        // The top, with a fringe of moss hanging over the front.
        let fringe = 2 + (hash(x / 2, 1, seed) % 4) as i32;
        for y in back as i32..=front as i32 + fringe {
            let v = noise(x, y * 2, 13, seed + 4);
            let level = if y > front as i32 {
                1.0
            } else if y <= back as i32 + 1 || (v * 9.0).fract() < 0.12 {
                3.6
            } else {
                1.9 + v * 1.3
            };
            c.set(x, y, pick(top, level));
        }
    }
    // Loose roots.
    for n in 0..(wide / 7.0) as i32 {
        let r = hash(n, 2, seed);
        let x = cx as i32 + (r % (wide as u32)) as i32 - wide as i32 / 2;
        let from = (cy + high) as i32 + 2;
        for k in 0..12 + (r >> 8) as i32 % 16 {
            c.set(x + ((k as f32 * 0.4 + n as f32).sin() * 1.5) as i32, from + k, rock[3 - (k > 8) as usize]);
        }
    }
    c.outline();
    let mut put = |kind: Prop, look: u8, dx: i32, dy: i32| {
        let it = draw(kind, look as usize);
        c.draw(&it.art, 62 + dx - it.foot.0, 128 + dy - it.foot.1, false);
    };
    let colour = |colour: u8, size: u8| colour * SIZES + size;
    match look {
        0 => {
            put(Prop::CloudTree, colour(0, MEDIUM), -8, 0);
            put(Prop::CloudTree, colour(1, SMALL), 21, 3);
            put(Prop::Bush, colour(1, SMALL), -27, 4);
            put(Prop::Tuft, 2, 6, 8);
        }
        1 => {
            put(Prop::Mushroom, colour(0, MEDIUM), -4, 0);
            put(Prop::Mushroom, colour(0, SMALL), 16, 5);
            put(Prop::Tuft, 0, -18, 4);
        }
        2 => {
            put(Prop::Bush, colour(2, SMALL), -2, 1);
            put(Prop::Tuft, 1, 9, 3);
        }
        3 => {
            put(Prop::CloudTree, colour(2, MEDIUM), 10, -1);
            put(Prop::Bush, colour(2, SMALL), 29, 3);
            put(Prop::Tuft, 0, -26, 0);
            // The spring that feeds the waterfall.
            for y in 0..9 {
                for x in 0..24 {
                    let (dx, dy) = ((x as f32 - 12.0) / 11.0, (y as f32 - 4.0) / 4.0);
                    if dx * dx + dy * dy <= 1.0 {
                        let color = if y < 2 { 0xD0F4DC } else { 0x7BD3D4 };
                        c.set(62 + FALL.0 - 12 + x, 127 + y, color);
                    }
                }
            }
        }
        4 => {
            put(Prop::Crystal, colour(0, LARGE), -6, 0);
            put(Prop::Crystal, colour(1, SMALL), 28, 4);
            put(Prop::Tuft, 4, -34, 2);
        }
        5 => {
            put(Prop::BoneTree, MEDIUM, 0, 0);
            put(Prop::Rock, 3, 18, 3);
        }
        6 => put(Prop::Tuft, 6, 0, 2),
        _ => {
            put(Prop::Lantern, 3, 20, -1);
            put(Prop::MoonBench, 0, -4, 3);
        }
    }
    Sprite { art: c, foot: (62, 128), sway: 0.0, shadow: 0, hover: (210, 2.4), roots: Vec::new() }
}

/// A whale of stars. Drawn facing right; the scene moves its tail.
pub fn whale() -> Canvas {
    const SKIN: Tones = [0x2C2F86, 0x434FB4, 0x6A83DC, 0x9FC0F6, 0xE6F2FF];
    let mut c = Canvas::new(210, 96);
    // Spine and thickness from the tail (0.0) to the nose (1.0).
    let spine = |t: f32| 44.0 + (1.0 - t).powi(2) * -16.0 + (t * PI).sin() * -3.0;
    let half = |t: f32| {
        let body = 2.6 + 25.0 * smooth((t / 0.66).min(1.0));
        if t > 0.72 { body * (1.0 - ((t - 0.72) / 0.28).powi(2) * 0.96).max(0.0).sqrt() } else { body }
    };
    // Tail flukes: two leaves that open to the back.
    for side in [-1.0f32, 1.0] {
        for n in 0..90 {
            let t = n as f32 / 90.0;
            let (x, y) = (27.0 - t * 24.0, spine(0.0) + 2.0 + side * (smooth(t) * 21.0) - t * 3.0);
            let r = 6.4 * (t * PI * 0.88 + 0.34).sin().max(0.12);
            c.ellipse(x, y, r, r * 0.8, SKIN[if side < 0.0 { 2 } else { 1 }]);
        }
    }
    for x in 20..206 {
        let t = (x - 20) as f32 / 185.0;
        let (middle, h) = (spine(t), half(t));
        for y in (middle - h) as i32..=(middle + h) as i32 {
            let d = (y as f32 - middle) / h;
            // The jaw line rises towards the eye.
            let jaw = 0.12 + (0.94 - t).max(0.0) * 0.9 - (t - 0.8).max(0.0) * 0.5;
            let belly = d > jaw && t > 0.34;
            let level = if belly {
                // Grooves follow the curve of the throat.
                let groove = ((d - jaw) * h / 3.4).fract() < 0.3 && t > 0.44;
                4.2 - groove as i32 as f32 * 1.5 - (d - jaw)
            } else {
                1.7 - d * 1.5 + (noise(x, y, 13, 80) - 0.5) * 1.1
            };
            let line = (d - jaw).abs() * h < 0.8 && t > 0.62;
            c.set(x, y, if line { SKIN[0] } else { pick(&SKIN, level) });
        }
    }
    // A long fin, the small one on its back, and a kind eye.
    for n in 0..80 {
        let t = n as f32 / 80.0;
        let r = 7.5 * (1.0 - t * 0.75);
        c.ellipse(136.0 - t * 34.0, 56.0 + t * 30.0 - (t * PI).sin() * 5.0, r, r * 0.56, SKIN[if t > 0.5 { 2 } else { 1 }]);
    }
    for n in 0..14 {
        c.line((80 - n / 2, 22), (78 - n, 22 - n / 2), SKIN[2]);
    }
    c.ellipse(168.0, 45.0, 3.4, 2.8, SKIN[0]);
    c.glow(169, 44, 0xFFFFFF);
    c.glow(168, 44, 0xFFFFFF);
    c.line((164, 49), (171, 49), SKIN[0]);
    // Light along the back, so that it stands out from the water below.
    let before = c.clone();
    for x in 0..c.w {
        for y in 0..c.h {
            let edge = before.solid(x, y) && (!before.solid(x, y - 1) || !before.solid(x, y + 1) || !before.solid(x + 1, y));
            if edge {
                c.glow(x, y, if before.solid(x, y - 1) { 0x7FA4F2 } else { 0xD8E8FF });
            }
        }
    }
    let stars: Vec<(i32, i32)> = (0..30)
        .map(|n| (44 + hash(n, 0, 81) as i32 % 116, 16 + hash(n, 1, 81) as i32 % 30))
        .filter(|&(x, y)| c.solid(x, y))
        .collect();
    for pair in stars.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a.0 - b.0).abs() + (a.1 - b.1).abs() < 40 {
            for k in (0..20).step_by(2) {
                c.set(a.0 + (b.0 - a.0) * k / 20, a.1 + (b.1 - a.1) * k / 20, SKIN[3]);
            }
        }
    }
    for (n, (x, y)) in stars.into_iter().enumerate() {
        c.glow(x, y, 0xFFFFFF);
        if n % 3 == 0 {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                c.glow(x + dx, y + dy, 0xC9DCFF);
            }
        }
    }
    c
}
