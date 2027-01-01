//! The home of the tea lady: a tree house that is open to the lake.

mod leaf;
mod steam;
mod table;
mod things;
mod view;
mod wood;

use crate::art_props::{Tones, clouds, pick};
use crate::canvas::Canvas;
use pup_shared::room::tea::ROOM;
use pup_shared::map::{Prop, hash};
use std::f32::consts::TAU;
use wood::{BAMBOO, BARK, BOARD, bark, cane, dither, limb, part, places, rough, shade_at, shadow};

pub const WIDE: i32 = 384;
pub const HIGH: i32 = 240;
const HORIZON: i32 = 60;
const MOON: (i32, i32) = (316, 33);
/// Where the boards begin.
const DECK: i32 = 110;
/// The middle of the top of the table.
pub(crate) const TABLE: (i32, i32) = (214, 146);

const LEAF: Tones = [0x22345A, 0x2F5668, 0x48807A, 0x7AB08C, 0xC6E0A0];

/// The upper edge of her branch.
fn perch(x: i32) -> i32 {
    let at = |a: (f32, f32), b: (f32, f32)| a.1 + (b.1 - a.1) * (x as f32 - a.0) / (b.0 - a.0);
    const LINE: [(f32, f32); 6] = [(168.0, 69.5), (214.0, 67.7), (250.0, 66.9), (284.0, 61.8), (322.0, 55.2), (392.0, 45.4)];
    let n = LINE.iter().skip(1).position(|p| x as f32 <= p.0).unwrap_or(4);
    at(LINE[n], LINE[n + 1]) as i32
}

pub fn back() -> Canvas {
    let mut c = Canvas::new(WIDE, HIGH);
    view::paint(&mut c, DECK);
    deck(&mut c);
    screen(&mut c);
    railing(&mut c);
    moonlight(&mut c);
    table::glow(&mut c);
    shadow(&mut c, (TABLE.0 as f32 + 3.0, TABLE.1 as f32 + 14.0), (86.0, 27.0), 0.6);
    for (n, seat) in ROOM.seats.iter().enumerate() {
        let (x, y) = pup_shared::room::px(*seat);
        things::cushion(&mut c, n, (x, y));
    }
    corner(&mut c);
    grove(&mut c);
    roof(&mut c);
    tree(&mut c);
    leaves(&mut c);
    fade(&mut c);
    depth(&mut c);
    things::mat(&mut c, (192, 219), (38, 14));
    c
}

/// Where the trunk comes through the floor. The boards are laid around it.
const ROOT: (f32, f32) = (106.0, 128.0);
/// How far from it the rings of boards end.
const RINGS: [f32; 7] = [58.0, 112.0, 170.0, 232.0, 296.0, 364.0, 440.0];

/// Which board is at a point: its number, how far across (0.0 to 1.0) and how
/// far along in pixels, both ways, and how wide it is there.
fn board_at(x: i32, y: i32) -> (u32, f32, f32, f32, f32) {
    let (dx, dy) = (x as f32 - ROOT.0, (y as f32 - ROOT.1) * 1.75);
    let (far, turn) = (dx.hypot(dy), dy.atan2(dx) / TAU + 0.5);
    let mut ring = 0;
    loop {
        let middle = RINGS[ring] - 29.0;
        let n = (TAU * middle / 15.0).round();
        let at = turn * n + hash(ring as i32, 1, 906) as f32 / 5e9;
        let id = at.floor();
        // They are not all of one length.
        let longer = (hash(id as i32, ring as i32, 907) % 17) as f32 - 8.0;
        if far < RINGS[ring] + longer || ring == RINGS.len() - 1 {
            let begin = if ring == 0 { 0.0 } else { RINGS[ring - 1] + (hash((turn * (TAU * (RINGS[ring - 1] - 29.0) / 15.0).round() + hash(ring as i32 - 1, 1, 906) as f32 / 5e9).floor() as i32, ring as i32 - 1, 907) % 17) as f32 - 8.0 };
            let number = hash(id as i32, ring as i32, 908);
            return (number, at - id, far - begin, RINGS[ring] + longer - far, TAU * far / n);
        }
        ring += 1;
    }
}

/// How far down the platform reaches.
fn front_edge(x: i32) -> i32 {
    let off = ((x - WIDE / 2) as f32 / 190.0).abs();
    let (number, ..) = board_at(x, 226);
    229 - (off.powi(4) * 26.0) as i32 - (number >> 9 & 3) as i32
}

