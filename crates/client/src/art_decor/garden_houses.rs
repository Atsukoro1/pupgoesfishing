//! What has a roof: the well, market stalls, tents and little houses.

use super::garden::{
    BERRY, CREAM, DAISY, GOLD, HOLLOW, Pen, ROSE, SNOW, ball, board, inks, level_off, paint, part, poly, sparks, turned,
};
use crate::art_props::{
    APRICOT, CORAL, FUR, ICE, LILAC, MINT, PLUM, SLATE, Sprite, Tones, cap, pick, roundness, smooth, sprite, tube,
};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::{hash, noise};
use std::f32::consts::{PI, TAU};

/// The sky as it is seen in wells and behind doors, from top to bottom.
const DREAM: Tones = [0x1A1240, 0x3A2378, 0x7A3E9E, 0xD9689C, 0xFFB98E];

/// Rows of round shingles between two edges, given for 0.0 (the top) to 1.0.
fn shingles(c: &mut Canvas, (top, bottom): (i32, i32), tones: &Tones, edges: impl Fn(f32) -> (f32, f32)) {
    for y in top..=bottom {
        let t = (y - top) as f32 / (bottom - top) as f32;
        let (left, right) = edges(t);
        let (row, down) = ((y - top) / 4, (y - top) % 4);
        for x in left.round() as i32..=right.round() as i32 {
            let along = (x + row * 3).rem_euclid(6);
            let gap = along == 0 && down < 3 || down == 3 && (along == 1 || along == 5) || down == 3 && y == bottom;
            let across = (x as f32 - left) / (right - left);
            let odd = hash((x + row * 3).div_euclid(6), row, 680) % 5 == 0;
            let level = 3.7 - across * 1.6 - t * 0.5 - down as f32 * 0.18 - odd as i32 as f32 * 0.6;
            c.set(x, y, pick(tones, if gap { level - 1.3 } else { level }));
        }
    }
}

/// A round window with somebody at home.
fn window(c: &mut Canvas, (x, y): (f32, f32), r: f32) {
    c.ellipse(x, y, r + 1.6, r + 1.6, PLUM[1]);
    for py in (y - r) as i32..=(y + r) as i32 {
        for px in (x - r) as i32..=(x + r) as i32 {
            let (dx, dy) = (px as f32 - x, py as f32 - y);
            if dx * dx + dy * dy <= r * r {
                let bar = dx.abs() < 0.6 || dy.abs() < 0.6;
                c.glow(
                    px,
                    py,
                    if bar {
                        0xB9683F
                    } else if dy < -r * 0.3 {
                        0xFFF4C8
                    } else {
                        0xFFD27A
                    },
                );
            }
        }
    }
}

/// A door with a round top; `x`, `foot` is the middle of its sill.
pub(super) fn door(c: &mut Canvas, (x, foot): (i32, i32), (half, high): (i32, i32), tones: &Tones) {
    let inside = |px: i32, py: i32, grow: i32| {
        let (dx, dy) =
            ((px - x) as f32 / (half + grow) as f32, (py - (foot - high + half)) as f32 / (half + grow) as f32);
        dx.abs() <= 1.0 && py <= foot && (dy >= 0.0 || dx * dx + dy * dy <= 1.0)
    };
    paint(c, |px, py| {
        if inside(px, py, 0) {
            let gap = (px - x + 100) % 4 == 0;
            Some(pick(tones, 2.5 - (px - x) as f32 / half as f32 * 0.6 - gap as i32 as f32))
        } else {
            inside(px, py, 2).then_some(PLUM[1])
        }
    });
    c.glow(x + half - 2, foot - high / 2 + 1, 0xFFE08E);
    c.glow(x + half - 2, foot - high / 2 + 2, 0xFFE08E);
}

