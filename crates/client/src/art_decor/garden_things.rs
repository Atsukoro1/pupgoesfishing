//! Small things that stand about: letterboxes, crates, barrels, bird houses
//! and pinwheels.

use super::garden::{
    BERRY, CREAM, GOLD, HOLLOW, Pen, ROSE, SNOW, ball, board, inks, level_off, paint, part, poly, sparks, turned,
};
use crate::art_props::{
    APRICOT, CORAL, FUR, ICE, LILAC, MINT, PLUM, Sprite, Tones, pick, roundness, smooth, sprite, tube,
};
use crate::canvas::Canvas;
use pup_shared::map::hash;
use std::f32::consts::{PI, TAU};

/// A letter with a heart on it.
const LETTER: &[&str] = &["44444444", "43444434", "44p33p44", "444pp444", "44444443", "33333332"];

pub fn letterbox(look: usize) -> Sprite {
    let mut c = Canvas::new(37, 47);
    let (x, foot) = (16, 42);
    match look % 3 {
        0 => {
            part(&mut c, |c| tube(c, &FUR, 60, |t| (16.0 + (t * PI).sin(), 42.0 - t * 22.0, 2.2)));
            // The flag is up: there is something inside.
            part(&mut c, |c| {
                c.rect(23, 1, 2, 12, CREAM[3]);
                c.stamp(25, 1, &["443332", "433332", "333222", "332221", "221111"], false, inks(&BERRY, &BERRY));
            });
            part(&mut c, |c| {
                c.stamp(
                    5,
                    9,
                    &[
                        "....444444443333322...",
                        "..44433333333333333221",
                        ".4ddd43333333333333322",
                        ".dkkkd4333333333333322",
                        "dkkkkkd333333333333322",
                        "dkkkkkd333333333333321",
                        "dkkkkkd233333333333221",
                        "dkkkkkd222333333322221",
                        "dkkkkkd222222222222211",
                        "dkkkkkd222222222222111",
                        "dkkkkkd111111111111110",
                        ".ddddd1111111111111100",
                    ],
                    false,
                    inks(&CORAL, &CREAM),
                );
                c.stamp(16, 12, &[".d.d.", "d...d", ".ddd.", ".ddd."], false, inks(&CORAL, &CREAM));
            });
            part(&mut c, |c| c.stamp(1, 14, LETTER, false, inks(&CREAM, &CREAM)));
            // Something grows at its foot.
            c.stamp(x - 7, foot - 4, &["..y....", ".g.G...", "g.g.G..", ".gg...."], false, inks(&MINT, &MINT));
        }
        1 => {
            // A fish that is fond of post.
            part(&mut c, |c| tube(c, &PLUM, 60, |t| (18.0 - (t * PI).sin() * 1.4, 42.0 - t * 22.0, 1.9)));
            part(&mut c, |c| {
                poly(c, &[(25.0, 12.0), (34.0, 4.0), (32.5, 12.0), (34.0, 21.0), (25.0, 15.0)], |x, y| {
                    ICE[if (x + y) % 4 == 0 {
                        1
                    } else if y < 12 {
                        3
                    } else {
                        2
                    }]
                })
            });
            part(&mut c, |c| c.stamp(15, 1, &["...3332", ".333322", "3333222"], false, inks(&ICE, &ICE)));
            part(&mut c, |c| {
                ball(c, (17.0, 12.5), (11.5, 8.2), &ICE, 0.2);
                for (x, y) in (8..20).flat_map(|y| (18..28).map(move |x| (x, y))) {
                    let scale = (x + (y / 3 % 2) * 2) % 4 == (y % 3 == 2) as i32;
                    if scale && c.solid(x, y) {
                        c.blend(x, y, ICE[1], 150);
                    }
                }
            });
            part(&mut c, |c| {
                c.ellipse(8.5, 15.5, 4.0, 4.0, CORAL[2]);
                c.ellipse(8.5, 15.5, 2.7, 2.7, HOLLOW);
            });
            c.stamp(11, 6, &[".ddd.", "ddkkd", "ddkkd", ".ddd."], false, inks(&SNOW, &SNOW));
            part(&mut c, |c| c.stamp(1, 14, LETTER, false, inks(&CREAM, &CREAM)));
            part(&mut c, |c| c.stamp(19, 14, &["33..", "2332", ".221"], false, inks(&ICE, &ICE)));
        }
        _ => {
            // It fetches the letters itself.
            part(&mut c, |c| tube(c, &SNOW, 60, |t| (16.5, 42.0 - t * 20.0, 2.4)));
            part(&mut c, |c| {
                c.stamp(
                    8,
                    30,
                    &["44.........44", "4444444444443", "3333333333332", "33.........32"],
                    false,
                    inks(&CREAM, &CREAM),
                )
            });
            part(&mut c, |c| {
                ball(c, (16.5, 14.0), (10.5, 9.2), &FUR, 0.1);
                // A spot around one eye.
                ball(c, (21.6, 11.4), (3.6, 3.8), &FUR, -1.2);
            });
            for (side, cx) in [(-1.0f32, 5.2), (1.0, 27.8)] {
                part(&mut c, |c| {
                    paint(c, |x, y| {
                        let (dx, dy) =
                            ((x as f32 - cx - side * (y as f32 - 10.0) * 0.16) / 3.2, (y as f32 - 13.0) / 7.4);
                        (dx * dx + dy * dy <= 1.0).then(|| pick(&FUR, roundness(dx, dy) - 1.5))
                    })
                });
            }
            ball(&mut c, (16.5, 17.6), (5.6, 4.2), &FUR, 1.6);
            for x in [11, 21] {
                c.rect(x, 10, 2, 3, HOLLOW);
                c.set(x, 10, 0xFFFFFF);
            }
            c.stamp(14, 14, &["kkkkk", ".kkk."], false, inks(&FUR, &FUR));
            c.rect(12, 19, 10, 1, FUR[0]);
            part(&mut c, |c| c.stamp(13, 19, LETTER, false, inks(&CREAM, &CREAM)));
            c.rect(12, 18, 10, 1, FUR[0]);
        }
    }
    level_off(&mut c, foot);
    sprite(c, (x, foot), 0.0, 6)
}

