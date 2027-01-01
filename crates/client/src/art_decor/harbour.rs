//! The harbour of lanterns on the third island: what its houses are built of,
//! its bell tower, paper lanterns, a boat and a table for tea. The five shops
//! are in `harbour_shops.rs`. Also their doors when somebody stands before
//! them, the bell when somebody rings it, and the cups of those who drink tea.

use super::garden::{CREAM, GOLD, HOLLOW, Pen, ROSE, ball, board, inks, paint, part};
use super::garden_houses::door;
use super::{Glow, Moving, harbour_lake, harbour_shops};
use crate::art_props::{FUR, PLUM, Sprite, Tones, pick, roundness, sprite, tube};
use crate::canvas::{Canvas, LIT, OPAQUE, bayer, mix};
use pup_shared::map::{Prop, hash, noise};
use pup_shared::room;
use pup_shared::proto::Dir;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

// Tiles, from dark to light.
pub(crate) const RED: Tones = [0x5A2038, 0x86303F, 0xB04A49, 0xD2705A, 0xEFA57A];
pub(crate) const HONEY: Tones = [0x7C4236, 0xA86336, 0xD29342, 0xEDBC62, 0xFFE3A0];
pub(super) const WINE: Tones = [0x38204A, 0x523263, 0x70477E, 0x946A9C, 0xC39BC0];
// Walls.
pub(super) const PLASTER: Tones = [0x93707E, 0xBD9A94, 0xDDC0A8, 0xF1DDC0, 0xFFF3DC];
pub(super) const PEACH: Tones = [0x8A5560, 0xB67A6C, 0xD9A283, 0xEFC4A0, 0xFFE6C6];
pub(super) const DRIFT: Tones = [0x39435E, 0x52627C, 0x708698, 0x98ACB2, 0xC6D2CC];
pub(super) const SEA: Tones = [0x234A58, 0x356A72, 0x528E8A, 0x80B4A2, 0xB8D8BC];
pub(crate) const TIMBER: Tones = [0x36202F, 0x55353D, 0x7A5048, 0xA2745A, 0xCA9F7A];
const OAK: Tones = [0x5C3E40, 0x845E52, 0xA98062, 0xC8A177, 0xE4C798];
pub(super) const STONES: Tones = [0x564C64, 0x796D80, 0x9C9098, 0xC0B4B2, 0xE2D8CA];
/// The light behind windows.
const INDOORS: Tones = [0xC96A3C, 0xEB984C, 0xFFBD66, 0xFFDA8E, 0xFFF2C2];
/// Lanterns of paper: honey, coral, rose and pale sea.
pub(super) const PAPERS: [Tones; 4] = [
    [0xC4643A, 0xEC9642, 0xFFC163, 0xFFE094, 0xFFF8DC],
    [0xB03F4C, 0xDB6A5A, 0xF89878, 0xFFC4A0, 0xFFEEDA],
    [0xB04C78, 0xDC7C98, 0xF6A8B4, 0xFFD2CE, 0xFFF4EA],
    [0x3E7A84, 0x62A69E, 0x94CDB6, 0xC6E8CC, 0xF2FCEA],
];

/// Where the doors are, to the right of the feet of the houses: those of the
/// shops by their number, with the tower instead of the tea house, which comes
/// last. That one has only a curtain.
pub const DOORS: [i32; 6] = {
    let d = room::DOORS;
    [d[0], d[1], d[2], d[3], 0, d[4]]
};
/// The number of the door of the tower, and of the tea house.
pub const TOWER: usize = 4;
pub const TEA_HOUSE: usize = 5;
/// Half of how wide a door is, and how high.
const DOOR: (i32, i32) = (8, 31);

/// The number of the door of a house.
pub fn door_of(kind: Prop, look: usize) -> Option<usize> {
    match kind {
        Prop::Shop => Some([0, 1, 2, 3, TEA_HOUSE][look % 5]),
        Prop::BellTower => Some(TOWER),
        _ => None,
    }
}

pub fn looks(kind: Prop) -> usize {
    match kind {
        Prop::Shop => 5,
        Prop::LanternLine => LINES.len(),
        _ => harbour_lake::looks(kind),
    }
}

pub fn is_harbour(kind: Prop) -> bool {
    matches!(kind, Prop::Shop | Prop::BellTower | Prop::LanternLine | Prop::Rowboat | Prop::TeaTable)
        || harbour_lake::is_of_the_lake(kind)
}

pub fn draw(kind: Prop, look: usize) -> Sprite {
    match kind {
        Prop::Shop => harbour_shops::draw(look),
        Prop::BellTower => bell_tower(0.0),
        Prop::LanternLine => lantern_line(look),
        Prop::Rowboat => rowboat(),
        _ if harbour_lake::is_of_the_lake(kind) => harbour_lake::draw(kind, look),
        _ => tea_table(),
    }
}

