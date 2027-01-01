//! Things for the garden, and some wonders. The pictures are in the files
//! `garden_*`; here is what all of them draw with.

use super::{Glow, Moving};
use super::{garden_houses, garden_plants, garden_seats, garden_things, garden_wonders};
use crate::art_props::{MINT, PLUM, Sprite, Tones, pick, roundness};
use crate::canvas::Canvas;
use pup_shared::map::{Prop, hash};

pub(super) const CREAM: Tones = [0xA97C94, 0xCFA3A8, 0xEBC9BC, 0xFBE6D2, 0xFFF8EA];
pub(super) const GOLD: Tones = [0x9A5344, 0xCB8242, 0xF0B850, 0xFFDC86, 0xFFF6CE];
pub(super) const ROSE: Tones = [0x94396F, 0xC6588E, 0xEC86AC, 0xFBB8CA, 0xFFE6EA];
pub(super) const BERRY: Tones = [0x74274F, 0xA83A5C, 0xD9585F, 0xF48D78, 0xFFC8A6];
pub(super) const SNOW: Tones = [0x7480BC, 0xA2B2DE, 0xCCDCF3, 0xE9F3FC, 0xFFFFFF];

/// The inside of whatever is hollow, as dark as things get here.
pub(super) const HOLLOW: u32 = PLUM[0];

/// The light behind windows and in lanterns.
pub(super) const WARM_LIGHT: [i32; 3] = [256, 176, 84];

pub fn draw(kind: Prop, look: usize) -> Sprite {
    match kind {
        Prop::FlowerBed => garden_plants::flower_bed(look),
        Prop::Pot => garden_plants::pot(look),
        Prop::Pumpkin => garden_plants::pumpkin(look),
        Prop::Arch => garden_plants::arch(look),
        Prop::Letterbox => garden_things::letterbox(look),
        Prop::Crate => garden_things::crate_of(look),
        Prop::Barrel => garden_things::barrel(look),
        Prop::BirdHouse => garden_things::bird_house(look),
        Prop::Pinwheel => garden_things::pinwheel(look),
        Prop::DeckChair => garden_seats::deck_chair(look),
        Prop::Parasol => garden_seats::parasol(look),
        Prop::Swing => garden_seats::swing(look),
        Prop::Hammock => garden_seats::hammock(look),
        Prop::Well => garden_houses::well(),
        Prop::Stall => garden_houses::stall(look),
        Prop::Tent => garden_houses::tent(look),
        Prop::Hut => garden_houses::hut(look),
        Prop::SnowPup => garden_wonders::snow_pup(look),
        Prop::Statue => garden_wonders::statue(look),
        Prop::Telescope => garden_wonders::telescope(),
        _ => garden_wonders::fountain(look),
    }
}

pub fn glow(kind: Prop, look: usize) -> Option<Glow> {
    let light = |x: i32, up: i32, radius: i32, color: [i32; 3]| Some(Glow { at: (x, up), radius, color });
    match (kind, look) {
        (Prop::Pumpkin, 2) => light(0, 10, 58, [256, 160, 70]),
        (Prop::Pot, 4) => light(4, 22, 34, [90, 160, 220]),
        (Prop::FlowerBed, 4) => light(0, 10, 32, [70, 130, 190]),
        (Prop::Well, _) => light(0, 18, 40, [130, 90, 200]),
        (Prop::Stall, 3) => light(0, 38, 74, WARM_LIGHT),
        (Prop::Tent, _) => light(0, 10, 58, WARM_LIGHT),
        (Prop::Hut, _) => light(0, 18, 78, WARM_LIGHT),
        (Prop::Parasol, 1) => light(0, 34, 50, [120, 110, 220]),
        (Prop::Swing, 1) => light(-10, 36, 84, [170, 150, 90]),
        (Prop::Hammock, 2) => light(0, 30, 48, [150, 150, 60]),
        (Prop::Statue, 2) => light(3, 24, 58, [150, 130, 230]),
        (Prop::Telescope, _) => light(19, 43, 26, [120, 120, 170]),
        (Prop::Fountain, _) => light(0, 22, 66, [60, 120, 190]),
        (Prop::Arch, 2) => light(0, 40, 62, [90, 140, 220]),
        _ => None,
    }
}