/// A crate with something in it.
pub fn crate_of(look: usize) -> Sprite {
    let mut c = Canvas::new(31, 36);
    let wood: &Tones = if look % 2 == 0 { &PLUM } else { &FUR };
    let lighter: Tones = std::array::from_fn(|n| wood[(n + (look % 2 == 0) as usize).min(4)]);
    // The far side, then what lies in it, then the near side.
    part(&mut c, |c| board(c, (4, 13), (22, 7), &lighter));
    c.rect(5, 16, 20, 5, HOLLOW);
    if look % 2 == 0 {
        const COD: &[&str] = &[
            "..444..", ".4kk34.", "4433333", "4k343k3", "3k343k2", "4433322", "dd433cc", "ddddccc", "ddddccc",
            "ddddccc",
        ];
        for (x, y, tones) in [(3, 7, &CORAL), (20, 6, &LILAC), (11, 3, &ICE)] {
            part(&mut c, |c| c.stamp(x, y, COD, false, inks(tones, &CREAM)));
        }
        for (x, y) in [(4, 15), (9, 13), (18, 13), (13, 15), (22, 15)] {
            part(&mut c, |c| c.stamp(x, y, &["44443", "44332", "43322"], false, inks(&ICE, &ICE)));
            c.glow(x + 1, y, 0xFFFFFF);
        }
    } else {
        for (n, (x, y)) in [(11, 6), (19, 7), (7, 12), (23, 12), (15, 11)].into_iter().enumerate() {
            let tones = if n == 1 { &GOLD } else { &BERRY };
            part(&mut c, |c| {
                ball(c, (x as f32, y as f32), (4.3, 4.0), tones, 0.0);
                c.set(x, y - 4, PLUM[1]);
                c.rect(x + 1, y - 5, 2, 1, MINT[3]);
            });
            c.set(x, y - 3, PLUM[1]);
        }
        // Somebody could not wait.
        part(&mut c, |c| {
            c.stamp(
                11,
                8,
                &[
                    "...g....", ".33b22..", "333244..", "33244...", "3324a4..", "322444..", "222144.1", ".2221111",
                    "..1111..",
                ],
                false,
                inks(&BERRY, &PLUM),
            )
        });
    }
    part(&mut c, |c| {
        for n in 0..3 {
            board(c, (3, 18 + n * 5), (24, 4), &lighter);
            c.rect(3, 22 + n * 5, 24, 1, wood[0]);
        }
        for x in [3, 23] {
            c.rect(x, 18, 4, 14, lighter[3]);
            c.rect(x + 3, 18, 1, 14, lighter[1]);
            for y in [19, 24, 29] {
                c.set(x + 1, y + 1, lighter[0]);
            }
        }
    });
    if look % 2 == 0 {
        c.stamp(11, 22, &["..eee..e", ".eeeeeee", "eaeeeeed", ".eeeedee", "..ddd..e"], false, inks(&ICE, &ICE));
    } else {
        c.stamp(
            12,
            21,
            &[".dd.dd.", "ddddddd", "ddddddd", ".ddddd.", "..ddd..", "...d..."],
            false,
            inks(&CORAL, &CORAL),
        );
    }
    level_off(&mut c, 31);
    sprite(c, (14, 31), 0.0, 13)
}