pub fn well() -> Sprite {
    let mut c = Canvas::new(52, 72);
    let cx = 25.0;
    for x in [12.0, 38.0] {
        part(&mut c, |c| tube(c, &PLUM, 70, |t| (x, 52.0 - t * 34.0, 1.7)));
    }
    // The ring of stones, and a rim to lean on.
    part(&mut c, |c| {
        for x in 10..=40 {
            let u = (x as f32 - cx) / 15.2;
            let bow = (1.0 - u * u).max(0.0).sqrt();
            for y in 48..=(63.0 + bow * 4.0) as i32 {
                let row = ((y as f32 - bow * 4.0 - 46.0) / 4.0).floor();
                let down = (y as f32 - bow * 4.0 - 46.0).rem_euclid(4.0);
                let along = (u.clamp(-1.0, 1.0).asin() * 3.2 + row * 0.5).rem_euclid(1.0);
                let joint = down < 1.0 || along < 0.13;
                let stone = hash((u.asin() * 3.2 + row * 0.5).floor() as i32, row as i32, 690) % 4;
                let level = 3.7 - (u + 0.4).abs() * 1.7 - stone as f32 * 0.25 - (down > 3.0) as i32 as f32 * 0.4;
                c.set(x, y, if joint { pick(&LILAC, level * 0.4) } else { pick(&CREAM, level) });
            }
        }
    });
    part(&mut c, |c| ball(c, (cx, 48.0), (16.4, 5.4), &CREAM, 1.0));
    paint(&mut c, |x, y| {
        let (dx, dy) = ((x as f32 - cx) / 13.0, (y as f32 - 48.0) / 3.5);
        (dx * dx + dy * dy <= 1.0).then(|| if dy < -0.35 { LILAC[0] } else { HOLLOW })
    });
    // Down there it is always a clear evening.
    for y in 46..52 {
        for x in 13..38 {
            let (dx, dy) = ((x as f32 - cx) / 11.8, (y as f32 - 48.8) / 2.6);
            if dx * dx + dy * dy <= 1.0 {
                let star = hash(x, y, 691) % 13 == 0;
                c.glow(x, y, if star { 0xFFFBE8 } else { pick(&DREAM, 1.2 + dy * 1.4 + bayer(x, y) as f32 / 18.0) });
            }
        }
    }
    // The beam with the rope, a crank and the bucket.
    part(&mut c, |c| {
        board(c, (11, 27), (30, 4), &FUR);
        for x in 21..30 {
            c.rect(x, 26, 1, 6, if x % 2 == 0 { CREAM[3] } else { CREAM[1] });
        }
    });
    part(&mut c, |c| c.stamp(41, 27, &["dd..", ".dd.", "..d.", "..dd", "..ee"], false, inks(&PLUM, &PLUM)));
    c.rect(25, 32, 1, 5, CREAM[3]);
    part(&mut c, |c| {
        c.stamp(21, 36, &["...3.3...", "..3...3..", ".3.....3."], false, inks(&SLATE, &SLATE));
        turned(c, 25.0, (39, 46), &APRICOT, -0.1, |t| 4.6 - t * 1.0);
        c.rect(21, 41, 9, 1, LILAC[2]);
        c.rect(20, 39, 11, 1, APRICOT[4]);
    });
    c.rect(22, 39, 7, 1, 0x86D6E8);
    part(&mut c, |c| shingles(c, (7, 22), &CORAL, |t| (9.0 - t * 6.0, 41.0 + t * 6.0)));
    part(&mut c, |c| board(c, (7, 4), (37, 4), &PLUM));
    // Moss on the roof.
    for (x, wide, long) in [(8, 11, 4), (14, 5, 7), (31, 8, 4)] {
        for dx in 0..wide {
            let round = 1.0 - ((dx * 2 + 1 - wide) as f32 / wide as f32).powi(2);
            let down = (round * long as f32 + hash(x + dx, 0, 693) as f32 / u32::MAX as f32 * 1.6) as i32;
            for y in 0..down {
                c.set(
                    x + dx,
                    8 + y,
                    MINT[if y == 0 {
                        3
                    } else if y == down - 1 {
                        1
                    } else {
                        2
                    }],
                );
            }
        }
    }
    for (x, y) in [(8, 66), (13, 68), (39, 66)] {
        part(&mut c, |c| ball(c, (x as f32, y as f32 - 1.0), (3.4, 2.6), &MINT, 0.3));
    }
    c.stamp(12, 63, &[".4.", "4y4", ".4."], false, inks(&ROSE, &ROSE));
    c.stamp(38, 62, &[".4.", "4y4", ".4."], false, inks(&CREAM, &ROSE));
    level_off(&mut c, 67);
    sprite(c, (25, 67), 0.0, 19)
}

/// Wishes rise from the well.
pub fn wishes(pen: &mut Pen) {
    for n in 0..5 {
        let every = 3400;
        let age = (pen.it.clock as i32 + n * 743) % every;
        let turn = (pen.it.clock as i32 + n * 743) / every;
        let r = hash(n, turn, 692) as i32 & 0xFFFF;
        let t = age as f32 / every as f32;
        let x = r % 19 - 9 + ((age as f32 / 330.0 + n as f32).sin() * 1.6) as i32;
        let up = 20 + (t * 34.0) as i32;
        let color = [0xFFF3C4, 0xFFC2E0, 0xC9E9FF][(r / 32) as usize % 3];
        if t < 0.85 || age / 60 % 2 == 0 {
            pen.glow(x, up, color);
            if t < 0.3 {
                pen.glow(x, up - 1, 0xB06CC8);
            }
        }
    }
}

const FISH: &[&str] = &["...333.....", ".3344332..3", "34k44333232", "33444432232", ".2233322..2", "...222....."];
const TULIP: &[&str] = &["3.4.3", "34432", "24432", ".221.", "..g.."];

