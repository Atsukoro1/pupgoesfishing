//! What stands, hangs and lies in the burrow.

use super::brush::{ball, shadow, stand, worn};
use super::cloth::*;
use super::den::LAMP;
use crate::art_props::{Tones, pick, roundness, tube};
use crate::canvas::{Canvas, bayer, mix};
use pup_shared::look::Slot;
use pup_shared::map::hash;
use std::f32::consts::{PI, TAU};

/// The way of the long scarf: in through the door, all over the floor, up the
/// tree with the hats, over the lamp and around her chair.
pub const ALONG_THE_FLOOR: [(f32, f32); 10] = [
    (185.0, 250.0), (188.0, 228.0), (226.0, 214.0), (262.0, 205.0), (262.0, 189.0), (206.0, 184.0), (134.0, 183.0),
    (98.0, 170.0), (102.0, 148.0), (124.0, 135.0),
];
pub const OVER_THE_LAMP: [(f32, f32); 8] = [
    (128.0, 68.0), (141.0, 57.0), (152.0, 41.0), (161.0, 25.0), (172.0, 21.0), (188.0, 35.0), (208.0, 60.0), (226.0, 94.0),
];
pub const AROUND_THE_CHAIR: [(f32, f32); 5] = [(238.0, 128.0), (250.0, 142.0), (244.0, 156.0), (224.0, 161.0), (207.0, 156.0)];

const BLUE: Tones = [0x263058, 0x38508A, 0x5578AE, 0x86A8CE, 0xC2D8E8];
/// Cloth with a light behind it.
const GLOW: Tones = [0xA8403F, 0xD9644A, 0xF59B58, 0xFFCB7C, 0xFFF0BE];
const DEEP: u32 = 0x241433;

/// Tones by digits, a second cloth by letters.
fn ink<'a>(first: &'a Tones, second: &'a Tones) -> impl Fn(char, i32, i32) -> Option<u32> + 'a {
    super::brush::inks(first, second)
}

/// A picture of which only the left half is written down; the right one lies
/// further from the light.
fn halves(c: &mut Canvas, (mid, y): (i32, i32), rows: &[&str], first: &Tones, second: &Tones) {
    let darker = |tones: &Tones| [tones[0], tones[0], tones[1], tones[2], tones[3]];
    let wide = rows[0].len() as i32;
    c.stamp(mid - wide, y, rows, false, ink(first, second));
    c.stamp(mid, y, rows, true, ink(&darker(first), &darker(second)));
}

/// A pin with a big coloured head, stuck in wherever she needed it.
pub fn pin(c: &mut Canvas, (x, y): (i32, i32), tones: &Tones) {
    c.blend(x + 2, y + 2, DEEP, 130);
    c.blend(x + 3, y + 3, DEEP, 130);
    piece(c, (x - 2, y - 2), (5, 5), |c| c.stamp(1, 1, &["43.", "322", ".21"], false, ink(tones, tones)));
}

// ---------------------------------------------------------------- the nest

const LEAVES: [&[&str]; 4] = [
    &["...33...", "..3443..", ".334332.", "33433221", ".332221.", "..2211..", "....1..."],
    &["..333....", ".344332..", "33343322.", ".33334321", "..322221.", "....11.1."],
    &["....333..", "..344332.", ".33334322", "333432221", ".222221..", "1.11....."],
    &["3..33..3", "33.43.32", ".334332.", "33343221", ".322221.", "...21...", "...1...."],
];

fn leaf(c: &mut Canvas, (x, y): (i32, i32), kind: u32, hue: u32, level: f32) {
    const HUES: [Tones; 4] = [
        LEAF,
        [0x5E2336, 0x8E3535, 0xBE5538, 0xE08448, 0xF7B870],
        [0x74402C, 0xA8692F, 0xD79A3C, 0xF2C662, 0xFFE9A2],
        [0x4E3436, 0x7A5638, 0xA88244, 0xCDAE62, 0xEBD694],
    ];
    let tones = HUES[(hue % 4) as usize];
    let dim = ((1.0 - level) * 210.0).clamp(0.0, 200.0) as i32;
    let mut own = Canvas::new(11, 9);
    own.stamp(1, 1, LEAVES[(kind % 4) as usize], kind / 4 % 2 == 1, |l, _, _| {
        Some(mix(tones[l as usize - '0' as usize], 0x3A1A38, dim))
    });
    // The rim is soft, so that a heap of them does not turn into lines.
    for (px, py) in grid(11, 9) {
        if !own.solid(px, py) && (own.solid(px, py - 1) || own.solid(px - 1, py)) {
            c.blend(x - 5 + px, y - 4 + py, 0x4A1E34, 190);
        }
    }
    c.draw(&own, x - 5, y - 4, false);
}

