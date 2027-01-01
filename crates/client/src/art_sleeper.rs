//! The giant pup that sleeps by the lake, with a garden on its back. It is one
//! picture as long as nobody touches it, and has a few more for what moves when
//! it is scratched.

use crate::art_props::{CORAL, FUR, MINT, PLUM, Sprite, pick, roundness, sprite, tube};
use crate::canvas::{Canvas, bayer, mix};
use pup_shared::map::{hash, noise};
use std::f32::consts::PI;

/// What moves. All zeros is how it sleeps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Pose {
    /// Each ear: 1 and 2 lean more and more into a paw, 3 flicks away.
    pub ears: [u8; 2],
    /// How high the hind paw is, up to 2.
    pub paw: u8,
    /// How far the eye is open, up to 3.
    pub lid: u8,
    /// Where it looks: 0 at the pup beside the head, 1 ahead, 2 at the one on
    /// the shoulder.
    pub gaze: u8,
}

/// Where smoke and sleepy letters rise from the sleeper, from its foot.
pub const CHIMNEY: (i32, i32) = (28, -84);
pub const NOSE: (i32, i32) = (-40, -44);

pub fn draw(pose: Pose) -> Sprite {
    let mut c = Canvas::new(172, 110);
    // A crooked chimney behind the back.
    tube(&mut c, &PLUM, 60, |t| (114.0 + (t * PI).sin() * 3.0, 44.0 - t * 26.0, 4.2));
    c.rect(109, 13, 12, 4, PLUM[3]);
    c.rect(109, 16, 12, 1, PLUM[0]);
    let body = |x: i32, y: i32, cx: f32, cy: f32, rx: f32, ry: f32| {
        let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
        (dx * dx + dy * dy <= 1.0).then_some((dx, dy))
    };
    // Fur lies in long strokes that follow the round of the body.
    let fur = |dx: f32, dy: f32, x: i32, y: i32| {
        let stroke = (dx * dx * 5.0 - dy * 9.0 + noise(x, y, 13, 60) * 2.2).rem_euclid(1.0);
        roundness(dx, dy) - if stroke < 0.16 { 0.9 } else { 0.0 }
    };
    // The tail, curled up behind.
    for y in 0..110 {
        for x in 0..172 {
            for (cx, cy, rx, ry, extra) in [(146.0, 62.0, 17.0, 24.0, 0.0), (152.0, 40.0, 12.0, 15.0, 1.2)] {
                if let Some((dx, dy)) = body(x, y, cx, cy, rx, ry) {
                    c.set(x, y, pick(&FUR, fur(dx, dy, x, y) + extra));
                }
            }
        }
    }
    for y in 0..106 {
        for x in 0..172 {
            if let Some((dx, dy)) = body(x, y, 88.0, 70.0, 64.0, 42.0) {
                c.set(x, y, pick(&FUR, fur(dx, dy, x, y)));
            }
        }
    }
    // A garden on the back.
    for y in 0..60 {
        for x in 50..140 {
            if let Some((_, dy)) = body(x, y, 88.0, 70.0, 63.0, 42.0) {
                let edge = -0.66 + (noise(x, 0, 9, 61) - 0.5) * 0.34;
                if dy < edge {
                    let level = 2.0 + (edge - dy) * 7.0 + (hash(x / 2, y / 2, 62) % 3) as f32 * 0.5;
                    c.set(x, y, pick(&MINT, level));
                }
            }
        }
    }
    for (x, y, color) in [(70, 34, 0xFFE9C9), (80, 31, 0xF8B09A), (92, 30, 0xFFF1DC), (101, 33, 0xF2A7C8), (62, 40, 0xF2A7C8)] {
        for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
            c.set(x + dx, y + dy, color);
        }
        c.glow(x, y, 0xFFC24A);
    }
    // A hind paw and a front paw.
    let lift = [0.0, 5.0, 10.0][pose.paw.min(2) as usize];
    for (cx, cy, rx, ry, lift) in [(134.0, 99.0, 17.0, 7.0, lift), (62.0, 101.0, 16.0, 6.0, 0.0)] {
        for y in 70..110 {
            for x in 30..160 {
                // The toes go up, and the heel stays where it is.
                let up = lift * ((x as f32 - cx) / rx * 0.5 + 0.5);
                if let Some((dx, dy)) = body(x, y, cx, cy - up, rx, ry) {
                    c.set(x, y, pick(&FUR, roundness(dx, dy) + 0.9 - (dx > 0.3 && (dx * 9.0) as i32 % 3 == 0) as i32 as f32));
                }
            }
        }
    }
    // The head rests on the paw.
    let ear = |c: &mut Canvas, x0: f32, lean: f32, pose: u8| {
        // How far the tip bends over, outwards or not, and how far it sinks.
        let (bend, low) = [(0.0, 0), (5.0, 3), (9.0, 7), (-7.0, 2)][pose.min(3) as usize];
        let bend = bend * lean.signum();
        for y in 34 + low..66 {
            let t = (y - 34 - low) as f32 / (32 - low) as f32;
            let half = 2.0 + t * 9.0;
            let middle = x0 + lean * (1.0 - t) + bend * (1.0 - t) * (1.0 - t);
            for x in (middle - half) as i32..=(middle + half) as i32 {
                let inner = ((x as f32 - middle) / half).abs() < 0.45 && t > 0.25;
                c.set(x, y, if inner { CORAL[2] } else { FUR[1 + (x as f32 <= middle) as usize] });
            }
        }
    };
    ear(&mut c, 28.0, -5.0, pose.ears[0]);
    ear(&mut c, 60.0, 6.0, pose.ears[1]);
    for y in 0..110 {
        for x in 0..110 {
            if let Some((dx, dy)) = body(x, y, 44.0, 76.0, 30.0, 23.0) {
                c.set(x, y, pick(&FUR, fur(dx, dy, x, y) + 0.4));
            }
        }
    }
    for y in 0..110 {
        for x in 0..110 {
            if let Some((dx, dy)) = body(x, y, 44.0, 87.0, 17.0, 11.0) {
                c.set(x, y, pick(&FUR, roundness(dx, dy) * 0.6 + 2.3));
            }
        }
    }
    c.ellipse(44.0, 81.5, 5.0, 3.2, 0x3B2147);
    c.rect(41, 80, 3, 1, 0xA3719B);
    c.line((44, 85), (44, 88), 0x7A4D7C);
    for (from, to) in [((38, 88), (40, 90)), ((40, 90), (43, 89)), ((45, 89), (48, 90)), ((48, 90), (50, 88))] {
        c.line(from, to, 0x7A4D7C);
    }
    // Closed, happy eyes and rosy cheeks.
    for x0 in [23, 56].into_iter().take(if pose.lid == 0 { 2 } else { 1 }) {
        for dx in 0..10 {
            let y = 73 + ((dx as f32 - 4.5).powi(2) * -0.13 + 2.6) as i32;
            c.set(x0 + dx, y, 0x3B2147);
            c.set(x0 + dx, y + 1, 0x3B2147);
        }
    }
    for x in [22.0, 66.0] {
        c.ellipse(x, 82.0, 4.5, 2.6, 0xF08E86);
    }
    if pose.lid > 0 {
        open_eye(&mut c, pose.lid, pose.gaze);
    }
    // A round door in the belly, a step and two round windows.
    c.ellipse(104.0, 88.0, 12.5, 15.5, PLUM[1]);
    c.ellipse(104.0, 88.0, 10.5, 13.5, 0xC75C72);
    for x in [99, 104, 109] {
        for y in 74..102 {
            if c.get(x, y) & 0xFF_FFFF == 0xC75C72 {
                c.set(x, y, 0x9E4262);
            }
        }
    }
    c.glow(111, 89, 0xFFE08E);
    c.glow(111, 90, 0xFFE08E);
    c.rect(92, 101, 25, 5, 0xF6CDA8);
    c.rect(92, 101, 25, 1, 0xFFE6C8);
    for (x, y, r) in [(83.0f32, 78.0f32, 6.5f32), (127.0, 74.0, 7.5)] {
        c.ellipse(x, y, r + 1.8, r + 1.8, PLUM[1]);
        for py in (y - r) as i32..=(y + r) as i32 {
            for px in (x - r) as i32..=(x + r) as i32 {
                let (dx, dy) = (px as f32 - x, py as f32 - y);
                if dx * dx + dy * dy <= r * r {
                    let bar = dx.abs() < 0.6 || dy.abs() < 0.6;
                    c.glow(px, py, if bar { 0xB9683F } else if dy < -r * 0.3 { 0xFFF4C8 } else { 0xFFD27A });
                }
            }
        }
    }
    // Everything below the ground line goes.
    for y in 106..110 {
        for x in 0..172 {
            c.px[(y * 172 + x) as usize] = 0;
        }
    }
    sprite(c, (86, 104), 0.0, 66).hovering(48, 0.9)
}