/// Open between the counter and the awning, so that whoever sells can be seen.
pub fn stall(look: usize) -> Sprite {
    let mut c = Canvas::new(68, 72);
    let look = look % 4;
    let (stripe, plain, wood): (&Tones, &Tones, &Tones) =
        [(&ICE, &SNOW, &SNOW), (&APRICOT, &CREAM, &FUR), (&ROSE, &CREAM, &MINT), (&PLUM, &LILAC, &PLUM)][look];
    for x in [10, 55] {
        part(&mut c, |c| {
            board(
                c,
                (x, 18),
                (3, 49),
                if look == 0 {
                    &ICE
                } else if look == 2 {
                    &SNOW
                } else {
                    &FUR
                },
            )
        });
    }
    // What hangs from the awning.
    match look {
        0 => {
            for (x, y, tones) in [(17, 24, &CORAL), (23, 25, &GOLD)] {
                c.line((x + 1, 22), (x + 1, y), CREAM[3]);
                part(&mut c, |c| c.stamp(x, y, &[".3.", "3k2", "432", "332", ".2.", "2.2"], false, inks(tones, tones)));
            }
        }
        1 => {
            c.line((51, 22), (51, 25), CREAM[2]);
            part(&mut c, |c| {
                c.stamp(
                    47,
                    25,
                    &[".333.33.", "3...3..2", "3..3.2.2", ".33.22.2", "3.2..2.2", ".22.222."],
                    false,
                    inks(&APRICOT, &APRICOT),
                )
            });
        }
        2 => {}
        _ => {
            for (x, y, tones) in [(15, 26, &CORAL), (22, 24, &GOLD), (45, 24, &ICE), (52, 27, &ROSE)] {
                c.line((x, 20), (x, y), CREAM[2]);
                part(&mut c, |c| ball(c, (x as f32, y as f32 + 4.0), (3.6, 4.0), tones, 0.8));
                for (dx, dy) in
                    [(0, 2), (-1, 3), (0, 3), (1, 3), (-1, 4), (0, 4), (1, 4), (-1, 5), (0, 5), (0, 6), (-2, 4)]
                {
                    c.glow(x + dx, y + dy, if dy < 5 { 0xFFFBE0 } else { tones[3] });
                }
            }
        }
    }
    // Wares stand on the counter.
    match look {
        0 => {
            part(&mut c, |c| board(c, (14, 40), (39, 7), &ICE));
            c.rect(15, 40, 37, 3, SNOW[4]);
            for (x, y, tones, turned) in [
                (16, 36, &CORAL, false),
                (28, 37, &LILAC, false),
                (40, 36, &GOLD, true),
                (22, 40, &ICE, true),
                (35, 41, &CORAL, false),
            ] {
                part(&mut c, |c| c.stamp(x, y, FISH, turned, inks(tones, tones)));
            }
        }
        1 => {
            // Loaves, a basket of long ones, and a bone for the way.
            for (n, x) in [17, 20, 23].into_iter().enumerate() {
                part(&mut c, |c| {
                    tube(c, &APRICOT, 26, |t| (x as f32 + (n as f32 - 1.0) * t * 2.4, 46.0 - t * 14.0, 1.9))
                });
            }
            part(&mut c, |c| {
                for y in 41..48 {
                    for x in 15..27 {
                        c.set(x, y, FUR[if (x / 2 + y / 2) % 2 == 0 { 1 } else { 3 }]);
                    }
                }
            });
            for (x, y, r) in [(33.0, 43.0, 5.4), (42.0, 42.5, 4.6)] {
                part(&mut c, |c| ball(c, (x, y), (r, 4.2), &FUR, -0.2));
                for k in [-2, 0, 2] {
                    c.line((x as i32 + k + 1, y as i32 - 3), (x as i32 + k, y as i32 - 1), CREAM[4]);
                }
            }
            part(&mut c, |c| {
                c.stamp(46, 41, &["33...33", "4433333", "3333332", "32...22"], false, inks(&APRICOT, &APRICOT))
            });
        }
        2 => {
            for (n, x) in [15, 25, 36, 46].into_iter().enumerate() {
                let tones = [&CORAL, &CREAM, &LILAC, &GOLD][n];
                for (dx, dy) in [(-1, 33), (4, 31), (7, 34)] {
                    c.line((x + 4, 42), (x + dx + 1, dy + 3), MINT[2]);
                    let rows = if n == 1 { DAISY } else { TULIP };
                    part(&mut c, |c| c.stamp(x + dx - 1, dy, rows, false, inks(tones, tones)));
                }
                part(&mut c, |c| {
                    turned(c, x as f32 + 4.0, (40, 47), if n % 2 == 0 { &ICE } else { &LILAC }, 0.2, |t| 3.8 - t)
                });
            }
        }
        _ => {
            for (x, high, tones) in [(18, 7, &CREAM), (23, 4, &ROSE), (43, 5, &CREAM), (48, 8, &ICE)] {
                part(&mut c, |c| c.rect(x, 47 - high, 3, high, tones[3]));
                sparks(&mut c, 0xFFE08E, &[(x + 1, 45 - high), (x + 1, 44 - high)]);
                c.glow(x + 1, 43 - high, 0xFFF9DC);
            }
            // A moth that likes the place.
            part(&mut c, |c| c.stamp(32, 41, &["33.33", "3434e", ".343.", ".2.2."], false, inks(&LILAC, &CREAM)));
        }
    }
    part(&mut c, |c| {
        for x in 9..59 {
            let gap = (x - 9) % 7 == 0;
            for y in 49..67 {
                let level = 3.2 - (x - 9) as f32 / 40.0 - (y < 52) as i32 as f32 - gap as i32 as f32;
                c.set(x, y, pick(wood, level + if look == 3 { 0.0 } else { 0.3 }));
            }
        }
    });
    part(&mut c, |c| board(c, (6, 46), (56, 4), if look == 3 { &LILAC } else { &CREAM }));
    match look {
        0 => {
            // Waves along the front.
            for x in 9..59 {
                let crest = 62 + ((x as f32 * 0.55).sin() * 1.6) as i32;
                for y in crest..67 {
                    c.set(x, y, if y == crest { SNOW[4] } else { ICE[2] });
                }
            }
            c.stamp(28, 53, FISH, false, inks(&ICE, &ICE));
        }
        1 => c.stamp(
            29,
            53,
            &[".33.33..", "3333332.", "3333332.", ".33332..", "..332...", "...2...."],
            false,
            inks(&CORAL, &CORAL),
        ),
        2 => {
            for n in 0..8 {
                let y = 52 + (n % 4 - 2i32).pow(2) / 2;
                part(&mut c, |c| {
                    c.stamp(
                        10 + n * 6,
                        54 - y / 26,
                        DAISY,
                        false,
                        inks(&CREAM, if n % 2 == 0 { &CREAM } else { &ROSE }),
                    )
                });
            }
        }
        _ => {
            for n in 0..11 {
                let (x, y) = (12 + hash(n, 0, 700) as i32 % 45, 53 + hash(n, 1, 700) as i32 % 11);
                c.glow(x, y, if n % 3 == 0 { 0xFFF3C4 } else { 0xCDB0EA });
            }
            c.stamp(31, 54, &[".44..", "44...", "44...", "444.4", ".444."], false, inks(&GOLD, &GOLD));
        }
    }
    // The awning: wider in front, with a scalloped hem.
    part(&mut c, |c| {
        paint(c, |x, y| {
            let dx = x as f32 - 33.5;
            let t = (y as f32 - 6.0) / 15.0;
            let wide = 25.0 + t.clamp(0.0, 1.0) * 6.0;
            let place = (dx / wide + 1.0) * 5.0;
            let hem = 21.0 + ((place.fract() - 0.5) * PI).cos() * 4.0;
            if t < 0.0 || dx.abs() > wide || y as f32 > hem {
                return None;
            }
            let tones = if place as i32 % 2 == 0 { stripe } else { plain };
            let fold = if y >= 21 { -0.9 } else { 0.0 };
            Some(pick(tones, 3.6 - t * 0.7 - dx / 34.0 + fold + (y == 6) as i32 as f32))
        })
    });
    // What is sold here, for those who cannot read.
    match look {
        0 => part(&mut c, |c| c.stamp(28, 2, FISH, false, inks(&CORAL, &CORAL))),
        1 => part(&mut c, |c| {
            c.stamp(
                28,
                1,
                &["..33333..", ".3443442.", "344344332", "333333322", "2.22222.1"],
                false,
                inks(&APRICOT, &APRICOT),
            )
        }),
        2 => part(&mut c, |c| {
            c.stamp(
                29,
                1,
                &["..33.33..", ".3343443.", "33.4y4.33", ".3343443.", "..33.33.."],
                false,
                inks(&ROSE, &ROSE),
            )
        }),
        _ => {
            part(&mut c, |c| {
                c.stamp(
                    29,
                    1,
                    &["...4...", "..444..", "4444443", ".44443.", ".44.43.", ".4...3."],
                    false,
                    inks(&GOLD, &GOLD),
                )
            });
            sparks(
                &mut c,
                0xFFF9DC,
                &[(32, 2), (31, 3), (32, 3), (33, 3), (30, 4), (31, 4), (32, 4), (33, 4), (34, 4)],
            );
        }
    }
    level_off(&mut c, 67);
    sprite(c, (33, 67), 0.0, 28)
}

