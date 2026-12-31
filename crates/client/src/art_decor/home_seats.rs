//! What pups sit on and lie in: stools, armchairs, beds and baths.

use super::home::{CREAM, FOAM, GOLD, HONEY, Pen, lit, paint, planks, puff, slab};
use crate::art_props::{
    APRICOT, CORAL, FUR, ICE, LILAC, MINT, PLUM, Sprite, Tones, cap, clouds, pick, roundness, sprite, tube,
};
use crate::canvas::{Canvas, mix};
use pup_shared::map::{hash, noise};
use std::f32::consts::PI;

const PEARL: Tones = [0x8E4A7E, 0xC46E96, 0xEE9DB0, 0xFCCBC6, 0xFFEFE2];

// --- stools ----------------------------------------------------------------------

pub fn stool(look: usize) -> Sprite {
    match look {
        0 => toadstool(),
        1 => stump(),
        2 => cushioned_stool(),
        _ => drum(),
    }
}

fn toadstool() -> Sprite {
    let mut c = Canvas::new(36, 28);
    tube(&mut c, &CREAM, 24, |t| (15.0, 21.0 - t * 7.0, 4.4 - t * 0.8));
    cap(&mut c, 15.0, 14.0, 12.6, 9.6, 2.5, &CORAL, 0xFFE9B8);
    // A small one grows beside it.
    tube(&mut c, &CREAM, 12, |t| (30.0, 21.0 - t * 4.0, 1.4));
    cap(&mut c, 30.0, 17.0, 4.0, 4.2, 1.8, &CORAL, 0xFFE9B8);
    sprite(c, (15, 21), 0.0, 11)
}

/// Somebody very small lives in it.
fn stump() -> Sprite {
    let mut c = Canvas::new(36, 28);
    for x in 1..34 {
        let dx = (x as f32 - 16.5) / 10.5;
        let root = (dx.abs() - 0.8).max(0.0);
        let bump = (x as f32 * 1.1).sin() * 0.8;
        let top = if dx.abs() <= 1.0 { 11.0 } else { 18.0 + root * 5.0 };
        let bottom = 21.6 + (1.0 - dx * dx).max(0.0).sqrt() * 1.6 + bump * 0.4;
        for y in top as i32..=bottom as i32 {
            let bark = noise(x * 3, y / 3, 4, 611) - 0.5;
            let level = 2.3 - dx * 1.2 + bark * 2.4;
            c.set(x, y, pick(&PLUM, level));
        }
    }
    c.ellipse(16.5, 11.0, 10.5, 4.6, PLUM[1]);
    c.ellipse(16.5, 10.6, 9.6, 3.9, FUR[2]);
    c.ellipse(16.2, 10.4, 8.6, 3.2, FUR[3]);
    c.ellipse(15.8, 10.4, 5.4, 2.0, FUR[2]);
    c.ellipse(15.8, 10.4, 4.2, 1.4, FUR[4]);
    c.rect(15, 10, 2, 1, FUR[2]);
    c.line((21, 12), (24, 13), FUR[1]);
    paint(&mut c, (20, 16), &CORAL, &[('k', lit(0xFFE9A0))], &[".33.", "3221", "32k1", "3221", "3221"]);
    paint(&mut c, (9, 16), &GOLD, &[('w', lit(0xFFE9A0))], &["33", "ww", "ww"]);
    paint(
        &mut c,
        (4, 1),
        &MINT,
        &[],
        &["33...33.", "3433343.", ".322221.", "...21...", "...2....", "...2....", "...1...."],
    );
    sprite(c, (16, 22), 0.0, 13)
}

fn cushioned_stool() -> Sprite {
    let mut c = Canvas::new(32, 26);
    for (x, lean) in [(6.0, -1.5), (16.0, 0.0), (25.0, 1.5)] {
        tube(&mut c, &HONEY, 20, |t| (x + lean * t, 13.0 + t * 7.0, 1.7 - t * 0.6));
        c.rect((x + lean) as i32 - 1, 20, 3, 2, HONEY[2]);
    }
    puff(&mut c, (15.5, 10.0), (12.0, 6.4), &LILAC, -0.1);
    for x in 4..28 {
        // A golden fringe along the lower edge.
        let dx = (x as f32 - 15.5) / 12.0;
        let y = (10.5 + (1.0 - dx * dx).max(0.0).sqrt() * 5.6) as i32;
        c.set(x, y, GOLD[3]);
        c.set(x, y + 1, GOLD[if x % 2 == 0 { 2 } else { 0 }]);
        if x % 2 == 0 {
            c.set(x, y + 2, GOLD[1]);
        }
    }
    puff(&mut c, (15.0, 8.0), (10.0, 4.4), &LILAC, 0.5);
    // Drawn in by a button in the middle.
    for (from, to) in [((15, 7), (10, 5)), ((15, 7), (20, 6)), ((15, 7), (11, 10)), ((15, 7), (20, 10))] {
        c.line(from, to, LILAC[2]);
    }
    paint(&mut c, (12, 5), &GOLD, &[], &[".44..3", "434333", ".33..2"]);
    sprite(c, (15, 21), 0.0, 12)
}