/// All the lights that one of these gives off.
pub fn lights(kind: Prop, look: usize) -> Vec<Glow> {
    let light = |x: i32, up: i32, radius: i32, color: [i32; 3]| Glow { at: (x, up), radius, color };
    const WARM: [i32; 3] = [250, 164, 84];
    match kind {
        Prop::Shop => harbour_shops::WINDOWS[look % 5].iter().map(|&(x, up, radius)| light(x, up, radius, WARM)).collect(),
        Prop::BellTower => vec![light(0, 128, 150, [256, 186, 104]), light(0, 50, 46, WARM), light(0, 14, 50, WARM)],
        Prop::LanternLine => {
            let all = hung(look);
            all.iter().map(|&(x, up, _)| light(x, up - 6, 40, [150, 92, 56])).collect()
        }
        Prop::Rowboat => vec![light(25, 24, 46, [240, 170, 90])],
        _ => harbour_lake::lights(kind, look),
    }
}

pub fn draw_moving(frame: &mut Canvas, kind: Prop, look: usize, it: &Moving) {
    let mut pen = Pen::new(frame, it);
    match kind {
        Prop::Shop => harbour_shops::draw_moving(&mut pen, look),
        Prop::TeaTable => puffs(&mut pen, (-2, 17), 1.5, 15.0),
        _ => harbour_lake::draw_moving(&mut pen, kind),
    }
}

/// A door that is open by so much, from 0.0 to 1.0, drawn over the picture of
/// its house at `foot`. All the windows of the house get brighter with it, and
/// the tea house has nothing else to open.
pub fn draw_open(frame: &mut Canvas, house: &Sprite, number: usize, foot: (i32, i32), open: f32) {
    let (left, top) = (foot.0 - house.foot.0, foot.1 - house.foot.1);
    for (y, row) in (0..).zip(house.art.px.chunks_exact(house.art.w as usize)) {
        for (x, &p) in (0..).zip(row).filter(|(_, p)| (LIT..OPAQUE).contains(*p)) {
            frame.glow(left + x, top + y, mix(p, 0xFFFCE8, (open * 96.0) as i32));
        }
    }
    if number == TEA_HOUSE {
        return;
    }
    let (half, high) = DOOR;
    let (middle, ground) = (house.foot.0 + DOORS[number], house.foot.1);
    let wide = half * 2 + 1;
    // The leaf turns inwards on its left side and gets narrow.
    let leaf = (wide as f32 * (1.0 - open * 0.74)).round() as i32;
    for y in ground - high..ground - 2 {
        for n in 0..wide {
            let (dx, dy) = ((n - half) as f32 / half as f32, (y - (ground - high + half)) as f32 / half as f32);
            if dy < 0.0 && dx * dx + dy * dy > 1.0 {
                continue;
            }
            let (x, at) = (left + middle - half + n, top + y);
            if n < leaf {
                let p = house.art.get(middle - half + n * wide / leaf, y);
                frame.set(x, at, mix(p, DARK, (open * 90.0) as i32));
            } else if n == leaf {
                frame.set(x, at, TIMBER[0]);
            } else if y >= ground - 5 {
                frame.glow(x, at, [TIMBER[4], HONEY[2], TIMBER[3]][(y - ground + 5) as usize]);
            } else {
                let down = (y - ground + high) as f32 / high as f32;
                frame.glow(x, at, pick(&INDOORS, 4.6 - down * 2.3 - dx.abs() * 0.9 + (bayer(x, at) - 8) as f32 / 16.0));
            }
        }
    }
}

/// The light that falls out of an open door on the ground before it.
pub fn light_before(frame: &mut Canvas, number: usize, foot: (i32, i32), open: f32) {
    for (dx, dy) in (0..12).flat_map(|dy| (-16..=16).map(move |dx| (dx, dy))) {
        let far = (dx as f32 / (10.0 + dy as f32 * 0.5)).powi(2) + (dy as f32 / 12.0).powi(2);
        let (x, y) = (foot.0 + DOORS[number] + dx, foot.1 + 1 + dy);
        if far < 1.0 {
            let soft = (1.0 - far) * open * 150.0 + ((bayer(x, y) - 8) * 2) as f32;
            frame.blend(x, y, 0xFFE2A0, (soft as i32).clamp(0, 150));
        }
    }
}

/// How long the bell swings.
pub const RINGS_MS: i32 = 7_200;
/// So many pictures of the bell to each side, and how far apart they are.
const TURNS: i32 = 8;
const TURN: f32 = 0.075;