/// Old boards, and bamboo where one of them broke.
fn deck(c: &mut Canvas) {
    for x in 4..WIDE - 4 {
        let end = front_edge(x);
        for y in DECK..end + 8 {
            let (number, across, from, to, wide) = board_at(x, y.min(end));
            let (dx, dy) = ((x - 210) as f32 / 205.0, (y - 164) as f32 / 90.0);
            let mut level = 4.0 - (dx * dx + dy * dy).sqrt() * 1.95;
            let side = across * wide;
            let bamboo = number % 9 == 0;
            let tones = if bamboo {
                let k = (across * 2.0).fract();
                let knot = (from + (number % 23) as f32).rem_euclid(25.0);
                level += if k < 0.16 { 0.1 } else if k < 0.5 { 0.45 } else if k < 0.8 { -0.2 } else { -1.1 };
                level += if knot < 1.2 { -0.9 } else if knot < 2.4 { 0.5 } else { 0.0 } - 0.4;
                &BAMBOO
            } else {
                let grain = rough(from / 13.0 + number as f32 % 97.0, side / 1.7, 904);
                level += (number % 7) as f32 / 8.0 - 0.45 + if grain > 0.26 { -0.5 } else if grain < -0.3 { 0.3 } else { 0.0 };
                &BOARD
            };
            if side < 1.0 || to < 1.0 {
                level -= 1.35;
            } else if side < 2.0 || from < 1.2 {
                level += 0.3;
            }
            if !bamboo && side > 3.5 && wide - side > 3.0 && (from - 4.0).abs() < 0.8 && (side - wide / 2.0).abs() > wide * 0.2 {
                level -= 1.0;
            }
            if y >= end {
                level = match y - end {
                    0 => level + 0.7,
                    1..=4 => 2.0 - (y - end) as f32 * 0.2 - (side < 1.0) as i32 as f32 * 1.2,
                    _ => 0.3,
                };
            }
            c.set(x, y, pick(tones, level + dither(x, y) * 0.45));
        }
    }
}

/// A wall of reeds keeps the wind from the jars.
fn screen(c: &mut Canvas) {
    for (x, y) in places(0, 0, 92, DECK + 1) {
        let k = x % 4;
        let bind = y % 27;
        let level = 1.9 - (92 - x) as f32 / 92.0 * 0.9 + [0.2, 0.5, 0.0, -1.0][k as usize] + if bind < 2 { -0.8 } else { 0.0 };
        c.set(x, y, pick(&BAMBOO, level + rough(x as f32 / 4.0, y as f32 / 20.0, 905) * 1.1 + dither(x, y) * 0.5));
    }
}

fn railing(c: &mut Canvas) {
    for x in [150, 198, 246, 294, 342] {
        cane(c, (x as f32, 93.0), (x as f32, 113.0), 2.2, &BAMBOO, x as u32);
    }
    cane(c, (92.0, 105.0), (384.0, 105.0), 1.5, &BAMBOO, 77);
    cane(c, (92.0, 95.0), (384.0, 94.0), 2.4, &BAMBOO, 78);
    shade_line(c, (92, 384), DECK + 3, 7);
}

/// What stands at the back throws a shadow on the boards.
fn shade_line(c: &mut Canvas, (left, right): (i32, i32), y: i32, long: i32) {
    for (x, py) in places(left, y, right - left, long) {
        shade_at(c, x, py, 0.55 * (1.0 - (py - y) as f32 / long as f32));
    }
}

fn tree(c: &mut Canvas) {
    shadow(c, (108.0, 140.0), (62.0, 15.0), 0.75);
    limb(c, &[(92.0, 74.0, 6.0), (70.0, 78.0, 4.5), (44.0, 76.0, 3.8), (16.0, 80.0, 2.6), (-6.0, 78.0, 2.0)], &BARK, 914, -0.5);
    part(c, |c| {
        let roots: [&[wood::Knot]; 5] = [
            &[(96.0, 110.0, 10.0), (84.0, 128.0, 8.0), (74.0, 135.0, 5.0), (62.0, 138.0, 2.0)],
            &[(118.0, 110.0, 10.0), (132.0, 127.0, 8.0), (143.0, 134.0, 4.0), (151.0, 136.0, 1.8)],
            &[(100.0, 108.0, 13.0), (96.0, 132.0, 9.0), (86.0, 145.0, 4.6), (74.0, 150.0, 1.6)],
            &[(112.0, 108.0, 13.0), (116.0, 132.0, 9.0), (124.0, 144.0, 4.6), (138.0, 148.0, 1.8)],
            &[(106.0, 104.0, 11.0), (105.0, 130.0, 10.5), (106.0, 145.0, 7.0), (112.0, 153.0, 3.4), (120.0, 156.0, 1.4)],
        ];
        bark(c, &[(104.0, 133.0, 19.0), (104.0, 112.0, 19.0), (101.0, 90.0, 18.5), (93.0, 62.0, 17.0), (81.0, 30.0, 15.5), (72.0, -14.0, 14.0)], &BARK, 912, 0.0);
        for (n, root) in roots.iter().enumerate() {
            bark(c, root, &BARK, 915 + n as u32, -0.15);
        }
        // The branch has its own strand of the trunk.
        bark(c, &[(110.0, 138.0, 12.0), (112.0, 116.0, 13.5), (116.0, 98.0, 13.5), (130.0, 85.0, 12.0), (152.0, 80.5, 10.5), (182.0, 79.0, 9.4), (214.0, 76.5, 8.8), (250.0, 74.5, 7.6), (284.0, 68.0, 6.2), (322.0, 60.0, 4.8), (392.0, 48.0, 2.6)], &BARK, 913, 0.1);
        // A twig that keeps the kettle from rolling off.
        bark(c, &[(160.0, 80.0, 6.0), (168.0, 68.0, 4.2), (169.0, 54.0, 3.0), (175.0, 42.0, 1.8)], &BARK, 919, 0.0);
    });
    things::den(c, (87, 47));
    for (x, y, long, lean) in [(112, 84, 10, -4), (107, 100, 11, -4), (143, 79, 7, -4), (91, 92, 9, -3)] {
        things::claws(c, (x, y), long, lean);
    }
    things::heights(c, (100, 117));
    things::portrait(c, (91, 64));
    things::jars(c, 12, 73);
    leaf::drying_line(c, (0, 24), (78, 22));
    things::coals(c, (139, 70));
    things::kettle(c, (139, 68));
    things::blanket(c, (212, 247), perch);
    things::own_cup(c, (187, perch(187) + 1));
    things::snack(c, (262, perch(266) - 3));
    things::hanging_cups(c, |x| perch(x) + 9);
}

