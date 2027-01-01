//! What she keeps: the kettle, the jars, the cups of her guests.

use super::wood::{BAMBOO, BARK, BOARD, DARK, dither, part, places, rough, shadow, string};
use crate::art_props::{self, Tones, pick, roundness, tube};
use crate::canvas::Canvas;
use pup_shared::map::Prop;
use std::f32::consts::{PI, TAU};

pub const COPPER: Tones = [0x4C1F36, 0x883C3C, 0xC2683C, 0xEDA05C, 0xFFE3AE];
const PATINA: Tones = [0x2C4450, 0x46706A, 0x6FA08C, 0xA2CBA8, 0xDDF0CC];
const IRON: Tones = [0x241C38, 0x3C3350, 0x5E5470, 0x8C8098, 0xC0B4C0];
pub const FOX: Tones = [0x6A2638, 0x9C3B3C, 0xCB5D43, 0xE98A5C, 0xFBC290];
pub const OCHRE: Tones = [0x7A4A34, 0xA97338, 0xD9A345, 0xF2C96C, 0xFDEBB0];
pub const CREAM: Tones = [0x86647A, 0xB79499, 0xE0C4B6, 0xF7E6D0, 0xFFF9EA];
pub const TEAL: Tones = [0x203F55, 0x2F6070, 0x4A8A8C, 0x7DB8A8, 0xBCE0C8];
pub const PLUM: Tones = [0x3A2150, 0x583672, 0x7E5499, 0xAB82BF, 0xD9B8E0];
pub const ROSE: Tones = [0x7A2E58, 0xAC4C74, 0xD97A92, 0xF3ABB0, 0xFFDCD6];
const GLASS: Tones = [0x3A4A68, 0x5F7C92, 0x8FB0B4, 0xC4DCD2, 0xFFFFF4];
const CORD: u32 = 0xB08A6C;

pub fn rows(c: &mut Canvas, (x, y): (i32, i32), inks: &[(char, u32)], rows: &[&str]) {
    c.stamp(x, y, rows, false, |letter, _, _| inks.iter().find(|i| i.0 == letter).map(|i| i.1));
}

/// Rows of digits are steps of the first tones, letters those of the second.
fn toned(c: &mut Canvas, at: (i32, i32), a: &Tones, b: &Tones, art: &[&str]) {
    part(c, |c| {
        c.stamp(at.0, at.1, art, false, |l, _, _| match l {
            '0'..='4' => Some(a[l as usize - '0' as usize]),
            'a'..='e' => Some(b[l as usize - 'a' as usize]),
            'T' => Some(0xA85C34),
            't' => Some(0xD08A48),
            _ => None,
        });
    });
}

pub fn ball(c: &mut Canvas, (cx, cy): (f32, f32), (rx, ry): (f32, f32), tones: &Tones, lift: f32) {
    for (x, y) in places((cx - rx) as i32 - 1, (cy - ry) as i32 - 1, rx as i32 * 2 + 4, ry as i32 * 2 + 4) {
        let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
        if dx * dx + dy * dy < 0.98 {
            c.set(x, y, pick(tones, roundness(dx, dy) + lift + dither(x, y) * 0.35));
        }
    }
}

// --- the kettle ------------------------------------------------------------------

