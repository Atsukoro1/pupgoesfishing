//! What the rooms of the toy maker, the gardener and the tea lady are built of.

use crate::art_props::{self, Sprite, Tones, pick, roundness};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::{Prop, hash, noise};
use pup_shared::room::{self, Room};

/// A room is so large, and its back wall so high.
pub(super) const WIDE: i32 = 320;
pub(super) const HIGH: i32 = 208;
pub(super) const WALL: i32 = 80;
/// How much of the side and front walls one sees.
const EDGE: i32 = 12;

pub(super) const TIMBER: Tones = [0x36202F, 0x55353D, 0x7A5048, 0xA2745A, 0xCA9F7A];
pub(super) const OAK: Tones = [0x6E4544, 0x94624E, 0xB98259, 0xD6A26F, 0xEFC794];
pub(super) const CREAM: Tones = [0xA97C94, 0xCFA3A8, 0xEBC9BC, 0xFBE6D2, 0xFFF8EA];
pub(super) const GOLD: Tones = [0x9A5344, 0xCB8242, 0xF0B850, 0xFFDC86, 0xFFF6CE];
pub(super) const RED: Tones = [0x5A2038, 0x86303F, 0xB04A49, 0xD2705A, 0xEFA57A];
pub(super) const SEA: Tones = [0x234A58, 0x356A72, 0x528E8A, 0x80B4A2, 0xB8D8BC];
pub(super) const ROSE: Tones = [0x94396F, 0xC6588E, 0xEC86AC, 0xFBB8CA, 0xFFE6EA];
pub(super) const IRON: Tones = [0x2C2A42, 0x454862, 0x626A86, 0x8C97AE, 0xC3CCD8];
const PAPERS: [Tones; 3] = [
    [0xC4643A, 0xEC9642, 0xFFC163, 0xFFE094, 0xFFF8DC],
    [0xB03F4C, 0xDB6A5A, 0xF89878, 0xFFC4A0, 0xFFEEDA],
    [0xB04C78, 0xDC7C98, 0xF6A8B4, 0xFFD2CE, 0xFFF4EA],
];
const DARK: u32 = 0x2E1838;
/// The warm light of a lamp, for the lighting of the room.
pub(super) const LAMP: u32 = 0xFFC070;
/// What comes through a window. It is cool, and tells that there is one.
pub(super) const DUSK: u32 = 0xA898E0;

/// Places of a box, row by row.
pub(super) fn places(x: i32, y: i32, w: i32, h: i32) -> impl Iterator<Item = (i32, i32)> {
    (y..y + h).flat_map(move |py| (x..x + w).map(move |px| (px, py)))
}

/// Draws something on a sheet of its own and lays it over the rest with a dark
/// rim.
pub(super) fn part(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(c.w, c.h);
    draw(&mut own);
    own.outline();
    c.draw(&own, 0, 0, false);
}

pub(super) fn rows(c: &mut Canvas, (x, y): (i32, i32), inks: &[(char, u32)], rows: &[&str]) {
    c.stamp(x, y, rows, false, |letter, _, _| inks.iter().find(|i| i.0 == letter).map(|i| i.1));
}

pub(super) fn ball(c: &mut Canvas, (cx, cy): (f32, f32), (rx, ry): (f32, f32), tones: &Tones, lift: f32) {
    for (x, y) in places((cx - rx) as i32 - 1, (cy - ry) as i32 - 1, rx as i32 * 2 + 4, ry as i32 * 2 + 4) {
        let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
        if dx * dx + dy * dy <= 1.0 {
            c.set(x, y, pick(tones, roundness(dx, dy) + lift));
        }
    }
}

/// A board with some grain, light at the top and dark at the bottom.
pub(super) fn board(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    for (px, py) in places(x, y, w, h) {
        let grain = hash(px / 6, py, 600).is_multiple_of(6) && py > y;
        let level = if py == y { 3.6 } else if py == y + h - 1 { 1.2 } else { 2.4 };
        c.set(px, py, pick(tones, level - grain as i32 as f32 * 0.6 - (px == x + w - 1) as i32 as f32));
    }
}

/// A shadow that gets thinner downwards.
pub(super) fn shade_below(c: &mut Canvas, (left, right): (i32, i32), y: i32, long: i32) {
    for (x, py) in places(left, y, right - left, long) {
        let thick = 130 * (long - (py - y)) / long + (bayer(x, py) - 8) * 4;
        if c.get(x, py) != 0 {
            c.blend(x, py, DARK, thick.clamp(0, 160));
        }
    }
}

/// A soft round shadow on the floor.
pub(super) fn shadow(c: &mut Canvas, (x, y): (i32, i32), half: i32) {
    let high = (half as f32 * 0.38).max(2.0);
    for (px, py) in places(x - half, y - high as i32, half * 2 + 1, high as i32 * 2 + 1) {
        let (dx, dy) = ((px - x) as f32 / half as f32, (py - y) as f32 / high);
        if dx * dx + dy * dy <= 1.0 {
            c.blend(px, py, DARK, 84);
        }
    }
}

