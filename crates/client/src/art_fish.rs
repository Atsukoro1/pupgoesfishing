//! Fish sprites, built from a species' shape, pattern and colours. A new
//! species therefore needs a table row and no drawing.

use crate::canvas::{Canvas, mix, shade};
use crate::fish_extras::Fitting;
use crate::fish_shapes::{Model, Part, Spots, model};
use pup_shared::fish::{Pattern, Shape, Species};
use pup_shared::map::{hash, noise};

pub const W: i32 = 50;
pub const H: i32 = 30;
const CY: f32 = 15.0;
const PUPIL: u32 = 0x1B1826;
const WHITE: u32 = 0xFDFBF0;

#[derive(Clone, Copy, PartialEq)]
enum Tail {
    Fork,
    Fan,
    Flowing,
    Shark,
    Taper,
}

struct Form {
    len: i32,
    /// Height above and below the middle at nine points from nose to tail.
    top: [f32; 9],
    bottom: [f32; 9],
    tail: Tail,
    /// Back fin: where it starts and ends along the body, and its height.
    fin: (f32, f32, f32),
}

/// The profile of an ordinary fish.
fn form(shape: Shape) -> Form {
    let f = |len, top, bottom, tail, fin| Form { len, top, bottom, tail, fin };
    match shape {
        Shape::Tiny => f(
            16,
            [0.6, 2.0, 2.9, 3.2, 3.0, 2.5, 1.9, 1.3, 1.0],
            [0.6, 1.9, 2.8, 3.2, 3.0, 2.4, 1.7, 1.2, 1.0],
            Tail::Fork,
            (0.40, 0.68, 2.0),
        ),
        Shape::Slim => f(
            25,
            [0.9, 3.0, 4.3, 5.0, 5.0, 4.3, 3.2, 2.2, 1.6],
            [0.9, 2.6, 3.9, 4.7, 4.7, 3.9, 2.8, 2.0, 1.6],
            Tail::Fork,
            (0.36, 0.72, 3.2),
        ),
        Shape::Deep => f(
            27,
            [1.0, 4.2, 6.8, 8.3, 8.4, 7.1, 5.0, 3.0, 2.0],
            [1.0, 3.6, 5.8, 7.2, 7.5, 6.3, 4.4, 2.8, 2.0],
            Tail::Fork,
            (0.34, 0.80, 3.0),
        ),
        Shape::Round => f(
            20,
            [1.4, 5.2, 7.8, 8.9, 8.9, 7.8, 5.7, 3.4, 2.0],
            [1.4, 4.9, 7.4, 8.6, 8.6, 7.4, 5.3, 3.2, 2.0],
            Tail::Fan,
            (0.34, 0.78, 2.6),
        ),
        Shape::Long => f(
            33,
            [0.8, 2.6, 3.7, 4.4, 4.6, 4.4, 3.5, 2.4, 1.8],
            [0.8, 2.2, 3.3, 4.1, 4.3, 3.9, 3.0, 2.2, 1.8],
            Tail::Fork,
            (0.56, 0.80, 3.4),
        ),
        Shape::Eel => f(
            40,
            [1.0, 2.3, 2.7, 2.7, 2.6, 2.5, 2.2, 1.7, 0.8],
            [1.0, 2.1, 2.5, 2.6, 2.6, 2.4, 2.1, 1.6, 0.8],
            Tail::Taper,
            (0.30, 0.98, 1.4),
        ),
        Shape::Flat => f(
            28,
            [1.2, 5.0, 7.6, 8.8, 8.8, 7.6, 5.6, 3.2, 1.8],
            [1.2, 5.0, 7.6, 8.8, 8.8, 7.6, 5.6, 3.2, 1.8],
            Tail::Fan,
            (0.10, 0.92, 2.2),
        ),
        Shape::Whisker => f(
            33,
            [2.6, 4.8, 5.8, 5.8, 5.1, 4.2, 3.2, 2.3, 1.7],
            [2.2, 4.5, 5.6, 5.7, 5.0, 3.9, 2.8, 2.0, 1.7],
            Tail::Fan,
            (0.34, 0.48, 4.4),
        ),
        Shape::Armored => f(
            36,
            [0.5, 1.6, 3.0, 4.2, 4.7, 4.3, 3.4, 2.4, 1.6],
            [0.7, 1.8, 2.8, 3.6, 3.8, 3.4, 2.6, 2.0, 1.5],
            Tail::Shark,
            (0.72, 0.88, 3.4),
        ),
        Shape::Fancy => f(
            22,
            [1.1, 4.0, 5.9, 6.7, 6.5, 5.3, 3.7, 2.5, 2.0],
            [1.1, 3.7, 5.6, 6.6, 6.4, 5.0, 3.5, 2.4, 2.0],
            Tail::Flowing,
            (0.30, 0.86, 4.6),
        ),
        _ => unreachable!("{shape:?} has a model"),
    }
}

