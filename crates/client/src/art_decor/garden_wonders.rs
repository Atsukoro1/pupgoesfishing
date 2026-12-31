//! Things to marvel at: pups of snow and stone, fountains and a telescope.

use super::garden::{
    BERRY, CREAM, GOLD, Pen, ROSE, SNOW, ball, inks, level_off, paint, part, poly, sparks, turned, upright,
};
use crate::art_props::{
    APRICOT, CORAL, FUR, ICE, LILAC, MINT, PLUM, Sprite, Tones, pick, prism, roundness, sprite, tube,
};
use crate::art_pup::{self, Act, Arm, Frame};
use crate::canvas::{Canvas, LIT, bayer};
use pup_shared::look::presets;
use pup_shared::map::{hash, noise};
use pup_shared::proto::Dir;
use std::f32::consts::{PI, TAU};

// --- pups of snow --------------------------------------------------------------

pub fn snow_pup(look: usize) -> Sprite {
    if look % 2 == 0 { snow_guard() } else { snow_sleeper() }
}

/// Sits very straight and watches the garden until spring.
fn snow_guard() -> Sprite {
    let mut c = Canvas::new(42, 52);
    // A twig for a tail, and one that points at something interesting.
    part(&mut c, |c| {
        tube(c, &PLUM, 30, |t| (30.0 + t * 8.0, 37.0 - t * 9.0, 1.2 - t * 0.4));
        tube(c, &PLUM, 12, |t| (34.0 + t * 4.0, 33.0 - t * 1.0, 0.8));
    });
    part(&mut c, |c| ball(c, (20.0, 37.6), (12.4, 9.8), &SNOW, 0.3));
    // Paws in front, with toes pressed in.
    for x in [14.0, 26.0] {
        part(&mut c, |c| ball(c, (x, 44.6), (5.0, 3.4), &SNOW, 0.7));
        c.set(x as i32 - 1, 45, SNOW[1]);
        c.set(x as i32 + 2, 45, SNOW[1]);
    }
    for (y, tones) in [(33, &BERRY), (38, &GOLD)] {
        part(&mut c, |c| c.rect(19, y, 2, 2, tones[2]));
    }
    // Ears of snow hang down and are dusted once more.
    for side in [-1.0f32, 1.0] {
        part(&mut c, |c| {
            paint(c, |x, y| {
                let (u, v) = ((x as f32 - 20.0) * side - 11.4, y as f32 - 18.0);
                let (dx, dy) = ((u - v * 0.22) / 3.8, v / 8.4);
                (dx * dx + dy * dy <= 1.0).then(|| pick(&SNOW, roundness(dx * side, dy) - 0.7))
            })
        });
    }
    part(&mut c, |c| ball(c, (20.0, 17.0), (11.0, 9.6), &SNOW, 0.4));
    ball(&mut c, (20.0, 20.6), (5.6, 4.2), &SNOW, 1.6);
    for x in [14, 24] {
        c.stamp(x, 13, &["kkk", "k4k", "kkk"], false, inks(&SNOW, &SNOW));
        c.set(x, 13, 0xFFFFFF);
        c.set(x + 1, 14, PLUM[0]);
    }
    // A cone of ice cream was nearer than a carrot.
    part(&mut c, |c| c.stamp(18, 16, &["33333", ".322.", "..2.."], false, inks(&APRICOT, &APRICOT)));
    c.stamp(17, 21, &["k.k.k", ".k.k."], false, inks(&SNOW, &SNOW));
    for x in [11, 27] {
        c.rect(x, 18, 2, 1, 0xF4B5CB);
    }
    // The scarf was knitted by someone who did not want to stop.
    part(&mut c, |c| {
        for x in 9..=31 {
            let sag = ((x as f32 - 20.0) / 11.5).powi(2);
            let y = 28.0 - sag * 3.0;
            for k in 0..4 {
                let tones = if (x + k) / 3 % 2 == 0 { &CORAL } else { &CREAM };
                c.set(x, y as i32 + k, pick(tones, 3.6 - k as f32 * 0.6 - (x - 9) as f32 / 26.0));
            }
        }
        for y in 29..45 {
            for x in 26..31 {
                let tones = if (y - 29) / 3 % 2 == 0 { &CORAL } else { &CREAM };
                let end = y == 44 && x % 2 == 0;
                if !end {
                    c.set(x - (y - 29) / 8, y, pick(tones, 3.4 - (x - 26) as f32 * 0.35));
                }
            }
        }
    });
    // A robin has found the best place.
    part(&mut c, |c| {
        c.stamp(17, 2, &["..222..", ".22k2y.", "22233..", "223332.", ".2333..", "..b.b.."], true, inks(&BERRY, &PLUM))
    });
    level_off(&mut c, 47);
    sprite(c, (20, 47), 0.0, 14)
}

