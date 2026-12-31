//! Furniture and lights: which picture belongs to what, what shines, and the
//! brushes that all of them are painted with.

use super::home_fish::{draw_fish_on_board, draw_tank_life, tank, trophy};
use super::home_lights::{
    candles, draw_candle_flames, draw_garland_lights, draw_hearth, draw_lamp_life, draw_stove_life, fireplace, garland,
    lamp, stove,
};
use super::home_rooms::{clock, draw_clockwork, draw_music, draw_shelf_lights, draw_steam, piano, shelf, table};
use super::home_rugs::rug;
use super::home_seats::{armchair, bath, bed, draw_bubbles, stool};
use super::{Glow, Moving};
use crate::art_props::{Sprite, Tones, pick, roundness};
use crate::canvas::{Canvas, LIT};
use pup_shared::map::{Prop, hash};

pub fn draw(kind: Prop, look: usize) -> Sprite {
    match kind {
        Prop::Stool => stool(look),
        Prop::Table => table(look),
        Prop::Rug => rug(look),
        Prop::Armchair => armchair(look),
        Prop::Bed => bed(look),
        Prop::Shelf => shelf(look),
        Prop::Stove => stove(look),
        Prop::Bath => bath(look),
        Prop::Clock => clock(look),
        Prop::Piano => piano(look),
        Prop::Tank => tank(look),
        Prop::Trophy => trophy(look),
        Prop::Lamp => lamp(look),
        Prop::Candles => candles(look),
        Prop::Garland => garland(look),
        _ => fireplace(look),
    }
}

pub fn glow(kind: Prop, look: usize) -> Option<Glow> {
    const WARM: [i32; 3] = [256, 170, 84];
    const CANDLE: [i32; 3] = [230, 150, 76];
    let (at, radius, color) = match (kind, look) {
        (Prop::Lamp, 0) => ((5, 38), 84, [250, 206, 130]),
        (Prop::Lamp, 1) => ((8, 34), 74, [226, 140, 220]),
        (Prop::Lamp, 2) => ((0, 26), 70, [90, 190, 256]),
        (Prop::Lamp, _) => ((0, 44), 84, [256, 190, 96]),
        (Prop::Candles, 2) => ((0, 26), 58, CANDLE),
        (Prop::Candles, _) => ((0, 14), 48, CANDLE),
        (Prop::Garland, 0) => ((0, 32), 62, WARM),
        (Prop::Garland, 1) => ((0, 32), 62, [240, 190, 130]),
        (Prop::Garland, _) => ((0, 32), 62, [190, 150, 220]),
        (Prop::Fireplace, _) => ((0, 12), 92, [256, 150, 70]),
        (Prop::Stove, _) => ((0, 12), 60, [256, 146, 66]),
        (Prop::Tank, 1) => ((0, 24), 66, [80, 170, 200]),
        (Prop::Tank, 2) => ((0, 34), 58, [90, 150, 220]),
        (Prop::Tank, _) => ((0, 28), 46, [80, 170, 190]),
        (Prop::Piano, _) => ((-14, 34), 46, CANDLE),
        (Prop::Shelf, 1) => ((0, 26), 40, [200, 180, 90]),
        (Prop::Table, 2) => ((-14, 33), 44, [230, 170, 90]),
        (Prop::Bath, 1) => ((-20, 20), 32, [130, 120, 170]),
        (Prop::Bed, 1) => ((0, 18), 56, [210, 170, 90]),
        (Prop::Bed, 3) => ((-30, 30), 44, [240, 180, 90]),
        _ => return None,
    };
    Some(Glow { at, radius, color })
}

