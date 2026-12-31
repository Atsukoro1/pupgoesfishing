//! What pups rest in and under: deck chairs, parasols, swings and hammocks.

use super::garden::{BERRY, CREAM, GOLD, Pen, SNOW, ball, board, inks, level_off, paint, part, poly, sparks};
use crate::art_props::{
    APRICOT, CORAL, FUR, ICE, LILAC, MINT, PLUM, Sprite, Tones, clouds, pick, smooth, sprite, tube,
};
use crate::canvas::{Canvas, bayer};
use pup_shared::map::hash;
use std::f32::consts::{PI, TAU};

/// Young peas and frogs.
const GREEN: Tones = [0x3F8A6C, 0x74B45E, 0xA8D467, 0xD4EE94, 0xF6FFD2];

/// Grass only grows over what touches the ground.
fn standing(mut art: Sprite, on_ground: impl Fn(i32) -> bool) -> Sprite {
    art.roots.retain(|&(x, _)| on_ground(x));
    art
}

// --- deck chairs ---------------------------------------------------------------

/// The cloth of a deck chair: `u` runs across it from -1.0 to 1.0 and `t` from
/// the bar at the top over the fold to the front edge.
fn sling(c: &mut Canvas, tones: impl Fn(f32, f32) -> (Tones, f32)) {
    part(c, |c| {
        paint(c, |x, y| {
            let t = (y as f32 - 18.0) / 31.0;
            // The seat comes forward, so it is wider than the back.
            let half = 9.8 + t * t * 3.6;
            let u = (x as f32 - 20.0) / half;
            if t < 0.0 || u.abs() > 1.0 || t > 1.0 + (1.0 - u * u) * 0.09 {
                return None;
            }
            // It leans back, folds, and bends down again over the front bar.
            let fold = 0.68 + (1.0 - u * u) * 0.07;
            let level = if t < fold {
                3.9 - t * 2.3
            } else if t < 0.94 {
                2.0 + (t - fold) * 9.0
            } else {
                2.2
            };
            let (tones, lift) = tones(u, t);
            Some(pick(&tones, level + lift - u * 0.35))
        });
    });
}

/// The frame of a deck chair with rests for the arms, up to the bar that holds
/// the cloth.
fn frame(c: &mut Canvas, wood: &Tones) {
    for side in [-1.0f32, 1.0] {
        part(c, |c| tube(c, wood, 40, |t| (20.0 + side * (11.0 - t * 1.0), 52.0 - t * 14.0, 1.0)));
        part(c, |c| tube(c, wood, 90, |t| (20.0 + side * (15.0 - t * 4.0), 55.0 - t * 38.0, 1.4)));
    }
    part(c, |c| board(c, (6, 15), (29, 3), wood));
}

/// A rest for an arm on either side, which comes towards us.
fn rests(c: &mut Canvas, wood: &Tones) {
    for x in [2, 34] {
        part(c, |c| c.rect(x + 1, 39, 3, 17, wood[2]));
        c.rect(x + 3, 41, 1, 15, wood[1]);
        part(c, |c| {
            c.rect(x, 35, 5, 3, wood[4]);
            c.rect(x, 38, 5, 2, wood[2]);
        });
    }
}

