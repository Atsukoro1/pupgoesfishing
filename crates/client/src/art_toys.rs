//! Toys that pups take out. They are drawn anew every frame, because boards
//! show the real game, tapes turn and balls roll.

use crate::canvas::{Canvas, mix, shade};
use pup_shared::chess::BLACK;
use pup_shared::map::hash;
use pup_shared::toys::{Board, FOUR_H, FOUR_W, Fly, State};

pub const W: i32 = 40;
pub const H: i32 = 40;
/// Where the toy touches the ground.
pub const FOOT: (i32, i32) = (20, 35);
/// How long dice roll, in seconds.
pub const ROLLING: f32 = 0.75;

const CREAM: u32 = 0xFFF6E2;
const INK: u32 = 0x2E2A3F;
const CORAL: u32 = 0xE8675A;
const GOLD: u32 = 0xF7CB55;

/// What the drawing depends on besides the state of the toy.
#[derive(Clone, Copy, Default)]
pub struct Moment {
    /// Runs on, in milliseconds.
    pub clock: u32,
    /// Seconds since something happened to the toy.
    pub age: f32,
    /// How far a ball has turned, in radians.
    pub turned: f32,
    /// The mushroom that sings.
    pub lit: Option<u8>,
}

pub fn draw(state: &State, now: Moment) -> Canvas {
    let mut c = Canvas::new(W, H);
    match state {
        State::Dice { faces, .. } => draw_dice(&mut c, *faces, now),
        State::Ball => draw_ball(&mut c, now.turned),
        State::Boombox { tape } => draw_boombox(&mut c, *tape, now.clock),
        State::Table(table) => match &table.board {
            Board::Four(game) => draw_four(&mut c, &game.cells),
            Board::Chess(game) => draw_chess(&mut c, &game.board),
        },
        State::Stick { .. } => return stick(now.turned * 1.2 + 0.3),
        State::Bubbles { on } => draw_tub(&mut c, *on, now.clock),
        State::Song(_) => draw_mushrooms(&mut c, now.lit),
        State::Jukebox { on } => draw_jukebox(&mut c, *on, now.clock),
        State::Firefly { fly, .. } => draw_jar(&mut c, *fly == Fly::Jar, now.clock),
    }
    c.outline();
    c
}

/// A good stick, lying or flying at an angle, with its foot where toys stand.
pub fn stick(angle: f32) -> Canvas {
    const BARK: u32 = 0xA8714A;
    let mut c = Canvas::new(W, H);
    let (cx, cy) = (FOOT.0 as f32, FOOT.1 as f32 - 5.0);
    let (ux, uy) = (angle.cos(), angle.sin() * 0.6);
    let at = |along: f32, aside: f32| ((cx + ux * along - uy * aside).round() as i32, (cy + uy * along + ux * aside).round() as i32);
    for n in -20..=20 {
        let along = n as f32 / 2.0;
        // A bend in the middle, as sticks have.
        let (x, y) = at(along, (along * 0.3).sin() * 0.9);
        c.rect(x, y, 2, 2, if n % 9 == 0 { shade(BARK, 78) } else { BARK });
    }
    for n in 0..=4 {
        let (x, y) = at(3.0 + n as f32 * 0.7, -1.0 - n as f32);
        c.rect(x, y, 1, 1, BARK);
    }
    let (x, y) = at(6.5, -6.0);
    c.rect(x - 1, y - 1, 3, 2, 0x8CCB6A);
    c.set(x, y - 1, 0xC6EE9A);
    for end in [-10.0, 10.0] {
        let (x, y) = at(end, 0.0);
        c.set(x, y, 0xF0D2A4);
    }
    c.outline();
    // The light comes from above.
    for n in -18..=14 {
        let along = n as f32 / 2.0;
        let (x, y) = at(along, (along * 0.3).sin() * 0.9);
        if n % 9 != 0 {
            c.set(x, y, shade(BARK, 122));
        }
    }
    c
}

/// Where the mushrooms are, from the foot of the toy to the middle of each cap,
/// and the colour in which they glow.
pub const MUSHROOMS: [((i32, i32), u32); 4] =
    [((-9, -24), 0xFF8A7A), ((9, -24), 0xFFD860), ((-9, -8), 0x6FE6DC), ((9, -8), 0xC79BFF)];

