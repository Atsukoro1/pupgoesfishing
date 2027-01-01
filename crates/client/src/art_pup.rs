//! Pup sprites, put together from a look: tail, body, clothes, head, hair,
//! ears, glasses and hat. Every part has its own drawing and colours.
//!
//! "Left" always means left on the screen while the pup faces the viewer.

use crate::canvas::{Canvas, shade};
use pup_shared::look::{Look, MARK_COLORS, MARK_SIDE, PARTS, Slot, Style, part, tint};
use pup_shared::proto::Dir;

pub const W: i32 = 36;
pub const H: i32 = 46;
/// Where the feet touch the ground on the canvas.
pub const FEET: (i32, i32) = (18, 42);

const BLACK: u32 = 0x2A2232;
const WHITE: u32 = 0xFFFDF4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Frame {
    Stand,
    Blink,
    /// Four steps, 0 to 3.
    Walk(u8),
    Sit,
    SitBlink,
    /// With the mouth open.
    Talk,
    SitTalk,
    /// Doing something with another pup.
    Act(Act),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Act {
    pub arm: Arm,
    /// How far the head is put forward.
    pub lean: i8,
    pub eyes_shut: bool,
    pub blush: bool,
    pub sits: bool,
}

/// What the paws do. Except for the last two they reach out to the side the
/// pup looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Arm {
    #[default]
    Rest,
    /// Drawn back for a high five, and up against the other paw.
    Ready,
    High,
    /// To the nose of the other pup.
    Nose,
    /// Around the other pup.
    Around,
    /// Over the head of the other pup, up and down.
    Over(bool),
    /// Behind the ear of somebody much bigger, a stroke up and one down.
    Scratch(bool),
    /// Paws in the air: both, or the left or right one.
    Cheer,
    Wave(bool),
}

impl Frame {
    fn sits(self) -> bool {
        matches!(self, Frame::Sit | Frame::SitBlink | Frame::SitTalk | Frame::Act(Act { sits: true, .. }))
    }
}

/// How far a reaching paw is in front of the feet.
pub const REACH: i32 = 13;

/// How far the tip of the nose is in front of the feet.
pub fn nose(look: &Look) -> i32 {
    let (x, _, rows) = muzzle_art(&Pup { look, side: Side::Profile, mirrored: false });
    x + rows.iter().map(|r| r.len() as i32).max().unwrap_or(0) - 7
}

/// The three drawings; facing left is the mirror image of facing right.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Front,
    Back,
    Profile,
}

struct Pup<'a> {
    look: &'a Look,
    side: Side,
    mirrored: bool,
}

