//! What it looks like when two pups do something together: a little play for
//! every deed, told by how long ago it began.

use crate::art_boat;
use crate::art_hold;
use crate::art_pup::{self, Act, Arm, Frame};
use crate::canvas::Canvas;
use pup_shared::boat::seat;
use pup_shared::look::{Look, Slot, Style, items};
use pup_shared::map::hash;
use pup_shared::proto::Dir;
use pup_shared::together::{BOOP, CAGE, DANCE, DEEDS, HIGH_FIVE, HUG, KISS, LEASH, LISTEN, PAT, RIDE};

/// One of the two pups before the play begins.
pub struct Actor<'a> {
    pub look: &'a Look,
    /// Where its feet are, from left to right.
    pub x: i32,
    pub sits: bool,
    /// The other one has to come all the way.
    pub stays: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub dir: Dir,
    pub frame: Frame,
    /// Pixels to the right of its place, and above the ground.
    pub shift: i32,
    pub lift: i32,
    pub wag: bool,
}

/// They come together in this time and part again in the same.
const COME: i32 = 260;

/// When paws or noses meet, which is when it can be heard.
pub fn meets(deed: u8) -> i32 {
    match deed {
        HIGH_FIVE => 620,
        KISS => 900,
        HUG => 460,
        BOOP => 560,
        PAT => 420,
        LEASH => 640,
        CAGE => 820,
        _ => 240,
    }
}

/// Up and down along an arc `high` pixels high.
fn hop(age: i32, takes: i32, high: i32) -> i32 {
    let t = age.rem_euclid(takes);
    4 * high * t * (takes - t) / (takes * takes)
}

