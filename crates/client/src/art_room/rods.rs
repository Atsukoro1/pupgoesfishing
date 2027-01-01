//! The home of the rod maker: his old boat, turned upside down when he was too
//! old for it, half on land. The water it lay in has stayed.

mod alive;
mod hull;
mod things;
mod water;

use crate::canvas::Canvas;
use hull::{FIRE, HIGH, LAMP, PANE, WIDE};
use std::sync::OnceLock;

/// The room as it is when nothing moves.
fn still() -> &'static Canvas {
    static STILL: OnceLock<Canvas> = OnceLock::new();
    STILL.get_or_init(paint)
}

pub fn back() -> Canvas {
    still().clone()
}

fn paint() -> Canvas {
    let mut c = Canvas::new(WIDE, HIGH);
    hull::paint(&mut c);
    water::paint(&mut c);
    things::posts(&mut c);
    things::hatch(&mut c);
    things::all(&mut c);
    hull::frame(&mut c);
    c
}

/// Things that pups can stand behind: picture, x of its left edge, y of its foot.
pub fn front() -> Vec<(Canvas, i32, i32)> {
    vec![things::trap(), things::reeds()]
}

/// What moves: picture, x of its left edge, y of its foot. With 0 for `y` it is
/// behind everybody, and starts at the top of the room.
pub fn living(ms: u32) -> Vec<(Canvas, i32, i32)> {
    alive::living(still(), ms)
}

/// Lamps and windows: x, y, radius, colour.
pub fn lights() -> Vec<(i32, i32, i32, u32)> {
    vec![
        (LAMP.0, LAMP.1 + 10, 150, 0xFFC070),
        (LAMP.0 - 14, 140, 64, 0xFFB066),
        (FIRE.0, FIRE.1, 84, 0xFF8C4A),
        (FIRE.0 - 20, 200, 90, 0xE88A58),
        (PANE.0, PANE.1, 44, 0x8FA4F0),
        (48, 178, 92, 0x88A0F0),
    ]
}