pub fn draw_moving(frame: &mut Canvas, kind: Prop, look: usize, it: &Moving) {
    let pen = &mut Pen { canvas: frame, foot: it.foot, turn: if it.flip { -1 } else { 1 } };
    match kind {
        Prop::Table => draw_steam(pen, look, it.clock),
        Prop::Shelf => draw_shelf_lights(pen, look, it.clock),
        Prop::Stove => draw_stove_life(pen, look, it.clock),
        Prop::Bath => draw_bubbles(pen, look, it.clock),
        Prop::Clock => draw_clockwork(pen, look, it.clock),
        Prop::Piano => draw_music(pen, look, it.clock),
        Prop::Tank => draw_tank_life(pen, look, it.clock, it.fish),
        Prop::Trophy => draw_fish_on_board(pen, look, it.clock, it.fish),
        Prop::Lamp => draw_lamp_life(pen, look, it.clock),
        Prop::Candles => draw_candle_flames(pen, look, it.clock),
        Prop::Garland => draw_garland_lights(pen, look, it.clock),
        Prop::Fireplace => draw_hearth(pen, look, it.clock),
        _ => {}
    }
}

// Colours of furniture, from dark to light.
pub(super) const HONEY: Tones = [0x74404E, 0xA86452, 0xD6905F, 0xF2BD82, 0xFFE3B2];
pub(super) const ROSEWOOD: Tones = [0x47213F, 0x6E3350, 0x98495F, 0xC26F70, 0xE9A893];
pub(super) const CREAM: Tones = [0xA97C94, 0xCFA3A8, 0xEBC9BC, 0xFBE6D2, 0xFFF8EA];
pub(super) const GOLD: Tones = [0x9C4F3E, 0xCF7F3C, 0xF2B04C, 0xFFDB84, 0xFFF8D6];
pub(super) const FOAM: Tones = [0x93A9DA, 0xBCD0EE, 0xE0EAFA, 0xF8FBFF, 0xFFFFFF];

/// A colour for `paint` that shines by itself.
pub(super) const fn lit(color: u32) -> u32 {
    LIT | color
}

/// Paints rows of letters: the digits 0 to 4 are tones, other letters are
/// looked up, and dots stay empty.
pub(super) fn paint(c: &mut Canvas, (x, y): (i32, i32), tones: &Tones, others: &[(char, u32)], rows: &[&str]) {
    for (dy, row) in rows.iter().enumerate() {
        for (dx, letter) in row.chars().enumerate() {
            let color = match letter.to_digit(10) {
                Some(n) => tones[n as usize],
                None => match others.iter().find(|o| o.0 == letter) {
                    Some(o) => o.1,
                    None => continue,
                },
            };
            let (px, py) = (x + dx as i32, y + dy as i32);
            if color >> 24 == LIT >> 24 { c.glow(px, py, color) } else { c.set(px, py, color) }
        }
    }
}

/// The same with an outline of its own, for small things in front of others.
pub(super) fn paint_apart(c: &mut Canvas, (x, y): (i32, i32), tones: &Tones, others: &[(char, u32)], rows: &[&str]) {
    let wide = rows.iter().map(|row| row.len()).max().unwrap_or(0) as i32;
    let mut small = Canvas::new(wide + 2, rows.len() as i32 + 2);
    paint(&mut small, (1, 1), tones, others, rows);
    small.outline();
    c.draw(&small, x - 1, y - 1, false);
}

/// A soft round body.
pub(super) fn puff(c: &mut Canvas, (x, y): (f32, f32), (rx, ry): (f32, f32), tones: &Tones, lift: f32) {
    for py in (y - ry).floor() as i32..=(y + ry).ceil() as i32 {
        for px in (x - rx).floor() as i32..=(x + rx).ceil() as i32 {
            let (dx, dy) = ((px as f32 - x) / rx, (py as f32 - y) / ry);
            if dx * dx + dy * dy <= 1.0 {
                c.set(px, py, pick(tones, roundness(dx, dy) + lift));
            }
        }
    }
}

