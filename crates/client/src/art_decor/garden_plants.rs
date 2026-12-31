//! Flower beds, plants in pots, pumpkins and arches of flowers.

use super::garden::{BERRY, CREAM, DAISY, GOLD, ROSE, SNOW, ball, inks, level_off, paint, part, sparks, turned};
use crate::art_props::{
    APRICOT, BONE, CORAL, ICE, LILAC, MINT, PLUM, Sprite, Tones, clouds, pick, prism, roundness, sprite, tube,
};
use crate::canvas::Canvas;
use pup_shared::map::hash;
use std::f32::consts::{PI, TAU};

/// The head of a flower, and the tones it is drawn with.
struct Bloom {
    rows: &'static [&'static str],
    tones: [&'static Tones; 2],
}

const TULIP: &[&str] = &["3.4.3", "34432", "34432", "23321", ".221."];
const LAVENDER: &[&str] = &["..4..", ".43..", "..32.", ".43..", "..42.", ".33..", "..32.", ".22..", "..21."];
const SUNFLOWER: &[&str] = &[
    "..4.4.3..",
    ".4433433.",
    "443aaa332",
    ".3abbba3.",
    "44abbba32",
    ".3abbba2.",
    "332aaa221",
    ".2322321.",
    "..2.2.1..",
];
const BELL: &[&str] = &[".34.", "3443", "2342", "3.4.", "...."];
/// The print of a paw on a round flower.
const PAW: &[&str] = &["..222..", ".24242.", "2422242", "2224222", "1244421", ".14441.", "..111.."];
const ROSEBUD: &[&str] = &[".343.", "34232", "42342", "23321", ".211."];

fn stem(c: &mut Canvas, from: (i32, i32), to: (i32, i32)) {
    c.line(from, to, MINT[1]);
    c.line((from.0 + 1, from.1), (to.0 + 1, to.1 + 2), MINT[0]);
}

/// Low, so that pups can walk through it.
pub fn flower_bed(look: usize) -> Sprite {
    let mut c = Canvas::new(34, 29);
    let blooms = [
        Bloom { rows: TULIP, tones: [&CORAL, &CORAL] },
        Bloom { rows: DAISY, tones: [&CREAM, &CREAM] },
        Bloom { rows: LAVENDER, tones: [&LILAC, &LILAC] },
        Bloom { rows: SUNFLOWER, tones: [&GOLD, &PLUM] },
        Bloom { rows: BELL, tones: [&ICE, &ICE] },
        Bloom { rows: PAW, tones: [&ROSE, &ROSE] },
    ];
    let bloom = &blooms[look % 6];
    // Soil, dark and freshly raked.
    for y in 13..27 {
        for x in 0..34 {
            let (dx, dy) = ((x as f32 - 16.5) / 13.0, (y as f32 - 19.5) / 4.6);
            if dx * dx + dy * dy <= 1.0 {
                let crumb = hash(x, y, 610) % 7 == 0;
                c.set(x, y, pick(&PLUM, 1.9 - dy * 0.9 - dx * 0.4 + crumb as i32 as f32));
            }
        }
    }
    let (wide, high) = (bloom.rows[0].len() as i32, bloom.rows.len() as i32);
    let places: &[(i32, i32)] = match look % 6 {
        2 => &[(5, 9), (12, 5), (20, 6), (28, 8), (8, 12), (16, 11), (24, 13)],
        3 => &[(11, 6), (23, 5), (17, 11), (6, 12), (28, 12)],
        4 => &[(7, 8), (16, 4), (26, 7), (11, 12), (21, 12)],
        _ => &[(7, 8), (14, 4), (21, 5), (28, 8), (10, 13), (17, 11), (24, 13)],
    };
    for &(x, y) in places {
        let root = 16 + (x - 16) * 5 / 6;
        stem(&mut c, (x, y + 2), (root, 21));
        // A leaf on every stem.
        let side = if x < 16 { -1 } else { 1 };
        c.line((root, 20), (root + side * 3, 17), MINT[2]);
        c.set(root + side * 3, 16, MINT[3]);
    }
    let head = |c: &mut Canvas, (x, y): (i32, i32), n: usize| {
        let ink = inks(bloom.tones[0], bloom.tones[1]);
        c.stamp(x - wide / 2, y - high / 2, bloom.rows, n % 2 == 1, ink);
    };
    let edging = |c: &mut Canvas| {
        for n in 0..9 {
            let a = PI * (n as f32 + 0.5) / 9.0;
            let (x, y) = (16.5 + a.cos() * 13.2, 20.6 + a.sin() * 4.2);
            part(c, |c| match look % 6 {
                0 => ball(c, (x, y), (2.4, 1.9), &CREAM, 0.0),
                1 => {
                    // Biscuits stand in the soil, and somebody has tasted one.
                    let rows: &[&str] =
                        if n == 6 { &["....", ".22.", ".32.", "2332"] } else { &["3.3.", "3332", ".32.", "2332"] };
                    c.stamp(x as i32 - 2, y as i32 - 3, rows, false, inks(&APRICOT, &APRICOT));
                }
                2 => ball(c, (x, y), (2.3, 2.0), if n % 2 == 0 { &ICE } else { &LILAC }, 0.3),
                3 => {
                    c.stamp(x as i32 - 2, y as i32 - 1, &["3232", "2323", "1212"], n % 2 == 0, inks(&APRICOT, &APRICOT))
                }
                4 => prism(c, (x, y + 1.0), (x - 16.0) * 0.03, 5.0, 1.6, &ICE, 0xE4FFFF),
                _ => ball(c, (x, y), (2.2, 1.9), if n % 2 == 0 { &SNOW } else { &ROSE }, 0.0),
            });
        }
    };
    for (n, &place) in places.iter().enumerate() {
        part(&mut c, |c| head(c, place, n));
    }
    edging(&mut c);
    sprite(c, (16, 26), 0.7, 0)
}