fn drum() -> Sprite {
    let mut c = Canvas::new(36, 28);
    for x in 4..=26 {
        let dx = (x as f32 - 15.0) / 11.4;
        let front = ((1.0 - dx * dx).max(0.0).sqrt() * 3.8) as i32;
        for y in 9..=19 {
            c.set(x, y + front, pick(&CORAL, 2.7 - dx * 1.5));
        }
        // Ropes that keep the skin tight.
        let rope = ((x + 1) % 8 - 4).abs() * 2;
        c.set(x, 11 + front + rope, CREAM[3]);
        c.set(x, 12 + front + rope, CORAL[0]);
        for (y, tone) in [(9, 3), (10, 1), (19, 3), (20, 1)] {
            c.set(x, y + front, GOLD[if dx < -0.5 { tone + 1 } else { tone }]);
        }
    }
    c.ellipse(15.0, 9.0, 11.4, 4.4, GOLD[3]);
    c.ellipse(15.0, 9.0, 10.2, 3.6, CREAM[3]);
    c.ellipse(13.0, 8.2, 7.0, 2.2, CREAM[4]);
    // Somebody drummed with a dirty paw.
    paint(&mut c, (12, 6), &CORAL, &[], &[".2.2.2.", "2.....2", "..222..", ".22222."]);
    c.line((25, 21), (31, 11), HONEY[3]);
    c.line((26, 21), (32, 11), HONEY[1]);
    paint(&mut c, (30, 8), &CREAM, &[], &[".43.", "4332", ".21."]);
    sprite(c, (15, 23), 0.0, 12)
}

// --- armchairs ----------------------------------------------------------------------

pub fn armchair(look: usize) -> Sprite {
    match look {
        0 => wing_chair(),
        1 => flower_chair(),
        2 => hugging_chair(),
        _ => wicker_chair(),
    }
}

fn wing_chair() -> Sprite {
    let mut c = Canvas::new(48, 48);
    for x in [6, 38] {
        c.rect(x, 39, 3, 4, HONEY[1]);
        c.rect(x, 39, 1, 4, HONEY[3]);
    }
    let buttons = [(16, 13), (24, 12), (31, 13), (20, 18), (28, 18), (16, 23), (24, 23), (31, 23)];
    for y in 3..34i32 {
        for x in 7..=40i32 {
            let dx = (x as f32 - 23.5) / 16.5;
            let top = 4.0 + dx.powi(4) * 7.0 + (dx * 9.0).cos() * 0.6;
            if (y as f32) < top {
                continue;
            }
            let mut level = 2.9 - dx * 0.9 - (y as f32 - 4.0) / 26.0;
            if (y as f32) < top + 1.5 {
                level += 1.0;
            }
            // Folds run from button to button.
            let near = buttons.iter().map(|b| (x - b.0).abs() + (y - b.1).abs()).min().unwrap_or(9);
            if near == 0 {
                level = 0.0;
            } else if near == 3 && (x + y) % 2 == 0 {
                level += 0.9;
            } else if near == 1 {
                level -= 0.9;
            }
            c.set(x, y, pick(&MINT, level));
        }
    }
    // Grandmother's lace.
    paint(
        &mut c,
        (15, 4),
        &CREAM,
        &[],
        &[
            "...43333333334...",
            "44443333333344433",
            "43434343434343433",
            "34343434343434342",
            ".333.333.333.333.",
            "..3...3...3...3..",
        ],
    );
    // The seat, and the front below it.
    c.rect(11, 33, 26, 7, MINT[1]);
    c.rect(11, 38, 26, 2, MINT[0]);
    for y in 25..=34 {
        for x in 10..=37 {
            let dx = (x as f32 - 23.5) / 14.0;
            let level = if y > 31 { 1.8 } else { 3.7 - (y as f32 - 25.0) * 0.1 } - dx * 0.5;
            c.set(x, y, pick(&MINT, level));
        }
    }
    c.rect(11, 32, 26, 1, MINT[4]);
    c.rect(11, 35, 26, 1, MINT[0]);
    // Arms that end in a roll.
    for (x, lift) in [(7.0, 0.5), (40.0, -0.4)] {
        for y in 20..40 {
            for px in x as i32 - 4..=x as i32 + 4 {
                let dx = (px as f32 - x) / 5.0;
                let level = if y < 26 { 3.8 } else { 2.2 } - dx * 0.9 + lift;
                if y > 20 || dx.abs() < 0.7 {
                    c.set(px, y, pick(&MINT, level));
                }
            }
        }
        puff(&mut c, (x, 28.0), (4.6, 4.6), &MINT, lift);
        let x = x as i32;
        paint(&mut c, (x - 2, 26), &MINT, &[], &[".111.", "1...1", "1.1.1", "1..11", ".1..."]);
    }
    sprite(c, (23, 42), 0.0, 18)
}

/// One petal from `base` to the tip, `angle` from upright.
fn petal(c: &mut Canvas, base: (f32, f32), angle: f32, long: f32, half: f32, tones: &Tones, lift: f32) {
    let (ax, ay) = (angle.sin(), -angle.cos());
    let reach = long as i32 + 2;
    for y in base.1 as i32 - reach..=base.1 as i32 + reach {
        for x in base.0 as i32 - reach..=base.0 as i32 + reach {
            let (dx, dy) = (x as f32 - base.0, y as f32 - base.1);
            let (along, across) = ((dx * ax + dy * ay) / long, (-dx * ay + dy * ax) / half);
            if !(0.0..=1.0).contains(&along) {
                continue;
            }
            let wide = (along.powf(0.8) * PI).sin().max(0.0).powf(0.7);
            if across.abs() > wide {
                continue;
            }
            let rim = wide - across.abs() < 0.16 || along > 0.93;
            let vein = across.abs() < 0.1 && along < 0.8;
            let light = -(ax * across * 0.6) + along * 1.9 - (dx / long) * 0.7;
            let level = 1.5 + light + lift + rim as i32 as f32 * 0.9 - vein as i32 as f32;
            c.set(x, y, pick(tones, level));
        }
    }
}