/// Rolled itself up and was snowed on.
fn snow_sleeper() -> Sprite {
    let mut c = Canvas::new(50, 40);
    part(&mut c, |c| ball(c, (28.0, 24.6), (17.4, 11.6), &SNOW, 0.2));
    // The tail lies around it and ends beside the nose.
    part(&mut c, |c| {
        tube(c, &SNOW, 90, |t| {
            let a = 0.1 + t * 1.75;
            (27.0 + a.cos() * 17.0, 24.0 + a.sin() * 8.8, 3.6 + (t * PI).sin() * 1.0)
        })
    });
    part(&mut c, |c| ball(c, (14.0, 24.6), (10.6, 9.0), &SNOW, 0.5));
    ball(&mut c, (11.4, 28.2), (5.4, 3.8), &SNOW, 1.6);
    for (x, lean, lift) in [(4.8f32, -0.24f32, -0.5), (24.4, 0.28, -0.9)] {
        part(&mut c, |c| {
            paint(c, |px, py| {
                let v = py as f32 - 24.0;
                let (dx, dy) = ((px as f32 - x - v * lean) / 3.3, v / 7.0);
                (dx * dx + dy * dy <= 1.0).then(|| pick(&SNOW, roundness(dx, dy) + lift))
            })
        });
    }
    c.stamp(8, 22, &["k..k....k..k", ".kk......kk."], false, inks(&SNOW, &SNOW));
    c.stamp(12, 25, &["kkkk", ".kk.", "k..k", ".kk."], false, inks(&SNOW, &SNOW));
    for x in [8, 18] {
        c.rect(x, 25, 2, 1, 0xF4B5CB);
    }
    // A knitted cap with a bobble against the cold.
    part(&mut c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x as f32 - 15.0 - (17.0 - y as f32) * 0.3) / 9.0, (y as f32 - 18.0) / 9.6);
            (dx * dx + dy * dy <= 1.0 && y <= 18).then(|| {
                let row = (18 - y) / 3 % 2 == 0;
                pick(if row { &MINT } else { &CREAM }, roundness(dx, dy) - ((x + y) % 3 == 0) as i32 as f32 * 0.6)
            })
        })
    });
    part(&mut c, |c| {
        for x in 5..25 {
            for y in 16..20 {
                c.set(
                    x,
                    y - ((x - 15) * (x - 15) < 50) as i32,
                    pick(&CREAM, 4.0 - (x % 2) as f32 - (x - 5) as f32 / 14.0),
                );
            }
        }
    });
    part(&mut c, |c| ball(c, (18.6, 7.4), (3.6, 3.4), &CREAM, 0.6));
    // Its bone, so that nobody else dreams of it.
    part(&mut c, |c| {
        c.stamp(24, 32, &["33.......33", "44444444444", "33333333332", "32.......22"], false, inks(&FUR, &FUR))
    });
    level_off(&mut c, 35);
    sprite(c, (25, 35), 0.0, 20)
}

/// Snow glitters here and there.
pub fn glitter(pen: &mut Pen, look: usize) {
    let (wide, high) = if look % 2 == 0 { (20, 36) } else { (30, 20) };
    for n in 0..3 {
        let time = pen.it.clock as i32 + n * 520;
        let (turn, age) = (time / 1560, time % 1560);
        let x = (hash(n, turn, 760) % wide) as i32 - wide as i32 / 2;
        let up = 4 + (hash(n, turn, 761) % high) as i32;
        if age < 360 {
            pen.glow(x, up, 0xFFFFFF);
            if (90..270).contains(&age) {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    pen.glow(x + dx, up + dy, 0xD6E9FF);
                }
            }
        }
    }
}

// --- statues -------------------------------------------------------------------

/// A real pup turned into something else: every pixel keeps its light and
/// loses its colour.
fn petrified(breed: usize, frame: Frame, dir: Dir, tones: &Tones) -> Canvas {
    let mut art = art_pup::draw(&presets()[breed].1, dir, frame, false);
    for y in 0..art.h {
        for x in 0..art.w {
            let p = art.get(x, y);
            if p < LIT {
                continue;
            }
            let light = ((p >> 16 & 255) * 3 + (p >> 8 & 255) * 5 + (p & 255) * 2) as f32 / 2550.0;
            // The light of the stone comes from the top left as well.
            let across = (x - art_pup::FEET.0) as f32 / 14.0;
            let grain = (noise(x, y, 3, 765) - 0.5) * 0.7;
            art.set(x, y, pick(tones, light * 4.4 + 0.4 - across * 0.7 + grain));
        }
    }
    art
}