/// Where she sleeps, as hedgehogs do: in autumn leaves, and in everything that
/// was too small to sew.
pub fn nest(c: &mut Canvas) {
    let (cx, cy) = (72.0f32, 98.0f32);
    // The hollow, with a last bit of light on its back.
    for (x, y) in grid(124, 140) {
        let (dx, dy) = ((x as f32 - cx) / 39.0, (y as f32 - cy) / 33.0);
        if dx * dx + dy * dy <= 1.0 {
            // Lit from the side where the lamp is not hidden, in soft bands.
            let lit = 3.9 - (dx + 0.62).hypot(dy - 0.25) * 2.9;
            c.set(x, y, tone(&[0x26162F, 0x3A2138, 0x552E41, 0x74414A, 0x935A52], lit, (x, y), 0.9));
        }
    }
    // A thick plait around it.
    piece(c, (18, 48), (110, 84), |c| {
        for (x, y) in grid(110, 84) {
            let (dx, dy) = ((x as f32 + 18.0 - cx) / 42.0, (y as f32 + 48.0 - cy) / 36.0);
            let d = (dx.hypot(dy) - 1.0) * 39.0 / 5.4;
            if d.abs() > 1.0 || y > 76 {
                continue;
            }
            let angle = dy.atan2(dx) / TAU * 30.0 + 60.0;
            let strand = angle + d * 0.55;
            let (n, along) = (strand.floor() as i32, strand - strand.floor());
            let tones = [&MUSTARD, &CREAM, &BERRY][n.rem_euclid(3) as usize];
            let facing = dx * 0.55 + dy * 0.1 - d * dy * 0.7 - d * dx * 0.5;
            let level = 1.9 + facing * 0.9 + (along * PI).sin() * 1.1 - (along < 0.14) as i32 as f32 * 1.6;
            c.set(x, y, pick(tones, level - 0.3));
        }
    });
    // The pillow at the back.
    piece(c, (74, 88), (34, 20), |c| {
        for (x, y) in grid(34, 20) {
            let (dx, dy) = ((x as f32 - 16.5) / 14.5, (y as f32 - 10.0) / 7.5);
            if dx.abs().powf(3.0) + dy.abs().powf(2.6) <= 1.0 {
                let dent = (1.0 - (dx + 0.25).hypot(dy + 0.5) * 1.5).max(0.0);
                c.set(x, y, pick(&CREAM, roundness(dx * 0.7, dy * 0.8) - 1.0 - dent * 1.5 - (x % 6 == 0) as i32 as f32 * 0.7));
            }
        }
    });
    // Leaves, in rows from the back to the front, with a hollow where she lay.
    for (x, y) in grid(124, 140) {
        let t = (x as f32 - cx) / 46.0;
        let top = 104.0 + (1.0 - (t * 2.2).powi(2)).max(0.0) * 9.0 + t.abs().powi(3) * 8.0;
        let low = 131.0 - t.powi(4) * 9.0;
        if t.abs() < 1.0 && (top..low).contains(&(y as f32)) {
            c.set(x, y, tone(&[0x3A1A38, 0x552438, 0x743339, 0x94463A, 0xB45E3C], 0.4 + (y as f32 - top) * 0.07 + t * 0.9, (x, y), 0.6));
        }
    }
    for row in 0..6 {
        let front = row as f32 / 5.0;
        let many = 7 + row * 2;
        for n in 0..many {
            let r = |k: i32| hash(n, row, 451 + k as u32);
            let t = (n as f32 + 0.25 + (r(1) % 50) as f32 / 100.0) / many as f32 * 2.0 - 1.0;
            let wide = 37.0 + front * 9.0;
            let hollow = (1.0 - (t * 2.2).powi(2)).max(0.0) * (1.0 - front).powf(0.7) * 10.0;
            let y = 103.0 + front * 25.0 + hollow - t * t * 6.0 * front + (r(2) % 3) as f32;
            // In drifts of one colour, and dark in the hollow.
            let hue = [1, 0, 1, 2, 0, 0, 1, 2][((t * 2.3 + front * 2.0 + 3.0) as usize + (r(6) % 6 == 0) as usize) % 8];
            let lit = 0.5 + t * 0.2 + front * 0.36 - hollow * 0.05 - (r(4) % 3) as f32 * 0.06;
            leaf(c, ((cx + t * wide) as i32, y as i32), r(5) % 8, hue, lit);
        }
    }
    // The ones on top, each of them for itself.
    for (x, y, kind, hue, lit) in [
        (64, 127, 3, 2, 0.95), (76, 129, 1, 1, 1.0), (88, 130, 6, 2, 1.0), (99, 128, 0, 0, 1.0), (110, 124, 5, 2, 1.0), (104, 113, 3, 2, 0.95),
        (96, 107, 4, 1, 0.9), (90, 118, 2, 2, 0.9), (52, 124, 7, 1, 0.9), (70, 121, 0, 3, 0.75), (116, 116, 7, 0, 1.0),
    ] {
        for (dx, dy) in grid(9, 7) {
            c.blend(x - 4 + dx, y - 2 + dy, 0x4A1E34, if (dx - 4).abs() + (dy - 3).abs() < 6 { 110 } else { 0 });
        }
        leaf(c, (x, y), kind, hue, lit);
    }
    // A few that she carried out on her spines.
    for (x, y, kind) in [(112, 149, 1), (62, 150, 5), (78, 158, 2), (114, 158, 3), (142, 168, 6)] {
        leaf(c, (x, y), kind, kind, 0.8);
    }
    quilted_blanket(c);
    // Some of her spines, in the hollow.
    for (x, y, dx) in [(70, 116, 4), (78, 113, -3), (64, 118, -4), (74, 120, 3)] {
        c.line((x, y), (x + dx, y - 3), 0xF1D3A8);
        c.set(x, y, 0x7C4F58);
    }
    scarves(c);
}

/// Thrown back when she got up.
fn quilted_blanket(c: &mut Canvas) {
    piece(c, (22, 100), (46, 46), |c| {
        for (x, y) in grid(46, 46) {
            // From the edge of the nest down to the floor.
            let t = y as f32 / 40.0;
            let (left, right) = (5.0 + (t * 5.0).sin() * 2.0 - t * 2.0, 32.0 + (t * 4.0 + 1.0).sin() * 3.0 - t * 4.0);
            let top = 3.0 + ((x as f32 - 18.0) / 15.0).powi(2) * 3.0;
            let low = 37.0 + (x as f32 * 0.35).sin() * 2.0;
            let (fx, fy) = (x as f32, y as f32);
            if fx < left || fx > right || fy < top || fy > low {
                continue;
            }
            let (u, v) = (fx - left + fy * 0.15, fy - top);
            let (n, row) = ((u / 7.0).floor() as i32, (v / 7.0).floor() as i32);
            let tones = [&MOSS, &CREAM, &BERRY, &MUSTARD, &ROSE][(n * 2 + row * 3).rem_euclid(5) as usize];
            let seam = u.rem_euclid(7.0) < 1.0 || v.rem_euclid(7.0) < 1.0;
            let fold = ((fx - fy * 0.3) * 0.42).sin();
            let hem = fy > low - 2.0;
            let level = 2.6 + fold * 0.9 - t * 0.7 - if seam { 1.0 } else { 0.0 } + if v < 3.0 { 0.9 } else { 0.0 };
            c.set(x, y, pick(if hem { &CREAM } else { tones }, level));
        }
    });
}

/// The finished ones hang before her bed, as a curtain.
fn scarves(c: &mut Canvas) {
    const PAIRS: [[&Tones; 2]; 4] = [[&BERRY, &CREAM], [&MOSS, &MUSTARD], [&BLUE, &CREAM], [&MUSTARD, &BERRY]];
    for (n, (x, y, long)) in [(44, 70, 24), (56, 65, 17), (90, 65, 20), (102, 70, 28)].into_iter().enumerate() {
        let [a, b] = PAIRS[n];
        piece(c, (x - 6, y - 3), (16, long + 8), |c| {
            for (from, to, top, low) in [(7, 12, 2, long - 7), (2, 8, 1, long)] {
                for (dx, dy) in (top..low).flat_map(|dy| (from..to).map(move |dx| (dx, dy))) {
                    let tones = if (dy + 2) / 3 % 3 == 2 { b } else { a };
                    let knit = (dx + dy * 2) % 3 == 0;
                    let behind = (from == 7) as i32 as f32;
                    c.set(dx, dy, pick(tones, 3.3 - (dx - from) as f32 * 0.28 - knit as i32 as f32 * 0.7 - behind * 1.1));
                }
                for dx in (from..to).step_by(2) {
                    c.rect(dx, low, 1, 3, a[3]);
                }
            }
        });
        pin(c, (x - 1, y - 2), [&MUSTARD, &ROSE, &MUSTARD, &CREAM][n]);
    }
}

// --------------------------------------------------------------- the stove

