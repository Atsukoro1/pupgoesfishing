//! What the room is in: two slopes of a roof with drawings on them, the wall
//! at the end, and the floor.

use super::kit::*;
use crate::canvas::{Canvas, bayer, mix};
use pup_shared::map::{hash, noise};

pub const WIDE: i32 = 384;
pub const HIGH: i32 = 256;
/// Where the wall at the back meets the floor.
pub const FOOT: i32 = 112;
/// How deep one sees along the slopes, from that wall to where they are cut.
const DEPTH: f32 = 44.0;
/// The side walls and the front one.
const SIDE: i32 = 16;
const SILL: i32 = 240;

/// The row where a slope meets the wall at the back.
fn slope(x: f32) -> f32 {
    (x - 192.0).abs() * 0.795 - 70.0
}

/// How much of the light of the umbrella and of the nest is there.
fn lamplight(x: i32, y: i32) -> f32 {
    let near = |cx: f32, cy: f32, r: f32| (1.0 - ((x as f32 - cx) / r).hypot((y as f32 - cy) / r / 0.75)).max(0.0);
    (near(214.0, 130.0, 210.0) * 1.35).max(near(95.0, 160.0, 70.0))
}

pub fn walls_and_floor() -> Canvas {
    let mut c = Canvas::new(WIDE, HIGH);
    for (x, y) in cells(SIDE / 2, 0, WIDE - SIDE, HIGH) {
        let down = y as f32 - slope(x as f32 + 0.5);
        let at_side = x < SIDE || x >= WIDE - SIDE;
        if down < -9.0 || y >= SILL {
            continue;
        }
        let color = if down < 0.0 {
            // The roof itself, where it is cut.
            if down < -7.5 { PLUM[3] } else if down > -1.5 { ROOF[0] } else { PLUM[if (x + (down > -4.5) as i32 * 5) % 10 == 0 { 0 } else { 1 }] }
        } else if at_side {
            let k = if x < SIDE { SIDE - 1 - x } else { x - WIDE + SIDE };
            if k == 0 { TIMBER[1] } else if k == 1 { TIMBER[3] } else if k < 4 { TIMBER[2] } else if k == 4 { TIMBER[0] } else { continue }
        } else if down < DEPTH {
            roof_board(x, y, down)
        } else if y < FOOT {
            wall_board(x, y, down - DEPTH)
        } else {
            floor_board(x, y)
        };
        c.set(x, y, color);
    }
    // The rafters at the cut edge throw a shadow on the wall.
    for (x, y) in cells(SIDE, 0, WIDE - SIDE * 2, FOOT + 30) {
        let down = y as f32 - slope(x as f32 + 0.5) - DEPTH;
        if (0.0..9.0).contains(&down) {
            dim(&mut c, x, y, 150 - down as i32 * 14);
        }
    }
    for (x, y) in cells(SIDE, FOOT, WIDE - SIDE * 2, 9) {
        dim(&mut c, x, y, 130 - (y - FOOT) * 14);
    }
    for y in FOOT..SILL {
        for k in 0..10 {
            dim(&mut c, SIDE + k, y, 120 - k * 12);
            dim(&mut c, WIDE - SIDE - 1 - k, y, 120 - k * 12);
        }
    }
    // A beam from slope to slope, from which everything hangs.
    part(&mut c, |c| beam(c, (134, 7), (116, 6), &TIMBER));
    c
}