impl Pup<'_> {
    fn color(&self, area: usize) -> u32 {
        self.look.colors[area]
    }

    fn style(&self, part: usize) -> &'static str {
        PARTS[part].styles.get(self.look.parts[part] as usize).copied().unwrap_or("")
    }

    /// Fur of the head at a position on the 14 by 11 head.
    fn head_fur(&self, x: i32, y: i32) -> u32 {
        let base = if self.face_marked(x, y) { self.color(tint::FACE) } else { self.color(tint::FUR) };
        // Light falls from the upper left and leaves the lower right in shade.
        match self.side {
            _ if (y == 1 && (4..=8).contains(&x)) || (y == 2 && (3..=5).contains(&x)) => shade(base, 114),
            Side::Back if y >= 9 => shade(base, 82),
            Side::Profile if x >= 11 && y > 3 => shade(base, 92),
            Side::Profile if y >= 9 => shade(base, 86),
            Side::Profile => base,
            _ if x == 13 || (x == 12 && y >= 7) || y == 10 || (y == 9 && x >= 10) => shade(base, 86),
            _ => base,
        }
    }

    fn face_marked(&self, x: i32, y: i32) -> bool {
        let near = |cx: i32, cy: i32| (x - cx).pow(2) + (y - cy).pow(2) <= 7;
        // Distance from the two middle columns.
        let off = (6 - x).max(x - 7).max(0);
        let front = self.side == Side::Front;
        let back = self.side == Side::Back;
        match self.style(part::FACE) {
            "Blaze" if front => off == 0 || (off == 1 && y > 5),
            "Blaze" if !back => x >= 10 && y < 5,
            "Mask" if front => y >= 4 && !(off == 0 && y < 7),
            "Mask" if !back => y >= 4 && x > 6,
            "Brows" if front => y == 2 && (x == 3 || x == 2 || x == 10 || x == 11),
            "Brows" if !back => y == 2 && (x == 8 || x == 9),
            "Eye patch" if front => near(2, 5),
            "Eye patch" if !back => !self.mirrored && near(8, 5),
            "Two patches" if front => near(2, 5) || near(11, 5),
            "Two patches" if !back => near(8, 5),
            "Half face" if front => x < 7,
            "Half face" if back => x >= 7,
            "Half face" => !self.mirrored,
            "Spots" => spotted(x, y),
            "Cap" if front => y <= 3 || (y == 4 && !(2..=4).contains(&x) && !(9..=11).contains(&x)),
            "Cap" if back => y <= 6,
            "Cap" => y <= 3 || (x < 5 && y <= 6),
            "Stripes" if front => {
                (y < 3 && (x == 4 || x == 9)) || (y < 4 && off == 0) || (y % 3 == 1 && off > 4)
            }
            "Stripes" => (y < 7 && x % 4 == 2) || (y > 4 && y % 3 == 1 && x < 4),
            "Star" if front => off + (y - 2).abs() <= 1,
            "Star" if !back => (x - 10).abs() + (y - 2).abs() <= 1,
            _ => false,
        }
    }

    /// Fur of the body at a position on the 12 by 8 body.
    fn body_fur(&self, letter: char, x: i32, y: i32) -> u32 {
        let chest = match self.style(part::CHEST) {
            "Belly" => true,
            "Bib" => y < 3,
            _ => false,
        };
        if letter == 'T' && chest {
            return self.color(tint::CHEST);
        }
        let back = self.side != Side::Front;
        let marked = match self.style(part::BODY) {
            "Saddle" if back => (0..5).contains(&y) && letter != 'A',
            "Saddle" => y < 2 && letter != 'T',
            "Spots" => (x * 3 + y * 5) % 11 < 2,
            "Stripes" => y % 3 == 1 && letter != 'T',
            "Belt" => y == 3 || y == 4,
            "Patches" => ((x + 2) / 4 + y / 4) % 2 == 0,
            "Dipped" => y >= 4,
            "Speckles" => (x * 7 + y * 3) % 5 == 0,
            _ => false,
        };
        let base = if marked { self.color(tint::BODY) } else { self.color(tint::FUR) };
        // The arm in front of the body is a little darker.
        if letter == 'A' && self.side == Side::Profile { shade(base, 84) } else { base }
    }

    fn paw(&self, part: Paw) -> u32 {
        let socks = match self.style(part::PAWS) {
            "Socks" => part != Paw::Limb,
            "Toes" => part == Paw::Toes,
            "Long socks" => true,
            _ => false,
        };
        self.color(if socks { tint::PAWS } else { tint::FUR })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Paw {
    Toes,
    Foot,
    Limb,
}

fn spotted(x: i32, y: i32) -> bool {
    const SPOTS: [(i32, i32); 7] = [(3, 1), (9, 2), (6, 3), (12, 8), (0, 8), (5, 6), (11, 0)];
    SPOTS.iter().any(|&(sx, sy)| (x == sx || x == sx + 1) && (y == sy || (y == sy + 1 && x == sx)))
}

pub fn draw(look: &Look, dir: Dir, frame: Frame, wag: bool) -> Canvas {
    let (side, mirrored) = match dir {
        Dir::Down => (Side::Front, false),
        Dir::Up => (Side::Back, false),
        Dir::Right => (Side::Profile, false),
        Dir::Left => (Side::Profile, true),
    };
    let art = assemble(&Pup { look, side, mirrored }, frame, wag);
    if !mirrored {
        return art;
    }
    let mut flipped = Canvas::new(W, H);
    // The feet are not in the exact middle, so shift by the difference.
    flipped.draw(&art, 2 * FEET.0 - W, 0, true);
    flipped
}

/// The colours of a sleeve and of a paw, for what a pup holds.
pub fn arm(look: &Look) -> [u32; 2] {
    let p = Pup { look, side: Side::Profile, mirrored: false };
    let fur = if p.style(part::PAWS) == "Long socks" { p.paw(Paw::Limb) } else { p.color(tint::FUR) };
    [cloth(&p, 'A', 4, 1).unwrap_or(fur), p.paw(Paw::Foot)]
}

fn assemble(p: &Pup, frame: Frame, wag: bool) -> Canvas {
    let mut c = Canvas::new(W, H);
    let act = if let Frame::Act(act) = frame { act } else { Act::default() };
    let bob = matches!(frame, Frame::Walk(1 | 3)) as i32;
    let small = p.style(part::BUILD) == "Small";
    let body_y = FEET.1 - 10 - bob + if frame.sits() { 2 } else { 0 } + if small { 2 } else { 0 };
    let (head_x, head_y) = (FEET.0 - 7 + act.lean as i32, body_y - 10);
    let clothes = p.look.item(Slot::Body).style;

    if p.side != Side::Back {
        draw_tail(&mut c, p, body_y - if small { 2 } else { 0 }, wag);
        if clothes == Style::Cape {
            draw_cape(&mut c, p, body_y);
        }
    }
    draw_feet(&mut c, p, frame);
    draw_body(&mut c, p, body_y, small, act.arm);
    if p.side == Side::Back {
        if clothes == Style::Cape {
            draw_cape(&mut c, p, body_y);
        }
        draw_tail(&mut c, p, body_y - if small { 2 } else { 0 }, wag);
    }

    draw_ears(&mut c, p, head_x, head_y, true);
    // A dark line under the chin separates head and body.
    for x in head_x + 3..head_x + 11 {
        if c.solid(x, head_y + 11) {
            let below = c.get(x, head_y + 11);
            c.set(x, head_y + 11, shade(below, 72));
        }
    }
    let shut = act.eyes_shut || matches!(frame, Frame::Blink | Frame::SitBlink);
    draw_head(&mut c, p, head_x, head_y, shut, act.blush);
    if p.side != Side::Back && matches!(frame, Frame::Talk | Frame::SitTalk) {
        open_mouth(&mut c, p, head_x, head_y);
    }
    draw_neckwear(&mut c, p, body_y);
    draw_hair(&mut c, p, head_x, head_y);
    draw_ears(&mut c, p, head_x, head_y, false);
    draw_facewear(&mut c, p, head_x, head_y);
    draw_hat(&mut c, p, head_x, head_y);
    c.outline();
    if act.arm != Arm::Rest {
        // With an outline of its own, so that it stands out from the face.
        let mut arms = Canvas::new(W, H);
        draw_arms(&mut arms, p, body_y, act.arm);
        arms.outline();
        c.draw(&arms, 0, 0, false);
    }
    c
}

/// Paws that are held out or up, from the shoulder on.
fn draw_arms(c: &mut Canvas, p: &Pup, body_y: i32, arm: Arm) {
    let sleeve = |row: i32| {
        let fur = if p.style(part::PAWS) == "Long socks" { p.paw(Paw::Limb) } else { p.color(tint::FUR) };
        cloth(p, 'A', if p.side == Side::Profile { 4 } else { 1 }, row).unwrap_or(fur)
    };
    let mut limb = |from: (i32, i32), to: (i32, i32)| {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
        for n in 0..=steps {
            let (x, y) = (from.0 + (to.0 - from.0) * n / steps, from.1 + (to.1 - from.1) * n / steps);
            c.rect(x, y, 2, 2, sleeve(1 + n * 3 / steps));
        }
        // The paw with its toes.
        c.rect(to.0, to.1 - 1, 3, 3, p.paw(Paw::Foot));
        c.rect(to.0, to.1 - 1, 3, 1, p.paw(Paw::Toes));
    };
    let (x, y) = (FEET.0, body_y);
    if p.side == Side::Profile {
        match arm {
            Arm::Rest => {}
            Arm::Ready => limb((x, y + 2), (x + 7, y - 5)),
            Arm::High => limb((x, y + 2), (x + REACH - 3, y - 6)),
            Arm::Nose => limb((x, y + 2), (x + REACH - 3, y - 2)),
            Arm::Around => limb((x, y + 2), (x + REACH - 2, y + 2)),
            Arm::Over(up) => limb((x, y + 1), (x + REACH - 2, y - if up { 13 } else { 11 })),
            Arm::Scratch(up) => limb((x, y + 1), if up { (x + REACH, y - 10) } else { (x + REACH - 2, y - 6) }),
            Arm::Cheer | Arm::Wave(_) => limb((x, y + 2), (x + 8, y - 8)),
        }
        return;
    }
    if arm == Arm::Cheer || arm == Arm::Wave(false) {
        limb((x - 6, y + 1), (x - 11, y - 5));
    }
    if arm == Arm::Cheer || arm == Arm::Wave(true) {
        limb((x + 4, y + 1), (x + 8, y - 5));
    }
}

const HEAD_FRONT: [&str; 11] = [
    "....MMMMMM....",
    "..MMMMMMMMMM..",
    ".MMMMMMMMMMMM.",
    ".MMMMMMMMMMMM.",
    "MMMMMMMMMMMMMM",
    "MMMMMMMMMMMMMM",
    "MMMMMMMMMMMMMM",
    "MMMMMMMMMMMMMM",
    ".MMMMMMMMMMMM.",
    ".MMMMMMMMMMMM.",
    "...MMMMMMMM...",
];

const HEAD_PROFILE: [&str; 11] = [
    "....MMMMMM....",
    "..MMMMMMMMM...",
    ".MMMMMMMMMMM..",
    ".MMMMMMMMMMM..",
    "MMMMMMMMMMMMM.",
    "MMMMMMMMMMMMM.",
    "MMMMMMMMMMMMM.",
    "MMMMMMMMMMMM..",
    ".MMMMMMMMMMM..",
    ".MMMMMMMMMM...",
    "...MMMMMMM....",
];

/// The muzzle's place on the head and its pixels: L fur, N nose, m mouth.
fn muzzle_art(p: &Pup) -> (i32, i32, &'static [&'static str]) {
    match (p.style(part::MUZZLE), p.side == Side::Profile) {
        ("Broad", false) => (2, 6, &["...LLLL...", ".LLLNNLLL.", "LLLLNNLLLL", "LLLmLLmLLL", ".LLLmmLLL."]),
        ("Small", false) => (4, 8, &[".LNNL.", "LLmmLL", "LLLLLL"]),
        ("Long", false) => (4, 6, &[".LLLL.", ".LLLL.", "LLNNLL", "LLNNLL", "LLmmLL"]),
        ("Beard", false) => (3, 7, &[".LLLLLL.", "LLLNNLLL", "LLLmmLLL", "LLLLLLLL", "LLLLLLLL", ".LL.LLL."]),
        ("Fur colour", false) => (6, 8, &["NN", "mm"]),
        (_, false) => (3, 7, &[".LLLLLL.", "LLLNNLLL", "LLLmmLLL", "LLLLLLLL"]),
        ("Broad", _) => (8, 6, &["..LLLL", ".LLLNN", "LLLLNN", "LLLLmm", "LLLLL."]),
        ("Small", _) => (8, 7, &["..LLN", ".LLLL", ".LLm.", ".LL.."]),
        ("Long", _) => (8, 6, &["..LLLL..", ".LLLLLNN", ".LLLLLLL", "LLLLmm..", "LL......"]),
        ("Beard", _) => (8, 6, &["...LLL", ".LLLNN", "LLLLLL", "LLLLm.", "LLLLL.", "LLLL..", ".LL..."]),
        (_, _) => (8, 6, &["...LLL", ".LLLNN", "LLLLLL", "LLLLm.", "LLL..."]),
    }
}

