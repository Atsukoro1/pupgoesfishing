//! What the rooms of the tailor and the rod maker are both built of.

use crate::art_props::{Tones, pick, roundness};
use crate::art_pup::{self, Frame};
use crate::canvas::{Canvas, bayer, mix, shade};
use pup_shared::look::{Look, Slot, presets};
use pup_shared::map::{hash, noise};
use pup_shared::proto::Dir;

pub const T: i32 = 16;
/// The row where the wall at the back meets the floor.
pub const FLOOR: i32 = 5 * T;
/// How thick the walls at the sides and in front are.
pub const WALLS: i32 = 11;
const SHADOW: u32 = 0x2E1838;

// The colours of the houses of the harbour, from dark to light.
pub const RED: Tones = [0x5A2038, 0x86303F, 0xB04A49, 0xD2705A, 0xEFA57A];
pub const HONEY: Tones = [0x7C4236, 0xA86336, 0xD29342, 0xEDBC62, 0xFFE3A0];
pub const SEA: Tones = [0x234A58, 0x356A72, 0x528E8A, 0x80B4A2, 0xB8D8BC];
pub const TIMBER: Tones = [0x36202F, 0x55353D, 0x7A5048, 0xA2745A, 0xCA9F7A];
pub const DRIFT: Tones = [0x39435E, 0x52627C, 0x708698, 0x98ACB2, 0xC6D2CC];
pub const CREAM: Tones = [0xA97C94, 0xCFA3A8, 0xEBC9BC, 0xFBE6D2, 0xFFF8EA];
pub const GOLD: Tones = [0x9A5344, 0xCB8242, 0xF0B850, 0xFFDC86, 0xFFF6CE];
pub const STEEL: Tones = [0x4A4A68, 0x77789A, 0xA9ACC6, 0xD6D9E8, 0xFFFFFF];

/// Draws something on a sheet of its own and lays it over the rest with a dark
/// rim.
pub fn part(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(c.w, c.h);
    draw(&mut own);
    own.outline();
    c.draw(&own, 0, 0, false);
}

pub fn ball(c: &mut Canvas, (cx, cy): (f32, f32), (rx, ry): (f32, f32), tones: &Tones, lift: f32) {
    for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
        for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
            let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
            if dx * dx + dy * dy <= 1.0 {
                c.set(x, y, pick(tones, roundness(dx, dy) + lift));
            }
        }
    }
}

/// A piece of wood with light on its upper edge, a dark lower one and grain.
pub fn board(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    for (px, py) in (0..h).flat_map(|py| (0..w).map(move |px| (px, py))) {
        let (k, of, along) = if h > w { (px, w, py) } else { (py, h, px) };
        let grain = hash((along + y) / 6, k + x, 600) % 6 == 0;
        let edge = if k == 0 { 1.1 } else if k == of - 1 { -1.0 } else { 0.0 };
        let level = 2.5 + edge - grain as i32 as f32 * 0.6 - (px == w - 1) as i32 as f32;
        c.set(x + px, y + py, pick(tones, level));
    }
}

/// Darkens what is there, most at `y` and less below it.
pub fn shade_below(c: &mut Canvas, (left, right): (i32, i32), y: i32, long: i32, thick: i32) {
    for dy in 0..long {
        for x in left..right {
            if c.solid(x, y + dy) {
                let t = thick * (long - dy) / long + (bayer(x, y + dy) - 8) * 4;
                c.blend(x, y + dy, SHADOW, t.clamp(0, 200));
            }
        }
    }
}

/// The soft shadow of something that stands on the floor.
pub fn shadow(c: &mut Canvas, (cx, cy): (i32, i32), (rx, ry): (i32, i32)) {
    for y in cy - ry..=cy + ry {
        for x in cx - rx..=cx + rx {
            let d = ((x - cx) as f32 / rx as f32).powi(2) + ((y - cy) as f32 / ry as f32).powi(2);
            if d <= 1.0 {
                c.blend(x, y, SHADOW, 84);
            }
        }
    }
}

