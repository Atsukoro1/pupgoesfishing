//! The star whale and the pool of night that it drags through the lakes of the
//! three islands. The server decides with this what bites, and the browser
//! paints the same. It follows the map, wherever the islands and their waters
//! are.

use crate::map::land::REALMS;
use crate::map::{Map, TILE, W, hash};

/// It comes by this often, at the same moment for everybody,
pub const EVERY_MS: u64 = 9 * 60 * 1000;
/// and is this slow, so a pup on foot can get ahead of it.
const MS_PER_PIXEL: i32 = 76;
/// So long it swims from one edge of the world to the other.
pub const TAKES_MS: u64 = (WAY * MS_PER_PIXEL) as u64;
/// Half the width and half the height of the pool.
pub const POOL: (f32, f32) = (120.0, 48.0);
/// The pool lies this far below the whale, so that a screen shows both.
const BELOW: i32 = 95;
/// It is out of sight this far beyond the edge.
const BEYOND: i32 = 220;
const WIDE: i32 = W * TILE;
const WAY: i32 = WIDE + 2 * BEYOND;
// In a wider world it swims longer, but it must be gone before it comes again.
const _: () = assert!(TAKES_MS + 60_000 < EVERY_MS);

/// The whale at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Whale {
    pub x: i32,
    pub y: i32,
    pub leftwards: bool,
}

/// The middle of the waters that it visits, where a chapter of the book is at home.
pub fn waters() -> Vec<(i32, i32)> {
    (0..REALMS.len()).flat_map(|n| (0..REALMS[n].island().homes.len()).map(move |k| water(n, k))).collect()
}

/// One of them: the island, and the number in its table.
fn water(realm: usize, n: usize) -> (i32, i32) {
    let island = REALMS[realm].island();
    let (_, x, y) = island.homes[n % island.homes.len()];
    ((island.at.0 + x) * TILE + TILE / 2, (island.at.1 + y) * TILE + TILE / 2)
}

/// How the whale rises and sinks on its way, `part` of which lies behind it.
fn wave(part: f32) -> f32 {
    (part * 9.0).sin() * 34.0
}

/// Where the whale is. It comes to one island after the other, and there to one
/// of the `waters` after the other, which the middle of its pool passes right
/// over. On the way it may cross more of them.
pub fn at(now_ms: u64) -> Option<Whale> {
    let (turn, into) = (now_ms / EVERY_MS, now_ms % EVERY_MS);
    if into > TAKES_MS {
        return None;
    }
    let leftwards = hash(turn as i32, 0, 105) & 1 == 1;
    let (islands, turn) = (REALMS.len(), turn as usize);
    let (home_x, home_y) = water(turn % islands, turn / islands);
    let over_home = (if leftwards { WIDE - home_x } else { home_x } + BEYOND) as f32 / WAY as f32;
    let part = into as f32 / TAKES_MS as f32;
    let along = (part * WAY as f32) as i32 - BEYOND;
    let x = if leftwards { WIDE - along } else { along };
    Some(Whale { x, y: home_y - BELOW + (wave(part) - wave(over_home)).round() as i32, leftwards })
}

impl Whale {
    /// The middle of its pool.
    pub fn pool(&self) -> (i32, i32) {
        (self.x, self.y + BELOW)
    }

    /// How deep in the pool a point is: 1.0 in the middle, 0.0 at the edge and
    /// less outside. What is above 0.0 is painted and counts.
    pub fn depth(&self, x: i32, y: i32) -> f32 {
        let (px, py) = self.pool();
        let (dx, dy) = ((x - px) as f32 / POOL.0, (y - py) as f32 / POOL.1);
        1.0 - (dx * dx + dy * dy).sqrt()
    }
}

impl Map {
    /// The whale does not come to isles, nor into houses.
    pub fn whale(&self, now_ms: u64) -> Option<Whale> {
        at(now_ms).filter(|_| self.is_lake())
    }