/// She is always cold, and sees to it that nobody else is: the stove wears a
/// jumper, its pipe a sock and the teapot a hat.
pub fn stove(c: &mut Canvas) {
    shadow(c, (307, 139), (27, 5));
    // The pipe, in a long striped sock as far as it is hers; above that it goes
    // on through the earth.
    piece(c, (306, 50), (18, 50), |c| {
        for (x, y) in grid(18, 50) {
            if !(4..14).contains(&x) || y < 1 {
                continue;
            }
            let bare = y > 44;
            let cuff = y < 5 || (41..45).contains(&y);
            let round = 1.0 - ((x as f32 - 8.5) / 5.0).powi(2);
            let tones = if bare { &IRON } else { [&MOSS, &MOSS, &CREAM][((y + 4) / 5 % 3) as usize] };
            let rib = if cuff { x % 2 } else { ((x - 8).abs() + y) % 3 / 2 };
            let level = 1.1 + round * 1.7 - (x - 8) as f32 * 0.16 - rib as f32 * 0.7 + cuff as i32 as f32 * 0.5;
            c.set(x, y, pick(tones, level));
        }
        for y in (1..5).chain(41..45) {
            c.set(3, y, MOSS[2]);
            c.set(14, y, MOSS[1]);
        }
    });
    for (x, y) in grid(10, 36) {
        // From the edge of the sock upwards, and into the dark.
        let (px, py) = (310 + x, 50 - y);
        let fade = (y * 9 + (bayer(px, py) - 8) * 5).clamp(0, 256);
        let side = x == 0 || x == 9;
        let round = 1.0 - ((x as f32 - 4.5) / 5.0).powi(2);
        let iron = if side { IRON[0] } else { pick(&IRON, 0.8 + round * 1.7 - (y % 13 == 5) as i32 as f32) };
        if fade < 250 {
            c.blend(px, py, iron, 256 - fade);
        }
    }
    // Feet in slippers.
    for x in [291, 313] {
        piece(c, (x, 129), (14, 12), |c| {
            c.rect(4, 1, 4, 5, IRON[1]);
            ball(c, (6.0, 7.5), (4.6, 2.8), &ROSE, 0.2);
        });
    }
    piece(c, (278, 90), (58, 48), |c| {
        // Iron above and below, and its belly in red wool.
        for (x, y) in grid(58, 48) {
            let (dx, dy) = ((x as f32 - 28.5) / 22.5, (y as f32 - 23.5) / 20.5);
            if dx.abs().powf(2.3) + dy.abs().powf(2.5) > 1.0 {
                continue;
            }
            let round = roundness(dx, dy);
            let bare = y < 7 || y > 40;
            let hem = (7..10).contains(&y) || (37..41).contains(&y);
            let bow = (y as f32 + dx * dx * 2.0) as i32;
            let zig = (x + 60) % 6;
            let peak = (zig - 3).abs();
            let cream = [12, 13].contains(&(bow - peak + 2)) || bow == 31 && x % 3 != 0 || bow == 34 && x % 3 == 0;
            let (tones, level) = if bare {
                (&IRON, round * 0.8)
            } else if hem {
                (&BERRY, round * 0.8 + [0.8, -0.9][(x % 2) as usize])
            } else {
                (if cream { &CREAM } else { &BERRY }, round * 0.82 + 0.3 - ((x % 4 - 2).abs() + y).rem_euclid(3).min(1) as f32 * 0.5 + 0.2)
            };
            c.set(x, y, pick(tones, level));
        }
    });
    // Its sleeves are empty, so they are tied around its belly.
    for (side, x) in [(1, 283), (-1, 330)] {
        piece(c, (276, 90), (62, 50), |c| {
            tube(c, &BERRY, 30, |t| {
                let x = (x - 276) as f32 + side as f32 * ((t * 2.2).sin() * -4.5 + t * 7.0);
                (x, 14.0 + t * 20.0, 3.9 - t * 0.4)
            });
            let (ex, ey) = ((x - 276) as f32 + side as f32 * 3.4, 35.0);
            for k in -3..4 {
                c.rect(ex as i32 + k, ey as i32, 1, 4, CREAM[if k % 2 == 0 { 3 } else { 1 }]);
            }
        });
    }
    // The little door, and the fire behind it.
    piece(c, (296, 105), (22, 20), |c| {
        c.ellipse(10.5, 9.5, 8.6, 7.6, IRON[2]);
        c.ellipse(10.5, 9.5, 8.0, 7.0, IRON[3]);
        c.ellipse(10.5, 10.0, 7.4, 6.4, IRON[1]);
        for (x, y) in grid(22, 20) {
            let (dx, dy) = ((x as f32 - 10.5) / 6.0, (y as f32 - 9.5) / 5.2);
            if dx * dx + dy * dy <= 1.0 {
                c.glow(x, y, pick(&GLOW, 2.3 + dy * 1.8 - dx.abs() * 1.1));
            }
        }
        for x in [7, 11, 14] {
            c.rect(x, 4, 1, 12, IRON[0]);
        }
    });
    // A hot plate, and on it the pot.
    piece(c, (284, 84), (46, 10), |c| {
        c.ellipse(22.5, 5.5, 20.0, 3.2, IRON[1]);
        c.ellipse(22.5, 4.5, 20.0, 3.0, IRON[3]);
        c.ellipse(22.5, 4.8, 18.0, 2.2, IRON[2]);
    });
    teapot(c, (297, 90));
}

fn teapot(c: &mut Canvas, (x, y): (i32, i32)) {
    piece(c, (x - 17, y - 26), (34, 28), |c| {
        // Spout and handle look out of its jumper.
        tube(c, &CREAM, 20, |t| (11.0 - t * 7.0, 20.0 - t * t * 8.0, 2.4 - t * 0.9));
        for k in 0..30 {
            let a = k as f32 / 30.0 * PI - PI / 2.0;
            let (hx, hy) = (24.0 + a.cos() * 5.0, 18.0 + a.sin() * 5.0);
            c.rect(hx as i32, hy as i32, 2, 2, CREAM[2]);
        }
        for (px, py) in grid(34, 28) {
            let (dx, dy) = ((px as f32 - 17.0) / 9.2, (py as f32 - 18.5) / 8.6);
            if dx * dx + dy * dy <= 1.0 && py < 26 {
                // A hat with ribs, and a band of the wool of its bobble.
                let band = (19..22).contains(&py);
                let rib = (dx * 8.0 / (1.3 - dy.abs() * 0.5)).sin();
                c.set(px, py, pick(if band { &CREAM } else { &MOSS }, roundness(dx, dy) + 0.35 + rib * 0.55));
            }
        }
        ball(c, (17.0, 7.5), (3.6, 3.4), &CREAM, 0.2);
    });
}

// ------------------------------------------------------------- the clothes

const SWEATER: [&str; 13] = [
    "...333..", ".3333300", "33333332", "33322222", "33222222", "33.d2d2d", "33.2d2d2", "33.22222", "22.22222", "dd.dbdbd",
    "...22222", "...33333", "...21212",
];
const RAINCOAT: [&str; 15] = [
    "......33", ".....343", "....3311", "....3311", "..333322", ".3433322", "34332222", "33.32222", "33.32222", "32.3222a",
    "22.32222", "...3222a", "...32222", "...22222", "...11111",
];
const SAILOR: [&str; 12] = [
    "...bbb..", ".3bbbb00", "333bbbbc", "3aabbaaa", "333.bb33", "aa.aaaaa", "33.33333", "aa.aaaaa", "33.33333", "...aaaaa",
    "...33333", "...22222",
];
const DUNGAREES: [&str; 16] = [
    "...2....", "...23...", "....d222", "....3222", "....3dd2", "....3d22", "...33222", "...33222", "..333222", "..333222",
    "..33322.", "..3332..", "..3332..", "..3322..", "..dddd..", "..cccc..",
];