fn draw_mushrooms(c: &mut Canvas, lit: Option<u8>) {
    for (n, ((dx, dy), color)) in MUSHROOMS.into_iter().enumerate() {
        let sings = lit == Some(n as u8);
        let (x, y) = (FOOT.0 + dx, FOOT.1 + dy + sings as i32);
        let cap = if sings { mix(color, 0xFFFFFF, 90) } else { shade(color, 84) };
        // A short stem with a face, and a cap that is pressed down by its note.
        c.rect(x - 3, y + 1, 6, 7 - sings as i32, CREAM);
        c.rect(x + 2, y + 1, 1, 7 - sings as i32, shade(CREAM, 80));
        c.ellipse(x as f32 - 0.5, y as f32, 7.0 + sings as i32 as f32, 4.6, cap);
        c.rect(x - 7, y + 1, 14, 1, shade(cap, 72));
        for (sx, sy, w) in [(-4, -2, 2), (1, -3, 2), (4, -1, 1)] {
            c.rect(x + sx, y + sy, w, if w > 1 { 2 } else { 1 }, if sings { 0xFFFFFF } else { shade(CREAM, 96) });
        }
        if sings {
            c.set(x - 2, y + 3, INK);
            c.set(x + 1, y + 3, INK);
            c.rect(x - 1, y + 4, 2, 2, CORAL);
        } else {
            c.rect(x - 2, y + 4, 1, 1, INK);
            c.rect(x + 1, y + 4, 1, 1, INK);
        }
    }
}

/// A tin tub full of suds, with a ring on a stick to blow through.
fn draw_tub(c: &mut Canvas, on: bool, clock: u32) {
    const TIN: u32 = 0x6FB7C9;
    let (x, y) = (FOOT.0 - 11, FOOT.1 - 13);
    for row in 0..13 {
        let slim = row / 5;
        c.rect(x + slim, y + row, 22 - slim * 2, 1, if row % 6 == 5 { shade(TIN, 70) } else { TIN });
    }
    c.rect(x + 2, y + 2, 2, 8, shade(TIN, 128));
    c.rect(x + 17, y + 1, 3, 11, shade(TIN, 80));
    // The suds move while it blows.
    for n in 0..6 {
        let up = on && (clock / 230 + n as u32 * 3) % 5 < 2;
        let (fx, r) = (x as f32 + 2.5 + n as f32 * 3.5, 2.6 + (n % 3) as f32 * 0.6);
        c.ellipse(fx, y as f32 - 0.5 - up as i32 as f32, r, r, if n % 2 == 0 { 0xFFFFFF } else { 0xE2F2FF });
    }
    // The ring.
    let (rx, ry) = (x + 17, y - 11);
    c.line((rx - 3, y - 2), (rx - 1, ry + 5), 0xF08AA8);
    for n in 0..20 {
        let a = n as f32 * 0.314;
        c.set(rx + (a.cos() * 4.6).round() as i32, ry + (a.sin() * 4.6).round() as i32, 0xF08AA8);
    }
    if on {
        c.ellipse(rx as f32, ry as f32, 3.2, 3.2, 0xCDEBFF);
        c.rect(rx - 2, ry - 2, 2, 1, 0xFFFFFF);
        c.set(rx + 2, ry + 1, 0xF7C4E8);
    }
}