/// Both pups `age` milliseconds after the beginning, the one who asked first.
pub fn play(deed: u8, age: i32, pups: [&Actor; 2]) -> [Part; 2] {
    let lasts = DEEDS.get(deed as usize).map_or(0, |d| d.lasts_ms as i32);
    let meet = meets(deed);
    let [a, b] = pups;
    // The one who asked stands on the right if this is negative.
    let way = if b.x < a.x { -1 } else { 1 };
    let act = |arm: Arm| Act { arm, ..Act::default() };
    let happy = Act { eyes_shut: true, blush: true, ..Act::default() };
    let (mut one, mut two);
    let mut lifts = (0, 0);
    let mut dirs = if way > 0 { (Dir::Right, Dir::Left) } else { (Dir::Left, Dir::Right) };
    // Leans of both to the right, such as swaying in a hug.
    let mut sway = 0;
    let apart = match deed {
        HIGH_FIVE => {
            let arm = match age {
                _ if age < meet - 330 => Arm::Rest,
                _ if age < meet - 60 => Arm::Ready,
                _ if age < meet + 420 => Arm::High,
                _ if age < lasts - COME => Arm::Wave(true),
                _ => Arm::Rest,
            };
            one = act(arm);
            // Proud of it.
            if (meet..lasts - COME).contains(&age) {
                one.eyes_shut = true;
            }
            two = one;
            if (meet + 420..lasts - COME).contains(&age) {
                (one.arm, two.arm) = (Arm::Rest, Arm::Rest);
                lifts = (hop(age - meet - 420, 220, 3), hop(age - meet - 420, 220, 3));
            }
            2 * art_pup::REACH - 1
        }
        KISS => {
            let touch = (meet..meet + 850).contains(&age);
            let lean = if (meet - 160..meet + 950).contains(&age) { 1 } else { 0 };
            one = Act { lean, eyes_shut: age > meet - 260 && age < meet + 1000, blush: age > meet - 500, ..act(Arm::Rest) };
            two = one;
            two.eyes_shut = age > meet - 80 && age < lasts - 500;
            let back = if touch { 0 } else { 5 };
            art_pup::nose(a.look) + art_pup::nose(b.look) + 1 + back
        }
        HUG => {
            let tight = (meet..lasts - 420).contains(&age);
            let arm = if (120..lasts - COME).contains(&age) { Arm::Around } else { Arm::Rest };
            one = if tight { Act { arm, ..happy } } else { act(arm) };
            two = one;
            if tight {
                sway = [0, 1, 1, 0, -1, -1][((age - meet) / 170 % 6) as usize];
            }
            if tight { 13 } else { 19 }
        }
        BOOP => {
            let on = (meet..meet + 420).contains(&age);
            let arm = match age {
                _ if (meet - 260..meet - 60).contains(&age) => Arm::Around,
                _ if (meet - 60..meet + 420).contains(&age) => Arm::Nose,
                _ => Arm::Rest,
            };
            one = Act { eyes_shut: age > meet + 420 && age < lasts - COME, ..act(arm) };
            two = Act { eyes_shut: on, blush: age >= meet, lean: if on { -1 } else { 0 }, ..act(Arm::Rest) };
            if age > meet + 500 && age < lasts - COME {
                lifts.1 = hop(age - meet - 500, 200, 2);
            }
            art_pup::REACH + art_pup::nose(b.look) + 1
        }
        PAT => {
            let on = (meet..lasts - 500).contains(&age);
            let up = (age - meet) / 170 % 2 == 1;
            one = act(if on { Arm::Over(up) } else { Arm::Rest });
            two = if on { happy } else { Act { blush: age > meet, ..act(Arm::Rest) } };
            art_pup::REACH + 3
        }
        LEASH => {
            // Around the neck, and then both are proud of it.
            let arm = match age {
                _ if (meet - 340..meet + 160).contains(&age) => Arm::Around,
                _ => Arm::Rest,
            };
            let on = age >= meet && age < lasts - COME;
            one = Act { eyes_shut: on && age > meet + 260, ..act(arm) };
            two = Act { eyes_shut: on && age < meet + 420, blush: age >= meet, ..act(Arm::Rest) };
            if on && age > meet + 420 {
                lifts.1 = hop(age - meet - 420, 210, 3);
            }
            if on { 21 } else { art_pup::REACH + 4 }
        }
        CAGE => {
            // A wave to the sky, and down it comes.
            let after = age - meet;
            let arm = match after {
                _ if age < 160 => Arm::Rest,
                _ if after < 0 => Arm::Cheer,
                _ if after < 260 => Arm::Rest,
                _ if age < lasts - COME => Arm::Wave(after / 200 % 2 == 0),
                _ => Arm::Rest,
            };
            one = Act { eyes_shut: after > 260 && age < lasts - COME, ..act(arm) };
            two = Act { eyes_shut: (0..240).contains(&after), blush: after > 240, ..act(Arm::Rest) };
            if (0..260).contains(&after) {
                lifts = (hop(after, 260, 2), hop(after, 260, 4));
            }
            31
        }
        _ => {
            // Two bars of steps, a turn, and steps again.
            let beat = 350;
            let (n, within) = (age / beat, age % beat);
            let turning = (4..8).contains(&(n % 12));
            let dir = if turning { [Dir::Right, Dir::Up, Dir::Left, Dir::Down][(n % 4) as usize] } else { Dir::Down };
            dirs = (dir, dir);
            let arm = |left: bool| match n {
                _ if age >= lasts - COME => Arm::Rest,
                _ if turning || n % 4 == 3 => Arm::Cheer,
                _ => Arm::Wave(left),
            };
            let left = n % 2 == 0;
            one = Act { eyes_shut: n % 4 == 3, blush: true, ..act(arm(left)) };
            two = Act { eyes_shut: n % 4 == 3, blush: true, ..act(arm(!left)) };
            lifts = (hop(within, beat, 3), hop(within, beat, 3));
            if !turning {
                sway = if n % 4 < 2 { -2 } else { 2 };
            }
            26
        }
    };
    // Near the beginning and the end they are still at their own places.
    let near = age.min(lasts - age).clamp(0, COME);
    let gap = (b.x - a.x).abs() - apart;
    let whole = gap * near / COME;
    let first = match (a.stays, b.stays) {
        (true, false) => 0,
        (false, true) => whole,
        _ => whole.div_euclid(2),
    };
    let second = whole - first;
    let sway = sway * near / COME;
    let part = |act: Act, dir: Dir, shift: i32, lift: i32, sits: bool| Part {
        dir,
        // Whoever sits may get up to dance.
        frame: Frame::Act(Act { sits: sits && deed != DANCE, ..act }),
        shift: shift + sway,
        lift: if sits && deed != DANCE { 0 } else { lift },
        wag: age / 130 % 2 == 0,
    };
    [
        part(one, dirs.0, first * way, lifts.0, a.sits),
        part(two, dirs.1, -second * way, lifts.1, b.sits),
    ]
}

/// The size of a still.
pub const STILL: (i32, i32) = (62, 48);
/// A cage needs more room.
const TALL: (i32, i32) = (74, 72);

pub fn still_size(deed: u8) -> (i32, i32) {
    if matches!(deed, CAGE | RIDE) { TALL } else { STILL }
}
/// So many moments tell the whole play on a sheet.
pub const MOMENTS: i32 = 10;