/// On a line across the den, where the warm air from the stove goes.
pub fn clothes(c: &mut Canvas) {
    let line = |x: i32| {
        let t = (x - 224) as f32 / 82.0;
        (40.0 + t * 15.0 + (t * PI).sin() * 6.0) as i32
    };
    for x in 224..307 {
        c.blend(x + 1, line(x) + 3, DEEP, 110);
        c.set(x, line(x), CREAM[2]);
        c.set(x, line(x) + 1, CREAM[0]);
    }
    let all: [(i32, &[&str], &Tones, &Tones); 4] = [
        (238, &DUNGAREES, &BLUE, &MUSTARD), (256, &RAINCOAT, &MUSTARD, &BERRY), (274, &SWEATER, &BERRY, &CREAM), (291, &SAILOR, &CREAM, &BLUE),
    ];
    for (x, rows, first, second) in all {
        let (y, h) = (line(x), rows.len() as i32);
        for (dx, dy) in grid(16, h) {
            if dy > 2 {
                c.blend(x - 5 + dx, y + 4 + dy, DEEP, 84);
            }
        }
        piece(c, (x - 10, y - 1), (20, h + 2), |c| halves(c, (10, 1), rows, first, second));
        for dx in [-4, 3] {
            piece(c, (x + dx - 1, y - 3), (4, 7), |c| {
                c.rect(1, 1, 2, 5, ROOT[4]);
                c.rect(2, 1, 1, 5, ROOT[3]);
            });
        }
    }
    pin(c, (223, 39), &MOSS);
    pin(c, (306, 54), &MUSTARD);
}

// ---------------------------------------------------------------- the hats

/// A root that grew through the floor. Hats grow on it like mushrooms.
pub fn hats(c: &mut Canvas, long: f32) -> f32 {
    shadow(c, (131, 137), (20, 5));
    // Where a branch leaves the trunk, where it ends, and the hat on it.
    const ENDS: [((f32, f32), (f32, f32), u8); 7] = [
        ((129.0, 62.0), (129.0, 41.0), 10), ((128.0, 74.0), (110.0, 54.0), 1), ((130.0, 82.0), (148.0, 74.0), 2),
        ((127.0, 88.0), (107.0, 76.0), 12), ((131.0, 98.0), (152.0, 92.0), 11), ((127.0, 103.0), (109.0, 99.0), 3),
        ((131.0, 112.0), (151.0, 109.0), 6),
    ];
    piece(c, (88, 30), (80, 114), |c| {
        let at = |(x, y): (f32, f32)| (x - 88.0, y - 30.0);
        for (from, to, _) in ENDS {
            let ((ax, ay), (bx, by)) = (at(from), at(to));
            tube(c, &ROOT, 50, |t| (ax + (bx - ax) * (t * PI / 2.0).sin(), ay + 3.0 + (by - ay - 3.0) * t * t, 2.6 - t * 0.9));
        }
        tube(c, &ROOT, 130, |t| {
            let flare = (0.1 - t).max(0.0) * 30.0;
            (41.0 + (t * 7.0).sin() * 1.3, 105.0 - t * 78.0, 4.6 - t * 2.0 + flare)
        });
        for (dx, dy) in [(-15.0, 3.0), (14.0, 4.0), (4.0, 7.0), (-6.0, 7.0)] {
            tube(c, &ROOT, 24, |t| (41.0 + dx * t, 102.0 + dy * t, 3.2 - t * 1.8));
        }
        for (x, y) in grid(80, 114) {
            if c.solid(x, y) && hash(x, y / 5, 433) % 7 == 0 {
                c.blend(x, y, ROOT[0], 110);
            }
        }
    });
    // Four times around it, one turn on the other, and once more at the top.
    let mut long = long;
    for (y, half) in [(130.0, 9.5), (121.5, 9.0), (113.0, 8.5)] {
        long = wound(c, long, (129.0, y), half);
    }
    long = scarf(c, long, 5.0, Lies::Hangs, &OVER_THE_LAMP);
    wound(c, 2.0, (129.0, 67.0), 7.0);
    for (_, (x, y), row) in ENDS {
        stand(c, &worn(Slot::Hat, row, None), (x as i32, y as i32 + 3));
    }
    long
}

/// One turn of the scarf around something thin.
fn wound(c: &mut Canvas, from: f32, (x, y): (f32, f32), half: f32) -> f32 {
    let wide = half as i32 * 2 + 1;
    piece(c, ((x - half) as i32 - 1, y as i32 - 8), (wide + 2, 17), |c| {
        for px in 0..wide {
            let t = (px as f32 - half) / half;
            // It rises to the right, and bends around.
            let top = 4.0 - t * 2.0 + (1.0 - t * t) * 1.6;
            for dy in 0..9 {
                let along = from + (t.asin() + PI / 2.0) * half;
                let across = (dy - 4) as f32;
                let v = along + across.abs() * 0.4;
                let mesh = (px + dy) % 3 == 0;
                let level = 2.9 - t * 0.7 - mesh as i32 as f32 * 0.75 + (dy == 0) as i32 as f32 * 0.8 - (dy > 6) as i32 as f32 * 0.9 - (t.abs() > 0.85) as i32 as f32 * 0.7;
                c.set(px + 1, (top + dy as f32) as i32 + 1, pick(stripe((v / 6.0).floor() as i32), level));
            }
        }
    });
    from + half * PI * 2.0
}

// ---------------------------------------------------------------- the lamp

/// The light was too bright for her eyes, so she put a cloth over it.
pub fn lamp(c: &mut Canvas) {
    let (x, y) = LAMP;
    // Light on the wall around it.
    for (px, py) in grid(150, 120) {
        let (px, py) = (px + x - 75, py + y - 50);
        let d = ((px - x) as f32 / 62.0).hypot((py - y - 6) as f32 / 46.0);
        let t = (1.0 - d) * 3.2 + (bayer(px, py) as f32 - 7.5) / 16.0;
        if t > 0.5 && c.solid(px, py) {
            c.blend(px, py, 0xFFB26C, (t as i32).min(3) * 22);
        }
    }
    c.rect(x, 14, 1, y - 28, ROOT[0]);
    c.rect(x + 1, 14, 1, y - 28, ROOT[2]);
    // What looks out below the cloth: a bulb of milk glass.
    piece(c, (x - 12, y + 4), (26, 20), |c| {
        for (px, py) in grid(26, 20) {
            let d = ((px as f32 - 12.5) / 10.5).hypot((py as f32 - 5.0) / 7.0);
            if d <= 1.0 {
                c.glow(px, py, if d < 0.7 { 0xFFFBE6 } else { 0xFFE7A6 });
            }
        }
    });
    piece(c, (x - 30, y - 22), (60, 48), |c| {
        for (px, py) in grid(60, 48) {
            let fy = py as f32;
            // It falls like a bell, and its corners hang down at the sides.
            let half = 3.5 + ((fy - 2.0) / 30.0).max(0.0).powf(0.72) * 20.0;
            let dx = (px as f32 - 30.0) / 24.0;
            if (px as f32 - 30.0).abs() > half {
                continue;
            }
            let top = 2.0;
            let folds = (dx * 7.6).cos();
            let low = 30.0 + folds * 2.6 + dx.abs().powf(1.6) * 9.0;
            if fy < top || fy > low {
                continue;
            }
            let hem = low - fy;
            let check = (px + 60).rem_euclid(8) < 2 || (fy - dx * dx * 9.0).rem_euclid(8.0) < 2.0;
            let heart = 1.0 - (dx * 1.1).hypot((fy - 27.0) / 22.0);
            let level = 1.4 + heart * 3.0 + folds * 0.5 - check as i32 as f32 * 0.9;
            c.glow(px, py, if hem < 2.0 { GLOW[1 + (px % 2) as usize * 2] } else { pick(&GLOW, level) });
        }
    });
    // Tied with a ribbon at the top.
    piece(c, (x - 6, y - 24), (13, 9), |c| {
        c.stamp(1, 1, &[".33....33..", "3443..3443.", "33223322332", ".223433322.", "...2322....", "..32..32...", ".32....32.."], false, ink(&MOSS, &MOSS));
    });
}