fn flower_chair() -> Sprite {
    let mut c = Canvas::new(56, 50);
    let foot = (27, 44);
    // Leaves on the ground and a short stem.
    for side in [-1.0f32, 1.0] {
        tube(&mut c, &MINT, 40, |t| (27.0 + side * (3.0 + t * 14.0), 42.0 - (t * PI).sin() * 5.0, 2.6 - t * 2.0));
    }
    tube(&mut c, &MINT, 20, |t| (27.0, 44.0 - t * 10.0, 4.4));
    let base = (27.0, 32.0);
    for (angle, long, lift) in
        [(-1.35, 23.0, -0.3), (1.35, 23.0, -0.9), (-0.72, 26.0, 0.0), (0.72, 26.0, -0.5), (0.0, 28.0, 0.3)]
    {
        petal(&mut c, base, angle, long + 1.0, 9.8, &[LILAC[0]; 5], 0.0);
        petal(&mut c, base, angle, long, 8.8, &LILAC, lift);
    }
    // The seat is the heart of the flower, soft with pollen.
    puff(&mut c, (27.0, 32.0), (13.5, 6.4), &APRICOT, 0.0);
    for n in 0..34 {
        let (x, y) = (15 + hash(n, 1, 612) as i32 % 25, 27 + hash(n, 2, 612) as i32 % 9);
        if c.get(x, y) & 0xFF_FFFF == APRICOT[3] || c.get(x, y) & 0xFF_FFFF == APRICOT[2] {
            c.set(x, y, APRICOT[if n % 3 == 0 { 1 } else { 4 }]);
        }
    }
    // Two petals hang over the front.
    for (angle, long) in [(PI - 0.95, 15.0), (PI + 0.95, 15.0), (PI, 10.0)] {
        petal(&mut c, (27.0, 32.0), angle, long + 1.0, 7.6, &[LILAC[0]; 5], 0.0);
        petal(&mut c, (27.0, 32.0), angle, long, 6.6, &LILAC, -0.4);
    }
    puff(&mut c, (27.0, 31.0), (12.0, 4.8), &APRICOT, 0.4);
    for n in 0..26 {
        let (x, y) = (17 + hash(n, 1, 613) as i32 % 21, 27 + hash(n, 2, 613) as i32 % 8);
        if c.get(x, y) & 0xFF_FFFF == APRICOT[3] {
            c.set(x, y, APRICOT[if n % 3 == 0 { 2 } else { 4 }]);
        }
    }
    sprite(c, foot, 0.0, 17)
}

/// It holds whoever sits in it.
fn hugging_chair() -> Sprite {
    let mut c = Canvas::new(50, 50);
    for (x, lift) in [(11.0, 0.3), (38.0, -0.3)] {
        puff(&mut c, (x, 8.0), (5.6, 5.6), &FUR, lift);
        puff(&mut c, (x + 0.5, 9.0), (3.0, 3.2), &CORAL, 0.2);
    }
    // The back is its sleeping face.
    puff(&mut c, (24.5, 19.0), (17.5, 15.0), &FUR, 0.2);
    puff(&mut c, (24.5, 25.0), (7.4, 5.4), &FUR, 1.5);
    paint(
        &mut c,
        (21, 21),
        &PLUM,
        &[('n', 0x4A2A44)],
        &["..nnnn..", "..n2nn..", "...nn...", "...n....", ".n.nn.n.", "..n..n.."],
    );
    for x in [12, 31] {
        paint(&mut c, (x, 17), &PLUM, &[], &["1.....1", ".1...1.", "..111.."]);
    }
    for x in [10.5, 38.0] {
        c.ellipse(x, 23.5, 2.6, 1.6, 0xF08E86);
    }
    // Its belly is the seat.
    puff(&mut c, (24.5, 35.0), (17.0, 9.0), &FUR, -0.5);
    puff(&mut c, (24.5, 33.0), (13.0, 6.0), &FUR, 1.2);
    for (side, lift) in [(-1.0f32, 0.4), (1.0, -0.5)] {
        let x = |t: f32| 24.5 + side * (15.0 + (t * PI).sin() * 4.0);
        for n in 0..=24 {
            let t = n as f32 / 24.0;
            puff(&mut c, (x(t), 24.0 + t * 9.0), (4.6, 4.6), &FUR, lift);
        }
        // Paws with pads.
        let px = 24.5 + side * 15.5;
        puff(&mut c, (px, 35.0), (5.4, 5.0), &FUR, lift + 0.4);
        puff(&mut c, (24.5 + side * 9.5, 41.0), (6.0, 5.0), &FUR, lift + 0.6);
        paint(
            &mut c,
            ((24.5 + side * 9.5) as i32 - 3, 38),
            &CORAL,
            &[],
            &["2.2.2.2", ".......", "..222..", ".22222.", "..222.."],
        );
    }
    sprite(c, (24, 45), 0.0, 18)
}