/// A jar with moss in it. Its lid lies beside it while the firefly is out.
fn draw_jar(c: &mut Canvas, home: bool, clock: u32) {
    const GLASS: u32 = 0x7FA6B8;
    let (x, y) = (FOOT.0 - 7, FOOT.1 - 18);
    c.rect(x + 1, y + 1, 13, 17, GLASS);
    c.rect(x, y + 3, 15, 13, GLASS);
    c.rect(x + 2, y + 3, 11, 13, if home { 0x6E7A5A } else { 0x4A6878 });
    c.rect(x + 2, y + 13, 11, 3, 0x6C9A54);
    for (mx, h) in [(3, 2), (6, 3), (9, 1), (11, 2)] {
        c.rect(x + mx, y + 13 - h, 1, h, 0x86B864);
    }
    c.rect(x + 2, y + 4, 1, 8, 0xD8F0F4);
    c.rect(x + 12, y + 4, 1, 3, shade(GLASS, 126));
    let lid = |c: &mut Canvas, x: i32, y: i32| {
        c.rect(x, y, 13, 3, 0xD9925A);
        c.rect(x, y, 13, 1, 0xF6C07E);
        for n in 0..3 {
            c.set(x + 3 + n * 3, y + 1, INK);
        }
    };
    if home {
        lid(c, x + 1, y - 2);
        let t = clock as f32 / 620.0;
        let (fx, fy) = (x + 7 + (t.sin() * 2.6) as i32, y + 8 + ((t * 1.7).cos() * 2.4) as i32);
        for (dx, dy) in [(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
            c.glow(fx + dx, fy + dy, 0xD9CE6A);
        }
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            c.glow(fx + dx, fy + dy, 0xFFF9B8);
        }
    } else {
        c.rect(x + 2, y, 11, 1, shade(GLASS, 130));
        lid(c, x + 14, FOOT.1 - 3);
    }
}

fn draw_dice(c: &mut Canvas, faces: [u8; 2], now: Moment) {
    const PIPS: [&[(i32, i32)]; 6] = [
        &[(1, 1)],
        &[(0, 0), (2, 2)],
        &[(0, 0), (1, 1), (2, 2)],
        &[(0, 0), (2, 0), (0, 2), (2, 2)],
        &[(0, 0), (2, 0), (1, 1), (0, 2), (2, 2)],
        &[(0, 0), (2, 0), (0, 1), (2, 1), (0, 2), (2, 2)],
    ];
    let rolling = now.age < ROLLING;
    let left = 1.0 - (now.age / ROLLING).min(1.0);
    for (n, face) in faces.into_iter().enumerate() {
        let n = n as i32;
        // The second one hops a little later.
        let hop = ((now.age * 13.0 - n as f32 * 0.8).sin().abs() * left * 11.0) as i32;
        let face = if rolling { hash(now.clock as i32 / 70, n, 120) as usize % 6 } else { face as usize - 1 };
        let (x, y) = (FOOT.0 - 11 + n * 12, FOOT.1 - 11 - hop + n * 2);
        let side = if n == 0 { CREAM } else { 0xF6B7A6 };
        c.rect(x + 1, y, 9, 12, shade(side, 76));
        c.rect(x, y + 1, 11, 10, shade(side, 76));
        c.rect(x + 1, y, 9, 9, side);
        c.rect(x, y + 1, 11, 7, side);
        c.rect(x + 1, y, 8, 1, shade(side, 130));
        for (px, py) in PIPS[face] {
            c.set(x + 2 + px * 3, y + 2 + py * 2, INK);
        }
    }
}

fn draw_ball(c: &mut Canvas, turned: f32) {
    const R: f32 = 7.0;
    let (cx, cy) = (FOOT.0 as f32, FOOT.1 as f32 - R + 1.0);
    // The cap of the ball wanders over it while it rolls.
    let cap = (turned.sin() * 3.6, turned.cos() * 2.4 - 1.0);
    for y in -7..=7 {
        for x in -7..=7 {
            let (dx, dy) = (x as f32, y as f32);
            if dx * dx + dy * dy > R * R + 1.0 {
                continue;
            }
            let (ax, ay) = (dx - cap.0, dy - cap.1);
            let part = ((ay.atan2(ax) + turned) / std::f32::consts::FRAC_PI_3).floor() as i32;
            let color = match part.rem_euclid(6) {
                _ if ax * ax + ay * ay < 3.0 => CREAM,
                0 => CORAL,
                2 => GOLD,
                4 => 0x4FA8B8,
                _ => CREAM,
            };
            let light = match dx + dy * 1.3 {
                l if l < -8.0 => 128,
                l if l > 7.0 => 70,
                l if l > 3.5 => 86,
                _ => 100,
            };
            c.set(cx as i32 + x, cy as i32 + y, shade(color, light));
        }
    }
}