/// Lowers the jaw below the line of the mouth.
fn open_mouth(c: &mut Canvas, p: &Pup, x: i32, y: i32) {
    let (dx, dy, rows) = muzzle_art(p);
    let Some(row) = rows.iter().rposition(|r| r.contains('m')) else { return };
    let line = rows[row];
    let (from, to) = (line.find('m').unwrap_or(0) as i32, line.rfind('m').unwrap_or(0) as i32);
    // A wide muzzle has a wide smile, but the mouth itself stays small.
    let (from, to) = if to - from > 3 { (from + 1, to - 1) } else { (from, to) };
    let top = y + dy + row as i32;
    for px in x + dx + from..=x + dx + to {
        c.set(px, top, 0x4A1F33);
        c.set(px, top + 1, 0xD9637A);
    }
}

fn draw_head(c: &mut Canvas, p: &Pup, x: i32, y: i32, blink: bool, blush: bool) {
    let profile = p.side == Side::Profile;
    let rows = if profile { &HEAD_PROFILE } else { &HEAD_FRONT };
    c.stamp(x, y, rows, false, |_, dx, dy| Some(p.head_fur(dx, dy)));
    if p.side == Side::Back {
        return;
    }

    let (dx, dy, rows) = muzzle_art(p);
    let muzzle = p.style(part::MUZZLE);
    let patch = if muzzle == "Fur colour" { p.color(tint::FUR) } else { p.color(tint::MUZZLE) };
    let skin = |l: char, _: i32, _: i32| {
        Some(match l {
            'N' => p.color(tint::NOSE),
            'm' => shade(patch, 78),
            _ => patch,
        })
    };
    c.stamp(x + dx, y + dy, rows, false, skin);

    // Eyes: K dark, C the eye's colour, W a glint, D the closed lid.
    let style = p.style(part::EYES);
    let mut eye = |at: i32, left: bool, area: usize, mirror: bool| {
        let (dy, rows): (i32, &[&str]) = match style {
            _ if blink && style != "Happy" => (5, &[".DD."]),
            "Big" => (3, &[".WKK", ".KKK", ".KCC", ".CCC"]),
            "Sleepy" => (5, &[".DD.", ".CK."]),
            "Happy" => (5, &[".KK.", "K..K"]),
            "Wink" if !left => (5, &[".KK.", "K..K"]),
            "Dots" => (5, &["..K.", "..K."]),
            "Lashes" => (3, &["KWK.", ".KK.", ".KK.", ".CC."]),
            "Stern" => (3, &["KK..", ".KKK", ".WK.", ".CC."]),
            _ => (3, &[".WK.", ".KK.", ".KK.", ".CC."]),
        };
        // The light catches both eyes on the same side.
        let turned: Vec<String> = rows
            .iter()
            .map(|row| {
                let mut row: Vec<char> = row.chars().collect();
                if let Some(at) = row.iter().position(|l| *l == 'W').filter(|_| mirror) {
                    let end = row.iter().rposition(|l| *l != '.').unwrap_or(at);
                    row.swap(at, end);
                }
                row.into_iter().collect()
            })
            .collect();
        let rows: Vec<&str> = turned.iter().map(String::as_str).collect();
        c.stamp(x + at, y + dy, &rows, mirror, |l, _, _| {
            Some(match l {
                'K' => BLACK,
                'C' => p.color(area),
                'W' => WHITE,
                _ => shade(p.color(tint::FUR), 46),
            })
        });
    };
    if profile {
        eye(7, !p.mirrored, if p.mirrored { tint::EYE_RIGHT } else { tint::EYE_LEFT }, false);
    } else {
        eye(1, true, tint::EYE_LEFT, false);
        eye(9, false, tint::EYE_RIGHT, true);
    }

    let spots: &[(i32, i32)] = match (p.style(part::CHEEKS), profile) {
        ("Blush", false) => &[(1, 7)],
        ("Blush", true) => &[(7, 7), (6, 7)],
        ("Big blush", false) => &[(1, 7), (2, 7), (1, 8), (2, 8)],
        ("Big blush", true) => &[(6, 7), (7, 7), (6, 8), (7, 8)],
        ("Freckles", false) => &[(1, 7), (3, 7), (2, 8)],
        ("Freckles", true) => &[(5, 7), (7, 7), (6, 8)],
        _ => &[],
    };
    let (spots, color) = match profile {
        _ if !blush => (spots, p.color(tint::CHEEKS)),
        true => (&[(6, 7), (7, 7), (6, 8), (7, 8)][..], 0xF58AA0),
        false => (&[(1, 7), (2, 7), (1, 8), (2, 8)][..], 0xF58AA0),
    };
    for &(dx, dy) in spots {
        c.set(x + dx, y + dy, color);
        if !profile {
            c.set(x + 13 - dx, y + dy, color);
        }
    }
}