/// A pot from row 25 on; its rim is a little wider.
fn clay(c: &mut Canvas, tones: &Tones, half: (f32, f32)) {
    part(c, |c| turned(c, 14.5, (28, 37), tones, 0.0, |t| half.0 + (half.1 - half.0) * t));
    part(c, |c| turned(c, 14.5, (25, 27), tones, 0.7, |_| half.0 + 1.3));
}

pub fn pot(look: usize) -> Sprite {
    let mut c = Canvas::new(30, 43);
    match look % 6 {
        0 => {
            // A round cactus that dozes in the sun.
            part(&mut c, |c| ball(c, (21.5, 15.5), (3.2, 4.0), &MINT, 0.0));
            part(&mut c, |c| {
                ball(c, (14.0, 17.0), (7.0, 9.6), &MINT, 0.2);
                for x in [10, 14, 18] {
                    for y in (9 + (x - 14i32).abs() / 2..25).filter(|y| y % 3 != 0) {
                        c.set(x, y, MINT[1]);
                        if y % 3 == 1 {
                            c.set(x - 1, y, CREAM[4]);
                        }
                    }
                }
            });
            part(&mut c, |c| c.stamp(11, 4, &[".3.4.3.", "3434343", ".34y43.", "..232.."], false, inks(&ROSE, &ROSE)));
            clay(&mut c, &CORAL, (6.0, 4.6));
            c.stamp(10, 31, &["k.k...k.k", ".k..k..k.", "p...k...p"], false, inks(&CORAL, &CORAL));
        }
        1 => {
            // Clouds grow out of a cup of tea.
            tube(&mut c, &PLUM, 40, |t| (14.5 + (t * PI).sin() * 1.4, 28.0 - t * 12.0, 1.3));
            part(&mut c, |c| {
                clouds(c, &[(9.5, 17.0, 5.0), (20.0, 16.0, 5.0), (15.0, 9.0, 6.2), (14.5, 18.0, 5.0)], &MINT, 621)
            });
            sparks(&mut c, 0xFFF3C4, &[(12, 7), (21, 14), (9, 18)]);
            part(&mut c, |c| {
                for (x, y) in [(23, 28), (24, 28), (25, 29), (25, 30), (25, 31), (24, 32), (23, 33), (22, 33)] {
                    c.rect(x, y, 2, 2, CREAM[2]);
                }
            });
            part(&mut c, |c| ball(c, (14.5, 36.6), (10.5, 2.4), &CREAM, 0.4));
            part(&mut c, |c| turned(c, 14.5, (26, 36), &CREAM, 0.4, |t| 8.4 - t.powi(3) * 4.4));
            c.rect(7, 27, 16, 1, LILAC[3]);
            c.stamp(11, 29, &[".2.2..", "2.22.2", "..22..", ".2222.", ".2..2."], false, inks(&LILAC, &LILAC));
        }
        2 => {
            // Somebody has lost a rubber boot.
            for (x, y) in [(8, 10), (14, 6), (20, 11)] {
                stem(&mut c, (x, y), (13 + (x - 14) / 3, 24));
            }
            c.line((12, 20), (8, 17), MINT[2]);
            c.line((16, 20), (21, 18), MINT[3]);
            for (n, (x, y)) in [(8, 10), (20, 11), (14, 6)].into_iter().enumerate() {
                part(&mut c, |c| c.stamp(x - 2, y - 2, DAISY, n == 1, inks(&CREAM, &CREAM)));
            }
            part(&mut c, |c| {
                c.stamp(
                    7,
                    22,
                    &[
                        "3444333221....",
                        "3443333221....",
                        ".22222211.....",
                        ".33333221.....",
                        ".34333221.....",
                        ".34333221.....",
                        ".343332221....",
                        ".343333222111.",
                        ".3433333333221",
                        ".3433333333321",
                        ".3333333333321",
                        ".2222222222211",
                        "00000000000000",
                        "000.....000000",
                    ],
                    false,
                    inks(&GOLD, &GOLD),
                );
            });
            // A patch, for the hole.
            c.stamp(10, 28, &["dcc", "ccb", "cbb"], false, inks(&GOLD, &CORAL));
        }
        3 => {
            // A young fern that is still rolled up.
            tube(&mut c, &MINT, 70, |t| (11.0 - (t * PI).sin() * 2.0, 27.0 - t * 14.0, 1.9 - t * 0.3));
            tube(&mut c, &MINT, 130, |t| {
                let (a, r) = (PI + t * TAU * 1.5, 6.6 * (1.0 - t).powf(0.8));
                (17.6 + a.cos() * r, 13.0 + a.sin() * r, 1.6 - t * 0.6)
            });
            tube(&mut c, &MINT, 60, |t| {
                let (a, r) = (PI / 2.0 - t * TAU * 1.0, 3.4 * (1.0 - t * 0.8));
                (20.5 + a.cos() * r, 21.0 + a.sin() * r, 1.0)
            });
            sparks(&mut c, 0xFFE8A8, &[(17, 13), (18, 13), (17, 4), (24, 7), (10, 7), (26, 13)]);
            clay(&mut c, &LILAC, (6.4, 5.4));
            for n in 0..5 {
                c.set(9 + n * 3 - (n > 3) as i32, 32 + n % 2, LILAC[4]);
                c.set(9 + n * 3 - (n > 3) as i32, 33 + n % 2, LILAC[4]);
            }
        }
        4 => {
            // The moonflower opens a bell of light.
            tube(&mut c, &MINT, 90, |t| {
                let a = PI + t * PI * 1.05;
                (16.0 + a.cos() * 6.0, if t < 0.05 { 24.0 } else { 11.0 } + a.sin() * 6.0, 1.1)
            });
            for y in 11..27 {
                c.set(10, y, MINT[2]);
                c.set(11, y, MINT[1]);
            }
            for (from, to, tone) in [((10, 25), (4, 18), 2), ((11, 25), (17, 21), 1), ((10, 22), (5, 14), 3)] {
                c.line(from, to, MINT[tone]);
                c.line((from.0, from.1 + 1), (to.0 + 1, to.1 + 1), MINT[tone - 1]);
            }
            part(&mut c, |c| {
                c.stamp(
                    16,
                    11,
                    &["...33...", "..3443..", ".234432.", ".234432.", "23444432", "23444432", "3.34.3.3"],
                    false,
                    inks(&ICE, &ICE),
                );
            });
            for (x, y) in [
                (18, 14),
                (19, 14),
                (20, 14),
                (21, 14),
                (18, 15),
                (21, 15),
                (17, 16),
                (18, 16),
                (19, 15),
                (20, 15),
                (19, 16),
                (20, 16),
                (21, 16),
                (22, 16),
                (19, 13),
                (20, 13),
            ] {
                c.glow(x, y, if x < 20 { 0xF4FFFF } else { 0xBDF2FF });
            }
            sparks(&mut c, 0xFFF8D8, &[(19, 18), (20, 18), (19, 20), (22, 22)]);
            clay(&mut c, &ICE, (5.6, 6.2));
            // A moon on the glaze.
            c.stamp(12, 30, &[".44..", "44...", "44...", "444.4", ".444."], false, inks(&CREAM, &CREAM));
        }
        _ => {
            // On this tree the fish are ripe.
            tube(&mut c, &PLUM, 40, |t| (14.5 - (t * PI).sin() * 1.6, 28.0 - t * 14.0, 1.5 - t * 0.4));
            part(&mut c, |c| {
                clouds(c, &[(7.5, 15.0, 5.5), (21.5, 14.0, 5.8), (14.5, 9.0, 7.0), (14.0, 17.0, 6.0)], &MINT, 624)
            });
            const FISH: &[&str] = &["3..33..", "2333k3.", ".233332", "2..22.."];
            for (x, y, tones) in [(3, 11, &CORAL), (15, 6, &GOLD), (17, 14, &CORAL), (9, 18, &GOLD)] {
                part(&mut c, |c| c.stamp(x, y, FISH, x > 9, inks(tones, tones)));
            }
            part(&mut c, |c| turned(c, 14.5, (27, 37), &ICE, 0.2, |t| 6.0 + (t * PI).sin() * 2.6));
            for x in 7..23 {
                // Waves on the glaze.
                c.set(x, 32 + (x / 2 % 2), ICE[4]);
            }
        }
    }
    level_off(&mut c, 38);
    // The boot has a flat sole.
    sprite(c, (14, if look % 6 == 2 { 37 } else { 38 }), 0.0, 8)
}