// --------------------------------------------------------------- her chair

/// Where she sits, all day: deep, tufted, and full of what she lost.
pub fn chair(c: &mut Canvas) {
    shadow(c, (208, 155), (50, 9));
    // Feet in socks that do not match.
    for (x, tones) in [(174, &MUSTARD), (232, &MOSS)] {
        piece(c, (x - 2, 146), (14, 14), |c| {
            for (dx, dy) in grid(8, 10) {
                let level = 3.0 - dx as f32 * 0.3;
                c.set(dx + 2, dy + 1, pick(if dy % 4 < 2 { tones } else { &CREAM }, level));
            }
            c.rect(1, 10, 10, 2, tones[2]);
        });
    }
    let (mx, my) = (42.0f32, 48.0f32);
    piece(c, (164, 64), (86, 90), |c| {
        for (x, y) in grid(86, 90) {
            let (fx, fy) = (x as f32, y as f32);
            // A back with ears, like a chair that listens.
            let dx = (fx - mx) / 36.0;
            let top = 5.0 + (dx.abs() * 3.6).cos() * 3.4 + dx.abs().powf(5.0) * 22.0;
            if dx.abs() > 1.0 || fy < top || fy > 84.0 {
                continue;
            }
            // Diamonds again, with a dent in the middle where her back belongs.
            let (u, v) = ((fx - mx) / 9.5, (fy - 10.0) / 12.0);
            let (p, q) = (u + v, u - v);
            let (a, b) = ((p - p.floor()) * 2.0 - 1.0, (q - q.floor()) * 2.0 - 1.0);
            let edge = a.abs().max(b.abs());
            let rim = (fy - top).min((1.0 - dx.abs()) * 36.0);
            let dent = (1.0 - ((fx - mx) / 23.0).hypot((fy - my) / 25.0)).max(0.0);
            let level = 2.5 - dx * 0.75 - fy / 70.0 + if rim < 5.0 { 1.1 - (rim - 2.0).abs() * 0.3 } else { 0.0 }
                - if rim > 6.0 { (edge - 0.55).max(0.0) * 3.2 } else { (rim > 5.0) as i32 as f32 * 1.4 }
                + if rim > 6.0 { (b - a) * edge * 0.35 } else { 0.0 }
                - (dent * 4.0).min(0.9) - ((edge - 0.72).max(0.0) * 2.0) * (dent > 0.0) as i32 as f32;
            c.set(x, y, tone(&BERRY, level, (x, y), 0.5));
        }
        // Buttons where the seams meet.
        for (p, q) in (-6..14).flat_map(|p| (-10..6).map(move |q| (p, q))) {
            let (x, y) = (mx + (p + q) as f32 / 2.0 * 9.5, 10.0 + (p - q) as f32 / 2.0 * 12.0);
            let out = ((x - mx) / 23.0).hypot((y - my) / 25.0) > 1.0;
            if c.solid(x as i32, y as i32) && (14.0..60.0).contains(&y) && (x - mx).abs() < 28.0 && out {
                c.rect(x as i32, y as i32, 2, 2, BERRY[0]);
                c.set(x as i32, y as i32, MUSTARD[3]);
            }
        }
    });
    // Her spines stick in it all around the place where she leans.
    for n in 0..34 {
        let a = PI * 0.84 + (n as f32 + (hash(n, 4, 441) % 10) as f32 / 9.0 - 0.5) / 33.0 * PI * 1.32;
        let (dx, dy) = (a.cos(), a.sin());
        let far = 19.0 + (hash(n, 1, 441) % 8) as f32;
        let at = |r: f32| ((206.0 + dx * r) as i32, (113.0 + dy * r * 1.04) as i32);
        if hash(n, 2, 441) % 5 > 0 {
            c.line(at(far - (hash(n, 3, 441) % 3) as f32), at(far + 3.0), 0xF1D3A8);
            let (x, y) = at(far - 3.0);
            c.set(x, y, 0x54344A);
            let (x, y) = at(far + 4.0);
            c.set(x, y, 0x8A5A60);
        }
    }
    // A cushion to sit on, pressed flat.
    piece(c, (174, 128), (66, 26), |c| {
        for (x, y) in grid(66, 26) {
            let (dx, dy) = ((x as f32 - 32.5) / 28.0, (y as f32 - 9.0) / 8.5);
            let upper = dx.abs().powf(3.0) + dy.abs().powf(2.4) <= 1.0;
            let front = dx.abs() < 1.0 && (9..18).contains(&y) && dx.abs().powf(3.0) + ((y - 9) as f32 / 10.0).powf(3.0) <= 1.0;
            let plaid = (x % 9 < 2) as i32 + (y % 7 < 2) as i32;
            if upper || front {
                let hollow = (1.0 - dx.hypot(dy + 0.2) * 1.2).max(0.0);
                let level = if y < 11 { 2.9 - hollow * 1.6 } else { 1.9 - (y - 11) as f32 * 0.12 } - dx * 0.4;
                c.set(x, y, pick(if plaid == 2 { &CREAM } else { &MOSS }, level - (plaid == 1) as i32 as f32 * 0.8));
            }
        }
        // Below it the front of the chair, with a fringe.
        for (x, y) in grid(66, 26) {
            if !c.solid(x, y) && (4..62).contains(&x) && (14..24).contains(&y) {
                let fringe = y > 19;
                let level = if fringe { [3.0, 1.0][(x % 2) as usize] } else { 1.7 - (y == 14) as i32 as f32 };
                if y < 23 || x % 4 < 2 {
                    c.set(x, y, pick(if fringe { &MUSTARD } else { &BERRY }, level));
                }
            }
        }
    });
    // She just put it down.
    scarf(c, 60.0, 5.2, Lies::Hangs, &[(206.0, 133.0), (206.0, 148.0)]);
    knitting(c, (206, 132));
}

/// The end of the scarf that is not finished, on its two needles.
fn knitting(c: &mut Canvas, (x, y): (i32, i32)) {
    for (from, to) in [((x - 15, y - 9), (x + 8, y + 3)), ((x + 15, y - 11), (x - 7, y + 2))] {
        piece(c, (x - 20, y - 20), (42, 30), |c| {
            let at = |p: (i32, i32)| (p.0 - x + 20, p.1 - y + 20);
            c.line(at(from), at(to), 0xF6E6C4);
            let (hx, hy) = at(from);
            c.rect(hx - 1, hy - 1, 3, 3, BERRY[3]);
            c.set(hx - 1, hy - 1, BERRY[4]);
        });
    }
}