fn wicker_chair() -> Sprite {
    let mut c = Canvas::new(52, 58);
    let (cx, cy) = (25.5, 24.0);
    // The fan of the back.
    for y in 2..42 {
        for x in 1..51 {
            let (dx, dy) = ((x as f32 - cx) / 21.5, (y as f32 - cy) / 20.5);
            let low = (y - 28).max(0) as f32 / 14.0;
            let d = (dx * dx + dy * dy).sqrt().max(dx.abs() / (1.0 - low * 0.42));
            if d > 1.0 {
                continue;
            }
            // Strands go over and under each other. The hollow of the back
            // catches the light on its right.
            let (across, down) = (x % 4, y % 3);
            let over = (x / 4 + y / 3) % 2 == 0;
            let strand = if over { [3.3, 2.5, 1.3][down as usize] } else { [0.9, 2.2, 2.6, 1.2][across as usize] };
            let level = match d {
                d if d > 0.86 => 2.9 - dx - dy * 0.7 + if (x + y * 2) % 5 < 3 { 0.6 } else { -0.6 },
                d if d > 0.80 => 0.4,
                _ => strand + dx * 0.5 - (d - 0.55).max(0.0) * 3.0 + dy * 0.4,
            };
            c.set(x, y, pick(&HONEY, level));
        }
    }
    // The base is laced in the middle.
    for y in 38..=52 {
        let t = (y - 38) as f32 / 14.0;
        let half = 15.0 - (t * PI).sin() * 5.5;
        for x in (cx - half) as i32..=(cx + half) as i32 {
            let dx = (x as f32 - cx) / half;
            let front = ((1.0 - dx * dx).max(0.0).sqrt() * 2.0) as i32;
            let weave = (x + (y / 2) * 2) % 4 < 2;
            let band = (6..=8).contains(&(y - 38));
            let level = if band {
                3.6
            } else if weave {
                2.6
            } else {
                1.5
            } - dx * 0.9;
            c.set(x, y + front - 1, pick(&HONEY, level));
        }
    }
    puff(&mut c, (25.5, 38.0), (16.5, 5.6), &HONEY, -0.6);
    puff(&mut c, (25.5, 35.6), (14.5, 5.4), &MINT, 0.2);
    for x in 12..40 {
        let dx = (x as f32 - 25.5) / 14.5;
        let y = (35.8 + (1.0 - dx * dx).max(0.0).sqrt() * 4.4) as i32;
        c.set(x, y, MINT[4]);
        c.set(x, y + 1, MINT[1]);
    }
    paint(&mut c, (22, 33), &MINT, &[], &[".4.4.4.", "4.....4", "..444..", ".44444."]);
    // Something green has moved in.
    for (x, y) in [(7, 12), (4, 18), (5, 25), (11, 7), (8, 31), (17, 4), (43, 13), (46, 19)] {
        paint(&mut c, (x - 2, y - 1), &MINT, &[], &[".33.", "3421", ".21."]);
    }
    for (x, y) in [(6, 15), (14, 6), (45, 16)] {
        paint(&mut c, (x - 1, y - 1), &CREAM, &[('y', lit(0xFFD257))], &[".4.", "4y3", ".3."]);
    }
    sprite(c, (25, 52), 0.0, 16)
}

// --- beds ---------------------------------------------------------------------------

pub fn bed(look: usize) -> Sprite {
    match look {
        0 => patchwork_bed(),
        1 => moon_bed(),
        2 => curtain_bed(),
        _ => boat_bed(),
    }
}

fn pillow(c: &mut Canvas, at: (f32, f32), size: (f32, f32), tones: &Tones) {
    puff(c, at, size, tones, 0.5);
    let (x, y) = (at.0 as i32, at.1 as i32);
    let (w, h) = (size.0 as i32, size.1 as i32);
    // The corners stand out a little.
    for (dx, dy, tone) in [(-w, -h + 1, 3), (w, -h + 1, 2), (-w, h - 1, 2), (w, h - 1, 1)] {
        c.set(x + dx, y + dy, tones[tone]);
        c.set(x + dx - dx.signum(), y + dy, tones[tone]);
        c.set(x + dx - dx.signum() * 2, y + dy, tones[tone]);
    }
    c.line((x - w / 3, y + 1), (x + w / 3, y + 1), tones[2]);
}

fn patchwork_bed() -> Sprite {
    let mut c = Canvas::new(48, 66);
    for x in 5..=42 {
        let dx = (x as f32 - 23.5) / 19.0;
        let top = 5 + (dx * dx * 7.0) as i32;
        planks(&mut c, (x, top), (1, 32 - top), &HONEY, 2, 9);
        let seam = (x - 5) % 7 == 6;
        for y in top..32 {
            let level = if y < top + 2 {
                4
            } else if y == top + 2 || seam {
                1
            } else {
                2 + (hash(x / 2, y / 7, 614) % 4 == 0) as usize
            };
            c.set(x, y, HONEY[level]);
        }
    }
    // A moon is sawn out of the headboard.
    paint(&mut c, (20, 8), &PLUM, &[], &["..000..", ".00....", "00.....", "00.....", ".00..0.", "..000.."]);
    for x in [2, 41] {
        slab(&mut c, (x, 11), (4, 46), &HONEY, 2);
        puff(&mut c, (x as f32 + 1.5, 9.0), (2.6, 2.6), &GOLD, 0.0);
    }
    c.rect(6, 30, 36, 26, CREAM[2]);
    pillow(&mut c, (15.0, 27.0), (8.5, 5.0), &CREAM);
    pillow(&mut c, (32.0, 27.5), (8.5, 5.0), &CREAM);
    // The folded sheet with its lace.
    c.rect(5, 33, 37, 4, CREAM[4]);
    c.rect(36, 33, 6, 4, CREAM[3]);
    for x in 5..42 {
        c.set(x, 36, CREAM[if x % 3 == 0 { 2 } else { 4 }]);
    }
    let cloth = [&CORAL, &APRICOT, &LILAC, &MINT, &CREAM, &ICE];
    for y in 37..53 {
        for x in 4..=43 {
            let dx = (x as f32 - 23.5) / 20.0;
            let (px, py) = ((x - 4) / 6, (y - 37) / 5);
            let tones = cloth[(px * 2 + py * 3 + px * py) as usize % 6];
            let stitch = (x - 4) % 6 == 5 || (y - 37) % 5 == 4;
            // It hangs down on both sides.
            let side = if dx < -0.85 {
                0.6
            } else if dx > 0.8 {
                -1.2
            } else {
                0.0
            };
            let pattern = match (px + py * 2) % 4 {
                0 => ((x - 4) % 6 == 2 && (y - 37) % 5 == 1) as i32 as f32,
                1 => ((x + y) % 3 == 0) as i32 as f32 * 0.8,
                _ => 0.0,
            };
            c.set(x, y, pick(tones, 2.6 + side + pattern - stitch as i32 as f32));
        }
    }
    // The foot of the bed.
    for x in 5..=42 {
        let dx = (x as f32 - 23.5) / 19.0;
        let top = 50 + (dx * dx * 2.5) as i32;
        for y in top..60 {
            let level = if y < top + 2 {
                4
            } else if y == top + 2 || (x - 5) % 7 == 6 {
                1
            } else {
                2 + (hash(x / 2, y / 5, 615) % 4 == 0) as usize
            };
            c.set(x, y, HONEY[level]);
        }
    }
    paint(&mut c, (20, 53), &HONEY, &[], &[".0.0.0.", "0.....0", "..000..", ".00000."]);
    for x in [2, 41] {
        slab(&mut c, (x, 49), (4, 13), &HONEY, 2);
        puff(&mut c, (x as f32 + 1.5, 47.0), (2.6, 2.6), &GOLD, 0.0);
    }
    sprite(c, (23, 61), 0.0, 21)
}