/// The old kettle, as big as a pup, with its foot at the given point.
pub fn kettle(c: &mut Canvas, (x, y): (i32, i32)) {
    let (fx, fy) = (x as f32, y as f32);
    // The handle first, it is behind the lid. Its grip is wound with cord.
    part(c, |c| {
        tube(c, &IRON, 90, |t| {
            let a = PI + t * PI;
            (fx + a.cos() * 15.0, fy - 27.0 + a.sin() * 17.0, 1.5)
        });
        for n in -6i32..=6 {
            let px = x + n;
            let py = y - 44 + n * n / 22;
            c.rect(px, py, 1, 4, if n.rem_euclid(3) == 0 { OCHRE[0] } else { OCHRE[if n < 0 { 3 } else { 2 }] });
        }
    });
    part(c, |c| {
        tube(c, &COPPER, 60, |t| (fx + 14.0 + t * 14.0, fy - 12.0 - t * t * 17.0, 4.2 - t * 2.0));
        c.rect(x + 26, y - 31, 6, 1, COPPER[3]);
        c.rect(x + 27, y - 30, 4, 1, COPPER[0]);
    });
    part(c, |c| {
        for (px, py) in places(x - 24, y - 34, 49, 36) {
            let (dx, dy) = ((px - x) as f32 / 20.5, (py as f32 - fy + 15.5) / 16.0);
            // Flat at the bottom, with shoulders.
            let d = dx.abs().powf(2.3) + dy.abs().powf(2.3);
            if d > 1.0 || py > y {
                continue;
            }
            let mut level = roundness(dx * 1.02, dy * 0.95) - 0.45;
            // The dents of many years, and the light of the coals from below.
            let dent = rough(px as f32 / 5.0, py as f32 / 5.0, 962);
            level += dent * 0.9;
            if dy > 0.5 {
                level += (dy - 0.5) * 4.2 * (1.0 - dx.abs() * 0.6);
            }
            // Something of the lake shows in its dark side.
            if dx > 0.62 && dx < 0.82 && dy.abs() < 0.5 {
                level += 0.8;
            }
            let green = rough(px as f32 / 6.0, py as f32 / 4.0, 963) > 0.27 && dy < 0.2;
            c.set(px, py, pick(if green { &PATINA } else { &COPPER }, level + dither(px, py) * 0.5));
        }
        for dx in -19i32..=19 {
            let low = (dx * dx) / 170;
            c.set(x + dx, y - 17 - low, COPPER[if dx < 6 { 1 } else { 0 }]);
            c.set(x + dx, y - 16 - low, COPPER[if dx < 0 { 4 } else if dx < 10 { 3 } else { 2 }]);
            if dx % 6 == 0 {
                c.set(x + dx, y - 14 - low, COPPER[4]);
                c.set(x + dx + 1, y - 13 - low, COPPER[0]);
            }
        }
    });
    part(c, |c| {
        ball(c, (fx, fy - 30.0), (10.0, 4.2), &COPPER, 0.0);
        ball(c, (fx, fy - 35.5), (2.6, 2.6), &COPPER, 0.6);
    });
    for (dx, dy) in [(-11, -25), (-12, -24), (-13, -23), (-12, -23), (-15, -20), (-15, -19)] {
        c.set(x + dx, y + dy, 0xFFF6DC);
    }
}

/// The bowl of coals that it sits on.
pub fn coals(c: &mut Canvas, (x, y): (i32, i32)) {
    part(c, |c| {
        for (px, py) in places(x - 19, y, 39, 9) {
            let wide = 19 - (py - y) * (py - y) / 5;
            if (px - x).abs() <= wide {
                c.set(px, py, pick(&IRON, 2.6 - (py - y) as f32 * 0.25 - (px - x) as f32 / 22.0 + dither(px, py) * 0.5));
            }
        }
    });
    for dx in -15i32..=15 {
        let hot = pup_shared::map::hash(dx / 2, 1, 961) % 5;
        for dy in 0..2 + (hot > 2) as i32 {
            c.glow(x + dx, y - 1 + dy, [0xE8553C, 0xFF8A3C, 0xFFC052, 0xFFE79A, 0xFF6E3C][hot as usize]);
        }
    }
}

// --- her own things --------------------------------------------------------------

/// The hole in the trunk where she sleeps when it rains.
pub fn den(c: &mut Canvas, (x, y): (i32, i32)) {
    let (fx, fy) = (x as f32, y as f32);
    for (px, py) in places(x - 14, y - 15, 29, 31) {
        let d = ((px as f32 - fx) / 11.5).powi(2) + ((py as f32 - fy) / 12.5).powi(2);
        let inner = ((px as f32 - fx - 0.8) / 8.6).powi(2) + ((py as f32 - fy - 0.6) / 9.6).powi(2);
        if inner < 1.0 {
            let deep = (py as f32 - fy) * 0.1 + (px as f32 - fx) * 0.05;
            c.set(px, py, [0x1C1028, 0x2A1733, 0x43223A][(0.9 + deep + dither(px, py)).clamp(0.0, 2.0) as usize]);
        } else if d < 1.0 {
            let light = -(px as f32 - fx) * 0.08 - (py as f32 - fy) * 0.1;
            c.set(px, py, pick(&BARK, 2.5 + light + dither(px, py) * 0.5));
        } else if d < 1.2 {
            c.blend(px, py, DARK, 130);
        }
    }
    // A pillow, and the blanket that always hangs out.
    part(c, |c| {
        ball(c, (fx + 0.5, fy + 5.5), (6.5, 3.6), &CREAM, -0.6);
    });
    part(c, |c| {
        for (px, py) in places(x - 7, y + 7, 11, 16) {
            let long = 12 + (px - x + 7) / 3;
            if py < y + 7 + long {
                let stripe = (py - y + (px - x) / 4).rem_euclid(6);
                let fold = ((px - x) as f32 * 1.1).sin() * 0.6;
                let tones = if stripe < 3 { &FOX } else { &CREAM };
                c.set(px, py, pick(tones, 2.5 + fold - (py == y + 7) as i32 as f32 * 1.2));
            }
        }
        for px in (x - 7..x + 4).step_by(2) {
            c.set(px, y + 19 + (px - x + 7) / 3, CREAM[2]);
        }
    });
}

