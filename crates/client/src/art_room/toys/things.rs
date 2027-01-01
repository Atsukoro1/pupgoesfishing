//! What has gathered around the machine.

use super::kit::*;
use crate::art_props::Tones;
use crate::art_toys::{self, Moment};
use crate::canvas::Canvas;
use pup_shared::toys::State;

/// A string of bulbs along the rafters, no two of a kind: where, and how each
/// shines.
pub const BULBS: [((i32, i32), u32); 7] = [
    ((48, 97), 0xFFC060),
    ((74, 76), 0xFF7A60),
    ((97, 58), 0xFFD060),
    ((118, 41), 0xFF8AB0),
    ((266, 38), 0xFFC060),
    ((306, 69), 0xD8E070),
    ((328, 87), 0xFF7A60),
];

pub fn tones_of(x: i32) -> &'static Tones {
    const PINK: Tones = [0x8A2A60, 0xC8487C, 0xFF7FA6, 0xFFB2C4, 0xFFEDF0];
    const GREEN: Tones = [0x3A6A3C, 0x66A044, 0xA8D84E, 0xDDF58C, 0xFBFFDC];
    match x {
        74 | 328 => &RED,
        118 => &PINK,
        306 => &GREEN,
        _ => &YELLOW,
    }
}

/// Faces of clocks, each with a time of its own.
pub fn clocks(c: &mut Canvas) {
    for (x, y, r, hands, rim) in [(222, 97, 8.5, (2.0f32, 5.2f32), &STEEL), (287, 62, 7.5, (4.0, 0.6), &RED)] {
        let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
        part(c, |c| {
            disc(c, (cx, cy), (r, r), |dx, dy, x, y| tone(&CREAM, 3.2 - dx * 0.5 - dy * 0.6, x, y));
            hoop(c, (cx, cy), (r, r), 2.0, rim);
            for n in 0..4 {
                let a = n as f32 * std::f32::consts::FRAC_PI_2;
                c.set((cx + a.cos() * (r - 3.0)) as i32, (cy + a.sin() * (r - 3.0)) as i32, NIGHT[1]);
            }
            for (a, long) in [(hands.0, r - 5.0), (hands.1, r - 4.0)] {
                c.line((x, y), ((cx + a.cos() * long) as i32, (cy + a.sin() * long) as i32), DARK);
            }
        });
    }
}

/// The shadows of what stands around.
pub fn shadows(c: &mut Canvas) {
    for (at, size) in [
        ((155, 140), (34, 5)),
        ((204, 151), (22, 6)),
        ((95, 159), (46, 6)),
        ((303, 179), (46, 6)),
        ((38, 166), (25, 7)),
        ((128, 188), (20, 5)),
        ((104, 188), (12, 4)),
        ((262, 124), (20, 4)),
        ((304, 131), (20, 4)),
        ((52, 237), (32, 5)),
        ((344, 250), (30, 7)),
        ((246, 148), (18, 5)),
    ] {
        shadow(c, at, size);
    }
}

/// What he dropped a minute ago.
pub fn litter(c: &mut Canvas) {
    part(c, |c| {
        rod(c, (170.0, 172.0), (176.0, 175.0), 1.3, &RED);
        rod(c, (177.0, 175.5), (181.0, 177.5), 0.7, &STEEL);
    });
}

/// Dice on the lid of the tin: whoever throws more may drive.
pub fn dice() -> Canvas {
    let mut state = State::new(0).unwrap();
    if let State::Dice { faces, .. } = &mut state {
        *faces = [5, 3];
    }
    let art = art_toys::draw(&state, Moment { age: 9.0, ..Default::default() });
    let mut c = Canvas::new(art.w, 62);
    c.draw(&art, 0, -18, false);
    c
}

/// The case he came with. It has never been packed again.
pub fn suitcase() -> Canvas {
    made(40, 48, |c| {
        part(c, |c| {
            for (x, y) in cells(1, 7, 38, 40) {
                let corner = (x < 3 || x > 36) && (y == 7 || y == 46);
                if corner {
                    continue;
                }
                let strap = (6..10).contains(&x) || (30..34).contains(&x);
                let metal = (x < 4 || x > 35) && (!(11..43).contains(&y) || (30..34).contains(&y));
                let level = if y < 31 { 2.9 - (x - 2) as f32 / 70.0 } else if y == 31 { 3.7 } else { 2.2 - (y - 32) as f32 * 0.06 };
                let tones = if metal { &BRASS } else if strap { &TIMBER } else { &COCOA };
                c.set(x, y, tone(tones, level - (strap && y > 31) as i32 as f32 * 0.3, x, y));
            }
            c.rect(2, 37, 36, 1, COCOA[0]);
            // Where it has been: a star, a wave.
            rows(c, (12, 33), &[('b', SKY[2]), ('y', YELLOW[3]), ('w', CREAM[3]), ('d', SKY[1])], &["bbbbbbb", "bbbybbb", "bbyyybb", "bbbybbb", "bwwbbww", "ddwwwdd", "ddddddd"]);
            rows(c, (22, 35), &[('r', RED[3]), ('w', CREAM[4]), ('d', RED[2])], &[".rrrr.", "rrwwrr", "rwrrwr", "rrwwrd", "rrrrdd", ".dddd."]);
        });
        let art = art_toys::draw(&State::new(4).unwrap(), Moment::default());
        c.draw(&art, 0, -6, false);
    })
}