pub fn deck_chair(look: usize) -> Sprite {
    let mut c = Canvas::new(41, 60);
    let striped = |u: f32, a: &Tones, b: &Tones| if ((u + 1.0) * 3.5) as i32 % 2 == 0 { *a } else { *b };
    match look % 4 {
        0 => {
            frame(&mut c, &FUR);
            sling(&mut c, |u, _| (striped(u, &CORAL, &CREAM), 0.2));
            // A pillow with the print of whoever sits here every evening.
            part(&mut c, |c| ball(c, (20.0, 22.0), (8.0, 3.8), &CREAM, 0.7));
            c.stamp(18, 20, &["1.1.1", ".....", ".111.", ".111."], false, inks(&CORAL, &CORAL));
        }
        1 => {
            // A fish leans back. Its tail gives shade.
            part(&mut c, |c| {
                poly(
                    c,
                    &[(17.0, 19.0), (6.0, 3.0), (15.0, 6.0), (20.0, 10.0), (25.0, 6.0), (34.0, 3.0), (23.0, 19.0)],
                    |x, y| {
                        let ray = ((x as f32 - 20.0) / (22 - y) as f32 * 5.0).rem_euclid(1.6) < 0.45;
                        pick(&ICE, 3.6 - (x - 8) as f32 / 16.0 - ray as i32 as f32)
                    },
                );
            });
            frame(&mut c, &SNOW);
            sling(&mut c, |u, t| {
                let (x, y) = (((u + 1.0) * 11.0) as i32, (t * 30.0) as i32);
                let place = (x + y / 4 % 2 * 3) % 6;
                let edge = place == 0 && y % 4 < 3 || y % 4 == 3 && (place == 1 || place == 5);
                (if y / 4 % 4 < 2 { ICE } else { SNOW }, 0.4 - edge as i32 as f32)
            });
        }
        2 => {
            // Made for looking at stars, with a little roof for those that fall.
            frame(&mut c, &PLUM);
            sling(&mut c, |u, _| (striped(u, &LILAC, &PLUM), 0.5));
            for (x, y) in [(13, 27), (18, 23), (25, 31), (28, 24), (15, 36), (22, 38)] {
                c.glow(x, y, 0xFFF6C8);
            }
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let dx = x as f32 - 20.0;
                    let t = (y as f32 - 4.0) / 9.0;
                    let wide = 14.6 + t.clamp(0.0, 1.0) * 3.0;
                    let place = (dx / wide + 1.0) * 3.5;
                    let hem = 13.0 + ((place.fract() - 0.5) * PI).cos() * 3.4;
                    if t < 0.0 || dx.abs() > wide || y as f32 > hem {
                        return None;
                    }
                    let tones = if place as i32 % 2 == 0 { &PLUM } else { &LILAC };
                    Some(pick(tones, 3.8 - t * 0.8 - dx / 22.0 - (y > 13) as i32 as f32 * 0.8))
                })
            });
            part(&mut c, |c| {
                c.stamp(17, 1, &[".444..", "444...", "443..4", "4444.3", ".44443", "..333."], false, inks(&GOLD, &GOLD))
            });
            sparks(&mut c, 0xFFF3BE, &[(18, 1), (17, 2), (17, 3), (18, 4), (19, 5)]);
        }
        _ => {
            // Whoever sits here looks out of a sunflower.
            frame(&mut c, &MINT);
            sling(&mut c, |u, _| (striped(u, &MINT, &APRICOT), 0.3));
            for (tip, turn, lift) in [(17.6, 0.5, -1.2), (15.6, 0.0, 0.0)] {
                part(&mut c, |c| {
                    paint(c, |x, y| {
                        let (dx, dy) = (x as f32 - 20.0, y as f32 - 30.0);
                        let far = (dx * dx + dy * dy).sqrt();
                        let place = (dy.atan2(dx) / TAU + 1.0) * 13.0 + turn;
                        // Petals are widest halfway and end in a point.
                        let off = (place.fract() - 0.5).abs() * 2.0;
                        let out = ((far - 9.0) / (tip - 9.0)).max(0.0);
                        if off > 1.0 - out.powf(2.2) {
                            return None;
                        }
                        let gap = off > 0.8 - out * 0.3;
                        Some(pick(&GOLD, 3.7 + lift - out * 0.5 - (dx + dy) / 40.0 - gap as i32 as f32 * 1.4))
                    })
                });
            }
            part(&mut c, |c| ball(c, (20.0, 30.0), (9.6, 9.6), &PLUM, 0.4));
            for (x, y) in (21..40).flat_map(|y| (11..30).map(move |x| (x, y))) {
                let (dx, dy) = (x - 20, y - 30);
                if (dx + dy) % 4 == 0 && (dx - dy) % 4 == 0 && dx * dx + dy * dy < 70 {
                    c.set(x, y, if dx + dy < 0 { FUR[2] } else { FUR[1] });
                }
            }
        }
    }
    rests(&mut c, [&FUR, &SNOW, &PLUM, &MINT][look % 4]);
    match look % 4 {
        // Something to drink, and something that wants to be read.
        0 => part(&mut c, |c| {
            c.stamp(
                34,
                27,
                &["...a.", "..a..", "4b444", "3bbb2", "3bbb2", "3bbb2", "33332", ".322."],
                false,
                inks(&ICE, &BERRY),
            )
        }),
        1 => part(&mut c, |c| {
            c.stamp(1, 30, &["ddddd.", "d333dd", "ddddde", "d33dde", "ddddde"], false, inks(&LILAC, &CREAM))
        }),
        2 => {
            part(&mut c, |c| c.stamp(1, 30, &[".444.", "4cce4", "4eec4", "3ccc3", ".333."], false, inks(&GOLD, &ICE)));
            c.glow(3, 32, 0xFFFFFF);
        }
        _ => part(&mut c, |c| {
            c.stamp(34, 30, &["3.3.3", ".333.", "34k32", "33222", ".b.b."], false, inks(&BERRY, &PLUM))
        }),
    }
    level_off(&mut c, 55);
    standing(sprite(c, (20, 55), 0.0, 15), |x| !(7..34).contains(&x))
}

