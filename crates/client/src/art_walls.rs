//! Fences, hedges and the walls of houses. They stand in the middle of a tile
//! and reach out to the walls next to it.
//!
//! Every piece is drawn a little wider than its tile, as if the wall went on,
//! gets its outline, and is then cut off at the edge of the tile. So two pieces
//! meet without a seam. That only works because every pattern begins anew after
//! `TILE` pixels.

mod garden;
mod house;

use crate::art_props::Sprite;
use crate::canvas::{Canvas, OPAQUE, mix, shade};
use pup_shared::isle::{Part, Style, WALLS};
use pup_shared::map::TILE;
use std::ops::Range;

/// Where the foot of a wall stands on its tile, from the tile's corner.
pub const FOOT: (i32, i32) = (8, 13);

/// From dark to light.
type Tones = [u32; 5];

const PLUM: Tones = [0x3B2147, 0x573460, 0x7A4D7C, 0xA3719B, 0xCF9DBB];

/// A wall by its row in `pup_shared::isle::WALLS`, and whether it goes on to
/// the left, right, up and down.
pub fn draw(wall: u8, arms: [bool; 4]) -> Sprite {
    let wall = WALLS[wall as usize % WALLS.len()];
    let arms = Arms::new(arms, wall.part);
    match wall.style {
        Style::Fence => garden::fence(arms),
        Style::Rope => garden::rope(arms),
        Style::Hedge => garden::hedge(arms),
        Style::Stone => garden::stone(arms),
        Style::Timber => house::draw(arms, &house::Timber),
        Style::Plaster => house::draw(arms, &house::Plaster),
        Style::Crystal => house::draw(arms, &house::Crystal),
    }
}

/// Where a wall goes on, and what it is there.
#[derive(Clone, Copy)]
struct Arms {
    left: bool,
    right: bool,
    up: bool,
    down: bool,
    part: Part,
}

impl Arms {
    fn new([left, right, up, down]: [bool; 4], part: Part) -> Self {
        Arms { left, right, up, down, part }
    }

    /// Whether it is seen from its front. Otherwise it only runs to the back.
    fn is_across(&self) -> bool {
        self.left || self.right || !(self.up || self.down)
    }

    fn is_gate(&self) -> bool {
        self.part == Part::Gate
    }

    /// A straight run without an end, a corner or a branch.
    fn is_straight(&self) -> bool {
        (self.left && self.right && !self.up && !self.down) || (self.up && self.down && !self.left && !self.right)
    }
}

/// How far beyond its tile a piece is drawn before it is cut off.
const OVER: i32 = 6;
/// Room for what stands above the corner of the tile.
const HEAD: i32 = 48;

/// A picture that is drawn in the pixels of its tile.
struct Piece {
    art: Canvas,
    arms: Arms,
}

impl Piece {
    fn new(arms: Arms) -> Self {
        Piece { art: Canvas::new(TILE + OVER * 2, HEAD + TILE + OVER * 2), arms }
    }

    fn set(&mut self, x: i32, y: i32, color: u32) {
        self.art.set(x + OVER, y + HEAD, color);
    }

    fn glow(&mut self, x: i32, y: i32, color: u32) {
        self.art.glow(x + OVER, y + HEAD, color);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.art.rect(x + OVER, y + HEAD, w, h, color);
    }

    fn solid(&self, x: i32, y: i32) -> bool {
        self.art.solid(x + OVER, y + HEAD)
    }

    fn clear(&mut self, x: i32, y: i32) {
        let (x, y) = (x + OVER, y + HEAD);
        if (0..self.art.w).contains(&x) && (0..self.art.h).contains(&y) {
            self.art.px[(y * self.art.w + x) as usize] = 0;
        }
    }

    /// The pixels of the whole picture, in those of the tile.
    fn all(&self) -> impl Iterator<Item = (i32, i32)> + use<> {
        let (w, h) = (self.art.w, self.art.h);
        (0..w * h).map(move |i| (i % w - OVER, i / w - HEAD))
    }

    /// Like `Canvas::outline`, but light walls get a plum line, not a grey one.
    fn outline(&mut self) {
        let before = self.art.clone();
        self.art.outline();
        for (now, _) in self.art.px.iter_mut().zip(&before.px).filter(|(now, old)| **now != **old) {
            *now = OPAQUE | mix(*now & 0xFF_FFFF, PLUM[0], 150);
        }
    }