/// Staves held by hoops; it is widest in the middle.
fn cask(c: &mut Canvas, tones: &Tones, top: i32) {
    let half = |y: i32| 7.4 + ((y - top) as f32 / (32 - top) as f32 * PI).sin() * 1.9;
    part(c, |c| {
        turned(c, 13.0, (top, 32), tones, -0.3, |t| 7.4 + (t * PI).sin() * 1.9);
        for y in top..=32 {
            for n in [-0.62, -0.22, 0.2, 0.6] {
                c.set((13.0 + half(y) * n).round() as i32, y, tones[1]);
            }
        }
        for y in [top + 3, 27] {
            for x in (13.0 - half(y)).round() as i32..=(13.0 + half(y)).round() as i32 {
                let across = (x as f32 - 13.0) / half(y);
                let sag = ((1.0 - across * across) * 1.6) as i32;
                c.set(x, y + sag, pick(&LILAC, 4.4 - (across + 0.4).abs() * 2.4));
                c.set(x, y + sag + 1, pick(&LILAC, 2.8 - (across + 0.4).abs() * 2.0));
            }
        }
    });
}

pub fn barrel(look: usize) -> Sprite {
    let mut c = Canvas::new(27, 38);
    if look % 2 == 0 {
        // Somebody takes a bath in the rain water.
        cask(&mut c, &APRICOT, 13);
        part(&mut c, |c| c.ellipse(13.0, 13.0, 8.0, 3.8, APRICOT[3]));
        c.ellipse(13.0, 13.4, 6.4, 2.6, 0x4F8FC4);
        c.ellipse(13.0, 14.0, 5.6, 1.8, 0x86D6E8);
        for (x, y) in [(8, 13), (9, 12), (10, 12), (17, 14), (18, 14)] {
            c.set(x, y, 0xD8F6F2);
        }
        part(&mut c, |c| {
            c.stamp(
                8,
                6,
                &["..444....", ".44443...", ".4k443...", "cc4433..3", "b.444443.", ".34444432", ".33333322"],
                false,
                inks(&GOLD, &CORAL),
            );
        });
        c.rect(9, 13, 8, 1, 0xBDEFF0);
    } else {
        cask(&mut c, &PLUM, 14);
        // A cloth hangs over it like a skirt.
        part(&mut c, |c| {
            paint(c, |x, y| {
                let dx = (x as f32 - 13.0) / 10.0;
                let round = (1.0 - dx * dx).max(0.0).sqrt();
                let (back, front) = (13.0 - round * 3.6, 13.0 + round * 3.8);
                let hem = front + 5.0 + ((x as f32 * 0.9).sin() * 1.4) + dx.abs() * 2.0;
                let fy = y as f32;
                if dx.abs() > 1.0 || fy < back || fy > hem {
                    return None;
                }
                let on_top = fy <= front;
                let row = if on_top { ((fy - 9.0) / 2.0) as i32 } else { ((fy - front) / 3.0) as i32 + 4 };
                let red = ((x + 30) / 3 + row) % 2 == 0;
                let level =
                    if on_top { 3.6 } else { 2.9 - dx * 1.1 - ((x as f32 * 0.9).sin() < -0.3) as i32 as f32 * 0.6 };
                Some(pick(if red { &CORAL } else { &CREAM }, level + if red { -0.4 } else { 0.6 }))
            })
        });
        // Tea for one, and a biscuit with a bite out of it.
        part(&mut c, |c| {
            c.stamp(
                6,
                5,
                &["44443..", "3bbb2.3", "33332.3", "3p332.2", "333322.", ".2221.."],
                false,
                inks(&SNOW, &APRICOT),
            )
        });
        part(&mut c, |c| {
            c.stamp(14, 9, &["33.....", "3333333", ".322332", "22...22"], false, inks(&APRICOT, &APRICOT))
        });
        c.set(20, 9, CREAM[4]);
    }
    level_off(&mut c, 33);
    sprite(c, (13, 33), 0.0, 11)
}

