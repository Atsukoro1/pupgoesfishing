//! Leashes and cages: one pup holds another one that said yes to it. Both of
//! them can end it at any time.

use crate::together::{CAGE, LEASH};
use std::collections::VecDeque;

/// How far a pup can go from the one who holds its leash, in pixels.
pub const LONG: i32 = 56;
/// A little more, because news of where somebody is always comes late.
pub const GIVE: i32 = 16;
/// How far a pup is pulled in one tick at most, faster than anybody walks.
pub const TUG: i32 = 13;
/// A pup so far behind that no way leads to its holder is set down there.
const LOST: i32 = 110;
/// So many pups can be held by one.
pub const PAWS: usize = 4;

/// Whether this deed goes on until somebody ends it.
pub fn is_hold(deed: u8) -> bool {
    matches!(deed, LEASH | CAGE)
}

fn far(a: (i32, i32), b: (i32, i32)) -> i32 {
    let (dx, dy) = ((a.0 - b.0) as f32, (a.1 - b.1) as f32);
    dx.hypot(dy).round() as i32
}

/// Whether a leash of this length lets a pup go from one place to another. The
/// way back to its holder is always open.
pub fn lets(holder: (i32, i32), from: (i32, i32), to: (i32, i32), long: i32) -> bool {
    let next = far(to, holder);
    next <= long || next < far(from, holder)
}

/// The points straight from one place to another, without the first.
fn line(from: (i32, i32), to: (i32, i32)) -> impl ExactSizeIterator<Item = (i32, i32)> {
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1);
    (0..steps).map(move |n| (from.0 + (to.0 - from.0) * (n + 1) / steps, from.1 + (to.1 - from.1) * (n + 1) / steps))
}

fn clear(from: (i32, i32), to: (i32, i32), free: &impl Fn(i32, i32) -> bool) -> bool {
    line(from, to).all(|(x, y)| free(x, y))
}

/// Squares of the way around obstacles, and how many of them are looked at to
/// each side.
const SQUARE: i32 = 4;
const SIDE: i32 = 26;

/// The shortest way around whatever lies between two places.
fn way(from: (i32, i32), to: (i32, i32), free: &impl Fn(i32, i32) -> bool) -> Option<Vec<(i32, i32)>> {
    let wide = 2 * SIDE + 1;
    let place = |i: i32| (from.0 + (i % wide - SIDE) * SQUARE, from.1 + (i / wide - SIDE) * SQUARE);
    let start = SIDE * wide + SIDE;
    // -1 is a square nobody has looked at, -2 one where nobody can stand.
    let mut came = vec![-1; (wide * wide) as usize];
    came[start as usize] = start;
    let mut queue = VecDeque::from([start]);
    while let Some(i) = queue.pop_front() {
        let at = place(i);
        if (at.0 - to.0).abs() <= SQUARE && (at.1 - to.1).abs() <= SQUARE && clear(at, to, free) {
            let (mut way, mut i) = (Vec::new(), i);
            while i != start {
                way.push(place(i));
                i = came[i as usize];
            }
            way.reverse();
            return Some(way);
        }
        let (x, y) = (i % wide, i / wide);
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if !(0..wide).contains(&nx) || !(0..wide).contains(&ny) {
                continue;
            }
            let next = ny * wide + nx;
            if came[next as usize] != -1 {
                continue;
            }
            let there = place(next);
            if !free(there.0, there.1) {
                came[next as usize] = -2;
            } else if free((at.0 + there.0) / 2, (at.1 + there.1) / 2) {
                came[next as usize] = i;
                queue.push_back(next);
            }
        }
    }
    None
}