const ORANGE: Tones = [0x96364E, 0xC9554A, 0xEE874C, 0xFBB368, 0xFFE2A4];

/// A pumpkin with ribs; `half` is its half width and height.
fn gourd(c: &mut Canvas, (cx, cy): (f32, f32), half: (f32, f32), tones: &Tones, ribs: f32) {
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x as f32 - cx) / half.0, (y as f32 - cy) / half.1);
            // The stem sits in a hollow.
            let hollow = (1.0 - dx * dx * 9.0).max(0.0) * 0.16;
            let round = dx.abs().powf(2.2) + (if dy < 0.0 { dy / (1.0 - hollow) } else { dy }).abs().powf(2.4);
            (round <= 1.0).then(|| {
                let turn = (dx / (1.0 - dy * dy * 0.75).max(0.1).sqrt()).clamp(-1.0, 1.0).asin() / PI + 0.5;
                let rib = (turn * ribs).fract();
                let groove = if !(0.12..0.93).contains(&rib) {
                    1.1
                } else if rib < 0.4 {
                    -0.35
                } else {
                    0.0
                };
                pick(tones, roundness(dx, dy) - groove)
            })
        });
    });
}

/// A stem with a tendril that has forgotten where it was going.
fn stalk(c: &mut Canvas, (x, y): (f32, f32), size: f32) {
    tube(c, &MINT, 30, |t| (x + t * t * 2.4 * size, y - t * 4.4 * size, (1.5 - t * 0.5) * size.max(0.8)));
    tube(c, &MINT, 60, |t| {
        let (a, r) = (PI - t * TAU * 1.1, 2.7 * size * (1.0 - t * 0.7));
        (x + 5.6 * size + a.cos() * r + t, y - 1.5 * size - a.sin() * r, 0.6)
    });
}