fn at(points: &[f32; 9], along: f32) -> f32 {
    let p = along.clamp(0.0, 1.0) * 8.0;
    let i = (p as usize).min(7);
    points[i] + (points[i + 1] - points[i]) * (p - i as f32)
}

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
        Pattern::Plain | Pattern::Scales | Pattern::Masked => between(body, accent, 190),
        Pattern::Patches | Pattern::Scribble | Pattern::Marble => mix(body, belly, 110),
        Pattern::Drip | Pattern::Opal => shade(body, 86),
        Pattern::Halves => accent,
        _ => between(body, accent, 120),
    };
    let spots = match model(s.shape) {
        Some(m) => {
            paint(&mut c, s, id, &m, fin);
            m.spots
        }
        None => draw_fish(&mut c, s, id, fin),
    };
    let fitting = Fitting { spots: &spots, body, accent };
    if let Some(extra) = s.extra {
        fitting.wear(&mut c, extra);
    }
    c.outline();
    if s.pattern == Pattern::Glow {
        add_halo(&mut c, accent);
    }
    if let Some(extra) = s.extra {
        fitting.finish(&mut c, extra);
    }
    c
}

/// From 0 to 255, as bright as an eye sees it.
fn brightness(c: u32) -> u32 {
    ((c >> 16 & 255) * 3 + (c >> 8 & 255) * 6 + (c & 255)) / 10
}

/// Paints the parts of a model.
fn paint(c: &mut Canvas, s: &Species, id: u16, m: &Model, fin: u32) {
    let [body, belly, accent] = s.colors;
    let skin_like = |p: Part| matches!(p, Part::Body | Part::Line | Part::White | Part::Ink | Part::Mark | Part::Face);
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
            Part::Body | Part::Line | Part::Face => {
                let along = (along_of(x, y) - from) as f32 / (to - from).max(1) as f32;
                let v = across(x, y, &skin_like);
                let (i, j) = if m.upright { (y - from, x) } else { (x - from, y) };
                let calm = m.calm.is_some_and(|(cx, cy, w, h)| (cx..cx + w).contains(&x) && (cy..cy + h).contains(&y));
                let color = skin(s.pattern, id, (i, j), along, v, s.colors, calm || along < m.head, m.flat);
                match part {
                    Part::Line => shade(color, 58),
                    Part::Face if brightness(color) < 105 => WHITE,
                    Part::Face => PUPIL,
                    _ => color,
                }
            }
            Part::Flesh | Part::Mark => {
                let base = if part == Part::Mark { accent } else { mix(belly, body, 40) };
                let v = across(x, y, &|p| p == part);
                if v > 0.6 { shade(base, 82) } else if v < -0.55 { shade(base, 116) } else { base }
            }
            Part::Fin => fin_color(fin, x, y),
            Part::White => WHITE,
            Part::Ink => PUPIL,
        };
        c.set(x, y, color);
    }
}