/// Three claws at once, again and again, on the way up.
pub fn claws(c: &mut Canvas, (x, y): (i32, i32), long: i32, lean: i32) {
    for k in 0..3 {
        let (left, top) = (x + k * 3, y + [1, 0, 2][k as usize]);
        for n in 0..long {
            let at = left + lean * n / long;
            let thin = n < 2 || n > long - 3;
            c.set(at, top + n, if thin { BARK[3] } else { 0xEFBE8C });
            if !thin {
                c.set(at + 1, top + n, BARK[0]);
            }
        }
    }
}

/// A guest who cannot write yet has drawn her, and it hangs where she climbs
/// past it every day.
pub fn portrait(c: &mut Canvas, (x, y): (i32, i32)) {
    let inks = [
        ('p', CREAM[4]), ('q', CREAM[3]), ('s', CREAM[2]), ('o', 0xE0602F), ('w', 0xFFFFFF), ('b', 0x4A2434), ('r', 0xF0A050), ('g', 0x6AA870), ('n', 0xC03A3A),
    ];
    part(c, |c| {
        rows(c, (x, y), &inks, &[
            "........n........",
            "ppppppppnpppppppq",
            "pwwppppwwppppbbpq",
            "pwowoowowppproopq",
            "ppooooooppporrppq",
            "ppbooobopppropppq",
            "pwwobbowwpporpppq",
            "pppwwwwppoooppppq",
            "ppppooooooooppppq",
            "ppppobboobboppppq",
            "ppgpbbppbbpgppppq",
            "pgggggggggggggppq",
            "sqqqqqqqqqqqqqqqs",
        ]);
    });
    for dx in 2..17 {
        c.blend(x + dx, y + 14, DARK, 120);
    }
}

/// How tall the guests are, with a dot of paint for each.
pub fn heights(c: &mut Canvas, (x, y): (i32, i32)) {
    for (n, (dy, color)) in [(0, TEAL[3]), (5, ROSE[3]), (8, OCHRE[3]), (14, PLUM[4])].into_iter().enumerate() {
        let long = 5 + n as i32 % 2 * 2;
        c.rect(x, y + dy, long, 1, 0xF2C594);
        c.rect(x, y + dy + 1, long, 1, BARK[0]);
        c.rect(x + long + 1, y + dy - 1, 2, 2, color);
    }
}

/// Where she lies. It is still warm.
pub fn blanket(c: &mut Canvas, (left, right): (i32, i32), top: impl Fn(i32) -> i32) {
    part(c, |c| {
        for x in left..right {
            let t = (x - left) as f32 / (right - left) as f32;
            let dent = ((t * PI).sin() * 2.2) as i32;
            let edge = 15 + ((x as f32 * 0.42).sin() * 1.6) as i32;
            for d in -3 + dent..edge {
                let y = top(x) + d;
                let (u, v) = ((x - left) / 6, (d + 3) / 6);
                let knit = (x + d * 2).rem_euclid(3) == 0;
                let fold = (x as f32 * 0.55 + d as f32 * 0.05).sin() * 0.5;
                let tones = [&TEAL, &CREAM, &OCHRE][((u + v) % 3) as usize];
                let seam = (x - left) % 6 == 0 || (d + 3) % 6 == 0;
                let level = 2.9 - (d.max(0) as f32) * 0.07 + fold - knit as i32 as f32 * 0.5 - seam as i32 as f32 * 0.7 + (d < 0) as i32 as f32 * 0.6;
                c.set(x, y, pick(tones, level));
            }
            if x % 2 == 0 {
                c.set(x, top(x) + edge, CREAM[2]);
            }
        }
    });
    // She is losing her winter coat.
    for (dx, d) in [(7, -1), (8, 0), (14, 1), (15, 1), (16, 2), (22, 0), (23, -1), (27, 1), (11, 4), (20, 6)] {
        c.set(left + dx, top(left + dx) + d + 1, FOX[3]);
        c.set(left + dx + 1, top(left + dx) + d + 1, FOX[2]);
    }
}