/// A tin of paint, and his old jacket so that one sits well.
pub fn bucket() -> Canvas {
    made(30, 26, |c| {
        drum(c, 15.0, (9.0, 21.0), (10.5, 3.2), |dx, v| {
            let drip = v < 0.3 + (dx * 9.0).sin() * 0.22;
            if drip { (SKY, 0.3) } else { (STEEL, 0.0) }
        }, &STEEL);
        part(c, |c| {
            ball(c, (15.0, 7.5), (12.5, 4.6), &RED, 0.1);
            for k in 0..3 {
                c.rect(8 + k * 6, 8 + k % 2, 4, 1, RED[1]);
            }
            c.set(20, 6, BRASS[3]);
        });
    })
}

/// The bar before the line, `down` of the way closed.
pub fn barrier(down: f32) -> Canvas {
    made(58, 58, |c| {
        let a = 1.3 - down * 1.25;
        let at = |r: f32| (47.0 - a.cos() * r, 33.0 - a.sin() * r);
        part(c, |c| {
            beam(c, (45, 30), (5, 26), &OAK);
            c.rect(42, 53, 11, 4, TIMBER[2]);
            c.rect(42, 53, 11, 1, TIMBER[3]);
        });
        part(c, |c| {
            for n in 0..6 {
                rod(c, at(n as f32 * 7.0 - 6.0), at(n as f32 * 7.0 + 1.0), 2.1, if n % 2 == 0 { &RED } else { &CREAM });
            }
        });
        part(c, |c| ball(c, (47.0, 33.0), (2.6, 2.6), &BRASS, 0.8));
    })
}

/// A sign from some street, without a word on it, is the signal of the line.
pub fn signal() -> Canvas {
    made(30, 54, |c| {
        part(c, |c| {
            rod(c, (15.0, 20.0), (15.0, 51.0), 1.6, &STEEL);
            c.rect(10, 49, 11, 4, TIMBER[2]);
            c.rect(10, 49, 11, 1, TIMBER[3]);
        });
        part(c, |c| {
            disc(c, (15.0, 17.0), (10.5, 10.5), |dx, dy, x, y| {
                let bar = dy.abs() < 0.2 && dx.abs() < 0.66;
                let rim = dx * dx + dy * dy > 0.8;
                let dent = (dx - 0.5).hypot(dy - 0.5) < 0.16;
                tone(if bar || rim { &CREAM } else { &RED }, 2.7 - dx * 0.7 - dy * 0.7 - dent as i32 as f32, x, y)
            });
        });
        for (x, y) in [(15, 9), (15, 24)] {
            c.set(x, y, STEEL[1]);
        }
        rows(c, (12, 2), &[('b', BRASS[2]), ('d', BRASS[1])], &["..b....", ".......", ".......", ".......", "bbbdddd"]);
    })
}