pub fn draw_moving(frame: &mut Canvas, kind: Prop, look: usize, it: &Moving) {
    let mut pen = Pen { frame, it };
    match kind {
        Prop::Barrel if look == 0 => garden_things::rings(&mut pen),
        Prop::BirdHouse => garden_things::bird(&mut pen, look),
        Prop::Pinwheel => garden_things::wheels(&mut pen, look),
        Prop::Parasol if look == 1 => garden_seats::pulses(&mut pen),
        Prop::Swing => garden_seats::drift(&mut pen, look),
        Prop::Well => garden_houses::wishes(&mut pen),
        Prop::Stall => garden_houses::wares(&mut pen, look),
        Prop::Hut => garden_houses::smoke(&mut pen, look),
        Prop::SnowPup => garden_wonders::glitter(&mut pen, look),
        Prop::Statue => garden_wonders::shine(&mut pen, look),
        Prop::Telescope => garden_wonders::stargazing(&mut pen),
        Prop::Fountain => garden_wonders::play(&mut pen, look),
        _ => {}
    }
}

/// Draws on the frame by the distance from the foot of a thing: to the right
/// and up, or to the left and up if the thing is turned round.
pub(super) struct Pen<'a> {
    frame: &'a mut Canvas,
    pub it: &'a Moving<'a>,
}

impl<'a> Pen<'a> {
    pub fn new(frame: &'a mut Canvas, it: &'a Moving<'a>) -> Self {
        Pen { frame, it }
    }

    fn place(&self, x: i32, up: i32) -> (i32, i32) {
        (self.it.foot.0 + if self.it.flip { -x } else { x }, self.it.foot.1 - up)
    }

    pub fn set(&mut self, x: i32, up: i32, color: u32) {
        let (x, y) = self.place(x, up);
        self.frame.set(x, y, color);
    }

    pub fn glow(&mut self, x: i32, up: i32, color: u32) {
        let (x, y) = self.place(x, up);
        self.frame.glow(x, y, color);
    }

    pub fn blend(&mut self, x: i32, up: i32, color: u32, t: i32) {
        let (x, y) = self.place(x, up);
        self.frame.blend(x, y, color, t);
    }

    /// Draws rows of letters from their top left corner.
    pub fn stamp(&mut self, x: i32, up: i32, rows: &[&str], ink: impl Fn(char, i32, i32) -> Option<u32>) {
        for (dy, row) in rows.iter().enumerate() {
            for (dx, letter) in row.chars().enumerate().filter(|(_, l)| *l != '.') {
                if let Some(color) = ink(letter, dx as i32, dy as i32) {
                    self.set(x + dx as i32, up - dy as i32, color);
                }
            }
        }
    }

    /// Milliseconds since the last start of something that begins anew after
    /// `every` of them.
    pub fn since(&self, every: u32) -> i32 {
        (self.it.clock % every) as i32
    }
}

/// Colours every pixel for which `color` has something.
pub(super) fn paint(c: &mut Canvas, color: impl Fn(i32, i32) -> Option<u32>) {
    for y in 0..c.h {
        for x in 0..c.w {
            if let Some(color) = color(x, y) {
                c.set(x, y, color);
            }
        }
    }
}

/// Draws something on a sheet of its own and lays it over the rest with a dark
/// rim, so that it stands out from what is behind it.
pub(super) fn part(c: &mut Canvas, draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(c.w, c.h);
    draw(&mut own);
    own.outline();
    c.draw(&own, 0, 0, false);
}