pub fn pumpkin(look: usize) -> Sprite {
    match look % 3 {
        0 => {
            let mut c = Canvas::new(26, 22);
            stalk(&mut c, (15.0, 7.0), 0.7);
            gourd(&mut c, (15.0, 12.0), (7.0, 5.2), &CORAL, 5.0);
            stalk(&mut c, (7.0, 11.0), 0.5);
            gourd(&mut c, (7.0, 14.6), (4.6, 3.6), &CREAM, 5.0);
            sprite(c, (12, 17), 0.0, 10)
        }
        1 => {
            let mut c = Canvas::new(34, 30);
            stalk(&mut c, (16.0, 8.0), 1.0);
            gourd(&mut c, (16.0, 16.0), (12.0, 8.6), &ORANGE, 6.0);
            // A snail is on its way over it.
            part(&mut c, |c| {
                c.stamp(19, 5, &["...33.", "..3443", "4.3243", "4.2332", "4443444"], false, inks(&LILAC, &LILAC))
            });
            sprite(c, (16, 24), 0.0, 13)
        }
        _ => {
            let mut c = Canvas::new(46, 44);
            stalk(&mut c, (22.0, 13.0), 1.3);
            gourd(&mut c, (22.0, 24.5), (17.5, 13.0), &ORANGE, 7.0);
            // Two leaves hang down like ears.
            for side in [-1.0f32, 1.0] {
                part(&mut c, |c| {
                    paint(c, |x, y| {
                        let (u, v) = ((x as f32 - 22.0) * side - 11.5, y as f32 - 17.0);
                        let (dx, dy) = ((u - v * 0.32) / 4.6, v / 7.6);
                        let vein = (u - v * 0.32).abs() < 0.6;
                        (dx * dx + dy * dy <= 1.0).then(|| pick(&MINT, roundness(dx * side, dy) - vein as i32 as f32))
                    })
                });
            }
            // The face is cut out, and a candle burns behind it.
            const FACE: &[&str] = &[
                "..ooo.......ooo..",
                ".ooooo.....ooooo.",
                "oo...oo...oo...oo",
                "o.....o...o.....o",
                ".................",
                "......ooooo......",
                ".......ooo.......",
                "........o........",
                ".oo.....o.....oo.",
                "..oo...ooo...oo..",
                "...ooooo.ooooo...",
                "....ooo...ooo....",
            ];
            let hole = |x: i32, y: i32| {
                let row = usize::try_from(y).ok().and_then(|y| FACE.get(y));
                row.zip(usize::try_from(x).ok()).is_some_and(|(row, x)| row.as_bytes().get(x) == Some(&b'o'))
            };
            for (x, y) in (-1..13).flat_map(|y| (-1..18).map(move |x| (x, y))) {
                let (px, py) = (14 + x, 20 + y);
                if hole(x, y) {
                    c.glow(px, py, [0xFFFBE0, 0xFFF0AE, 0xFFD874][(y / 4).min(2) as usize]);
                } else if hole(x, y + 1) || hole(x - 1, y) || hole(x + 1, y) || hole(x, y - 1) {
                    c.set(px, py, if hole(x, y + 1) { 0x8A2F4A } else { 0xB8485A });
                }
            }
            sprite(c, (22, 37), 0.0, 18)
        }
    }
}