/// The bell while it rings, `age` milliseconds after somebody pulled its rope.
/// Everything else in its room is drawn with it.
pub fn draw_bell(frame: &mut Canvas, foot: (i32, i32), age: i32) {
    static ROOMS: [OnceLock<Canvas>; (TURNS * 2 + 1) as usize] = [const { OnceLock::new() }; (TURNS * 2 + 1) as usize];
    if !(0..RINGS_MS).contains(&age) {
        return;
    }
    let t = age as f32;
    let far = (1.0 - t / RINGS_MS as f32).powf(1.2) * (t / 260.0).min(1.0);
    let turn = ((t / 1_150.0 * TAU).sin() * far * TURNS as f32).round() as i32;
    if turn == 0 {
        return;
    }
    let (left, top, wide, high) = (29, 33, 35, 30);
    let room = ROOMS[(turn + TURNS) as usize].get_or_init(|| {
        let tower = bell_tower(turn as f32 * TURN);
        let mut room = Canvas::new(wide, high);
        room.draw(&tower.art, -left, -top, false);
        room
    });
    frame.draw(room, foot.0 - 46 + left, foot.1 - 145 + top, false);
}

/// A cup of tea in the paws of a pup that sits.
#[derive(Clone, Copy)]
pub struct Cup {
    /// Where the pup looks.
    pub dir: Dir,
    /// The colours of its sleeve and its paw.
    pub arm: [u32; 2],
    /// It takes a sip.
    pub sips: bool,
}

/// Draws the cup, by the feet of the pup on the frame.
pub fn draw_cup(frame: &mut Canvas, (x, y): (i32, i32), cup: &Cup, clock: u32) {
    const CUP: [&str; 6] = [".kkkk.", "kTtttk", "kCCcck", "kPPppk", "kCccdk", ".kkkk."];
    let lift = if cup.sips { 3 } else { 0 };
    let [sleeve, paw] = cup.arm;
    let rim = mix(DARK, paw, 50);
    // The left corner of the cup. At the mouth it comes closer.
    let (cx, cy) = match cup.dir {
        // Whoever turns its back keeps the cup to itself.
        Dir::Up => return,
        Dir::Down => (x - 3, y - 10 - lift),
        Dir::Right => (x + 7 - cup.sips as i32, y - 11 - lift),
        Dir::Left => (x - 13 + cup.sips as i32, y - 11 - lift),
    };
    if cup.dir == Dir::Down {
        // A paw on each side.
        for (px, toe) in [(cx - 2, cx - 1), (cx + 5, cx + 5)] {
            frame.rect(px, cy + 1, 3, 5, rim);
            frame.rect(toe, cy + 2, 2, 3, paw);
        }
    } else {
        // One arm reaches out, with a rim of its own before the body.
        let side = if cup.dir == Dir::Left { -1 } else { 1 };
        let at = |n: i32| (if side > 0 { x + 1 + n } else { x - 2 - n }, y - 7 - n * (1 + lift) / 6);
        (0..7).map(at).for_each(|(ax, ay)| frame.rect(ax, ay - 1, 1, 4, rim));
        for n in 0..7 {
            let (ax, ay) = at(n);
            frame.rect(ax, ay, 1, 2, if n < 4 { sleeve } else { paw });
        }
    }
    frame.stamp(cx, cy, &CUP, cup.dir == Dir::Left, |l, _, _| {
        Some(match l {
            'k' => DARK,
            'T' => 0xC8803E,
            't' => 0x9C5A34,
            'C' => CREAM[4],
            'c' => CREAM[3],
            'd' => CREAM[2],
            'P' => SEA[3],
            _ => SEA[2],
        })
    });
    let steam = Moving { foot: (cx + 2, cy), flip: false, clock: clock.wrapping_add(x as u32 * 191), fish: None };
    puffs(&mut Pen::new(frame, &steam), (0, 1), 1.3, 14.0);
}

/// Steam or smoke that rises and fades.
pub(super) fn puffs(pen: &mut Pen, (x, up): (i32, i32), size: f32, high: f32) {
    for n in 0..5 {
        let t = (pen.it.clock as f32 / 4600.0 + n as f32 / 5.0 + x as f32 * 0.13).fract();
        let cx = x as f32 + t * high * 0.24 + (t * 6.0 + n as f32).sin() * 1.8;
        let cy = up as f32 + t * high;
        let r = size * (0.55 + t);
        for py in (cy - r) as i32..=(cy + r) as i32 {
            for px in (cx - r).floor() as i32..=(cx + r) as i32 {
                let (dx, dy) = (px as f32 - cx, py as f32 - cy);
                if dx * dx + dy * dy <= r * r {
                    pen.blend(px, py, 0xFFF1E4, ((1.0 - t) * 130.0) as i32);
                }
            }
        }
    }
}

