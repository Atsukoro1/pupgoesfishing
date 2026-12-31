//! High walls: a room made of them looks like a doll's house from above.

use super::*;
use crate::canvas::mix;
use pup_shared::map::hash;

/// The height of the front, from the ground to the cap.
const HIGH: i32 = 26;
/// The rows of the tile that a wall across stands on.
const BACK: i32 = 8;
const FRONT: i32 = FOOT.1;
/// The columns that a wall to the back stands on.
const SIDES: Range<i32> = 4..12;

/// What a wall is made of. `x` counts from the left edge of the tile, `z` from
/// the ground up.
pub(super) trait Material {
    fn front(&self, x: i32, z: i32) -> Dab;
    /// The narrow side of a wall that comes to the front: `x` from 0 to 7.
    fn end(&self, x: i32, z: i32) -> Dab;
    /// The top. `along` runs with the wall, `over` from 0 across it, up to
    /// 5 or 7.
    fn cap(&self, along: i32, over: i32, wide: i32) -> Dab;
    fn window(&self, piece: &mut Piece);
    /// The frame of a doorway, `x` from 0 at the opening outwards.
    fn frame(&self, x: i32, z: i32) -> Dab;
}

/// A colour that is lit by the hour, or one that shines by itself.
#[derive(Clone, Copy)]
pub(super) enum Dab {
    Dull(u32),
    Bright(u32),
}
use Dab::{Bright, Dull};

impl Piece {
    fn dab(&mut self, x: i32, y: i32, dab: Dab) {
        match dab {
            Dull(color) => self.set(x, y, color),
            Bright(color) => self.glow(x, y, color),
        }
    }
}

/// The half width of a doorway.
const DOOR: i32 = 6;
/// How high it is.
const DOOR_HIGH: i32 = 22;

pub(super) fn draw(arms: Arms, made_of: &impl Material) -> Sprite {
    let mut p = Piece::new(arms);
    let across = arms.is_across();
    // Gates and windows need their whole tile, also at the end of a wall.
    let whole = across && arms.part != Part::Solid;
    let edge = if whole { 1 } else { SIDES.start };
    let left = if arms.left { -OVER } else { edge };
    let right = if arms.right { TILE + OVER } else { TILE - edge };
    let up = if arms.up { -OVER } else { BACK };
    let down = if arms.down { TILE } else { FRONT + 1 };
    let stands = |x: i32, y: i32| {
        (across && (left..right).contains(&x) && (BACK..=FRONT).contains(&y))
            || (SIDES.contains(&x) && (up..down).contains(&y))
    };
    let to_back = |x: i32, y: i32| SIDES.contains(&x) && (!across || !(BACK..=FRONT).contains(&y));

    let door = across && arms.is_gate();
    let gap = !across && arms.is_gate();
    for x in -OVER..TILE + OVER {
        // The front, down from the cap.
        let Some(foot) = (0..TILE).rev().find(|&y| stands(x, y)) else { continue };
        for z in 0..HIGH {
            let beside = (2 * x - TILE + 1).abs() / 2 - DOOR;
            let dab = if door && beside < 2 {
                if beside < 0 && z < DOOR_HIGH - (beside == -1) as i32 {
                    continue;
                }
                made_of.frame(beside, z)
            } else if to_back(x, foot) || (SIDES.contains(&x) && (arms.up || arms.down) && !(arms.left && arms.right)) {
                made_of.end(x - SIDES.start, z)
            } else {
                made_of.front(x.rem_euclid(TILE), z)
            };
            p.dab(x, foot - z, dab);
        }
    }
    for (x, y) in (-OVER..TILE).flat_map(|y| (-OVER..TILE + OVER).map(move |x| (x, y))) {
        if stands(x, y) {
            let dab = if to_back(x, y) {
                made_of.cap(y.rem_euclid(TILE), x - SIDES.start, 8)
            } else {
                made_of.cap(x.rem_euclid(TILE), y - BACK, 6)
            };
            p.dab(x, y - HIGH, dab);
        }
    }
    if gap {
        cut_gap(&mut p, made_of);
    }
    if arms.part == Part::Window {
        if across {
            made_of.window(&mut p);
        } else {
            shine_aside(&mut p);
        }
    }
    p.finish(-HIGH, 2..14, false)
}