const MOONLIGHT: Tones = [0xD79A6A, 0xF0C07C, 0xFBDD98, 0xFFF0BE, 0xFFFBE4];

/// The moon has a nightcap on and shares its blanket.
fn moon_bed() -> Sprite {
    let mut c = Canvas::new(80, 56);
    let (cx, floor) = (39.0, 48.0);
    for (x, r) in [(23.0, 4.5), (55.0, 4.5), (17.0, 3.5), (61.0, 3.5), (30.0, 4.0), (48.0, 4.0)] {
        clouds(&mut c, &[(x, floor - r + 1.0, r)], &FOAM, x as u32);
    }
    for y in 4..48 {
        for x in 0..80 {
            let (dx, dy) = ((x as f32 - cx) / 34.0, (y as f32 - 12.0) / 34.0);
            let (hx, hy) = ((x as f32 - cx) / 29.0, (y as f32 - 2.0) / 27.0);
            // The horns end in a point.
            let tip = y < 12 && (x as f32 - cx).abs() < 27.0 + (12 - y) as f32 * 0.7;
            if dx * dx + dy * dy < 0.999 && hx * hx + hy * hy > 1.0 && !tip {
                let level = 3.9 - dy * 2.3 - dx * 0.8 - (noise(x, y, 6, 616) > 0.64) as i32 as f32;
                c.glow(x, y, pick(&MOONLIGHT, level));
            }
        }
    }
    // Its sleeping face in the left horn.
    paint(
        &mut c,
        (9, 25),
        &MOONLIGHT,
        &[('e', 0x8A4E62), ('r', 0xF7A08E)],
        &["e...e", ".eee.", ".....", "rr...", "rr...", "...ee", "...e."],
    );
    // Pillow and blanket lie in the bow.
    pillow(&mut c, (24.0, 21.5), (8.0, 5.0), &CREAM);
    for x in 19..=61 {
        let dx = (x as f32 - cx) / 22.0;
        // It lies over the pillow, and slides down at the other end.
        let back = 22 + if x < 30 { (30 - x) / 2 } else { ((x - 53) * (x - 53).max(0)) / 6 };
        let front = 38.0 - dx * dx * 7.0 + (x as f32 * 0.75).sin().abs() * 1.8;
        for y in back..=front as i32 {
            let fold = (x as f32 * 0.42 + y as f32 * 0.1).sin() * if y > 30 { 0.6 } else { 0.35 };
            let hem = y as f32 > front - 2.0;
            let turned = x < 30 && y < back + 3;
            let level = if y < 30 { 3.0 } else { 2.1 } - dx * 0.4 + fold;
            let color = if turned || hem { CREAM[if hem && x % 2 == 0 { 3 } else { 4 }] } else { pick(&LILAC, level) };
            c.set(x, y, color);
        }
    }
    for (x, y) in [(33, 34), (45, 35), (52, 25), (26, 29), (55, 31), (40, 26)] {
        paint(&mut c, (x - 1, y - 1), &GOLD, &[], &[".4.", "434", ".3."]);
    }
    // The nightcap on one horn, a star on a thread at the other.
    tube(&mut c, &CORAL, 40, |t| {
        (7.0 - (t * PI).sin() * 3.0 + t * 8.0, 13.0 - t * 5.0 - (t * PI).sin() * 4.0, 4.4 - t * 3.2)
    });
    for x in 3..12 {
        c.set(x, 14 + (x > 8) as i32, CREAM[4]);
        c.set(x, 15 + (x > 8) as i32, CREAM[2]);
    }
    puff(&mut c, (16.0, 9.5), (2.4, 2.4), &CREAM, 0.6);
    c.line((70, 14), (70, 23), GOLD[2]);
    star(&mut c, (70.0, 27.0), 4.6, &MOONLIGHT);
    sprite(c, (39, 48), 0.0, 24)
}

