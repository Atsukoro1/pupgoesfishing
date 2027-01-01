//! Somebody who fishes during many crossings of the star whale, in the real game:
//!   cargo test --release -p pup-server ride -- --ignored --nocapture

use super::super::tests::{Client, T0, game, join};
use super::*;
use pup_shared::map::land::REALMS;
use pup_shared::map::{CAST_RANGE, Map, TILE};
use pup_shared::fish;
use pup_shared::proto::{ClientMsg, ServerMsg, WALK_SPEED};
use pup_shared::whale::{EVERY_MS, TAKES_MS};
use std::collections::{BinaryHeap, HashMap};

const TICK: u64 = super::super::TICK_MS;
/// Until a player answers a bite.
const ANSWERS_MS: u64 = 700;
const CROSSINGS: u64 = 171;

type Tile = (i32, i32);

/// How somebody follows the whale: when they set out, how long they think about
/// every step of the way, and how much longer their ways are than the shortest.
#[derive(Clone, Copy)]
struct Runner {
    sets_out: u64,
    thinks: u64,
    detour: f32,
}

fn middle((x, y): Tile) -> (i32, i32) {
    (x * TILE + TILE / 2, y * TILE + TILE / 2)
}

/// Where one can stand, and the water in reach of each place.
struct Shore(HashMap<Tile, Vec<Tile>>);

impl Shore {
    fn of(map: &Map) -> Self {
        const FAR: i32 = CAST_RANGE / TILE + 1;
        let stands = (0..map.h).flat_map(|y| (0..map.w).map(move |x| (x, y))).filter(|t| map.walkable(middle(*t).0, middle(*t).1));
        let around = |at: Tile| (-FAR..=FAR).flat_map(move |dy| (-FAR..=FAR).map(move |dx| (at.0 + dx, at.1 + dy)));
        let reach = |at: Tile| around(at).filter(|to| map.cast_zone(middle(at), middle(*to)).is_some()).collect();
        Shore(stands.map(|at| (at, reach(at))).collect())
    }

    /// Milliseconds on foot to every place.
    fn ways(&self, from: Tile) -> HashMap<Tile, u64> {
        let mut best = HashMap::from([(from, 0)]);
        let mut open = BinaryHeap::from([(std::cmp::Reverse(0u64), from)]);
        while let Some((std::cmp::Reverse(far), at)) = open.pop() {
            for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
                let next = (at.0 + dx, at.1 + dy);
                let far = far + ((dx as f32).hypot(dy as f32) * (TILE * 1000) as f32 / WALK_SPEED as f32) as u64;
                if self.0.contains_key(&next) && best.get(&next).is_none_or(|old| far < *old) {
                    best.insert(next, far);
                    open.push((std::cmp::Reverse(far), next));
                }
            }
        }
        best
    }

    /// The place from where the pool stays over a float the longest and soonest,
    /// after a walk of at most ten seconds: when the pup is there, where it stands
    /// and where it casts.
    fn best(&self, from: Tile, now: u64, runner: Runner) -> Option<(u64, Tile, Tile)> {
        let mut floats: HashMap<Tile, (u64, Tile)> = HashMap::new();
        for (at, far) in self.ways(from).into_iter().filter(|(_, far)| *far <= 10_000) {
            for to in &self.0[&at] {
                let old = floats.entry(*to).or_insert((far, at));
                *old = (*old).min((far, at));
            }
        }
        let end = now / EVERY_MS * EVERY_MS + TAKES_MS;
        let worth = |(to, (far, at)): (Tile, (u64, Tile))| {
            let there = now + (far as f32 * runner.detour) as u64 + runner.thinks;
            let over = |t: &u64| whale::over(*t, middle(to).0, middle(to).1);
            let mut times = (there..end).step_by(500);
            let comes = times.find(over)?;
            let gone = times.find(|t| !over(t)).unwrap_or(end);
            Some(((gone - comes) as i64 - (comes - now) as i64 * 9 / 10, there, at, to))
        };
        floats.into_iter().filter_map(worth).max().map(|(_, there, at, to)| (there, at, to))
    }
}

#[derive(Default)]
struct Tally {
    /// Fish of the whale in every crossing.
    whale: Vec<u32>,
    all: u32,
    /// How many fish of the whale were at least rare.
    rare: u32,
    lost: u32,
    /// Milliseconds with something on the line.
    fights: u64,
}