/// The way of an arch from the left foot over the top to the right one: a
/// place, 30 is the middle and 61 the ground.
fn bow(t: f32, far: f32) -> (f32, f32) {
    const UP: f32 = 30.0;
    let round = far * PI;
    let along = t * (UP * 2.0 + round);
    if along < UP {
        (30.0 - far, 61.0 - along)
    } else if along < UP + round {
        let a = PI + (along - UP) / far;
        (30.0 + a.cos() * far, 61.0 - UP + a.sin() * far)
    } else {
        (30.0 + far, 61.0 - UP + along - UP - round)
    }
}

/// Leaves along an arch, thick or thin as `size` says.
fn climbers(c: &mut Canvas, tones: &Tones, count: i32, size: f32, seed: u32) {
    for n in 0..count {
        let r = hash(n, 2, seed);
        let t = (n as f32 + 0.5) / count as f32;
        let (x, y) = bow(t, 17.0 + (r % 5) as f32 * 0.7);
        let half = size * (0.8 + (r >> 8 & 7) as f32 * 0.06);
        part(c, |c| ball(c, (x, y), (half, half * 0.86), tones, 0.1 - (n % 3) as f32 * 0.35));
    }
}

/// Pups walk through it: between the posts nothing may be in the way.
fn clear_way(c: &mut Canvas) {
    for y in 0..c.h {
        for x in 0..c.w {
            let (dx, dy) = ((x - 30) as f32, (y as f32 - 31.0).min(0.0));
            if dx * dx + dy * dy < 14.2 * 14.2 && y <= 61 {
                c.px[(y * c.w + x) as usize] = 0;
            }
        }
    }
}