/// What stands in the corner below the jars.
fn corner(c: &mut Canvas) {
    things::tray(c, (50, 104), 14.0);
    things::chest(c, (19, 129), (26, 19));
    things::known(c, Prop::Candles, 1, (32, 114));
    shadow(c, (343.0, 136.0), (17.0, 6.0), 0.7);
    things::known(c, Prop::Pot, 1, (342, 136));
    things::pile(c, (38, 203));
}

/// Bamboo grows up beside the platform. It is not safe from her.
fn grove(c: &mut Canvas) {
    for (x, y, top, r, lean) in [(376.0, 240.0, 26.0, 2.6, 3.0), (369.0, 240.0, 16.0, 3.4, -4.0), (357.0, 240.0, 88.0, 3.2, 3.0)] {
        cane(c, (x, y), (x + lean, top), r, &leaf::GREEN, x as u32);
    }
    // Bitten off, and not long ago.
    part(c, |c| things::rows(c, (357, 83), &[('4', BAMBOO[4]), ('3', BAMBOO[3])], &["..4....", "4.44..4", "4344434", "3434343"]));
    for (x, y, turns) in [
        (366.0, 64.0, &[2.9, 2.3, 1.8, 0.4][..]), (368.0, 118.0, &[2.8, 2.2, 1.6][..]), (359.0, 142.0, &[2.9, 2.4, 0.5][..]),
        (370.0, 172.0, &[2.7, 2.1, 1.4][..]), (377.0, 94.0, &[2.6, 1.9][..]),
    ] {
        leaf::sprig(c, (x, y), turns, 18.0, &leaf::GREEN);
    }
}

/// The moon comes in over the railing.
fn moonlight(c: &mut Canvas) {
    for (x, y) in places(262, DECK, 112, 46) {
        let down = (y - DECK) as f32;
        let at = x as f32 + down * 0.9;
        // The posts cut it into pieces.
        let post = (at - 294.0).rem_euclid(48.0) < 6.0;
        let rail = (11.0..14.0).contains(&down);
        let t = (1.0 - ((at - 330.0) / 50.0).powi(2)).max(0.0) * (1.0 - down / 46.0) * 1.3 + dither(x, y) * 0.3;
        if t > 0.35 && !post && !rail {
            c.blend(x, y, 0xD8C0F0, if t > 0.8 { 96 } else { 56 });
        }
    }
}

fn roof(c: &mut Canvas) {
    things::blind(c, (234, 8), (48, 9), 2);
    things::blind(c, (342, 8), (44, 34), -4);
    cane(c, (0.0, 7.0), (384.0, 5.0), 3.4, &BAMBOO, 79);
    for x in [40, 112, 228, 300, 338] {
        part(c, |c| c.rect(x, 2, 4, 9, 0xB98A4A));
        part(c, |c| c.rect(x + 1, 2, 1, 9, 0xE6C07A));
    }
}