fn roof_board(x: i32, y: i32, down: f32) -> u32 {
    if down >= DEPTH - 6.0 {
        // The rafter.
        let k = down - DEPTH + 6.0;
        let level = if k < 1.0 { 3.4 } else if k > 4.4 { 1.0 } else { 2.4 };
        let knot = hash(x / 6, k as i32, 17) % 7 == 0;
        return tone(&TIMBER, level - knot as i32 as f32 * 0.6, x, y);
    }
    let (n, k) = ((down / 9.5) as i32, down % 9.5);
    let along = x + (hash(n, 3, 41) % 60) as i32 + if x > 192 { 31 } else { 0 };
    let joint = k > 8.4 || along % 60 == 0;
    let odd = (hash(along / 60, n, 42) % 5) as f32 / 6.0 - 0.3;
    let grain = hash(along / 8, (down * 1.0) as i32, 43) % 13 == 0;
    let level = 1.95 + odd + down / DEPTH * 0.5 + lamplight(x, y) * 0.5
        - joint as i32 as f32 - grain as i32 as f32 * 0.4 + (k < 1.0) as i32 as f32 * 0.35;
    tone(&ROOF, level, x, y)
}

fn wall_board(x: i32, y: i32, below: f32) -> u32 {
    if y >= FOOT - 6 {
        let k = y - FOOT + 6;
        return tone(&TIMBER, if k == 0 { 3.0 } else if k == 5 { 0.6 } else { 1.9 }, x, y);
    }
    let (n, k) = (x / 11, x % 11);
    let cut = 40 + (hash(n, 4, 51) % 60) as i32;
    let odd = (hash(n, (y > cut) as i32, 52) % 5) as f32 / 5.0 - 0.4;
    let grain = hash(x, y / 8, 53) % 12 == 0;
    let edge = if k == 10 || y == cut { -1.0 } else if k == 0 { 0.5 } else { 0.0 };
    let level = 1.9 + odd * 0.7 + edge + lamplight(x, y) * 0.8 - grain as i32 as f32 * 0.4 - (below < 3.0) as i32 as f32;
    // Some boards come from elsewhere.
    let tones = if hash(n, (y > cut) as i32, 54) % 6 == 0 { &ROOF } else { &NIGHT };
    tone(tones, level, x, y)
}

fn floor_board(x: i32, y: i32) -> u32 {
    let (row, k) = ((y - FOOT) / 9, (y - FOOT) % 9);
    let along = x + (hash(row, 1, 61) % 70) as i32;
    let (n, across) = (along / 70, along % 70);
    let joint = k == 8 || across == 0;
    let odd = (hash(n, row, 62) % 5) as f32 / 4.0 - 0.5;
    let grain = hash(along / 8, y, 63) % 14 == 0 && k > 1;
    // The light of the umbrella lies on the floor.
    let pool = 1.0 - ((x as f32 - 214.0) / 92.0).powi(2) - ((y as f32 - 160.0) / 38.0).powi(2);
    let pool = (pool * 2.2).clamp(0.0, 1.0);
    let nail = k == 4 && (across == 3 || across == 67);
    let level = 1.7 + odd * 0.55 + lamplight(x, y) * 1.1 + pool * 0.75 + (noise(x, y, 30, 64) - 0.5) * 0.5 + (k == 0) as i32 as f32 * 0.4
        - joint as i32 as f32 * 1.1 - (grain || nail) as i32 as f32 * 0.5;
    tone(&FLOOR, level, x, y)
}

/// Above the beam it gets dark, and one does not see where the roof ends.
pub fn heights(c: &mut Canvas) {
    for (x, y) in cells(0, 0, WIDE, 11) {
        if c.get(x, y) != 0 && bayer(x, y) + 2 >= y * 2 {
            c.px[(y * WIDE + x) as usize] = 0;
        }
    }
}

/// The wall in front is cut, and has a gap for the door.
pub fn front_wall(c: &mut Canvas) {
    for (x, y) in cells(SIDE / 2, SILL, WIDE - SIDE, HIGH - SILL) {
        let gap = (174..210).contains(&x);
        if gap {
            c.set(x, y, floor_board(x, y));
            continue;
        }
        let k = y - SILL;
        let level = match k {
            0 => 3.2,
            1..=2 => 2.3,
            3 => 1.0,
            4 => 0.0,
            _ => continue,
        };
        c.set(x, y, tone(&TIMBER, level, x, y));
    }
    mat(c);
    for x in [170, 209] {
        part(c, |c| beam(c, (x, SILL - 6), (5, HIGH - SILL + 6), &TIMBER));
    }
}