/// Draws a fish from its profile and returns where it can wear something.
fn draw_fish(c: &mut Canvas, s: &Species, id: u16, fin: u32) -> Spots {
    let f = form(s.shape);
    let tail_room = match f.tail {
        Tail::Flowing => 14,
        Tail::Taper => 1,
        _ => 8,
    };
    let x0 = (W - f.len - tail_room) / 2;
    let bend = |along: f32| {
        if s.shape == Shape::Eel { (along * 8.0 + 0.6).sin() * 3.2 * along.min(0.4) * 2.5 } else { 0.0 }
    };

    draw_tail(c, &f, x0 + f.len, CY + bend(1.0), fin);
    draw_fins(c, s, &f, x0, fin, bend);
    for i in 0..f.len {
        let along = i as f32 / (f.len - 1) as f32;
        let (up, down) = (at(&f.top, along), at(&f.bottom, along));
        let mid = CY + bend(along);
        for y in (mid - up).round() as i32..=(mid + down).round() as i32 {
            // -1 on the back, 0 in the middle, 1 on the belly.
            let v = (y as f32 - mid) / if (y as f32) < mid { up.max(1.0) } else { down.max(1.0) };
            let x = x0 + i;
            let flat = s.shape == Shape::Flat;
            c.set(x, y, skin(s.pattern, id, (i, y), along, v, s.colors, along < 0.24 && !(flat && s.pattern == Pattern::Spots), flat));
        }
    }
    draw_face(c, s, &f, x0, bend);
    let place = |along: f32| x0 + (f.len as f32 * along) as i32;
    let eye = place(0.13).max(x0 + 2);
    let eye_y = (CY + bend(0.13) - at(&f.top, 0.13) * 0.28).round() as i32;
    Spots { eye: (eye + 1, eye_y), mouth: (x0, CY as i32 + 1), hat: place(0.17).max(x0 + 3), neck: place(0.27), back: place(0.50), apart: 6 }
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
        Pattern::Halves => along + if (y / 2) % 2 == 0 { 0.02 } else { -0.02 } > 0.52,
        Pattern::Masked => along < 0.30 + noise(y, 0, 3, seed) * 0.06,
        Pattern::Drip => {
            let depth = [0.0, 0.10, 0.55, 0.62, 0.15, 0.0, 0.30, 0.34, 0.05, 0.80, 0.86, 0.10][(i + seed as i32).rem_euclid(12) as usize];
            v < -0.42 + depth
        }
        _ => false,
    };
    if covered {
        body = accent;
        belly = shade(accent, 118);
    }
    // Light from above: dark back edge, bright shoulder, pale belly.
    let belly_line = if flat { 2.0 } else { 0.30 };
    let mut color = if v > belly_line + 0.16 || (v > belly_line && checker) {
        if v > 0.86 { shade(belly, 80) } else { belly }
    } else if v < -0.74 {
        shade(body, 78)
    } else if v > -0.52 && v < -0.22 && along > 0.12 && along < 0.8 {
        shade(body, 118)
    } else {
        body
    };
    match pattern {
        Pattern::Plain => {}
        Pattern::Spots => {
            let (cx, cy) = (i.div_euclid(3), (y + i.div_euclid(3)).div_euclid(3));
            let inside = i.rem_euclid(3) < 2 && (y + cx).rem_euclid(3) < 2;
            if inside && v < 0.4 && !head && hash(cx, cy, seed) % 100 < 52 {
                color = accent;
            }
        }
        Pattern::Stripes => {
            if !head && ((-0.10..0.14).contains(&v) || (-0.62..-0.46).contains(&v)) {
                color = accent;
            }
        }
        Pattern::Bands => {
            let slant = i + (v * 1.5) as i32;
            if !head && v < 0.55 && slant.rem_euclid(5) < 2 {
                color = if v > 0.3 { mix(color, accent, 130) } else { accent };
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
                color = if v < -0.74 { shade(accent, 80) } else { accent };
            }
        }
        Pattern::Glow => {
            if !head && (-0.16..0.10).contains(&v) && i.rem_euclid(4) < 2 {
                color = accent;
            } else if !head && hash(i, y, seed) % 100 < 7 {
                color = mix(color, accent, 200);
            }
        }
        Pattern::Checks => {
            if !head && v < 0.62 && (i.div_euclid(3) + y.div_euclid(3)) & 1 == 0 {
                color = if v < -0.74 { shade(accent, 80) } else { accent };
            }
        }
        Pattern::Rings => {
            let row = y.div_euclid(6);
            let (cx, cy) = ((i + row * 4).rem_euclid(8) as f32 - 3.0, y.rem_euclid(6) as f32 - 2.5);
            let d = cx * cx + cy * cy;
            if !head && v < 0.75 && (2.0..7.6).contains(&d) {
                color = accent;
            }
        }
        Pattern::Zigzag => {
            let wave = ((i.rem_euclid(6)) - 3).abs();
            if !head && v < 0.7 && (y + wave).rem_euclid(6) < 2 {
                color = accent;
            }
        }
        Pattern::Starry => {
            let row = y.div_euclid(5);
            let (cx, cy) = ((i + row * 3).rem_euclid(7) - 3, y.rem_euclid(5) - 2);
            match cx.abs() + cy.abs() {
                0 if !head => color = shade(accent, 135),
                1 if !head => color = accent,
                _ => {}
            }
        }
        Pattern::Halves | Pattern::Masked | Pattern::Drip => {}
        Pattern::Knit => {
            let stitch = y + [0, 1, 1, 0][i.rem_euclid(4) as usize];
            if !head {
                if stitch.div_euclid(3).rem_euclid(3) == 1 {
                    color = if v > 0.8 { shade(accent, 80) } else { accent };
                }
                if stitch.rem_euclid(3) == 0 {
                    color = shade(color, 80);
                }
            }
        }
        Pattern::Marble => {
            let swirl = noise(i, y * 2, 11, seed) * 5.0 + y as f32 * 0.09;
            if !head && swirl.fract() < 0.30 {
                color = if v < -0.74 { shade(accent, 84) } else { accent };
            }
        }
        Pattern::Scribble => {
            if !head && v < 0.7 && y.rem_euclid(3) == 1 && (i + y * 5 + seed as i32).rem_euclid(9) > 1 && hash(i.div_euclid(3), y, seed) % 100 < 86 {
                color = accent;
            }
        }
        Pattern::Opal => {
            const SHEEN: [u32; 4] = [0xFFB8DC, 0xFFEBB0, 0xB4F5DA, 0xB6CDFF];
            let band = (i * 2 + y * 3).div_euclid(5);
            let soft = checker && (i * 2 + y * 3).rem_euclid(5) == 4;
            color = mix(color, SHEEN[(band + soft as i32).rem_euclid(4) as usize], if head { 60 } else { 150 });
        }
        Pattern::Hearts => {
            let row = y.div_euclid(5);
            let (cx, cy) = ((i + row * 4).rem_euclid(8), y.rem_euclid(5));
            let heart = match cy {
                0 => matches!(cx, 0 | 1 | 3 | 4),
                1 => cx < 5,
                2 => (1..4).contains(&cx),
                3 => cx == 2,
                _ => false,
            };
            if !head && heart && v < 0.75 {
                color = accent;
            }
        }
    }
    color
}