/// S back and sides, T chest, A arms, H hands, M hips.
const BODY_FRONT: [&str; 8] = [
    "..SSTTTTSS..",
    ".ASSTTTTSSA.",
    ".ASSTTTTSSA.",
    "AASSTTTTSSAA",
    "AA.STTTTS.AA",
    "HH.STTTTS.HH",
    "...SSSSSS...",
    "...MMMMMM...",
];

const BODY_BACK: [&str; 8] = [
    "..SSSSSSSS..",
    ".ASSSSSSSSA.",
    ".ASSSSSSSSA.",
    "AASSSSSSSSAA",
    "AA.SSSSSS.AA",
    "HH.SSSSSS.HH",
    "...SSSSSS...",
    "...MMMMMM...",
];

const BODY_PROFILE: [&str; 8] = [
    "...SSSSTT...",
    "..SSSSSTTT..",
    "..SSAASTTT..",
    "..SSAAASTT..",
    "..SSSAAASS..",
    "..SSSSAHHS..",
    "..SSSSSSS...",
    "..MMMMMMM...",
];

fn draw_body(c: &mut Canvas, p: &Pup, y: i32, small: bool, arm: Arm) {
    let rows = match p.side {
        Side::Front => &BODY_FRONT,
        Side::Back => &BODY_BACK,
        Side::Profile => &BODY_PROFILE,
    };
    let x = FEET.0 - 6;
    let mut body = Canvas::new(W, H);
    let mut line = y;
    for (dy, row) in rows.iter().enumerate() {
        // A small pup has a shorter body.
        if small && (dy == 1 || dy == 2) {
            continue;
        }
        body.stamp(x, line, &[row], false, |l, dx, _| {
            let dy = dy as i32;
            // An arm that is held out is drawn later.
            let l = match (l, p.side) {
                ('A' | 'H', _) if arm == Arm::Rest => l,
                ('A' | 'H', Side::Profile) => 'S',
                ('A' | 'H', _) if arm == Arm::Cheer || arm == Arm::Wave(dx > 5) => return None,
                _ => l,
            };
            Some(cloth(p, l, dx, dy).unwrap_or_else(|| match l {
                'H' => p.paw(Paw::Foot),
                'A' if dy > 2 && p.style(part::PAWS) == "Long socks" => p.paw(Paw::Limb),
                _ => p.body_fur(l, dx, dy),
            }))
        });
        line += 1;
    }
    if p.style(part::BUILD) == "Round" {
        // One pixel wider on both sides from the arms down.
        for dy in 2..8 {
            let edge = |mut xs: Box<dyn Iterator<Item = i32>>| xs.find(|&px| body.solid(px, y + dy));
            let ends = (edge(Box::new(0..W)), edge(Box::new((0..W).rev())));
            if let (Some(left), Some(right)) = ends {
                let (a, b) = (body.get(left, y + dy), body.get(right, y + dy));
                body.set(left - 1, y + dy, a & 0xFF_FFFF);
                body.set(right + 1, y + dy, b & 0xFF_FFFF);
            }
        }
        for dy in 4..6 {
            // Fill the gap between arm and body.
            for dx in [2, 9] {
                if p.side != Side::Profile && !body.solid(x + dx, y + dy) {
                    let fill = body.get(x + if dx == 2 { 3 } else { 8 }, y + dy);
                    body.set(x + dx, y + dy, fill & 0xFF_FFFF);
                }
            }
        }
    }
    // The hand-drawn mark: on the chest, the hip and the back.
    let at = (x + if p.side == Side::Profile { 2 } else { 4 }, y + if small { 0 } else { 1 });
    for (n, &color) in p.look.mark.iter().enumerate() {
        let (dx, dy) = ((n % MARK_SIDE) as i32, (n / MARK_SIDE) as i32);
        // Keep lettering readable when the drawing is mirrored.
        let dx = if p.mirrored { MARK_SIDE as i32 - 1 - dx } else { dx };
        if color > 0 && body.solid(at.0 + dx, at.1 + dy) {
            body.set(at.0 + dx, at.1 + dy, MARK_COLORS[color as usize & 15]);
        }
    }
    c.draw(&body, 0, 0, false);
}

/// The colour of the clothes at a spot on the body, `None` where fur shows.
fn cloth(p: &Pup, letter: char, x: i32, y: i32) -> Option<u32> {
    let [a, b, trim] = p.look.dye(Slot::Body);
    let (front, profile) = (p.side == Side::Front, p.side == Side::Profile);
    let torso = matches!(letter, 'S' | 'T');
    let arm = letter == 'A';
    let sleeve = |color: u32| if arm && profile { shade(color, 84) } else { color };
    let body = torso || (arm && profile);
    match p.look.item(Slot::Body).style {
        Style::Shirt if torso || (arm && y < 4) => Some(sleeve(if y == 0 && letter == 'T' {
            b
        } else if (arm && y == 3) || y == 6 {
            trim
        } else {
            a
        })),
        Style::Hoodie if torso || arm => Some(sleeve(match (p.side, x, y) {
            (Side::Back, 3..=8, 0..=2) => trim,
            (Side::Front, 4 | 7, 1..=2) => b,
            (Side::Front, 4..=7, 5) => trim,
            (_, _, 0 | 6) => trim,
            _ => a,
        })),
        Style::Striped if torso || arm => Some(sleeve(if y % 2 == 1 { b } else { a })),
        Style::Sweater if torso || arm => Some(sleeve(match y {
            0 | 6 => trim,
            2 if x % 2 == 0 => b,
            3 if x % 2 == 1 => b,
            _ => a,
        })),
        Style::Vest if body && (2..=9).contains(&x) => match (x, y) {
            (5..=6, _) if front => None,
            (_, 3) => Some(sleeve(b)),
            (_, 6) => Some(trim),
            _ => Some(sleeve(a)),
        },
        Style::Dungarees => match (x, y) {
            (3 | 8, 3) if !profile => Some(b),
            (3 | 8, 0..=2) if !profile => Some(a),
            (5, 0..=2) if profile => Some(a),
            (5..=6, 5) if front => Some(trim),
            (_, 3..) if torso || letter == 'M' => Some(a),
            _ => None,
        },
        Style::Raincoat if letter != 'H' => Some(sleeve(match (x, y) {
            (_, 7) => trim,
            (_, 0) => b,
            (5, 2 | 4) if front => b,
            (6, _) if front => trim,
            _ => a,
        })),
        _ => None,
    }
}