/// The block that a statue stands on: from row `top` on, with a base.
fn pedestal(c: &mut Canvas, top: i32, tones: &Tones) {
    part(c, |c| {
        for y in top..60 {
            let half = if y < top + 3 || y > 55 { 11 } else { 9 };
            for x in 19 - half..=19 + half {
                let across = (x - 19) as f32 / half as f32;
                let level = 3.2 - (across + 0.3).max(0.0) * 1.5 + (y == top || y == 56) as i32 as f32
                    - (y == top + 3 || y == 59) as i32 as f32
                    + (noise(x, y, 3, 766) - 0.5) * 0.9;
                c.set(x, y, pick(tones, level));
            }
        }
    });
}

pub fn statue(look: usize) -> Sprite {
    let mut c = Canvas::new(40, 65);
    match look % 3 {
        0 => {
            // It has always been here. Somebody comes and changes its bib.
            pedestal(&mut c, 47, &STONE);
            guardian(&mut c);
            for (x, y, wide, long) in [(7, 47, 9, 3), (25, 47, 6, 5), (27, 56, 4, 3), (11, 57, 5, 2)] {
                for dx in 0..wide {
                    let down = long - (dx * 2 - wide + 1i32).abs() * long / (wide + 1);
                    for k in 0..down {
                        c.set(x + dx, y + k, MINT[if k == 0 { 3 } else { 2 }]);
                    }
                }
            }
            c.stamp(17, 51, &["1.1.1", ".....", ".111.", "11111"], false, inks(&STONE, &STONE));
            // A biscuit has been left for it, and a bird that is not afraid.
            part(&mut c, |c| c.stamp(3, 56, &["33.33", "33333", "22.22"], false, inks(&APRICOT, &APRICOT)));
            part(&mut c, |c| {
                c.stamp(17, 2, &["..33..", ".34k3y", "33443.", "23443.", ".222..", ".b.b.."], false, inks(&ICE, &PLUM))
            });
        }
        1 => {
            // The greatest catch of all time, slightly exaggerated.
            pedestal(&mut c, 47, &PLUM);
            let proud = Act { arm: Arm::Cheer, ..Act::default() };
            c.draw(&petrified(3, Frame::Act(proud), Dir::Down, &GOLD), 1, 6, false);
            part(&mut c, |c| {
                c.stamp(
                    4,
                    18,
                    &[
                        "...3.....2333.........",
                        "..33...3344443333.....",
                        "...33.33444443333332..",
                        "...33334444433333k4332",
                        "...3333344433333333332",
                        "..3333323433333333k22.",
                        "..32.3222233332222221.",
                        "..2....2222222222.....",
                        ".........33.22........",
                        "..........2...........",
                    ],
                    false,
                    inks(&GOLD, &GOLD),
                )
            });
            part(&mut c, |c| c.rect(13, 51, 13, 4, GOLD[3]));
            c.stamp(14, 52, &["1.11.1.111", "11.1.11.1."], false, inks(&GOLD, &GOLD));
            sparks(&mut c, 0xFFFFFF, &[(11, 20), (12, 19), (23, 22)]);
        }
        _ => {
            // Grown, not carved: it sings to the moon that shines through it.
            part(&mut c, |c| {
                prism(c, (12.0, 60.0), -7.0, 14.0, 4.0, &ICE, 0xE9FBFF);
                prism(c, (27.0, 60.0), 6.0, 12.0, 4.0, &LILAC, 0xF6E9FF);
            });
            part(&mut c, |c| singer(c));
            part(&mut c, |c| {
                prism(c, (18.0, 60.0), -1.0, 8.0, 5.0, &LILAC, 0xF6E9FF);
                prism(c, (30.0, 60.0), 3.0, 6.0, 3.0, &ICE, 0xE9FBFF);
                prism(c, (8.0, 60.0), -2.0, 6.0, 3.0, &LILAC, 0xF6E9FF);
            });
            for (x, y) in [(31, 7), (35, 14), (4, 26)] {
                sparks(&mut c, 0xDDF6FF, &[(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
            }
        }
    }
    level_off(&mut c, 60);
    sprite(c, (19, 60), 0.0, 14)
}

/// A pup of stone sits upright and has laid a paw on a round fish.
fn guardian(c: &mut Canvas) {
    let stone = |x: f32, y: f32| (noise(x as i32, y as i32, 3, 767) - 0.5) * 0.4;
    part(c, |c| {
        tube(c, &STONE, 60, |t| {
            let (a, r) = (PI * 0.5 - t * TAU * 0.95, 4.6 * (1.0 - t * 0.6));
            (29.0 + a.cos() * r, 32.0 + a.sin() * r * 1.2, 1.9)
        })
    });
    part(c, |c| ball(c, (19.0, 37.0), (8.6, 10.4), &STONE, stone(19.0, 37.0)));
    for x in [12.6, 25.4] {
        part(c, |c| ball(c, (x, 43.0), (4.8, 4.4), &STONE, 0.0));
    }
    for x in [16.2, 21.8] {
        part(c, |c| tube(c, &STONE, 30, |t| (x, 36.0 + t * 9.0, 2.0 + t * 0.7)));
        c.set(x as i32, 46, STONE[0]);
    }
    for side in [-1.0f32, 1.0] {
        part(c, |c| {
            poly(c, &[(19.0 + side * 2.0, 15.0), (19.0 + side * 8.6, 7.0), (19.0 + side * 10.0, 20.0)], |x, _| {
                STONE[if side < 0.0 && x < 14 { 3 } else { 2 }]
            })
        });
        c.line((19 + side as i32 * 7, 11), (19 + side as i32 * 7, 14), STONE[0]);
    }
    part(c, |c| ball(c, (19.0, 20.0), (10.4, 8.4), &STONE, 0.1));
    ball(c, (19.0, 23.0), (5.4, 3.6), &STONE, 1.4);
    // Its eyes are shut: it hears everything.
    for x in [12, 22] {
        c.stamp(x, 18, &["kkkk", "...."], false, inks(&STONE, &STONE));
        c.set(x + if x < 19 { 0 } else { 3 }, 17, STONE[0]);
    }
    c.stamp(17, 21, &["kkkk", ".kk.", "k..k"], false, inks(&STONE, &STONE));
    // A crack that has grown a little every winter.
    for (x, y) in [(24, 12), (24, 13), (25, 14), (24, 15), (25, 16)] {
        c.set(x, y, STONE[1]);
    }
    part(c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = ((x as f32 - 19.0) / 8.4, (y as f32 - 27.0) / 9.0);
            (dy >= 0.0 && dx.abs() + dy * dy <= 1.0).then(|| {
                let hem = dx.abs() + dy * dy > 0.8;
                if hem { CREAM[3] } else { pick(&BERRY, 3.0 - dx - dy * 0.6) }
            })
        })
    });
    part(c, |c| ball(c, (19.0, 28.6), (1.8, 1.8), &GOLD, 0.4));
}