/// The doorway of a wall that runs to the back: pups cross it from the side.
/// The wall is open there, and one sees the post at its other side.
fn cut_gap(p: &mut Piece, made_of: &impl Material) {
    const FROM: i32 = 2;
    const TO: i32 = 14;
    for (x, y) in SIDES.flat_map(|x| (FROM - HIGH..TO - HIGH).map(move |y| (x, y))) {
        // The deeper one looks into it, the darker it is.
        let z = FROM - 1 - y;
        let part = match x - SIDES.start {
            0 => 0,
            7 => 1,
            n => -n,
        };
        let (Dull(color) | Bright(color)) = made_of.frame(part, z);
        p.set(x, y, mix(color, PLUM[0], (HIGH - 3 - z) * 24));
    }
    // The front post ends in a light edge.
    for x in SIDES {
        p.dab(x, TO - HIGH, made_of.frame(0, 24));
    }
}

/// Windows in a wall that runs to the back stand out a little on both sides,
/// so that one sees their light.
fn shine_aside(p: &mut Piece) {
    for y in -11..-1 {
        for x in [2, 13] {
            match y {
                -2 => p.set(x, y, PLUM[4]),
                -7 | -11 => p.set(x, y, PLUM[2]),
                _ => p.glow(x, y, if x == 2 { 0xFFF0B8 } else { 0xFFC46E }),
            }
        }
    }
}

/// Logs with round fronts.
pub(super) struct Timber;

const LOGS: Tones = [0x743A50, 0xA05A5C, 0xBF7A64, 0xD69A78, 0xEDC198];
const BEAM: Tones = [0x9A5458, 0xC98A62, 0xE4AA78, 0xF4C894, 0xFFE6BE];

impl Material for Timber {
    fn front(&self, x: i32, z: i32) -> Dab {
        let (log, part) = (z / 5, z % 5);
        if z >= 25 {
            return Dull(LOGS[1]);
        }
        // Knots, and here and there the end of a log.
        const MARKS: [&str; 5] =
            ["......kk........", "..............|.", "..k.............", "..........kk....", "................"];
        let level = [0, 2, 3, 3, 4][part as usize];
        let mark = MARKS[log as usize].as_bytes()[x as usize];
        Dull(match mark {
            b'|' if part > 0 => LOGS[0],
            b'k' if part == 2 => LOGS[1],
            _ if part == 1 + log % 2 && hash(x / 4, log, 201) % 3 == 0 => LOGS[level - 1],
            _ => LOGS[level],
        })
    }

    fn end(&self, x: i32, z: i32) -> Dab {
        if z >= 25 {
            return Dull(LOGS[1]);
        }
        const RINGS: [&str; 5] = [".1222210", "12344321", "13422431", "12344321", "01222210"];
        let level = RINGS[(4 - z % 5) as usize].as_bytes()[x as usize];
        Dull(LOGS[if level == b'.' { 0 } else { (level - b'0') as usize }])
    }

    fn cap(&self, along: i32, over: i32, wide: i32) -> Dab {
        Dull(match over {
            0 => BEAM[4],
            n if n == wide - 1 => BEAM[1],
            _ if hash(along / 5, over, 203) % 5 == 0 => BEAM[2],
            _ => BEAM[3],
        })
    }

    fn window(&self, p: &mut Piece) {
        const ROWS: [&str; 14] = [
            "aaaaaaaaaaaa",
            "abbbbbbbbbba",
            "abeeedbeddba",
            "abeedcbddcba",
            "abeddcbdccba",
            "abddccbcccba",
            "abbbbbbbbbba",
            "abeddcbdccba",
            "abddccbcccba",
            "abdcccbcccba",
            "abbbbbbbbbba",
            "ffffffffffff",
            "hhhhhhhhhhhh",
            ".gggggggggg.",
        ];
        stamp(p, 2, FRONT - 21, &ROWS, |l| match l {
            'a' => Dull(LOGS[0]),
            'b' => Dull(BEAM[4]),
            'c' => Bright(0xFFC46E),
            'd' => Bright(0xFFDC8E),
            'e' => Bright(0xFFF4C8),
            'f' => Dull(BEAM[4]),
            'h' => Dull(BEAM[1]),
            _ => Dull(LOGS[0]),
        });
    }