// --- parasols ------------------------------------------------------------------

pub fn parasol(look: usize) -> Sprite {
    let mut c = Canvas::new(56, 64);
    let (x, foot) = (27, 59);
    match look % 4 {
        0 => {
            part(&mut c, |c| tube(c, &SNOW, 80, |t| (27.5, 59.0 - t * 48.0, 1.4)));
            // Six bays of cloth, bent over their ribs.
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let dx = (x as f32 - 27.5) / 25.0;
                    let dy = (y as f32 - 28.0) / 21.0;
                    let turn = dx / (1.0 - dy * dy).max(0.02).sqrt();
                    let place = (turn.clamp(-1.0, 1.0).asin() / PI + 0.5) * 6.0;
                    let hem = 28.0 + ((place.fract() - 0.5) * PI).cos() * 3.6;
                    if dx.abs() > 1.0 || (dy < 0.0 && dx * dx + dy * dy > 1.0) || y as f32 > hem {
                        return None;
                    }
                    let rib = !(0.06..0.94).contains(&place.fract()) as i32 as f32;
                    let level = 3.4 - dx * 1.5 - dy.max(-1.0) * 0.9 - rib - (y > 28) as i32 as f32 * 0.5 - 0.5;
                    Some(pick(if place as i32 % 2 == 0 { &CORAL } else { &CREAM }, level))
                })
            });
            part(&mut c, |c| ball(c, (27.5, 5.0), (2.4, 2.4), &GOLD, 0.6));
            // Somebody buried a bone here and will certainly find it again.
            part(&mut c, |c| ball(c, (27.0, 60.0), (9.0, 4.0), &APRICOT, 0.6));
            part(&mut c, |c| c.stamp(31, 51, &["33.", "444", ".43", ".43", ".43"], false, inks(&SNOW, &SNOW)));
        }
        1 => {
            // A jellyfish that likes standing still.
            for n in 0..7 {
                let at = n as f32 - 3.0;
                let long = [15.0, 20.0, 13.0, 0.0, 14.0, 21.0, 16.0][n];
                part(&mut c, |c| {
                    tube(c, if n % 2 == 0 { &LILAC } else { &ICE }, 60, |t| {
                        (27.5 + at * 6.4 + (t * 7.0 + at * 1.7).sin() * 1.6, 26.0 + t * long, 1.5 - t * 0.9)
                    })
                });
            }
            part(&mut c, |c| tube(c, &PLUM, 80, |t| (27.5, 59.0 - t * 34.0, 1.5)));
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let (dx, dy) = ((x as f32 - 27.5) / 24.0, (y as f32 - 25.0) / 21.0);
                    let hem = 26.0 + (x as f32 * 0.72).sin() * 2.2;
                    if dx.abs() > 1.0 || (dy < 0.0 && dx.abs().powf(2.2) + dy.abs().powf(2.2) > 1.0) || y as f32 > hem {
                        return None;
                    }
                    let rim = dy > -0.2;
                    let soft = bayer(x, y) as f32 / 22.0;
                    Some(pick(
                        if rim { &ICE } else { &LILAC },
                        3.5 - dx * 1.2 - (dy + 0.6) * 0.9 + soft - rim as i32 as f32 * 0.4,
                    ))
                })
            });
            // Rings of light under the skin, and a sleeping face.
            for (sx, sy, r) in [(17.0, 13.0, 3.0), (27.5, 9.5, 3.4), (38.0, 13.0, 3.0)] {
                c.ellipse(sx, sy, r, r * 0.7, LILAC[4]);
                c.ellipse(sx, sy, r - 1.4, r * 0.7 - 1.0, LILAC[2]);
            }
            for x in [21, 32] {
                c.stamp(x, 18, &["k..k", ".kk."], false, inks(&LILAC, &LILAC));
            }
            c.stamp(26, 20, &["k.k", ".k."], false, inks(&LILAC, &LILAC));
            c.rect(18, 20, 2, 1, 0xF39BC4);
            c.rect(36, 20, 2, 1, 0xF39BC4);
        }
        2 => {
            // A slice of orange on a straw: it leans towards the sun.
            part(&mut c, |c| tube(c, &SNOW, 90, |t| (27.5 + t * t * 3.0, 59.0 - t * 34.0, 1.5)));
            for k in 0..8 {
                let (y, x) = (57 - k * 5, 27 + (k * k) / 24);
                c.line((x - 1, y), (x + 1, y - 2), CORAL[2]);
            }
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let (px, py) = (x as f32 - 28.5, y as f32 - 22.0);
                    let (u, v) = ((px * 0.956 - py * 0.292) / 24.5, (px * 0.292 + py * 0.956) / 15.5);
                    let far = (u * u + v * v).sqrt();
                    // The peel is seen from below at its lower edge.
                    let peel = (u * u + (v - 0.17) * (v - 0.17)).sqrt() <= 1.0;
                    if far > 1.0 {
                        return peel.then(|| pick(&APRICOT, 1.9 - u * 0.8));
                    }
                    let slice = (v.atan2(u) / TAU + 0.5) * 9.0;
                    let skin = (slice.fract() - 0.5).abs() * far * 2.0 > far * 0.98 - 0.11;
                    let drop = hash(x, y, 730) % 9 == 0;
                    Some(if far > 0.92 {
                        pick(&APRICOT, 2.9 - u * 0.6 - v * 0.4)
                    } else if far > 0.8 || skin || far < 0.09 {
                        CREAM[4]
                    } else {
                        pick(&APRICOT, 3.2 - u * 0.5 - v * 0.7 + drop as i32 as f32)
                    })
                })
            });
            part(&mut c, |c| {
                tube(c, &MINT, 20, |t| (33.0 + t * 2.0, 9.0 - t * 5.0, 1.0));
                c.stamp(35, 1, &["..344.", ".3343.", "23332.", "1222.."], false, inks(&MINT, &MINT));
            });
            // Ice has been left over.
            for (x, y) in [(18, 54), (34, 55)] {
                part(&mut c, |c| c.stamp(x, y, &["44443", "43332", "33322", "33221"], false, inks(&ICE, &ICE)));
                c.glow(x + 1, y + 1, 0xFFFFFF);
            }
        }
        _ => {
            // The leaf of a water lily, for frogs and those who believe in them.
            part(&mut c, |c| {
                tube(c, &MINT, 90, |t| (27.5 + (t * PI * 1.3).sin() * 2.2, 59.0 - t * 36.0, 2.0 - t * 0.5))
            });
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let (dx, dy) = ((x as f32 - 27.5) / 25.5, (y as f32 - 23.0) / 11.5);
                    let far = (dx * dx + dy * dy).sqrt();
                    let angle = dy.atan2(dx);
                    let notch = (angle - 1.05).abs() < 0.17 && far > 0.12;
                    let ripple = (angle * 9.0).sin() * 0.03;
                    if far > 0.97 + ripple || notch {
                        let below = dx * dx + (dy - 0.24) * (dy - 0.24) <= 0.95 && dy > 0.0;
                        return below.then(|| pick(&MINT, if notch { 0.6 } else { 1.4 - dx * 0.6 }));
                    }
                    let vein =
                        ((angle * 5.0 / PI).rem_euclid(1.0) - 0.5).abs() > 0.5 - 0.06 / far.max(0.06) && far > 0.15;
                    Some(pick(&MINT, 3.6 - dx * 0.9 - dy * 0.5 + (far > 0.88) as i32 as f32 * 0.7 - vein as i32 as f32))
                })
            });
            // Asleep since spring, under a crown of petals.
            part(&mut c, |c| {
                ball(c, (22.0, 18.0), (8.0, 4.6), &GOLD, 0.0);
                ball(c, (21.0, 14.0), (6.4, 4.6), &GOLD, 0.5);
                for x in [17.0, 25.0] {
                    ball(c, (x, 10.4), (2.2, 2.2), &GOLD, 0.6);
                }
            });
            for x in [16, 24] {
                c.rect(x, 11, 3, 1, PLUM[1]);
            }
            c.stamp(18, 15, &["k....k", ".kkkk."], false, inks(&GOLD, &GOLD));
            part(&mut c, |c| {
                c.stamp(
                    33,
                    11,
                    &["..4..4..", "3.44.4.3", "43444434", ".434434.", "..3yy3.."],
                    false,
                    inks(&CORAL, &CORAL),
                )
            });
            sparks(&mut c, 0xE8FEFF, &[(11, 24), (12, 24), (38, 26), (31, 29), (45, 21)]);
        }
    }
    level_off(&mut c, foot);
    let sway = if look % 4 == 1 { 0.8 } else { 0.0 };
    sprite(c, (x, foot), sway, 18)
}

