//! Fish sprites, built from a species' shape, pattern and colours. A new
//! species therefore needs a table row and no drawing.

use crate::canvas::{Canvas, mix, shade};
use crate::fish_shapes::{Model, Part, model};
use pup_shared::fish::{Pattern, Species};
use pup_shared::map::{hash, noise};

pub const W: i32 = 50;
pub const H: i32 = 30;
const PUPIL: u32 = 0x1B1826;
const WHITE: u32 = 0xFDFBF0;

/// Fins between two colours. Opposite colours, such as blue and yellow, would
/// make them grey; then they stay close to the accent.
fn between(body: u32, accent: u32, amount: i32) -> u32 {
    let strength = |c: u32| {
        let parts = [c >> 16 & 255, c >> 8 & 255, c & 255];
        parts.iter().max().unwrap() - parts.iter().min().unwrap()
    };
    let color = mix(body, accent, amount);
    if strength(color) * 10 < strength(body).min(strength(accent)) * 6 { mix(accent, body, 26) } else { color }
}

/// Fin colour with darker rays.
fn fin_color(base: u32, x: i32, y: i32) -> u32 {
    if (x + y).rem_euclid(3) == 0 { shade(base, 87) } else { base }
}

/// Draws a species facing left on a `W` by `H` canvas.
pub fn draw(s: &Species, id: u16) -> Canvas {
    let mut c = Canvas::new(W, H);
    let [body, belly, accent] = s.colors;
    let fin = match s.pattern {
        Pattern::Plain | Pattern::Scales | Pattern::Silver => between(body, accent, 180),
        Pattern::Patches | Pattern::Marble | Pattern::EyeSpot => mix(body, belly, 110),
        Pattern::Bars | Pattern::Spots | Pattern::Line | Pattern::Masked | Pattern::Saddles => mix(body, belly, 60),
        Pattern::Halves => accent,
        _ => between(body, accent, 110),
    };
    paint(&mut c, s, id, &model(s.shape), fin);
    c.outline();
    if s.pattern == Pattern::Lights {
        add_halo(&mut c, accent);
    }
    c
}

/// Paints the parts of a model.
fn paint(c: &mut Canvas, s: &Species, id: u16, m: &Model, fin: u32) {
    let [body, belly, accent] = s.colors;
    let skin_like = |p: Part| !matches!(p, Part::Empty | Part::Fin | Part::Flesh);
    let cells = || (0..H).flat_map(|y| (0..W).map(move |x| (x, y)));
    // How far the body reaches from its nose to its tail.
    let along_of = |x: i32, y: i32| if m.upright { y } else { x };
    let (from, to) = cells()
        .filter(|&(x, y)| m.at(x, y) == Part::Body)
        .fold((99, 0), |(a, b), (x, y)| (a.min(along_of(x, y)), b.max(along_of(x, y))));
    // The side that light falls on, and the way across the body from there.
    let (dx, dy) = if m.upright { (-1, 0) } else { (0, 1) };
    let across = |x: i32, y: i32, same: &dyn Fn(Part) -> bool| {
        let reach = |sign: i32| (1..).take_while(|n| same(m.at(x + dx * n * sign, y + dy * n * sign))).count() as f32;
        let (above, below) = (reach(-1), reach(1));
        let half = ((above + below) / 2.0).max(1.0);
        (above - half) / half
    };
    for (x, y) in cells() {
        let part = m.at(x, y);
        let color = match part {
            Part::Empty => continue,
            Part::Body | Part::Line => {
                let along = (along_of(x, y) - from) as f32 / (to - from).max(1) as f32;
                let v = across(x, y, &skin_like);
                let at = if m.upright { (y - from, x) } else { (x - from, y) };
                let color = skin(s.pattern, id, at, along, v, s.colors, along < m.head, m.flat);
                if part == Part::Line { shade(color, 62) } else { color }
            }
            Part::Flesh | Part::Mark => {
                let base = if part == Part::Mark { accent } else { mix(belly, body, 40) };
                let v = across(x, y, &|p| p == part);
                if v > 0.6 { shade(base, 82) } else if v < -0.55 { shade(base, 116) } else { base }
            }
            Part::Fin => fin_color(fin, x, y),
            // A little lighter than the other fins, or it is lost on the body.
            Part::Side => {
                let edge = !matches!(m.at(x, y + 1), Part::Side | Part::Fin);
                let base = mix(fin, belly, 50);
                if edge { shade(base, 74) } else { fin_color(base, x, y) }
            }
            Part::White => WHITE,
            Part::Ink => PUPIL,
        };
        c.set(x, y, color);
    }
}