/// A round body; `lift` makes all of it lighter or darker.
pub(super) fn ball(c: &mut Canvas, (cx, cy): (f32, f32), (rx, ry): (f32, f32), tones: &Tones, lift: f32) {
    for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
        for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
            let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
            if dx * dx + dy * dy <= 1.0 {
                c.set(x, y, pick(tones, roundness(dx, dy) + lift));
            }
        }
    }
}

/// How light an upright round body is `across` its middle, from -1.0 to 1.0.
pub(super) fn upright(across: f32) -> f32 {
    4.2 - (across + 0.45).abs() * 2.2
}

/// A body turned on a potter's wheel, from row `top` to row `bottom`. `half` is
/// its half width at 0.0 (the top) to 1.0, `lift` as above.
pub(super) fn turned(
    c: &mut Canvas,
    cx: f32,
    (top, bottom): (i32, i32),
    tones: &Tones,
    lift: f32,
    half: impl Fn(f32) -> f32,
) {
    for y in top..=bottom {
        let half = half((y - top) as f32 / (bottom - top).max(1) as f32);
        for x in (cx - half).round() as i32..=(cx + half).round() as i32 {
            c.set(x, y, pick(tones, upright((x as f32 - cx) / half.max(1.0)) + lift));
        }
    }
}

/// A board with some grain, light at the top and dark at the bottom.
pub(super) fn board(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32), tones: &Tones) {
    for py in y..y + h {
        for px in x..x + w {
            let grain = hash(px / 5, py, 600) % 5 == 0 && py > y;
            let level = if py == y {
                3.6
            } else if py == y + h - 1 {
                1.2
            } else {
                2.4
            };
            c.set(px, py, pick(tones, level - grain as i32 as f32 * 0.6 - (px == x + w - 1) as i32 as f32));
        }
    }
}

/// Fills a shape with straight edges.
pub(super) fn poly(c: &mut Canvas, corners: &[(f32, f32)], color: impl Fn(i32, i32) -> u32) {
    paint(c, |x, y| {
        let (px, py) = (x as f32, y as f32 + 0.01);
        let mut inside = false;
        for (n, &(ax, ay)) in corners.iter().enumerate() {
            let (bx, by) = corners[(n + 1) % corners.len()];
            if (ay > py) != (by > py) && px < (bx - ax) * (py - ay) / (by - ay) + ax {
                inside = !inside;
            }
        }
        inside.then(|| color(x, y))
    });
}

/// Colours for `Canvas::stamp`: digits are the first tones, `a` to `e` the
/// second ones.
pub(super) fn inks(first: &Tones, second: &Tones) -> impl Fn(char, i32, i32) -> Option<u32> {
    let (first, second) = (*first, *second);
    move |letter, _, _| {
        Some(match letter {
            '0'..='4' => first[letter as usize - '0' as usize],
            'a'..='e' => second[letter as usize - 'a' as usize],
            'k' => PLUM[0],
            'K' => PLUM[1],
            'g' => MINT[1],
            'G' => MINT[2],
            'H' => MINT[3],
            'y' => 0xFFC24A,
            'p' => 0xF08E86,
            _ => 0xFFFFFF,
        })
    }
}

/// Takes away everything below a row, for things that stand flat.
pub(super) fn level_off(c: &mut Canvas, row: i32) {
    let from = ((row + 1) * c.w) as usize;
    c.px[from..].fill(0);
}

/// A daisy with a yellow eye.
pub(super) const DAISY: &[&str] = &[".eee.", "eeyed", "eyyyd", "eeydd", ".ddc."];