/// Two pups at one moment, without the world around them.
pub fn still(deed: u8, age: Option<i32>, a: &Look, b: &Look) -> Canvas {
    let size = still_size(deed);
    let mut c = Canvas::new(size.0, size.1);
    if deed as usize >= DEEDS.len() {
        return c;
    }
    if deed == LISTEN {
        listen(&mut c, age.unwrap_or(0), a, b);
        return c;
    }
    if deed == RIDE {
        ride(&mut c, age.unwrap_or(0), a, b);
        return c;
    }
    let age = age.unwrap_or(meets(deed) + if deed == DANCE { 1000 } else { 330 });
    let cage = deed == CAGE;
    let floor = size.1 - if cage { 10 } else { 4 };
    let one = Actor { look: a, x: if cage { 18 } else { 20 }, sits: false, stays: false };
    let two = Actor { look: b, x: if cage { 49 } else { 42 }, sits: false, stays: cage };
    let parts = play(deed, age, [&one, &two]);
    let mouth = |who: &Actor, part: &Part| (who.x + part.shift, floor - 13 - part.lift);
    let since = age - meets(deed);
    let bars = |c: &mut Canvas, front: bool| {
        if let Some(lift) = art_hold::fall(since).filter(|_| cage) {
            c.draw(&art_hold::cage(front), two.x - art_hold::FEET.0, floor - lift - art_hold::FEET.1, false);
        }
    };
    bars(&mut c, false);
    for (n, (who, part)) in [(&two, &parts[1]), (&one, &parts[0])].into_iter().enumerate() {
        let art = art_pup::draw(who.look, part.dir, part.frame, part.wag);
        c.draw(&art, who.x + part.shift - art_pup::FEET.0, floor - art_pup::FEET.1 - part.lift, false);
        if n == 0 {
            bars(&mut c, true);
        }
    }
    if deed == LEASH && since >= 0 {
        let end = |who: &Actor, part: &Part| art_hold::End { x: who.x + part.shift, y: floor, lift: part.lift, sits: false, dir: part.dir };
        art_hold::bind(&mut c, end(&one, &parts[0]), end(&two, &parts[1]), art_hold::tint(a));
    }
    sparkle(&mut c, deed, age, mouth(&one, &parts[0]), mouth(&two, &parts[1]));
    c
}

/// Side by side with headphones on, nodding along.
fn listen(c: &mut Canvas, age: i32, a: &Look, b: &Look) {
    let floor = STILL.1 - 4;
    for (n, (look, x, dir)) in [(b, 43, Dir::Left), (a, 19, Dir::Right)].into_iter().enumerate() {
        let nods = (age / 260 + n as i32) % 2;
        let art = art_pup::draw(&with_headphones(look), if age / 2080 % 2 == 0 { Dir::Down } else { dir }, Frame::Sit, nods == 1);
        c.draw(&art, x - art_pup::FEET.0, floor - art_pup::FEET.1 + nods, false);
    }
    for n in 0..2 {
        let rise = (age / 40 + n * 22) % 44;
        let x = 29 + n * 5 + [0, 1, 1, 0][(rise / 6 % 4) as usize];
        let color = [0xFFD062, 0xEC7867][n as usize];
        c.rect(x, 26 - rise / 2, 1, 4, color);
        c.rect(x - 2, 29 - rise / 2, 2, 2, color);
        c.rect(x, 26 - rise / 2, 3, 1, color);
    }
}

/// What a pup looks like while it listens. Its hat waits.
pub fn with_headphones(look: &Look) -> Look {
    let mut look = *look;
    if let Some(row) = items(Slot::Hat).iter().position(|it| it.style == Style::Headphones) {
        look.wear[Slot::Hat as usize] = row as u8;
    }
    look
}

/// Both in a boat, and somewhere ahead.
fn ride(c: &mut Canvas, age: i32, a: &Look, b: &Look) {
    let stroke = (age / 140 % art_boat::STROKE as i32) as u8;
    let arts = [b, a].map(|look| art_pup::draw(look, Dir::Right, Frame::Sit, age / 170 % 2 == 1));
    let mut sitters = [false, true].map(|guest| art_boat::Sitter { art: &arts[guest as usize], at: seat(0, guest, false) });
    art_boat::draw(c, (33, 56 - (age / 560 % 2)), &art_boat::halves(0, stroke), &mut sitters);
}