/// One crossing. The pup stands still, or runs along the shore.
#[allow(clippy::too_many_arguments)]
fn ride(g: &mut Game, c: &mut Client, shore: &Shore, turn: u64, start: Tile, runner: Option<Runner>, hands: &mut Rng, tally: &mut Tally) {
    let begin = turn * EVERY_MS;
    let end = begin + TAKES_MS;
    let (mut stand, mut fish, mut under, mut tap_at) = (start, 0, false, None);
    // Somebody who stands still throws in anywhere, whale or not.
    let mut go = match runner {
        Some(runner) => shore.best(start, begin + runner.sets_out, runner),
        None => Some((begin, start, *shore.0[&start].last().unwrap())),
    };
    for now in (begin..end).step_by(10) {
        if let Some((there, at, to)) = go.filter(|go| now >= go.0) {
            let s = g.players.get_mut(&c.id).unwrap();
            (s.motion.x, s.motion.y) = (middle(at).0 as u16, middle(at).1 as u16);
            g.handle(c.id, ClientMsg::Cast { x: middle(to).0 as u16, y: middle(to).1 as u16 }, there);
            (stand, go) = (at, None);
        }
        if now % TICK == 0 {
            g.tick(now);
        }
        for msg in c.read() {
            match msg {
                ServerMsg::Caught { species, .. } => {
                    tally.all += 1;
                    fish += under as u32;
                    tally.rare += (under && fish::get(species).unwrap().rarity as u8 >= SEEN_FROM) as u32;
                }
                ServerMsg::BiteOver { .. } => tally.lost += 1,
                _ => {}
            }
        }
        let Some(line) = &g.players[&c.id].line else { continue };
        if let LineState::Waiting { .. } = line.state {
            tap_at = None;
            let comes = (now..end).step_by(500).any(|t| whale::over(t, line.at.0 as i32, line.at.1 as i32));
            // The pool is gone, so the pup runs ahead of it again.
            if let Some(runner) = runner.filter(|_| !comes && now >= line.wet) {
                g.pull_in(c.id);
                go = shore.best(stand, now, runner);
            }
            continue;
        }
        (under, tally.fights) = (line.under, tally.fights + 10);
        let LineState::Reeling { reel, swing_from: from, .. } = &line.state else {
            if now >= *tap_at.get_or_insert(now + ANSWERS_MS) {
                g.handle(c.id, ClientMsg::StartReel, now);
                tap_at = None;
            }
            continue;
        };
        // Aims at the middle and is off by up to a tenth of a second.
        let (swing, from) = (reel.swing(), *from);
        let tap = *tap_at.get_or_insert_with(|| {
            let aims = (300..).find(|t| swing.marker(*t).abs_diff(swing.centre) < 4).unwrap() as u64;
            from + aims + hands.below(100) as u64 + hands.below(100) as u64 - 100
        });
        if now >= tap {
            g.handle(c.id, ClientMsg::Tap { t_ms: (now - from) as u16 }, now);
            tap_at = None;
        }
    }
    g.pull_in(c.id);
    tally.whale.push(fish);
}

#[test]
#[ignore = "it only tells numbers"]
fn how_much_a_ride_brings() {
    let mut g = game();
    let mut c = join(&mut g, "", "Rex", T0);
    let lake = Map::lake();
    let shore = Shore::of(&lake);
    // All around, in front of every water that the whale visits.
    let starts: Vec<Tile> = whale::waters().into_iter().map(|(x, y)| {
        let fishes = shore.0.iter().filter(|(_, reach)| !reach.is_empty()).map(|(at, _)| *at);
        fishes.min_by_key(|at| ((middle(*at).0 - x).pow(2) + (middle(*at).1 - y).pow(2), *at)).unwrap()
    }).collect();
    let realm = |at: Tile| lake.realm(middle(at).0, middle(at).1);
    let mut hands = Rng::new(5);
    let perfect = Runner { sets_out: 0, thinks: 500, detour: 1.0 };
    let usual = Runner { sets_out: 20_000, thinks: 2_500, detour: 1.4 };
    for (name, runner) in [("stands still", None), ("runs along", Some(usual)), ("knows its way from the start", Some(perfect))] {
        let mut tally = Tally::default();
        for n in 0..CROSSINGS {
            ride(&mut g, &mut c, &shore, T0 / EVERY_MS + 1 + n, starts[n as usize % starts.len()], runner, &mut hands, &mut tally);
        }
        let each = |n: u32| n as f32 / CROSSINGS as f32;
        let (sum, met) = (tally.whale.iter().sum::<u32>(), tally.whale.iter().filter(|n| **n > 0).count() as u32);
        for home in REALMS {
            let waters: Vec<(i32, i32)> = whale::waters().into_iter().filter(|at| lake.realm(at.0, at.1) == home).collect();
            // Every crossing that began on this island, and those that reached its waters.
            let all: Vec<usize> = (0..tally.whale.len()).filter(|n| realm(starts[n % starts.len()]) == home).collect();
            let comes = |n: &&usize| {
                let begin = (T0 / EVERY_MS + 1 + **n as u64) * EVERY_MS;
                (begin..begin + TAKES_MS).step_by(1000).any(|now| waters.iter().any(|at| whale::over(now, at.0, at.1)))
            };
            let near: Vec<usize> = all.iter().filter(comes).copied().collect();
            let mean = |of: &[usize]| of.iter().map(|n| tally.whale[*n]).sum::<u32>() as f32 / of.len() as f32;
            println!("  on {home:?}: {:.1} in each of {} crossings, {:.1} in the {} that come to its waters", mean(&all), all.len(), mean(&near), near.len());
        }
        println!(
            "{name}: {:.1} fish of the whale in a crossing, {:.1} when there are any, at most {}, none in {:.0} %, {:.0} % of them rare; {:.1} fish in all, {:.2} lost, {:.1} s on the line for each",
            each(sum), sum as f32 / met as f32, tally.whale.iter().max().unwrap(), 100.0 - each(met) * 100.0,
            tally.rare as f32 * 100.0 / sum as f32, each(tally.all), each(tally.lost),
            tally.fights as f32 / 1000.0 / (tally.all + tally.lost) as f32,
        );
    }
}