    /// Draws the outline and cuts off what belongs to the next tiles. The arm
    /// to the back has these columns, and `back` is its first row.
    fn finish(mut self, back: i32, columns: Range<i32>, in_grass: bool) -> Sprite {
        self.outline();
        for (x, y) in self.all() {
            let beside = (self.arms.left && x < 0) || (self.arms.right && x >= TILE);
            let behind = self.arms.up && y < back && columns.contains(&x);
            if beside || behind {
                self.clear(x, y);
            }
        }
        self.trimmed(in_grass)
    }

    fn trimmed(self, in_grass: bool) -> Sprite {
        let solid = || self.all().filter(|&(x, y)| self.solid(x, y));
        let left = solid().map(|p| p.0).min().unwrap_or(0);
        let right = solid().map(|p| p.0).max().unwrap_or(0);
        let top = solid().map(|p| p.1).min().unwrap_or(0);
        let bottom = solid().map(|p| p.1).max().unwrap_or(0);
        let mut art = Canvas::new(right - left + 1, bottom - top + 1);
        art.draw(&self.art, -(left + OVER), -(top + HEAD), false);
        let foot = (FOOT.0 - left, FOOT.1 - top);
        // Grass grows over what stands on the ground here, not over the arm to the front.
        let lowest = |x: i32| (0..art.h).rev().find(|&y| art.solid(x, y));
        let roots = (0..art.w).filter_map(|x| Some((x, lowest(x)?)));
        let roots = roots.filter(|&(_, y)| in_grass && (y - foot.1).abs() <= 6).collect();
        Sprite { art, foot, sway: 0.0, shadow: 0, hover: (0, 0.0), roots }
    }
}

/// Darker or lighter by a little, from a number that says where it is.
fn varied(color: u32, r: u32) -> u32 {
    shade(color, [94, 100, 100, 106][r as usize % 4])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every way in which a wall can go on.
    fn all_arms() -> [[bool; 4]; 16] {
        std::array::from_fn(|n| std::array::from_fn(|arm| n >> arm & 1 == 1))
    }

    /// A pixel of the picture, in those of the tile.
    fn pixel(s: &Sprite, x: i32, y: i32) -> u32 {
        s.art.get(x - FOOT.0 + s.foot.0, y - FOOT.1 + s.foot.1)
    }

    fn is_house(style: Style) -> bool {
        matches!(style, Style::Timber | Style::Plaster | Style::Crystal)
    }

    #[test]
    fn every_wall_has_its_height() {
        for (n, wall) in WALLS.iter().enumerate() {
            for arms in all_arms() {
                let s = draw(n as u8, arms);
                let high = s.foot.1;
                let expected = match (is_house(wall.style), wall.part) {
                    (true, _) => 30..=48,
                    // A gate may have an arch, or a light.
                    (_, Part::Gate) => 12..=30,
                    // Pups and things behind them stay in sight.
                    _ => 12..=24,
                };
                assert!(expected.contains(&high), "{wall:?} {arms:?} is {high} high");
                // Low walls meet the next one a little beyond the tile.
                let below = if arms[3] { 8 } else { 4 };
                assert!(s.art.h - 1 - high <= below && s.art.w <= TILE + 8, "{wall:?} {arms:?} is too large");
                assert_eq!(s.roots.is_empty(), is_house(wall.style), "{wall:?} {arms:?}");
            }
        }
    }

    /// Two pieces have to fill nearly the same rows where their tiles meet.
    #[test]
    fn walls_meet_at_the_edge() {
        let rows = |s: &Sprite, x: i32| (-40..FOOT.1).filter(|&y| pixel(s, x, y) >= OPAQUE).collect::<Vec<_>>();
        for (n, wall) in WALLS.iter().enumerate().filter(|w| w.1.part == Part::Solid) {
            for arms in all_arms().iter().filter(|a| a[1]) {
                for next in all_arms().iter().filter(|a| a[0]) {
                    let here = rows(&draw(n as u8, *arms), TILE - 1);
                    let there = rows(&draw(n as u8, *next), 0);
                    let shared = here.iter().filter(|y| there.contains(y)).count();
                    let all = here.len().max(there.len());
                    assert!(all > 0 && shared * 10 >= all * 6, "{wall:?} {arms:?} {next:?} {here:?} {there:?}");
                }
            }
        }
    }
}