/// What is in front of her, and in front of the pups.
pub fn before_her() -> Vec<(Canvas, i32, i32)> {
    let (left, top, w, h) = (158, 106, 98, 62);
    let mut c = Canvas::new(w, h);
    // The thick rolled arms of the chair.
    for (x, mirror) in [(174 - left, false), (239 - left, true)] {
        piece(&mut c, (x - 14, 2), (29, 48), |c| {
            for (px, py) in grid(29, 48) {
                let (dx, dy) = ((px as f32 - 14.0) / 11.0, (py as f32 - 12.0) / 10.0);
                let roll = dx.hypot(dy);
                let post = (px - 14).abs() < 9 && (12..46).contains(&py);
                if roll > 1.0 && !post {
                    continue;
                }
                // The cloth is rolled up, so one sees a snail in front.
                let turn = (dy.atan2(if mirror { -dx } else { dx }) / TAU + roll * 1.9).rem_euclid(1.0);
                let level = if roll <= 1.0 {
                    roundness(dx * 0.8, dy * 0.8) * 0.9 - if turn < 0.2 && roll > 0.15 { 1.4 } else { 0.0 }
                } else {
                    2.2 - (px - 14) as f32 * 0.1 - (py - 20) as f32 * 0.03 - ((px - 14).abs() > 6) as i32 as f32 * 0.5
                };
                c.set(px, py, tone(&BERRY, level - mirror as i32 as f32 * 0.4, (px, py), 0.4));
            }
        });
    }
    // One of them had a hole, and got a patch.
    piece(&mut c, (174 - left - 6, 31), (12, 12), |c| {
        for (x, y) in grid(10, 10) {
            c.set(x + 1, y + 1, pick(if (x / 2 + y / 2) % 2 == 0 { &CREAM } else { &MUSTARD }, 2.9 - x as f32 * 0.1));
        }
    });
    // Her tea stands on the other.
    piece(&mut c, (239 - left - 8, 0), (20, 12), |c| {
        c.ellipse(8.0, 8.5, 6.5, 1.8, CREAM[3]);
        c.stamp(4, 2, &["3333333..", "4aaaaa322", "433332.2.", "433332222", ".33222..."], false, ink(&BLUE, &ROOT));
    });
    // The scarf comes out from behind it, and climbs into her lap.
    let at = |(x, y): (f32, f32)| (x - left as f32, y - top as f32);
    let long = scarf(&mut c, 3.0, 5.0, Lies::Flat, &AROUND_THE_CHAIR.map(at));
    scarf(&mut c, long, 5.4, Lies::Hangs, &[(207.0, 157.0), (206.0, 150.0), (206.0, 145.0)].map(at));
    vec![(c, left, top + h)]
}

// ----------------------------------------------------- wool, and the seats

/// Her other glasses. Wool keeps still, so it may wear them.
pub fn faces(c: &mut Canvas) {
    shadow(c, (275, 146), (24, 5));
    for (x, y, r, tones, row, dyed) in [
        (276, 120, 9, &CREAM, 7u8, None),
        (266, 134, 10, &ROSE, 2, None),
        (286, 136, 10, &MOSS, 5, None),
    ] {
        wool(c, (x, y), r, tones, x as u32);
        stand(c, &worn(Slot::Face, row, dyed), (x, y + 2));
        // A small smile below them.
        for (dx, dy) in [(-2, 4), (-1, 5), (0, 5), (1, 5), (2, 4)] {
            c.set(x + dx, y + dy, tones[0]);
        }
    }
}

pub fn seats(c: &mut Canvas) {
    // Two balls of wool that hang together.
    shadow(c, (74, 205), (23, 6));
    wool(c, (72, 190), 17, &BERRY, 4);
    shadow(c, (122, 214), (18, 5));
    wool(c, (120, 203), 13, &MUSTARD, 6);
    for k in 0..40 {
        let t = k as f32 / 39.0;
        let (x, y) = (86.0 + t * 24.0, 204.0 + (t * 7.0).sin() * 3.0 + t * 8.0);
        c.set(x as i32, y as i32 + 1, 0x3A1830);
        c.set(x as i32, y as i32, BERRY[3]);
    }
    stool(c, (152, 154));
    mittens(c, (39, 180));
    folded(c, (292, 200));
}

/// Everybody whose paws are cold may take a pair, and has to.
fn mittens(c: &mut Canvas, (x, bottom): (i32, i32)) {
    const MITTEN: [&str; 14] = [
        "...333....", "..34432...", "..34332...", "..33332.3.", "..3333233.", "..3333232.", "..333322..", "..33322...", "..ddddc...", "..dcdcb...",
        "..ddddc...", "..33322...", "..33322...", "..33322...",
    ];
    shadow(c, (x + 1, bottom), (16, 4));
    for (dx, up, turned, tones) in [(-4, 32, false, &CREAM), (-14, 28, true, &BERRY), (5, 28, false, &MOSS)] {
        piece(c, (x + dx - 1, bottom - up), (12, 16), |c| c.stamp(1, 1, &MITTEN, turned, ink(tones, if up == 32 { &BERRY } else { &CREAM })));
    }
    piece(c, (x - 14, bottom - 14), (28, 17), |c| {
        for (px, py) in grid(26, 15) {
            let inset = py / 5;
            let bow = (1.0 - ((px as f32 - 12.5) / 13.0).powi(2)) * 2.0;
            if px < inset || px > 25 - inset || (py as f32) > 12.0 + bow {
                continue;
            }
            let rim = py < 3;
            let weave = if rim { (px + py) % 4 < 2 } else { (px / 3 + py / 2) % 2 == 0 };
            let level = 2.9 - px as f32 * 0.05 - weave as i32 as f32 * 0.9 + rim as i32 as f32 * 0.6 - (py == 3) as i32 as f32;
            c.set(px + 1, py + 1, pick(&MUSTARD, level));
        }
    });
    // One pair hangs over the rim, on the string that keeps it together.
    for (dx, dy) in [(-4, -14), (-3, -15), (-2, -15), (-1, -16), (0, -16), (1, -16), (2, -15), (3, -15), (4, -14), (5, -13)] {
        c.set(x + dx, bottom + dy, MUSTARD[4]);
    }
    const SMALL: [&str; 8] = [".ddd..", ".cdc..", ".333..", ".33332", ".3332.", ".3332.", ".3322.", "..22.."];
    for (dx, turned) in [(-7, true), (3, false)] {
        piece(c, (x + dx - 1, bottom - 14), (8, 10), |c| c.stamp(1, 1, &SMALL, turned, ink(&BLUE, &CREAM)));
    }
}

/// A stool that she put socks on, so that its feet stay warm.
fn stool(c: &mut Canvas, (x, y): (i32, i32)) {
    shadow(c, (x + 1, y + 7), (16, 4));
    for (dx, tones) in [(-10, &ROSE), (5, &MUSTARD), (-2, &MOSS)] {
        piece(c, (x + dx - 1, y - 2 + (dx == -2) as i32 * 2), (9, 13), |c| {
            for (px, py) in grid(5, 8) {
                c.set(px + 1, py + 1, pick(if py % 3 == 2 { &CREAM } else { tones }, 3.0 - px as f32 * 0.5));
            }
            c.rect(1, 9, 6, 2, tones[2]);
        });
    }
    piece(c, (x - 17, y - 13), (34, 17), |c| {
        for (px, py) in grid(34, 17) {
            let (dx, dy) = ((px as f32 - 16.5) / 14.5, (py as f32 - 8.0) / 6.8);
            let d = dx.hypot(dy);
            if d <= 1.0 {
                // A flower of wool, ring by ring.
                let ring = (d * 4.0) as usize;
                let tones = [&MUSTARD, &CREAM, &ROSE, &BERRY][ring.min(3)];
                let petal = ((dy.atan2(dx) / TAU * 12.0 + 12.0).fract() - 0.5).abs();
                c.set(px, py, pick(tones, 3.3 - dy * 0.3 - dx * 0.5 - (petal > 0.36) as i32 as f32 * 1.1 - (dy > 0.6) as i32 as f32 * 1.2));
            }
        }
    });
}