/// Rings where the last drops fell into the barrel.
pub fn rings(pen: &mut Pen) {
    let t = pen.since(2600) as f32 / 1000.0;
    if t > 1.2 {
        return;
    }
    for n in 0..14 {
        let a = n as f32 / 14.0 * TAU;
        let (x, y) = (-3.6 + a.cos() * t * 3.0, a.sin() * t * 1.3);
        if x > -6.4 && x < -1.0 {
            pen.blend(x.round() as i32, 19 - y.round() as i32, 0xFFFFFF, 210 - (t * 150.0) as i32);
        }
    }
}

/// The middle of the doors of bird houses, from their foot to the right and up.
fn doors(look: usize) -> &'static [(i32, i32)] {
    match look % 3 {
        0 => &[(0, 37)],
        1 => &[(5, 34)],
        _ => &[(0, 28), (1, 41), (0, 52)],
    }
}

pub fn bird_house(look: usize) -> Sprite {
    let mut c = Canvas::new(32, 70);
    let (x, foot) = (15, 65);
    match look % 3 {
        0 => {
            part(&mut c, |c| tube(c, &PLUM, 80, |t| (15.5 - (t * PI).sin() * 1.4, 65.0 - t * 34.0, 2.0 - t * 0.5)));
            // Ivy climbs up the pole.
            for n in 0..7 {
                let y = 62 - n * 4;
                part(&mut c, |c| {
                    c.stamp(if n % 2 == 0 { 11 } else { 16 }, y, &["32.", "221"], n % 2 == 1, inks(&MINT, &MINT))
                });
            }
            part(&mut c, |c| {
                poly(c, &[(7.5, 36.0), (7.5, 22.0), (15.5, 14.0), (23.5, 22.0), (23.5, 36.0)], |x, y| {
                    pick(&CREAM, 3.4 - (x > 19) as i32 as f32 - ((y - 14) % 5 == 0) as i32 as f32 * 0.9)
                });
            });
            part(&mut c, |c| {
                for (from, to, lift) in [((15.0, 12.0), (4.0, 23.0), 0.6), ((16.0, 12.0), (27.0, 23.0), -0.7)] {
                    for n in 0..=22 {
                        let t = n as f32 / 22.0;
                        let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
                        for k in 0..5 {
                            let tile = (n + k) % 6 == 0;
                            c.set(
                                x as i32,
                                y as i32 + k - 2,
                                pick(&CORAL, 3.4 + lift - k as f32 * 0.4 - tile as i32 as f32),
                            );
                        }
                    }
                }
            });
            c.stamp(13, 19, &["p.p..", "ppp..", ".p..."], false, inks(&ROSE, &ROSE));
            part(&mut c, |c| board(c, (5, 35), (21, 3), &FUR));
        }
        1 => {
            // An acorn hangs from a crook.
            part(&mut c, |c| {
                tube(c, &PLUM, 90, |t| (15.0 - smooth(t) * 5.0, 65.0 - t * 49.0, 2.2 - t * 0.6));
                tube(c, &PLUM, 60, |t| {
                    let a = PI + t * PI * 1.1;
                    (15.0 + a.cos() * 5.4, 16.0 + a.sin() * 7.0, 1.6 - t * 0.5)
                });
            });
            c.line((20, 17), (20, 21), CREAM[2]);
            part(&mut c, |c| {
                ball(c, (20.0, 32.0), (8.4, 9.0), &APRICOT, 0.1);
                c.stamp(18, 41, &["2221", ".21."], false, inks(&APRICOT, &APRICOT));
            });
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let (dx, dy) = ((x as f32 - 20.0) / 10.0, (y as f32 - 27.0) / 6.0);
                    let scale = (x + y) % 4 == 0 || (x - y).rem_euclid(4) == 0;
                    (dx * dx + dy * dy <= 1.0 && y <= 28)
                        .then(|| pick(&FUR, roundness(dx, dy) - 1.0 - scale as i32 as f32 * 0.8))
                })
            });
            part(&mut c, |c| c.stamp(9, 14, &["433..", "33322", ".2221"], false, inks(&MINT, &MINT)));
        }
        _ => {
            // Three families live on top of each other.
            part(&mut c, |c| tube(c, &SNOW, 60, |t| (15.5, 65.0 - t * 34.0, 1.8)));
            for (x, y, w, h, tones) in [(6, 31, 19, 13, &MINT), (9, 19, 15, 12, &GOLD), (9, 9, 12, 10, &LILAC)] {
                part(&mut c, |c| {
                    for py in y..y + h {
                        for px in x..x + w {
                            let level = 3.5 - (px - x) as f32 / w as f32 * 1.6 - (py == y + h - 1) as i32 as f32;
                            c.set(px, py, pick(tones, level));
                        }
                    }
                });
                part(&mut c, |c| c.rect(x - 1, y, w + 2, 2, CREAM[3]));
            }
            part(&mut c, |c| {
                poly(c, &[(15.0, 0.5), (24.0, 10.5), (6.0, 10.5)], |x, y| {
                    pick(&CORAL, 4.0 - (x - 9) as f32 / 5.0 - (y % 4 == 3) as i32 as f32)
                })
            });
        }
    }
    for &(dx, up) in doors(look) {
        let (hx, hy) = (x + dx, foot - up);
        c.ellipse(hx as f32, hy as f32, 3.6, 3.6, PLUM[1]);
        c.ellipse(hx as f32, hy as f32, 2.6, 2.6, HOLLOW);
        // A peg to land on.
        c.rect(hx - 1, hy + 5, 3, 1, FUR[3]);
        c.rect(hx - 1, hy + 6, 3, 1, FUR[0]);
    }
    level_off(&mut c, foot + 1);
    sprite(c, (x, foot), 0.0, 6)
}