    fn frame(&self, x: i32, z: i32) -> Dab {
        Dull(match (x, z) {
            (_, 25) => LOGS[1],
            (_, 24) | (0, _) => BEAM[4],
            (..0, 23) => BEAM[2],
            (..0, _) => BEAM[1],
            _ => BEAM[2],
        })
    }
}

/// Light plaster between dark beams.
pub(super) struct Plaster;

const LIME: Tones = [0xC79AAE, 0xE3BFBE, 0xF6DECE, 0xFDEFDD, 0xFFFAEE];

impl Material for Plaster {
    fn front(&self, x: i32, z: i32) -> Dab {
        // Posts, a sill and a head, and a rail with rosy plaster below it. The
        // corners below the head are braced.
        let corner = (x - 1).min(14 - x) + (21 - z);
        Dull(match (x, z) {
            (_, 25) => PLUM[1],
            (_, 22..) => PLUM[if z == 24 { 3 } else { 2 }],
            (_, 0..3) => PLUM[if z == 2 { 3 } else { 1 }],
            (15, _) => PLUM[1],
            (0, _) => PLUM[3],
            (_, 10..12) => PLUM[if z == 11 { 3 } else { 1 }],
            (1, 3..10) | (_, 9) => 0xE4A29C,
            (_, 3..9) => [0xF1BCAC, 0xF8CDB8, 0xF8CDB8][hash(x / 3, z / 2, 211) as usize % 3],
            _ if z > 13 && corner < 3 => PLUM[if x < 8 { 3 } else { 2 }],
            _ if z > 13 && corner == 3 => LIME[1],
            (1, _) => LIME[2],
            _ => LIME[if hash(x / 3, z / 3, 212) % 5 == 0 { 2 } else { 3 }],
        })
    }

    fn end(&self, x: i32, z: i32) -> Dab {
        Dull(match (x, z) {
            (_, 25) => PLUM[1],
            (_, 22..) => PLUM[if z == 24 { 3 } else { 2 }],
            (_, 0..3) => PLUM[if z == 2 { 3 } else { 1 }],
            (0, _) => PLUM[3],
            (1 | 6, _) => PLUM[2],
            (7, _) => PLUM[1],
            (_, 10..12) => PLUM[if z == 11 { 3 } else { 1 }],
            (_, 3..10) => 0xF1BCAC,
            (_, 21) => LIME[1],
            _ => LIME[3],
        })
    }

    fn cap(&self, along: i32, over: i32, wide: i32) -> Dab {
        Dull(match over {
            0 => PLUM[4],
            n if n == wide - 1 => PLUM[1],
            _ if hash(along / 5, over, 213) % 4 == 0 => PLUM[2],
            _ => PLUM[3],
        })
    }

    fn window(&self, p: &mut Piece) {
        const ROWS: [&str; 16] = [
            "...aaaaaa...",
            "..abbbbbba..",
            ".abeedbddba.",
            "abeeedbddcba",
            "abeeddbdccba",
            "abeddcbdccba",
            "abbbbbbbbbba",
            "abeddcbdccba",
            "abddccbcccba",
            "abdcccbcccba",
            "abbbbbbbbbba",
            ".i.h..i.h.i.",
            "hfifhfhfifhf",
            "pppppppppppp",
            "pqqqqqqqqqqa",
            "aaaaaaaaaaaa",
        ];
        stamp(p, 2, FRONT - 21, &ROWS, |l| match l {
            'a' => Dull(PLUM[1]),
            'b' => Dull(LIME[4]),
            'c' => Bright(0xFFC46E),
            'd' => Bright(0xFFDC8E),
            'e' => Bright(0xFFF4C8),
            'f' => Dull(0x58AE94),
            'h' => Dull(0xE8587A),
            'i' => Dull(0xFFE4F0),
            'p' => Dull(PLUM[4]),
            _ => Dull(PLUM[2]),
        });
    }