/// Nobody here builds straight. Moves the rows of a picture aside by `lean`,
/// which knows how far above the foot they are, and its columns down by `sag`.
/// At the foot everything stays where it is.
pub(super) fn crooked(c: &mut Canvas, foot: i32, lean: impl Fn(f32) -> f32, sag: impl Fn(f32) -> f32) {
    let before = c.clone();
    for y in 0..c.h {
        let up = (foot - y).max(0) as f32;
        let aside = lean(up).round() as i32;
        for x in 0..c.w {
            let down = (sag(x as f32) * (up / 50.0).min(1.0)).round() as i32;
            c.px[(y * c.w + x) as usize] = before.get(x - aside, y - down);
        }
    }
}

/// Rows of round tiles on a roof, whole ones at the eaves. `edges` are its left
/// and right at 0.0 (the top) to 1.0.
pub(super) fn tiles(
    c: &mut Canvas, (top, bottom): (i32, i32), tones: &Tones, seed: u32, edges: impl Fn(f32) -> (f32, f32),
) {
    for y in top..=bottom {
        let t = (y - top) as f32 / (bottom - top).max(1) as f32;
        let (left, right) = edges(t);
        let (row, down) = ((bottom - y) / 5, 4 - (bottom - y) % 5);
        for x in left.round() as i32..=right.round() as i32 {
            let shifted = x + row % 2 * 3 + 70;
            let (n, along) = (shifted / 7, shifted % 7);
            let joint = along == 0 && down > 0 || down == 4 && (along == 1 || along == 6);
            if joint && y == bottom {
                continue;
            }
            let across = (x as f32 - left) / (right - left).max(1.0);
            let odd = (hash(n, row, seed) % 16) as f32 / 15.0 - 0.5;
            let bow = match (down, along) {
                (0, _) => -0.9,
                (1, _) => -0.25,
                (2 | 3, 2..=3) => 0.55,
                (4, _) => 0.25,
                _ => 0.0,
            };
            let level = 3.25 - across * 1.55 - t * 0.3 + odd * 0.85 + bow;
            c.set(x, y, pick(tones, if joint { level - 1.4 } else { level }));
        }
    }
}

/// Moss that has crept over a roof in flat cushions: a box for each of them.
pub(super) fn moss(c: &mut Canvas, patches: &[(i32, i32, i32, i32)]) {
    const MOSS: Tones = [0x3F5A4E, 0x587656, 0x779262, 0x9DB378, 0xC6D39A];
    let grows = |x: i32, y: i32| {
        patches.iter().any(|&(left, top, wide, high)| {
            let (dx, dy) = ((x - left) as f32 / wide as f32 * 2.0 - 1.0, (y - top) as f32 / high as f32 * 2.0 - 1.0);
            dx * dx + dy * dy + (noise(x, y * 2, 5, 693) - 0.5) * 1.5 < 0.72
        })
    };
    let before = c.clone();
    paint(c, |x, y| {
        (before.solid(x, y) && before.solid(x, y + 1) && grows(x, y)).then(|| {
            let (top, low) = (!grows(x, y - 1), !grows(x, y + 1));
            pick(&MOSS, 2.4 + top as i32 as f32 * 1.2 - low as i32 as f32 * 1.4 + (noise(x, y, 3, 694) - 0.5) * 1.6)
        })
    });
}

/// The shadow that hangs under eaves, awnings and sills.
pub(super) fn shade_below(c: &mut Canvas, (left, right): (i32, i32), y: i32, long: i32) {
    for dy in 0..long {
        for x in left..=right {
            let thick = 150 * (long - dy) / long + (bayer(x, y + dy) - 8) * 5;
            if c.get(x, y + dy) != 0 {
                c.blend(x, y + dy, 0x2E1838, thick.clamp(0, 190));
            }
        }
    }
}

/// How light a wall is from its left end to its right one.
fn across(x: i32, (left, right): (i32, i32)) -> f32 {
    (x - left) as f32 / (right - left).max(1) as f32
}

/// A plastered wall, a little stained.
pub(super) fn plaster(c: &mut Canvas, ends: (i32, i32), (top, foot): (i32, i32), tones: &Tones) {
    for y in top..=foot {
        for x in ends.0..=ends.1 {
            let stain = (noise(x, y, 11, 811) - 0.5) * 1.1 + (bayer(x, y) - 8) as f32 / 34.0;
            let down = (y - top) as f32 / (foot - top).max(1) as f32;
            c.set(x, y, pick(tones, 3.55 - across(x, ends) * 0.95 - down * 0.35 + stain));
        }
    }
}