pub fn arch(look: usize) -> Sprite {
    let mut c = Canvas::new(61, 67);
    match look % 4 {
        0 => {
            // Roses on white laths.
            for far in [15.5, 20.0] {
                part(&mut c, |c| {
                    tube(c, &SNOW, 260, |t| {
                        let (x, y) = bow(t, far);
                        (x, y, 1.2)
                    })
                });
            }
            for n in 0..19 {
                let (a, b) = (bow(n as f32 / 18.0, 15.5), bow(n as f32 / 18.0, 20.0));
                c.line((a.0 as i32, a.1 as i32), (b.0 as i32, b.1 as i32), SNOW[3]);
            }
            climbers(&mut c, &MINT, 26, 3.7, 630);
            clear_way(&mut c);
            for n in 0..15 {
                let r = hash(n, 1, 631);
                let (x, y) = bow((n as f32 + 0.6) / 15.4, 16.6 + (r % 4) as f32 * 1.4);
                let tones = if r >> 8 & 3 == 0 { &CREAM } else { &CORAL };
                part(&mut c, |c| c.stamp(x as i32 - 2, y as i32 - 2, ROSEBUD, r & 16 == 0, inks(tones, tones)));
            }
        }
        1 => {
            // Wisteria hangs from a branch that has grown into a bow.
            part(&mut c, |c| {
                tube(c, &PLUM, 300, |t| {
                    let (x, y) = bow(t, 17.0 + (t * 19.0).sin() * 0.9);
                    (x, y, 2.4 - (t * PI).sin() * 0.7)
                })
            });
            climbers(&mut c, &MINT, 17, 3.0, 640);
            clear_way(&mut c);
            for n in 0..13 {
                let r = hash(n, 1, 641);
                let (x, y) = bow(0.2 + n as f32 / 12.0 * 0.6, 17.6 + (n % 2) as f32 * 3.0);
                // They leave room for the ears of whoever walks through.
                let long = (7 + (r >> 4) as i32 % 4 + (n - 6).abs()).min(if (x - 30.0).abs() < 15.0 {
                    24 - y as i32
                } else {
                    99
                });
                part(&mut c, |c| {
                    for k in 0..long {
                        let half = [1, 2, 2, 2, 1, 1][(k * 6 / long) as usize] - (k == long - 1) as i32;
                        for dx in -half..=half {
                            let level = 4.2 - dx as f32 * 0.5 - k as f32 * 0.22 - ((k + dx) & 1) as f32 * 0.9;
                            c.set(x as i32 + dx, y as i32 + k, pick(&LILAC, level));
                        }
                    }
                });
            }
        }
        2 => {
            // Two ribs of a star whale, and moonflowers that found them.
            for side in [-1.0f32, 1.0] {
                part(&mut c, |c| {
                    tube(c, &BONE, 260, |t| {
                        let (x, y) = bow(t * 0.485, 17.4);
                        (30.0 + (x - 30.0) * -side, y - t * 1.5, 3.2 - t * 1.6)
                    })
                });
            }
            climbers(&mut c, &ICE, 11, 2.8, 650);
            clear_way(&mut c);
            for n in 0..11 {
                let r = hash(n, 1, 652);
                let (x, y) = bow((n as f32 + 0.5) / 11.0, 17.5 + (r % 3) as f32);
                let (x, y) = (x as i32, y as i32);
                part(&mut c, |c| {
                    c.stamp(
                        x - 3,
                        y - 3,
                        &["...4...", ".3.4.3.", "..444..", "444.443", "..443..", ".3.3.2.", "...3..."],
                        false,
                        inks(&ICE, &ICE),
                    );
                });
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    c.glow(x + dx, y + dy, if dx == 0 && dy == 0 { 0xFFF6C8 } else { 0xE8FEFF });
                }
                for (dx, dy) in [(0, -3), (0, 3), (-3, 0), (3, 0)] {
                    c.glow(x + dx, y + dy, 0xBDF2FF);
                }
            }
        }
        _ => {
            // Straw, sunflowers and a bell to ring for supper.
            for shift in [0.0, PI] {
                part(&mut c, |c| {
                    tube(c, &GOLD, 300, |t| {
                        let (x, y) = bow(t, 17.4 + (t * 40.0 + shift).sin() * 1.6);
                        (x, y, 1.5)
                    })
                });
            }
            climbers(&mut c, &APRICOT, 12, 3.0, 660);
            clear_way(&mut c);
            for (n, t) in [0.07, 0.24, 0.4, 0.6, 0.76, 0.93].into_iter().enumerate() {
                let (x, y) = bow(t, 18.0);
                part(&mut c, |c| c.stamp(x as i32 - 4, y as i32 - 4, SUNFLOWER, n % 2 == 1, inks(&GOLD, &PLUM)));
            }
            part(&mut c, |c| {
                c.stamp(
                    27,
                    13,
                    &["...2...", "..343..", ".34432.", ".34432.", "3443321", "...b..."],
                    false,
                    inks(&BERRY, &GOLD),
                )
            });
        }
    }
    // Flowers may hang into it at the top, but not where heads are.
    for y in 26..61 {
        for x in 16..=44 {
            c.px[(y * c.w + x) as usize] = 0;
        }
    }
    level_off(&mut c, 61);
    sprite(c, (30, 61), 0.0, 0)
}