const STONE: Tones = [0x5A527E, 0x8580AC, 0xB3AECB, 0xD8D3E2, 0xF6F1F4];

/// A sitting pup with its nose in the air, cut into plain faces.
fn singer(c: &mut Canvas) {
    type Face = (&'static [(f32, f32)], u32);
    const FACES: [Face; 17] = [
        // The tail.
        (&[(9.0, 53.0), (2.0, 47.0), (4.0, 40.0), (8.0, 46.0), (13.0, 49.0)], 0x9FC4EE),
        (&[(4.0, 40.0), (3.0, 35.0), (8.0, 46.0)], 0xE4F6FF),
        // The back, the haunch and the chest.
        (&[(17.0, 24.0), (12.0, 34.0), (18.0, 40.0), (22.0, 28.0)], 0xBFE2F8),
        (&[(12.0, 34.0), (8.0, 46.0), (18.0, 40.0)], 0x8DB4E4),
        (&[(8.0, 46.0), (8.0, 56.0), (18.0, 56.0), (18.0, 40.0)], 0x7C93D6),
        (&[(8.0, 56.0), (14.0, 46.0), (20.0, 56.0)], 0xB5D2F4),
        (&[(18.0, 40.0), (18.0, 56.0), (24.0, 56.0), (25.0, 38.0)], 0x9A8FDC),
        (&[(22.0, 28.0), (18.0, 40.0), (25.0, 38.0)], 0xCDB9F2),
        (&[(22.0, 28.0), (25.0, 38.0), (28.0, 31.0), (26.0, 24.0)], 0xF0DCFB),
        (&[(25.0, 38.0), (24.0, 57.0), (29.0, 57.0), (28.0, 31.0)], 0xB9A2EA),
        // The neck and the head.
        (&[(17.0, 24.0), (22.0, 28.0), (26.0, 24.0), (25.0, 17.0), (17.0, 15.0)], 0xA9D3F5),
        (&[(17.0, 15.0), (25.0, 17.0), (24.0, 8.0), (19.0, 8.0)], 0xDDF4FF),
        (&[(24.0, 8.0), (25.0, 17.0), (29.0, 12.0), (28.0, 5.0)], 0xBBD9F7),
        // The open mouth between two halves of the muzzle.
        (&[(23.0, 8.5), (28.6, 6.0), (33.0, 2.4), (31.0, 0.4), (26.0, 2.6)], 0xF4FBFF),
        (&[(29.0, 12.0), (28.0, 8.0), (34.0, 5.0), (33.0, 8.0)], 0x9A8FDC),
        // The ear hangs backwards.
        (&[(19.0, 8.0), (11.0, 14.0), (10.0, 23.0), (17.0, 18.0)], 0x8B7FD4),
        (&[(19.0, 8.0), (17.0, 18.0), (20.0, 14.0)], 0xC7B4F0),
    ];
    for (corners, color) in FACES {
        poly(c, corners, |_, _| color);
    }
    // The edges between the faces catch the light.
    for (corners, _) in [FACES[2], FACES[7], FACES[11], FACES[5]] {
        let (a, b) = (corners[0], corners[1]);
        c.line((a.0 as i32, a.1 as i32), (b.0 as i32, b.1 as i32), 0xFFFFFF);
    }
    // A shut eye.
    c.stamp(22, 10, &["kk.", "..k"], false, inks(&ICE, &ICE));
    c.stamp(31, 1, &["k.", "kk"], false, inks(&ICE, &ICE));
    // A heart of light in its chest.
    for (x, y) in
        [(22, 36), (24, 36), (21, 37), (22, 37), (23, 37), (24, 37), (25, 37), (22, 38), (23, 38), (24, 38), (23, 39)]
    {
        c.glow(x, y, if y < 38 { 0xFFF3FA } else { 0xFFC2E0 });
    }
}

/// A glint wanders over gold, and crystal sends up its song.
pub fn shine(pen: &mut Pen, look: usize) {
    match look % 3 {
        1 => {
            // Over the fish from its tail to its nose.
            let along = pen.since(4200) / 45;
            for up in 35..=40 {
                for (x, t) in [(0, 110), (1, 190), (2, 190), (3, 90)] {
                    let x = along - 9 + x + (up - 35) / 2;
                    if (-6..=6).contains(&x) {
                        pen.blend(x, up, 0xFFFFFF, t);
                    }
                }
            }
        }
        2 => {
            for n in 0..3 {
                let t = ((pen.it.clock as f32 / 3000.0) + n as f32 / 3.0).fract();
                let (x, up) = (14.0 + t * 7.0 + (t * 9.0).sin() * 1.6, 58.0 + t * 12.0);
                if t < 0.85 {
                    pen.glow(x as i32, up as i32, 0xE9FBFF);
                    pen.glow(x as i32 + 1, up as i32 + 1, 0xC9B4FF);
                    pen.glow(x as i32 + 1, up as i32 + 2, 0xC9B4FF);
                }
            }
        }
        _ => {}
    }
}

// --- telescope -----------------------------------------------------------------

pub fn telescope() -> Sprite {
    let mut c = Canvas::new(52, 56);
    let foot = 51;
    // Three legs, the one at the back first.
    for (x, tone) in [(24.0, &PLUM), (14.0, &FUR), (35.0, &FUR)] {
        part(&mut c, |c| tube(c, tone, 60, |t| (24.0 + (x - 24.0) * t, 29.0 + t * 22.0, 1.3)));
    }
    c.line((18, 42), (31, 42), GOLD[3]);
    part(&mut c, |c| ball(c, (24.5, 28.0), (3.0, 3.0), &GOLD, 0.2));
    // The tube looks up to the right: every part is wider than the one before.
    let (from, to) = ((8.0f32, 34.0f32), (42.0f32, 9.0f32));
    let long = ((to.0 - from.0).powi(2) + (to.1 - from.1).powi(2)).sqrt();
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    for (a, b, half, tones) in [
        (0.0, 5.0, 3.0, &GOLD),
        (4.0, 14.0, 2.6, &PLUM),
        (13.0, 26.0, 4.0, &LILAC),
        (25.0, 40.0, 5.4, &CORAL),
        (38.0, 43.0, 6.6, &GOLD),
    ] {
        part(&mut c, |c| {
            paint(c, |x, y| {
                let (dx, dy) = (x as f32 - from.0, y as f32 - from.1);
                let (along, off) = (dx * ux + dy * uy, dx * -uy + dy * ux);
                if !(a..=b).contains(&along) || off.abs() > half {
                    return None;
                }
                let ring = along - a < 1.2 || b - along < 1.2;
                Some(pick(tones, 3.4 - (off / half + 0.4).abs() * 2.0 + ring as i32 as f32 * 0.7))
            })
        });
    }
    // The glass at its end, in which there is already a star.
    part(&mut c, |c| {
        paint(c, |x, y| {
            let (dx, dy) = (x as f32 - 43.0, y as f32 - 8.4);
            let (along, off) = (dx * ux + dy * uy, dx * -uy + dy * ux);
            ((along / 2.6).powi(2) + (off / 5.6).powi(2) <= 1.0).then(|| if off < -1.0 { ICE[4] } else { ICE[3] })
        })
    });
    sparks(&mut c, 0xFFF9DC, &[(43, 8), (42, 8), (44, 8), (43, 7), (43, 9)]);
    // Stickers from places it has seen.
    c.stamp(27, 17, &["..4..", "44444", ".444.", ".4.4."], false, inks(&GOLD, &GOLD));
    // A stool of books for small pups.
    for (y, x, w, tones) in [(48, 3, 13, &BERRY), (45, 5, 11, &MINT), (42, 4, 12, &ICE)] {
        part(&mut c, |c| {
            c.rect(x, y, w, 3, tones[2]);
            c.rect(x, y, w, 1, tones[3]);
            c.rect(x + w - 1, y, 1, 3, CREAM[4]);
        });
    }
    // A notebook lies open: one star has been found, and one is missing.
    part(&mut c, |c| {
        c.stamp(
            35,
            45,
            &[
                ".444444344444.",
                "444d4443444444",
                "44ddd4434cc4c4",
                "444d4443444444",
                "4444444344cc44",
                "bbbbbbb1bbbbbb",
            ],
            false,
            inks(&CREAM, &LILAC),
        )
    });
    for (x, y) in [(38, 46), (37, 47), (38, 47), (39, 47), (38, 48)] {
        c.set(x, y, GOLD[2]);
    }
    level_off(&mut c, foot);
    sprite(c, (24, foot), 0.0, 15)
}

/// The star in the glass twinkles, and now and then one falls into it.
pub fn stargazing(pen: &mut Pen) {
    let (x, up) = (19, 43);
    let t = pen.since(5600);
    if t < 420 {
        for k in 0..6 {
            let along = 24 - t / 18 + k;
            if along >= 2 {
                pen.glow(x + along, up + along, if k < 2 { 0xFFFFFF } else { 0xBFD9FF });
            }
        }
    }
    if pen.since(1500) < 700 || (420..900).contains(&t) {
        for (dx, dy) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
            pen.glow(x + dx, up + dy, 0xFFE9A8);
        }
    }
}