/// Puts a thing of the game on its foot, on a shelf or before a wall.
pub(super) fn show(c: &mut Canvas, it: &Sprite, (x, y): (i32, i32)) {
    c.draw(&it.art, x - it.foot.0, y - it.foot.1, false);
}

/// A cushion on every seat; the looks take turns.
pub(super) fn cushions(c: &mut Canvas, room: &Room, looks: [usize; 2]) {
    for (n, &seat) in room.seats.iter().enumerate() {
        let (x, y) = room::px(seat);
        let under = Prop::Cushion.seat().map_or(0, |s| s.up);
        shadow(c, (x, y + under), 12);
        show(c, &art_props::draw(Prop::Cushion, looks[n % 2]), (x, y + under));
    }
}

/// A thing by itself, for the front.
pub(super) fn alone(it: Sprite, (x, y): (i32, i32)) -> (Canvas, i32, i32) {
    // Its foot is a little above the lower edge of its picture.
    let below = it.art.h - 1 - it.foot.1;
    (it.art, x - it.foot.0, y + below)
}

/// Floor boards that run from side to side.
pub(super) fn floor(c: &mut Canvas, tones: &Tones, seed: u32) {
    for (x, y) in places(0, WALL, WIDE, HIGH - WALL) {
        let (row, down) = ((y - WALL) / 8, (y - WALL) % 8);
        let along = x + (hash(row, 1, seed) % 56) as i32;
        let (n, across) = (along / 56, along % 56);
        let joint = down == 7 || across == 0;
        let odd = (hash(n, row, seed) % 5) as f32 / 4.0 - 0.5;
        let grain = hash(along / 7, y, seed + 1).is_multiple_of(11);
        // It is a little darker in the corners of the room.
        let (dx, dy) = ((x - WIDE / 2) as f32 / 190.0, (y - 140) as f32 / 120.0);
        let far = dx * dx + dy * dy;
        let level = 2.95 + odd * 0.7 - far * 1.1 + (down == 0) as i32 as f32 * 0.35 - joint as i32 as f32 * 1.2
            - grain as i32 as f32 * 0.5 + (bayer(x, y) - 8) as f32 / 40.0;
        c.set(x, y, pick(tones, level));
    }
}

/// A plastered wall, lit from its middle.
pub(super) fn plaster(c: &mut Canvas, (left, right): (i32, i32), (top, foot): (i32, i32), tones: &Tones) {
    for (x, y) in places(left, top, right - left, foot - top) {
        let stain = (noise(x, y, 13, 811) - 0.5) * 0.7 + (bayer(x, y) - 8) as f32 / 26.0;
        let (dx, dy) = ((x - WIDE / 2) as f32 / 170.0, (y - 46) as f32 / 90.0);
        c.set(x, y, pick(tones, 3.3 - (dx * dx + dy * dy) * 1.5 + stain));
    }
}

/// Upright boards.
pub(super) fn boards(c: &mut Canvas, (left, right): (i32, i32), (top, foot): (i32, i32), tones: &Tones, seed: u32) {
    for (x, y) in places(left, top, right - left, foot - top) {
        let (n, across) = ((x - left) / 8, (x - left) % 8);
        let odd = (hash(n, 1, seed) % 5) as f32 / 4.0 - 0.5;
        let grain = hash(x, y / 7, seed).is_multiple_of(10);
        let edge = match across {
            0 => 0.6,
            7 => -1.1,
            _ => 0.0,
        };
        let (dx, dy) = ((x - WIDE / 2) as f32 / 180.0, (y - 46) as f32 / 90.0);
        let level = 2.85 - (dx * dx + dy * dy) * 1.1 + odd * 0.5 + edge - grain as i32 as f32 * 0.5;
        c.set(x, y, pick(tones, level + (bayer(x, y) - 8) as f32 / 40.0));
    }
}

/// A beam, light on its upper or left side.
pub(super) fn beam(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    let stands = h >= w;
    for (px, py) in places(x, y, w, h) {
        let (k, of, along) = if stands { (px - x, w, py) } else { (py - y, h, px) };
        let knot = hash(along / 4, k, 821).is_multiple_of(11);
        let level = if k == 0 { 3.2 } else if k == of - 1 { 1.0 } else { 2.2 } - knot as i32 as f32 * 0.7;
        c.set(px, py, pick(tones, level));
    }
    shade_under(c, if stands { (x + w, y, 1, h) } else { (x, y + h, w, 2) });
}

fn shade_under(c: &mut Canvas, (x, y, w, h): (i32, i32, i32, i32)) {
    for (px, py) in places(x, y, w, h) {
        if c.get(px, py) != 0 {
            c.blend(px, py, DARK, 90);
        }
    }
}