/// A flat piece with light on its upper and left edge.
pub(super) fn slab(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones, level: usize) {
    c.rect(x, y, w, h, tones[level]);
    c.rect(x, y + h - 1, w, 1, tones[level.saturating_sub(1)]);
    c.rect(x + w - 1, y, 1, h, tones[level.saturating_sub(1)]);
    c.rect(x, y, w, 1, tones[(level + 1).min(4)]);
    c.rect(x, y, 1, h, tones[(level + 1).min(4)]);
}

/// Upright boards with seams and a little grain.
pub(super) fn planks(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones, level: usize, wide: i32) {
    for px in 0..w {
        for py in 0..h {
            let board = px / wide;
            let grain = hash(px, (py + board * 5) / 6, 610) % 9 == 0;
            let seam = px % wide == wide - 1;
            let step = if seam || grain { -1 } else { (px % wide == 0) as i32 };
            c.set(x + px, y + py, tones[(level as i32 + step).clamp(0, 4) as usize]);
        }
    }
}

/// A round top seen from above and in front, with an edge `thick` rows high.
pub(super) fn round_top(c: &mut Canvas, (x, y): (f32, f32), (rx, ry): (f32, f32), thick: i32, tones: &Tones) {
    for n in (1..=thick).rev() {
        c.ellipse(x, y + n as f32, rx, ry, tones[1 + (n == 1) as usize]);
    }
    for py in (y - ry) as i32..=(y + ry) as i32 + 1 {
        for px in (x - rx) as i32..=(x + rx) as i32 + 1 {
            let (dx, dy) = ((px as f32 - x) / rx, (py as f32 - y) / ry);
            let d = dx * dx + dy * dy;
            if d <= 1.0 {
                let rim = d > 0.82 && dx * 0.6 + dy < -0.2;
                let grain = (py * 5 + px / 6 * 3) % 7 == 0;
                c.set(
                    px,
                    py,
                    tones[if rim {
                        4
                    } else if grain {
                        2
                    } else {
                        3
                    }],
                );
            }
        }
    }
}

/// Draws at places given from the foot of a thing, also on one that is turned
/// round.
pub(super) struct Pen<'a> {
    pub canvas: &'a mut Canvas,
    pub foot: (i32, i32),
    /// 1, or -1 for things that are turned round.
    pub turn: i32,
}

impl Pen<'_> {
    pub fn still(canvas: &mut Canvas, foot: (i32, i32)) -> Pen<'_> {
        Pen { canvas, foot, turn: 1 }
    }

    fn at(&self, right: i32, up: i32) -> (i32, i32) {
        (self.foot.0 + right * self.turn, self.foot.1 - up)
    }

    pub fn set(&mut self, right: i32, up: i32, color: u32) {
        let (x, y) = self.at(right, up);
        self.canvas.set(x, y, color);
    }

    pub fn glow(&mut self, right: i32, up: i32, color: u32) {
        let (x, y) = self.at(right, up);
        self.canvas.glow(x, y, color);
    }

    /// Only over what is there already, so that nothing smears into the sky.
    pub fn blend(&mut self, right: i32, up: i32, color: u32, t: i32) {
        let (x, y) = self.at(right, up);
        if self.canvas.solid(x, y) {
            self.canvas.blend(x, y, color, t);
        }
    }

    /// A pixel of a picture that may be half transparent.
    pub fn copy(&mut self, right: i32, up: i32, pixel: u32) {
        match pixel >> 24 {
            0 => {}
            alpha if pixel < LIT => self.blend(right, up, pixel & 0xFF_FFFF, alpha as i32),
            _ => self.glow(right, up, pixel),
        }
    }
}

const FIRE: [u32; 4] = [0xFFF6C8, 0xFFD257, 0xF79436, 0xE65C7E];