// --- fountains -----------------------------------------------------------------

const WATER: Tones = [0x3E6FB4, 0x4F9AD0, 0x74C7E2, 0xB0E8EE, 0xF4FFFF];

/// A round basin of stone on the ground, filled to the rim.
fn basin(c: &mut Canvas, tones: &Tones, joints: &Tones) {
    let (cx, top) = (30.5, 44.0);
    part(c, |c| {
        for x in 3..=58 {
            let u = (x as f32 - cx) / 27.0;
            let bow = (1.0 - u * u).max(0.0).sqrt();
            for y in top as i32..=(top + 7.0 + bow * 10.0) as i32 {
                let down = y as f32 - top - bow * 10.0;
                let along = (u.clamp(-1.0, 1.0).asin() * 3.8 + 0.25).rem_euclid(1.0);
                let foot = down > 4.6;
                let level = upright(u) - 0.8 - (down < 1.4) as i32 as f32 * 0.9 + foot as i32 as f32 * 0.7;
                c.set(x, y, if along < 0.09 && !foot { pick(joints, level * 0.5) } else { pick(tones, level) });
            }
        }
    });
    part(c, |c| ball(c, (cx, top), (28.4, 11.4), tones, 1.0));
    paint(c, |x, y| {
        let (dx, dy) = ((x as f32 - cx) / 24.6, (y as f32 - top) / 8.6);
        if dx * dx + dy * dy > 1.0 {
            return None;
        }
        // The far side of the rim lies in the shade.
        if dy < -(1.0 - dx * dx).max(0.0).sqrt() + 0.34 {
            return Some(joints[1]);
        }
        let wave = noise(x, y * 3, 7, 770) + bayer(x, y) as f32 / 60.0;
        Some(pick(&WATER, 1.0 + (wave > 0.42) as i32 as f32 + (wave > 0.62) as i32 as f32 + dy * 0.4))
    });
}