/// Light runs down the arms of the jellyfish.
pub fn pulses(pen: &mut Pen) {
    let t = pen.it.clock as f32 / 2600.0;
    for (n, long) in [15.0f32, 20.0, 13.0, 0.0, 14.0, 21.0, 16.0].into_iter().enumerate() {
        let down = (t + n as f32 * 0.29).fract();
        if n == 3 || down > 0.9 {
            continue;
        }
        let at = n as f32 - 3.0;
        let x = at * 6.4 + (down * 7.0 + at * 1.7).sin() * 1.6 + 0.5;
        let up = 32 - (down * long) as i32;
        pen.glow(x.floor() as i32, up, 0xE9FBFF);
        pen.blend(x.floor() as i32, up + 1, 0xD9C4FF, 170);
    }
}

// --- swings --------------------------------------------------------------------

/// Two ropes and the board between them, which hangs ten pixels up.
fn seat(c: &mut Canvas, tops: (i32, i32), rope: u32, wood: &Tones) {
    for (x, top) in [(18, tops.0), (46, tops.1)] {
        part(c, |c| {
            for y in top..58 {
                c.set(x, y, if y % 4 == 0 { PLUM[3] } else { rope });
                c.set(x + 1, y, if y % 4 == 1 { PLUM[3] } else { PLUM[4] });
            }
        });
    }
    part(c, |c| {
        board(c, (15, 56), (35, 3), wood);
        c.rect(16, 59, 33, 2, wood[1]);
    });
}