fn draw_feet(c: &mut Canvas, p: &Pup, frame: Frame) {
    let (x, y) = FEET;
    let trousers = p.look.item(Slot::Body).style == Style::Dungarees;
    let leg = if trousers { p.look.dye(Slot::Body)[0] } else { p.paw(Paw::Limb) };
    let (foot, toes) = (p.paw(Paw::Foot), p.paw(Paw::Toes));
    let mut stand = |fx: i32, fy: i32| {
        // The leg reaches up behind the body, so it never comes loose.
        c.rect(fx, fy - 4, 3, 3, shade(leg, 90));
        c.rect(fx, fy - 1, 3, 1, foot);
        c.rect(fx, fy, 3, 1, shade(toes, 88));
        c.set(fx + 1, fy, toes);
    };
    let profile = p.side == Side::Profile;
    match frame {
        _ if frame.sits() && p.side == Side::Back => {}
        _ if frame.sits() && profile => {
            stand(x + 2, y);
            c.rect(x - 5, y - 1, 6, 2, leg);
        }
        _ if frame.sits() => {
            for fx in [x - 6, x + 3] {
                c.rect(fx, y - 2, 4, 3, foot);
                c.rect(fx, y - 2, 4, 1, toes);
                c.rect(fx + 1, y - 1, 2, 1, p.color(tint::EAR_INNER));
            }
        }
        Frame::Walk(step) if profile => {
            let (far, near) = [(0, 0), (-3, 3), (0, 0), (3, -3)][step as usize % 4];
            stand(x - 4 + far, y - (step == 3) as i32);
            stand(x + near, y - (step == 1) as i32);
        }
        _ => {
            let lift = |step: u8| if frame == Frame::Walk(step) { 2 } else { 0 };
            stand(x - 5 + profile as i32, y - lift(1));
            stand(x + 2 - profile as i32, y - lift(3));
        }
    }
}

fn draw_tail(c: &mut Canvas, p: &Pup, y: i32, wag: bool) {
    let w = wag as i32;
    let (dx, dy, rows): (i32, i32, &[&str]) = match p.style(part::TAIL) {
        "Curl" => (-1, -4, &[".MMM.", "MMLMM", "MLLMM", "MMMM.", "MM..."]),
        "Stub" => (0, 0, &["ML", "MM"]),
        "Pompom" => (0, -5, &[".LL.", "LLLL", "LLLL", ".LL.", ".M..", ".M.."]),
        "Otter" => (-1, -4, &["..LL", "..MM", ".MMM", "MMM.", "MM.."]),
        "Thin" => (0, -4, &["..L", "..M", ".MM", "MM.", "M.."]),
        "Fluffy" => (-1, -6, &["..LL..", ".LLLL.", ".LLLLL", "MMLMMM", "MMMMMM", "MMMMM.", "MMM..."]),
        "Feather" => (-1, -6, &["...LL.", "..LLL.", ".MMLLL", ".MMMML", "MMMMM.", "MMMM..", "MM...."]),
        _ => return,
    };
    let (x, y) = match p.side {
        Side::Front => (FEET.0 + 6 + w, y + 3),
        Side::Back => (FEET.0 - 1 + 2 * w, y + 5),
        Side::Profile => (FEET.0 - 6, y + 4 - w),
    };
    let flip = p.side == Side::Profile;
    let dx = if flip { -dx - rows[0].len() as i32 + 1 } else { dx };
    c.stamp(x + dx, y + dy, rows, flip, |l, _, _| {
        Some(p.color(if l == 'L' { tint::TAIL_TIP } else { tint::TAIL }))
    });
}