/// Where a leashed pup is one tick later, if its holder is too far away.
/// `search` is asked before anybody looks for a way around something, which
/// takes much longer than everything else.
pub fn pull(
    from: (i32, i32),
    holder: (i32, i32),
    long: i32,
    free: impl Fn(i32, i32) -> bool,
    search: impl FnOnce() -> bool,
) -> Option<(i32, i32)> {
    let mut gap = far(from, holder);
    if gap <= long {
        return None;
    }
    let near = long - 2;
    if clear(from, holder, &free) {
        let step = (gap - near).min(TUG);
        // One of the points that were looked at, and not one beside it.
        let mut line = line(from, holder);
        let n = (line.len() as i32 * step + gap / 2) / gap;
        return line.nth((n - 1).max(0) as usize);
    }
    if !search() {
        return None;
    }
    let Some(way) = way(from, holder, &free) else {
        return (gap > LOST).then_some(holder);
    };
    let (mut at, mut gone) = (from, 0);
    for next in way {
        if gone >= TUG - SQUARE || gap <= near {
            break;
        }
        gone += far(at, next);
        at = next;
        gap = far(at, holder);
    }
    (at != from).then_some(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    #[test]
    fn nobody_is_pulled_into_the_thing_beside_the_way() {
        for seed in 0..400 {
            let free = |x: i32, y: i32| crate::map::hash(x / 3, y / 3, seed) % 12 != 0;
            for n in 0..40 {
                let holder = (100 + crate::map::hash(n, 0, seed) as i32 % 90, 100 + crate::map::hash(n, 1, seed) as i32 % 90);
                if free(100, 100) && let Some(to) = pull((100, 100), holder, LONG, free, || false) {
                    assert!(free(to.0, to.1), "from (100, 100) towards {holder:?} to {to:?}");
                }
            }
        }
    }

    /// Pulls until nothing moves any more.
    fn drag(mut at: (i32, i32), holder: (i32, i32), free: impl Fn(i32, i32) -> bool) -> (i32, i32) {
        for _ in 0..200 {
            let Some(next) = pull(at, holder, LONG, &free, || true) else { return at };
            assert!(free(next.0, next.1), "pulled into something at {next:?}");
            assert!(far(at, next) <= TUG + 2 || next == holder, "{at:?} to {next:?}");
            at = next;
        }
        panic!("it never arrives: {at:?}, holder at {holder:?}");
    }

    #[test]
    fn a_slack_leash_pulls_nobody() {
        let free = |_: i32, _: i32| true;
        assert_eq!(pull((100, 100), (100 + LONG, 100), LONG, free, || panic!("no need to search")), None);
        let end = drag((100, 100), (400, 100), free);
        assert!((LONG - 4..=LONG).contains(&far(end, (400, 100))), "{end:?}");
    }

    #[test]
    fn it_leads_around_obstacles() {
        // A wall with an opening at its lower end.
        let free = |x: i32, y: i32| !(150..=156).contains(&x) || y > 140;
        let end = drag((120, 100), (200, 100), free);
        assert!(far(end, (200, 100)) <= LONG, "{end:?}");
    }

    #[test]
    fn whoever_cannot_get_there_is_set_down_beside_its_holder() {
        let free = |x: i32, _: i32| !(150..=156).contains(&x);
        // Close enough: it waits on its side.
        assert_eq!(pull((120, 100), (180, 100), LONG, free, || true), None);
        assert_eq!(pull((120, 100), (300, 100), LONG, free, || true), Some((300, 100)));
        assert_eq!(pull((120, 100), (300, 100), LONG, free, || false), None);
    }

    #[test]
    fn it_works_everywhere_at_the_lake() {
        let map = Map::lake();
        let free = |x: i32, y: i32| map.walkable(x, y);
        let mut rng = crate::rng::Rng::new(5);
        let mut done = 0;
        while done < 60 {
            let from = (rng.range(0, 2207) as i32, rng.range(0, 2047) as i32);
            let to = (from.0 + rng.range(0, 160) as i32 - 80, from.1 + rng.range(0, 160) as i32 - 80);
            if free(from.0, from.1) && free(to.0, to.1) {
                drag(from, to, free);
                done += 1;
            }
        }
    }

    #[test]
    fn the_way_back_is_always_open() {
        let holder = (0, 0);
        assert!(lets(holder, (LONG - 1, 0), (LONG, 0), LONG));
        assert!(!lets(holder, (LONG, 0), (LONG + 2, 0), LONG));
        assert!(lets(holder, (LONG + 90, 0), (LONG + 80, 0), LONG));
    }
}
