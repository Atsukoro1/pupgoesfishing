//! The room of the tailor: a burrow that she has padded until no hard edge was
//! left. One scarf goes through all of it. It is the one that hangs around the
//! door outside; it comes in with whoever comes in, and ends in her needles.

pub(super) mod brush;
mod cloth;
mod den;
mod things;

use crate::canvas::Canvas;
use cloth::{Lies, scarf};

pub fn back() -> Canvas {
    let mut c = den::shell();
    things::on_the_walls(&mut c);
    things::hanging(&mut c);
    things::nest(&mut c);
    things::stove(&mut c);
    things::clothes(&mut c);
    things::scraps(&mut c);
    let long = scarf(&mut c, 0.0, 6.0, Lies::Flat, &things::ALONG_THE_FLOOR);
    things::lamp(&mut c);
    things::hats(&mut c, long);
    things::chair(&mut c);
    things::faces(&mut c);
    things::seats(&mut c);
    den::into_the_evening(&mut c);
    c
}

/// Things that pups can stand behind: picture, x of its left edge, y of its foot.
pub fn front() -> Vec<(Canvas, i32, i32)> {
    let mut all = things::before_her();
    all.extend(things::close_by());
    all
}

/// Lamps and windows: x, y, radius, colour.
pub fn lights() -> Vec<(i32, i32, i32, u32)> {
    let (x, y) = den::LAMP;
    vec![
        (x, y + 14, 130, 0xFFC880),
        (x + 24, y + 86, 270, 0xFFB67C),
        (306, 124, 76, 0xFF8A50),
        (80, 112, 66, 0xB06C4C),
    ]
}

/// What moves: the picture, x of its left edge, y of its foot.
pub fn living(ms: u32) -> Vec<(Canvas, i32, i32)> {
    things::living(ms)
}
