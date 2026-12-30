//! Toys that pups take out. They are drawn anew every frame, because boards
//! show the real game, tapes turn and balls roll.

use crate::canvas::{Canvas, mix, shade};
use pup_shared::chess::BLACK;
use pup_shared::map::hash;
use pup_shared::toys::{Board, FOUR_H, FOUR_W, State};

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
    }
    c.outline();
    c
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