/// A shoot of bamboo with the marks of small teeth.
pub fn snack(c: &mut Canvas, (x, y): (i32, i32)) {
    toned(c, (x, y), &super::leaf::GREEN, &BAMBOO, &[
        "..............3.",
        "............332.",
        "cb.cddcdddbcdd..",
        "ccddccbcccbcccb.",
        ".bcbbbabbbabb...",
    ]);
}

/// The cup that she forgets on the branch.
pub fn own_cup(c: &mut Canvas, (x, y): (i32, i32)) {
    toned(c, (x - 5, y - 7), &FOX, &CREAM, &["3333332..", "4TTTTT222", "4433322.1", "4443322.1", ".44322211", "..3322..."]);
}

// --- tea in jars -----------------------------------------------------------------

/// A plank in the arms of a branch, with everything that one can brew.
pub fn jars(c: &mut Canvas, x: i32, y: i32) {
    for n in 0..2 {
        let px = x + 9 + n * 44;
        string(c, (px, y + 1), (px + 3, y + 8), 0.0, CORD);
        string(c, (px + 6, y + 1), (px + 3, y + 8), 0.0, CORD);
    }
    part(c, |c| {
        for (px, py) in places(x, y, 64, 4) {
            let grain = rough(px as f32 / 9.0, py as f32, 964) * 1.2;
            c.set(px, py, pick(&BOARD, [3.3, 2.5, 2.1, 1.1][(py - y) as usize] + grain - (px - x) as f32 / 90.0));
        }
    });
    // Clay with a cloth over it; leaves in glass; a tin; the star; blue and
    // white; and honey.
    toned(c, (x + 2, y - 15), &FOX, &CREAM, &[
        "..ddddd..", ".ddcddcb.", "bb1b1b1ba", ".cbcbcba.", ".3322221.", "332222211", "332222211", "332222211", "332222211", "322222111", "322222110", "322221110", ".2222111.", ".2211110.", "..11110..",
    ]);
    toned(c, (x + 13, y - 19), &GLASS, &super::leaf::GREEN, &[
        "..2222..", ".111111.", "..3322..", ".343322.", "34333321", "3.cdcc.1", "4cdccbc1", "4ccbcbb1", "3dccbcb1", "4cbcdbb1", "3ccbbab1", "4bcbcbb1", "3cbbcba1", "3bcbabb1", "4bbabba1", "3babbab1", ".bbabaa.", ".222211.", "........",
    ]);
    toned(c, (x + 23, y - 11), &ROSE, &OCHRE, &[
        "..eddc..", ".dddccb.", "bbbbbbba", "43332221", "433ee221", "43eddc21", "43eddc21", "433dc221", "43332221", "33322211", ".322211.",
    ]);
    star_jar(c, (x + 38, y));
    toned(c, (x + 46, y - 14), &CREAM, &PLUM, &[
        "...44...", "..3332..", ".bbbbbb.", "..4332..", ".443322.", "44433322", "4c43c332", "4bc4bc32", "44c44c32", "4b43b332", "44433322", ".443322.", "..b bb..", "..3222..",
    ]);
    toned(c, (x + 56, y - 9), &OCHRE, &BOARD, &[
        "....d..", "...d...", "..d....", "0111110", ".32221.", "4333221", "4332221", "3322211", ".22111.",
    ]);
}

/// Night tea has one small star.
fn star_jar(c: &mut Canvas, (x, y): (i32, i32)) {
    toned(c, (x - 5, y - 17), &GLASS, &BOARD, &[
        "...dcb...", "..ddccb..", "..bbbbb..", "..33222..", ".3333222.", "3.......1", "4.......1", "3.......1", "4.......1", "3.......1", "4.......1", "3.......1", "3.......1", "3.......1", ".3.....1.", ".3332221.", "..22211..",
    ]);
    for (px, py) in places(x - 4, y - 12, 7, 10) {
        let d = ((px - x + 1) as f32).hypot((py - y + 7) as f32);
        c.glow(px, py, if d < 2.6 { 0xF6C878 } else if d + dither(px, py) * 2.0 < 4.2 { 0xB88A7A } else { 0x6C6484 });
    }
    let (sx, sy) = (x - 1, y - 7);
    for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (0, -2), (2, 0), (-2, 0), (-1, 1), (1, 1), (-1, 2), (1, 2)] {
        c.glow(sx + dx, sy + dy, if dx == 0 && dy < 2 { 0xFFFBE0 } else { 0xFFE98E });
    }
}

// --- the cups of the guests --------------------------------------------------------

