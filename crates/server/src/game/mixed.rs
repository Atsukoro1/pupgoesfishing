//! Boats, shops, the sleeper, leashes and the star whale at the same time: a pup
//! is never in two of them at once, and no end of one thing breaks another.

use super::tests::{Client, T0, game, join};
use super::*;
use pup_shared::boat::{at_mooring, mooring};
use pup_shared::map::Map;
use pup_shared::proto::{Dir, Goal, Pose};
use pup_shared::rng::Rng;
use pup_shared::room::place_of;
use pup_shared::sleeper::{in_reach, on, spot};
use pup_shared::together::{CAGE, KISS, LEASH, RIDE, in_reach as in_arms};
use pup_shared::whale;

fn put(g: &mut Game, id: u32, (x, y): (i32, i32)) {
    g.players.get_mut(&id).unwrap().motion = Motion { x: x as u16, y: y as u16, dir: Dir::Down, pose: Pose::Stand };
}

fn goes(g: &mut Game, c: &Client, to: u32, now: u64) {
    g.handle(c.id, ClientMsg::Travel(if to == LAKE { Goal::Lake } else { Goal::Isle(to) }), now);
}

/// Biscuit rows and Mochi sits with it, a little way out on the lake.
fn two_afloat(now: u64) -> (Game, Client, Client) {
    let mut g = game();
    let (a, b) = (join(&mut g, "", "Biscuit", now), join(&mut g, "", "Mochi", now));
    let at = mooring(0).stand;
    put(&mut g, a.id, at);
    put(&mut g, b.id, (at.0 + 12, at.1));
    g.handle(a.id, ClientMsg::Rent, now);
    g.handle(b.id, ClientMsg::Offer { to: a.id, deed: RIDE }, now);
    g.handle(a.id, ClientMsg::Answer { from: b.id, deed: RIDE, yes: true }, now);
    let boat = g.boat_of(a.id).unwrap();
    assert_eq!(boat.guest, Some(b.id));
    for n in 1..8 {
        g.handle(a.id, ClientMsg::Row { x: boat.x, y: boat.y + n * 4, heading: 2, rows: true }, now + n as u64 * 100);
    }
    (g, a, b)
}

#[test]
fn a_rower_who_goes_to_a_friend_in_a_shop_leaves_nobody_on_the_lake() {
    for rower_goes in [true, false] {
        let (mut g, a, b) = two_afloat(T0);
        let c = join(&mut g, "", "Bonbon", T0);
        let (goer, stays) = if rower_goes { (&a, &b) } else { (&b, &a) };
        // Nobody steps out of a boat through a door.
        let door = rooms::door_of(&g.places.lake, 1);
        let at = g.players[&goer.id].motion;
        put(&mut g, goer.id, door);
        goes(&mut g, goer, place_of(1), T0 + 1_000);
        assert_eq!(g.players[&goer.id].place, LAKE);
        g.players.get_mut(&goer.id).unwrap().motion = at;
        put(&mut g, c.id, door);
        goes(&mut g, &c, place_of(1), T0 + 2_000);
        goes(&mut g, goer, place_of(1), T0 + 3_000);
        assert_eq!(g.players[&goer.id].place, place_of(1));
        assert!(g.boat_of(goer.id).is_none());
        if rower_goes {
            assert!(g.boats.is_empty() && at_mooring(g.spot_of(stays.id).unwrap()).is_some());
        } else {
            assert_eq!(g.boat_of(stays.id).unwrap().guest, None);
        }
        // There are no boats in a shop, and it comes out at the door.
        g.handle(goer.id, ClientMsg::Rent, T0 + 4_000);
        g.handle(goer.id, ClientMsg::Row { x: 50, y: 50, heading: 0, rows: true }, T0 + 4_000);
        g.handle(goer.id, ClientMsg::Ashore, T0 + 4_000);
        assert_eq!((g.players[&goer.id].place, g.boats.len()), (place_of(1), !rower_goes as usize));
        goes(&mut g, goer, LAKE, T0 + 5_000);
        let (x, y) = g.spot_of(goer.id).unwrap();
        assert!((x - door.0).abs() < 30 && (y - door.1).abs() < 30);
    }
}