/// A star with five points that shines.
pub(super) fn star(c: &mut Canvas, (x, y): (f32, f32), r: f32, tones: &Tones) {
    for py in (y - r) as i32 - 1..=(y + r) as i32 + 1 {
        for px in (x - r) as i32 - 1..=(x + r) as i32 + 1 {
            let (dx, dy) = (px as f32 - x, py as f32 - y);
            // Every fifth of the star is the same, measured from its point.
            let turn = (dx.atan2(-dy) / (PI * 0.4)).rem_euclid(1.0);
            let off = (turn - (turn > 0.5) as i32 as f32).abs() * 2.0;
            let far = (dx * dx + dy * dy).sqrt() / r;
            if far <= 1.0 - off * 0.5 {
                c.glow(px, py, pick(tones, 4.4 - far * 1.6 - (dx + dy) / r * 1.1));
            }
        }
    }
}

fn curtain_bed() -> Sprite {
    let mut c = Canvas::new(62, 82);
    let cx = 30.5;
    // Night behind the curtains.
    for y in 12..56 {
        let half = ((y - 10) as f32 * 0.9).min(20.0);
        for x in (cx - half) as i32..=(cx + half) as i32 {
            let star = hash(x, y, 617) % 47 == 0;
            let color = mix(0x2E2A66, MINT[0], (y - 12) * 6);
            if star { c.glow(x, y, 0xEFFFF4) } else { c.set(x, y, color) }
        }
    }
    c.rect(9, 50, 43, 22, CREAM[2]);
    pillow(&mut c, (21.0, 48.5), (9.0, 5.2), &CREAM);
    pillow(&mut c, (40.0, 49.0), (9.0, 5.2), &CREAM);
    c.rect(9, 54, 43, 4, CREAM[4]);
    c.rect(44, 54, 8, 4, CREAM[3]);
    c.rect(9, 57, 43, 1, CREAM[2]);
    for y in 58..73i32 {
        for x in 8..=52i32 {
            let dx = (x as f32 - cx) / 22.0;
            let quilted = (x + y).rem_euclid(8) == 0 || (x - y).rem_euclid(8) == 0;
            let level = 3.0 - dx * 0.9 - (y - 58) as f32 * 0.04 - quilted as i32 as f32;
            c.set(x, y, pick(&MINT, level));
        }
    }
    for (x, y) in [(14, 62), (22, 66), (30, 62), (38, 66), (46, 62), (14, 70), (46, 70)] {
        paint(&mut c, (x - 1, y - 1), &CREAM, &[('y', GOLD[2])], &[".4.", "4y4", ".4."]);
    }
    // A low shell at the foot.
    for x in 7..=53 {
        let dx = (x as f32 - cx) / 23.0;
        let top = 70 + (dx * dx * 5.0) as i32 - ((x as f32 * 0.42).sin().abs() * 1.6) as i32;
        for y in top..77 {
            let rib = (x as f32 * 0.42).sin().abs() < 0.25;
            let level = if y < top + 2 { 4.0 } else { 3.2 - dx * 0.8 } - rib as i32 as f32;
            c.set(x, y, pick(&PEARL, level));
        }
    }
    // Curtains fall from a golden ring and are tied beside the pillows.
    for (side, lift) in [(-1.0f32, 0.5), (1.0, -0.4)] {
        let mut fall = |from: f32, to: f32, a: (f32, f32), b: (f32, f32)| {
            for y in from as i32..=to as i32 {
                let t = (y as f32 - from) / (to - from);
                let (inner, outer) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t.powf(0.7));
                for n in inner as i32..=outer as i32 {
                    let fold = ((n as f32 - inner) / (outer - inner + 1.0) * PI * 3.0).sin();
                    let x = (cx + side * n as f32) as i32;
                    c.set(x, y, pick(&MINT, 3.0 + fold * 1.3 + lift));
                }
            }
        };
        fall(9.0, 48.0, (0.0, 6.0), (20.0, 26.0));
        fall(49.0, 75.0, (20.0, 26.0), (20.0, 28.0));
        let x = (cx + side * 23.0) as i32;
        paint(&mut c, (x - 4, 46), &CORAL, &[], &["33..32.", ".433321", "33.2.21", "...2...", "..3.2.."]);
    }
    c.ellipse(30.5, 9.0, 7.4, 2.6, GOLD[2]);
    c.rect(24, 8, 14, 1, GOLD[4]);
    paint(&mut c, (27, 2), &GOLD, &[], &["...33...", "...43...", "3.4432.2", "34443321", ".322221."]);
    sprite(c, (30, 76), 0.0, 24)
}