/// Everybody has one here, and she knows which.
pub fn hanging_cups(c: &mut Canvas, branch: impl Fn(i32) -> i32) {
    let thimble: &[&str] = &[".344432.", "34443221", "24323121", "34232121", "24323121", ".4232121", ".243211.", "..2211.."];
    let float: &[&str] = &["..44433...", ".4TTTTT3..", "4444333222", "4444333222", "dddcccbbba", "dddcccbbba", ".ddccbbba.", "..dccbba..", "....bb...."];
    let tin: &[&str] = &["333322....", "3TTTT2221.", "433322..1.", "2e22211.1.", "433322..1.", "2222e1111.", "433322....", "433321....", "222211...."];
    let pot: &[&str] = &["..c.......", "...cd.....", "43c3322221", "4333322221", "1111111110", ".32222211.", ".32222211.", "..322211..", "..322211..", "...2211..."];
    let bowl: &[&str] = &["33333333332", "4TTTTTTTT32", "4443dd33221", "344dccd3221", ".443dd3221.", "..3333221..", "....221...."];
    let mug: &[&str] = &["3333332...", "4TTTTT222.", "4433322..2", "dddcccb..2", "4433322..1", "dddcccb11.", "4433322...", ".433221..."];
    let cups: [(i32, i32, &[&str], &Tones, &Tones); 6] = [
        (282, 7, mug, &TEAL, &CREAM),
        (297, 13, float, &FOX, &CREAM),
        (310, 6, thimble, &IRON_LIGHT, &IRON),
        (324, 19, bowl, &ROSE, &CREAM),
        (338, 11, tin, &TEAL, &FOX),
        (352, 23, pot, &FOX, &super::leaf::GREEN),
    ];
    for (x, long, art, a, b) in cups {
        let top = branch(x);
        let (w, y) = (art.iter().map(|r| r.len()).max().unwrap_or(0) as i32, top + long);
        // A loop around the branch, and the string that parts above the cup.
        part(c, |c| c.rect(x - 1, top - 8, 2, 9, CORD));
        string(c, (x, top + 1), (x, y - 6), 0.0, CORD);
        string(c, (x, y - 6), (x - w / 2 + 1, y), 0.0, CORD);
        string(c, (x, y - 6), (x + w / 2 - 2, y), 0.0, CORD);
        toned(c, (x - w / 2, y), a, b, art);
    }
    // Nobody has come for the last one since March.
    string(c, (352, branch(352) + 18), (347, branch(352) + 23), 0.0, 0xCFC0DA);
}
const IRON_LIGHT: Tones = [0x5E5470, 0x857C98, 0xAFA8BC, 0xD8D2DA, 0xFFFBF2];

// --- blinds ------------------------------------------------------------------------

/// A blind of reeds, rolled up as far as somebody felt like.
pub fn blind(c: &mut Canvas, (x, y): (i32, i32), (w, long): (i32, i32), slant: i32) {
    part(c, |c| {
        for (px, py) in places(x, y, w, long + 3) {
            let end = long + slant * (px - x) / w;
            if py - y >= end {
                continue;
            }
            let cord = (px - x - 5).rem_euclid((w - 11).max(4)) < 1;
            let lit = [0.3, -0.7][(py % 2) as usize] + rough(px as f32 / 14.0, py as f32, 966) * 1.2;
            let level = 1.55 + lit - (py - y < 4) as i32 as f32 * 0.9 + cord as i32 as f32 * 1.2;
            c.set(px, py, pick(&BAMBOO, level));
        }
    });
    part(c, |c| {
        for (px, py) in places(x - 1, y + long - 1, w + 2, 9 + slant.abs()) {
            let d = py - y - long - slant * (px - x) / w;
            if (0..7).contains(&d) {
                let end = px < x + 1 || px > x + w - 2;
                let level = [3.1, 3.6, 2.7, 2.2, 1.6, 1.0, 0.4][d as usize] - end as i32 as f32 * 1.2;
                c.set(px, py, pick(&BAMBOO, level + rough(px as f32 / 9.0, d as f32, 967)));
            }
        }
    });
    for px in [x + 5, x + w - 6] {
        let py = y + long + slant * (px - x) / w;
        c.rect(px, py - 1, 2, 9, FOX[2]);
        c.rect(px + 1, py - 1, 1, 9, FOX[1]);
        c.rect(px, py + 8, 1, 5, FOX[2]);
    }
}

// --- on the floor -----------------------------------------------------------------