#[test]
fn nobody_scratches_out_of_a_boat_or_a_shop() {
    let (mut g, a, _) = two_afloat(T0);
    let ear = spot(on(&g.places.lake).unwrap(), 0);
    let paws = |g: &mut Game, now: u64| {
        g.handle(a.id, ClientMsg::Scratch { ear: 0 }, now);
        g.sleeper.message()
    };
    put(&mut g, a.id, ear);
    assert_eq!(paws(&mut g, T0 + 1_000), None);
    g.handle(a.id, ClientMsg::Ashore, T0 + 2_000);
    put(&mut g, a.id, ear);
    g.players.get_mut(&a.id).unwrap().place = place_of(0);
    assert_eq!(paws(&mut g, T0 + 3_000), None);
    g.players.get_mut(&a.id).unwrap().place = LAKE;
    assert!(paws(&mut g, T0 + 4_000).is_some());
}

#[test]
fn under_the_whale_the_heart_gives_fish_of_the_night_soon() {
    let map = Map::lake();
    let all = (0..map.h * 2).flat_map(|y| (0..map.w * 2).map(move |x| (x * 8 + 4, y * 8 + 4)));
    let heart: Vec<_> = all.filter(|p| map.riches(p.0, p.1) == 2).collect();
    let (x, y) = heart[heart.len() / 2];
    // The next time that its pool comes there, and stays for a while.
    let now = (T0..).step_by(1_000).find(|now| (0..8).all(|n| whale::over(now + n * 1_000, x, y))).unwrap();
    let (mut g, a, _) = two_afloat(now - 1_000);
    let mut boat = g.boat_of(a.id).unwrap();
    (boat.x, boat.y) = (x as u16 - 40, y as u16);
    g.boats.get_mut(&a.id).unwrap().boat = boat;
    put(&mut g, a.id, boat.spot(a.id));
    g.handle(a.id, ClientMsg::Cast { x: x as u16, y: y as u16 }, now);
    let line = g.players[&a.id].line.as_ref().expect("no line");
    let water = waters(&g.places, false, LAKE, line, now);
    assert!(water.under && g.places.lake.riches(line.at.0 as i32, line.at.1 as i32) == 2);
    let bites = (0..100).map(|n| now + n * TICK_MS).find(|now| {
        g.tick(*now);
        matches!(g.players[&a.id].line.as_ref().unwrap().state, LineState::Bite { .. })
    });
    assert!(bites.is_some_and(|at| at < now + 6_000), "the whale wakes nothing in the heart");
}

/// What has to be true at any time, for everybody.
fn check(g: &Game, seen: &mut [usize; 6]) {
    for (id, s) in &g.players {
        let here = (s.motion.x as i32, s.motion.y as i32);
        let boat = g.boat_of(*id);
        let held = g.holds.iter().find(|(held, h)| *held == id || h.by == *id);
        if let Some((held, h)) = held {
            assert_eq!(g.players[held].place, g.players[&h.by].place, "held from afar");
        }
        let shop = of_place(s.place).is_some();
        seen[0] += boat.is_some() as usize;
        seen[1] += shop as usize;
        seen[2] += held.is_some() as usize;
        if let Some(boat) = boat {
            assert!(s.place == LAKE && held.is_none() && boat.spot(*id) == here && s.motion.pose == Pose::Sit, "{boat:?} {:?}", s.motion);
            assert!(g.boats.values().filter(|a| a.boat.holds(*id)).count() == 1);
        } else {
            assert!(g.places.map(s.place).walkable(here.0, here.1), "stands in {here:?} of {}", s.place);
        }
        assert!(!shop || s.line.is_none(), "a line in a shop");
    }
}

/// The sleeper feels with every tick who is still there.
fn check_ears(g: &Game, seen: &mut [usize; 6]) {
    for (ear, id) in g.sleeper.paws().into_iter().enumerate().filter(|(_, id)| *id != 0) {
        let s = &g.players[&id];
        let at = on(&g.places.lake).unwrap();
        assert!(s.place == LAKE && g.boat_of(id).is_none() && in_reach(at, ear, (s.motion.x as i32, s.motion.y as i32)));
        seen[3] += 1;
    }
}