/// A wall of boards; `upright` ones stand, the others lie.
pub(super) fn boards(c: &mut Canvas, ends: (i32, i32), (top, foot): (i32, i32), tones: &Tones, upright: bool, seed: u32) {
    for y in top..=foot {
        for x in ends.0..=ends.1 {
            let (over, along) = if upright { (x - ends.0, y) } else { (y - top, x) };
            let (n, down) = (over / 6, over % 6);
            let joint = (along + (hash(n, 1, seed) % 29) as i32) % 29 == 0;
            let plank = (hash(n, (along + (hash(n, 1, seed) % 29) as i32) / 29, seed + 1) % 5) as f32 / 4.0 - 0.5;
            let grain = hash(along / 6, over, seed + 2) % 9 == 0;
            let edge = match down {
                0 => 0.7,
                5 => -1.25,
                _ => 0.0,
            };
            let level = 2.95 - across(x, ends) * 1.0 + plank * 0.6 + edge - (joint && down != 5) as i32 as f32 * 1.1
                - grain as i32 as f32 * 0.5;
            c.set(x, y, pick(tones, level));
        }
    }
}

/// A beam, light where it faces the sun and with its own thin shadow.
pub(super) fn beam(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32)) {
    let stands = h >= w;
    for (px, py) in (0..h).flat_map(|py| (0..w).map(move |px| (px, py))) {
        let (k, of, along) = if stands { (px, w, py) } else { (py, h, px) };
        let knot = hash(along / 4, k, 821) % 11 == 0;
        let level = if k == 0 { 3.3 } else if k == of - 1 { 1.0 } else { 2.2 } - knot as i32 as f32 * 0.7;
        c.set(x + px, y + py, pick(&TIMBER, level));
    }
    for k in 0..if stands { h } else { w } {
        let (px, py) = if stands { (x + w, y + k) } else { (x + k, y + h) };
        if c.get(px, py) != 0 {
            c.blend(px, py, 0x2E1838, 90);
        }
    }
}

/// A row of stones that a house stands on.
pub(super) fn footing(c: &mut Canvas, (left, right): (i32, i32), (top, foot): (i32, i32), seed: u32) {
    for y in top..=foot {
        for x in left..=right {
            let (row, down) = ((y - top) / 5, (y - top) % 5);
            let shifted = x + row * 5 + (hash(x / 40, row, seed) % 3) as i32;
            let (n, along) = (shifted / 9, shifted % 9);
            let joint = along == 0 || down == 4;
            let level = 3.3 - across(x, (left, right)) * 1.3 + (hash(n, row, seed) % 4) as f32 * 0.25 - 0.4
                + if down == 0 { 0.6 } else { 0.0 };
            c.set(x, y, pick(&STONES, if joint { level - 2.0 } else { level }));
        }
    }
}

/// Warm light behind panes: brightest at the top.
pub(super) fn lit(c: &mut Canvas, (left, right): (i32, i32), (top, foot): (i32, i32), inside: impl Fn(i32, i32) -> bool) {
    for y in top..=foot {
        for x in left..=right {
            if inside(x, y) {
                let t = (y - top) as f32 / (foot - top).max(1) as f32;
                let side = (across(x, (left, right)) - 0.4).abs();
                c.glow(x, y, pick(&INDOORS, 4.7 - t * 2.5 - side * 1.3 + (bayer(x, y) - 8) as f32 / 18.0));
            }
        }
    }
}

/// A round window in a thick frame, with a cross of wood.
pub(super) fn round_window(c: &mut Canvas, (x, y): (i32, i32), r: f32, wood: &Tones) {
    let far = |px: i32, py: i32| (((px - x).pow(2) + (py - y).pow(2)) as f32).sqrt();
    let reach = r as i32 + 4;
    part(c, |c| {
        for (px, py) in (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (x + dx, y + dy))) {
            if far(px, py) <= r + 2.6 {
                c.set(px, py, pick(wood, 2.6 - (px - x + (py - y) * 2) as f32 / r * 0.7));
            }
        }
    });
    for (px, py) in (-reach..=reach).flat_map(|dy| (-reach..=reach).map(move |dx| (x + dx, y + dy))) {
        if far(px, py) <= r + 0.7 {
            c.set(px, py, TIMBER[0]);
        }
    }
    let reach = r as i32;
    lit(c, (x - reach, x + reach), (y - reach, y + reach), |px, py| far(px, py) <= r);
    for k in -reach..=reach {
        for (px, py) in [(x + k, y), (x, y + k)] {
            if far(px, py) <= r {
                c.set(px, py, wood[1]);
            }
        }
    }
}

/// A wide window with a round top and a sill, for what is for sale.
pub(super) fn show_window(c: &mut Canvas, (left, right): (i32, i32), (top, foot): (i32, i32), wood: &Tones) {
    let inside = move |x: i32, y: i32, grow: i32| {
        let (l, r, t) = (left - grow, right + grow, top - grow);
        let (half, mid) = ((r - l) as f32 / 2.0, (l + r) as f32 / 2.0);
        let bow = ((x as f32 - mid) / half).abs().powf(2.6) * 7.0;
        x >= l && x <= r && y as f32 >= t as f32 + bow && y <= foot + grow
    };
    part(c, |c| paint(c, |x, y| inside(x, y, 3).then(|| pick(wood, 3.5 - across(x, (left, right)) * 1.4 - (y > foot) as i32 as f32))));
    paint(c, |x, y| inside(x, y, 1).then_some(TIMBER[0]));
    lit(c, (left, right), (top, foot), |x, y| inside(x, y, 0));
    part(c, |c| board(c, (left - 5, foot + 2), (right - left + 11, 4), wood));
}

