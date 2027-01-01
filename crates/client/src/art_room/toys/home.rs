//! Where he lives: his bed, his bench, his stool, the tub, and his friend.

use super::kit::*;
use crate::art_props::Tones;
use crate::canvas::{Canvas, bayer};
use pup_shared::map::{hash, noise};

/// The door of a washing machine, and the moon behind it.
pub fn porthole(c: &mut Canvas, (x, y): (i32, i32)) {
    let (cx, cy) = (x as f32, y as f32);
    for (px, py) in cells(x - 32, y - 28, 66, 66) {
        let far = (px as f32 - cx - 1.0).hypot(py as f32 - cy - 3.0);
        if far < 29.0 && far > 20.0 {
            dim(c, px, py, 130);
        }
    }
    part(c, |c| {
        hoop(c, (cx, cy), (27.0, 27.0), 5.5, &STEEL);
        for (px, py) in cells(x - 23, y - 23, 47, 47) {
            let (dx, dy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
            if dx.hypot(dy) > 22.0 {
                continue;
            }
            let moon = (dx + 4.0).hypot(dy + 3.0);
            let d = (bayer(px, py) - 8) as f32 / 16.0;
            let color = if moon < 13.5 {
                let sea = noise(px, py, 7, 5) > 0.6;
                if sea { 0xFFE2B4 } else if dx + dy > 4.0 { 0xFFEFCB } else { 0xFFFBE8 }
            } else {
                let level = 3.3 - (moon - 13.5) / 5.5 + d * 1.2;
                let star = hash(px, py, 15) % 70 == 0 && moon > 17.0;
                if star { 0xFFFFF0 } else { [0x2C2A72, 0x3D3C94, 0x5356B6, 0x7C80D8, 0xA4A8F0][level.clamp(0.0, 4.0) as usize] }
            };
            c.glow(px, py, color);
        }
    });
    hoop(c, (cx, cy), (22.5, 22.5), 1.0, &[DARK; 5]);
}

/// The place of honour: every train comes by here.
pub fn platform(c: &mut Canvas, (x, foot): (i32, i32)) {
    let art = teddy();
    put(c, &art, x, foot + 1);
    // Each time the train brings him a biscuit. He saves them.
    for (n, dx) in [0, 1, -1, 0].into_iter().enumerate() {
        let y = foot - 1 - n as i32 * 3;
        part(c, |c| {
            c.rect(x + 20 + dx, y - 1, 10, 2, OAK[2]);
            c.rect(x + 20 + dx, y - 1, 10, 1, OAK[3]);
        });
    }
    part(c, |c| {
        disc(c, (x as f32 + 25.0, foot as f32 - 13.5), (5.5, 2.2), |dx, dy, _, _| OAK[if dx + dy < 0.2 { 4 } else { 3 }]);
    });
    for dx in [-2, 1, 3] {
        c.set(x + 25 + dx, foot - 14 + dx % 2, COCOA[1]);
    }
}

/// An old bear, mended so often that little is left of the first one.
fn teddy() -> Canvas {
    const FELT: Tones = [0x6E3F3A, 0xA0633F, 0xD08E4E, 0xF0B96C, 0xFFE0A0];
    made(34, 36, |c| {
        part(c, |c| {
            ball(c, (7.0, 31.0), (4.5, 3.8), &FELT, 0.0);
            ball(c, (27.0, 31.0), (4.5, 3.8), &PLUM, 0.2);
        });
        part(c, |c| {
            ball(c, (17.0, 25.5), (8.5, 8.0), &FELT, 0.0);
            ball(c, (17.0, 27.0), (5.0, 5.0), &CREAM, -0.4);
        });
        part(c, |c| ball(c, (7.5, 24.5), (3.2, 4.8), &FELT, -0.1));
        part(c, |c| ball(c, (26.5, 24.5), (3.2, 4.8), &FELT, -0.5));
        part(c, |c| {
            ball(c, (8.5, 6.0), (4.0, 4.0), &FELT, 0.0);
            ball(c, (25.5, 6.0), (4.0, 4.0), &RED, 0.2);
        });
        part(c, |c| {
            ball(c, (17.0, 11.5), (10.5, 8.8), &FELT, 0.1);
            ball(c, (17.0, 14.6), (4.8, 3.8), &CREAM, 0.2);
        });
        // One eye is a button, the other one a bead.
        disc(c, (12.0, 10.5), (2.9, 2.9), |dx, dy, _, _| if dx * dx + dy * dy > 0.6 { SKY[1] } else { SKY[3] });
        c.set(11, 10, DARK);
        c.set(12, 11, DARK);
        c.rect(21, 9, 2, 3, DARK);
        c.set(21, 9, 0xFFFFFF);
        rows(c, (15, 12), &[('k', 0x4A2434)], &["kkkk", ".kk.", ".kk.", "k..k"]);
        // Stitches.
        for (x, y) in [(20, 4), (22, 5), (24, 6), (14, 25), (16, 24), (18, 25), (20, 24)] {
            c.set(x, y, 0x5A2A3C);
            c.set(x, y + 1, 0x5A2A3C);
        }
        part(c, |c| rows(c, (13, 18), &[('r', RED[2]), ('R', RED[3]), ('d', RED[1])], &["Rr..rR", "rrddrr", "rd..dr"]));
    })
}

/// An umbrella for a lampshade, with a patch where the rain came in.
pub fn umbrella(c: &mut Canvas, (x, y): (i32, i32)) {
    const R: f32 = 33.0;
    const TALL: f32 = 24.0;
    c.rect(x, 5, 1, y - 30, DARK);
    // The pole with its handle, and a cord to pull.
    part(c, |c| {
        rod(c, (x as f32 + 0.5, y as f32), (x as f32 + 0.5, y as f32 + 13.0), 1.0, &STEEL);
        rod_of(
            c,
            &[
                (x as f32 + 0.5, y as f32 + 12.0),
                (x as f32 + 0.5, y as f32 + 17.0),
                (x as f32 - 2.0, y as f32 + 20.0),
                (x as f32 - 5.0, y as f32 + 19.5),
                (x as f32 - 6.5, y as f32 + 16.5),
            ],
            1.7,
            &RULER,
        );
    });
    for (dx, dy) in [(-15, 1), (11, 1)] {
        bulb(c, (x + dx, y + dy), &YELLOW, true);
    }
    part(c, |c| {
        rod(c, (x as f32 + 0.5, y as f32 - TALL - 5.0), (x as f32 + 0.5, y as f32 - TALL + 2.0), 1.2, &BRASS);
        for (px, py) in cells(x - 34, y - 26, 69, 32) {
            let dx = (px as f32 + 0.5 - x as f32) / R;
            if dx.abs() >= 1.0 {
                continue;
            }
            let round = (1.0 - dx * dx).sqrt();
            // Six pieces of cloth between the ribs, each with a bow below.
            let turn = dx.asin() / std::f32::consts::PI * 6.0 + 3.0;
            let (piece, across) = (turn as i32, turn.fract());
            let bow = (across * std::f32::consts::PI).sin() * 4.5 * (0.5 + round * 0.5);
            let (top, low) = (y as f32 - round * TALL, y as f32 + 3.0 - bow + round * 1.5);
            let at = py as f32 + 0.5;
            if at < top || at > low {
                continue;
            }
            let high = (y as f32 - at) / TALL;
            let rib = across < 0.07 || across > 0.93;
            let patch = piece == 1 && (0.15..0.55).contains(&high);
            let tones = if patch { &YELLOW } else { &RED };
            let mut level = 2.5 - dx * 0.9 + (across - 0.5) * -0.8 + (high - 0.5) * 0.3;
            if at > low - 1.6 {
                level += 1.0;
            }
            if rib {
                level -= 1.1;
            }
            // The light shines through the cloth.
            let through = (1.0 - high) * (1.0 - dx * dx) * 1.3;
            let color = tone(tones, level + through, px, py);
            let seam = patch && (across < 0.2 || across > 0.8) && (px + py) % 2 == 0;
            c.glow(px, py, if seam { CREAM[4] } else { color });
        }
    });
}

/// A board for ironing, on which ten things are begun.
pub fn bench() -> Canvas {
    const CLOTH: Tones = [0x54406E, 0x7C6494, 0xA48CB8, 0xCDB6D6, 0xF0E0EE];
    made(88, 48, |c| {
        part(c, |c| {
            rod(c, (26.0, 24.0), (62.0, 46.0), 1.7, &STEEL);
            rod(c, (64.0, 24.0), (28.0, 46.0), 1.7, &STEEL);
            rod(c, (22.0, 46.0), (34.0, 46.0), 1.4, &STEEL);
            rod(c, (56.0, 46.0), (68.0, 46.0), 1.4, &STEEL);
            ball(c, (45.5, 35.5), (2.4, 2.4), &BRASS, 0.5);
        });
        part(c, |c| {
            for (x, y) in cells(1, 17, 86, 15) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5 - 22.5);
                // It gets narrow at one end.
                let end = 86.0 - px;
                let half = if end < 24.0 { 5.0 * (end / 24.0).max(0.0).powf(0.6) } else { 5.0 };
                let dots = (x + y / 3 * 4) % 8 == 0 && y % 3 == 0;
                if py.abs() <= half {
                    c.set(x, y, tone(&CLOTH, 3.0 - py * 0.12 - if dots { 1.3 } else { 0.0 }, x, y));
                } else if py > 0.0 && py <= half + 3.5 {
                    c.set(x, y, tone(&CLOTH, 1.2 + (px * 0.7).sin() * 0.4, x, y));
                }
            }
            // Once he forgot the iron.
            let burn = [".....bbb....", "..bbbbbbbb..", "bbbbbbbbbbbb", "..bbbbbbbb..", ".....bbb...."];
            rows(c, (64, 20), &[('b', 0x6A4258)], &burn);
        });
        // Ducks, none of them finished.
        c.draw(&jar(), 23, 2, false);
        c.draw(&duck(1), 38, 4, false);
        c.draw(&duck(2), 54, 5, false);
    })
}