/// Coins on the ground of the basin, each of them a wish.
fn coins(c: &mut Canvas, places: &[(i32, i32)]) {
    for &(x, y) in places {
        c.set(x, y, GOLD[4]);
        c.set(x + 1, y, GOLD[3]);
        c.set(x, y + 1, GOLD[1]);
        c.set(x + 1, y + 1, GOLD[1]);
    }
}

/// Half a turn of water around a point: how high it is above its end, `t` of
/// its way from the top.
fn arc(t: f32, wide: f32, up: f32, down: f32) -> (f32, f32) {
    (wide * t, up * 4.0 * t * (1.0 - t) - down * t * t)
}

/// The streams of a fountain by the foot: where they start, and how wide, high
/// and deep they fall.
type Stream = ((f32, f32), f32, f32, f32);

fn streams(look: usize) -> &'static [Stream] {
    const BOWLS: [Stream; 8] = [
        // From the star into the upper bowl.
        ((-4.0, 56.0), -5.0, 3.0, 12.0),
        ((5.0, 56.0), 5.0, 3.0, 12.0),
        // Over its edge into the basin.
        ((-12.0, 43.0), -6.0, 1.0, 26.0),
        ((12.0, 43.0), 6.0, 1.0, 26.0),
        ((-8.0, 41.0), -3.5, 0.6, 28.0),
        ((8.0, 41.0), 3.5, 0.6, 28.0),
        ((-3.0, 40.0), -0.6, 0.0, 29.0),
        ((3.0, 40.0), 0.6, 0.0, 29.0),
    ];
    // Out of the mouth in a high bow, and over the edge of the bowl.
    const FISH: [Stream; 6] = [
        ((12.0, 50.0), 7.0, 12.0, 32.0),
        ((12.0, 50.0), 11.0, 14.0, 30.0),
        ((-16.0, 31.0), -4.0, 0.8, 13.0),
        ((17.0, 31.0), 4.0, 0.8, 13.0),
        ((-9.0, 28.0), -1.6, 0.0, 12.0),
        ((9.0, 28.0), 1.6, 0.0, 12.0),
    ];
    if look % 2 == 0 { &BOWLS } else { &FISH }
}