/// The best fish flaps its tail, bread steams, a butterfly visits the flowers
/// and lanterns flicker.
pub fn wares(pen: &mut Pen, look: usize) {
    let t = pen.it.clock as f32 / 1000.0;
    match look % 4 {
        0 => {
            if pen.since(2900) < 420 && pen.since(140) < 70 {
                pen.stamp(-8, 31, &["4", "3", "2"], inks(&CORAL, &CORAL));
                pen.set(-7, 32, CORAL[4]);
            }
        }
        1 => {
            for n in 0..3 {
                let rise = (t * 0.45 + n as f32 / 3.0).fract();
                let x = (rise * 9.0 + n as f32 * 2.0).sin() * 1.6 + n as f32 * 4.0 - 1.0;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1)] {
                    pen.blend(x as i32 + dx, 29 + dy + (rise * 12.0) as i32, 0xFFF8EA, ((1.0 - rise) * 150.0) as i32);
                }
            }
        }
        2 => {
            let (x, up) = ((t * 0.7).sin() * 17.0, 40.0 + (t * 1.9).sin() * 4.0);
            let open = pen.since(260) < 150;
            let rows: &[&str] = if open { &["3.3", "4k4", "3.3"] } else { &[".3.", ".k.", ".3."] };
            pen.stamp(x as i32 - 1, up as i32, rows, inks(&GOLD, &GOLD));
        }
        _ => {
            for (n, x) in [-14, -9, 11, 16].into_iter().enumerate() {
                let high = [7, 4, 5, 8][n];
                let tall = 1 + (hash(pen.it.clock as i32 / 110, n as i32, 701) % 3) as i32;
                for k in 0..tall {
                    pen.glow(x, 23 + high + k, if k == 0 { 0xFFD257 } else { 0xFFF6C8 });
                }
            }
        }
    }
}

/// What is behind the flaps of a tent: a warm light, a rug and a pillow.
fn cosy(
    c: &mut Canvas,
    (left, right): (i32, i32),
    (top, foot): (i32, i32),
    inside: impl Fn(i32, i32) -> bool,
    rug: &Tones,
) {
    for y in top..=foot {
        for x in left..=right {
            if !inside(x, y) {
                continue;
            }
            let (dx, dy) = ((x - (left + right) / 2) as f32 / 14.0, (y - foot + 9) as f32 / 26.0);
            let near = 1.0 - (dx * dx + dy * dy).sqrt();
            let floor = y > foot - 5;
            if floor {
                c.glow(x, y, pick(rug, 2.2 + near * 1.6 - ((x + y) % 5 == 0) as i32 as f32));
            } else {
                c.glow(
                    x,
                    y,
                    pick(&[0x7A3350, 0xB4524E, 0xE58A4C, 0xFFBF66, 0xFFE49C], near * 4.6 + bayer(x, y) as f32 / 26.0),
                );
            }
        }
    }
}