/// One of them has to wait on the floor, beside his cup.
pub fn waiting() -> Canvas {
    made(32, 22, |c| {
        c.draw(&duck(0), 0, 1, false);
        part(c, |c| {
            drum(c, 24.0, (12.0, 17.0), (4.5, 1.8), |_, _| (TEAL, 0.0), &CREAM);
            disc(c, (24.0, 12.0), (3.2, 1.1), |_, _, _, _| COCOA[1]);
        });
        part(c, |c| rod_of(c, &[(28.0, 13.0), (30.0, 14.0), (28.5, 16.5)], 0.7, &TEAL));
    })
}

/// The first has only one wheel, the second is a tea strainer, and the third
/// still has no head.
fn duck(n: usize) -> Canvas {
    let body: &Tones = if n == 1 { &STEEL } else { &YELLOW };
    made(20, 20, |c| {
        let lean = (n == 0) as i32;
        part(c, |c| {
            ball(c, (11.0, 12.0), (6.0, 4.2), body, 0.2);
            rows(c, (15, 7 + lean), &[('y', body[3]), ('o', body[2])], &[".yy", "yyo", "oo."]);
        });
        rows(c, (9, 11), &[('o', body[1]), ('y', body[3])], &["yyy.", ".ooo", "..o."]);
        if n == 2 {
            // A spring waits for what will sit on it.
            for k in 0..4 {
                c.rect(5 + k % 2, 8 - k * 2, 4, 1, STEEL[3]);
                c.set(5 + (k + 1) % 2 * 3, 7 - k * 2, STEEL[1]);
            }
        } else {
            part(c, |c| {
                ball(c, (6.0, 6.0), (3.7, 3.6), &YELLOW, 0.4);
                rows(c, (1, 6), &[('r', RED[3]), ('d', RED[2])], &["rrr", ".dd"]);
            });
            c.rect(5, 5, 1, 2, DARK);
        }
        for (k, x) in [(0, 7.5), (1, 14.5)] {
            if n != 0 || k == 1 {
                part(c, |c| {
                    ball(c, (x, 17.0), (2.3, 2.3), &RED, 0.6);
                    c.set(x as i32, 16, BRASS[4]);
                });
            }
        }
    })
}