/// A bird looks out of its door now and then, and turns its head.
pub fn bird(pen: &mut Pen, look: usize) {
    const HEAD: &[&str] = &[".343.", "34433", "4k3k3", "33y32", ".322."];
    const ASIDE: &[&str] = &[".343.", "34433", "3k333", "y3332", ".322."];
    let doors = doors(look);
    let every = 6400;
    let turn = pen.it.clock / every;
    let t = pen.since(every);
    let door = hash(turn as i32, look as i32, 670) as usize % doors.len();
    let (x, up) = doors[door];
    // Its eyes shine in the dark before it comes.
    let blinks = t % 1300 < 120;
    if (500..1200).contains(&t) && !blinks {
        pen.glow(x - 1, up, 0xFFF3C4);
        pen.glow(x + 1, up, 0xFFF3C4);
    } else if (1200..5000).contains(&t) {
        let tones = [&CORAL, &ICE, &GOLD, &ROSE][(door + look + turn as usize) % 4];
        let rows = if (2600..3600).contains(&t) { ASIDE } else { HEAD };
        let ink = inks(tones, tones);
        let out = if (1300..4900).contains(&t) { 1 } else { 0 };
        pen.stamp(
            x - 2,
            up + 2 - out,
            rows,
            |l, dx, dy| if l == 'k' && blinks { Some(tones[1]) } else { ink(l, dx, dy) },
        );
    }
}