pub fn tent(look: usize) -> Sprite {
    let mut c = Canvas::new(70, 66);
    let foot = 61;
    match look % 4 {
        0 => {
            // Two sheets over a rope, with a flag.
            part(&mut c, |c| c.rect(34, 1, 2, 14, CREAM[3]));
            part(&mut c, |c| {
                c.stamp(36, 1, &["3322...", "333322.", "3333322", "22221..", "11....."], false, inks(&GOLD, &GOLD))
            });
            for side in [-1, 1] {
                let peg = 35 + side * 31;
                c.line((35 + side * 8, 26), (peg, foot - 3), CREAM[3]);
                part(&mut c, |c| c.rect(peg - 1, foot - 4, 2, 5, PLUM[2]));
            }
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let t = (y as f32 - 12.0) / 49.0;
                    let dx = x as f32 - 34.5;
                    let half = (t + (t * PI).sin() * -0.05) * 26.0 + 1.0;
                    if !(0.0..=1.0).contains(&t) || dx.abs() > half {
                        return None;
                    }
                    let stripe = ((dx / half + 1.0) * 4.5) as i32 % 2 == 0;
                    let level = 3.5 - dx / 26.0 * 0.9 - t * 0.6 + (dx.abs() > half - 2.0) as i32 as f32 * 0.6;
                    Some(pick(if stripe { &CORAL } else { &CREAM }, level))
                })
            });
            let open = |x: i32, y: i32, grow: f32| {
                let t = (y as f32 - 27.0) / 34.0;
                t >= 0.0 && y <= foot && (x as f32 - 34.5).abs() <= t.powf(0.75) * 11.0 + grow
            };
            // Flaps, folded to both sides.
            part(&mut c, |c| paint(c, |x, y| open(x, y, 3.6).then(|| pick(&CREAM, if x < 34 { 3.4 } else { 2.0 }))));
            paint(&mut c, |x, y| open(x, y, 1.0).then_some(PLUM[1]));
            cosy(&mut c, (23, 46), (27, foot), |x, y| open(x, y, 0.0), &LILAC);
            part(&mut c, |c| ball(c, (39.0, 56.0), (4.6, 2.6), &ICE, 0.4));
            sparks(&mut c, 0xFFF9DC, &[(34, 36), (35, 36), (34, 37), (35, 37), (34, 38), (35, 38)]);
            c.rect(34, 34, 2, 2, PLUM[1]);
        }
        1 => {
            // The night itself, stretched over hoops.
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let (dx, dy) = ((x as f32 - 34.5) / 28.0, (y as f32 - 61.0) / 45.0);
                    let far = dx.abs().powf(2.2) + dy.abs().powf(2.1);
                    if far > 1.0 || y > foot {
                        return None;
                    }
                    let turn = dx / (1.0 - dy * dy).max(0.05).sqrt();
                    let seam = [-0.62, 0.0, 0.62].iter().any(|s| (turn - s).abs() < 0.035) && dy < -0.1;
                    let level =
                        2.7 - dx * 1.5 - dy * 0.9 + (noise(x, y, 9, 710) - 0.5) * 1.6 + bayer(x, y) as f32 / 26.0 - 0.7;
                    Some(if seam { ICE[3] } else { pick(&[0x2C2768, 0x3F3A8C, 0x5A52B0, 0x7C73CE, 0xA79CE8], level) })
                })
            });
            for n in 0..34 {
                let (x, y) = (8 + hash(n, 0, 711) as i32 % 54, 18 + hash(n, 1, 711) as i32 % 40);
                if c.solid(x, y) && c.solid(x - 3, y) && c.solid(x + 3, y) && c.solid(x, y - 3) {
                    c.glow(x, y, 0xFFF8DC);
                    if n % 6 == 0 {
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                            c.glow(x + dx, y + dy, 0xC6BCFF);
                        }
                    }
                }
            }
            let round = |x: i32, y: i32, grow: f32| {
                let (dx, dy) = ((x as f32 - 34.5) / (10.5 + grow), (y as f32 - 46.0) / (12.0 + grow));
                y <= foot && dx.abs() <= 1.0 && (dy > 0.0 || dx * dx + dy * dy <= 1.0)
            };
            part(&mut c, |c| paint(c, |x, y| round(x, y, 2.6).then(|| pick(&GOLD, if x < 34 { 3.6 } else { 2.4 }))));
            paint(&mut c, |x, y| round(x, y, 1.0).then_some(PLUM[0]));
            cosy(&mut c, (24, 45), (34, foot), |x, y| round(x, y, 0.0), &ROSE);
            part(&mut c, |c| ball(c, (30.0, 56.0), (4.6, 2.6), &MINT, 0.4));
            // A moon on the top.
            part(&mut c, |c| {
                c.stamp(
                    31,
                    8,
                    &[".444...", "444....", "443....", "443...4", "4443.43", ".44443.", "..333.."],
                    false,
                    inks(&GOLD, &GOLD),
                )
            });
            for (x, y) in [(32, 9), (33, 9), (32, 10), (32, 11), (32, 12), (33, 13), (34, 13)] {
                c.glow(x, y, 0xFFF3BE);
            }
        }
        2 => {
            // A fish so big that three pups can sleep in its mouth.
            for side in [-1, 1] {
                part(&mut c, |c| {
                    poly(
                        c,
                        &[
                            (34.5 + side as f32 * 22.0, 44.0),
                            (34.5 + side as f32 * 34.0, 36.0),
                            (34.5 + side as f32 * 32.0, 47.0),
                            (34.5 + side as f32 * 34.0, 57.0),
                            (34.5 + side as f32 * 23.0, 55.0),
                        ],
                        |_, y| {
                            CORAL[if y % 4 == 0 {
                                1
                            } else if side < 0 {
                                3
                            } else {
                                2
                            }]
                        },
                    )
                });
            }
            part(&mut c, |c| {
                poly(c, &[(24.0, 20.0), (29.0, 6.0), (35.0, 9.0), (42.0, 5.0), (46.0, 20.0)], |x, _| {
                    CORAL[if x % 4 == 0 {
                        1
                    } else if x < 36 {
                        3
                    } else {
                        2
                    }]
                })
            });
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let (dx, dy) = ((x as f32 - 34.5) / 26.0, (y as f32 - 58.0) / 44.0);
                    if dx.abs().powf(2.3) + dy.abs().powf(2.3) > 1.0 || y > foot {
                        return None;
                    }
                    let scale = (x + (y / 4 % 2) * 3).rem_euclid(6);
                    let line = (scale == 0 && y % 4 < 3) || (y % 4 == 3 && (scale == 1 || scale == 5));
                    let patch = noise(x, y, 15, 714) > 0.53;
                    let level = 3.6 - dx * 1.3 - (dy + 0.5) * 0.9 - line as i32 as f32 * 0.8;
                    Some(pick(if patch { &CORAL } else { &CREAM }, level - patch as i32 as f32 * 0.4))
                })
            });
            for x in [20.0, 49.0] {
                part(&mut c, |c| {
                    c.ellipse(x, 28.0, 5.4, 5.4, SNOW[4]);
                    c.ellipse(x + (34.5 - x) * 0.05, 28.6, 3.4, 3.6, HOLLOW);
                });
                c.rect(x as i32 - 2, 26, 2, 2, 0xFFFFFF);
            }
            let mouth = |x: i32, y: i32, grow: f32| {
                let (dx, dy) = ((x as f32 - 34.5) / (11.5 + grow), (y as f32 - 49.0) / (11.0 + grow));
                y <= foot && dx.abs() <= 1.0 && (dy > 0.0 || dx * dx + dy * dy <= 1.0)
            };
            part(&mut c, |c| paint(c, |x, y| mouth(x, y, 3.0).then(|| pick(&CORAL, if x < 34 { 3.2 } else { 1.9 }))));
            paint(&mut c, |x, y| mouth(x, y, 1.0).then_some(PLUM[1]));
            cosy(&mut c, (23, 46), (38, foot), |x, y| mouth(x, y, 0.0), &MINT);
            part(&mut c, |c| ball(c, (39.0, 56.0), (4.6, 2.6), &GOLD, 0.4));
        }
        _ => {
            // Poles, a leaf sewn to a leaf, and lights along the seam.
            for (from, to) in [((28.0, 20.0), (40.0, 4.0)), ((42.0, 20.0), (30.0, 3.4)), ((35.0, 18.0), (36.0, 2.6))] {
                part(&mut c, |c| {
                    tube(c, &FUR, 40, |t| (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t, 1.1))
                });
            }
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let t = (y as f32 - 13.0) / 48.0;
                    let dx = x as f32 - 34.5;
                    let half = 3.0 + t * 23.0 + (t * PI).sin() * 1.5;
                    if !(0.0..=1.0).contains(&t) || dx.abs() > half {
                        return None;
                    }
                    let across = dx / half;
                    // Every leaf has a middle rib with veins.
                    let leaf = (across + 1.0) * 1.5;
                    let (n, u) = (leaf as i32, leaf.fract() - 0.5);
                    let vein = u.abs() < 0.05 || ((y as f32 + u.abs() * half * 1.1) % 7.0 < 1.0 && u.abs() < 0.42);
                    let level =
                        3.4 - across * 0.9 - t * 0.4 - (u.abs() > 0.46) as i32 as f32 * 1.6 - vein as i32 as f32 * 0.8;
                    Some(pick(&MINT, level - (n == 1) as i32 as f32 * 0.2))
                })
            });
            let open = |x: i32, y: i32, grow: f32| {
                let t = (y as f32 - 30.0) / 31.0;
                t >= 0.0 && y <= foot && (x as f32 - 34.5).abs() <= t.powf(0.6) * 10.0 + grow
            };
            part(&mut c, |c| paint(c, |x, y| open(x, y, 2.8).then(|| pick(&APRICOT, if x < 34 { 3.2 } else { 2.0 }))));
            paint(&mut c, |x, y| open(x, y, 1.0).then_some(PLUM[1]));
            cosy(&mut c, (24, 45), (30, foot), |x, y| open(x, y, 0.0), &CORAL);
            part(&mut c, |c| ball(c, (30.0, 56.0), (4.6, 2.6), &LILAC, 0.4));
            for n in 0..9 {
                let u = n as f32 / 8.0 * 2.0 - 1.0;
                let (x, y) = (34.5 + u * 13.0, 24.0 + (1.0 - u * u) * 3.6);
                c.set(x as i32, y as i32 - 1, PLUM[1]);
                sparks(
                    &mut c,
                    [0xFFE9A8, 0xFFC2D6, 0xC9F7FF][n % 3],
                    &[(x as i32, y as i32), (x as i32, y as i32 + 1)],
                );
            }
        }
    }
    level_off(&mut c, foot);
    sprite(c, (34, foot), 0.0, 27)
}