/// Fireflies, who may leave whenever they like: there is no lid.
fn jar() -> Canvas {
    const GLASS: Tones = [0x1E4A54, 0x2F6E5E, 0x5E9E58, 0xA6D65E, 0xE8FF9C];
    made(16, 22, |c| {
        for (x, y) in cells(2, 5, 12, 15) {
            let edge = x == 2 || x == 13 || y == 19;
            if (x == 2 || x == 13) && (y == 5 || y == 19) {
                continue;
            }
            let near = (x as f32 - 7.5).hypot(y as f32 - 14.0) / 9.0;
            let twig = (x == 9 || x == 10 && y > 11) && y > 8;
            let leaf = (10..12).contains(&x) && (9..11).contains(&y) || (7..9).contains(&x) && y == 12;
            let color = if edge { 0xB6DCC0 } else if x == 4 && y < 15 { 0xF4FFE0 } else if twig { 0x2C4A40 } else if leaf { 0x3C7A48 } else { tone(&GLASS, 3.5 - near * 2.6, x, y) };
            c.glow(x, y, color);
        }
        c.rect(3, 3, 10, 2, STEEL[3]);
        c.rect(3, 3, 10, 1, STEEL[4]);
    })
}

/// A stool from a piano that is no more. It still turns.
pub fn stool() -> Canvas {
    made(38, 24, |c| {
        part(c, |c| {
            rod_of(c, &[(19.0, 16.0), (8.0, 18.0), (5.0, 22.0)], 1.4, &TIMBER);
            rod_of(c, &[(19.0, 16.0), (30.0, 18.0), (33.0, 22.0)], 1.4, &TIMBER);
        });
        part(c, |c| {
            rod(c, (19.5, 11.0), (19.5, 20.0), 1.8, &BRASS);
            for y in [15, 17, 19] {
                c.rect(17, y, 5, 1, BRASS[1]);
            }
        });
        part(c, |c| rod(c, (19.0, 19.0), (19.0, 22.0), 1.4, &TIMBER));
        part(c, |c| drum(c, 19.0, (9.0, 12.0), (9.5, 3.2), |_, _| (TIMBER, -0.4), &RED));
    })
}

