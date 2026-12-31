//! The small things that some fish wear or carry. They fit every shape: a
//! place is found on the finished picture from the spots of the shape.

use crate::canvas::{Canvas, shade};
use crate::fish_shapes::Spots;
use pup_shared::fish::Extra;

const GOLD: u32 = 0xF6C445;
const CREAM: u32 = 0xFFF6DF;
const LEAF: u32 = 0x6FB04E;
const RED: u32 = 0xE0525E;
const BROWN: u32 = 0x9A5B36;
const DARK: u32 = 0x3A2A35;
const ICE: u32 = 0xD8F3FF;
const SKY: u32 = 0xA9DDF2;
const FLAME: u32 = 0xFFB347;
const LIGHT: u32 = 0xFFF2A8;

fn distance(a: u32, b: u32) -> i32 {
    [16, 8, 0].iter().map(|s| ((a >> s & 255) as i32 - (b >> s & 255) as i32).abs()).sum()
}

/// Colour of a letter in the stamps below. `c` is the cloth.
fn dye(letter: char, cloth: u32) -> Option<u32> {
    Some(match letter {
        'c' => cloth,
        'd' => shade(cloth, 72),
        'y' => GOLD,
        'Y' => shade(GOLD, 74),
        'w' => CREAM,
        'W' => shade(CREAM, 82),
        'g' => LEAF,
        'G' => shade(LEAF, 74),
        'r' => RED,
        'b' => BROWN,
        'B' => shade(BROWN, 74),
        'k' => DARK,
        'i' => ICE,
        's' => SKY,
        _ => return None,
    })
}

pub struct Fitting<'a> {
    pub spots: &'a Spots,
    /// Body and accent of the species.
    pub body: u32,
    pub accent: u32,
}