/// Where smoke leaves the houses: from the foot to the right and up.
const CHIMNEYS: [(i32, i32); 4] = [(-32, 48), (19, 78), (14, 67), (18, 69)];

pub fn hut(look: usize) -> Sprite {
    let mut c = Canvas::new(90, 92);
    let foot = 87;
    match look % 4 {
        0 => teapot(&mut c),
        1 => toadstool(&mut c),
        2 => shell(&mut c),
        _ => hull(&mut c),
    }
    level_off(&mut c, foot);
    sprite(c, (44, foot), 0.0, 34)
}

pub(super) fn chimney(c: &mut Canvas, x: i32, (top, bottom): (i32, i32), tones: &Tones) {
    part(c, |c| {
        for y in top..bottom {
            for px in x - 3..=x + 3 {
                let joint = (y - top) % 4 == 3 || (px + (y - top) / 4 * 2) % 5 == 0;
                c.set(px, y, pick(tones, 3.0 - (px - x) as f32 * 0.35 - joint as i32 as f32));
            }
        }
    });
    part(c, |c| board(c, (x - 4, top - 2), (9, 3), tones));
}

/// A step in front of a door, and flowers beside it.
fn step(c: &mut Canvas, x: i32, foot: i32) {
    part(c, |c| board(c, (x - 9, foot - 2), (19, 3), &CREAM));
}