    fn frame(&self, x: i32, z: i32) -> Dab {
        Dull(match (x, z) {
            (_, 25) => PLUM[1],
            (_, 24) | (0, _) => PLUM[4],
            (..0, 23) => PLUM[3],
            (..0, _) => PLUM[2],
            _ => PLUM[2],
        })
    }
}

/// Six-sided crystals side by side.
pub(super) struct Crystal;

const GEM: Tones = [0x4E4AA8, 0x6E7CD2, 0x8FB2EC, 0xB9DFF9, 0xF2FEFF];
const ROSE: Tones = [0x6A4CB4, 0x9674DC, 0xC09CF0, 0xE6C8FC, 0xFFF4FF];

impl Material for Crystal {
    fn front(&self, x: i32, z: i32) -> Dab {
        if z >= 25 {
            return Dull(GEM[1]);
        }
        // A tall and a small crystal in front of ice, each with a bright edge
        // between its two faces.
        for (left, wide, high, tones) in [(0, 9, 22, &GEM), (9, 7, 14, &ROSE)] {
            let (at, ridge) = (x - left, wide / 3);
            let tip = if at <= ridge { (ridge - at) * 2 } else { at - ridge };
            if !(0..wide).contains(&at) || z >= high - tip {
                continue;
            }
            let shoulder = high - tip - z;
            return match at {
                _ if at == wide - 1 => Dull(tones[0]),
                _ if at == ridge => Bright(tones[4]),
                _ if at < ridge => Dull(tones[3]),
                _ if shoulder < 3 => Bright(tones[3]),
                _ => Dull(mix(tones[1], tones[2], z * 256 / high)),
            };
        }
        // Rays run through the ice.
        match (x * 2 + z) % 16 {
            0 | 1 => Bright(GEM[3]),
            _ => Dull(mix(GEM[0], GEM[2], 60 + z * 7)),
        }
    }

    fn end(&self, x: i32, z: i32) -> Dab {
        self.front(x, z)
    }

    fn cap(&self, along: i32, over: i32, wide: i32) -> Dab {
        match over {
            0 => Bright(GEM[4]),
            n if n == wide - 1 => Dull(GEM[2]),
            _ if (along + over) % 8 == 0 => Bright(GEM[4]),
            _ => Bright(GEM[3]),
        }
    }

    fn window(&self, p: &mut Piece) {
        const ROWS: [&str; 13] = [
            ".....aa.....",
            "....abba....",
            "...abeeba...",
            "..abeedcba..",
            ".abeedbdcba.",
            "abeedbbbdcba",
            "abeedbdbdcba",
            "abeddbbbccba",
            ".abddcbccba.",
            "..abdcccba..",
            "...abccba...",
            "....abba....",
            ".....aa.....",
        ];
        stamp(p, 2, FRONT - 20, &ROWS, |l| match l {
            'a' => Dull(GEM[0]),
            'b' => Bright(GEM[4]),
            'c' => Bright(0xE9B8F2),
            'd' => Bright(0xFFD6EE),
            _ => Bright(0xFFF4F2),
        });
    }

    fn frame(&self, x: i32, z: i32) -> Dab {
        match (x, z) {
            (_, 25) => Dull(GEM[1]),
            (_, 24) => Bright(GEM[4]),
            (..0, _) => Dull(GEM[2]),
            (0, _) => Bright(GEM[4]),
            _ => Dull(GEM[2]),
        }
    }
}

fn stamp(p: &mut Piece, x: i32, y: i32, rows: &[&str], color: impl Fn(char) -> Dab) {
    for (dy, row) in rows.iter().enumerate() {
        for (dx, letter) in row.chars().enumerate().filter(|l| l.1 != '.') {
            p.dab(x + dx as i32, y + dy as i32, color(letter));
        }
    }
}