/// Hearts, sparks and notes around the point where they meet. `left` and
/// `right` are their heads.
pub fn sparkle(c: &mut Canvas, deed: u8, age: i32, left: (i32, i32), right: (i32, i32)) {
    let middle = ((left.0 + right.0) / 2, (left.1 + right.1) / 2);
    let since = age - meets(deed);
    let lasts = DEEDS[deed as usize].lasts_ms as i32;
    if since < 0 {
        return;
    }
    match deed {
        HIGH_FIVE => burst(c, (middle.0, middle.1 + 1), since, 8, 15, &[0xFFF6C8, 0xFFD062, 0xFFFFFF]),
        BOOP => burst(c, (middle.0, middle.1 + 4), since, 6, 10, &[0xF7A8C4, 0xFFFFFF]),
        KISS => {
            // One big heart, and small ones that rise after it.
            if since < 1500 {
                let grown = since >= 90;
                let up = since / 110;
                let wobble = [0, 1, 0, -1][(since / 260 % 4) as usize];
                heart(c, middle.0 + wobble, middle.1 - 13 - up, if grown { 2 } else { 1 });
            }
            rising(c, middle, since, lasts, 5, 26, |c, x, y, _| heart(c, x, y, 0));
        }
        HUG => rising(c, middle, since, lasts - 600, 4, 30, |c, x, y, n| heart(c, x, y, (n % 3 == 0) as u8)),
        PAT => {
            // Over the one who is patted; the caller names it `right`.
            rising(c, right, since, lasts - 600, 3, 22, |c, x, y, n| {
                if n % 2 == 0 { heart(c, x, y, 0) } else { star(c, x, y, 0xFFE9A0) }
            });
        }
        LEASH => burst(c, (right.0, right.1 + 1), since, 6, 11, &[0xFFE08A, 0xFFFFFF]),
        CAGE => {
            // Dust to both sides, then a small heart: no hard feelings.
            if since < 380 {
                let far = 24 + since / 30;
                for (n, up) in [(0, 0), (1, 3), (2, -1)] {
                    let size = 3 - since / 130;
                    for side in [-1, 1] {
                        c.ellipse((right.0 + side * (far + n * 4)) as f32, (right.1 + 13 - up - since / 90) as f32, size as f32, size as f32 * 0.8, 0xFFF1E0);
                    }
                }
            }
            if since > 420 {
                rising(c, left, since - 420, lasts - meets(deed) - 900, 2, 14, |c, x, y, _| heart(c, x, y, 0));
            }
        }
        _ => rising(c, middle, since, lasts - 500, 6, 52, |c, x, y, n| note(c, x, y, n)),
    }
}

/// Rays that fly apart, and are gone soon.
fn burst(c: &mut Canvas, (x, y): (i32, i32), age: i32, rays: i32, far: i32, colors: &[u32]) {
    if age > 420 {
        return;
    }
    if age < 120 {
        for (dx, dy, w, h) in [(-3, 0, 7, 1), (0, -3, 1, 7), (-1, -1, 3, 3)] {
            c.rect(x + dx, y + dy, w, h, 0xFFFFFF);
        }
    }
    let reach = far as f32 * (1.0 - (1.0 - age as f32 / 420.0).powi(2));
    for n in 0..rays {
        let angle = (n as f32 + 0.5) / rays as f32 * std::f32::consts::TAU;
        let color = colors[n as usize % colors.len()];
        for back in 0..if age < 260 { 3 } else { 1 } {
            let r = reach - back as f32;
            c.set(x + (angle.cos() * r).round() as i32, y + (angle.sin() * r * 0.8).round() as i32, color);
        }
    }
}

/// Small things that float up around a point, a few at the same time.
fn rising(c: &mut Canvas, (x, y): (i32, i32), age: i32, until: i32, count: i32, wide: i32, draw: impl Fn(&mut Canvas, i32, i32, i32)) {
    const LIFE: i32 = 1100;
    for n in 0..count {
        let clock = age - n * LIFE / count;
        if clock < 0 {
            continue;
        }
        let (turn, t) = (clock / LIFE, clock % LIFE);
        // Only what begins before the end, and nothing in its last moments.
        if age - t > until || t > LIFE * 9 / 10 {
            continue;
        }
        let r = hash(n, turn, 577) as i32 & 0xFFFF;
        let swing = ((t as f32 / 190.0 + r as f32).sin() * 1.6).round() as i32;
        draw(c, x + r % wide - wide / 2 + swing, y - 14 - t / 42, n + turn);
    }
}

fn outlined(c: &mut Canvas, x: i32, y: i32, rows: &[&str], ink: impl Fn(char) -> u32) {
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    let (x, y) = (x - w / 2, y - h / 2);
    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        c.stamp(x + dx, y + dy, rows, false, |_, _, _| Some(0x4A2440));
    }
    c.stamp(x, y, rows, false, |l, _, _| Some(ink(l)));
}