/// A house door with a small round pane, and a worn step in front of it.
pub(super) fn entrance(c: &mut Canvas, x: i32, foot: i32, (half, high): (i32, i32), tones: &Tones) {
    door(c, (x, foot), (half, high), tones);
    let y = foot - high + half;
    for (dx, dy) in (-3..=3).flat_map(|dy| (-3..=3).map(move |dx| (dx, dy))) {
        match dx * dx + dy * dy {
            ..=5 => c.glow(x + dx, y + dy, if dy < 0 { INDOORS[4] } else { INDOORS[3] }),
            6..=10 => c.set(x + dx, y + dy, tones[0]),
            _ => {}
        }
    }
    part(c, |c| board(c, (x - half - 4, foot - 2), (half * 2 + 9, 3), &STONES));
}

/// A lantern of paper that hangs from a point.
pub(crate) fn paper(c: &mut Canvas, (x, y): (i32, i32), r: f32, colour: usize) {
    let tones = &PAPERS[colour % 4];
    let (cx, cy) = (x as f32, y as f32 + r + 2.0);
    part(c, |c| {
        for py in (cy - r) as i32..=(cy + r) as i32 {
            for px in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
                let (dx, dy) = ((px as f32 - cx) / (r + 0.6), (py as f32 - cy) / r);
                if dx * dx + dy * dy <= 1.0 {
                    let rib = (py - y) % 3 == 0;
                    c.glow(px, py, pick(tones, roundness(dx * 0.9, dy * 0.8) + 0.9 - rib as i32 as f32 * 0.9));
                }
            }
        }
        c.rect(x - 1, y, 3, 2, TIMBER[2]);
        c.rect(x - 1, (cy + r) as i32 + 1, 3, 1, TIMBER[2]);
    });
    c.glow(x, (cy + r) as i32 + 3, tones[2]);
    c.glow(x, (cy + r) as i32 + 4, tones[1]);
}

/// Lines with lanterns between two roofs: both ends, to the right of the foot
/// and above it, and how far the middle hangs down.
const LINES: [((i32, i32), (i32, i32), i32); 2] = [((-31, 76), (46, 85), 15), ((-46, 85), (24, 78), 14)];

/// Where the lanterns of a line hang, and their colours.
fn hung(look: usize) -> Vec<(i32, i32, usize)> {
    let (a, b, sag) = LINES[look % LINES.len()];
    let count = (b.0 - a.0) / 18;
    (0..count)
        .map(|n| {
            let t = (n as f32 + 1.0) / (count as f32 + 1.0);
            let x = a.0 as f32 + (b.0 - a.0) as f32 * t;
            let up = a.1 as f32 + (b.1 - a.1) as f32 * t - sag as f32 * 4.0 * t * (1.0 - t);
            (x.round() as i32, up.round() as i32, [0, 1, 0, 2][(n as usize + look) % 4])
        })
        .collect()
}

fn lantern_line(look: usize) -> Sprite {
    let mut c = Canvas::new(100, 112);
    let (fx, foot) = (50, 108);
    let (a, b, sag) = LINES[look % LINES.len()];
    for n in 0..=200 {
        let t = n as f32 / 200.0;
        let x = a.0 as f32 + (b.0 - a.0) as f32 * t;
        let up = a.1 as f32 + (b.1 - a.1) as f32 * t - sag as f32 * 4.0 * t * (1.0 - t);
        c.set(fx + x.round() as i32, foot - up.round() as i32, TIMBER[1]);
    }
    for (x, up, colour) in hung(look) {
        paper(&mut c, (fx + x, foot - up), if colour == 1 { 4.6 } else { 5.4 }, colour);
    }
    Sprite { art: c, foot: (fx, foot), sway: 0.0, shadow: 0, hover: (0, 0.0), roots: Vec::new() }
}