fn draw_four(c: &mut Canvas, cells: &[u8; FOUR_W * FOUR_H]) {
    const FRAME: u32 = 0x4C6FC4;
    let (w, h) = (FOUR_W as i32 * 3 + 3, FOUR_H as i32 * 3 + 3);
    let (x, y) = (FOOT.0 - w / 2, FOOT.1 - h - 3);
    for (leg, tone) in [(x - 2, 88), (x + w - 1, 74)] {
        c.rect(leg, y + 3, 3, h, shade(FRAME, tone));
        c.rect(leg - 1, FOOT.1 - 2, 5, 2, shade(FRAME, tone - 12));
    }
    c.rect(x, y, w, h, FRAME);
    c.rect(x, y, w, 1, shade(FRAME, 128));
    c.rect(x, y + h - 2, w, 2, shade(FRAME, 76));
    for (n, cell) in cells.iter().enumerate() {
        let (col, row) = ((n % FOUR_W) as i32, (n / FOUR_W) as i32);
        let color = match cell {
            0 => CORAL,
            1 => GOLD,
            _ => shade(FRAME, 46),
        };
        let (px, py) = (x + 2 + col * 3, y + 2 + row * 3);
        c.rect(px, py, 2, 2, color);
        if *cell < 2 {
            c.set(px, py, shade(color, 140));
        }
    }
}

fn draw_chess(c: &mut Canvas, board: &[u8; 64]) {
    const WOOD: u32 = 0x9A5F43;
    let (x, y) = (FOOT.0 - 13, FOOT.1 - 21);
    c.rect(x - 1, y - 1, 28, 21, WOOD);
    c.rect(x - 1, y - 1, 28, 1, shade(WOOD, 126));
    c.rect(x - 1, y + 17, 28, 4, shade(WOOD, 72));
    c.rect(x - 1, y + 17, 28, 1, shade(WOOD, 110));
    let square = |n: i32| (x + 1 + n % 8 * 3, y + 1 + n / 8 * 2);
    for n in 0..64 {
        let (px, py) = square(n);
        let color = if (n % 8 + n / 8) % 2 == 0 { 0xF4DFB2 } else { 0xC08A62 };
        c.rect(px, py, 3, 2, color);
    }
    // Small as they are, tall pieces can be told from pawns.
    for (n, piece) in board.iter().enumerate().filter(|(_, p)| **p != 0) {
        let (px, py) = square(n as i32);
        let color = if piece & BLACK != 0 { 0x3A2C4E } else { 0xFFFFFF };
        let tall = match piece & 7 {
            1 => 1,
            5 | 6 => 3,
            _ => 2,
        };
        c.rect(px + 1, py + 2 - tall, 1, tall, color);
        if piece & BLACK == 0 {
            c.set(px + 2, py + 1, mix(0xC08A62, INK, 90));
        }
    }
}

/// The light in the arch of a jukebox, from its foot.
pub const ARCH: ((i32, i32), u32) = ((0, -18), 0xFFB45E);