/// Something that one can also have at home, with its foot at a point.
pub fn known(c: &mut Canvas, kind: Prop, look: usize, (x, y): (i32, i32)) {
    let it = art_props::draw(kind, look);
    c.draw(&it.art, x - it.foot.0, y - it.foot.1, false);
}

/// A flat basket for drying leaves, leaned against the wall.
pub fn tray(c: &mut Canvas, (x, y): (i32, i32), r: f32) {
    let (fx, fy) = (x as f32, y as f32);
    part(c, |c| {
        for (px, py) in places(x - r as i32 - 1, y - r as i32 - 1, r as i32 * 2 + 3, r as i32 * 2 + 3) {
            let (dx, dy) = ((px as f32 - fx) / (r * 0.94), (py as f32 - fy) / r);
            let d = dx.hypot(dy);
            if d > 1.0 {
                continue;
            }
            let weave = ((px + py) / 3 + (px - py).div_euclid(3)).rem_euclid(2) == 0;
            let level = if d > 0.84 { 2.6 - dx - dy * 0.8 } else { 1.5 + weave as i32 as f32 * 0.9 + (dx + dy) * 0.5 };
            c.set(px, py, pick(&BAMBOO, level + dither(px, py) * 0.3));
        }
    });
}

/// A chest from far away, with a paw burnt into it.
pub fn chest(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32)) {
    shadow(c, (x as f32 + w as f32 / 2.0 + 3.0, y as f32), (w as f32 * 0.68, 6.0), 0.7);
    part(c, |c| {
        for (px, py) in places(x, y - h, w, h) {
            let (dx, dy) = (px - x, py - y + h);
            let level = if dy < 6 {
                3.3 - (dy == 5) as i32 as f32 * 2.0 + rough(px as f32 / 8.0, py as f32, 968)
            } else {
                2.4 - dx as f32 / w as f32 * 0.9 - ((dy - 6) % 7 == 6) as i32 as f32 * 1.1 + rough(px as f32 / 9.0, py as f32, 969)
            };
            let strap = dx < 2 || dx >= w - 2;
            c.set(px, py, pick(if strap { &IRON } else { &BOARD }, level - strap as i32 as f32 * 0.4));
        }
    });
    let (cx, cy) = (x + w / 2, y - h / 2 + 4);
    for (dx, dy) in [(-3, -2), (-1, -4), (1, -4), (3, -2), (-1, 0), (0, 0), (1, 0), (-2, 1), (-1, 1), (0, 1), (1, 1), (2, 1), (-1, 2), (1, 2), (0, -1)] {
        c.set(cx + dx, cy + dy, BOARD[0]);
    }
}

/// The five cushions, each from somebody else: a red one with a button, a coil
/// of rope, a star, a knitted one with tassels, and a big leaf.
pub fn cushion(c: &mut Canvas, which: usize, (x, y): (i32, i32)) {
    let (fx, fy) = (x as f32, y as f32);
    shadow(c, (fx + 1.0, fy + 3.0), (17.0, 6.5), 0.7);
    match which {
        0 => {
            part(c, |c| ball(c, (fx, fy), (13.5, 5.6), &FOX, 0.0));
            part(c, |c| c.rect(x - 2, y - 2, 3, 2, CREAM[3]));
            for (dx, dy) in [(-7, 0), (-5, -1), (5, 0), (7, 1), (0, 3), (-2, 3)] {
                c.set(x + dx, y + dy, FOX[0]);
            }
        }
        1 => part(c, |c| {
            for (px, py) in places(x - 14, y - 6, 29, 14) {
                let d = ((px as f32 - fx) / 14.0).hypot((py as f32 - fy - if py > y { 1.5 } else { 0.0 }) / 5.6);
                if d <= 1.0 {
                    let turn = ((py as f32 - fy) * 2.5).atan2(px as f32 - fx) / TAU;
                    let coil = (d * 3.3 + turn).fract();
                    let twist = (px * 2 + py).rem_euclid(4) == 0;
                    c.set(px, py, pick(&OCHRE, 3.2 - (coil < 0.28) as i32 as f32 * 1.9 - twist as i32 as f32 * 0.8 - (py > y + 4) as i32 as f32));
                }
            }
        }),
        2 => part(c, |c| {
            for (px, py) in places(x - 17, y - 9, 35, 20) {
                let (dx, dy) = (px as f32 - fx, (py as f32 - fy - 1.0) * 2.1);
                let a = dy.atan2(dx) + PI / 2.0;
                let arm = 0.5 + 0.5 * (a * 5.0).cos();
                if dx.hypot(dy) < 9.5 + arm * 7.5 {
                    c.set(px, py, pick(&PLUM, 3.1 - dx / 14.0 - dy / 13.0 + arm * 0.5 + dither(px, py) * 0.4));
                }
            }
        }),
        3 => {
            part(c, |c| {
                for (px, py) in places(x - 14, y - 6, 29, 13) {
                    let lean = (y - py) / 3;
                    if (px - x - lean).abs() <= 13 {
                        let (u, v) = ((px - x - lean + 13) / 5, (py - y + 6) / 4);
                        let tones = if (u + v) % 2 == 0 { &TEAL } else { &CREAM };
                        c.set(px, py, pick(tones, 2.9 - (py > y + 3) as i32 as f32 * 1.1 - ((px + py) % 2) as f32 * 0.4));
                    }
                }
            });
            for (dx, dy) in [(-16, 6), (13, 6), (-12, -7), (15, -7)] {
                c.rect(x + dx, y + dy, 2, 3, FOX[2]);
                c.set(x + dx, y + dy + 3, FOX[1]);
            }
        }
        _ => part(c, |c| {
            for (px, py) in places(x - 17, y - 7, 35, 16) {
                let (dx, dy) = ((px as f32 - fx) / 17.0, (py as f32 - fy) / 6.6);
                let half = (1.0 - dx * dx).max(0.0).powf(0.8);
                if dy.abs() <= half {
                    let vein = ((dx * 17.0 + dy.abs() * 5.0) as i32).rem_euclid(5) == 0;
                    let level = 2.7 - dy * 0.9 - vein as i32 as f32 * 0.7 - (dy.abs() < 0.12) as i32 as f32;
                    c.set(px, py, pick(&super::leaf::GREEN, level + dither(px, py) * 0.3));
                }
            }
            c.rect(x + 16, y - 1, 3, 2, super::leaf::GREEN[1]);
        }),
    }
}