/// Something small that shines by itself.
pub(super) fn sparks(c: &mut Canvas, color: u32, places: &[(i32, i32)]) {
    for &(x, y) in places {
        c.glow(x, y, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art_decor;
    use crate::canvas::OPAQUE;
    use pup_shared::isle::{ITEMS, Make};

    const KINDS: [Prop; 21] = [
        Prop::FlowerBed,
        Prop::Pot,
        Prop::Pumpkin,
        Prop::Letterbox,
        Prop::Crate,
        Prop::Barrel,
        Prop::BirdHouse,
        Prop::Pinwheel,
        Prop::DeckChair,
        Prop::Parasol,
        Prop::Swing,
        Prop::Hammock,
        Prop::Arch,
        Prop::Tent,
        Prop::Well,
        Prop::Stall,
        Prop::Fountain,
        Prop::Hut,
        Prop::SnowPup,
        Prop::Statue,
        Prop::Telescope,
    ];

    fn every_look() -> impl Iterator<Item = (Prop, usize)> {
        KINDS.into_iter().flat_map(|kind| (0..art_decor::looks(kind)).map(move |look| (kind, look)))
    }

    #[test]
    fn everything_is_for_sale() {
        for kind in KINDS {
            assert!(ITEMS.iter().any(|i| i.make == Make::Thing(kind)), "{kind:?}");
        }
    }

    #[test]
    fn pictures_fit_their_canvas() {
        for (kind, look) in every_look() {
            let it = draw(kind, look);
            let (w, h) = (it.art.w, it.art.h);
            let filled = it.art.px.iter().filter(|&&p| p != 0).count() as i32;
            assert!(filled > 120, "{kind:?} {look} is almost empty");
            assert!((0..w).contains(&it.foot.0) && (0..h).contains(&it.foot.1), "{kind:?} {look}: foot outside");
            // Only the dark rim may touch the edge, or else something is cut off.
            let bright = |x: i32, y: i32| {
                let p = it.art.get(x, y);
                p != 0 && [p >> 16 & 255, p >> 8 & 255, p & 255].into_iter().max() > Some(150)
            };
            let edge = (0..w).map(|x| (x, 0)).chain((0..h).flat_map(|y| [(0, y), (w - 1, y)]));
            let cut: Vec<_> = edge.filter(|&(x, y)| bright(x, y)).collect();
            assert!(cut.is_empty(), "{kind:?} {look} is cut off at {cut:?}");
            // It stands on its foot, not above it.
            let lowest = (0..h).rev().find(|&y| (0..w).any(|x| it.art.solid(x, y))).unwrap();
            assert!(
                (0..=3).contains(&(lowest - it.foot.1)),
                "{kind:?} {look}: foot at {}, ends at {lowest}",
                it.foot.1
            );
        }
    }

    #[test]
    fn looks_of_a_kind_differ() {
        for (kind, look) in every_look().filter(|(_, look)| *look > 0) {
            for other in 0..look {
                assert!(draw(kind, look).art.px != draw(kind, other).art.px, "{kind:?} {look} is like {other}");
            }
        }
    }

    #[test]
    fn pups_can_walk_through_arches() {
        for look in 0..art_decor::looks(Prop::Arch) {
            let it = draw(Prop::Arch, look);
            for (dx, up) in (-13..=13).flat_map(|dx| (0..34).map(move |up| (dx, up))) {
                assert!(!it.art.solid(it.foot.0 + dx, it.foot.1 - up), "look {look} at {dx}, {up}");
            }
        }
    }

    #[test]
    fn what_moves_stays_on_the_frame_and_is_mirrored() {
        for (kind, look) in every_look() {
            let paint = |foot: (i32, i32), flip: bool, clock: u32| {
                let mut frame = Canvas::new(121, 121);
                frame.px.fill(OPAQUE | 0x446688);
                draw_moving(&mut frame, kind, look, &Moving { foot, flip, clock, fish: None });
                frame
            };
            for clock in (0..9000).step_by(370).chain([u32::MAX - 5, u32::MAX]) {
                for foot in [(-40, -40), (0, 0), (121, 0), (0, 121), (120, 170), (60, 60)] {
                    paint(foot, clock % 2 == 0, clock);
                }
                let (plain, turned) = (paint((60, 100), false, clock), paint((60, 100), true, clock));
                for (x, y) in (0..121).flat_map(|y| (0..121).map(move |x| (x, y))) {
                    assert_eq!(plain.get(x, y), turned.get(120 - x, y), "{kind:?} {look} at {clock}");
                }
            }
        }
    }
}