/// The crown hangs into the room.
fn leaves(c: &mut Canvas) {
    part(c, |c| {
        clouds(c, &[(6.0, 12.0, 13.0), (4.0, 2.0, 15.0), (24.0, 1.0, 14.0), (42.0, -2.0, 13.0), (106.0, -3.0, 14.0), (124.0, -5.0, 15.0), (116.0, 4.0, 8.0), (143.0, -4.0, 9.0)], &LEAF, 921);
        clouds(c, &[(336.0, -5.0, 14.0), (380.0, 14.0, 12.0), (354.0, -1.0, 14.0), (374.0, 2.0, 15.0), (346.0, 5.0, 7.0)], &LEAF, 922);
    });
}

/// The room ends in the evening, not at a line, and below it there is only
/// more of the tree.
fn fade(c: &mut Canvas) {
    for (x, y) in places(0, 0, WIDE, HIGH) {
        let side = (x.min(WIDE - 1 - x) as f32 - 5.0) / 26.0 + rough(x as f32 / 12.0, y as f32 / 17.0, 941) * 0.8;
        let dark = 1.0 - side + dither(x, y) * 0.3;
        if c.get(x, y) == 0 || dark < 0.15 {
            continue;
        }
        if dark > 0.86 {
            c.px[(y * WIDE + x) as usize] = 0;
        } else {
            c.blend(x, y, 0x3B2C5A, ((dark * 4.0).round() * 58.0) as i32);
        }
    }
}

/// The crown below the platform, and the ladder that leads through it.
fn depth(c: &mut Canvas) {
    for side in [0, 1] {
        let at = |x: f32| if side == 0 { x } else { WIDE as f32 - 1.0 - x };
        part(c, |c| {
            let balls = [(8.0, 236.0, 15.0), (34.0, 244.0, 17.0), (62.0, 246.0, 13.0), (88.0, 250.0, 16.0), (118.0, 249.0, 13.0), (144.0, 252.0, 14.0)];
            clouds(c, &balls.map(|(x, y, r)| (at(x), y, r)), &leaf::NEAR, 923 + side);
        });
    }
    for y in 226..HIGH {
        for x in [178, 205] {
            c.rect(x, y, 2, 1, if y % 3 == 0 { 0x7A5A58 } else { 0xB08A6C });
        }
    }
    part(c, |c| c.rect(176, 235, 33, 3, BOARD[1]));
    c.rect(177, 235, 31, 1, BOARD[2]);
}

/// Things that pups can stand behind: picture, x of its left edge, y of its foot.
pub fn front() -> Vec<(Canvas, i32, i32)> {
    let mut all = table::front();
    all.extend(edge());
    all
}

/// What is nearest to us: the rope beside the ladder, and leaves from below.
fn edge() -> Vec<(Canvas, i32, i32)> {
    let high = 38;
    let posts = |left: bool| {
        let mut c = Canvas::new(100, high);
        let (near, far) = if left { (90, 24) } else { (9, 75) };
        for (x, top) in [(near, 9.0), (far, 11.0)] {
            cane(&mut c, (x as f32, top), (x as f32, 35.0), 2.3, &BAMBOO, x as u32);
        }
        for dy in 0..2 {
            wood::string(&mut c, (near, 15 + dy), (far, 17 + dy), 4.5, [0xD8B080, 0x8A5C50][dy as usize]);
        }
        c
    };
    let mut right = Canvas::new(110, high);
    for (x, y, turn, long) in [(108.0, 40.0, -2.9, 46.0), (112.0, 30.0, -2.6, 42.0), (90.0, 42.0, -2.75, 38.0), (104.0, 40.0, -2.0, 34.0), (66.0, 42.0, -2.5, 24.0)] {
        part(&mut right, |c| leaf::leaf(c, (x, y), turn, long, &leaf::NEAR));
    }
    let mut left = Canvas::new(90, high);
    for (x, y, turn, long) in [(-6.0, 40.0, -0.35, 46.0), (-4.0, 30.0, -0.6, 38.0), (16.0, 42.0, -0.5, 36.0), (-2.0, 42.0, -1.1, 34.0)] {
        part(&mut left, |c| leaf::leaf(c, (x, y), turn, long, &leaf::NEAR));
    }
    vec![(posts(true), 80, 238), (posts(false), 204, 238), (right, 274, 240), (left, 0, 240)]
}

/// What moves, at this moment: picture, x of its left edge, y of its foot, as in
/// `front`. What is high up has its foot there and so is behind the pups.
pub fn living(ms: u32) -> Vec<(Canvas, i32, i32)> {
    steam::living(ms)
}

/// Lamps and windows: x, y, radius, colour.
pub fn lights() -> Vec<(i32, i32, i32, u32)> {
    vec![
        (139, 78, 110, 0xE08C48), (218, 142, 150, 0xFFB468), (49, 64, 44, 0xFFD080), (32, 106, 64, 0xFFB060), (206, 62, 76, 0x8A6048),
        (316, 50, 150, 0xA8A0E8), (180, 44, 170, 0x9088D8),
    ]
}