/// Floor, walls and the gap of the door. `wall` colours the wall at the back
/// above its panels.
pub fn shell(plan: &[&str], door: f32, floor: &Tones, panel: &Tones, wall: impl Fn(i32, i32) -> u32) -> Canvas {
    let (w, h) = (plan[0].len() as i32 * T, plan.len() as i32 * T);
    let mut c = Canvas::new(w, h);
    for y in FLOOR..h {
        for x in 0..w {
            let (row, down) = ((y - FLOOR) / 8, (y - FLOOR) % 8);
            let long = x + (hash(row, 3, 71) % 64) as i32;
            let (n, along) = (long / 64, long % 64);
            let plank = (hash(n, row, 72) % 5) as f32 / 4.0 - 0.5;
            let grain = noise(x, y * 7, 13, 73) > 0.66;
            let joint = along == 0 || down == 7;
            let nail = (along == 2 || along == 61) && down == 3;
            let level = 2.6 + plank * 0.7 + (down == 0) as i32 as f32 * 0.5 - grain as i32 as f32 * 0.5;
            c.set(x, y, pick(floor, if joint { 1.0 } else if nail { 1.4 } else { level }));
        }
    }
    for y in 0..FLOOR {
        for x in 0..w {
            c.set(x, y, wall(x, y));
        }
    }
    // Panels of wood up to the height of a pup.
    for x in 0..w {
        for y in FLOOR - 22..FLOOR {
            let (n, across) = ((x + 4) / 12, (x + 4) % 12);
            let level = 2.4 + (hash(n, 1, 74) % 3) as f32 * 0.25 - if across == 11 { 1.3 } else { 0.0 }
                + (across == 0) as i32 as f32 * 0.6
                - (hash(x, y / 5, 75) % 9 == 0) as i32 as f32 * 0.5;
            c.set(x, y, pick(panel, level));
        }
    }
    shade_below(&mut c, (0, w), FLOOR - 20, 4, 110);
    part(&mut c, |c| board(c, (-2, FLOOR - 24), (w + 4, 4), panel));
    board(&mut c, (0, FLOOR - 3), (w, 3), &TIMBER);
    shade_below(&mut c, (0, w), FLOOR, 9, 120);
    // A heavy beam under the ceiling.
    board(&mut c, (0, 0), (w, 7), &TIMBER);
    c.rect(0, 7, w, 1, TIMBER[0]);
    shade_below(&mut c, (0, w), 8, 9, 120);
    // The walls at the sides and in front, cut open.
    let gap = ((door * T as f32) as i32 - 17, (door * T as f32) as i32 + 17);
    for y in 0..h {
        for x in 0..w {
            let side = x.min(w - 1 - x);
            let front = h - 1 - y;
            let within = (gap.0..gap.1).contains(&x);
            let deep = if within { side } else { side.min(front) };
            if deep < WALLS {
                let color = match WALLS - 1 - deep {
                    0 => TIMBER[0],
                    1 => TIMBER[if x < w / 2 && side < WALLS { 2 } else { 3 }],
                    2 => TIMBER[2],
                    3 => TIMBER[1],
                    // Beyond them is the darkness that the room lies in.
                    _ => {
                        c.px[(y * w + x) as usize] = 0;
                        continue;
                    }
                };
                c.set(x, y, color);
            }
        }
    }
    // Shadow along the left wall, as the light comes from there.
    for y in FLOOR..h - WALLS {
        for x in WALLS..WALLS + 6 {
            c.blend(x, y, SHADOW, (WALLS + 6 - x) * 16);
        }
    }
    for x in [gap.0 - 4, gap.1] {
        part(&mut c, |c| board(c, (x, h - WALLS - 5), (4, WALLS + 5), &TIMBER));
    }
    c
}

/// Lies where one comes in: coarse, with two stripes.
pub fn mat(c: &mut Canvas, (cx, bottom): (i32, i32), tones: &Tones) {
    part(c, |c| {
        for y in 0..13 {
            for x in 0..28 {
                let stripe = x == 3 || x == 4 || x == 23 || x == 24;
                let level = if (x + y) % 2 == 0 { 2.0 } else { 2.8 } + stripe as i32 as f32 * 1.4 - (y == 12) as i32 as f32;
                c.set(cx - 14 + x, bottom - 13 + y, pick(tones, level));
            }
        }
    });
}

/// The panes of a window, from dark to light. They are cool and have to differ
/// in brightness, as the room puts the sky of the hour in their place.
const PANE: Tones = [0x2E2656, 0x5A4AA0, 0x7C66B8, 0xA88CD0, 0xE6D6F4];

/// The sky over the harbour and the water under it, `x` and `y` from the
/// middle of a window that is `r` wide.
fn outside(x: i32, y: i32, r: i32, seed: u32) -> u32 {
    let (sea, dither) = (r / 3, (bayer(x, y) - 7) as f32 / 16.0);
    if y < sea {
        let t = 1.2 + (y + r) as f32 / (sea + r) as f32 * 3.1 + dither;
        let (mx, my) = (x + r / 3, y + r / 2);
        let moon = mx * mx + my * my <= 9 && (mx - 2).pow(2) + (my + 1).pow(2) > 7;
        let star = t < 2.6 && hash(x, y, seed) % 41 == 0;
        return if moon { 0xFFF8DC } else if star { PANE[3] } else { pick(&PANE, t.max(1.0)) };
    }
    let t = 2.6 - (y - sea) as f32 / (r - sea) as f32 * 1.7 + dither;
    let ripple = hash(x / 3, y, seed + 1) % 7 == 0 && y % 2 == 0;
    pick(&PANE, if ripple { 3.0 } else { t.max(1.0) })
}

