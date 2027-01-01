//! The room of the toy maker. He never wanted a shop: he lives under this roof
//! and builds one single machine of what others throw away. A railway runs
//! around all of it, past his oldest friend.

mod home;
mod kit;
mod machine;
mod rails;
mod shell;
mod things;

use crate::canvas::Canvas;

pub fn back() -> Canvas {
    let mut c = shell::walls_and_floor();
    shell::chalk(&mut c);
    home::porthole(&mut c, (156, 41));
    things::clocks(&mut c);
    machine::piers(&mut c);
    machine::bridge(&mut c);
    machine::books(&mut c);
    rails::draw(&mut c);
    home::platform(&mut c, (156, 71));
    home::umbrella(&mut c, (226, 40));
    shell::bulbs(&mut c);
    shell::prints(&mut c);
    things::shadows(&mut c);
    things::litter(&mut c);
    let lip = split(&home::tub_lip()).1;
    c.draw(&lip, 305 - lip.w / 2, SITS, false);
    shell::front_wall(&mut c);
    shell::heights(&mut c);
    c
}

/// Whoever sits in the tub is behind its rim, and whoever stands before it is
/// not: what is below this row belongs to the back.
const SITS: i32 = 179;
const LIP: i32 = 171;

/// What of the rim is before those who sit, and the rest of it.
fn split(lip: &Canvas) -> (Canvas, Canvas) {
    let (high, mut low) = (SITS - LIP, Canvas::new(lip.w, lip.h - SITS + LIP));
    let mut top = Canvas::new(lip.w, high);
    top.draw(lip, 0, 0, false);
    low.draw(lip, 0, -high, false);
    (top, low)
}

/// Things that pups can stand behind: picture, x of its left edge, y of its foot.
pub fn front() -> Vec<(Canvas, i32, i32)> {
    let at = |art: Canvas, x: i32, foot: i32| {
        let left = x - art.w / 2;
        (art, left, foot)
    };
    let lip = split(&home::tub_lip());
    vec![
        at(machine::fork(), 262, 126),
        at(machine::gutters(), 302, 133),
        at(home::bench(), 155, 142),
        at(home::waiting(), 173, 160),
        at(home::stool(), 204, 151),
        at(home::nest(), 93, 160),
        at(home::tub(), 305, 174),
        at(lip.0, 305, SITS),
        at(machine::tin(), 38, 170),
        at(things::dice(), 38, 171),
        at(things::suitcase(), 128, 190),
        at(things::bucket(), 103, 191),
        at(things::signal(), 217, 239),
        at(machine::music_box(), 52, 240),
        at(things::bin(), 343, 257),
    ]
}

/// Lamps and windows: x, y, radius, colour.
pub fn lights() -> Vec<(i32, i32, i32, u32)> {
    let mut all = vec![
        // The umbrella, and what it throws on him and on the floor.
        (226, 50, 90, 0xFFB468),
        (210, 142, 140, 0xFFBC80),
        (192, 204, 170, 0xE09C70),
        (95, 144, 64, 0xFFB050),
        (206, 130, 76, 0xFFE0B8),
        (217, 192, 34, 0xFF7058),
        (142, 110, 36, 0xC8E070),
        (156, 41, 62, 0x90A0FF),
    ];
    all.extend(things::BULBS.iter().map(|&((x, y), colour)| (x, y, 46, colour)));
    all
}

/// What moves, at a moment: picture, x of its left edge, y of its foot.
pub fn living(ms: u32) -> Vec<(Canvas, i32, i32)> {
    let mut all = rails::train(ms);
    all.extend(rails::steam(ms));
    all.extend(machine::moving(ms));
    all.extend(things::moving(ms));
    all
}