impl Fitting<'_> {
    /// Cloth is in the accent colour, unless nobody could see it then, for
    /// example because the pattern has it too in the area around a point.
    fn cloth(&self, c: &Canvas, x: i32, y: i32) -> u32 {
        let around: Vec<_> = (y - 4..=y + 5)
            .flat_map(|y| (x - 5..=x + 5).map(move |x| (x, y)))
            .filter(|&(x, y)| c.solid(x, y))
            .map(|(x, y)| c.get(x, y) & 0xFFFFFF)
            .collect();
        let hidden = |cloth: u32| around.iter().filter(|&&a| distance(a, cloth) < 120).count() * 100 / around.len().max(1);
        let all = [self.accent, RED, 0x4C7FC4, 0xF2C14E, 0x7E57B8];
        let seen = all.into_iter().find(|&a| distance(self.body, a) > 150 && hidden(a) < 22);
        seen.unwrap_or_else(|| all.into_iter().min_by_key(|&a| hidden(a)).unwrap())
    }

    /// The highest and the lowest pixel of a column, if there is any.
    fn column(c: &Canvas, x: i32) -> Option<(i32, i32)> {
        Some(((0..c.h).find(|&y| c.solid(x, y))?, (0..c.h).rev().find(|&y| c.solid(x, y))?))
    }

    fn stamp(&self, c: &mut Canvas, x: i32, y: i32, rows: &[&str]) {
        let cloth = self.cloth(c, x + 4, y + 5);
        // Rather a little too low than cut off at the edge.
        let x = x.clamp(1, c.w - 1 - rows[0].len() as i32);
        let y = y.clamp(1, c.h - 1 - rows.len() as i32);
        c.stamp(x, y, rows, false, |l, _, _| dye(l, cloth));
    }

    /// Before the outline is drawn.
    pub fn wear(&self, c: &mut Canvas, extra: Extra) {
        let Spots { eye, mouth, hat, neck, back, apart } = *self.spots;
        let (hat_y, _) = Self::column(c, hat).unwrap_or((8, 20));
        let (back_y, _) = Self::column(c, back).unwrap_or((8, 20));
        let (neck_y, chin_y) = Self::column(c, neck).unwrap_or((8, 20));
        match extra {
            Extra::Crown => self.stamp(c, hat - 3, hat_y - 4, &["y..y..y", "yy.y.yy", "yyyyyyy", "YrYyYrY", "YYYYYYY"]),
            Extra::Scarf => {
                let cloth = self.cloth(c, neck + 1, (neck_y + chin_y) / 2);
                // A neck of bones is too thin to hold one.
                let thin = chin_y - neck_y < 6;
                let (neck_y, chin_y) = if thin { (neck_y - 2, chin_y + 2) } else { (neck_y, chin_y) };
                for y in neck_y..=chin_y {
                    for dx in 0..3 {
                        if thin || c.solid(neck + dx, y) {
                            c.set(neck + dx, y, if (y + dx) % 4 == 0 { shade(cloth, 130) } else { cloth });
                        }
                    }
                }
                let low = chin_y.min(c.h - 7);
                c.stamp(neck + 1, low - 1, &["ccc.", "cccc", ".ccc", ".dcc", ".ccc", ".w.w"], false, |l, _, _| dye(l, cloth));
            }
            Extra::Lure => {
                let (x, y) = ((mouth.0 - 1).max(3), (hat_y - 7).max(3));
                c.line((hat, hat_y), (hat - 1, y - 1), shade(self.body, 60));
                c.line((hat - 1, y - 1), (x + 2, y - 1), shade(self.body, 60));
                c.line((x + 1, y - 1), (x, y + 1), shade(self.body, 60));
                c.ellipse(x as f32, y as f32 + 3.0, 1.5, 1.5, LIGHT);
            }
            Extra::Wings => self.stamp(c, back - 3, back_y - 7, &[
                ".......ww.", ".....wwwww", "...wwwwwW.", "..wwwwWwww", ".wwwWwwwW.", ".wwWwwWw..", "wwWwwW....", "wwwW......", ".ww.......",
            ]),
            Extra::Sprig => self.stamp(c, hat - 3, hat_y - 5, &["gg...gg", "ggg.ggG", ".gGgGG.", "...G...", "...G...", "...G..."]),
            Extra::Candle => self.stamp(c, back - 2, back_y - 5, &["..k..", ".www.", ".wwW.", ".wwW.", "wwwWW", "YYYYY"]),
            Extra::Bubbles => {
                let x = mouth.0.max(4);
                let top = if mouth.1 > 15 { mouth.1 - 9 } else { mouth.1 + 5 };
                self.stamp(c, x - 4, top, &["..ss.", ".siis", ".siis", "..ss."]);
                self.stamp(c, x - 3, top + 5, &["ss", "si"]);
                self.stamp(c, x + 2, top - 2, &["i"]);
            }
            Extra::Moustache => {
                // Under the nose, or in the middle of a face that looks at us.
                let far = eye.0 > mouth.0 + 8;
                let (x, y) = if far { (eye.0 + apart / 2 - 4, eye.1 + 2) } else { (mouth.0 + 1, mouth.1 + 1) };
                self.stamp(c, x, y, &["k.......k", "kk.kkk.kk", ".kkkkkkk.", "..kk.kk.."]);
            }
            Extra::Toadstool => self.stamp(c, back - 3, back_y - 5, &[".rrr....", "rwrrr.rr", "rrrwrrwr", ".WwW..w.", ".WwW..w.", ".Www.WwW"]),
            Extra::Starlet => self.stamp(c, back + 9, back_y - 7, &["...y...", "..yyy..", "yyywyyy", ".yywyy.", ".yyyyy.", ".yY.Yy."]),
            Extra::Blossom => self.stamp(c, hat - 3, hat_y - 4, &[".ww.ww.", ".wwwww.", "wwyyyww", ".wyYyw.", ".wwwww.", ".ww.ww."]),
            Extra::Nightcap => self.stamp(c, hat - 3, hat_y - 6, &[
                "...ccc....", "..cddcc...", "..ccccddy.", ".cddcccyyy", ".cccddc.y.", "cccccccc..", "dddddddd..",
            ]),
            Extra::Bow => self.stamp(c, neck - 4, neck_y - 4, &["cc.....cc", "cccc.cccc", "ccdcwcdcc", "ccccwcccc", "ccc...ccc", ".c.....c."]),
            Extra::Spectacles => {
                for x in [eye.0, eye.0 + apart] {
                    for (dx, dy) in [(-1, -2), (0, -2), (1, -2), (-1, 2), (0, 2), (1, 2), (-2, -1), (-2, 0), (-2, 1), (2, -1), (2, 0), (2, 1)] {
                        c.set(x + dx, eye.1 + dy, DARK);
                    }
                }
                for x in eye.0 + 3..eye.0 + apart - 2 {
                    c.set(x, eye.1 - 1, DARK);
                }
                if apart == 6 {
                    c.rect(eye.0 + 5, eye.1 - 1, 3, 3, ICE);
                    c.set(eye.0 + 5, eye.1 + 1, SKY);
                }
            }
            Extra::Satchel => {
                for y in neck_y..=chin_y {
                    let x = neck + (y - neck_y) * 5 / (chin_y - neck_y).max(1);
                    c.set(x, y, shade(BROWN, 80));
                    c.set(x + 1, y, BROWN);
                }
                self.stamp(c, neck + 2, chin_y - 3, &["bbbbbbb", "bBBBBBb", "bbByBbb", "bbbbbbb", "BBBBBBB"]);
            }
            Extra::Notes => {
                let y = (hat_y - 6).max(1);
                self.stamp(c, mouth.0 - 3, y + 1, &[".yyyyy", ".y...y", ".y...y", "yy..yy", "yy..yy"]);
                self.stamp(c, mouth.0 + 6, y - 3, &[".ww.", ".w.w", ".w..", "ww..", "ww.."]);
            }
            Extra::Steam => {}
            Extra::Icicles => {
                for (n, dx) in (-9..=11).step_by(4).enumerate() {
                    let long = [3, 5, 4, 6, 3, 4][n % 6];
                    if let Some((_, y)) = Self::column(c, back + dx) {
                        let y = y.min(c.h - 2 - long);
                        c.rect(back + dx - 1, y, 3, 2, ICE);
                        c.rect(back + dx, y, 1, long + 1, SKY);
                        c.set(back + dx - 1, y, CREAM);
                    }
                }
            }
        }
    }

    /// Light and steam, which have no outline.
    pub fn finish(&self, c: &mut Canvas, extra: Extra) {
        let Spots { hat, back, mouth, .. } = *self.spots;
        match extra {
            Extra::Candle => {
                let wick = (0..c.h).find(|&y| c.get(back, y) & 0xFFFFFF == DARK).unwrap_or(4);
                for (dx, dy, color) in [(0, 0, LIGHT), (-1, 0, FLAME), (1, 0, FLAME), (0, -1, LIGHT), (0, -2, FLAME), (-1, -1, FLAME)] {
                    c.glow(back + dx, wick + dy, color);
                }
            }
            Extra::Lure => {
                for y in 0..c.h {
                    for x in 0..hat {
                        if c.get(x, y) & 0xFFFFFF == LIGHT {
                            c.glow(x, y, LIGHT);
                        }
                    }
                }
            }
            Extra::Starlet => {
                for i in 0..c.px.len() {
                    if [GOLD, CREAM].contains(&(c.px[i] & 0xFFFFFF)) && c.px[i] >> 24 == 255 && i as i32 % c.w > back + 7 {
                        c.px[i] = 0xFE00_0000 | c.px[i] & 0xFFFFFF;
                    }
                }
            }
            Extra::Steam => {
                // Whoever fills the picture steams from the front, like the spout
                // of a teapot, where there is still room.
                let worn = c.clone();
                let top_of = |x: i32| (0..worn.h).find(|&y| worn.solid(x, y));
                let tall = top_of(back).is_some_and(|y| y < 8);
                let places = if tall { [mouth.0, mouth.0 + 5, back + 9] } else { [back - 5, back, back + 5] };
                for (n, x) in places.into_iter().enumerate() {
                    let dx = x - back;
                    let Some(top) = top_of(x).map(|y| y.max(9)) else { continue };
                    for up in 0..8 {
                        let y = top - 2 - up;
                        let x = back + dx + [0, 1, 1, 0, -1, -1, 0, 1][((up + n as i32 * 2) % 8) as usize];
                        for (x, alpha) in [(x, 0xE0 - up as u32 * 16), (x + 1, 0x90 - up as u32 * 12)] {
                            if c.solid(x, y) {
                                c.blend(x, y, 0xFFFFFF, alpha as i32);
                            } else if y >= 0 && x < c.w {
                                c.px[(y * c.w + x) as usize] = alpha << 24 | 0xFFFFFF;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}