/// `behind` draws the ears that stand up behind the head, otherwise those
/// that hang down over it.
fn draw_ears(c: &mut Canvas, p: &Pup, x: i32, y: i32, behind: bool) {
    let outer = p.color(tint::EAR);
    let color = |l: char, _: i32, _: i32| {
        Some(match l {
            'I' if p.side == Side::Back => shade(outer, 82),
            'I' => p.color(tint::EAR_INNER),
            'D' => shade(outer, 76),
            'F' => shade(outer, 66), // the far ear in profile
            _ => outer,
        })
    };
    let style = p.style(part::EARS);
    let upright = matches!(style, "Pointed" | "Tall" | "Folded" | "Round" | "Bat");
    if style != "One up" && upright != behind {
        return;
    }
    let mut put = |dx: i32, dy: i32, rows: &[&str], mirror: bool| {
        c.stamp(x + dx, y + dy, rows, mirror, color);
    };
    if p.side == Side::Profile {
        match style {
            "Pointed" => {
                put(7, -3, &[".FF.", "FFFF", "FFFF", "FFFF"], false);
                put(2, -3, &[".EE..", "EEIE.", "EIIEE", "EIIEE", "EEEEE"], false);
            }
            "Tall" => {
                put(7, -4, &[".FF.", "FFF.", "FFFF", "FFFF", "FFFF"], false);
                put(1, -5, &[".EE...", ".EIE..", "EIIE..", "EIIIE.", "EIIIE.", "EEEEEE"], false);
            }
            "Folded" => {
                put(8, -2, &["FFF.", "FFFF", "FFFF"], false);
                put(3, -2, &[".EEEE", "EEEEE", "EEDDD", "EEEEE"], false);
            }
            "Round" => {
                put(8, -2, &[".FF.", "FFFF", "FFFF"], false);
                put(2, -3, &[".EEE.", "EEIIE", "EIIIE", "EEEEE"], false);
            }
            "Bat" => {
                put(8, -5, &[".FF.", "FFF.", "FFF.", "FFFF", "FFFF", "FFFF"], false);
                put(1, -6, &[".EE...", "EEEE..", "EIIE..", "EIIEE.", "EIIIE.", "EIIIEE", "EEEEEE"], false);
            }
            "Floppy" => put(2, 1, &["..EEE.", ".EEEEE", "EEEEED", "EEEEED", "EEEED.", "EEEED.", ".DDD.."], false),
            "Long" => put(2, 1, &["..EEE.", ".EEEEE", "EEEEED", "EEEEED", "EEEED.", "EEEED.", "EEEED.", "EEEED.", ".DDD.."], false),
            "Puffs" => put(1, 2, &[".EEE.", "EEEEE", "EEDEE", "EEEEE", "EDEEE", "EEEED", ".DDD."], false),
            "Spaniel" => put(1, 0, &["..EEEE.", ".EEEEEE", "EEEEEED", "EEEEED.", "EEEEEED", "EEEEEED", "EEEEED.", "EEEDDD.", ".DD.DD."], false),
            // Facing right shows the left ear, which stands; the other hangs.
            "One up" if behind != p.mirrored => {
                if p.mirrored {
                    put(2, 1, &["..EEE.", ".EEEEE", "EEEEED", "EEEEED", "EEEED.", "EEEED.", ".DDD.."], false);
                } else {
                    put(2, -3, &[".EE..", "EEIE.", "EIIEE", "EIIEE", "EEEEE"], false);
                }
            }
            "One up" if behind => put(7, -3, &[".FF.", "FFFF", "FFFF", "FFFF"], false),
            _ => {}
        }
        return;
    }
    let mut pair = |inset: i32, dy: i32, rows: &[&str]| {
        put(inset, dy, rows, false);
        put(14 - inset - rows[0].len() as i32, dy, rows, true);
    };
    match style {
        "Pointed" => pair(0, -3, &[".EE..", "EEEE.", "EIIEE", "EIIEE", "EEEEE"]),
        "Tall" => pair(-1, -4, &[".EE..", "EEEE.", "EIIE.", "EIIEE", "EIIEE", "EEEEE"]),
        "Folded" => pair(-1, -2, &[".EEEE.", "EEEEEE", "EEDDEE", ".DEEEE"]),
        "Round" => pair(-1, -2, &[".EEE.", "EIIIE", "EIIEE", "EEEEE"]),
        "Bat" => pair(-2, -6, &[".EE...", "EEEE..", "EIIE..", "EIIEE.", "EIIIE.", "EIIIEE", ".EEEEE"]),
        "Floppy" => pair(-2, 1, &["..EE", ".EEE", "EEED", "EEED", "EEED", "EEED", ".DD."]),
        "Long" => pair(-2, 1, &["..EE", ".EEE", "EEED", "EEED", "EEED", "EEED", "EEED", "EEED", ".DD."]),
        "Puffs" => pair(-3, 2, &[".EE.", "EEEE", "EDEE", "EEEE", "EEEE", "EEDE", ".EE."]),
        "Spaniel" => pair(-3, 0, &["...EE", ".EEEE", "EEEED", "EEED.", "EEEED", "EEEED", "EEED.", "EEDD.", ".D.D."]),
        "One up" if behind => put(0, -3, &[".EE..", "EEEE.", "EIIEE", "EIIEE", "EEEEE"], p.side == Side::Back),
        "One up" => put(12, 1, &["EE..", "EEE.", "DEEE", "DEEE", "DEEE", "DEEE", ".DD."], false),
        _ => {}
    }
}

fn draw_hair(c: &mut Canvas, p: &Pup, x: i32, y: i32) {
    let style = p.style(part::HAIR);
    // Hair on top is flattened by hats that cover the head.
    let hat = p.look.item(Slot::Hat).style;
    let open = matches!(
        hat,
        Style::None | Style::Bow | Style::Flowers | Style::Halo | Style::Headphones | Style::Crown
    );
    let mut put = |dx: i32, dy: i32, rows: &[&str], mirror: bool| {
        c.stamp(x + dx, y + dy, rows, mirror, |l, _, row| {
            let color = p.color(if l == 'h' { tint::HAIR_TIP } else { tint::HAIR });
            (open || dy + row >= 0).then(|| if l == 'D' { shade(color, 80) } else { color })
        });
    };
    let (back, profile) = (p.side == Side::Back, p.side == Side::Profile);
    match style {
        "Tuft" => put(4, -2, &[".H..H.", ".HHHH.", "HHHHHh", ".HHhh."], false),
        "Mohawk" if profile => put(1, -4, &["...HHHHH...", ".HHHHHHHHH.", "HHHHhHHhHHH", "HHhhhhhhhhh", "Hhh........", "hh........."], false),
        "Mohawk" => put(5, -4, &[".HH.", "HHHH", "HHHH", "HhhH", "HhhH", if back { "HhhH" } else { ".hh." }], false),
        "Curls" => put(1, -3, &["...HHH.HHH..", ".HHHHHHHHHH.", "HHDHHHDHHHDH", "HHHHHDHHHHHH", ".HH.HHH..HH."], false),
        _ => {}
    }
    let full = matches!(style, "Fringe" | "Long" | "Bob" | "Ponytail" | "Pigtails");
    if style == "Messy" {
        put(0, -2, &["..H..HH..H.H..", ".HHHHHHHHHHHH.", "HHHHHHHHHHHHHH", if back { "HHHHHHHHHHHHHH" } else { "HHhHHHHHhHHHhH" }], false);
        put(0, 2, if back { &["HHHHHHHHHHHHHH", "HHHHHHHHHHHHHH", "HhHHHhHHHHhHHh", ".h..Hh..Hh..h."] } else { &["Hh..hH...hH.hh"] }, false);
    }
    if !full {
        return;
    }
    // The part all full styles share: a fringe, or a covered back of the head.
    if back {
        put(0, -1, &["...HHHHHHHH...", ".HHHHHHHHHHHH.", "HHHHHHHHHHHHHH", "HHHHHHHHHHHHHH", "HHHHHHHHHHHHHH", "HHHHHHHHHHHHHH", "HHDHHHDHHHDHHH", ".HhHHhhHHhhHh."], false);
    } else if profile {
        put(0, -1, &["...HHHHHHH....", ".HHHHHHHHHHH..", "HHHHHHHHHHHHH.", "HHHHHHHHDHHhh.", "HHHHHHh...hh..", "HHHHh.........", "HHHh.........."], false);
    } else {
        put(0, -1, &["...HHHHHHHH...", ".HHHHHHHHHHHH.", "HHHHHHHHHHHHHH", "HHHDHHHHHDHHHH", "HHh..HHhh..hHH", "Hh..........hH"], false);
    }
    match (style, p.side) {
        ("Long", Side::Back) => put(0, 6, &["HHHHHHHHHHHHHH", "HHHHHHHHHHHHHH", "HHDHHHHDHHHHDH", "HHHHHHHHHHHHHH", "HhHHhHHHHhHHhH", ".hhhhhhhhhhhh."], false),
        ("Long", Side::Profile) => put(-1, 3, &["HHHHH", "HHHHH", "HHHHH", "HHHH.", "HHHHH", "HHHHH", "HhHHh", "hhhh.", ".hh.."], false),
        ("Long", _) => {
            for (dx, mirror) in [(-1, false), (12, true)] {
                put(dx, 3, &["HHH", "HHH", "HH.", "HH.", "HH.", "HHH", "HHH", "HhH", "hhh", ".h."], mirror);
            }
        }
        ("Bob", Side::Back) => put(0, 6, &["HHHHHHHHHHHHHH", "HHHHHHHHHHHHHH", "hhhhhhhhhhhhhh"], false),
        ("Bob", Side::Profile) => put(-1, 3, &["HHHHH", "HHHHHH", "HHHHHH", "HHHHHH", "hhhhh"], false),
        ("Bob", _) => {
            for (dx, mirror) in [(-1, false), (12, true)] {
                put(dx, 3, &["HHH", "HHH", "HH.", "HH.", "HHH", "hhh"], mirror);
            }
        }
        ("Ponytail", Side::Back) => put(5, 2, &["hhhh", "HHHH", "HHHHH", "HHHH", ".HHHH", ".HHh", "..hh"], false),
        ("Ponytail", Side::Profile) => put(-4, 0, &[".HHHh", "HHHH.", "HHHH.", "HHH..", "HHHH.", ".HHh.", "..hh."], false),
        ("Ponytail", _) => put(13, -1, &["hHH.", ".HHHH", ".HHHH", "..HHH", "..HHh", "..hh."], false),
        ("Pigtails", Side::Profile) => put(-1, 5, &[".hh.", "HHHH", "HHHH", "HHHH", "HHHh", ".hh."], false),
        ("Pigtails", _) => {
            for (dx, mirror) in [(-4, false), (14, true)] {
                put(dx, 3, &["..hh", ".HHH", "HHHH", "HHHH", "HHH.", "HhH.", ".hh."], mirror);
            }
        }
        _ => {}
    }
}