/// There is always one more cushion.
pub fn pile(c: &mut Canvas, (x, y): (i32, i32)) {
    let (fx, fy) = (x as f32, y as f32);
    shadow(c, (fx + 3.0, fy + 4.0), (26.0, 9.0), 0.75);
    for (dx, dy, rx, ry, tones, mark) in [
        (0.0, 0.0, 19.0, 6.4, &ROSE, 0),
        (2.0, -9.0, 17.0, 6.0, &TEAL, 1),
        (-2.0, -17.5, 15.0, 5.6, &OCHRE, 2),
        (1.0, -25.0, 12.0, 5.0, &CREAM, 3),
    ] {
        part(c, |c| {
            ball(c, (fx + dx, fy + dy), (rx, ry), tones, -0.1);
            for px in (fx + dx - rx) as i32..=(fx + dx + rx) as i32 {
                for py in (fy + dy - ry) as i32..=(fy + dy + ry) as i32 + 1 {
                    if !c.solid(px, py) {
                        continue;
                    }
                    let (u, v) = (px - x, py - (fy + dy) as i32);
                    match mark {
                        0 if u.rem_euclid(7) == 3 && v.rem_euclid(4) == 1 => c.set(px, py, CREAM[3]),
                        1 if (u + v * 2).rem_euclid(8) < 2 => c.set(px, py, TEAL[4]),
                        2 if v == 1 || v == -2 => c.set(px, py, FOX[2]),
                        3 if (-1..=1).contains(&v) && (u - 1).abs() < 4 - v.abs() * 2 => c.set(px, py, if v < 0 { ROSE[3] } else if (u - 1).abs() == 1 && v == 0 { ROSE[0] } else { ROSE[2] }),
                        _ => {}
                    }
                }
            }
        });
    }
}

// --- on the table -----------------------------------------------------------------