/// The wheels of pinwheels: from the foot to the right and up, and the radius.
fn hubs(look: usize) -> &'static [(i32, i32, i32)] {
    match look % 4 {
        0 => &[(0, 32, 8)],
        1 => &[(2, 35, 9)],
        2 => &[(-4, 38, 8), (6, 25, 6)],
        _ => &[(0, 33, 10)],
    }
}

/// Every wheel is a full disc, so that it covers its still picture.
fn wheel(look: usize, n: usize, radius: i32, angle: f32, mut set: impl FnMut(i32, i32, u32, bool)) {
    // Sails bend: they are turned further the further out they are.
    let bend = [0.045, 0.0, -0.07, 0.42][look % 4];
    let turns: [(f32, f32); 14] = std::array::from_fn(|r| (angle + r as f32 * bend).sin_cos());
    let tones: [&Tones; 2] = match (look % 4, n) {
        (0, _) => [&CORAL, &APRICOT],
        (1, _) => [&LILAC, &GOLD],
        (2, 0) => [&MINT, &CREAM],
        (2, _) => [&APRICOT, &CREAM],
        _ => [&ROSE, &SNOW],
    };
    let rim = radius as f32 + 0.4;
    for dy in -radius - 1..=radius + 1 {
        for dx in -radius - 1..=radius + 1 {
            let (x, y) = (dx as f32, dy as f32);
            let far = (x * x + y * y).sqrt();
            if far > rim + 1.0 {
                continue;
            }
            let (sin, cos) = turns[(far + 0.5) as usize];
            let (u, v) = (x * cos + y * sin, y * cos - x * sin);
            // The light stays at the top left while the wheel turns.
            let light = (-x - y * 1.3) / radius as f32 * 0.5;
            if far > rim {
                set(dx, dy, tones[0][0], false);
                continue;
            }
            // An eighth of the wheel, and how far across it this is.
            let (small, large) = (u.abs().min(v.abs()), u.abs().max(v.abs()));
            let odd = (u > 0.0) ^ (v > 0.0) ^ (u.abs() > v.abs());
            let across = if odd { small / large.max(0.1) } else { 1.0 - small / large.max(0.1) };
            match look % 4 {
                1 => {
                    let star =
                        small * 2.4 + large < rim - 0.6 || (large - small) * 1.2 + (large + small) * 0.69 < rim * 0.95;
                    set(dx, dy, if star { pick(&GOLD, 3.4 + light) } else { pick(&LILAC, 1.4 + light) }, star);
                }
                3 => set(dx, dy, pick(tones[odd as usize], 3.0 + light), false),
                _ if far < 1.6 => set(dx, dy, 0xFFE08E, false),
                // Folded paper: light on one side of the fold and dark on the other.
                _ => set(dx, dy, pick(tones[odd as usize], if across < 0.52 { 3.3 } else { 1.9 } + light), false),
            }
        }
    }
}