/// Stamps an item with letters a, b and c for its dyes, d for a dark a.
fn stamp_item(c: &mut Canvas, dyes: [u32; 3], x: i32, y: i32, rows: &[&str]) {
    let [a, b, third] = dyes;
    c.stamp(x, y, rows, false, |l, _, _| {
        Some(match l {
            'a' => a,
            'b' => b,
            'c' => third,
            'd' => shade(a, 76),
            'K' => BLACK,
            'W' => WHITE,
            _ => return None,
        })
    });
}

fn draw_neckwear(c: &mut Canvas, p: &Pup, y: i32) {
    let dyes = p.look.dye(Slot::Neck);
    let (dy, rows): (i32, &[&str]) = match (p.look.item(Slot::Neck).style, p.side) {
        (Style::Collar, Side::Front) => (0, &["..aaaaaaaa..", ".....bb.....", ".....bb....."]),
        (Style::Collar, Side::Back) => (0, &["..aaaccaaa.."]),
        (Style::Collar, _) => (0, &["..aaaaaaaa..", ".........b.."]),
        (Style::Bell, Side::Front) => (0, &["..aaaaaaaa..", "....bbbb....", "....bbcb....", ".....bb....."]),
        (Style::Bell, Side::Back) => (0, &["..aaaccaaa.."]),
        (Style::Bell, _) => (0, &["..aaaaaaaa..", "........bb..", "........bc.."]),
        (Style::Bandana, Side::Front) => (0, &[".aaaaaaaaaa.", "..caabaaac..", "....abaa....", ".....ac....."]),
        (Style::Bandana, Side::Back) => (0, &[".aaaaaaaaaa.", "....acca....", "....a..a...."]),
        (Style::Bandana, _) => (0, &["..aaaaaaaa..", "......aabaa.", "........aac."]),
        (Style::Scarf, Side::Profile) => (-1, &["..abaabaab..", "..caaaaaac..", ".aba........", "aaa.........", "bb.........."]),
        (Style::Scarf, _) => (-1, &[".aabaabaaba.", ".caaaaaaaac.", ".......bab..", ".......aaa..", ".......bbb..", ".......c.c.."]),
        (Style::BowTie, Side::Front) => (0, &["...aa..aa...", "...abccba...", "...aa..aa..."]),
        (Style::BowTie, Side::Back) => (0, &["..cccccccc.."]),
        (Style::BowTie, _) => (0, &["..ccccccca..", "........ca..", ".........a.."]),
        (Style::Garland, Side::Profile) => (0, &["..bacabacb..", "...acabaca.."]),
        (Style::Garland, _) => (0, &[".bacabbacab.", "..cabaabac..", "....cabc...."]),
        _ => return,
    };
    stamp_item(c, dyes, FEET.0 - 6, y + dy, rows);
}

fn draw_cape(c: &mut Canvas, p: &Pup, y: i32) {
    let [a, b, dark] = p.look.dye(Slot::Body);
    let (from, to): (i32, i32) = match p.side {
        Side::Front => (-8, 7),
        Side::Back => (-7, 6),
        Side::Profile => (-9, 1),
    };
    for dy in 0..9i32 {
        // Wider towards the hem.
        let inset = (3 - dy / 2).max(0);
        for dx in from + inset..=to - if p.side == Side::Profile { 0 } else { inset } {
            let fold = (dx + 20) % 4 == 0;
            let star = (dx * 5 + dy * 3).rem_euclid(17) == 0;
            let color = if dy == 8 || fold { dark } else if star { b } else { a };
            c.set(FEET.0 + dx, y + dy, color);
        }
    }
}

