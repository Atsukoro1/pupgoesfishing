//! The way around the lake on which a fish swims that got away with somebody's
//! float. Where it is follows from the last thing that happened to it and the
//! clock, so the server speaks only when something happens, and everybody sees
//! the float in the same place.

use crate::map::{NATURE, TILE};
use std::sync::LazyLock;

/// The way as a closed curve through these tiles of the warm island. Every
/// third one is a place where the fish rests.
const WAY: [(f32, f32); 24] = [
    (48.0, 39.6), (52.5, 41.5), (56.0, 44.0), // the end of the dock
    (60.0, 47.0), (62.8, 46.0), (64.2, 43.8), // the bay by the fire
    (64.8, 41.0), (64.4, 38.6), (63.4, 36.0), // the eastern shore
    (61.0, 34.6), (58.4, 33.6), (55.2, 32.6), // the cape in the north-east
    (52.0, 31.4), (48.0, 31.3), (43.0, 31.3), // below the bridge to the magic island
    (38.0, 31.5), (34.5, 31.9), (31.5, 32.8), // the quiet north
    (29.4, 34.6), (27.4, 37.0), (26.8, 40.2), // the boardwalk
    (28.6, 43.2), (32.4, 45.0), (39.4, 42.8), // the willows
];
const RESTS: usize = WAY.len() / 3;
/// It swims from one place to the next for this long, and then rests as long.
const SWIMS_MS: u64 = 45_000;
const RESTS_MS: u64 = 45_000;
/// After a fight it dashes to the other side of the lake, and nobody can hook
/// it on the way.
pub const DASH_MS: u64 = 10_000;
/// So long it takes until it is back on its way from where it was let go.
const TURNS_MS: u64 = 2_000;

/// The last thing that happened to a fish: it was let go here, then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub at: (u16, u16),
    pub since: u64,
    /// It won a fight, and was not just let go.
    pub dash: bool,
}

/// Where a fish is, and where it looks.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    /// One pixel long.
    pub heading: (f32, f32),
    pub swims: bool,
    pub dashes: bool,
}

struct Ring {
    /// Points in the same distance from each other.
    points: Vec<(f32, f32)>,
    gap: f32,
    /// How far along the places to rest are.
    rests: [f32; RESTS],
}

static RING: LazyLock<Ring> = LazyLock::new(|| {
    let point = |u: f32| {
        let i = u as usize;
        let t = u - i as f32;
        let at = |k: usize| WAY[(i + WAY.len() + k - 1) % WAY.len()];
        let (a, b, c, d) = (at(0), at(1), at(2), at(3));
        // A Catmull-Rom curve, as for the ways on land.
        let curve = |a: f32, b: f32, c: f32, d: f32| {
            b + 0.5 * t * (c - a + t * (2.0 * a - 5.0 * b + 4.0 * c - d + t * (3.0 * (b - c) + d - a)))
        };
        let at = |v: f32, by: i32| (v + by as f32) * TILE as f32;
        (at(curve(a.0, b.0, c.0, d.0), NATURE.0), at(curve(a.1, b.1, c.1, d.1), NATURE.1))
    };
    const FINE: usize = 200;
    let fine: Vec<_> = (0..WAY.len() * FINE).map(|n| point(n as f32 / FINE as f32)).collect();
    let mut along = vec![0.0];
    for (n, a) in fine.iter().enumerate() {
        let b = fine[(n + 1) % fine.len()];
        along.push(along[n] + apart(*a, b));
    }
    let length = along[fine.len()];
    let count = (length / 2.0) as usize;
    let gap = length / count as f32;
    let mut next = 0;
    let points = (0..count)
        .map(|n| {
            while along[next + 1] < n as f32 * gap {
                next += 1;
            }
            fine[next]
        })
        .collect();
    Ring { points, gap, rests: std::array::from_fn(|n| along[n * 3 * FINE]) }
});

fn apart(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (x, y) = (a.0 - b.0, a.1 - b.1);
    (x * x + y * y).sqrt()
}

impl Ring {
    fn length(&self) -> f32 {
        self.gap * self.points.len() as f32
    }

    /// The point so far along, `lane` pixels beside the middle of the way.
    fn at(&self, along: f32, lane: f32) -> (f32, f32) {
        let n = self.points.len();
        let u = along / self.gap;
        let i = u as usize;
        let t = u - i as f32;
        let (a, b) = (self.points[i % n], self.points[(i + 1) % n]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = apart(a, b).max(0.01);
        (a.0 + dx * t - dy / long * lane, a.1 + dy * t + dx / long * lane)
    }
}

/// The way of one fish since the last thing that happened to it.
#[derive(Clone, Copy, Debug)]
pub struct Way {
    run: Run,
    lane: f32,
    /// How far along it begins, and how far it is to the first rest.
    from: f32,
    to_rest: f32,
    rest: usize,
}

impl Way {
    /// Every fish keeps a little to its own side, so that two can be told apart.
    pub fn new(run: Run, who: u32) -> Self {
        let ring = &*RING;
        let at = (run.at.0 as f32, run.at.1 as f32);
        let near = (0..ring.points.len()).min_by(|a, b| apart(ring.points[*a], at).total_cmp(&apart(ring.points[*b], at)));
        let from = near.unwrap_or(0) as f32 * ring.gap;
        let length = ring.length();
        let ahead = |rest: usize| {
            let d = ring.rests[rest] - from;
            if d < 0.0 { d + length } else { d }
        };
        // To the place farthest away, as long as it does not have to go around
        // all of the lake, or to the next place that is not here.
        let off = |rest: &usize| match run.dash {
            true if ahead(*rest) > length * 0.7 => 0.0,
            true => -apart(ring.at(ring.rests[*rest], 0.0), at),
            false => (ahead(*rest) - 40.0 + length) % length,
        };
        let rest = (0..RESTS).min_by(|a, b| off(a).total_cmp(&off(b))).unwrap_or(0);
        Way { run, lane: (who.wrapping_mul(7) % 5) as f32 * 6.0 - 12.0, from, to_rest: ahead(rest), rest }
    }