/// The eye that opens: round and dark like a pup's, as large as its head, with
/// a heavy lid over it and the light of the sky in it.
fn open_eye(c: &mut Canvas, lid: u8, gaze: u8) {
    const IRIS: [u32; 5] = [0x4A2236, 0x7A3A38, 0xA8603C, 0xD08E4A, 0xF0BC6C];
    let (cx, cy, r) = (59.5, 71.5, 10.5);
    // Where the edge of the lid is, from the middle.
    let edge = [1.0, 0.45, 0.0, -0.5][lid.min(3) as usize];
    let look = [(-2.6, 0.6), (0.0, 0.8), (2.6, -0.2)][gaze.min(2) as usize];
    for y in 59..84 {
        for x in 47..73 {
            let (dx, dy) = ((x as f32 - cx) / r, (y as f32 - cy) / r);
            // The cheek pushes the lower lid up, as in a smile.
            let dy = if dy > 0.0 { dy * 1.2 } else { dy };
            let far = dx * dx + dy * dy;
            // The lid hangs in a soft arc, a little lower on the outside.
            let over = dy - edge - dx * dx * 0.32 - dx * 0.08;
            if far > 1.0 {
                if far < 1.24 && over > -0.1 {
                    c.set(x, y, if dy < 0.3 { 0x3B2147 } else { 0x8C5060 });
                }
                continue;
            }
            if over < 0.0 {
                // The lid is the fur of the head, a little lighter where it bends.
                if over > -0.4 {
                    c.set(x, y, if over > -0.17 { 0x3B2147 } else { FUR[3] });
                }
                continue;
            }
            let (ix, iy) = (x as f32 - cx - look.0, y as f32 - cy - look.1);
            let d = (ix * ix + iy * iy).sqrt();
            let color = if d < 5.2 {
                0x2A1533
            } else if d < 9.4 {
                // Brown under the lid, and honey where the light falls through,
                // which it hardly does before the eye is open.
                pick(&IRIS, 1.5 + iy * if lid < 2 { 0.12 } else { 0.3 } - (d > 8.4) as i32 as f32 * 1.2 + (bayer(x, y) as f32 - 7.5) / 18.0)
            } else {
                0xF3CDB8
            };
            // It is wet: a bright line lies along the lower lid.
            let wet = lid > 1 && far > 0.78 && dy > 0.45 && dx.abs() < 0.6;
            c.glow(x, y, if wet { mix(color, 0xFFF1DC, 130) } else { color });
        }
    }
    if lid < 2 {
        // Only a glint gets in.
        (0..2).for_each(|dx| c.glow(cx as i32 - 4 + dx, cy as i32 + 6, 0xFFFFFF));
        return;
    }
    // The window to the sky in it, and its echo on the other side.
    let (x, y) = ((cx + look.0 - 4.5) as i32, (cy + look.1 - 4.0) as i32 + (lid == 2) as i32 * 4);
    for (dx, dy) in (0..16).map(|n| (n % 4, n / 4)).filter(|(dx, dy)| dx % 3 != 0 || dy % 3 != 0) {
        c.glow(x + dx, y + dy, 0xFFFFFF);
    }
    for (dx, dy) in [(6, 6), (7, 6), (7, 5)] {
        c.glow(x + dx, y + dy, 0xFFE9C4);
    }
}