/// The side walls and the front one as one sees them from above, with a gap for
/// the door and the mat in it. Comes last.
pub(super) fn walls_around(c: &mut Canvas, tones: &Tones, mat: &Tones) {
    for (x, y) in places(0, 0, WIDE, HIGH) {
        let side = x.min(WIDE - 1 - x);
        let front = HIGH - 1 - y;
        let gap = (WIDE / 2 - 20..WIDE / 2 + 20).contains(&x);
        let deep = if gap { side } else { side.min(front) };
        if deep < EDGE {
            let level = match EDGE - 1 - deep {
                0 => 1.0,
                1 => 3.0,
                2 => 2.0,
                3 => 1.0,
                _ => -1.0,
            };
            // Beyond the walls there is only the evening.
            let n = (y * c.w + x) as usize;
            c.px[n] = 0;
            if level >= 0.0 {
                c.set(x, y, pick(tones, level));
            }
        }
    }
    // Posts beside the door.
    for x in [WIDE / 2 - 24, WIDE / 2 + 20] {
        part(c, |c| beam(c, (x, HIGH - 17), (4, 17), tones));
    }
    // The light of the room falls inwards on the walls' feet.
    for (x, y) in places(EDGE, WALL, 5, HIGH - WALL - EDGE) {
        c.blend(x, y, DARK, 90 - (x - EDGE) * 18);
    }
    part(c, |c| {
        for (x, y) in places(WIDE / 2 - 17, HIGH - 15, 34, 12) {
            let (dx, dy) = ((x - WIDE / 2 + 17).min(WIDE / 2 + 16 - x), (y - HIGH + 15).min(HIGH - 4 - y));
            if dx + dy == 0 {
                continue;
            }
            let knit = (x + y) % 2 == 0;
            let level = if dx.min(dy) == 1 { 3.6 } else { 2.0 + knit as i32 as f32 * 0.9 };
            c.set(x, y, pick(mat, level));
        }
    });
}

/// Panes from dark to light. Each of them gets the colour that the sky has at
/// the hour, see `scene/room.rs`.
const PANES: [u32; 5] = [0x1A1838, 0x4A4878, 0x7E7EA8, 0xB2B4D0, 0xE8EAFA];

fn pane(c: &mut Canvas, x: i32, y: i32, level: f32) {
    c.glow(x, y, pick(&PANES, level));
}

/// The lake seen through windows: sky above the row `far`, and under it the
/// water that mirrors it.
pub(super) fn outlook(c: &mut Canvas, (x, y): (i32, i32), far: i32, seed: u32) {
    let dither = (bayer(x, y) - 8) as f32 / 16.0;
    if y < far {
        let up = (far - y) as f32 / 12.0;
        let cloud = noise(x, y * 3, 26, seed) > 0.62;
        let star = up > 1.9 && hash(x, y, seed).is_multiple_of(150);
        pane(c, x, y, if star { 4.0 } else { 4.7 - up + dither + cloud as i32 as f32 * 0.8 });
    } else {
        let wave = noise(x, y * 5, 15, seed + 1) > 0.63;
        pane(c, x, y, 3.3 - (y - far) as f32 / 11.0 + dither * 0.9 + wave as i32 as f32 * 0.9);
    }
}

/// The moon, and its way over the water down to the row `end`.
pub(super) fn moon(c: &mut Canvas, (mx, my): (i32, i32), (far, end): (i32, i32)) {
    for (x, y) in places(mx - 16, my - 16, 33, 33) {
        let d = (((x - mx).pow(2) + (y - my).pow(2)) as f32).sqrt();
        if d <= 9.3 {
            let spot = [(-3, -2, 5), (3, 3, 4), (2, -4, 2)].iter().any(|s| (x - mx - s.0).pow(2) + (y - my - s.1).pow(2) <= s.2);
            c.glow(x, y, if spot { 0xFBE3B6 } else { 0xFFF6DA });
        } else if d + (bayer(x, y) - 8) as f32 * 0.3 < 13.0 {
            pane(c, x, y, 4.0);
        }
    }
    for y in far..end {
        let wide = 3 + (y - far) / 4 + (hash(0, y, 885) % 5) as i32;
        let aside = (hash(1, y, 885) % 5) as i32 - 2;
        for x in mx + aside - wide..=mx + aside + wide {
            if !hash(2, y, 885).is_multiple_of(4) && !hash(x / 3, y, 886).is_multiple_of(4) {
                if (x - mx).abs() < wide / 2 { c.glow(x, y, 0xFFF0CC) } else { pane(c, x, y, 4.0) }
            }
        }
    }
}