/// Around the cup that is just being filled everybody has left something.
pub fn on_table(c: &mut Canvas, (x, y): (i32, i32)) {
    let under = |c: &mut Canvas, dx: i32, dy: i32, r: f32| shadow(c, ((x + dx) as f32 + 1.5, (y + dy) as f32), (r, r * 0.45), 0.75);
    // The cup below the stream, with its saucer.
    under(c, -36, 3, 11.0);
    part(c, |c| {
        for (px, py) in places(x - 46, y - 2, 21, 8) {
            let d = ((px - x + 36) as f32 / 9.0).hypot((py as f32 - y as f32 - 1.6) / 3.4);
            if d <= 1.0 {
                c.set(px, py, CREAM[if d > 0.75 { 4 } else { 2 }]);
            }
        }
    });
    toned(c, (x - 42, y - 6), &TEAL, &CREAM, &["ddddddddddc", "dTtttTTTTTc", "ddTTTTTTccb", "33333222221", "ddddddcccbb", ".dddddccbb.", "..dddccbb.."]);
    // Cakes of rice on a plate, one of them half eaten.
    under(c, -11, 6, 14.0);
    part(c, |c| {
        for (px, py) in places(x - 25, y, 29, 11) {
            let d = ((px - x + 11) as f32 / 12.5).hypot((py as f32 - y as f32 - 4.6) / 4.6);
            if d <= 1.0 {
                c.set(px, py, if d > 0.86 { TEAL[3] } else if d > 0.7 { CREAM[4] } else { CREAM[2] });
            }
        }
    });
    part(c, |c| ball(c, ((x - 16) as f32, y as f32 + 3.0), (3.8, 3.2), &ROSE, 0.5));
    part(c, |c| ball(c, ((x - 7) as f32, y as f32 + 3.0), (3.8, 3.2), &super::leaf::GREEN, 0.5));
    part(c, |c| ball(c, ((x - 12) as f32, y as f32 - 0.6), (3.8, 3.2), &CREAM, 0.3));
    for (dx, dy) in [(3, 7), (5, 9), (1, 10)] {
        c.set(x + dx, y + dy, CREAM[3]);
    }
    fireflies(c, (x + 12, y - 1));
    // Cups of those who sit here.
    under(c, -24, -7, 7.0);
    toned(c, (x - 28, y - 13), &PLUM, &CREAM, &["33333322..", "3TTTT2222.", "4433222..2", "4d3d222..1", "4433222111", ".433221...", ".433221..."]);
    under(c, 30, -5, 7.0);
    toned(c, (x + 26, y - 11), &OCHRE, &CREAM, &["3333332", "4TTTT32", "4433321", "4343431", "3434321", ".33221.", ".33221."]);
    under(c, 35, 5, 8.0);
    toned(c, (x + 30, y), &ROSE, &CREAM, &["3333333332", "4TTTTTT332", "4443333221", ".4dd33221.", "..433221.."]);
}

/// A jar with fireflies. The lid is off; they stay because they like it.
fn fireflies(c: &mut Canvas, (x, y): (i32, i32)) {
    shadow(c, (x as f32 + 1.0, y as f32 + 1.0), (9.0, 4.0), 0.7);
    toned(c, (x - 6, y - 16), &GLASS, &BOARD, &[
        "..3333322...", "..4333321...", "...43332....", ".344333322..", "34.......21.", "4.........1.", "4.........1.", "3.........1.", "4.........1.", "3.........1.", "4.........1.", "3.........1.", "3.........1.", "3.........1.", ".3.......1..", ".333322221..", "...222211...",
    ]);
    for (px, py) in places(x - 5, y - 12, 9, 11) {
        let d = ((px - x + 1) as f32 / 4.5).hypot((py - y + 6) as f32 / 5.5) + dither(px, py) * 0.35;
        c.glow(px, py, if d < 0.45 { 0xFFF6C0 } else if d < 0.8 { 0xFFD877 } else { 0xDA9A58 });
    }
    for (dx, dy) in [(-4, -9), (1, -11), (2, -4), (-2, -3)] {
        c.glow(x + dx, y + dy, 0xFFFFF0);
    }
}

/// A mat of straw at the top of the ladder.
pub fn mat(c: &mut Canvas, (x, y): (i32, i32), (w, h): (i32, i32)) {
    shadow(c, (x as f32, y as f32 + 1.0), (w as f32 * 0.62, h as f32 * 0.75), 0.6);
    part(c, |c| {
        for (px, py) in places(x - w / 2, y - h / 2, w, h) {
            let (dx, dy) = (px - x + w / 2, py - y + h / 2);
            if (dx < 1 || dx > w - 2) && (dy < 1 || dy > h - 2) {
                continue;
            }
            let band = (dx - 4) / 2 == 0 || (w - 5 - dx) / 2 == 0;
            let straw = (dx / 2 + dy) % 3 == 0;
            c.set(px, py, pick(if band { &FOX } else { &OCHRE }, 2.7 - straw as i32 as f32 * 1.1 - (dy == h - 1) as i32 as f32 + dither(px, py) * 0.4));
        }
    });
    for py in (y - h / 2..y + h / 2).step_by(2) {
        c.set(x - w / 2 - 2, py, OCHRE[2]);
        c.set(x + w / 2 + 1, py, OCHRE[2]);
    }
}