/// Old trousers, sewn together.
fn mat(c: &mut Canvas) {
    part(c, |c| {
        for (x, y) in cells(177, SILL + 1, 30, 13) {
            let (n, m) = ((x - 177) / 10, (y - SILL - 1) / 7);
            let tones = [&NIGHT, &RED, &SKY, &PLUM, &NIGHT, &RED][((n + m * 4) % 6) as usize];
            let seam = (x - 177) % 10 == 0 || (y - SILL - 1) % 7 == 0;
            let thread = seam && (x + y) % 3 == 0;
            let weave = (x + y) % 2;
            c.set(x, y, if thread { BRASS[3] } else { tone(tones, 2.2 + weave as f32 * 0.5 - seam as i32 as f32, x, y) });
        }
    });
}

/// Chalk on a slope, around a place of it: points are turned as the roof is.
struct Chalk<'a> {
    c: &'a mut Canvas,
    x: f32,
    down: f32,
}

impl Chalk<'_> {
    fn stroke(&mut self, color: u32, points: &[P]) {
        let lean = if self.x < 192.0 { -0.62f32 } else { 0.62 };
        let (sin, cos) = lean.sin_cos();
        let middle = slope(self.x) + self.down;
        for two in points.windows(2) {
            let (a, b) = (two[0], two[1]);
            let steps = ((b.0 - a.0).hypot(b.1 - a.1) * 1.3) as i32 + 1;
            for n in 0..=steps {
                let t = n as f32 / steps as f32;
                let (u, v) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let x = (self.x + u * cos - v * sin).round() as i32;
                let y = (middle + u * sin + v * cos).round() as i32;
                if y >= 0 && self.c.get(x, y) != 0 {
                    let thick = if hash(x, y, 71) % 7 == 0 { 90 } else { 200 };
                    let old = self.c.get(x, y) & 0xFF_FFFF;
                    self.c.set(x, y, mix(old, color, thick));
                }
            }
        }
    }

    fn round(&mut self, color: u32, (cx, cy): P, (rx, ry): P, from: f32, to: f32) {
        let points: Vec<P> = (0..=24)
            .map(|n| (from + (to - from) * n as f32 / 24.0) * std::f32::consts::TAU)
            .map(|a| (cx + a.cos() * rx, cy + a.sin() * ry))
            .collect();
        self.stroke(color, &points);
    }
}