fn draw_facewear(c: &mut Canvas, p: &Pup, x: i32, y: i32) {
    let profile = p.side == Side::Profile;
    let (dx, dy, rows): (i32, i32, &[&str]) = match p.look.item(Slot::Face).style {
        _ if p.side == Side::Back => return,
        Style::RoundGlasses if profile => (2, 4, &[".....aaaa.", "aaaaa....a", ".....a..a.", ".....aaaa."]),
        Style::RoundGlasses => (0, 4, &[".aaaa....aaaa.", "a....aaaa....a", "a....a..a....a", ".aaaa....aaaa."]),
        Style::SquareGlasses if profile => (2, 4, &[".....aaaaa", "aaaaaa...a", ".....a...a", ".....aaaaa"]),
        Style::SquareGlasses => (0, 4, &["aaaaaa..aaaaaa", "a....aaaa....a", "a....a..a....a", "aaaaaa..aaaaaa"]),
        Style::Sunglasses if profile => (2, 4, &["aaaaaaaaaa", ".....abbaa", ".....aaaa."]),
        Style::Sunglasses => (0, 4, &["aaaaaaaaaaaaaa", ".abbaa..abbaa.", ".aaaa....aaaa."]),
        Style::Eyepatch if profile && !p.mirrored => (1, 3, &["aa.........", "..aaa.aaaa.", ".....aabaaa", "......aaaa."]),
        Style::Eyepatch if profile => (1, 3, &["aaaaaaaaaaa"]),
        Style::Eyepatch => (0, 3, &["........aaaaa.", "aaaaaaaa......", "abaaa.........", "aaaaa.........", ".aaa.........."]),
        Style::Wheat if profile => (12, 7, &["...bb", ".abb.", "a...."]),
        Style::Wheat => (9, 7, &["...bbb", "..abb.", "aa...."]),
        Style::CheekFlower if profile => (3, 5, &[".a.a.", "aabaa", ".aaa.", ".c.c."]),
        Style::CheekFlower => (10, 0, &[".aa.", "abba", "abba", "caa."]),
        Style::Monocle if profile => (7, 4, &[".aaa.", "a...a", "a...a", ".aaa.", ".d...", ".d..."]),
        Style::Monocle => (8, 4, &[".aaaa.", "a....a", "a....a", ".aaaa.", "....d.", "....d."]),
        _ => return,
    };
    stamp_item(c, p.look.dye(Slot::Face), x + dx, y + dy, rows);
}

fn draw_hat(c: &mut Canvas, p: &Pup, x: i32, y: i32) {
    let profile = p.side == Side::Profile;
    let (dx, dy, rows): (i32, i32, &[&str]) = match p.look.item(Slot::Hat).style {
        Style::Brim => (-3, -4, &[
            "......aaaaaaaa......",
            ".....abbaaaaaad.....",
            ".....abaaaaaaad.....",
            ".....cccccccccc.....",
            "..abbbaaaaaaaaaaad..",
            ".aaaaaaaaaaaaaaaadd.",
            "...dddddddddddddd...",
        ]),
        Style::Bucket => (-1, -3, &[
            "....aaaaaaaa....",
            "...abbaaaaaad...",
            "...abaaaaaaad...",
            "..aacccccccccd..",
            ".abbaaaaaaaaaad.",
            ".daaaaaaaaaaadd.",
        ]),
        Style::Beanie => (-1, -5, &[
            "......bbbb......",
            "......bbbb......",
            ".....aaaaaa.....",
            "...aabbaaaaad...",
            "..aabaaaaaaaad..",
            "..aaaaaaaaaaad..",
            ".bbbbbbbbbbbbbb.",
            ".cbcbcbcbcbcbcb.",
        ]),
        Style::Cap | Style::Captain if profile => (-1, -3, &[
            "....aaaaaaa.......",
            "..aabbaaaaaad.....",
            "..abaaaaaaaaad....",
            ".aaaaaaaaaabbd....",
            ".cccccccccccccccc.",
        ]),
        Style::Cap | Style::Captain if p.side == Side::Back => (-1, -3, &[
            "....aaaaaaaa....",
            "..aabbaaaaaaad..",
            "..abaaaaaaaaad..",
            ".aaaaaccccaaaad.",
            ".aaaac....caaad.",
        ]),
        Style::Cap => (-1, -3, &[
            "....aaaaaaaa....",
            "..aabbaaaaaaad..",
            "..abaaaaaaaaad..",
            ".aaaaaaaaaaaaad.",
            ".cccccccccccccc.",
            "...cccccccccc...",
        ]),
        Style::Captain => (-1, -4, &[
            "...aaaaaaaaaa...",
            ".aaaaaaaaaaaaad.",
            ".aaaaabbbbaaaad.",
            "..aaabbccbbaad..",
            "..ccccbbbbcccc..",
            ".cccccccccccccc.",
            "...cccccccccc...",
        ]),
        Style::Flowers => (-1, -1, &[
            "....a......a....",
            "..babaa..aba.b..",
            ".cacacabbacacac.",
            ".c.c.cabbac.c.c.",
        ]),
        Style::Frog => (-1, -5, &[
            "..WWW......WWW..",
            ".aWKKa....aKKWa.",
            ".aWKKa....aKKWa.",
            ".aaaaaaaaaaaaaa.",
            "..abbaaaaaaaad..",
            ".aaaaaaaaaaaaad.",
            ".aaKKaaaaaaKKad.",
        ]),
        Style::Headphones if profile => (-1, -1, &[
            ".....aaaaaa.....",
            "....a......a....",
            ".....a..........",
            ".....a..........",
            "....bbbb........",
            "...bbaabb.......",
            "...bbaabb.......",
            "....bbbb........",
        ]),
        Style::Headphones => (-2, -1, &[
            ".....aaaaaaaa.....",
            "...aa........aa...",
            "..a............a..",
            ".aa............aa.",
            ".bb............bb.",
            "bbb............bbb",
            "bbb............bbb",
            ".bb............bb.",
        ]),
        Style::Wizard => (-3, -9, &[
            "...........aa.......",
            "..........aaad......",
            ".........abad.......",
            "........abaad.......",
            ".......abaabad......",
            ".......aaaaaad......",
            "......abaaaaaad.....",
            "......aaabaaaad.....",
            ".....bbbbbbbbbbb....",
            "..aaaaaaaaaaaaaaad..",
            ".aaaaaaaaaaaaaaaadd.",
        ]),
        Style::Crown => (-1, -3, &[
            "...a...aa...a...",
            "...aa.abba.aa...",
            "...abaaccaabd...",
            "...aacaaaacad...",
            "...bbbbbbbbbb...",
        ]),
        Style::Mushroom => (-2, -5, &[
            "......aaaaaa......",
            "....aabbaaaaaa....",
            "...aabbbbaaabbd...",
            "..aaabbbaaabbbbd..",
            ".aaaaaaaaaaabbadd.",
            ".abbaaaabbaaaaadd.",
            "...cccccccccccc...",
        ]),
        Style::Nightcap => (-1, -5, &[
            "......aaaa........",
            "....aaaaaaaa......",
            "...abaaaaaaad.....",
            "..aabaaaaaaaaad...",
            "..aaaaaaaaaaaadd..",
            ".bbbbbbbbbbbbbbad.",
            ".bbbbbbbbbbbbbb.cc",
            "................cc",
        ]),
        Style::Halo => (-1, -6, &[
            "....bbbbbbbb....",
            "..aa........aa..",
            "....cccccccc....",
        ]),
        Style::Bow => (if profile { 1 } else { 8 }, -2, &["aa...aa", "abaccba", "aaaccaa", "aa...aa"]),
        _ => return,
    };
    stamp_item(c, p.look.dye(Slot::Hat), x + dx, y + dy, rows);
}