fn teapot(c: &mut Canvas) {
    // The handle, then the spout, from which it steams.
    part(c, |c| {
        tube(c, &ROSE, 200, |t| {
            let a = -PI * 0.55 + t * PI * 1.1;
            (68.0 + a.cos() * 15.0, 58.0 + a.sin() * 15.0, 2.9)
        })
    });
    part(c, |c| {
        tube(c, &CREAM, 160, |t| (24.0 - smooth(t) * 11.0, 68.0 - t * 27.0 + (t * PI).sin() * 3.0, 6.4 - t * 3.0))
    });
    part(c, |c| c.ellipse(12.6, 40.6, 4.4, 2.0, ROSE[2]));
    c.ellipse(12.6, 40.6, 2.8, 1.0, HOLLOW);
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x as f32 - 45.0) / 27.0, (y as f32 - 63.0) / 24.6);
            if dx * dx + dy.abs().powf(2.3) > 1.0 {
                return None;
            }
            // A painted band runs around the belly.
            let bow = dy + (1.0 - dx * dx).sqrt() * 0.14;
            let band = (-0.62..-0.42).contains(&bow);
            let line = (-0.66..-0.62).contains(&bow) || (-0.42..-0.38).contains(&bow);
            let level = roundness(dx, dy) + 0.5;
            Some(if line {
                pick(&GOLD, level)
            } else if band {
                pick(&ROSE, level - 0.2)
            } else {
                pick(&CREAM, level)
            })
        })
    });
    for n in 0..7 {
        let u = (n as f32 - 3.0) / 3.4;
        let (x, y) = (45.0 + u * 24.0, 53.6 - (1.0 - u * u).max(0.0).sqrt() * 3.4 + 0.4);
        c.stamp(x as i32 - 1, y as i32 - 2, &["4.4", ".4.", "4.4"], false, inks(&CREAM, &CREAM));
    }
    // The lid is the roof; its knob is a strawberry.
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x as f32 - 45.0) / 19.0, (y as f32 - 42.0) / 15.0);
            (dx * dx + dy * dy <= 1.0 && y <= 42).then(|| {
                let dot = (x + 3 * (y / 6 % 2)) % 8 < 2 && y % 6 < 2;
                if dot { CREAM[4] } else { pick(&ROSE, roundness(dx, dy)) }
            })
        })
    });
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x as f32 - 45.0) / 21.0, (y as f32 - 41.0) / 3.4);
            (dx * dx + dy * dy <= 1.0 && y > 40).then(|| pick(&GOLD, 3.4 - dx * 1.2))
        })
    });
    part(c, |c| {
        ball(c, (45.0, 23.0), (4.8, 5.2), &BERRY, 0.3);
        for (x, y) in [(43, 21), (47, 23), (44, 25)] {
            c.set(x, y, GOLD[4]);
        }
    });
    part(c, |c| c.stamp(41, 16, &["..3...3..", ".33232332", "...323..."], false, inks(&MINT, &MINT)));
    window(c, (28.0, 67.0), 4.6);
    window(c, (62.0, 67.0), 4.6);
    door(c, (45, 85), (6, 19), &ICE);
    step(c, 45, 87);
    // A tea bag has been forgotten on its string.
    c.line((56, 41), (59, 49), CREAM[4]);
    part(c, |c| c.stamp(57, 49, &["44444", "4p3p4", "4ppp3", "44p43", "33333"], false, inks(&CREAM, &CREAM)));
}

fn toadstool(c: &mut Canvas) {
    chimney(c, 63, (11, 40), &PLUM);
    // The stem is the house.
    part(c, |c| {
        turned(c, 44.5, (44, 87), &CREAM, 0.2, |t| 17.0 + (t - 0.15).max(0.0).powi(2) * 9.0);
        for y in 50..87 {
            for x in 24..66 {
                if c.solid(x, y)
                    && (x * 3 + (noise(x, y, 11, 720) * 14.0) as i32) % 17 == 0
                    && hash(x, y / 4, 721) % 3 > 0
                {
                    c.set(x, y, CREAM[1]);
                }
            }
        }
    });
    part(c, |c| cap(c, 44.5, 46.0, 37.0, 33.0, 2.1, &BERRY, 0xFFE9B8));
    // Little ones have grown beside it.
    part(c, |c| tube(c, &CREAM, 30, |t| (70.0 + t, 87.0 - t * 11.0, 2.0)));
    part(c, |c| cap(c, 71.0, 76.0, 7.0, 7.5, 1.7, &BERRY, 0xFFE9B8));
    window(c, (33.4, 63.0), 3.4);
    window(c, (56.6, 63.0), 3.4);
    // One more under the hat, for who sleeps upstairs.
    window(c, (45.0, 28.0), 4.0);
    door(c, (45, 85), (6, 19), &MINT);
    step(c, 45, 87);
    c.stamp(42, 56, &["1.1.1.1", ".......", "..111..", ".11111.", ".11.11."], false, inks(&CORAL, &CORAL));
    for (n, y) in [84, 80, 76].into_iter().enumerate() {
        part(c, |c| {
            ball(c, (25.0 + n as f32 * 1.6, y as f32 + 1.0), (4.0 - n as f32 * 0.8, 3.0 - n as f32 * 0.4), &MINT, 0.2)
        });
    }
}