/// Colour of the skin at a point: `i` counts from the nose, `along` goes from
/// 0 to 1 the same way, and `v` from -1 on the back to 1 on the belly.
#[allow(clippy::too_many_arguments)]
fn skin(
    pattern: Pattern, id: u16, (i, y): (i32, i32), along: f32, v: f32, colors: [u32; 3], head: bool, flat: bool,
) -> u32 {
    let [mut body, mut belly, accent] = colors;
    let checker = (i + y) & 1 == 0;
    let seed = 100 + id as u32;
    // Patterns that put another colour under the light.
    let covered = match pattern {
        Pattern::Halves => along + if (y / 2) % 2 == 0 { 0.02 } else { -0.02 } > 0.58,
        Pattern::Masked => along < 0.25 + noise(y, 0, 3, seed) * 0.05,
        _ => false,
    };
    if covered {
        body = accent;
        belly = mix(accent, belly, 70);
    }
    // Light from above: dark back edge, bright shoulder, pale belly.
    let belly_line = match pattern {
        _ if flat => 2.0,
        Pattern::Silver => -0.30,
        _ => 0.34,
    };
    let mut color = if v > belly_line + 0.16 || (v > belly_line && checker) {
        let low = if pattern == Pattern::Silver && v < 0.45 { mix(belly, body, 60) } else { belly };
        if v > 0.86 { shade(low, 80) } else { low }
    } else if v < -0.74 {
        shade(body, 78)
    } else if v > -0.52 && v < -0.22 && along > 0.12 && along < 0.8 {
        shade(body, 118)
    } else {
        body
    };
    // Paint of the accent colour, darker along the back.
    let ink = if v < -0.74 { shade(accent, 80) } else { accent };
    match pattern {
        Pattern::Plain | Pattern::Halves | Pattern::Masked => {}
        Pattern::Silver => {
            // A few scales catch the light.
            if !head && (-0.2..0.5).contains(&v) && hash(i, y, seed) % 100 < 9 {
                color = shade(color, 114);
            }
        }
        Pattern::Spots => {
            let (cx, cy) = (i.div_euclid(3), (y + i.div_euclid(3)).div_euclid(3));
            let inside = i.rem_euclid(3) < 2 && (y + cx).rem_euclid(3) < 2;
            if inside && v < 0.5 && !head && hash(cx, cy, seed) % 100 < 58 {
                color = ink;
            }
        }
        Pattern::Dots => {
            if !head && v < 0.55 && y.rem_euclid(2) == 0 && (i + y.rem_euclid(4)).rem_euclid(4) == 0 && hash(i, y, seed) % 100 < 74 {
                color = ink;
            }
        }
        Pattern::Stripes => {
            if !head && ((-0.10..0.14).contains(&v) || (-0.66..-0.44).contains(&v) || (0.40..0.56).contains(&v)) {
                color = ink;
            }
        }
        Pattern::Line => {
            if along > 0.06 && (-0.20..0.16).contains(&v) {
                color = accent;
            }
        }
        Pattern::Bands => {
            let slant = i + (v * 1.5) as i32;
            if !head && v < 0.60 && slant.rem_euclid(4) < 1 + (v < 0.1) as i32 {
                color = if v > 0.3 { mix(color, accent, 150) } else { ink };
            }
        }
        Pattern::Bars => {
            // One through the eye region's end, one in the middle, one at the tail.
            let edge = (v * 1.2).abs() * 0.02;
            if [(0.22, 0.32), (0.50, 0.62), (0.82, 0.92)].iter().any(|&(a, b)| along > a + edge && along < b - edge) {
                color = if v > 0.8 { shade(accent, 84) } else { ink };
            }
        }
        Pattern::Saddles => {
            let deep = 0.25 - ((along * 4.0).fract() - 0.5).abs() * 2.2;
            if !head && v < deep {
                color = ink;
            }
        }
        Pattern::Scales => {
            if !head && y.rem_euclid(2) == 0 && (i + y.rem_euclid(4)).rem_euclid(4) == 0 {
                color = shade(color, 74);
            } else if !head && y.rem_euclid(2) == 1 && (i + y.rem_euclid(4)).rem_euclid(4) == 1 {
                color = shade(color, 116);
            }
        }
        Pattern::Gradient => {
            let amount = (along * 1.25 - 0.15) * 4.0;
            let step = amount.floor() + if amount.fract() > 0.5 && checker { 1.0 } else { 0.0 };
            color = mix(color, accent, (step.clamp(0.0, 4.0) * 50.0) as i32);
        }
        Pattern::Patches => {
            if noise(i, y, 6, seed) * 0.75 + noise(i, y, 3, seed + 9) * 0.25 > 0.54 && v < 0.72 {
                color = ink;
            }
        }
        Pattern::Marble => {
            let swirl = noise(i, y * 2, 11, seed) * 5.0 + y as f32 * 0.09;
            if !head && v < 0.7 && swirl.fract() < 0.34 {
                color = ink;
            }
        }
        Pattern::Rings => {
            let row = y.div_euclid(6);
            let (cx, cy) = ((i + row * 4).rem_euclid(8) as f32 - 3.0, y.rem_euclid(6) as f32 - 2.5);
            let d = cx * cx + cy * cy;
            if !head && v < 0.75 && (2.0..7.6).contains(&d) {
                color = ink;
            }
        }
        Pattern::Net => {
            if !head && v < 0.7 && ((i + y).rem_euclid(5) == 0 || (i - y).rem_euclid(5) == 0) {
                color = ink;
            }
        }
        Pattern::Maze => {
            let wave = ((i.rem_euclid(6)) - 3).abs() / 2 + (noise(i, y, 5, seed) * 3.0) as i32;
            if !head && v < 0.66 && (y + wave).rem_euclid(3) == 0 {
                color = ink;
            }
        }
        Pattern::EyeSpot => {
            let (a, b) = ((along - 0.78) / 0.085, (v + 0.12) / 0.42);
            if a * a + b * b < 1.0 {
                color = accent;
            }
        }
        Pattern::Lights => {
            // Organs that shine, in a row along the belly.
            if v > 0.34 && v < 0.74 && i.rem_euclid(3) == 0 || !head && (-0.14..0.10).contains(&v) && i.rem_euclid(5) == 0 {
                color = accent;
            }
        }
    }
    color
}

/// A soft, half transparent light around the fish.
fn add_halo(c: &mut Canvas, color: u32) {
    // Nearly white: a deep yellow over the water would look like algae.
    let color = mix(color, 0xFFF6E0, 120);
    let before = c.clone();
    for y in 0..c.h {
        for x in 0..c.w {
            if before.solid(x, y) {
                continue;
            }
            let near = |r: i32| {
                (-r..=r).any(|dy| {
                    (-r..=r).any(|dx| dx * dx + dy * dy <= r * r && before.solid(x + dx, y + dy))
                })
            };
            let alpha = if near(1) { 0x90 } else if near(3) && (x + y) & 1 == 0 { 0x58 } else { 0 };
            if alpha > 0 {
                c.px[(y * c.w + x) as usize] = alpha << 24 | color;
            }
        }
    }
}