/// Two chairs, a blanket of everything, a torch: here he sleeps, if he does.
pub fn nest() -> Canvas {
    made(92, 78, |c| {
        // The backs of the chairs.
        for (x, turned) in [(5, false), (68, true)] {
            part(c, |c| {
                for px in [x, x + 15] {
                    beam(c, (px, 4), (4, 72), &OAK);
                    ball(c, (px as f32 + 2.0, 3.5), (2.6, 2.6), &OAK, 0.6);
                }
                beam(c, (x + 4, 7), (11, 4), &OAK);
                let _ = turned;
            });
        }
        // It is warm inside.
        for (x, y) in cells(14, 24, 64, 52) {
            let near = ((x as f32 - 46.0) / 27.0).hypot((y as f32 - 58.0) / 27.0);
            c.glow(x, y, tone(&[0x451A3C, 0x86323E, 0xD0683E, 0xFFB054, 0xFFE49A], 4.5 - near * 3.2, x, y));
        }
        // A pillow, and a book that is too good to sleep.
        part(c, |c| {
            ball(c, (33.0, 60.0), (13.0, 7.5), &CREAM, 0.2);
            ball(c, (57.0, 62.0), (11.0, 6.5), &TEAL, 0.5);
        });
        // The torch hangs from the blanket.
        for y in 26..32 {
            c.set(46, y, 0x6A2A3C);
        }
        for (x, y) in cells(28, 46, 37, 14) {
            let (dx, k) = ((x as f32 - 46.0).abs(), (y - 46) as f32);
            if dx < 4.0 + k * 0.8 && (x + y) % 2 == 0 {
                c.glow(x, y, 0xFFF4C4);
            }
        }
        part(c, |c| {
            rod(c, (46.5, 34.0), (46.5, 41.0), 2.2, &RED);
            rod(c, (46.5, 42.0), (46.5, 44.0), 3.6, &STEEL);
            c.rect(44, 45, 6, 1, 0xFFFBE0);
        });
        // The blanket: it sags between the chairs, and is open in the middle.
        part(c, |c| {
            for (x, y) in cells(1, 9, 90, 68) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let u = (px - 46.0) / 45.0;
                let flare = 0.86 + py / 77.0 * 0.14;
                let sag = if u.abs() > 0.78 { 10.0 + (u.abs() - 0.78) * 16.0 } else { 23.0 - (u / 0.78).powi(2) * 13.0 };
                if py < sag || u.abs() > flare {
                    continue;
                }
                let open = ((py - 31.0) / 46.0).max(0.0).powf(0.6) * 0.62;
                if u.abs() < open {
                    continue;
                }
                let fold = (u.signum() * (u.abs() - open) * 26.0 + py * 0.05).sin() * 0.6;
                // The pieces lie along the folds.
                let gx = ((u / flare * 4.0) + 20.0).floor() as i32;
                let bow = py - sag;
                let gy = (bow / 13.0) as i32;
                let tones: &Tones = [&NIGHT, &PLUM, &SKY, &NIGHT, &RED, &ROOF, &NIGHT, &PLUM, &BRASS][(hash(gx, gy, 33) % 9) as usize];
                let seam = ((u / flare * 4.0) + 20.0).fract() < 0.1 || bow % 13.0 < 1.0;
                let hem = open > 0.0 && u.abs() < open + 0.055;
                let level = 2.4 + fold - seam as i32 as f32 * 0.9 - (u + 0.2).max(0.0) * 0.6 - if bow < 2.0 { -0.9 } else { 0.0 };
                if hem {
                    c.glow(x, y, tone(&BRASS, 3.6, x, y));
                } else {
                    c.set(x, y, tone(tones, level, x, y));
                }
            }
        });
        // Pegs hold it.
        for x in [22, 68] {
            part(c, |c| rows(c, (x, 9), &[('a', RULER[3]), ('b', RULER[1])], &["ab", "ab", "ab", "bb", "a."]));
        }
        // His other goggles.
        for y in 10..14 {
            c.set(76, y, TIMBER[0]);
        }
        part(c, |c| {
            for x in [72.5, 80.5] {
                disc(c, (x, 17.0), (3.6, 3.6), |dx, dy, _, _| if dx * dx + dy * dy > 0.45 { BRASS[2] } else if dx + dy < 0.0 { SKY[4] } else { SKY[3] });
            }
        });
        // What he threw off when he had an idea: it has rings like his tail.
        part(c, |c| {
            for (x, y) in cells(24, 62, 48, 15) {
                let (px, py) = ((x as f32 - 48.0) / 23.0, (y as f32 - 70.0) / 6.5);
                let bump = (px * 6.0 + 1.0).sin() * 0.2;
                if px * px + (py + bump).powi(2) < 1.0 {
                    let ring = ((x as f32 + (py + bump) * 3.0) / 7.0) as i32 % 2 == 0;
                    let fold = ((px * 11.0) + py).sin() * 0.4;
                    c.set(x, y, tone(if ring { &STEEL } else { &ROOF }, 2.6 - (py + bump) * 1.1 + fold, x, y));
                }
            }
        });
    })
}