pub fn swing(look: usize) -> Sprite {
    let mut c = Canvas::new(66, 76);
    let foot = 68;
    if look % 2 == 0 {
        // Two trunks lean towards each other and have grown together.
        for side in [-1.0f32, 1.0] {
            part(&mut c, |c| {
                tube(c, &PLUM, 160, |t| {
                    let s = smooth(t);
                    (32.5 + side * (28.0 - s * 4.0 + (t * PI).sin() * 1.4), 68.0 - t * 53.0, 3.2 - t * 0.7)
                });
                // A twig for hanging a hat on.
                tube(c, &PLUM, 30, |t| (32.5 + side * (26.0 + t * 4.5), 40.0 - t * 8.0 - side * 4.0, 1.5 - t * 0.6));
            });
        }
        part(&mut c, |c| {
            tube(c, &PLUM, 200, |t| {
                (4.0 + t * 58.0, 15.0 - (t * PI).sin() * 3.4 + (t * 13.0).sin() * 0.8, 2.8 - (t - 0.5).abs() * 0.8)
            })
        });
        seat(&mut c, (13, 13), CREAM[4], &APRICOT);
        for (n, &(x, y, r)) in
            [(9.0, 11.0, 7.0), (20.0, 8.6, 5.4), (55.6, 11.0, 7.0), (45.0, 8.4, 5.0), (33.0, 7.6, 4.2)]
                .iter()
                .enumerate()
        {
            part(&mut c, |c| {
                clouds(
                    c,
                    &[(x - r * 0.5, y + 1.0, r * 0.62), (x + r * 0.55, y + 0.6, r * 0.6), (x, y - r * 0.16, r * 0.76)],
                    &CORAL,
                    740 + n as u32,
                )
            });
        }
        // Blossoms on the ropes, and a paw print worn into the board.
        for (x, y) in [(17, 20), (45, 27), (16, 36), (47, 42)] {
            part(&mut c, |c| c.stamp(x - 1, y, &[".4.4.", "44y44", ".444."], false, inks(&CREAM, &CREAM)));
        }
        for (x, y) in [(6, 65), (58, 65)] {
            part(&mut c, |c| ball(c, (x as f32, y as f32 + 1.0), (5.0, 3.0), &MINT, 0.3));
        }
    } else {
        // The moon holds the ropes in its sleep. It shines by itself.
        part(&mut c, |c| {
            for (x, y) in (2..70).flat_map(|y| (0..62).map(move |x| (x, y))) {
                let (dx, dy) = ((x as f32 - 31.0) / 30.0, (y as f32 - 36.0) / 33.0);
                let (hx, hy) = ((x as f32 - 37.5) / 25.0, (y as f32 - 40.5) / 30.5);
                if dx * dx + dy * dy > 1.0 || hx * hx + hy * hy < 1.0 {
                    continue;
                }
                let crater = [(6.0, 32.0, 2.4), (14.0, 14.0, 2.6), (27.0, 6.4, 1.6), (12.0, 58.0, 2.2)]
                    .iter()
                    .any(|&(cx, cy, r): &(f32, f32, f32)| (x as f32 - cx).powi(2) + (y as f32 - cy).powi(2) < r * r);
                let level = 3.9 - dx * 0.5 - (dy + 0.4) * 1.1 - crater as i32 as f32 * 0.9;
                c.glow(x, y, pick(&GOLD, level + bayer(x, y) as f32 / 40.0));
            }
        });
        c.stamp(6, 41, &["k..k", ".kk."], false, inks(&GOLD, &GOLD));
        c.rect(5, 45, 3, 1, CORAL[2]);
        c.stamp(9, 48, &["k..", ".kk"], false, inks(&GOLD, &GOLD));
        seat(&mut c, (8, 11), GOLD[4], &LILAC);
        // It is tied on with bows, and it stands on a cloud.
        for (x, y) in [(18, 9), (46, 11)] {
            part(&mut c, |c| c.stamp(x - 2, y, &["33.33", "44344", "3.2.3"], false, inks(&CORAL, &CORAL)));
        }
        part(&mut c, |c| {
            clouds(
                c,
                &[(12.0, 65.0, 5.6), (21.0, 66.0, 5.0), (40.0, 66.0, 4.6), (30.0, 64.4, 6.2), (47.0, 67.0, 3.6)],
                &SNOW,
                745,
            );
        });
        level_off(&mut c, 69);
        // Stars that have come to listen.
        for (x, y) in [(60, 34), (52, 21), (59, 50)] {
            sparks(&mut c, 0xFFF9DC, &[(x, y), (x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]);
        }
    }
    level_off(&mut c, foot + 1);
    if look % 2 == 0 {
        return standing(sprite(c, (32, foot), 0.0, 0), |x| !(12..54).contains(&x));
    }
    standing(sprite(c, (32, foot), 0.0, 24), |_| false)
}

/// Petals fall from the branch, and the stars around the moon twinkle.
pub fn drift(pen: &mut Pen, look: usize) {
    if look % 2 == 0 {
        for n in 0..4 {
            let every = 5200;
            let time = pen.it.clock as i32 + n * 1370;
            let (turn, t) = (time / every, (time % every) as f32 / every as f32);
            let from = (hash(n, turn, 747) % 50) as f32 - 25.0;
            let x = from + (t * 9.0 + n as f32).sin() * 3.4 + t * 5.0;
            let up = 54 - (t * 53.0) as i32;
            pen.set(x as i32, up, CORAL[4]);
            pen.set(x as i32 + if (t * 24.0) as i32 % 2 == 0 { 1 } else { 0 }, up - 1, CORAL[3]);
        }
    } else {
        for (n, (x, up)) in [(28, 34), (20, 47), (27, 18)].into_iter().enumerate() {
            let size = ((pen.it.clock as f32 / 700.0 + n as f32 * 2.1).sin() * 1.8 + 1.4) as i32;
            for k in 1..=size {
                for (dx, dy) in [(k, 0), (-k, 0), (0, k), (0, -k)] {
                    pen.glow(x + dx, up + dy, if k == 1 { 0xFFF9DC } else { 0xFFDC86 });
                }
            }
        }
    }
}

// --- hammocks ------------------------------------------------------------------

/// The cloth of a hammock from its far edge to the near one. `color` gets how
/// far along it is (-1.0 to 1.0) and how far from the far edge (0.0 to 1.0).
fn bed_of_cloth(c: &mut Canvas, color: impl Fn(f32, f32, i32, i32) -> Option<(Tones, f32)>) {
    part(c, |c| {
        paint(c, |x, y| {
            let u = (x as f32 - 32.5) / 22.5;
            if u.abs() > 1.0 {
                return None;
            }
            let bow = 1.0 - u * u;
            let (far, near) = (21.0 + bow * 7.0, 22.0 + bow * 18.0);
            let v = (y as f32 - far) / (near - far).max(1.0);
            if !(0.0..=1.0).contains(&v) {
                return None;
            }
            let (tones, lift) = color(u, v, x, y)?;
            // Deep in the middle, and light where it bends over in front.
            let level = if v < 0.55 {
                2.4 - v * 1.6
            } else if v < 0.8 {
                3.7 - u * 0.6
            } else {
                2.5 - u * 0.6
            };
            Some(pick(&tones, level + lift))
        });
    });
}

/// The cords from the ends of the cloth to a post on either side.
fn cords(c: &mut Canvas, ends: [(i32, i32); 2], color: u32) {
    for (post, x) in ends.into_iter().zip([10, 55]) {
        for y in [21, 24] {
            c.line(post, (x, y), PLUM[1]);
            c.line((post.0, post.1 - 1), (x, y - 1), color);
        }
    }
}

pub fn hammock(look: usize) -> Sprite {
    let mut c = Canvas::new(66, 58);
    let foot = 50;
    match look % 3 {
        0 => {
            for side in [-1.0f32, 1.0] {
                part(&mut c, |c| {
                    tube(c, &FUR, 90, |t| (32.5 + side * (27.0 + (t * PI).sin() * 1.6), 50.0 - t * 38.0, 2.6 - t * 0.7))
                });
            }
            cords(&mut c, [(5, 17), (60, 17)], CREAM[4]);
            bed_of_cloth(&mut c, |u, _, _, _| Some((if ((u + 1.0) * 6.5) as i32 % 2 == 0 { ICE } else { CREAM }, 0.4)));
            // A fringe, a pillow, and the tops of the trees.
            for x in (13..54).step_by(3) {
                let u = (x as f32 - 32.5) / 22.5;
                let y = (22.0 + (1.0 - u * u) * 18.0) as i32;
                part(&mut c, |c| c.rect(x, y + 1, 1, 3, CREAM[4]));
            }
            part(&mut c, |c| ball(c, (17.5, 23.0), (6.0, 3.4), &CORAL, 0.6));
            for (n, x) in [7.4f32, 57.6].into_iter().enumerate() {
                part(&mut c, |c| {
                    clouds(c, &[(x - 2.0, 11.0, 4.4), (x + 2.4, 10.4, 4.2), (x, 7.0, 4.6)], &MINT, 750 + n as u32)
                });
            }
        }
        1 => {
            // A net between two oars. It has caught a cushion.
            for side in [-1.0f32, 1.0] {
                part(&mut c, |c| {
                    tube(c, &APRICOT, 80, |t| (32.5 + side * 27.5, 50.0 - t * 36.0, 1.7));
                    let (x, tones) = (32.5 + side * 27.5, if side < 0.0 { &CORAL } else { &ICE });
                    paint(c, |px, py| {
                        let (dx, dy) = ((px as f32 - x) / 4.2, (py as f32 - 10.0) / 9.0);
                        (dx.abs().powf(2.6) + dy.abs().powf(2.6) <= 1.0)
                            .then(|| pick(if (6..10).contains(&py) { &SNOW } else { tones }, 3.5 - dx - dy * 0.4))
                    });
                });
            }
            cords(&mut c, [(5, 22), (60, 22)], GOLD[3]);
            bed_of_cloth(&mut c, |_, v, x, y| {
                let knot = (x + y).rem_euclid(4) == 0 || (x - y).rem_euclid(4) == 0;
                (knot || v < 0.12 || v > 0.86).then_some((if v > 0.86 { CORAL } else { GOLD }, 0.8))
            });
            part(&mut c, |c| {
                c.stamp(
                    9,
                    15,
                    &[
                        "...3333.....",
                        ".33443332..3",
                        "344444333.33",
                        "34k443333332",
                        "344443332222",
                        ".33333222.22",
                        "...2222....2",
                    ],
                    false,
                    inks(&CORAL, &CORAL),
                )
            });
            part(&mut c, |c| {
                c.stamp(
                    49,
                    26,
                    &["...3...", "..343..", "3344432", ".33432.", ".32.22.", ".2...2."],
                    false,
                    inks(&APRICOT, &APRICOT),
                )
            });
            for x in [23, 32, 42] {
                part(&mut c, |c| ball(c, (x as f32, 42.4 - ((x - 32) as f32).abs() * 0.12), (2.2, 2.2), &SNOW, 0.6));
            }
        }
        _ => {
            // A pod in which the peas have made room.
            for side in [-1.0f32, 1.0] {
                part(&mut c, |c| {
                    tube(c, &MINT, 90, |t| {
                        (32.5 + side * (28.0 - (t * PI).sin() * 1.4), 50.0 - t * 32.0, 2.3 - t * 0.6)
                    });
                    tube(c, &MINT, 90, |t| {
                        let (a, r) = (t * TAU * 1.05, 6.4 * (1.0 - t * 0.72));
                        (32.5 + side * (28.0 - 6.4 + a.cos() * r), 18.0 - a.sin() * r * 1.25, 1.7 - t * 0.5)
                    });
                });
            }
            part(&mut c, |c| {
                for y in 20..48 {
                    for x in 6..60 {
                        let u = (x as f32 - 32.5) / 26.0;
                        let bow = 1.0 - u.abs().powf(2.2);
                        let (far, near) = (22.0 + bow * 4.0, 22.0 + bow * 19.0);
                        let v = (y as f32 - far) / (near - far).max(1.0);
                        if u.abs() <= 1.0 && (0.0..=1.0).contains(&v) {
                            let level = if v < 0.45 { 1.3 - v } else { 4.1 - (v - 0.45) * 3.0 - u * 0.7 };
                            c.set(x, y, pick(&MINT, level));
                        }
                    }
                }
            });
            for (x, y, r) in [(15.0, 26.0, 3.6), (50.0, 26.0, 3.6), (23.0, 28.6, 4.2), (42.0, 28.6, 4.2)] {
                part(&mut c, |c| ball(c, (x, y), (r, r * 0.94), &GREEN, 0.5));
            }
            // The near half of the pod in front of the peas.
            part(&mut c, |c| {
                paint(c, |x, y| {
                    let u = (x as f32 - 32.5) / 26.0;
                    let bow = 1.0 - u.abs().powf(2.2);
                    let (from, to) = (23.0 + bow * 9.0, 22.0 + bow * 20.0);
                    let v = (y as f32 - from) / (to - from).max(1.0);
                    let vein = ((x as f32 + v * 5.0) % 7.0) < 1.0 && v > 0.2;
                    (u.abs() <= 1.0 && (0.0..=1.0).contains(&v)).then(|| {
                        pick(&MINT, if v < 0.16 { 4.4 } else { 3.6 - v * 1.6 - u * 0.8 - vein as i32 as f32 * 0.7 })
                    })
                })
            });
            for (x, y) in [(10, 25), (55, 24)] {
                c.stamp(x - 1, y - 2, &[".4.", "4y4", ".4."], false, inks(&SNOW, &SNOW));
            }
            // Fireflies have moved into the curls.
            for x in [11, 54] {
                sparks(&mut c, 0xFFF3A8, &[(x, 18), (x - 1, 18), (x + 1, 18), (x, 17), (x, 19)]);
            }
        }
    }
    level_off(&mut c, foot);
    standing(sprite(c, (32, foot), 0.0, 20), |x| !(10..56).contains(&x))
}