/// Its blanket is a piece of the lake.
fn boat_bed() -> Sprite {
    let mut c = Canvas::new(84, 66);
    let cx = 41.0;
    let along = |x: i32| (x as f32 - cx) / 36.0;
    // Mast and lantern.
    tube(&mut c, &HONEY, 90, |t| (11.0 - t * 2.0, 40.0 - t * 33.0, 1.4));
    for (x, back, front) in (5..=77).map(|x| {
        let d = along(x);
        (x, 33.0 - d.powi(4) * 13.0, 45.0 - d.abs().powf(2.4) * 21.0)
    }) {
        let d = along(x);
        // The far side of the hull, then the inside.
        for y in back as i32 - 3..front as i32 {
            let level = if y < back as i32 { 3 } else { 0 };
            c.set(x, y, if y == back as i32 - 3 { HONEY[4] } else { HONEY[level] });
        }
        let bottom = 59.9 - d.abs().powf(3.0) * 25.0;
        for y in front as i32..=bottom as i32 {
            let strake = (y as f32 - front) / (bottom - front + 1.0) * 3.0;
            let seam = strake.fract() < 0.2 && strake > 0.9;
            let tones = [&CORAL, &CREAM, &CORAL][(strake as usize).min(2)];
            let level = 2.9 - d * 0.7 - strake * 0.35 - seam as i32 as f32;
            c.set(x, y, pick(tones, level));
        }
    }
    pillow(&mut c, (62.0, 33.0), (8.0, 5.0), &CREAM);
    for x in [59, 63] {
        c.line((x, 30), (x + 1, 36), CORAL[2]);
    }
    for x in 14..=60 {
        let d = along(x);
        let wave = (x as f32 * 0.55).sin();
        let rim = 45.0 - d.abs().powf(2.4) * 21.0;
        // Its corners are round, and it is turned back in front of the pillow.
        let corner = (17 - x).max(x - 57).max(0);
        let (back, front) = (31.0 - d.powi(4) * 12.0, rim + 4.0 + wave * 1.4 - (corner * corner) as f32 * 0.5);
        for y in back as i32..=front as i32 {
            let hem = y as f32 > front - 2.0;
            let sheet = x > 54;
            let crest = (y as f32 + (x as f32 * 0.55 + (y / 5) as f32 * 2.0).sin() * 1.3) as i32 % 5 == 0;
            // It is darker where it hangs over the side of the boat.
            let hangs = (y as f32 > rim) as i32 as f32;
            let fold = (x as f32 * 0.36 + y as f32 * 0.12).sin() * 0.45;
            let level = 2.9 - d * 0.5 + fold - hangs * 0.9;
            let color = if hem || x == 14 {
                FOAM[3]
            } else if sheet {
                CREAM[if x == 55 {
                    1
                } else if (x + y / 3) % 4 == 0 {
                    3
                } else {
                    4
                }]
            } else if crest {
                ICE[4 - hangs as usize]
            } else {
                pick(&ICE, level)
            };
            c.set(x, y, color);
        }
    }
    // A fish of cloth jumps out of it.
    paint(
        &mut c,
        (20, 38),
        &CORAL,
        &[('e', PLUM[0])],
        &["..333...3", ".3e333.33", "33333332.", ".2222..22", "..22....2"],
    );
    // The rim on top of the near side, where nothing hangs over it.
    for x in 5..=77 {
        if !(14..=60).contains(&x) {
            let y = 45 - (along(x).abs().powf(2.4) * 21.0) as i32;
            c.set(x, y - 1, HONEY[4]);
            c.set(x, y, HONEY[3]);
            c.set(x, y + 1, HONEY[1]);
        }
    }
    for x in [22, 56] {
        slab(&mut c, (x, 57), (6, 5), &HONEY, 1);
    }
    paint(&mut c, (10, 5), &CORAL, &[], &["3333332.", "33333222", "2222221."]);
    c.line((9, 14), (4, 16), HONEY[2]);
    paint(
        &mut c,
        (2, 17),
        &GOLD,
        &[('l', lit(0xFFF4C8)), ('m', lit(0xFFD27A))],
        &[".21.", "2331", "1lm1", "1ll1", "1ml1", "2331"],
    );
    sprite(c, (41, 60), 0.0, 28)
}

// --- baths --------------------------------------------------------------------------

pub fn bath(look: usize) -> Sprite {
    if look == 0 { paw_bath() } else { shell_bath() }
}

const DUCK: [&str; 8] =
    ["..444...", ".4e443..", "bb4433..", "..433..3", ".4433333", ".4333332", "..33322.", "........"];

fn duck(c: &mut Canvas, at: (i32, i32)) {
    const DOWN: Tones = [0xC97A2E, 0xE8A33C, 0xF9C846, 0xFFDF6A, 0xFFF1A6];
    paint(c, at, &DOWN, &[('e', 0x3B2147), ('b', 0xEE7A3E)], &DUCK);
}

/// Bathwater between two ellipses, with foam piled up on it.
fn water(c: &mut Canvas, (x, y): (f32, f32), (rx, ry): (f32, f32), foam: &[(f32, f32, f32)]) {
    c.ellipse(x, y, rx, ry, 0x5BB0CC);
    c.ellipse(x, y + 1.0, rx - 1.0, ry - 1.0, 0x86D6E0);
    clouds(c, foam, &FOAM, 618);
}

/// It stands on golden paws.
fn paw_bath() -> Sprite {
    let mut c = Canvas::new(66, 52);
    let cx = 31.5;
    for x in [13.0, 49.0] {
        puff(&mut c, (x, 42.5), (4.6, 3.6), &GOLD, 0.2);
        for dx in [-2, 1] {
            c.rect(x as i32 + dx, 43, 1, 3, GOLD[0]);
        }
    }
    // The right end rises, to lean on.
    let rise = |x: i32| ((x as f32 - 44.0).max(0.0) / 13.0).powi(2) * 8.0;
    for x in 5..=58 {
        let d = (x as f32 - cx) / 27.0;
        let half = (1.0 - d * d).max(0.0).sqrt();
        let (rim, bottom) = (24.0 + half * 8.4 - rise(x), 26.0 + half.powf(0.7) * 17.0);
        for y in rim as i32..=bottom as i32 {
            let level = 2.9 - d * 1.3 - (y as f32 - rim) * 0.09;
            c.set(x, y, pick(&CORAL, level));
        }
    }
    for (grow, tone) in [(27.0, 4), (24.5, 1)] {
        for x in 5..=58 {
            let d = (x as f32 - cx) / grow;
            if d.abs() > 1.0 {
                continue;
            }
            let half = (1.0 - d * d).sqrt() * grow * 0.31;
            for y in (24.0 - half - rise(x)) as i32..=(24.0 + half - rise(x)) as i32 {
                c.set(x, y, CREAM[tone]);
            }
        }
    }
    let foam = [
        (45.0, 18.0, 5.0),
        (37.0, 17.0, 4.0),
        (26.0, 18.0, 3.4),
        (17.0, 21.0, 4.0),
        (49.0, 23.0, 5.0),
        (12.0, 25.0, 3.6),
        (43.0, 27.0, 4.6),
        (21.0, 27.5, 4.0),
        (32.0, 28.0, 4.0),
        (37.0, 28.5, 3.4),
        (27.0, 28.8, 3.2),
    ];
    water(&mut c, (30.5, 23.5), (22.5, 6.6), &foam);
    // Suds run over the rim.
    puff(&mut c, (40.0, 33.0), (2.6, 3.4), &FOAM, 0.3);
    puff(&mut c, (24.0, 32.5), (2.0, 2.4), &FOAM, 0.3);
    duck(&mut c, (11, 14));
    // The tap, with a drop that is never in a hurry.
    paint(
        &mut c,
        (2, 9),
        &GOLD,
        &[('d', 0x86D6E0)],
        &[
            "..343..", ".34321.", ".3...31", ".3....2", ".3.....", ".3...d.", ".3.....", ".32....", ".32....",
            ".32....", ".321...", ".321...", ".321...",
        ],
    );
    // Fish go round the outside.
    for x in [17, 30, 43] {
        paint(&mut c, (x, 37), &CORAL, &[], &[".44..4", "444444", ".44..4"]);
    }
    sprite(c, (31, 45), 0.0, 24)
}