/// A bathtub without one side. It has wheels, for reasons he forgot.
pub fn tub() -> Canvas {
    const ENAMEL: Tones = [0x6C6396, 0x9A94C0, 0xC8C6E0, 0xEDEAF2, 0xFFFFFA];
    made(94, 62, |c| {
        // The pipe of the shower, which gives light now.
        part(c, |c| {
            rod_of(c, &[(83.0, 26.0), (83.0, 7.0), (80.0, 4.0), (73.0, 4.5)], 1.5, &BRASS);
            rows(c, (69, 5), &[('a', BRASS[3]), ('b', BRASS[2]), ('d', BRASS[1])], &["..ab..", ".aabb.", "aabbdd"]);
        });
        bulb(c, (72, 9), &YELLOW, false);
        let left = |y: f32| 4.0 + ((y - 15.0).max(0.0) / 44.0).powf(2.4) * 15.0;
        let right = |y: f32| 89.0 - ((y - 18.0).max(0.0) / 41.0).powf(2.4) * 15.0;
        let rim = |x: f32| {
            let u = (x - 46.0) / 42.0;
            23.0 - u.abs().powf(2.6) * if u < 0.0 { 9.0 } else { 6.0 }
        };
        // Outside, as far as one sees it.
        part(c, |c| {
            for (x, y) in cells(1, 10, 92, 52) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                if py > rim(px) && px > left(py) - 2.0 && px < right(py) + 2.0 {
                    c.set(x, y, tone(&SKY, 2.2 - (px - 46.0) / 60.0, x, y));
                }
            }
        });
        for (x, y) in cells(1, 10, 92, 52) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            if py > rim(px) && px > left(py) + 1.5 && px < right(py) - 1.5 {
                let near = ((px - left(py)).min(right(py) - px) / 16.0).min(1.0);
                let deep = py - rim(px);
                let level = 1.4 + near * 1.5 - deep / 34.0 * 0.9 + (px < 30.0) as i32 as f32 * 0.0;
                c.set(x, y, tone(&ENAMEL, level, x, y));
            }
        }
        // Where the water once stood.
        for x in 10..82 {
            if c.get(x, 36) != 0 && x % 5 != 0 {
                c.blend(x, 36, 0x8C86B8, 120);
            }
        }
        // The rim goes round, and down where he sawed.
        part(c, |c| {
            let back: Vec<P> = (0..=28).map(|n| 4.0 + n as f32 * 3.04).map(|x| (x, rim(x))).collect();
            rod_of(c, &back, 2.0, &CREAM);
            for side in [left as fn(f32) -> f32, right] {
                let cut: Vec<P> = (0..=12).map(|n| 16.0 + n as f32 * 3.5).map(|y| (side(y), y)).collect();
                rod_of(c, &cut, 1.6, &CREAM);
            }
        });
        // A mattress with stripes, and two things to lean on.
        part(c, |c| {
            for (x, y) in cells(14, 45, 66, 14) {
                let px = x as f32;
                let puff = ((px - 47.0) / 33.0).abs().powf(6.0) * 5.0;
                if y as f32 >= 45.0 + puff {
                    let stripe = (x + (y - 45) / 5) % 9 < 2;
                    let level = 3.0 - (y as f32 - 45.0 - puff) * 0.13 - (px - 47.0) / 80.0;
                    c.set(x, y, tone(if stripe { &CREAM } else { &RED }, level, x, y));
                }
            }
        });
        part(c, |c| ball(c, (19.0, 40.0), (8.5, 8.0), &PLUM, 0.2));
        part(c, |c| {
            // A cushion, with its four corners.
            for (x, y) in cells(64, 32, 19, 18) {
                let (dx, dy) = ((x as f32 + 0.5 - 73.0) / 8.0, (y as f32 + 0.5 - 41.0) / 7.5);
                let (ax, ay) = (dx.abs(), dy.abs());
                if ax.max(ay) < 0.86 + ax.min(ay).powi(2) * 0.24 {
                    c.set(x, y, tone(&BRASS, 2.7 - dx * 0.7 - dy * 0.8, x, y));
                }
            }
            rows(c, (70, 38), &[('r', RED[2])], &["...r...", "..rrr..", "rrrrrrr", ".rrrrr.", ".rr.rr."]);
        });
    })
}

/// What is before those who sit in the tub.
pub fn tub_lip() -> Canvas {
    made(94, 12, |c| {
        for x in [24.0, 70.0] {
            part(c, |c| {
                hoop(c, (x, 5.0), (5.5, 5.5), 2.0, &RED);
                c.rect(x as i32 - 3, 6, 7, 1, STEEL[3]);
                c.rect(x as i32, 3, 1, 7, STEEL[3]);
                ball(c, (x + 0.5, 6.0), (1.8, 1.8), &BRASS, 0.8);
            });
        }
        part(c, |c| {
            for (x, y) in cells(12, 1, 70, 6) {
                let u = (x as f32 - 46.5) / 34.0;
                if (y as f32) < 6.5 - u.abs().powf(4.0) * 5.5 {
                    c.set(x, y, tone(&SKY, 2.9 - (y - 1) as f32 * 0.4 - u * 0.5, x, y));
                }
            }
            rod(c, (13.0, 1.5), (80.0, 1.5), 1.2, &CREAM);
        });
    })
}
