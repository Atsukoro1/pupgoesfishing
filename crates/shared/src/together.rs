//! What two pups can do together. One offers it, and it only happens when the
//! other one accepts.

/// Something for two, with the time it takes.
pub struct Deed {
    pub name: &'static str,
    pub lasts_ms: u32,
}

pub const HIGH_FIVE: u8 = 0;
pub const KISS: u8 = 1;
pub const HUG: u8 = 2;
pub const BOOP: u8 = 3;
pub const PAT: u8 = 4;
pub const DANCE: u8 = 5;
/// These two go on until one of the pups ends them, see `hold`.
pub const LEASH: u8 = 6;
pub const CAGE: u8 = 7;
/// A seat in the boat of one of them, see `boat`.
pub const RIDE: u8 = 8;

/// Headphones of a jukebox, see `jukebox`.
pub const LISTEN: u8 = 9;

pub const DEEDS: [Deed; 10] = [
    Deed { name: "High five", lasts_ms: 1900 },
    Deed { name: "Kiss", lasts_ms: 2700 },
    Deed { name: "Hug", lasts_ms: 3000 },
    Deed { name: "Boop", lasts_ms: 1900 },
    Deed { name: "Head pat", lasts_ms: 2900 },
    Deed { name: "Dance", lasts_ms: 5600 },
    Deed { name: "Leash", lasts_ms: 1900 },
    Deed { name: "Cage", lasts_ms: 2100 },
    Deed { name: "Ride", lasts_ms: 1 },
    Deed { name: "Headphones", lasts_ms: 1 },
];

/// How long an offer stands.
pub const OFFER_MS: u64 = 40_000;
/// How long nobody can be asked again after they did not want to.
pub const PAUSE_MS: u64 = 15_000;
/// How far apart two pups may be, in pixels.
pub const REACH: i32 = 64;
/// How long an offer stands before the same pup may be asked something else.
pub const CHANGE_MS: u64 = 2_500;
/// So many pups may wait for the answer of one.
pub const ASKERS: usize = 3;
/// How far apart they stand to do something, less where there is little room.
const GAPS: [i32; 4] = [22, 17, 13, 10];
/// The same beside a cage.
const CAGE_GAPS: [i32; 4] = [31, 28, 26, 24];

pub fn in_reach(a: (i32, i32), b: (i32, i32)) -> bool {
    let (dx, dy) = (a.0 - b.0, a.1 - b.1);
    dx * dx + dy * dy <= REACH * REACH
}

/// Where the pup that asked goes to stand next to the other one, if there is
/// room. It stays where it is if they already are side by side, as on the edge
/// of a dock. A cage around the other one needs more room.
pub fn spot_beside(from: (i32, i32), other: (i32, i32), cage: bool, free: impl Fn(i32, i32) -> bool) -> Option<(i32, i32)> {
    let (dx, dy) = (from.0 - other.0, from.1 - other.1);
    let nearest = if cage { 24 } else { 14 };
    if (nearest..=34).contains(&dx.abs()) && dy.abs() <= 7 {
        return Some(from);
    }
    let side = if dx < 0 { -1 } else { 1 };
    // The nearer side first, and a step up or down where there is no room.
    let gaps = if cage { CAGE_GAPS } else { GAPS };
    let places = gaps.into_iter().flat_map(|gap| [0, 4, -4].into_iter().flat_map(move |y| [(side * gap, y), (-side * gap, y)]));
    places.map(|(x, y)| (other.0 + x, other.1 + y)).find(|p| free(p.0, p.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_stay_and_others_come_closer() {
        let free = |_: i32, _: i32| true;
        assert_eq!(spot_beside((130, 100), (100, 103), false, free), Some((130, 100)));
        assert_eq!(spot_beside((110, 140), (100, 100), false, free), Some((122, 100)));
        assert_eq!(spot_beside((60, 100), (100, 100), false, free), Some((78, 100)));
        // On top of each other.
        assert_eq!(spot_beside((100, 100), (100, 100), false, free), Some((122, 100)));
        // Water on the right.
        assert_eq!(spot_beside((103, 100), (100, 100), false, |x, _| x < 110), Some((78, 100)));
        // The narrow dock.
        assert_eq!(spot_beside((100, 130), (100, 100), false, |x, _| (89..=112).contains(&x)), Some((110, 100)));
        assert_eq!(spot_beside((103, 100), (100, 100), false, |_, _| false), None);
        // Not into the bars of a cage.
        assert_eq!(spot_beside((118, 100), (100, 100), true, free), Some((131, 100)));
        assert_eq!(spot_beside((126, 100), (100, 100), true, free), Some((126, 100)));
    }
}