pub fn fountain(look: usize) -> Sprite {
    let mut c = Canvas::new(62, 78);
    let (cx, foot) = (30, 62);
    if look % 2 == 0 {
        basin(&mut c, &CREAM, &LILAC);
        coins(&mut c, &[(14, 45), (22, 49), (41, 48), (46, 44)]);
        // A stem that opens like a flower, and a star on top.
        part(&mut c, |c| turned(c, 30.5, (24, 46), &CREAM, 0.0, |t| 3.0 + (t - 0.35).abs() * 4.4));
        part(&mut c, |c| turned(c, 30.5, (21, 30), &CREAM, 0.0, |t| 14.4 * (1.0 - t * t).max(0.02).sqrt()));
        for n in 0..5 {
            let x = 19 + n * 6 - (n == 4) as i32;
            c.stamp(x - 1, 24, &["2.2", ".2."], false, inks(&LILAC, &LILAC));
        }
        part(&mut c, |c| ball(c, (30.5, 21.0), (15.0, 4.6), &CREAM, 1.0));
        c.ellipse(30.5, 21.2, 12.4, 3.0, WATER[1]);
        c.ellipse(30.5, 21.8, 11.4, 2.2, WATER[2]);
        part(&mut c, |c| tube(c, &CREAM, 20, |t| (30.5, 21.0 - t * 10.0, 2.0 - t * 0.6)));
        part(&mut c, |c| {
            c.stamp(
                26,
                2,
                &["....4....", "...444...", "444444443", ".4444443.", "..44443..", ".444.443.", ".4.....3."],
                false,
                inks(&GOLD, &GOLD),
            )
        });
        for (x, y) in
            [(30, 3), (29, 4), (30, 4), (31, 4), (28, 5), (29, 5), (30, 5), (31, 5), (32, 5), (29, 6), (30, 6), (31, 6)]
        {
            c.glow(x, y, 0xFFF6CE);
        }
    } else {
        basin(&mut c, &ICE, &PLUM);
        coins(&mut c, &[(22, 50), (27, 51), (12, 45), (50, 42)]);
        // A bowl on a stem, out of which a fish leaps and never lands.
        part(&mut c, |c| turned(c, 30.5, (38, 47), &ICE, 0.0, |t| 4.4 + t * t * 4.0));
        part(&mut c, |c| ball(c, (30.5, 31.0), (17.0, 5.0), &ICE, 1.0));
        c.ellipse(30.5, 31.2, 14.4, 3.4, WATER[1]);
        c.ellipse(30.5, 32.0, 13.4, 2.6, WATER[2]);
        // The fish lies aslant: `along` it to its nose, and `down` to its belly.
        const LEAN: (f32, f32) = (0.891, 0.454);
        let place =
            |along: f32, down: f32| (28.0 + along * LEAN.0 + down * LEAN.1, 19.0 - along * LEAN.1 + down * LEAN.0);
        let fins: [&[(f32, f32)]; 2] = [
            &[(-11.0, 0.0), (-19.0, -10.0), (-23.0, -9.0), (-19.0, 0.0), (-22.0, 9.0), (-17.0, 9.0)],
            &[(-9.0, -5.0), (-8.0, -13.0), (-1.0, -15.0), (6.0, -13.0), (8.0, -7.0)],
        ];
        for fin in fins {
            let corners: Vec<_> = fin.iter().map(|&(along, down)| place(along, down)).collect();
            part(&mut c, |c| {
                poly(c, &corners, |x, y| {
                    CORAL[if (x + y * 2) % 5 == 0 {
                        1
                    } else if y < 20 {
                        3
                    } else {
                        2
                    }]
                })
            });
        }
        part(&mut c, |c| {
            paint(c, |x, y| {
                let (dx, dy) = (x as f32 - 28.0, y as f32 - 19.0);
                let (along, down) = (dx * LEAN.0 - dy * LEAN.1, dx * LEAN.1 + dy * LEAN.0);
                let t = (along + 15.0) / 30.0;
                if !(0.0..=1.0).contains(&t) {
                    return None;
                }
                let half = 9.4 * (t.powf(0.72) * PI).sin().max(0.0).powf(0.62);
                let off = down / half.max(0.5);
                if off.abs() > 1.0 {
                    return None;
                }
                let (col, row) = ((along + 40.0) as i32, (down + 30.0) as i32);
                let scale = t < 0.66 && (col + row / 3 % 2 * 2) % 4 == 0 && row % 3 != 2;
                let gill = (t - 0.69 + off * off * 0.05).abs() < 0.02;
                let level = 3.5 - (off + 0.5).abs() * 1.7 - (scale || gill) as i32 as f32 * 0.9;
                Some(if off > 0.5 { pick(&CREAM, level + 1.2) } else { pick(&APRICOT, level) })
            })
        });
        part(&mut c, |c| c.stamp(26, 20, &["333..", "23333", ".2222", "..22."], false, inks(&CORAL, &CORAL)));
        part(&mut c, |c| c.stamp(34, 11, &[".44.", "4kk4", "4kk4", ".44."], false, inks(&SNOW, &SNOW)));
        c.set(35, 12, 0xFFFFFF);
        c.rect(35, 17, 2, 1, CORAL[2]);
        part(&mut c, |c| c.ellipse(41.6, 12.4, 2.4, 2.8, CORAL[2]));
        c.ellipse(42.2, 11.8, 1.2, 1.6, WATER[4]);
        // The near half of the bowl hides its belly.
        let bow = |x: i32, wide: f32| (1.0 - ((x as f32 - 30.5) / wide).powi(2)).max(0.0).sqrt();
        for x in 18..=43 {
            let y = 31 + (bow(x, 14.4) * 3.2) as i32;
            c.set(x, y, WATER[3]);
            c.set(x, y - 1, WATER[if x % 5 < 2 { 4 } else { 2 }]);
        }
        part(&mut c, |c| {
            for x in 14..=47 {
                let (rim, half) = (bow(x, 17.0), (x as f32 - 30.5) / 17.0);
                for y in 32 + (rim * 3.0) as i32..=32 + (rim * 9.6) as i32 {
                    let lip = y < 34 + (rim * 3.0) as i32;
                    let rib = (x + 40) % 6 == 0 && !lip;
                    c.set(x, y, pick(&ICE, upright(half) + lip as i32 as f32 - 0.6 - rib as i32 as f32));
                }
            }
        });
        // Water lilies grow around it.
        for (x, y) in [(33, 50), (45, 46)] {
            part(&mut c, |c| c.stamp(x, y, &[".3332.", "33.222", ".2221."], false, inks(&MINT, &MINT)));
        }
        c.stamp(35, 48, &[".4.", "4y4", "343"], false, inks(&ROSE, &ROSE));
    }
    // Still water, for those who do not look twice.
    for &((x, up), wide, high, deep) in streams(look) {
        for n in 0..=100 {
            let (dx, dy) = arc(n as f32 / 100.0, wide, high, deep);
            let (px, py) = ((cx as f32 + x + dx).round() as i32, (foot as f32 - up - dy).round() as i32);
            if wide.abs() > 5.0 && n > 30 {
                c.set(px - wide.signum() as i32, py, WATER[2]);
            }
            c.set(px, py, WATER[if n % 25 < 8 { 4 } else { 3 }]);
        }
    }
    level_off(&mut c, foot);
    sprite(c, (cx, foot), 0.0, 26)
}