/// Flames over a bed of logs. Without a clock they are at their smallest, for
/// the still picture.
pub(super) fn flames(pen: &mut Pen, (right, up): (i32, i32), half: i32, tall: i32, clock: Option<u32>, seed: u32) {
    for dx in -half..=half {
        let flicker = clock.map_or(0, |now| hash(dx.div_euclid(2), now as i32 / 90, seed) % 6) as f32;
        let across = dx as f32 / (half as f32 + 0.6);
        let rows = (tall as f32 * (1.0 - across * across) + flicker) as i32;
        for dy in 0..rows {
            let heat = dy as f32 / rows as f32 + across.abs() * 0.4;
            let color = FIRE[((heat * 3.7) as usize).min(3)];
            pen.glow(right + dx, up + dy, color);
        }
    }
}

/// The flame of a candle, with its wick at `right`, `up`. Its tip moves, so
/// the still picture goes without.
pub(super) fn candle_flame(pen: &mut Pen, (right, up): (i32, i32), clock: Option<u32>, seed: i32) {
    pen.glow(right, up, 0xFFF9DC);
    pen.glow(right, up + 1, 0xFFF9DC);
    pen.glow(right - 1, up + 1, 0xFFC25A);
    pen.glow(right + 1, up + 1, 0xFFC25A);
    pen.glow(right, up + 2, 0xFFD257);
    let Some(now) = clock else { return };
    let r = hash(now as i32 / 130, seed, 620);
    let lean = [0, 0, 1, 0, 0, -1][r as usize % 6];
    pen.glow(right + lean, up + 3, 0xF79436);
    if r / 8 % 3 == 0 {
        pen.glow(right + lean, up + 4, 0xF79436);
    }
}