fn shell(c: &mut Canvas) {
    chimney(c, 58, (22, 50), &CORAL);
    // A spiral that grows by the same share with every turn.
    let (cx, cy) = (49.0, 58.0);
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = (x as f32 - cx, (y as f32 - cy) * 1.02);
            let far = (dx * dx + dy * dy).sqrt().max(0.6);
            let turn = (dy.atan2(dx) / TAU + 0.24).rem_euclid(1.0);
            // The rim of the outermost turn, from the mouth backwards.
            let rim = |t: f32| 35.0 * 0.52f32.powf(1.0 - t);
            if far > rim(turn) || y > 87 {
                return None;
            }
            let depth = (rim(turn) / far).ln() / (1.0f32 / 0.52).ln();
            let (ring, down) = (depth.floor(), depth.fract());
            let along = turn - ring;
            let rib = (along * 15.0).rem_euclid(1.0);
            let light = (-dx * 0.5 - dy * 0.75) / 30.0;
            let level = 3.0 + light * 1.5 - (down - 0.35).abs() * 1.9 + if rib < 0.2 { -0.9 } else { 0.3 }
                - (down > 0.93) as i32 as f32 * 1.6;
            let tones = if (along * 15.0).floor() as i32 % 2 == 0 { &CREAM } else { &LILAC };
            Some(pick(tones, level))
        })
    });
    // The mouth of the shell with its rosy lip.
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x as f32 - 27.0) / 17.0, (y as f32 - 70.0) / 21.0);
            (dx * dx + dy * dy <= 1.0 && y <= 87).then(|| pick(&ROSE, roundness(dx, dy) + 0.6))
        })
    });
    door(c, (27, 85), (7, 22), &GOLD);
    window(c, (27.0, 58.0), 2.4);
    window(c, (49.0, 58.0), 4.4);
    window(c, (60.0, 77.0), 4.0);
    step(c, 27, 87);
    // Pearls lie about, and a starfish holds on.
    for (x, y, r) in [(83.0, 85.0, 2.6), (75.0, 86.0, 1.9)] {
        part(c, |c| ball(c, (x, y), (r, r), &SNOW, 0.4));
    }
    part(c, |c| {
        c.stamp(
            68,
            60,
            &["...3...", "...3...", "3334332", ".33432.", "..332..", ".33.22.", ".3...2."],
            false,
            inks(&CORAL, &CORAL),
        )
    });
}

fn hull(c: &mut Canvas) {
    chimney(c, 62, (20, 46), &PLUM);
    // Short walls carry the boat.
    part(c, |c| {
        for x in 14..=76 {
            for y in 58..=87 {
                let gap = (x - 14) % 6 == 0;
                c.set(
                    x,
                    y,
                    pick(&FUR, 3.3 - (x - 14) as f32 / 46.0 - gap as i32 as f32 - (y < 64) as i32 as f32 * 1.2),
                );
            }
        }
    });
    part(c, |c| {
        paint(c, |x, y| {
            let dx = (x as f32 - 44.0) / 41.0;
            // The bow on the left is drawn up more than the stern.
            let top = 26.0 + dx.abs().powf(2.6) * 34.0 - (-dx - 0.62).max(0.0) * 22.0;
            let bottom = 62.0 - (-dx - 0.5).max(0.0) * 14.0;
            let fy = y as f32;
            if dx.abs() > 1.0 || fy < top || fy > bottom {
                return None;
            }
            let t = (fy - top) / (bottom - top);
            let plank = (t * 5.0).fract();
            let nail = (x + (t * 5.0) as i32 * 5) % 13 == 0 && (0.35..0.65).contains(&plank);
            // White below the line where the water was, or rather above it now.
            let tones = if t < 0.36 { &CREAM } else { &ICE };
            let line = (0.36..0.42).contains(&t);
            let level = 3.8 - t * 1.0 - dx * 0.8 - (plank < 0.16) as i32 as f32 * 1.2 - nail as i32 as f32;
            Some(if line { pick(&CORAL, level) } else { pick(tones, level) })
        })
    });
    // The keel runs along the ridge.
    part(c, |c| {
        tube(c, &FUR, 200, |t| {
            let dx = t * 1.7 - 0.86;
            (44.0 + dx * 41.0, 25.0 + dx.abs().powf(2.6) * 34.0 - (-dx - 0.62).max(0.0) * 22.0, 1.7)
        })
    });
    // A patch, and her name.
    part(c, |c| {
        c.rect(19, 43, 8, 7, APRICOT[3]);
        for (x, y) in [(20, 44), (25, 44), (20, 48), (25, 48)] {
            c.set(x, y, APRICOT[0]);
        }
    });
    window(c, (25.0, 73.0), 4.4);
    window(c, (64.0, 73.0), 4.4);
    door(c, (44, 85), (6, 20), &CORAL);
    step(c, 44, 87);
    // A lifebelt.
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = (x as f32 - 44.0, y as f32 - 51.5);
            let far = (dx * dx + dy * dy).sqrt();
            (2.4..=5.6)
                .contains(&far)
                .then(|| if (dx.abs() - dy.abs()).abs() < 1.6 { SNOW[4] } else { CORAL[2 + (dy < 0.0) as usize] })
        })
    });
}

/// Smoke from the chimney, or steam from the spout.
pub fn smoke(pen: &mut Pen, look: usize) {
    let (x, up) = CHIMNEYS[look % 4];
    for n in 0..5 {
        let every = 5200.0;
        let t = ((pen.it.clock as f32 + n as f32 * every / 5.0) % every) / every;
        let (cx, cy) = (x as f32 + t * 9.0 + (t * 7.0 + n as f32).sin() * 2.0, up as f32 + t * 25.0);
        let r = 1.4 + t * 2.6;
        for dy in -(r as i32)..=r as i32 {
            for dx in -(r as i32)..=r as i32 {
                if ((dx * dx + dy * dy) as f32) <= r * r {
                    pen.blend(cx as i32 + dx, cy as i32 + dy, 0xFBE9F2, ((1.0 - t) * 130.0) as i32);
                }
            }
        }
    }
}
