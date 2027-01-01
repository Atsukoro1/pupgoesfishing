//! What the toy maker's room is built of: light, wood, tin and string.

use crate::art_props::{Tones, pick, roundness};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::hash;

/// A place between pixels.
pub type P = (f32, f32);

pub const NIGHT: Tones = [0x1D1B46, 0x2D2C68, 0x42438E, 0x5E62B2, 0x8890D4];
pub const ROOF: Tones = [0x2A1B4E, 0x443074, 0x5F4A9A, 0x7D64B8, 0xA288D4];
pub const FLOOR: Tones = [0x332449, 0x533B5C, 0x77556B, 0x9C7876, 0xC6A28C];
pub const TIMBER: Tones = [0x38203C, 0x5C384C, 0x845458, 0xAE7B62, 0xD8AA7E];
pub const RULER: Tones = [0x8C5632, 0xC68C3E, 0xF0BE5A, 0xFFDF8C, 0xFFF4C6];
pub const BRASS: Tones = [0x70402F, 0xAE7034, 0xE8AC42, 0xFFDA78, 0xFFF7CC];
pub const RED: Tones = [0x611638, 0x9A243F, 0xD63E3F, 0xF46E50, 0xFFB084];
pub const STEEL: Tones = [0x35365C, 0x585E88, 0x838CB2, 0xB8C2D8, 0xF2F7FC];
pub const CREAM: Tones = [0x8F7296, 0xC2A2B0, 0xEACFC2, 0xFCECD6, 0xFFFCF0];
pub const TEAL: Tones = [0x1F4C64, 0x2F7480, 0x4FA298, 0x8ACDB0, 0xD2F0CC];
pub const PLUM: Tones = [0x3B2150, 0x5A3474, 0x80509C, 0xAC7AC2, 0xDCB2E4];
pub const OAK: Tones = [0x6E4048, 0x9A604C, 0xC48A58, 0xE2B072, 0xF8D8A0];
pub const COCOA: Tones = [0x482838, 0x70423F, 0x9C6448, 0xC68D5C, 0xEBBD85];
pub const SKY: Tones = [0x2A3C80, 0x3F62B0, 0x5E90D6, 0x93C0EE, 0xD6EEFF];
pub const YELLOW: Tones = [0xA8602E, 0xE0963A, 0xFCCB4C, 0xFFE68C, 0xFFF9D2];
pub const DARK: u32 = 0x1C1236;

/// A colour between two tones is made of both.
pub fn tone(tones: &Tones, level: f32, x: i32, y: i32) -> u32 {
    pick(tones, level + (bayer(x, y) as f32 - 7.5) / 48.0)
}

pub fn cells(x: i32, y: i32, w: i32, h: i32) -> impl Iterator<Item = (i32, i32)> {
    (y..y + h).flat_map(move |py| (x..x + w).map(move |px| (px, py)))
}

pub fn rows(c: &mut Canvas, (x, y): (i32, i32), inks: &[(char, u32)], rows: &[&str]) {
    c.stamp(x, y, rows, false, |letter, _, _| inks.iter().find(|i| i.0 == letter).map(|i| i.1));
}

/// Something by itself, with its dark rim.
pub fn made(w: i32, h: i32, draw: impl FnOnce(&mut Canvas)) -> Canvas {
    let mut c = Canvas::new(w, h);
    draw(&mut c);
    c.outline();
    c
}

/// A part of something, with a rim of its own.
pub fn part(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let own = made(c.w, c.h, draw);
    c.draw(&own, 0, 0, false);
}

/// Puts a picture with its middle on `x` and its lowest row just above `foot`.
pub fn put(c: &mut Canvas, it: &Canvas, x: i32, foot: i32) {
    c.draw(it, x - it.w / 2, foot - it.h, false);
}

/// How far a point is from a stretch, to which side, and how far along it.
fn beside((px, py): P, a: P, b: P) -> (f32, f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
    let (ox, oy) = (px - a.0 - dx * t, py - a.1 - dy * t);
    let light = -(ox * 0.5 + oy * 0.86);
    (ox.hypot(oy), light)
}

/// A round stick from one place to another.
pub fn rod(c: &mut Canvas, a: P, b: P, r: f32, tones: &Tones) {
    rod_of(c, &[a, b], r, tones);
}

/// The same with bends: a pipe, a branch, a cable.
pub fn rod_of(c: &mut Canvas, points: &[P], r: f32, tones: &Tones) {
    for two in points.windows(2) {
        let (a, b) = (two[0], two[1]);
        let (x0, x1) = (a.0.min(b.0) - r, a.0.max(b.0) + r);
        let (y0, y1) = (a.1.min(b.1) - r, a.1.max(b.1) + r);
        for (x, y) in cells(x0 as i32 - 1, y0 as i32 - 1, (x1 - x0) as i32 + 3, (y1 - y0) as i32 + 3) {
            let (far, light) = beside((x as f32 + 0.5, y as f32 + 0.5), a, b);
            if far <= r {
                c.set(x, y, tone(tones, 2.3 + light / r.max(0.8) * 1.5, x, y));
            }
        }
    }
}

pub fn ball(c: &mut Canvas, (cx, cy): P, (rx, ry): (f32, f32), tones: &Tones, lift: f32) {
    for (x, y) in cells((cx - rx) as i32 - 1, (cy - ry) as i32 - 1, rx as i32 * 2 + 4, ry as i32 * 2 + 4) {
        let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
        if dx * dx + dy * dy <= 1.0 {
            c.set(x, y, tone(tones, roundness(dx, dy) + lift, x, y));
        }
    }
}

