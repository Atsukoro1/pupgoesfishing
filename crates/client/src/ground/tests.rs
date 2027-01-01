use super::*;
use crate::scene::place::Place;
use pup_shared::isle::{Edit, ITEMS, Isle, Make, NO_FISH, Rules, Thing};
use pup_shared::rng::Rng;

/// One number for everything that was painted (FNV-1a).
fn sum(g: &Ground) -> u64 {
    let land = g.land.iter().flat_map(|p| p.to_le_bytes());
    let all = land.chain(g.depth.iter().copied()).chain(g.warm.iter().copied());
    all.fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01B3))
}

#[test]
fn the_islands_look_as_they_always_did() {
    assert_eq!(sum(&Ground::paint(&Map::lake())), 16_598_099_159_814_720_048);
}

/// An isle of the largest size, painted at random in strokes and patches.
fn painted_at_random(rng: &mut Rng) -> Isle {
    let mut isle = Isle::new(rng.below(1000));
    isle.follow(&Edit::Grow(2));
    isle.follow(&Edit::Climate(rng.below(3) as u8));
    for _ in 0..rng.range(4, 60) {
        stroke(&mut isle, rng);
    }
    isle
}

/// One change of the ground, and the tiles that it names.
fn stroke(isle: &mut Isle, rng: &mut Rng) -> Vec<(i32, i32)> {
    let codes = [0, 0, 1, 1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 10, 11, 12, 14, 17, 20, 23];
    let code = codes[rng.below(codes.len() as u32) as usize];
    let (mut x, mut y) = (rng.range(24, 71), rng.range(18, 53));
    let (wide, long) = (rng.range(1, 4), rng.range(1, 14));
    let mut tiles = Vec::new();
    for _ in 0..long {
        tiles.extend((0..wide * wide).map(|n| ((x + n % wide) as u8, (y + n / wide) as u8, code)));
        match rng.below(3) {
            0 => x += 1,
            1 => x -= 1,
            _ => y += 1,
        }
    }
    let _ = isle.apply(&Edit::Ground(tiles.clone()), &Rules { owns: &|_| true, caught: &|_| true });
    tiles.iter().map(|t| (t.0 as i32, t.1 as i32)).collect()
}

/// A tree or a bush comes, or something goes.
fn plant(isle: &mut Isle, rng: &mut Rng) {
    let all = Rules { owns: &|_| true, caught: &|_| true };
    if rng.one_in(2) && !isle.things.is_empty() {
        let id = isle.things[rng.below(isle.things.len() as u32) as usize].id;
        isle.apply(&Edit::Take(id), &all).unwrap();
        return;
    }
    let kind = if rng.one_in(3) { Prop::Bush } else { Prop::CloudTree };
    let item = ITEMS.iter().position(|i| i.make == Make::Thing(kind)).unwrap() as u8;
    let (x, y) = (rng.range(384, 1150) as u16, rng.range(288, 860) as u16);
    let tree = Thing { id: 0, item, look: rng.below(12) as u8, flip: false, x, y, fish: NO_FISH };
    let _ = isle.apply(&Edit::Put(tree), &all);
}

#[test]
fn a_change_looks_as_if_everything_was_painted() {
    let mut rng = Rng::new(8);
    // A few isles by default; more with ISLES=20.
    let isles = std::env::var("ISLES").ok().and_then(|n| n.parse().ok()).unwrap_or(2);
    for n in 0..isles * 25 {
        let mut isle = painted_at_random(&mut rng);
        let mut ground = Ground::paint(&Map::of_isle(&isle, 1));
        let mut done = Vec::new();
        for _ in 0..12 {
            let (land, depth) = (ground.land.clone(), ground.depth.clone());
            let tiles = if rng.one_in(6) { Vec::new() } else { stroke(&mut isle, &mut rng) };
            if tiles.is_empty() || rng.one_in(9) {
                plant(&mut isle, &mut rng);
            }
            if rng.one_in(40) {
                isle.follow(&Edit::Climate(rng.below(3) as u8));
            }
            let [left, top, right, bottom] = ground.repaint(&Map::of_isle(&isle, 1), &tiles);
            for i in (0..land.len()).filter(|&i| land[i] != ground.land[i] || depth[i] != ground.depth[i]) {
                let (x, y) = (i as i32 % ground.w, i as i32 / ground.w);
                let inside = (left..right).contains(&x) && (top..bottom).contains(&y);
                assert!(inside, "isle {n}: {x},{y} changed outside of what was reported for {tiles:?}");
            }
            done.push(tiles);
        }
        let whole = Ground::paint(&Map::of_isle(&isle, 1));
        let same = |i: usize| whole.land[i] == ground.land[i] && whole.depth[i] == ground.depth[i];
        if let Some(i) = (0..whole.land.len()).find(|&i| !same(i)) {
            panic!("isle {n}: {},{} differs after {done:?}", i as i32 % ground.w, i as i32 / ground.w);
        }
        assert!(whole.warm == ground.warm);
    }
}

/// cargo test --release -p pup-client speed -- --ignored --nocapture
#[test]
#[ignore]
fn speed() {
    let mut rng = Rng::new(3);
    let mut isle = Isle::new(1);
    isle.follow(&Edit::Grow(2));
    let all: Vec<_> = (0..48 * 36).map(|n| ((24 + n % 48) as u8, (18 + n / 48) as u8)).collect();
    for part in all.chunks(300) {
        let code = |x: u8, y: u8| [1, 2, 6, 8, 3, 4, 11][(noise(x as i32, y as i32, 5, 3) * 7.0) as usize % 7];
        isle.follow(&Edit::Ground(part.iter().map(|&(x, y)| (x, y, code(x, y))).collect()));
    }
    let millis = |since: std::time::Instant| since.elapsed().as_secs_f64() * 1000.0;
    let map = Map::of_isle(&isle, 1);
    for (name, make) in [("the map of the lake", Map::lake as fn() -> Map), ("the map and all that is worked out from it", || Place::new(Map::lake()).map)] {
        let start = std::time::Instant::now();
        std::hint::black_box(make());
        println!("{name}: {:.1} ms", millis(start));
    }
    // The lake tells how fast this computer is just now.
    for (name, map) in [("the lake", &Map::lake()), ("a whole isle", &map)] {
        let mut best = f64::MAX;
        for _ in 0..8 {
            let start = std::time::Instant::now();
            std::hint::black_box(Ground::paint(map));
            best = best.min(millis(start));
        }
        println!("{name}: {best:.1} ms");
    }
    let mut ground = Ground::paint(&map);
    for (name, dx, dy) in [("a row", 1, 0), ("a column", 0, 1), ("a slope", 1, 1)] {
        let mut times = Vec::new();
        for _ in 0..60 {
            let (x, y) = (rng.range(26, 58) as i32, rng.range(20, 40) as i32);
            let tiles: Vec<_> = (0..10).map(|n| (x + n * dx, y + n * dy)).collect();
            let code = [6, 1, 4, 0, 8, 9, 12][rng.below(7) as usize];
            isle.follow(&Edit::Ground(tiles.iter().map(|t| (t.0 as u8, t.1 as u8, code)).collect()));
            let map = Map::of_isle(&isle, 1);
            let start = std::time::Instant::now();
            std::hint::black_box(ground.repaint(&map, &tiles));
            times.push(millis(start));
        }
        times.sort_by(f64::total_cmp);
        println!("ten tiles in {name}: {:.2} ms, at most {:.2} ms", times[30], times[59]);
    }
}