/// A boat of planks with a lantern at its bow, seen from the side.
fn rowboat() -> Sprite {
    let mut c = Canvas::new(76, 50);
    let (cx, water) = (36.0f32, 42);
    let rim = |x: f32| 29.0 - ((x - cx) / 30.0).abs().powf(2.4) * 7.0;
    // The far side from within, a bench and a net.
    part(&mut c, |c| {
        paint(c, |x, y| {
            let dx = (x as f32 - cx) / 30.0;
            (dx.abs() <= 0.97 && y as f32 >= rim(x as f32) - 3.0 * (1.0 - dx * dx) && (y as f32) < rim(x as f32) + 4.0)
                .then(|| pick(&TIMBER, if (y as f32) < rim(x as f32) - 2.0 { 3.4 } else { 1.0 }))
        })
    });
    part(&mut c, |c| ball(c, (22.0, 27.0), (8.0, 4.4), &SEA, 0.2));
    for (x, y) in (22..31).flat_map(|y| (13..31).map(move |x| (x, y))) {
        if c.get(x, y) != 0 && (x + y) % 4 == 0 && SEA.contains(&(c.get(x, y) & 0xFF_FFFF)) {
            c.set(x, y, SEA[0]);
        }
    }
    part(&mut c, |c| ball(c, (29.0, 25.5), (2.4, 2.4), &RED, 0.6));
    part(&mut c, |c| board(c, (38, 25), (10, 4), &FUR));
    // The near side, in three rows of planks with a red one on top.
    part(&mut c, |c| {
        paint(c, |x, y| {
            let dx = (x as f32 - cx) / 31.0;
            let (top, low) = (rim(x as f32), water as f32 - dx.abs().powf(3.0) * 9.0);
            if dx.abs() > 1.0 || (y as f32) < top || y as f32 > low {
                return None;
            }
            let down = (y as f32 - top) as i32;
            let seam = down == 4 || down == 9;
            let level = 3.3 - dx * 1.1 - down as f32 * 0.12 - seam as i32 as f32 * 1.4 + (down == 0) as i32 as f32 * 0.6;
            Some(pick(if down < 4 { &RED } else { &FUR }, level))
        })
    });
    // An oar lies across it.
    part(&mut c, |c| tube(c, &HONEY, 60, |t| (30.0 + t * 24.0, 22.0 + t * 15.0, if t > 0.72 { 2.1 } else { 0.9 })));
    // A bent hook with the lantern.
    tube(&mut c, &TIMBER, 60, |t| {
        if t < 0.6 { (62.0, 26.0 - t / 0.6 * 17.0, 1.1) } else { (62.0 + (t - 0.6) * 9.0, 9.0 - ((t - 0.6) * 2.5 * PI).sin() * 2.0, 0.9) }
    });
    paper(&mut c, (66, 10), 4.2, 0);
    let mut it = sprite(c, (cx as i32 + 5, water), 0.0, 0);
    it.roots.clear();
    it
}

/// Low enough for cushions around it, with a pot and two cups.
fn tea_table() -> Sprite {
    let mut c = Canvas::new(40, 32);
    for x in [11, 25] {
        part(&mut c, |c| c.rect(x, 20, 4, 7, TIMBER[1]));
    }
    part(&mut c, |c| ball(c, (19.5, 19.0), (14.5, 5.2), &TIMBER, 0.6));
    c.ellipse(19.0, 18.2, 11.5, 3.5, TIMBER[3]);
    part(&mut c, |c| {
        tube(c, &ROSE, 20, |t| (20.0 + t * 4.0, 14.0 - t * 3.0, 1.0));
        ball(c, (17.0, 13.5), (4.8, 4.0), &ROSE, 0.4);
        c.rect(16, 8, 3, 2, ROSE[3]);
    });
    for x in [10, 27] {
        part(&mut c, |c| c.stamp(x, 16, &["444", "322", ".2."], false, inks(&CREAM, &CREAM)));
    }
    sprite(c, (19, 26), 0.0, 14)
}