    pub fn run(&self) -> Run {
        self.run
    }

    fn first_ms(&self) -> u64 {
        if self.run.dash { DASH_MS } else { SWIMS_MS }
    }

    /// The point where it is, and how far along it rests if it does.
    fn point(&self, now: u64) -> ((f32, f32), Option<f32>) {
        let ring = &*RING;
        let since = now.saturating_sub(self.run.since);
        if since < self.first_ms() {
            let u = since as f32 / self.first_ms() as f32;
            // It leaves no faster than a pup walks, so that the eye can follow.
            let u = if self.run.dash { u * (0.6 + u * (0.8 - 0.4 * u)) } else { u };
            let (x, y) = ring.at(self.from + self.to_rest * u, self.lane);
            let t = (since as f32 / TURNS_MS as f32).min(1.0);
            let t = t * t * (3.0 - 2.0 * t);
            let (fx, fy) = (self.run.at.0 as f32, self.run.at.1 as f32);
            return ((fx + (x - fx) * t, fy + (y - fy) * t), None);
        }
        let since = since - self.first_ms();
        let (turn, into) = (since / (RESTS_MS + SWIMS_MS), since % (RESTS_MS + SWIMS_MS));
        let rest = (self.rest as u64 + turn) as usize % RESTS;
        let here = ring.rests[rest];
        if into < RESTS_MS {
            return (ring.at(here, self.lane), Some(here));
        }
        let next = ring.rests[(rest + 1) % RESTS];
        let far = if next < here { next + ring.length() - here } else { next - here };
        (ring.at(here + far * ((into - RESTS_MS) as f32 / SWIMS_MS as f32), self.lane), None)
    }

    pub fn at(&self, now: u64) -> Spot {
        let (a, rests) = self.point(now);
        // While it rests it looks where it goes next.
        let b = rests.map_or_else(|| self.point(now + 200).0, |along| RING.at(along + 2.0, self.lane));
        let long = apart(a, b);
        let heading = if long < 0.01 { (1.0, 0.0) } else { ((b.0 - a.0) / long, (b.1 - a.1) / long) };
        let dashes = self.run.dash && now < self.run.since + DASH_MS;
        Spot { x: a.0, y: a.1, heading, swims: rests.is_none(), dashes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::{Map, Tile};

    const T0: u64 = 1_800_000_000_000;

    fn way(at: (u16, u16), dash: bool, who: u32) -> Way {
        Way::new(Run { at, since: T0, dash }, who)
    }

    #[test]
    fn the_whole_way_is_water() {
        let map = Map::lake();
        let (mut dry, mut land) = (0, Vec::new());
        for n in 0..RING.points.len() {
            for lane in [-12.0, 0.0, 12.0] {
                let (x, y) = RING.at(n as f32 * RING.gap, lane);
                let tile = map.tile_at(x as i32, y as i32);
                // It swims under the bridge.
                if !tile.is_water() && tile != Tile::Dock {
                    land.push((tile, x as i32, y as i32));
                }
                dry += !tile.is_water() as usize;
            }
        }
        assert!(land.is_empty(), "{land:?}");
        assert!(dry * 20 < RING.points.len() * 3, "{dry} points are not water");
    }

    #[test]
    fn a_line_reaches_every_rest() {
        let map = Map::lake();
        for rest in RING.rests {
            for lane in [-12.0, 0.0, 12.0] {
                let (x, y) = RING.at(rest, lane);
                let to = (x as i32, y as i32);
                let mut from = (-88..=88).step_by(4).flat_map(|dx| (-88..=88).step_by(4).map(move |dy| (to.0 + dx, to.1 + dy)));
                assert!(from.any(|p| map.walkable(p.0, p.1) && map.cast_zone(p, to).is_some()), "nobody reaches {to:?}");
            }
        }
    }

    #[test]
    fn it_never_jumps_and_goes_round() {
        for (at, dash) in [((752, 1210), true), ((752, 1210), false), ((1000, 1222), true), ((504, 1112), false)] {
            let way = way(at, dash, 3);
            let start = way.at(T0);
            assert_eq!((start.x, start.y), (at.0 as f32, at.1 as f32));
            let mut before = start;
            for t in 1..15 * 600u64 {
                let spot = way.at(T0 + t * 100);
                let step = apart((before.x, before.y), (spot.x, spot.y));
                let most = if t < 120 { 24.0 } else { 1.5 };
                assert!(step < most, "{step} at {t} from {at:?}");
                assert!((apart(spot.heading, (0.0, 0.0)) - 1.0).abs() < 0.01);
                assert!(t < 120 || apart(spot.heading, before.heading) < 0.35, "it snaps round at {t} from {at:?}");
                before = spot;
            }
        }
    }

    #[test]
    fn a_dash_goes_to_the_other_side() {
        for rest in 0..RESTS {
            let (x, y) = RING.at(RING.rests[rest], 0.0);
            let way = way((x as u16, y as u16), true, 2);
            assert!(way.at(T0 + DASH_MS - 1).dashes);
            let end = way.at(T0 + DASH_MS);
            assert!(!end.dashes && !end.swims);
            assert!(apart((x, y), (end.x, end.y)) > 250.0, "from {rest} only to {end:?}");
        }
    }
}