/// Warm wood with an arch of light around the record, as they stand in old
/// cafes. Without a song it is dark and the record lies still.
fn draw_jukebox(c: &mut Canvas, on: bool, clock: u32) {
    const WOOD: u32 = 0x9A5A3C;
    const NEON: [u32; 4] = [0xFF8FA3, 0xFFC861, 0x7FE3D4, 0xB79BFF];
    let (x, y) = (FOOT.0, FOOT.1);
    // The body, round at the top.
    c.ellipse(x as f32 - 0.5, y as f32 - 21.0, 12.0, 11.0, WOOD);
    c.rect(x - 12, y - 21, 24, 20, WOOD);
    c.rect(x - 12, y - 21, 2, 20, shade(WOOD, 124));
    c.rect(x + 10, y - 21, 2, 20, shade(WOOD, 74));
    c.rect(x - 12, y - 3, 24, 2, shade(WOOD, 66));
    // The tubes: their light runs around the arch.
    for n in 0..26 {
        let turn = n as f32 / 25.0 * std::f32::consts::PI;
        let at = (x as f32 - 0.5 - turn.cos() * 9.5, y as f32 - 20.5 - turn.sin() * 8.5);
        let color = NEON[(n as u32 / 5 + if on { clock / 260 } else { 0 }) as usize % 4];
        let (px, py) = (at.0.round() as i32, at.1.round() as i32);
        let color = if on { color } else { mix(shade(color, 62), WOOD, 110) };
        c.rect(px, py, 2, 2, color);
    }
    for side in [-10, 9] {
        for n in 0..4 {
            let color = NEON[(n + side as u32 % 3 + if on { clock / 260 } else { 0 }) as usize % 4];
            c.rect(x + side, y - 19 + n as i32 * 4, 2, 3, if on { color } else { mix(shade(color, 62), WOOD, 110) });
        }
    }
    // The window with the record.
    c.ellipse(x as f32 - 0.5, y as f32 - 19.5, 7.0, 6.5, if on { 0x5A3A66 } else { 0x38304A });
    c.ellipse(x as f32 - 0.5, y as f32 - 18.0, 5.5, 4.2, INK);
    c.ellipse(x as f32 - 0.5, y as f32 - 18.0, 1.8, 1.4, CORAL);
    let spin = if on { clock / 110 % 4 } else { 0 };
    let (gx, gy) = [(-4, -1), (-1, -3), (3, -1), (1, 2)][spin as usize];
    c.set(x + gx, y - 18 + gy, 0xA9A0C4);
    // The speaker, and a row of keys.
    c.rect(x - 8, y - 11, 16, 2, CREAM);
    for n in 0..4 {
        c.rect(x - 7 + n * 4, y - 11, 2, 1, [CORAL, 0xF7CB55, 0x6FE0DC, 0x9FC0F0][n as usize]);
    }
    c.rect(x - 8, y - 8, 16, 5, shade(WOOD, 58));
    let beat = on && clock % 480 < 160;
    for n in 0..4 {
        c.rect(x - 7 + n * 4, y - 8 + (beat && n % 2 == 0) as i32, 2, 5 - (beat && n % 2 == 0) as i32, 0xE8B45A);
    }
}

fn draw_boombox(c: &mut Canvas, tape: Option<u8>, clock: u32) {
    const BODY: u32 = 0x5B4B8A;
    let trim = [0xF08A7A, 0x6FE0DC, 0xF7CB55, 0x9FC0F0][tape.unwrap_or(0) as usize % 4];
    // The speakers push on every beat.
    let beat = tape.is_some() && clock % 460 < 150;
    let (x, y) = (FOOT.0 - 15, FOOT.1 - 17);
    // The handle.
    c.rect(x + 5, y - 5, 21, 2, shade(BODY, 124));
    c.rect(x + 4, y - 4, 2, 5, shade(BODY, 112));
    c.rect(x + 25, y - 4, 2, 5, shade(BODY, 86));
    c.rect(x + 9, y - 1, 3, 1, trim);
    c.rect(x + 14, y - 1, 3, 1, CREAM);
    c.rect(x + 19, y - 1, 3, 1, trim);
    c.rect(x, y + 1, 31, 15, BODY);
    c.rect(x + 1, y, 29, 17, BODY);
    c.rect(x + 1, y, 29, 1, shade(BODY, 136));
    c.rect(x + 1, y + 15, 29, 2, shade(BODY, 68));
    c.rect(x + 1, y + 3, 29, 1, trim);
    for cx in [x + 6, x + 24] {
        let r = if beat { 5.0 } else { 4.5 };
        c.ellipse(cx as f32, y as f32 + 9.5, r, r, 0x2B2440);
        c.ellipse(cx as f32, y as f32 + 9.5, r - 1.6, r - 1.6, if beat { mix(BODY, trim, 120) } else { 0x453A66 });
        c.ellipse(cx as f32, y as f32 + 9.5, 1.0, 1.0, trim);
    }
    // The tape turns behind its window.
    c.rect(x + 11, y + 6, 9, 6, CREAM);
    c.rect(x + 11, y + 6, 9, 1, trim);
    for (n, wheel) in [x + 13, x + 17].into_iter().enumerate() {
        c.rect(wheel - 1, y + 8, 2, 2, INK);
        if tape.is_some() {
            let spoke = (clock / 120 + n as u32) % 4;
            c.set(wheel - 1 + (spoke == 1 || spoke == 2) as i32, y + 8 + (spoke >= 2) as i32, CREAM);
        }
    }
    if tape.is_some() {
        c.glow(x + 28, y + 1, 0x9CFF8A);
        c.glow(x + 27, y + 1, 0x9CFF8A);
    }
}