fn draw_tail(c: &mut Canvas, f: &Form, x: i32, cy: f32, fin: u32) {
    let root = f.top[8].max(1.0);
    let mut column = |dx: i32, from: f32, to: f32| {
        for y in (cy + from).round() as i32..=(cy + to).round() as i32 {
            c.set(x + dx, y, fin_color(fin, dx, y));
        }
    };
    match f.tail {
        Tail::Fork => {
            for dx in 0..8 {
                let t = dx as f32 / 7.0;
                let reach = root + t * 5.4;
                let notch = (t - 0.35).max(0.0) * 6.0;
                column(dx, -reach, -notch);
                column(dx, notch, reach);
            }
        }
        Tail::Fan => {
            for dx in 0..7 {
                let t = dx as f32 / 6.0;
                let reach = root + (t * 3.0).min(2.0) * 2.0 - (t - 0.8).max(0.0) * 6.0;
                column(dx, -reach, reach);
            }
        }
        Tail::Shark => {
            for dx in 0..9 {
                let t = dx as f32 / 8.0;
                column(dx, -root - t * 7.0, -(t * 5.0) + 0.6);
                if dx < 6 {
                    column(dx, 0.0, root + t * 4.0 - (t - 0.4).max(0.0) * 8.0);
                }
            }
        }
        Tail::Flowing => {
            for dx in 0..15 {
                let t = dx as f32 / 14.0;
                let wave = (t * 5.0).sin() * 1.2;
                let reach = root + t.sqrt() * 7.0;
                let notch = (t - 0.35).max(0.0) * 8.0;
                column(dx, -reach + wave, -notch + wave);
                column(dx, notch + wave, reach + wave);
            }
        }
        Tail::Taper => {}
    }
}

