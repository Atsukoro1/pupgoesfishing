//! The five traders of the harbour. Each has its own file.

pub mod garden;
pub mod rods;
pub mod tailor;
pub mod tea;
pub mod toys;
mod brush;

use crate::canvas::Canvas;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pose {
    Idle,
    Blink,
    TalkA,
    TalkB,
    Happy,
    /// At work, two pictures in turn.
    Busy0,
    Busy1,
}

pub const POSES: [Pose; 7] = [Pose::Idle, Pose::Blink, Pose::TalkA, Pose::TalkB, Pose::Happy, Pose::Busy0, Pose::Busy1];

/// A trader, in the order of the looks of `Prop::Shop`. Its foot is at the
/// bottom middle.
pub fn draw(shop: u8, pose: Pose) -> Canvas {
    match shop {
        0 => tailor::draw(pose),
        1 => rods::draw(pose),
        2 => toys::draw(pose),
        3 => garden::draw(pose),
        _ => tea::draw(pose),
    }
}
