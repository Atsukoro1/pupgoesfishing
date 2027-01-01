//! The giant pup that sleeps by the lake. Whoever scratches it behind an ear
//! finds out that it feels that. The server decides what it does, so that
//! everybody near sees the same.

use crate::hold::LONG;
use crate::map::{Map, Prop};

/// Where a pup stands to reach an ear, from the foot of the sleeper: beside its
/// head, and on its shoulder, where the frame of a window is a good step.
pub const EARS: [(i32, i32); 2] = [(-78, -27), (-4, -36)];
/// How far from there the server still lets it reach.
const NEAR: i32 = 12;

/// A scratch lasts this long if the browser does not repeat it, which it does
/// so often.
pub const SCRATCH_MS: u64 = 1000;
pub const AGAIN_MS: u64 = 400;
/// So long it takes until the sleeper feels it, and
pub const WARM_MS: u64 = 1400;
/// until it was a good scratch.
pub const GOOD_MS: u64 = 10_000;
/// So long both ears are scratched before it opens an eye.
pub const TOGETHER_MS: u64 = 2200;
/// From one thump of the leg to the next, and when in between the paw lands.
pub const BEAT_MS: u64 = 560;
pub const LANDS_MS: u64 = 440;
/// How long it looks, and how long a sigh takes.
pub const LOOKS_MS: u64 = 8000;
pub const SIGHS_MS: u64 = 2600;
/// After a good scratch it wants to be left in peace for a while.
pub const RESTS_MS: u64 = 3 * 60 * 1000;
/// It has forgotten a scratch after this time.
pub const FORGETS_MS: u64 = 4000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Does {
    /// At most an ear twitches.
    #[default]
    Sleeps,
    /// A hind leg goes along, and everything around with it.
    Thumps,
    /// One eye is open.
    Looks,
    /// It sighs after a good scratch.
    Glad,
    /// It sighs because it has had enough.
    Sighs,
}

impl Does {
    pub const ALL: [Does; 5] = [Does::Sleeps, Does::Thumps, Does::Looks, Does::Glad, Does::Sighs];
}

/// What can be seen of the sleeper.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Nap {
    /// Who scratches which ear, 0 for nobody.
    pub paws: [u32; 2],
    pub does: Does,
    /// Server time when it began.
    pub since: u64,
}

/// The foot of the sleeper, if it lies here.
pub fn on(map: &Map) -> Option<(i32, i32)> {
    map.objects.iter().find(|o| o.kind == Prop::Sleeper).map(|o| (o.x, o.y))
}

/// Where a pup stands to scratch an ear of the sleeper with its foot at `at`.
pub fn spot(at: (i32, i32), ear: usize) -> (i32, i32) {
    (at.0 + EARS[ear].0, at.1 + EARS[ear].1)
}

/// Whether a pup can reach an ear.
pub fn in_reach(at: (i32, i32), ear: usize, pup: (i32, i32)) -> bool {
    let to = spot(at, ear);
    (to.0 - pup.0).pow(2) + (to.1 - pup.1).pow(2) <= NEAR * NEAR
}

/// How long a leash is. From one ear of a sleeper at `at` it reaches to the
/// other one, or two friends on a leash would never see the eye.
pub fn leash(at: Option<(i32, i32)>, holder: (i32, i32), held: (i32, i32)) -> i32 {
    let at_ear = at.is_some_and(|at| (0..2).any(|ear| in_reach(at, ear, holder) || in_reach(at, ear, held)));
    if at_ear { LONG + 24 } else { LONG }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hold::lets;

    #[test]
    fn there_is_room_at_both_ears() {
        let map = Map::lake();
        let at = on(&map).expect("no sleeper");
        for ear in 0..2 {
            let (x, y) = spot(at, ear);
            // With the pixel to spare that a walk needs at its end.
            assert!([(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)].iter().all(|d| map.walkable(x + d.0, y + d.1)), "ear {ear}");
            assert!(in_reach(at, ear, (x, y)) && !in_reach(at, 1 - ear, (x, y)));
            let friend = spot(at, 1 - ear);
            assert!(lets(friend, (x, y), (x, y), leash(Some(at), friend, (x, y))));
        }
    }
}