fn draw_fins(
    c: &mut Canvas,
    s: &Species,
    f: &Form,
    x0: i32,
    fin: u32,
    bend: impl Fn(f32) -> f32,
) {
    let (from, to, height) = f.fin;
    let both = matches!(s.shape, Shape::Flat | Shape::Eel);
    for i in 0..f.len {
        let along = i as f32 / (f.len - 1) as f32;
        let mid = CY + bend(along);
        if (from..=to).contains(&along) {
            let t = (along - from) / (to - from);
            // Rises quickly at the front and slopes down to the back.
            let rise = if both { 1.0 } else { (t * 5.0).min(1.0) * (1.0 - t * 0.65) };
            let ragged = if both { ((i % 3) as f32) * 0.4 } else { 0.0 };
            let up = at(&f.top, along);
            for y in (mid - up - height * rise + ragged).round() as i32..=(mid - up) as i32 {
                c.set(x0 + i, y, fin_color(fin, i, y));
            }
            if both {
                let down = at(&f.bottom, along);
                for y in (mid + down) as i32..=(mid + down + height - ragged).round() as i32 {
                    c.set(x0 + i, y, fin_color(fin, i, y));
                }
            }
        }
        // Belly fins.
        if !both {
            let long = if s.shape == Shape::Fancy { 2.2 } else { 1.0 };
            for (start, size) in [(0.36, 3.0), (0.66, 2.6)] {
                let t = (along - start) / 0.14;
                if (0.0..=1.0).contains(&t) {
                    let down = at(&f.bottom, along);
                    for y in (mid + down) as i32..=(mid + down + size * long * t).round() as i32 {
                        c.set(x0 + i, y, fin_color(fin, i, y));
                    }
                }
            }
        }
    }
}

fn draw_face(c: &mut Canvas, s: &Species, f: &Form, x0: i32, bend: impl Fn(f32) -> f32) {
    let [body, _, accent] = s.colors;
    let small = s.shape == Shape::Tiny || s.shape == Shape::Eel;
    let ex = x0 + (f.len as f32 * 0.13).round().max(2.0) as i32;
    let ey = (CY + bend(0.13) - at(&f.top, 0.13) * 0.28).round() as i32;

    if s.shape == Shape::Flat {
        for dy in [-3, 1] {
            c.rect(ex + 1, ey + dy, 2, 2, WHITE);
            c.set(ex + 1, ey + dy + 1, PUPIL);
        }
        return;
    }
    if small {
        c.set(ex, ey, PUPIL);
        c.set(ex + 1, ey, WHITE);
    } else {
        c.rect(ex, ey - 1, 3, 3, WHITE);
        c.rect(ex, ey - 1, 2, 2, PUPIL);
        c.set(ex, ey - 1, WHITE);
        c.set(ex + 2, ey + 1, shade(WHITE, 80));
        // Gill cover.
        let gx = x0 + (f.len as f32 * 0.25).round() as i32;
        let reach = (at(&f.bottom, 0.25) * 0.55) as i32;
        for dy in -reach..=reach {
            let curve = if dy.abs() == reach { -1 } else { 0 };
            c.set(gx + curve, CY as i32 + dy, shade(body, 62));
        }
    }
    let mouth = (CY + bend(0.0)) as i32 + 1;
    c.set(x0 + 1, mouth, shade(body, 55));
    if s.shape == Shape::Whisker {
        for (dx, dy) in [(-1, 1), (-2, 2), (-3, 2), (-4, 1), (0, 3), (-1, 4), (-1, 5), (2, 4), (2, 5), (3, 6)] {
            c.set(x0 + dx, mouth + dy, shade(accent, 90));
        }
    }
    if s.shape == Shape::Armored {
        // Bony plates along the back, and short barbels.
        for i in (8..f.len - 4).step_by(4) {
            let along = i as f32 / (f.len - 1) as f32;
            let y = (CY - at(&f.top, along)).round() as i32;
            c.set(x0 + i, y - 1, shade(body, 125));
            c.rect(x0 + i - 1, y, 3, 1, shade(body, 125));
            c.set(x0 + i, CY as i32, shade(body, 125));
        }
        c.set(x0 + 3, mouth + 2, accent);
        c.set(x0 + 5, mouth + 3, accent);
    }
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