/// What he will build one night, drawn where he lay awake.
pub fn chalk(c: &mut Canvas) {
    const WHITE: u32 = 0xE8E6FF;
    const ROSE: u32 = 0xFFA0B4;
    const GOLD: u32 = 0xFFE08A;
    // Himself, with his mask and his goggles.
    let mut it = Chalk { c, x: 102.0, down: 20.0 };
    it.stroke(WHITE, &[(-5.0, -8.0), (5.0, -8.0), (10.0, -3.0), (12.0, 3.0), (5.0, 9.0), (-5.0, 9.0), (-12.0, 3.0), (-10.0, -3.0), (-5.0, -8.0)]);
    for s in [-1.0, 1.0] {
        it.stroke(WHITE, &[(s * 9.5, -4.0), (s * 11.0, -11.0), (s * 5.0, -8.0)]);
        it.round(GOLD, (s * 4.6, 0.0), (3.6, 3.4), 0.0, 1.0);
        for k in 0..3 {
            let k = k as f32;
            it.stroke(WHITE, &[(s * 8.8, 0.0 + k * 1.5), (s * (11.0 - k * 0.4), 0.5 + k * 1.5)]);
        }
    }
    it.stroke(GOLD, &[(-1.0, 0.0), (1.0, 0.0)]);
    it.stroke(ROSE, &[(-1.0, 5.0), (1.0, 5.0), (0.0, 6.0)]);
    // A duck that flies.
    let mut it = Chalk { c: it.c, x: 58.0, down: 22.0 };
    it.stroke(GOLD, &[(-9.0, 1.0), (-3.0, 1.0), (9.0, -2.0), (8.0, 4.0), (3.0, 8.0), (-6.0, 8.0), (-9.0, 4.0), (-9.0, 1.0)]);
    it.round(GOLD, (-9.0, -2.5), (4.0, 4.0), 0.0, 1.0);
    it.stroke(ROSE, &[(-13.0, -3.0), (-17.0, -2.0), (-13.0, -0.5)]);
    it.stroke(WHITE, &[(1.0, 0.0), (1.0, -8.0)]);
    it.stroke(WHITE, &[(-8.0, -9.0), (10.0, -8.0)]);
    it.stroke(WHITE, &[(-3.0, 4.0), (3.0, 3.0), (1.0, 6.0), (-3.0, 4.0)]);
    // A ladder to the moon.
    let mut it = Chalk { c: it.c, x: 328.0, down: 21.0 };
    it.round(GOLD, (6.0, -2.0), (9.0, 9.0), 0.12, 0.88);
    it.round(GOLD, (10.0, -2.0), (7.0, 7.0), 0.2, 0.8);
    for s in [0.0, 5.0] {
        it.stroke(WHITE, &[(-24.0 + s, 10.0), (-5.0 + s * 0.6, -3.0 + s)]);
    }
    for k in 0..5 {
        let k = k as f32 * 3.8;
        it.stroke(WHITE, &[(-22.0 + k, 8.5 - k * 0.68), (-17.5 + k * 0.94, 8.5 - k * 0.5)]);
    }
    // Rails that turn over, with a train on its head.
    let mut it = Chalk { c: it.c, x: 276.0, down: 20.0 };
    it.round(WHITE, (0.0, -1.0), (10.0, 10.0), 0.0, 1.0);
    it.round(WHITE, (0.0, -1.0), (7.5, 7.5), 0.0, 1.0);
    it.stroke(WHITE, &[(-26.0, 10.0), (26.0, 10.0)]);
    it.stroke(ROSE, &[(-4.0, -7.0), (-4.0, -3.0), (4.0, -3.0), (4.0, -7.0)]);
    it.stroke(GOLD, &[(17.0, 4.0), (22.0, -1.0), (22.0, 3.0), (22.0, -1.0), (18.0, -1.0)]);
}

/// Small hands: he came from the bin, and had stepped into paint before.
pub fn prints(c: &mut Canvas) {
    const HAND: [&str; 6] = ["..a.a..", "a.a.a.a", ".......", ".bbbbb.", ".bbbbb.", "..bbb.."];
    let way = [(300, 230), (288, 222), (277, 229), (265, 219), (254, 195), (243, 199), (233, 188), (222, 192), (214, 183)];
    for (n, (x, y)) in way.into_iter().enumerate() {
        for (dy, row) in (0..).zip(HAND) {
            for (dx, l) in (0..).zip(row.chars()).filter(|l| l.1 != '.') {
                let across = if n % 2 == 0 { dx } else { 6 - dx };
                c.blend(x + dy, y + across, SKY[4], if l == 'a' { 120 } else { 80 });
            }
        }
    }
}

/// The string of bulbs hangs in bows from the rafters.
pub fn bulbs(c: &mut Canvas) {
    for x in 44..334 {
        let near = super::things::BULBS.iter().map(|b| (b.0.0 - x).abs()).min().unwrap_or(0);
        if !(122..258).contains(&x) {
            let bow = (1.0 - (near as f32 / 11.0).min(1.0)) * 5.0;
            c.set(x, (slope(x as f32) + DEPTH + bow) as i32, DARK);
        }
    }
    for &((x, y), _) in &super::things::BULBS {
        bulb(c, (x, y), super::things::tones_of(x), x % 2 == 0);
    }
}
