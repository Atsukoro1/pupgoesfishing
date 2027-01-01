//! What the toy maker, the gardener and the tea lady are painted with: the same few rules as for the pups, so
//! that one sees that they come from the same place.

use super::Pose;
use crate::canvas::{Canvas, shade};

pub(super) const BLACK: u32 = 0x2A2232;
pub(super) const WHITE: u32 = 0xFFFDF4;
pub(super) const BLUSH: u32 = 0xF58AA0;
const MOUTH: u32 = 0x4A1F33;
const TONGUE: u32 = 0xD9637A;

/// Rows of letters with a colour for each; dots and unknown letters stay empty.
pub(super) fn rows(c: &mut Canvas, (x, y): (i32, i32), inks: &[(char, u32)], rows: &[&str]) {
    c.stamp(x, y, rows, false, |letter, _, _| inks.iter().find(|i| i.0 == letter).map(|i| i.1));
}

/// Light falls from the upper left and leaves the right and lower rim of a
/// body in shade.
pub(super) fn rounded(c: &mut Canvas) {
    let before = c.clone();
    for (x, y) in (0..before.h).flat_map(|y| (0..before.w).map(move |x| (x, y))) {
        if before.solid(x, y) && (!before.solid(x + 1, y) || !before.solid(x, y + 1)) {
            c.set(x, y, shade(before.get(x, y), 86));
        }
    }
}

/// Draws on a sheet of its own, which gets shade, and a dark rim if it stands
/// out from what is behind it.
pub(super) fn part(c: &mut Canvas, rim: bool, draw: impl FnOnce(&mut Canvas)) {
    let mut own = Canvas::new(c.w, c.h);
    draw(&mut own);
    rounded(&mut own);
    if rim {
        own.outline();
    }
    c.draw(&own, 0, 0, false);
}

/// A dark line under the chin separates head and body.
pub(super) fn chin(c: &mut Canvas, xs: std::ops::Range<i32>, y: i32) {
    for x in xs {
        if c.solid(x, y) {
            let below = c.get(x, y);
            c.set(x, y, shade(below, 70));
        }
    }
}

/// Both eyes, three wide and four high, from their upper left corners. The
/// light catches them on the same side.
pub(super) fn eyes(c: &mut Canvas, at: [(i32, i32); 2], iris: u32, lid: u32, pose: Pose) {
    for (x, y) in at {
        let eye: &[&str] = match pose {
            Pose::Blink => &["...", "...", "DDD"],
            Pose::Happy => &["...", ".K.", "K.K"],
            _ => &["WKK", "KKK", "KKK", "CCC"],
        };
        rows(c, (x, y), &[('W', WHITE), ('K', BLACK), ('C', iris), ('D', lid)], eye);
    }
}

/// The mouth opens below the nose: first a little, then more.
pub(super) fn mouth(c: &mut Canvas, (x, y): (i32, i32), closed: u32, pose: Pose) {
    let inks = [('m', closed), ('o', MOUTH), ('t', TONGUE)];
    rows(c, (x - 1, y), &inks, match pose {
        Pose::TalkA => &[".oo.", ".tt."],
        Pose::TalkB => &["oooo", "otto", ".tt."],
        Pose::Happy => &["oooo", ".tt."],
        _ => &[".mm."],
    });
}

/// An arm that hangs down, from the shoulder on, with its paw.
pub(super) fn arm(c: &mut Canvas, (x, y): (i32, i32), fur: u32, paw: u32, left: bool) {
    let inks = [('S', fur), ('h', shade(paw, 120)), ('D', paw)];
    part(c, true, |c| {
        let arm = [".SSS", "SSSS", "SSSS", "SSS.", "hDD.", "DDD."];
        c.stamp(x, y, &arm, !left, |letter, _, _| inks.iter().find(|i| i.0 == letter).map(|i| i.1));
    });
}

/// Cuts empty rows off the top, so that a picture is as tall as who is on it.
pub(super) fn without_top(mut c: Canvas, rows: i32) -> Canvas {
    c.px.drain(..(rows * c.w) as usize);
    c.h -= rows;
    c
}

#[cfg(test)]
mod tests {
    use crate::art_trader::{POSES, draw};

    #[test]
    fn they_keep_their_size_and_stand_on_their_feet() {
        for shop in 2..5 {
            let size = |n: usize| (draw(shop, POSES[n]).w, draw(shop, POSES[n]).h);
            for (n, pose) in POSES.into_iter().enumerate() {
                assert_eq!(size(n), size(0), "{pose:?} of trader {shop}");
                let c = draw(shop, pose);
                let full = |y: i32| (0..c.w).any(|x| c.solid(x, y));
                // The toy maker sits on a stool, and the tea lady lies on a branch.
                assert!(shop != 3 || full(c.h - 1), "trader {shop} floats in {pose:?}");
                let air = (0..c.h).position(full).unwrap_or(99);
                assert!(air < 5, "there is too much air over trader {shop} in {pose:?}: {air}");
                assert!(!full(0) && (0..c.h).all(|y| !c.solid(0, y) && !c.solid(c.w - 1, y)), "trader {shop} is cut off in {pose:?}");
            }
        }
    }
}