/// He found the bin first, and everything else in it.
pub fn bin() -> Canvas {
    made(70, 74, |c| {
        // A horn, the plan of a whale, and a fish that somebody has eaten.
        part(c, |c| {
            rod(c, (31.0, 30.0), (27.0, 16.0), 1.6, &BRASS);
            for k in 0..7 {
                let t = k as f32;
                rod(c, (27.0 - t * 0.35, 16.0 - t), (27.1 - t * 0.35, 15.9 - t), 1.6 + t * 0.55, &BRASS);
            }
        });
        part(c, |c| {
            rod(c, (47.0, 30.0), (54.0, 9.0), 3.4, &SKY);
            disc(c, (54.4, 8.0), (3.4, 2.4), |dx, dy, _, _| if dx * dx + dy * dy < 0.3 { SKY[0] } else { SKY[4] });
        });
        part(c, |c| {
            rod(c, (40.0, 32.0), (39.0, 12.0), 0.8, &CREAM);
            for k in 0..3 {
                let y = 17.0 + k as f32 * 4.0;
                rod(c, (36.0 + k as f32 * 0.4, y - 1.5), (43.0 - k as f32 * 0.4, y - 1.0), 0.7, &CREAM);
            }
            rows(c, (36, 5), &[('w', CREAM[4]), ('c', CREAM[2]), ('k', DARK)], &["..ww..", ".wwwc.", "wwkwwc", "wwwwcc", ".wwcc.", "..cc.."]);
        });
        part(c, |c| {
            drum(c, 41.0, (31.0, 65.0), (22.0, 6.5), |dx, v| {
                let hoop = (0.05..0.11).contains(&v) || (0.5..0.55).contains(&v) || v > 0.94;
                let groove = (dx.asin() * 13.0).sin() * 0.45;
                (STEEL, if hoop { 0.9 } else { groove - 0.15 })
            }, &[DARK, 0x241A42, 0x30264E, 0x3A3060, 0x8C92B8]);
        });
        // What is in it is in it: the rim in front of it.
        for (x, y) in cells(20, 30, 43, 9) {
            let (dx, dy) = ((x as f32 + 0.5 - 41.0) / 22.0, (y as f32 + 0.5 - 31.0) / 6.5);
            let far = dx * dx + dy * dy;
            if dy > 0.0 && (0.78..=1.0).contains(&far) {
                c.set(x, y, tone(&STEEL, 3.6 - dx, x, y));
            }
        }
        part(c, |c| rod_of(c, &[(20.0, 45.0), (16.0, 46.0), (16.0, 51.0), (20.0, 52.0)], 1.2, &STEEL));
        // The lid, and his hand on it.
        part(c, |c| {
            disc(c, (12.0, 59.0), (10.5, 13.0), |dx, dy, x, y| {
                let far = (dx * dx + dy * dy).sqrt();
                let ring = ((far * 7.0) as i32 % 3 == 0) as i32 as f32;
                tone(&STEEL, 2.5 - dx * 0.8 - dy * 0.8 + ring * 0.5 + (far > 0.88) as i32 as f32 * 0.5, x, y)
            });
        });
        part(c, |c| rod_of(c, &[(10.0, 55.0), (13.0, 57.0), (13.0, 61.0), (10.0, 63.0)], 1.1, &BRASS));
    })
}

/// Music, light in a jar, the bar before the line, and steam over his cup.
pub fn moving(ms: u32) -> Vec<(Canvas, i32, i32)> {
    let mut all = Vec::new();
    let ball = art_toys::draw(&State::Ball, Moment { turned: 0.9, ..Default::default() });
    all.push(super::rails::standing(&ball, 95 - 20, 106 - 36, 161));
    let music = art_toys::draw(&State::Boombox { tape: Some(0) }, Moment { clock: ms, ..Default::default() });
    all.push((music, 246 - 20, 153));
    // The bar goes down before the train comes, and up behind it.
    let down = super::rails::near_door(ms);
    let bar = barrier((down * 6.0).round() / 6.0);
    let (w, _) = (bar.w, bar.h);
    all.push((bar, 167 - 47, 239));
    let _ = w;
    // The lamp on the sign.
    let red = down > 0.1 && ms / 400 % 2 == 0;
    let lamp = made(7, 7, |c| {
        for (x, y) in cells(1, 1, 5, 5) {
            if (x - 3).abs() + (y - 3).abs() < 4 {
                let t = if red { if x + y < 6 { YELLOW[4] } else { RED[3] } } else if x + y < 6 { RED[2] } else { RED[1] };
                if red { c.glow(x, y, t) } else { c.set(x, y, t) }
            }
        }
    });
    all.push(super::rails::standing(&lamp, 217 - 3, 240 - 54 - 1, 240));
    // His cup is still hot.
    for n in 0..2u32 {
        let age = ((ms + n * 900) % 1800) as f32 / 1800.0;
        let mut c = Canvas::new(5, 5);
        let sway = ((age * 6.0 + n as f32).sin() * 1.4) as i32;
        for (x, y) in [(2 + sway, 1), (2 + sway, 2), (2, 3)] {
            if age < 0.7 || (x + y) % 2 == 0 {
                c.set(x, y, 0xE8DCF0);
            }
        }
        all.push(super::rails::standing(&c, 179, (145.0 - age * 10.0) as i32, 161));
    }
    // Fireflies in the jar, and one that is out.
    for n in 0..4u32 {
        let t = ms as f32 / 1000.0 * (0.5 + n as f32 * 0.13) + n as f32 * 2.1;
        if (t * 1.7).sin() < -0.55 {
            continue;
        }
        let (x, y) = match n {
            3 => (160.0 + (t * 0.7).sin() * 18.0, 95.0 + (t * 1.1).cos() * 4.0),
            _ => (141.5 + t.sin() * 3.6, 109.0 + (t * 1.3).cos() * 4.5),
        };
        let mut c = Canvas::new(3, 3);
        c.glow(1, 1, 0xFFFFE0);
        for (x, y) in [(0, 1), (2, 1), (1, 0), (1, 2)] {
            c.glow(x, y, 0xE4F870);
        }
        all.push(super::rails::standing(&c, x as i32 - 1, y as i32 - 1, 144));
    }
    all
}