fn shell_bath() -> Sprite {
    let mut c = Canvas::new(72, 66);
    let (cx, cy) = (35.0, 44.0);
    // Half of the shell stands up like the back of a chair.
    for y in 2..46 {
        for x in 2..69 {
            let (dx, dy) = (x as f32 - cx, (cy - y as f32) * 0.98);
            let angle = dx.atan2(dy);
            let rib = angle * 5.6;
            let d = (dx * dx + dy * dy).sqrt() / (36.0 + (rib.cos().abs() - 0.6) * 3.4 - angle.abs() * 4.6);
            if d > 1.0 || angle.abs() > 1.72 {
                continue;
            }
            let groove = rib.cos().abs() < 0.3;
            let band = (d * 9.0) as i32 % 3 == 0;
            let level = 1.0 + d * 2.6 - angle * 0.5 - groove as i32 as f32 * 1.1 + band as i32 as f32 * 0.5;
            c.set(x, y, pick(&PEARL, level));
        }
    }
    for x in 4..=66 {
        let d = (x as f32 - cx) / 31.0;
        let half = (1.0 - d * d).max(0.0).sqrt();
        let rib = (d * 10.0).cos().abs();
        let (rim, bottom) = (43.0 + half * 8.6 - (rib * 1.6), 44.0 + half.powf(0.6) * 14.9);
        for y in rim as i32..=bottom as i32 {
            let level = 3.4 - d * 0.9 - (y as f32 - rim) * 0.17 - (rib < 0.3) as i32 as f32
                + (y < rim as i32 + 2) as i32 as f32;
            c.set(x, y, pick(&PEARL, level));
        }
    }
    let foam = [
        (49.0, 38.0, 5.4),
        (20.0, 38.0, 4.6),
        (35.0, 37.0, 4.4),
        (28.0, 37.0, 3.4),
        (42.0, 37.5, 4.0),
        (12.0, 43.0, 4.4),
        (57.0, 43.0, 5.0),
        (49.0, 46.5, 4.6),
        (20.0, 47.0, 4.4),
        (28.0, 48.0, 3.8),
        (35.0, 48.4, 4.0),
        (42.0, 48.0, 3.8),
    ];
    water(&mut c, (35.0, 43.0), (27.5, 7.0), &foam);
    duck(&mut c, (47, 32));
    // The pearl that lived here first.
    for y in 34..44 {
        for x in 10..21 {
            let (dx, dy) = ((x as f32 - 15.0) / 4.0, (y as f32 - 38.5) / 4.0);
            if dx * dx + dy * dy <= 1.0 {
                c.glow(x, y, pick(&[0xC9A9E6, 0xE6C6EC, 0xFCE3E2, 0xFFF4EC, 0xFFFFFF], roundness(dx, dy) + 0.4));
            }
        }
    }
    sprite(c, (35, 59), 0.0, 25)
}

/// Bubbles leave the foam, and burst.
pub fn draw_bubbles(pen: &mut Pen, look: usize, clock: u32) {
    const LIFE: i32 = 3400;
    let up = if look == 0 { 20 } else { 14 };
    for n in 0..5 {
        let now = clock as i32 + n * LIFE / 5;
        let (age, r) = (now % LIFE, hash(n, now / LIFE, 619) as i32 & 0xFFFF);
        let t = age as f32 / LIFE as f32;
        let x = r % 45 - 22 + ((t * 9.0 + n as f32).sin() * 2.0) as i32;
        let y = up + (t * 26.0) as i32;
        if t > 0.94 {
            for (dx, dy) in [(-2, 0), (2, 0), (0, 2), (0, -2)] {
                pen.blend(x + dx, y + dy, 0xFFFFFF, 170);
            }
            continue;
        }
        let big = r / 64 % 2 == 0;
        for (dx, dy) in if big {
            [(-1, 0), (0, -1), (2, 0), (0, 2), (1, 2), (1, -1), (-1, 1), (2, 1)].as_slice()
        } else {
            &[(0, 0), (1, 1), (0, 1), (1, 0)]
        } {
            pen.blend(x + dx, y + dy, [0xFFFFFF, 0xF7C6E4, 0xBDF2FF][(dx + dy).rem_euclid(3) as usize], 150);
        }
        pen.blend(x, y + 1, 0xFFFFFF, 230);
    }
}