pub fn pinwheel(look: usize) -> Sprite {
    let mut c = Canvas::new(32, 54);
    let (x, foot) = (15, 49);
    let stick: &Tones = [&MINT, &SNOW, &PLUM, &SNOW][look % 4];
    let high = hubs(look)[0].1 as f32;
    let lean = hubs(look)[0].0 as f32;
    part(&mut c, |c| tube(c, stick, 80, |t| (15.0 + lean * t * t, 49.0 - t * high, 1.2)));
    match look % 4 {
        0 => {
            // The petals stay, the heart of the flower turns.
            for lift in [-1.0, 0.0] {
                part(&mut c, |c| {
                    paint(c, |px, py| {
                        let (dx, dy) = (px as f32 - 15.0, py as f32 - 17.0);
                        let far = (dx * dx + dy * dy).sqrt();
                        let place = (dy.atan2(dx) / TAU + 1.0) * 9.0 + if lift < 0.0 { 0.5 } else { 0.0 };
                        let off = (place.fract() - 0.5).abs() * 2.0;
                        (off < 1.0 - ((far - 8.0) / 6.4).max(0.0).powf(2.6))
                            .then(|| pick(&CREAM, 3.8 + lift - (dx + dy) / 26.0))
                    })
                });
            }
            part(&mut c, |c| c.stamp(10, 37, &[".33..", "4332.", "33221", ".2211"], false, inks(&MINT, &MINT)));
        }
        1 => {
            // The moon holds the wheel in its arms.
            part(&mut c, |c| {
                paint(c, |px, py| {
                    let (dx, dy) = (px as f32 - 14.6, py as f32 - 15.0);
                    let (hx, hy) = (dx - 3.4, dy + 1.4);
                    (dx * dx + dy * dy < 13.6 * 13.6 && hx * hx + hy * hy > 11.0 * 11.0)
                        .then(|| pick(&GOLD, 4.0 - (dx + dy * 1.6) / 15.0))
                })
            });
            sparks(&mut c, 0xFFF3C4, &[(8, 36), (23, 33), (21, 41)]);
        }
        2 => {
            part(&mut c, |c| tube(c, stick, 30, |t| (14.0 + t * 7.0, 34.0 - t * 10.0, 1.0)));
            part(&mut c, |c| c.stamp(8, 30, &["33...", "4332.", ".3221", "..11."], false, inks(&MINT, &MINT)));
        }
        _ => part(&mut c, |c| {
            // A stick of rock has stripes.
            for y in 27..50 {
                for x in 14..17 {
                    c.set(x, y, if (x + y) % 5 < 2 { ROSE[2] } else { SNOW[3] });
                }
            }
        }),
    }
    for (n, &(dx, up, radius)) in hubs(look).iter().enumerate() {
        wheel(look, n, radius, 0.35, |px, py, color, lit| {
            let (px, py) = (x + dx + px, foot - up + py);
            if lit { c.glow(px, py, color) } else { c.set(px, py, color) }
        });
    }
    Sprite { art: c, foot: (x, foot), sway: 0.0, shadow: 5, hover: (0, 0.0), roots: vec![(14, 49), (15, 49), (16, 49)] }
}

pub fn wheels(pen: &mut Pen, look: usize) {
    // The wind comes and goes.
    let t = pen.it.clock as f32 / 1000.0;
    let angle = 0.35 + t * 1.6 + (t * 0.5).sin() * 1.8;
    for (n, &(dx, up, radius)) in hubs(look).iter().enumerate() {
        let angle = if n == 1 { -angle * 1.4 } else { angle };
        wheel(look, n, radius, angle % TAU, |px, py, color, lit| {
            if lit { pen.glow(dx + px, up - py, color) } else { pen.set(dx + px, up - py, color) }
        });
    }
}