fn heart(c: &mut Canvas, x: i32, y: i32, size: u8) {
    let rows: &[&str] = match size {
        0 => &["r.r", "rrr", ".r."],
        1 => &[".r.r.", "rwrrr", "rrrrr", ".rrr.", "..r.."],
        _ => &[".rr.rr.", "rwwrrrr", "rwrrrrr", "rrrrrrd", ".rrrrd.", "..rrd..", "...d..."],
    };
    outlined(c, x, y, rows, |l| match l {
        'w' => 0xFFE3EA,
        'd' => 0xD43F63,
        _ => 0xF7597C,
    });
}

fn star(c: &mut Canvas, x: i32, y: i32, color: u32) {
    outlined(c, x, y, &[".s.", "sss", ".s."], |_| color);
}

fn note(c: &mut Canvas, x: i32, y: i32, n: i32) {
    let color = [0xFFE08A, 0xF7A8C4, 0x9CF0EA][n as usize % 3];
    let rows: &[&str] = if n % 2 == 0 {
        &["..nn", "..n.", "..n.", "nnn.", "nn.."]
    } else {
        &[".nnnn", ".n..n", ".n..n", "nn.nn", "nn.nn"]
    };
    outlined(c, x, y, rows, |_| color);
}

/// The picture for a deed, for the bubble over a pup that asks for it.
pub fn icon(deed: u8) -> &'static [&'static str] {
    match deed {
        HIGH_FIVE => &["..t.t..", ".ttttt.", ".ttttt.", "ttttttt", "ttpppt.", ".tpppt.", "..ttt.."],
        KISS => &[".......", ".rr.rr.", "rrrrrrr", "r.rrr.r", "rr...rr", ".rrrrr.", "..rrr.."],
        HUG => &["tt...kk", "tt...kk", ".trrrk.", "ttrrrkk", "tttrkkk", ".tt.kk.", ".tt.kk."],
        BOOP => &["..kkk..", ".kkkkk.", ".kwkkk.", "..kkk..", "...k...", ".k.k.k.", "..k.k.."],
        PAT => &["...ttt.", "..ttttt", ".o.ttt.", ".......", "..kkk..", ".kkkkk.", ".kkkkk."],
        LEASH => &[".ggg...", "g...g..", "g...g..", ".ggg...", "...g...", "....g.g", ".....g."],
        RIDE => &["...kr..", "...krr.", "...krrr", "...k...", "ttttttt", ".ttttt.", "b.bbb.b"],
        LISTEN => &[".kkkkk.", "kk...kk", "k.....k", "k.....k", "rr...rr", "rr...rr", "rr...rr"],
        CAGE => &["...g...", "..ggg..", ".g.g.g.", "g..g..g", "g..g..g", "g..g..g", "ggggggg"],
        _ => &["...nnnn", "...n..n", "...n..n", "...n..n", ".nnnnnn", "nnnnnn.", ".n..n.."],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_play_begins_and_ends_at_home() {
        let look = Look::default();
        for (deed, it) in DEEDS.iter().enumerate() {
            for (from, to) in [(100, 122), (122, 100), (100, 114), (134, 100)] {
                let a = Actor { look: &look, x: from, sits: false, stays: false };
                let b = Actor { look: &look, x: to, sits: true, stays: false };
                let mut last = [0, 0];
                for age in 0..=it.lasts_ms as i32 {
                    let parts = play(deed as u8, age, [&a, &b]);
                    let shifts = [parts[0].shift, parts[1].shift];
                    if age == 0 || age == it.lasts_ms as i32 {
                        assert_eq!(shifts, [0, 0], "{} at {age}", it.name);
                    }
                    // Nobody jumps, and they never change sides.
                    assert!((shifts[0] - last[0]).abs() <= 4 && (shifts[1] - last[1]).abs() <= 4, "{} at {age}: {last:?} to {shifts:?}", it.name);
                    assert_eq!(from + shifts[0] < to + shifts[1], from < to, "{} at {age}", it.name);
                    assert!((0..=4).contains(&parts[0].lift));
                    last = shifts;
                }
            }
        }
    }

    #[test]
    fn whoever_asks_from_the_right_does_the_same_mirrored() {
        let look = Look::default();
        let (a, b) = (Actor { look: &look, x: 100, sits: false, stays: false }, Actor { look: &look, x: 122, sits: false, stays: false });
        let there = play(KISS, 1100, [&a, &b]);
        let back = play(KISS, 1100, [&b, &a]);
        assert_eq!((there[0].dir, there[1].dir), (Dir::Right, Dir::Left));
        assert_eq!((back[0].dir, back[1].dir), (Dir::Left, Dir::Right));
        assert_eq!(there[0].shift + there[1].shift, -(back[0].shift + back[1].shift));
    }
}