/// Drops run along the streams, and rings spread where they fall.
pub fn play(pen: &mut Pen, look: usize) {
    let clock = pen.it.clock as f32 / 1000.0;
    for (n, &((x, up), wide, high, deep)) in streams(look).iter().enumerate() {
        for k in 0..4 {
            let t = (clock * 0.9 + k as f32 / 4.0 + n as f32 * 0.37).fract();
            for (back, color) in [(0.05, WATER[2]), (0.025, WATER[3]), (0.0, 0xFFFFFF)] {
                let t = (t - back).max(0.0);
                let (dx, dy) = arc(t, wide, high, deep);
                pen.set((x + dx).round() as i32, (up + dy).round() as i32, color);
            }
        }
        // Not where one bowl only feeds the next.
        let (dx, dy) = arc(1.0, wide, high, deep);
        let (x, up) = (x + dx, up + dy);
        if up > 30.0 {
            continue;
        }
        let t = (clock * 1.1 + n as f32 * 0.43).fract();
        for a in 0..12 {
            let a = a as f32 / 12.0 * TAU;
            let (rx, ry) = (a.cos() * (1.0 + t * 4.0), a.sin() * (0.6 + t * 1.8));
            if ((x + rx) / 23.0).powi(2) + ((up + ry - 19.0) / 7.0).powi(2) < 1.0 {
                pen.blend((x + rx).round() as i32, (up + ry).round() as i32, 0xFFFFFF, ((1.0 - t) * 190.0) as i32);
            }
        }
    }
}