/// A small island in the sky, far away, with a light.
pub(super) fn far_island(c: &mut Canvas, (x, y): (i32, i32), half: i32, inside: impl Fn(i32, i32) -> bool) {
    for dx in -half..=half {
        let t = dx as f32 / half as f32;
        let round = (1.0 - t * t).sqrt();
        let (up, down) = ((round * 3.0 + (dx as f32 * 1.1).sin() * 0.9) as i32, (round * half as f32 * 0.62) as i32);
        for dy in -up..=down {
            if inside(x + dx, y + dy) {
                pane(c, x + dx, y + dy, if dy <= -up + 1 { 1.0 } else { 0.0 });
            }
        }
    }
    for (dx, tall) in [(-half / 2, 7), (half / 3, 5)] {
        for (px, py) in places(x + dx - 2, y - tall - 1, 5, 5) {
            if (px - x - dx).pow(2) + (py - y + tall - 1).pow(2) <= 5 && inside(px, py) {
                pane(c, px, py, 1.0);
            }
        }
    }
    if inside(x, y) {
        c.glow(x, y, 0xFFE2A0);
        c.glow(x, y + 1, 0xFFC878);
    }
}

/// A lantern of paper on a cord from the row `from`; `y` is its upper end.
pub(super) fn lantern(c: &mut Canvas, x: i32, from: i32, y: i32, r: f32, colour: usize) {
    let tones = &PAPERS[colour % PAPERS.len()];
    c.rect(x, from, 1, y - from, TIMBER[0]);
    let cy = y as f32 + r + 2.0;
    part(c, |c| {
        for (px, py) in places(x - r as i32 - 2, y, r as i32 * 2 + 5, r as i32 * 2 + 5) {
            let (dx, dy) = ((px - x) as f32 / (r + 0.6), (py as f32 - cy) / r);
            if dx * dx + dy * dy <= 1.0 {
                let rib = (py - y) % 3 == 0;
                c.glow(px, py, pick(tones, roundness(dx * 0.9, dy * 0.8) + 0.9 - rib as i32 as f32 * 0.9));
            }
        }
        c.rect(x - 1, y, 3, 2, TIMBER[2]);
        c.rect(x - 1, (cy + r) as i32 + 1, 3, 1, TIMBER[2]);
    });
    c.glow(x, (cy + r) as i32 + 3, tones[2]);
}

/// A shelf on the wall, on two brackets.
pub(super) fn shelf(c: &mut Canvas, (x, y): (i32, i32), w: i32, tones: &Tones) {
    for px in [x + 5, x + w - 8] {
        part(c, |c| rows(c, (px, y + 2), &[('3', tones[2]), ('2', tones[1])], &["3332", "332.", "32..", "2..."]));
    }
    part(c, |c| board(c, (x, y), (w, 3), tones));
    for (px, py) in places(x, y + 4, w, 3) {
        c.blend(px, py, DARK, 70);
    }
}

/// A counter of boards with a thick top. It stands on the last row of its
/// picture, `over` rows are free above it for what lies on it.
pub(super) fn counter(w: i32, high: i32, over: i32, top: &Tones, front: &Tones) -> Canvas {
    let mut c = Canvas::new(w, over + high);
    let y = over;
    for (px, py) in places(1, y + 9, w - 2, high - 10) {
        let (n, across) = ((px - 1) / 9, (px - 1) % 9);
        let odd = (hash(n, 3, 640) % 4) as f32 * 0.2;
        let edge = if across == 0 { 0.6 } else if across == 8 { -1.0 } else { 0.0 };
        let sunk = py > y + 13 && py < over + high - 6 && across > 0 && across < 8;
        c.set(px, py, pick(front, 2.3 + odd + edge - sunk as i32 as f32 * 0.25 - px as f32 / w as f32 * 0.7));
    }
    c.rect(1, over + high - 4, w - 2, 3, front[1]);
    c.rect(1, over + high - 4, w - 2, 1, front[3]);
    // The top, seen from above.
    for (px, py) in places(0, y + 1, w, 7) {
        let grain = hash(px / 9, py, 641).is_multiple_of(4);
        c.set(px, py, pick(top, 3.4 - grain as i32 as f32 * 0.7 + (py == y + 1) as i32 as f32 * 0.7));
    }
    c.rect(0, y + 7, w, 2, top[2]);
    c.rect(0, y + 8, w, 1, top[1]);
    for px in 1..w - 1 {
        for k in 0..3 {
            c.blend(px, y + 9 + k, DARK, 110 - k * 35);
        }
    }
    let mut framed = Canvas::new(w + 2, over + high + 1);
    framed.draw(&c, 1, 0, false);
    framed.outline();
    framed
}

/// Something on a counter.
pub(super) fn on(c: &mut Canvas, it: &Canvas, foot: (i32, i32), at: (i32, i32)) {
    c.draw(it, at.0 - foot.0, at.1 - foot.1, false);
}
