//! The room of the gardener. Nobody built it. An old tree grew into a
//! glasshouse, moss grew into a bed, and a tortoise walked around in it for two
//! hundred years.

mod brush;
mod ground;
mod hollow;
mod house;
mod living;
mod things;

use crate::canvas::Canvas;
use pup_shared::map::{Prop, TILE};
use pup_shared::room::garden::ROOM;

/// The stones on his way: the middle, half the size and how light they are.
const STONES: [((f32, f32), (f32, f32), f32); 6] = [
    ((191.0, 246.0), (15.0, 5.0), 0.4), ((189.0, 234.0), (9.0, 3.4), 0.0), ((284.0, 166.0), (10.0, 4.0), 0.4), ((290.0, 210.0), (10.0, 4.0), 0.3),
    ((226.0, 208.0), (8.0, 3.2), 0.3), ((240.0, 196.0), (7.0, 2.8), 0.4),
];

pub fn back() -> Canvas {
    let mut c = Canvas::new(ROOM.plan[0].len() as i32 * TILE, ROOM.plan.len() as i32 * TILE);
    house::around(&mut c);
    house::glass(&mut c);
    house::outside(&mut c);
    house::ribs(&mut c);
    ground::paint(&mut c);
    house::border(&mut c);
    house::rim(&mut c);
    for (at, half, lift) in STONES {
        things::stone(&mut c, at, half, lift);
    }
    ground::scatter(&mut c);
    for (x, y, size, lift) in [(112, 112, 15.0, -0.9), (246, 110, 17.0, -0.8), (318, 118, 13.0, -0.7), (346, 148, 14.0, -0.5), (44, 142, 14.0, -0.8)] {
        ground::fern(&mut c, (x, y), size, lift);
    }
    ground::spring(&mut c);
    ground::drain(&mut c);
    house::tree(&mut c);
    hollow::bank(&mut c);
    things::clocks(&mut c);
    things::nursery(&mut c);
    things::old_can(&mut c, (275, 157));
    things::put(&mut c, Prop::Pot, 3, (140, 134), 50);
    things::put(&mut c, Prop::Pot, 1, (122, 126), 70);
    things::put(&mut c, Prop::Lamp, 1, (336, 186), 20);
    things::put(&mut c, Prop::Stool, 0, (301, 199), 0);
    things::put(&mut c, Prop::Stool, 1, (190, 210), 0);
    things::chair(&mut c, (124.0, 199.0), 1.0, 0.6);
    house::leaf(&mut c, (126, 168), 1, true);
    brush::shadow(&mut c, (160.0, 209.0), (26.0, 6.0), 0.55);
    house::canopy(&mut c);
    things::lamps(&mut c);
    house::beams(&mut c);
    let size = (c.w, c.h);
    house::dissolve(&mut c, (0, 0), size);
    c
}

/// Things that pups can stand behind: picture, x of its left edge, y of its foot.
pub fn front() -> Vec<(Canvas, i32, i32)> {
    let mut all = vec![(hollow::lip(), hollow::LIP.0, hollow::LIP.1), (things::table(), 126, 210)];
    let size = (ROOM.plan[0].len() as i32 * TILE, ROOM.plan.len() as i32 * TILE);
    for (left, x) in [(true, 0), (false, size.0 - 104)] {
        let mut leaves = house::before(left);
        house::dissolve(&mut leaves, (x, size.1 - 74), size);
        all.push((leaves, x, size.1));
    }
    all
}

/// Lamps and windows: x, y, radius, colour.
pub fn lights() -> Vec<(i32, i32, i32, u32)> {
    vec![
        (60, 80, 90, 0xA8B4F0), (140, 50, 100, 0xA8B4F0), (230, 50, 100, 0xA8B4F0), (310, 70, 90, 0xA8B4F0), (200, 140, 90, 0xFFC878),
        (160, 68, 54, 0xFFB050), (51, 100, 60, 0xFFB050), (344, 168, 50, 0xE8B0D0),
    ]
}

/// What moves: picture, x of its left edge, y of its foot, as in `front`.
pub fn living(ms: u32) -> Vec<(Canvas, i32, i32)> {
    living::all(ms)
}