    /// Whether its pool is over a point of this map now.
    pub fn in_pool(&self, now_ms: u64, x: i32, y: i32) -> bool {
        self.is_lake() && over(now_ms, x, y)
    }
}

/// Whether the pool is over a point of the world now.
pub fn over(now_ms: u64, x: i32, y: i32) -> bool {
    at(now_ms).is_some_and(|whale| whale.depth(x, y) > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::H;

    const T0: u64 = 1_800_000_000_000 / EVERY_MS * EVERY_MS;

    /// Every second of one crossing.
    fn crossing(turn: u64) -> impl Iterator<Item = u64> {
        (0..=TAKES_MS).step_by(1000).map(move |into| T0 + turn * EVERY_MS + into)
    }

    #[test]
    fn it_passes_over_every_home_water_within_a_day() {
        let waters = waters();
        let mut passes = vec![0; waters.len()];
        for turn in 0..160 {
            let best: Vec<f32> = waters.iter().map(|(x, y)| crossing(turn).map(|now| at(now).unwrap().depth(*x, *y)).fold(-1.0, f32::max)).collect();
            assert!(best.iter().any(|depth| *depth > 0.9), "turn {turn} misses them all: {best:?}");
            for (n, _) in best.iter().enumerate().filter(|(_, depth)| **depth > 0.0) {
                passes[n] += 1;
            }
        }
        println!("{passes:?} of 160 crossings");
        // One after the other, so every water has its turn.
        let most = REALMS.iter().map(|r| r.island().homes.len()).max().unwrap();
        assert!(passes.iter().all(|n| *n >= 160 / (REALMS.len() * most)), "{passes:?}");
    }

    #[test]
    fn every_island_has_its_night_at_least_every_half_hour() {
        let map = Map::lake();
        for realm in REALMS {
            let waters: Vec<_> = waters().into_iter().filter(|&(x, y)| map.realm(x, y) == realm).collect();
            let (mut last, mut longest, mut times) = (T0, 0, 0);
            for turn in 0..160 {
                if let Some(now) = crossing(turn).find(|now| waters.iter().any(|&(x, y)| over(*now, x, y))) {
                    (longest, last, times) = (longest.max(now - last), now, times + 1);
                }
            }
            println!("{realm:?}: {times} of 160 crossings, and never more than {} min without", longest / 60_000);
            assert!(longest <= 31 * 60_000, "{realm:?}");
        }
    }

    #[test]
    fn it_stays_away_from_isles() {
        let now = (T0..).step_by(1000).find(|now| over(*now, 400, 400)).unwrap_or(T0);
        let isle = Map::of_isle(&crate::isle::Isle::new(3), 1);
        assert!(Map::lake().whale(now).is_some() && isle.whale(now).is_none() && !isle.in_pool(now, 400, 400));
    }

    #[test]
    fn a_float_is_under_it_once_in_a_crossing() {
        let mut longest = 0;
        for turn in 0..60 {
            let pass: Vec<Whale> = crossing(turn).filter_map(at).collect();
            for (x, y) in (0..W).flat_map(|x| (0..H).map(move |y| (x * 16 + 8, y * 16 + 8))) {
                // At its edge a float may come out for a moment.
                let under = |whale: &Whale| whale.depth(x, y) > 0.0;
                if let (Some(first), Some(last)) = (pass.iter().position(under), pass.iter().rposition(under)) {
                    longest = longest.max(last - first + 1);
                }
            }
        }
        assert!((17..=20).contains(&longest), "{longest} s");
    }

    #[test]
    fn it_is_gone_in_between() {
        assert!(at(T0).is_some() && at(T0 + TAKES_MS).is_some());
        assert!(at(T0 + TAKES_MS + 1).is_none() && at(T0 + EVERY_MS - 1).is_none());
        // Beyond the edge when it comes and goes.
        for t in [T0, T0 + TAKES_MS] {
            let whale = at(t).unwrap();
            assert!(!(-200..WIDE + 200).contains(&whale.x));
        }
    }
}