/// Wisps that curl up and fade.
pub(super) fn steam(pen: &mut Pen, (right, up): (i32, i32), clock: u32, seed: i32) {
    const LIFE: i32 = 2600;
    for n in 0..4 {
        let age = (clock as i32 + n * LIFE / 4 + seed * 700) % LIFE;
        let t = age as f32 / LIFE as f32;
        let curl = (t * 7.0 + n as f32 * 1.7 + seed as f32).sin() * (1.0 + t * 2.0);
        let (x, y) = (right + curl.round() as i32, up + (t * 15.0) as i32);
        let strength = ((1.0 - t) * (t * 6.0).min(1.0) * 190.0) as i32;
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            pen.blend(x + dx, y + dy, 0xFFF6F2, strength);
        }
        pen.blend(x + 2, y, 0xFFF6F2, strength / 2);
        pen.blend(x - 1, y + 1, 0xFFF6F2, strength / 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art_decor::looks;
    use crate::canvas::OPAQUE;
    use pup_shared::map::Prop;

    const KINDS: [Prop; 16] = [
        Prop::Stool,
        Prop::Table,
        Prop::Rug,
        Prop::Armchair,
        Prop::Bed,
        Prop::Shelf,
        Prop::Stove,
        Prop::Bath,
        Prop::Clock,
        Prop::Piano,
        Prop::Tank,
        Prop::Trophy,
        Prop::Lamp,
        Prop::Candles,
        Prop::Garland,
        Prop::Fireplace,
    ];

    fn each(mut check: impl FnMut(Prop, usize, Sprite)) {
        for kind in KINDS {
            for look in 0..looks(kind) {
                check(kind, look, draw(kind, look));
            }
        }
    }

    /// A fish that fills the largest picture there is.
    fn whale() -> Canvas {
        let mut fish = Canvas::new(48, 24);
        fish.rect(0, 0, 48, 24, 0x5AA8E4);
        fish
    }

    #[test]
    fn every_picture_is_whole() {
        let mut faults = Vec::new();
        each(|kind, look, it| {
            let art = &it.art;
            let painted = art.px.iter().filter(|p| **p >= LIT).count();
            assert!(painted > 150, "{kind:?} {look} is nearly empty: {painted}");
            let (x, y) = it.foot;
            assert!((0..art.w).contains(&x) && (0..art.h).contains(&y), "{kind:?} {look} has its foot outside");
            // The outline needs a pixel on every side, so whatever is at the
            // edge and has no outline was cut off.
            let cut = |x: i32, y: i32| art.solid(x, y) && brightness(art.get(x, y)) > 330;
            let edges = (0..art.w).flat_map(|x| [(x, 0), (x, art.h - 1)]);
            let sides = (0..art.h).flat_map(|y| [(0, y), (art.w - 1, y)]);
            let lost: Vec<_> = edges.chain(sides).filter(|&(x, y)| cut(x, y)).collect();
            if !lost.is_empty() {
                faults.push(format!("{kind:?} {look} is cut off at {lost:?}"));
            }
            let lowest = (0..art.w * art.h).rev().find(|n| art.solid(n % art.w, n / art.w)).unwrap() / art.w;
            if !(y - 1..=y + 5).contains(&lowest) {
                faults.push(format!("{kind:?} {look} stands at {y}, but ends at {lowest}"));
            }
        });
        assert!(faults.is_empty(), "{faults:#?}");
    }

    fn brightness(p: u32) -> u32 {
        (p >> 16 & 255) + (p >> 8 & 255) + (p & 255)
    }

    #[test]
    fn looks_of_one_kind_have_different_shapes() {
        for kind in KINDS {
            let shapes: Vec<Vec<bool>> =
                (0..looks(kind)).map(|look| draw(kind, look).art.px.iter().map(|p| *p >= LIT).collect()).collect();
            for (n, shape) in shapes.iter().enumerate() {
                assert!(!shapes[..n].contains(shape), "{kind:?} {n} has the shape of another");
            }
        }
    }

    #[test]
    fn what_moves_never_leaves_the_frame() {
        let fish = whale();
        each(|kind, look, _| {
            for flip in [false, true] {
                for (n, foot) in
                    [(-90, -9), (0, 0), (3, 200), (159, 40), (80, 89), (400, 300), (80, 150)].into_iter().enumerate()
                {
                    for clock in [0, 1, 999, 14_300, 86_400_000, 0x3FFF_FFFF] {
                        let mut frame = Canvas::new(160, 90);
                        let fish = (n % 2 == 0).then_some(&fish);
                        draw_moving(&mut frame, kind, look, &Moving { foot, flip, clock, fish });
                    }
                }
            }
        });
    }

    #[test]
    fn a_fish_stays_in_its_tank() {
        let fish = whale();
        for look in 0..looks(Prop::Tank) {
            let it = draw(Prop::Tank, look);
            for clock in (0..40_000).step_by(130) {
                let mut frame = Canvas::new(it.art.w + 40, it.art.h + 40);
                let foot = (it.foot.0 + 20, it.foot.1 + 20);
                draw_moving(&mut frame, Prop::Tank, look, &Moving { foot, flip: false, clock, fish: Some(&fish) });
                for y in 0..frame.h {
                    for x in 0..frame.w {
                        let wet = it.art.solid(x - 20, y - 20);
                        assert!(wet || !frame.solid(x, y), "tank {look} leaks at {}, {} after {clock}", x - 20, y - 20);
                    }
                }
            }
        }
    }

    #[test]
    fn things_that_are_turned_round_move_turned_round() {
        let fish = whale();
        // Hands of clocks go the same way on both, so they are left out.
        for kind in KINDS.into_iter().filter(|kind| *kind != Prop::Clock) {
            for look in 0..looks(kind) {
                let frame = |flip: bool| {
                    let mut frame = Canvas::new(201, 160);
                    frame.px.fill(OPAQUE | 0x445566);
                    draw_moving(
                        &mut frame,
                        kind,
                        look,
                        &Moving { foot: (100, 120), flip, clock: 14_300, fish: Some(&fish) },
                    );
                    frame
                };
                let (straight, turned) = (frame(false), frame(true));
                for y in 0..160 {
                    for x in 0..201 {
                        assert_eq!(straight.get(x, y), turned.get(200 - x, y), "{kind:?} {look} at {x}, {y}");
                    }
                }
            }
        }
    }
}