#[test]
fn nobody_is_in_two_things_at_once() {
    let mut rng = Rng::new(15);
    let mut g = game();
    let mut pups: Vec<Client> = (0..6).map(|n| join(&mut g, "", &format!("Pup {n}"), T0)).collect();
    let (mut now, mut seen) = (T0, [0; 6]);
    let sleeper = on(&g.places.lake).unwrap();
    for _ in 0..40_000 {
        now += TICK_MS;
        let id = pups[rng.below(6) as usize].id;
        // Most of them ask whom they can reach.
        let near = |other: u32| in_arms(g.spot_of(id).unwrap(), g.spot_of(other).unwrap());
        let other = (0..6).map(|_| pups[rng.below(6) as usize].id).find(|other| *other != id && near(*other)).unwrap_or(pups[0].id);
        let (place, m) = { let s = &g.players[&id]; (s.place, s.motion) };
        let free = g.boat_of(id).is_none() && place == LAKE && !g.holds.iter().any(|(held, h)| *held == id || h.by == id);
        let afloat = [id, other].iter().any(|id| g.boat_of(*id).is_some());
        let deed = if afloat { RIDE } else { [LEASH, CAGE, KISS][rng.below(3) as usize] };
        match rng.below(15) {
            // Pups get to where something happens faster than by walking.
            0 if free => put(&mut g, id, mooring(rng.below(2) as usize).stand),
            1 if free => put(&mut g, id, spot(sleeper, rng.below(2) as usize)),
            2 if free => {
                let door = rooms::door_of(&g.places.lake, rng.below(5) as u8);
                put(&mut g, id, door);
            }
            3 => g.handle(id, ClientMsg::Rent, now),
            4 => g.handle(id, ClientMsg::Ashore, now),
            5 => {
                let to = [place_of(rng.below(5) as u8), LAKE, g.players[&id].who()][rng.below(3) as usize];
                g.handle(id, ClientMsg::Travel(if to == LAKE { Goal::Lake } else { Goal::Isle(to) }), now);
            }
            6 | 7 => g.handle(id, ClientMsg::Offer { to: other, deed }, now),
            8 | 13 => {
                let asked = g.offers.iter().find(|(_, o)| o.to == id).map(|(from, o)| (*from, o.deed));
                if let Some((from, deed)) = asked {
                    g.handle(id, ClientMsg::Answer { from, deed, yes: true }, now);
                }
            }
            9 => g.handle(id, ClientMsg::Free(other), now),
            10 => (0..2).for_each(|ear| g.handle(id, ClientMsg::Scratch { ear }, now)),
            11 => {
                let (dx, dy) = (rng.below(120) as i32 - 60, rng.below(120) as i32 - 60);
                g.handle(id, ClientMsg::Cast { x: (m.x as i32 + dx).max(0) as u16, y: (m.y as i32 + dy).max(0) as u16 }, now);
            }
            12 => {
                let Some(boat) = g.boat_of(id) else { continue };
                g.handle(id, ClientMsg::Row { x: boat.x, y: boat.y + 6, heading: 2, rows: true }, now);
            }
            _ => {
                let to = Motion { x: m.x + 3, pose: Pose::Walk, ..m };
                g.handle(id, ClientMsg::Move(to), now);
            }
        }
        // Somebody who asks too much at once only has to wait.
        let busy = g.boats.values().any(|a| a.boat.guest.is_some());
        seen[4] += busy as usize;
        check(&g, &mut seen);
        g.tick(now);
        g.pauses.clear();
        pups.iter_mut().for_each(|c| drop(c.read()));
        check(&g, &mut seen);
        check_ears(&g, &mut seen);
        seen[5] += g.players.values().any(|s| s.line.is_some()) as usize;
    }
    assert_eq!(g.players.len(), 6);
    println!("{seen:?}");
    assert!(seen.iter().all(|n| *n > 100), "too little happened: {seen:?}");
    // Everybody is somewhere sensible when it is over.
    let accounts: Vec<_> = g.players.values().map(|s| s.account).collect();
    g.shut_down(now);
    for account in accounts {
        if let Some((x, y)) = g.db.place_of(account) {
            assert!(g.places.lake.walkable(x as i32, y as i32), "{x} {y}");
        }
    }
}