/// Cloth, folded and piled up. It will be something one day.
fn folded(c: &mut Canvas, (x, bottom): (i32, i32)) {
    shadow(c, (x + 1, bottom), (30, 6));
    let pile: [(&Tones, i32, i32, i32, u32); 5] =
        [(&MOSS, 27, 9, 0, 9), (&MUSTARD, 25, 7, 2, 4), (&BERRY, 26, 8, -1, 2), (&CREAM, 23, 5, 1, 1), (&ROSE, 24, 8, -1, 9)];
    let mut low = bottom + 1;
    for (n, (tones, half, high, aside, kind)) in pile.into_iter().enumerate() {
        let upper = n == 4;
        let deep = if upper { 9 } else { 0 };
        piece(c, (x + aside - half - 2, low - high - deep - 2), (half * 2 + 4, high + deep + 4), |c| {
            for (px, py) in grid(half * 2, high + deep) {
                let (sx, sy) = (px + 2, py + 2);
                if py < deep {
                    // The top of the pile, as one sees it from before it.
                    let inset = ((deep - py) / 3).max(0);
                    if (inset..half * 2 - inset).contains(&px) {
                        let hollow = (1.0 - ((px - half) as f32 / 16.0).hypot((py - 5) as f32 / 5.0)).max(0.0);
                        c.set(sx, sy, pick(tones, 3.7 - hollow * 1.6 - ((px + py * 2) % 11 == 0) as i32 as f32));
                    }
                    continue;
                }
                let y = py - deep;
                // Round at the fold on the left, and its layers on the right.
                let bow = ((y as f32 - (high - 1) as f32 / 2.0) / (high as f32 / 2.0)).powi(2);
                if (px as f32) < bow * 3.0 || px as f32 > (half * 2 - 1) as f32 - bow * 1.5 {
                    continue;
                }
                let layer = y % 3 == 2 && px > 5 + (n as i32 * 3) % 4;
                let sag = ((px as f32 / 9.0 + n as f32).sin() * 0.3).abs();
                let dots = kind == 2 && px % 6 == 2 && y % 4 == 1 || kind == 4 && px % 7 < 2;
                let level = 3.0 - y as f32 * 1.6 / high as f32 - layer as i32 as f32 * 0.9 - sag + dots as i32 as f32 * 1.1 - px as f32 * 0.012;
                c.set(sx, sy, pick(tones, level));
            }
        });
        low -= high;
    }
    // Her tape hangs over it.
    for y in 0..34 {
        let tx = x - 15 + ((y as f32) * 0.2).sin() as i32;
        let yy = bottom - 45 + y;
        c.rect(tx - 1, yy, 1, 1, MUSTARD[0]);
        c.rect(tx + 4, yy, 1, 1, MUSTARD[0]);
        c.rect(tx, yy, 4, 1, MUSTARD[if y < 8 { 4 } else { 3 }]);
        if y % 3 == 0 {
            c.rect(tx, yy, if y % 6 == 0 { 3 } else { 2 }, 1, ROOT[1]);
        }
    }
}

// ------------------------------------------------------- the small things

/// What she pinned to the wall, and did not take down again.
pub fn on_the_walls(c: &mut Canvas) {
    // The paper of a sleeve, and a sleeve that is half cut.
    let paper = |c: &mut Canvas, (x, y): (i32, i32), tones: &Tones, dashes: u32| {
        for (dx, dy) in grid(17, 26) {
            if dx > 2 && dy > 2 {
                c.blend(x + dx + 1, y + dy + 2, DEEP, 70);
            }
        }
        piece(c, (x, y), (21, 29), |c| {
            for (px, py) in grid(19, 27) {
                let wide = 8.5 - (py as f32 - 5.0).max(0.0) * 0.16;
                let crown = (((px as f32 - 9.0) / 8.5).powi(2) * 6.0) as i32;
                if (px as f32 - 9.0).abs() > wide || py < crown {
                    continue;
                }
                let inner = (px as f32 - 9.0).abs() > wide - 3.0 && (px as f32 - 9.0).abs() < wide - 1.6 || py == crown + 2 || py == 24;
                let curl = py > 24;
                let color = if inner && (px + py) % 3 > 0 { dashes } else { pick(tones, 3.2 - (px - 9) as f32 * 0.08 - curl as i32 as f32) };
                c.set(px + 1, py + 1, color);
            }
        });
    };
    paper(c, (246, 72), &CREAM, 0xA23D4D);
    paper(c, (263, 78), &MUSTARD, 0x693638);
    for (x, y, tones) in [(251, 76, &BERRY), (262, 77, &MOSS), (269, 82, &BERRY), (279, 84, &CREAM)] {
        pin(c, (x, y), tones);
    }
    // A ribbon from pin to pin above the nest.
    const PINS: [(i32, i32); 5] = [(52, 54), (68, 44), (84, 43), (116, 46), (124, 29)];
    for (n, pair) in PINS[..3].windows(2).enumerate() {
        for k in 0..=40 {
            let t = k as f32 / 40.0;
            let x = pair[0].0 as f32 + (pair[1].0 - pair[0].0) as f32 * t;
            let y = pair[0].1 as f32 + (pair[1].1 - pair[0].1) as f32 * t + (t * PI).sin() * 7.0;
            c.rect(x as i32, y as i32 + 2, 1, 1, ROSE[0]);
            c.rect(x as i32, y as i32, 1, 2, if (k + n) % 9 < 5 { ROSE[3] } else { ROSE[2] });
        }
    }
    for (n, at) in PINS.into_iter().enumerate() {
        pin(c, at, [&MUSTARD, &BERRY, &CREAM, &MOSS, &MUSTARD][n]);
    }
    for (x, y, tones) in [(286, 94, &MUSTARD), (152, 86, &MUSTARD), (204, 40, &CREAM), (212, 34, &BERRY), (320, 104, &ROSE)] {
        pin(c, (x, y), tones);
    }
}