/// The landmark: it can be seen from every shore. Its bell hangs aside by
/// `turn`, in radians.
fn bell_tower(turn: f32) -> Sprite {
    let mut c = Canvas::new(92, 150);
    let (cx, foot) = (46, 145);
    // The shaft of upright boards, narrower at the top.
    let half = |y: i32| 13.0 + (y - 58) as f32 / 62.0 * 6.0;
    part(&mut c, |c| {
        boards(c, (cx - 24, cx + 24), (58, 124), &OAK, true, 831);
        for (x, y) in (56..126).flat_map(|y| (0..92).map(move |x| (x, y))) {
            if (x - cx).abs() as f32 > half(y) {
                c.px[(y * 92 + x) as usize] = 0;
            }
        }
    });
    // Beams at the corners and crossed braces.
    for side in [-1.0f32, 1.0] {
        tube(&mut c, &TIMBER, 130, |t| (cx as f32 + side * (half(58 + (t * 66.0) as i32) - 1.0), 58.0 + t * 66.0, 1.6));
    }
    for (a, b) in [(74, 92), (92, 74)] {
        for (dy, tone) in [(0, 3), (1, 2), (2, 1)] {
            c.line((cx - 13, a + dy), (cx + 13, b + dy), TIMBER[tone]);
        }
    }
    beam(&mut c, (cx - 14, 71), (29, 3));
    beam(&mut c, (cx - 16, 93), (33, 3));
    round_window(&mut c, (cx, 104), 5.5, &HONEY);
    // The foot of old stones, with the door.
    part(&mut c, |c| {
        footing(c, (cx - 23, cx + 23), (118, foot), 832);
        for (x, y) in (116..140).flat_map(|y| (0..92).map(move |x| (x, y))) {
            if (x - cx).abs() > 21 + (y - 118) / 9 {
                c.px[(y * 92 + x) as usize] = 0;
            }
        }
    });
    entrance(&mut c, cx, foot, (8, 30), &SEA);
    // The room of the bell, open to all sides.
    paint(&mut c, |x, y| ((x - cx).abs() <= 13 && (36..58).contains(&y)).then(|| pick(&[HOLLOW, 0x52304A, 0x7A4650, 0xA8644E, 0xD08A56], 3.4 - (y - 36) as f32 / 6.5 + (bayer(x, y) - 8) as f32 / 16.0)));
    for x in [cx - 7, cx + 6] {
        c.rect(x, 36, 2, 20, TIMBER[0]);
    }
    c.rect(cx - 12, 38, 25, 2, TIMBER[1]);
    part(&mut c, |c| {
        let (sin, cos) = turn.sin_cos();
        // It hangs from the beam, and every pixel is asked what it is there.
        for (x, y) in (38..58).flat_map(|y| (cx - 14..=cx + 14).map(move |x| (x, y))) {
            let (dx, dy) = ((x - cx) as f32, (y - 39) as f32);
            let (across, down) = (dx * cos - dy * sin, (dx * sin + dy * cos).round() as i32 + 39);
            if !(41..54).contains(&down) {
                continue;
            }
            let t = (down - 41) as f32 / 12.0;
            let half = 2.6 + (t * PI * 0.5).sin() * 3.2 + t.powf(5.0) * 2.6;
            if across.round().abs() <= half.round() {
                c.set(x, y, pick(&GOLD, 3.7 - (across / half + 0.35).abs() * 2.0 - (down == 51) as i32 as f32));
            }
        }
        // The clapper swings further than the bell.
        let far = (turn * 1.7).sin_cos();
        c.rect(cx - 1 + (far.0 * 15.0).round() as i32, 39 + (far.1 * 15.0).round() as i32, 3, 2, GOLD[1]);
    });
    for x in [cx - 15, cx + 12] {
        part(&mut c, |c| beam(c, (x, 34), (4, 26)));
    }
    // A gallery around it.
    part(&mut c, |c| board(c, (cx - 20, 61), (41, 5), &TIMBER));
    for x in (cx - 19..=cx + 18).step_by(6) {
        c.rect(x, 54, 2, 7, TIMBER[2]);
        c.rect(x, 54, 1, 7, TIMBER[3]);
    }
    part(&mut c, |c| board(c, (cx - 20, 52), (41, 3), &TIMBER));
    shade_below(&mut c, (cx - 14, cx + 14), 67, 6);
    // The roof, and the light on top of it.
    part(&mut c, |c| tiles(c, (17, 38), &RED, 833, |t| {
        let half = 4.0 + t.powf(1.35) * 20.0;
        (cx as f32 - half, cx as f32 + half)
    }));
    part(&mut c, |c| {
        c.rect(cx - 4, 15, 9, 3, TIMBER[2]);
        c.rect(cx - 4, 15, 9, 1, TIMBER[4]);
    });
    part(&mut c, |c| {
        for (x, y) in (3..16).flat_map(|y| (cx - 7..=cx + 7).map(move |x| (x, y))) {
            let (dx, dy) = ((x - cx) as f32 / 5.9, (y as f32 - 9.5) / 5.9);
            if dx * dx + dy * dy <= 1.0 {
                c.glow(x, y, pick(&PAPERS[0], roundness(dx * 0.8, dy * 0.8) + 1.3));
            }
        }
    });
    for x in [cx - 3, cx + 3] {
        c.rect(x, 5, 1, 9, TIMBER[2]);
    }
    part(&mut c, |c| c.stamp(cx - 5, 1, &["....3....", "..33322..", "333332221"], false, inks(&HONEY, &HONEY)));
    crooked(&mut c, foot, |up| ((up - 20.0).max(0.0) / 120.0 * 2.4).sin() * 2.2, |_| 0.0);
    sprite(c, (cx, foot), 0.0, 27)
}

/// A swinging thing: how far aside it is, for a while of `every` milliseconds.
pub(super) fn swing(clock: u32, every: f32, far: f32) -> f32 {
    (clock as f32 / every * TAU).sin() * far
}

/// A stripe of colour for cloth, by its number.
pub(super) fn cloth(n: i32) -> &'static Tones {
    [&HONEY, &HONEY, &HONEY, &CREAM, &SEA, &CREAM][n.rem_euclid(6) as usize]
}

pub(super) const DARK: u32 = PLUM[0];