/// A flat round thing in any colours: `ink` gets the place from -1.0 to 1.0.
pub fn disc(c: &mut Canvas, (cx, cy): P, (rx, ry): (f32, f32), ink: impl Fn(f32, f32, i32, i32) -> u32) {
    for (x, y) in cells((cx - rx) as i32 - 1, (cy - ry) as i32 - 1, rx as i32 * 2 + 4, ry as i32 * 2 + 4) {
        let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
        if dx * dx + dy * dy <= 1.0 {
            c.set(x, y, ink(dx, dy, x, y));
        }
    }
}

/// A ring of round metal or rubber.
pub fn hoop(c: &mut Canvas, (cx, cy): P, (rx, ry): (f32, f32), thick: f32, tones: &Tones) {
    for (x, y) in cells((cx - rx) as i32 - 1, (cy - ry) as i32 - 1, rx as i32 * 2 + 4, ry as i32 * 2 + 4) {
        let (px, py) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        let outer = (px / rx).powi(2) + (py / ry).powi(2);
        let inner = (px / (rx - thick)).powi(2) + (py / (ry - thick)).powi(2);
        if outer <= 1.0 && inner > 1.0 {
            let far = px.hypot(py).max(0.1);
            let across = (outer.sqrt() - (rx - thick / 2.0) / rx) * rx / thick * 2.0;
            let light = -(px / far * 0.5 + py / far * 0.86) * across;
            c.set(x, y, tone(tones, 2.4 + light * 1.5, x, y));
        }
    }
}

/// An upright round tin: its lid seen a little from above, and its side.
pub fn drum(c: &mut Canvas, cx: f32, (top, foot): P, (rx, ry): (f32, f32), side: impl Fn(f32, f32) -> (Tones, f32), lid: &Tones) {
    for (x, y) in cells((cx - rx) as i32 - 1, top as i32 - 1, rx as i32 * 2 + 4, (foot + ry - top) as i32 + 3) {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let dx = (px - cx) / rx;
        if dx.abs() > 1.0 {
            continue;
        }
        let bow = (1.0 - dx * dx).sqrt() * ry;
        if py >= top && py <= foot + bow {
            let (tones, lift) = side(dx, (py - top - bow) / (foot - top));
            let level = 2.9 - (dx + 0.38).powi(2) * 1.9 + lift - if dx > 0.86 { 0.5 } else { 0.0 };
            c.set(x, y, tone(&tones, level, x, y));
        }
    }
    disc(c, (cx, top), (rx, ry), |dx, dy, x, y| tone(lid, 2.9 - dx * 0.5 - dy * 0.5 + if dx * dx + dy * dy > 0.8 { 0.7 } else { 0.0 }, x, y));
}

/// A board with some grain: light on its upper edge, dark on its lower one.
pub fn board(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    for (px, py) in cells(x, y, w, h) {
        let grain = hash(px / 6, py, 600) % 6 == 0 && py > y;
        let level = if py == y { 3.5 } else if py == y + h - 1 { 1.3 } else { 2.4 };
        c.set(px, py, pick(tones, level - grain as i32 as f32 * 0.7 - (px == x + w - 1) as i32 as f32));
    }
}

/// A beam or post, light on its upper or left side.
pub fn beam(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    let stands = h >= w;
    for (px, py) in cells(x, y, w, h) {
        let (k, of, along) = if stands { (px - x, w, py) } else { (py - y, h, px) };
        let knot = hash(along / 5, k, 821) % 9 == 0;
        let level = if k == 0 { 3.3 } else if k == of - 1 { 1.0 } else { 2.3 } - knot as i32 as f32 * 0.7;
        c.set(px, py, pick(tones, level));
    }
}

/// Makes darker what is there; `thick` is how much, up to 256.
pub fn dim(c: &mut Canvas, x: i32, y: i32, thick: i32) {
    if c.get(x, y) != 0 {
        let step = (thick + (bayer(x, y) - 8) * 5).clamp(0, 230) / 26 * 26;
        c.blend(x, y, DARK, step);
    }
}

/// The shadow of something that stands on the floor.
pub fn shadow(c: &mut Canvas, (x, y): (i32, i32), (rx, ry): (i32, i32)) {
    for (px, py) in cells(x - rx, y - ry, rx * 2 + 1, ry * 2 + 1) {
        let far = ((px - x) as f32 / rx as f32).powi(2) + ((py - y) as f32 / ry as f32).powi(2);
        if far < 1.0 {
            dim(c, px, py, ((1.0 - far) * 260.0).min(120.0) as i32);
        }
    }
}

/// Lights up in the colour of a bulb: a shine and a hot middle.
pub fn bulb(c: &mut Canvas, (x, y): (i32, i32), tones: &Tones, big: bool) {
    let size: &[&str] = if big {
        &[".bb.", ".ss.", "dlld", "lwwl", "lwwl", ".ll."]
    } else {
        &[".b.", "dld", "lwl", ".l."]
    };
    let own = made(8, 9, |o| rows(o, (2, 1), &[('b', BRASS[1]), ('s', BRASS[2])], size));
    c.draw(&own, x - 3, y - 1, false);
    let off = if big { 2 } else { 1 };
    c.stamp(x - off + 1, y, size, false, |_, _, _| None);
    for (dy, row) in (0..).zip(size) {
        for (dx, l) in (0..).zip(row.chars()) {
            match l {
                'd' => c.glow(x - 1 + dx, y + dy, tones[2]),
                'l' => c.glow(x - 1 + dx, y + dy, tones[3]),
                'w' => c.glow(x - 1 + dx, y + dy, tones[4]),
                _ => {}
            }
        }
    }
}