/// What fell down around her chair, and stays there.
pub fn scraps(c: &mut Canvas) {
    let near = [
        (172, 166, 0), (180, 170, 1), (190, 165, 2), (184, 175, 3), (164, 172, 4), (228, 170, 1), (236, 174, 0), (196, 172, 4),
        (244, 168, 3), (176, 160, 2), (138, 160, 1), (132, 166, 3),
    ];
    for (n, (x, y, hue)) in near.into_iter().enumerate() {
        let tones = [&BERRY, &MOSS, &CREAM, &MUSTARD, &BLUE][hue];
        let rows: &[&str] = [&["33..", "3322", ".22."], &[".33", "332", "32."], &["3.33", ".322", "...."]][n % 3];
        c.blend(x + 2, y + 3, DEEP, 90);
        piece(c, (x - 1, y - 1), (6, 5), |c| c.stamp(1, 1, rows, n % 2 == 0, ink(tones, tones)));
    }
    // Ends of thread.
    for (x, y, tones, turn) in [(216, 172, &BERRY, 0.0f32), (156, 168, &MUSTARD, 2.0), (258, 158, &MOSS, 4.0)] {
        for k in 0..26 {
            let t = k as f32 / 25.0;
            let (px, py) = (x as f32 + t * 12.0 + (t * 8.0 + turn).cos() * 3.0, y as f32 + (t * 8.0 + turn).sin() * 2.4);
            c.set(px as i32, py as i32, tones[3]);
        }
    }
    reel(c, (188, 160), &BLUE);
    reel(c, (262, 170), &BERRY);
}

fn reel(c: &mut Canvas, (x, y): (i32, i32), tones: &Tones) {
    c.blend(x + 7, y + 8, DEEP, 110);
    piece(c, (x - 1, y - 1), (10, 11), |c| {
        c.stamp(1, 1, &[".dddddd.", "eeeedddc", ".cccccb.", ".343322.", ".232211.", ".343322.", ".232211.", "ddddcccb", ".cccbbb."], false, ink(tones, &ROOT));
    });
}

/// Things on threads from the roof, and the edge of the burrow towards the one
/// who looks.
pub fn hanging(c: &mut Canvas) {
    const SCISSORS: [&str; 20] = [
        ".bccb..bccb.", "bc..cbbc..cb", "b....bb....b", "bc..cbbc..cb", ".bcccbbcccb.", "...bcccccb..", "....3ccc2...", "....33e22...",
        "....33322...", "....33322...", "....33322...", "....33322...", "....3332....", "....3322....", "....3322....", "....332.....", ".....32.....",
        ".....32.....", ".....3......", "............",
    ];
    for (x, top, long) in [(92, 20, 14), (110, 17, 8)] {
        for y in top..top + long {
            c.set(x, y, CREAM[1]);
        }
    }
    piece(c, (84, 32), (16, 23), |c| c.stamp(2, 2, &SCISSORS, false, ink(&[IRON[2], IRON[3], IRON[4], 0xE6E6F2, 0xFFFFFF], &BERRY)));
    reel(c, (106, 24), &MUSTARD);
}

/// Big and dark at the lower edge.
pub fn close_by() -> Vec<(Canvas, i32, i32)> {
    let mut left = Canvas::new(90, 58);
    wool(&mut left, (30, 30), 23, &MOSS, 8);
    wool(&mut left, (66, 40), 14, &ROSE, 9);
    for p in left.px.iter_mut().filter(|p| **p > 0) {
        *p = 0xFF00_0000 | mix(*p, 0x2A1538, 62);
    }
    // Pins in the padding, where a hand finds them.
    let mut right = Canvas::new(70, 40);
    for (x, y, lean, tones) in [(10, 16, 2, &BERRY), (25, 8, 1, &MUSTARD), (42, 7, -2, &CREAM)] {
        piece(&mut right, (0, 0), (70, 40), |c| {
            c.line((x, y), (x + lean, y + 18), IRON[4]);
        });
        piece(&mut right, (x - 6, y - 6), (13, 13), |c| ball(c, (6.0, 6.0), (4.2, 4.2), tones, 0.0));
    }
    vec![(left, 10, 244), (right, 273, 232)]
}

// ------------------------------------------------------------- what moves

/// Steam over her tea and over the pot, the fire, a reel that swings, and the
/// only moth that is welcome at a tailor's.
pub fn living(ms: u32) -> Vec<(Canvas, i32, i32)> {
    let mut all = vec![fire(ms), swinging(ms), moth(ms)];
    all.extend([(236, 106, 0), (277, 73, 900)].map(|(x, y, late)| steam((x, y), ms + late)));
    all
}

fn steam((x, y): (i32, i32), ms: u32) -> (Canvas, i32, i32) {
    let (w, h) = (11, 20);
    let mut c = Canvas::new(w, h);
    let step = (ms / 220 % 8) as i32;
    for up in 0..h {
        let t = up as f32 / h as f32;
        let bend = ((up - step * 2) as f32 * 0.39).sin() * (0.6 + t * 2.6);
        let px = (5.0 + bend) as i32;
        // It gets thin, and comes in puffs.
        if (up - step * 2).rem_euclid(16) < 11 - up / 3 {
            c.set(px, h - 1 - up, if t < 0.5 { 0xFFF2DA } else { 0xD9B9B4 });
            if up % 2 == 0 && t < 0.6 {
                c.set(px + 1, h - 1 - up, 0xD9B9B4);
            }
        }
    }
    (c, x - 5, y)
}

fn fire(ms: u32) -> (Canvas, i32, i32) {
    let mut c = Canvas::new(13, 10);
    let frame = (ms / 140 % 8) as i32;
    for (x, y) in grid(13, 10) {
        let (dx, dy) = ((x as f32 - 6.0) / 6.2, (y as f32 - 4.5) / 5.0);
        if dx * dx + dy * dy > 1.0 || [2, 6, 9].contains(&x) {
            continue;
        }
        let tongue = 3.4 + (x as f32 * 1.3 + frame as f32 * PI / 4.0).sin() * 1.6 + (x as f32 * 0.7 - frame as f32 * PI / 2.0).cos();
        let up = 9.0 - y as f32;
        c.glow(x, y, pick(&GLOW, 1.0 + (tongue + 2.0 - up) * 0.75));
    }
    (c, 300, 120)
}

fn swinging(ms: u32) -> (Canvas, i32, i32) {
    let mut c = Canvas::new(22, 34);
    let lean = ((ms / 300 % 12) as f32 * TAU / 12.0).sin() * 2.4;
    for y in 0..20 {
        c.set(11 + (lean * y as f32 / 20.0).round() as i32, y, CREAM[1]);
    }
    piece(&mut c, (6 + lean.round() as i32, 20), (10, 11), |c| {
        c.stamp(1, 1, &[".dddddd.", "eeeedddc", ".cccccb.", ".343322.", ".232211.", ".343322.", ".232211.", "ddddcccb", ".cccbbb."], false, ink(&BERRY, &ROOT));
    });
    (c, 237, 50)
}

/// It wears a scarf as well.
fn moth(ms: u32) -> (Canvas, i32, i32) {
    let t = (ms % 9_600) as f32 / 9_600.0 * TAU;
    let (x, y) = (LAMP.0 as f32 + 2.0 + (t * 2.0).sin() * 27.0, LAMP.1 as f32 + 27.0 + (t * 3.0).cos() * 9.0);
    let mut c = Canvas::new(9, 8);
    let rows: [&[&str]; 2] = [&["33...33", "343b343", ".33d33.", "..2e2..", "...1..."], &[".......", "..3b3..", ".33d33.", ".32e23.", "..212.."]];
    c.stamp(1, 1, rows[(ms / 110 % 2) as usize], false, ink(&CREAM, &[ROOT[0], ROOT[1], BERRY[2], BERRY[3], BERRY[2]]));
    c.outline();
    (c, x as i32 - 4, y as i32 + 4)
}
