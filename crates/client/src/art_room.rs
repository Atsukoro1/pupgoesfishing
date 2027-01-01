//! The insides of the shops, painted. Each has its own file.

pub mod garden;
pub mod rods;
pub mod tailor;
pub mod tea;
pub mod toys;
mod kit;

use crate::canvas::Canvas;

/// What belongs to a room, in the order of the looks of `Prop::Shop`.
pub struct Painted {
    /// Everything that is behind the pups.
    pub back: Canvas,
    /// Things that pups can stand behind: picture, x of its left edge, y of its foot.
    pub front: Vec<(Canvas, i32, i32)>,
    /// Lamps and windows: x, y, radius, colour.
    pub lights: Vec<(i32, i32, i32, u32)>,
}

pub fn paint(shop: u8) -> Painted {
    let (back, front, lights) = match shop {
        0 => (tailor::back(), tailor::front(), tailor::lights()),
        1 => (rods::back(), rods::front(), rods::lights()),
        2 => (toys::back(), toys::front(), toys::lights()),
        3 => (garden::back(), garden::front(), garden::lights()),
        _ => (tea::back(), tea::front(), tea::lights()),
    };
    Painted { back, front, lights }
}

/// What moves in a room at a moment, drawn like the things in `front`. With a
/// foot of 0 it is behind everybody and starts at the top of the room.
pub fn living(shop: u8, ms: u32) -> Vec<(Canvas, i32, i32)> {
    match shop {
        0 => tailor::living(ms),
        1 => rods::living(ms),
        2 => toys::living(ms),
        3 => garden::living(ms),
        _ => tea::living(ms),
    }
}