/// A round window with a deep frame, and a few roofs of the harbour in it.
pub fn round_window(c: &mut Canvas, (x, y): (i32, i32), r: i32, seed: u32) {
    let far = |dx: i32, dy: i32| ((dx * dx + dy * dy) as f32).sqrt();
    let reach = r + 5;
    part(c, |c| {
        for (dx, dy) in (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy))) {
            if far(dx, dy) <= r as f32 + 4.4 {
                let seam = (dx == dy || dx == -dy) as i32 as f32;
                c.set(x + dx, y + dy, pick(&TIMBER, 2.9 - (dx + dy * 2) as f32 / r as f32 * 0.6 - seam));
            }
        }
    });
    for (dx, dy) in (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (dx, dy))) {
        if far(dx, dy) <= r as f32 + 1.2 {
            c.set(x + dx, y + dy, TIMBER[0]);
        }
        if far(dx, dy) > r as f32 {
            continue;
        }
        // Houses on the other side of the water, one with a tip that leans.
        let sea = r / 3;
        let house = |mid: i32, half: i32, high: i32, tip: i32| {
            let up = sea - dy;
            (1..=high).contains(&up) && (dx - mid).abs() <= half
                || (high + 1..=high + tip).contains(&up) && (dx - mid).abs() <= (half + 2) * (high + tip - up) / tip
        };
        let window = [(-r / 2 - 1, 3), (-r / 2 + 2, 3), (r / 2, 4), (r / 2 + 4, 4)].contains(&(dx, sea - dy));
        let town = house(-r / 2, 4, 5, 7) || house(r / 2 + 2, 5, 7, 6) || house(r / 8, 3, 3, 4);
        let color = if town && window {
            0xFFDA8E
        } else if town {
            PANE[0]
        } else {
            outside(dx, dy, r, seed)
        };
        c.glow(x + dx, y + dy, color);
    }
    for k in -r..=r {
        for (dx, dy) in [(k, 0), (0, k)] {
            if far(dx, dy) <= r as f32 {
                c.set(x + dx, y + dy, TIMBER[2]);
                c.set(x + dx + (dx == 0) as i32, y + dy + (dx != 0 || dy == 0) as i32, TIMBER[0]);
            }
        }
    }
}

/// Something of what one can wear, cut out of the picture of a pup that wears
/// it, so that it is the very same, in its own colours or dyed. Gives the
/// picture without empty borders.
pub fn worn(slot: Slot, row: u8, dyed: Option<[u32; 3]>) -> Canvas {
    let mut look: Look = presets()[0].1;
    let bare = art_pup::draw(&look, Dir::Down, Frame::Stand, false);
    look.put_on(slot, row);
    if let Some(colors) = dyed {
        look.dyes[slot as usize] = colors;
    }
    let on = art_pup::draw(&look, Dir::Down, Frame::Stand, false);
    let [a, b, d] = look.dye(slot);
    let inks = [a, b, d, shade(a, 76), 0x2A2232, 0xFFFDF4];
    let mine = |x: i32, y: i32| {
        let p = on.get(x, y);
        on.solid(x, y) && p != bare.get(x, y) && inks.contains(&(p & 0xFF_FFFF))
    };
    let all: Vec<(i32, i32)> = (0..on.h).flat_map(|y| (0..on.w).map(move |x| (x, y))).filter(|&(x, y)| mine(x, y)).collect();
    let end = |f: fn(&(i32, i32)) -> i32| (all.iter().map(f).min().unwrap_or(0), all.iter().map(f).max().unwrap_or(0));
    let ((left, right), (top, low)) = (end(|p| p.0), end(|p| p.1));
    let mut c = Canvas::new(right - left + 3, low - top + 3);
    for (x, y) in all {
        c.set(x - left + 1, y - top + 1, on.get(x, y) & 0xFF_FFFF);
    }
    // Glasses have glass in them.
    if slot == Slot::Face {
        let frame = c.clone();
        for (x, y) in (0..frame.h).flat_map(|y| (0..frame.w).map(move |x| (x, y))) {
            let shut = |dx: i32, dy: i32| (1..6).any(|k| frame.solid(x + dx * k, y + dy * k));
            if !frame.solid(x, y) && shut(1, 0) && shut(-1, 0) && shut(0, 1) && shut(0, -1) {
                c.set(x, y, mix(b, 0xFFFFFF, if frame.solid(x - 1, y) { 200 } else { 60 }));
            }
        }
    }
    c.outline();
    c
}

/// Lays a picture down with the middle of its lower edge at a point.
pub fn stand(c: &mut Canvas, art: &Canvas, (x, y): (i32, i32)) {
    c.draw(art, x - art.w / 2, y - art.h + 1, false);
}

/// Colours for `Canvas::stamp`: digits are tones, `a` to `e` second ones.
pub fn inks<'a>(first: &'a Tones, second: &'a Tones) -> impl Fn(char, i32, i32) -> Option<u32> + 'a {
    move |letter, _, _| {
        Some(match letter {
            '0'..='4' => first[letter as usize - '0' as usize],
            'a'..='e' => second[letter as usize - 'a' as usize],
            'k' => 0x2A2232,
            'w' => 0xFFFFFF,
            _ => return None,
        })
    }
}
