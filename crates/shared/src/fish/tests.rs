//! What every chapter of the book has to keep to.
//! One chapter: `cargo test -p pup-shared fish::tests::reeds`.

use super::*;
use std::collections::{HashMap, HashSet};

struct Plan {
    name: &'static str,
    /// Shape of the first fish. It stands for the chapter on the edge of the book.
    mascot: Shape,
    rarities: [usize; 5],
    shapes: &'static [(Shape, usize)],
    times: &'static [(u8, usize)],
    /// Kinds of water in its home, see `map::HOMES`.
    waters: u8,
    zones: &'static [(u8, usize)],
    weather: &'static [(Weather, usize)],
}

#[rustfmt::skip]
const PLANS: [Plan; 9] = [
    Plan {
        name: "reeds",
        mascot: Letter,
        rarities: [44, 30, 16, 8, 2],
        shapes: &[(Tiny, 5), (Slim, 3), (Deep, 2), (Round, 3), (Long, 3), (Eel, 3), (Flat, 3), (Whisker, 2), (Armored, 1), (Fancy, 1), (Frog, 10), (Boat, 10), (Letter, 10), (Duck, 8), (Shrimp, 5), (Snail, 4), (Turtle, 3), (Dogfish, 4), (Teapot, 1), (Leaf, 3), (Puffer, 1), (Crab, 4), (Axolotl, 3), (Umbrella, 1), (Jelly, 1), (Seahorse, 2), (Sock, 2), (Ray, 2)],
        times: &[(AL, 50), (DN, 6), (DN | DY, 15), (DN | DY | DK, 8), (DY, 4), (DK, 4), (DK | NT, 8), (NT, 5)],
        waters: S | R | D,
        zones: &[(R, 34), (S | R, 24), (S, 14), (AZ, 18), (D, 10)],
        weather: &[(Any, 88), (Clear, 5), (Rain, 7)],
    },
    Plan {
        name: "meadow",
        mascot: Turtle,
        rarities: [42, 30, 17, 9, 2],
        shapes: &[(Tiny, 4), (Slim, 3), (Deep, 3), (Round, 4), (Long, 2), (Eel, 2), (Flat, 3), (Whisker, 3), (Armored, 1), (Fancy, 3), (Frog, 3), (Boat, 1), (Letter, 3), (Duck, 6), (Shrimp, 3), (Snail, 8), (Turtle, 8), (Dogfish, 8), (Teapot, 9), (Leaf, 4), (Puffer, 4), (Crab, 3), (Axolotl, 3), (Umbrella, 2), (Cloud, 3), (Jelly, 1), (Seahorse, 2), (Sock, 1)],
        times: &[(AL, 41), (DY, 16), (DN | DY, 14), (DY | DK, 14), (DN, 2), (DK, 3), (DK | NT, 6), (NT, 4)],
        waters: S | D,
        zones: &[(S, 38), (S | R, 18), (S | D, 14), (AZ, 26), (D, 4)],
        weather: &[(Any, 84), (Clear, 13), (Rain, 3)],
    },
    Plan {
        name: "grove",
        mascot: Leaf,
        rarities: [40, 30, 18, 9, 3],
        shapes: &[(Tiny, 3), (Slim, 3), (Deep, 4), (Round, 4), (Long, 3), (Eel, 3), (Flat, 3), (Whisker, 3), (Armored, 3), (Fancy, 3), (Frog, 5), (Letter, 2), (Duck, 1), (Shrimp, 2), (Snail, 7), (Turtle, 5), (Dogfish, 5), (Teapot, 2), (Leaf, 14), (Puffer, 6), (Crab, 4), (Axolotl, 4), (Umbrella, 1), (Crescent, 1), (Angler, 1), (Jelly, 1), (Seahorse, 2), (Sock, 2), (Bones, 1), (Sword, 1), (Key, 1)],
        times: &[(AL, 42), (DK, 14), (DY | DK, 16), (DK | NT, 10), (DN | DK, 6), (DY, 6), (NT, 6)],
        waters: S | R | D,
        zones: &[(S, 22), (R, 20), (S | R, 20), (AZ, 22), (D, 16)],
        weather: &[(Any, 86), (Clear, 8), (Rain, 6)],
    },
    Plan {
        name: "campfire",
        mascot: Teapot,
        rarities: [38, 31, 18, 10, 3],
        shapes: &[(Tiny, 2), (Slim, 3), (Deep, 3), (Round, 4), (Long, 2), (Eel, 3), (Flat, 2), (Whisker, 3), (Armored, 2), (Fancy, 3), (Frog, 1), (Boat, 1), (Letter, 5), (Duck, 1), (Shrimp, 5), (Snail, 1), (Turtle, 2), (Dogfish, 8), (Teapot, 10), (Leaf, 2), (Puffer, 5), (Crab, 7), (Axolotl, 3), (Cloud, 2), (Crescent, 1), (Angler, 2), (Jelly, 2), (Squid, 2), (Seahorse, 3), (Sock, 3), (Bones, 1), (Sword, 1), (Key, 1), (Comet, 4)],
        times: &[(AL, 36), (DK | NT, 26), (NT, 12), (DK, 12), (DY | DK, 6), (DY, 5), (DN | DY, 3)],
        waters: S | D,
        zones: &[(S, 38), (S | D, 24), (D, 12), (AZ, 26)],
        weather: &[(Any, 86), (Clear, 12), (Rain, 2)],
    },
    Plan {
        name: "moon",
        mascot: Crescent,
        rarities: [34, 30, 21, 12, 3],
        shapes: &[(Tiny, 2), (Slim, 2), (Deep, 3), (Round, 3), (Long, 2), (Eel, 3), (Flat, 2), (Whisker, 2), (Armored, 2), (Fancy, 4), (Boat, 2), (Letter, 2), (Duck, 1), (Shrimp, 3), (Snail, 1), (Turtle, 2), (Dogfish, 2), (Teapot, 1), (Puffer, 1), (Crab, 1), (Axolotl, 2), (Cloud, 3), (Crescent, 13), (Angler, 9), (Jelly, 8), (Squid, 6), (Seahorse, 6), (Sock, 1), (Bones, 1), (Whale, 2), (Sword, 1), (Eye, 2), (Ray, 3), (Comet, 2)],
        times: &[(AL, 36), (NT, 26), (DK | NT, 16), (DN | NT, 12), (DY, 4), (DN | DY, 4), (DK, 2)],
        waters: D,
        zones: &[(D, 52), (S | D, 22), (AZ, 26)],
        weather: &[(Any, 82), (Clear, 15), (Rain, 3)],
    },
    Plan {
        name: "cold",
        mascot: Sock,
        rarities: [36, 30, 20, 11, 3],
        shapes: &[(Tiny, 2), (Slim, 2), (Deep, 3), (Round, 2), (Long, 4), (Eel, 3), (Flat, 2), (Whisker, 2), (Armored, 4), (Fancy, 2), (Boat, 1), (Letter, 2), (Shrimp, 4), (Snail, 1), (Turtle, 3), (Dogfish, 4), (Teapot, 3), (Puffer, 3), (Crab, 6), (Axolotl, 1), (Cloud, 4), (Crescent, 1), (Angler, 3), (Jelly, 3), (Squid, 3), (Seahorse, 2), (Sock, 10), (Bones, 9), (Whale, 5), (Sword, 4), (Ray, 2)],
        times: &[(AL, 48), (DN, 4), (DN | DY, 16), (DN | NT, 8), (NT, 8), (DY, 8), (DK, 2), (DY | DK, 6)],
        waters: S | D,
        zones: &[(D, 32), (S | D, 28), (S, 20), (AZ, 20)],
        weather: &[(Any, 86), (Clear, 10), (Rain, 4)],
    },
    Plan {
        name: "watchers",
        mascot: Key,
        rarities: [34, 30, 21, 12, 3],
        shapes: &[(Tiny, 1), (Slim, 2), (Deep, 3), (Round, 3), (Long, 4), (Eel, 4), (Flat, 4), (Whisker, 3), (Armored, 4), (Fancy, 2), (Frog, 2), (Letter, 3), (Shrimp, 1), (Snail, 4), (Turtle, 8), (Dogfish, 2), (Teapot, 2), (Puffer, 3), (Crab, 3), (Axolotl, 2), (Crescent, 1), (Angler, 4), (Jelly, 2), (Squid, 3), (Seahorse, 3), (Bones, 3), (Sword, 3), (Key, 11), (Eye, 9), (Ray, 1)],
        times: &[(AL, 50), (DK, 8), (DK | NT, 14), (NT, 8), (DN | DK, 8), (DY, 8), (DN | DY, 4)],
        waters: S | D,
        zones: &[(S, 34), (D, 22), (S | D, 20), (AZ, 24)],
        weather: &[(Any, 92), (Clear, 5), (Rain, 3)],
    },
    Plan {
        name: "rain",
        mascot: Umbrella,
        rarities: [38, 30, 19, 10, 3],
        shapes: &[(Tiny, 3), (Slim, 3), (Deep, 3), (Round, 3), (Long, 3), (Eel, 3), (Flat, 2), (Whisker, 2), (Armored, 1), (Fancy, 3), (Frog, 9), (Boat, 6), (Letter, 2), (Duck, 5), (Shrimp, 3), (Snail, 7), (Turtle, 1), (Dogfish, 3), (Leaf, 3), (Puffer, 2), (Crab, 2), (Axolotl, 7), (Umbrella, 11), (Cloud, 6), (Angler, 1), (Jelly, 2), (Squid, 2), (Ray, 2)],
        times: &[(AL, 63), (DN, 2), (DY, 7), (DK, 5), (NT, 5), (DN | DY, 8), (DK | NT, 10)],
        waters: S | R | D,
        zones: &[(S, 22), (R, 22), (D, 20), (S | R, 10), (AZ, 26)],
        weather: &[(Any, 45), (Rain, 55)],
    },
    Plan {
        name: "sky",
        mascot: Whale,
        rarities: [32, 29, 22, 13, 4],
        shapes: &[(Tiny, 2), (Slim, 2), (Deep, 2), (Round, 2), (Long, 3), (Eel, 2), (Flat, 2), (Whisker, 2), (Armored, 2), (Fancy, 4), (Boat, 1), (Letter, 2), (Duck, 2), (Turtle, 3), (Dogfish, 3), (Puffer, 2), (Umbrella, 3), (Cloud, 12), (Crescent, 4), (Angler, 2), (Jelly, 7), (Squid, 2), (Seahorse, 3), (Whale, 8), (Sword, 3), (Eye, 1), (Ray, 9), (Comet, 10)],
        times: &[(AL, 38), (DN, 6), (DN | DY, 10), (DY, 10), (DY | DK, 8), (DK, 6), (DK | NT, 10), (NT, 12)],
        waters: S | D,
        zones: &[(D, 28), (S | D, 26), (S, 20), (AZ, 26)],
        weather: &[(Any, 72), (Clear, 25), (Rain, 3)],
    },
];

const RARITIES: [Rarity; 5] = [Common, Uncommon, Rare, Epic, Legendary];

/// Words that may not stand in a name of a new chapter: plain colours, plain
/// sizes and the words of cheap fantasy.
const WORN_OUT: &str = "red orange yellow green blue purple violet pink brown black white grey gray golden gold silver \
    crimson scarlet azure emerald ruby sapphire amber tiny small little big large giant great huge old ancient young \
    magic magical mystic mystical enchanted cosmic shadow royal mighty epic legendary rare common super mega ultra \
    dark light bright shiny crystal rainbow happy sad cute angry fluffy cozy cosy fish";

fn words(name: &str) -> Vec<String> {
    name.to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

fn distance(a: u32, b: u32) -> i32 {
    [16, 8, 0].iter().map(|s| ((a >> s & 255) as i32 - (b >> s & 255) as i32).abs()).sum()
}

/// Extras that have no place on a shape.
fn fits(shape: Shape, extra: Extra) -> bool {
    match extra {
        Scarf | Satchel => !matches!(shape, Jelly | Umbrella | Comet | Eye | Squid),
        Spectacles => !matches!(shape, Eye | Crescent | Bones | Key),
        Lure => !matches!(shape, Angler | Crab | Jelly | Boat | Teapot | Squid | Umbrella | Crescent | Eye | Comet | Seahorse),
        Steam => !matches!(shape, Eye | Umbrella | Crescent),
        Moustache => shape != Eye,
        Icicles => shape != Umbrella,
        _ => true,
    }
}

/// Loud patterns hide what these shapes are.
fn suits(shape: Shape, pattern: Pattern) -> bool {
    match shape {
        Cloud => !matches!(pattern, Stripes | Bands | Scales | Checks | Rings | Zigzag | Knit | Scribble),
        Bones => !matches!(pattern, Spots | Scales | Checks | Rings | Zigzag | Hearts | Starry | Scribble),
        Comet => !matches!(pattern, Scales | Checks | Rings | Zigzag | Scribble | Hearts | Knit),
        _ => true,
    }
}

/// Collects everything that is wrong, so that a writer sees it all at once.
fn problems(chapter: usize) -> Vec<String> {
    let plan = &PLANS[chapter - 1];
    let rows = &LAKE[chapter * CHAPTER..][..CHAPTER];
    let mut out = Vec::new();
    let mut count = |what: &str, want: usize, is: usize| {
        if want != is {
            out.push(format!("{what}: {is} instead of {want}"));
        }
    };
    for (rarity, want) in RARITIES.into_iter().zip(plan.rarities) {
        count(&format!("{rarity:?}"), want, rows.iter().filter(|s| s.rarity == rarity).count());
    }
    for &(shape, want) in plan.shapes {
        count(&format!("{shape:?}"), want, rows.iter().filter(|s| s.shape == shape).count());
    }
    for &(times, want) in plan.times {
        count(&format!("times {times}"), want, rows.iter().filter(|s| s.times == times).count());
    }
    for &(zones, want) in plan.zones {
        count(&format!("zones {zones}"), want, rows.iter().filter(|s| s.zones == zones).count());
    }
    for &(weather, want) in plan.weather {
        count(&format!("{weather:?}"), want, rows.iter().filter(|s| s.weather == weather).count());
    }

    // At home, something of every rarity bites at every hour in any weather.
    for time in [DN, DY, DK, NT] {
        for zone in [S, R, D].into_iter().filter(|z| plan.waters & z != 0) {
            for wrong in [Rain, Clear] {
                for (rarity, least) in RARITIES.into_iter().zip([8, 5, 3, 1, 1]) {
                    let bites = |s: &&Species| {
                        s.rarity == rarity && s.times & time != 0 && s.zones & zone != 0 && s.weather != wrong
                    };
                    let n = rows.iter().filter(bites).count();
                    if n < least {
                        let sky = if wrong == Rain { "dry" } else { "rain" };
                        out.push(format!("only {n} {rarity:?} at time {time} in zone {zone}, {sky}; {least} needed"));
                    }
                }
            }
        }
    }

    let mut order = rows.iter().map(|s| s.rarity).collect::<Vec<_>>();
    order.sort();
    if rows.iter().map(|s| s.rarity).ne(order) {
        out.push("rows are not sorted from common to legendary".into());
    }

    if rows[0].shape != plan.mascot {
        out.push(format!("the first fish has to be a {:?}", plan.mascot));
    }
    for pair in rows.windows(2) {
        if pair[0].shape == pair[1].shape {
            out.push(format!("{} and {} stand side by side and are both {:?}", pair[0].name, pair[1].name, pair[0].shape));
        }
    }

    // Looks.
    let mut pairs: HashMap<_, usize> = HashMap::new();
    let mut looks = HashSet::new();
    let mut patterns: HashMap<_, usize> = HashMap::new();
    for s in rows {
        *patterns.entry(s.pattern as u8).or_default() += 1;
        let pair = pairs.entry((s.shape as u8, s.pattern as u8)).or_default();
        *pair += 1;
        if *pair > 2 {
            out.push(format!("{}: the third {:?} with {:?}", s.name, s.shape, s.pattern));
        }
        if !looks.insert((s.shape as u8, s.pattern as u8, s.extra.map(|e| e as u8))) {
            out.push(format!("{}: same shape, pattern and extra as another fish", s.name));
        }
        if let Some(extra) = s.extra
            && !fits(s.shape, extra)
        {
            out.push(format!("{}: {extra:?} has no place on {:?}", s.name, s.shape));
        }
        if !suits(s.shape, s.pattern) {
            out.push(format!("{}: {:?} is too loud for {:?}", s.name, s.pattern, s.shape));
        }
        let [body, belly, accent] = s.colors;
        if distance(body, accent) < 110 {
            out.push(format!("{}: body and accent look the same", s.name));
        }
        if distance(body, belly) < 60 {
            out.push(format!("{}: body and belly look the same", s.name));
        }
        if matches!(s.pattern, Glow | Opal) && s.rarity < Rare {
            out.push(format!("{}: {:?} is for rare fish", s.name, s.pattern));
        }
        if s.extra == Some(Crown) && s.rarity < Epic {
            out.push(format!("{}: a crown is for epic and legendary fish", s.name));
        }
        if s.rarity >= Epic && s.times == DN {
            out.push(format!("{}: hardly anybody is up at dawn, no epic fish only then", s.name));
        }
        if s.rarity == Legendary && s.extra.is_none() {
            out.push(format!("{}: a legendary fish needs an extra", s.name));
        }
        if !(20..=40_000).contains(&s.min_mm) || s.max_mm > 40_000 || (s.max_mm as u32) * 10 < s.min_mm as u32 * 12 {
            out.push(format!("{}: strange size", s.name));
        }
    }
    if let Some((_, n)) = patterns.iter().find(|(_, n)| **n > 14) {
        out.push(format!("one pattern is used {n} times, 14 are allowed"));
    }
    let fresh = rows.iter().filter(|s| s.pattern as u8 > Glow as u8).count();
    if fresh < 45 {
        out.push(format!("only {fresh} fish have one of the new patterns, 45 needed"));
    }
    let extras = rows.iter().filter(|s| s.extra.is_some()).count();
    if !(28..=38).contains(&extras) {
        out.push(format!("{extras} extras, 28 to 38 wanted"));
    }

    // Names.
    let small = ["the", "a", "an", "of", "and", "in", "on", "at", "to", "for", "no", "not", "with", "it", "is", "one"];
    let mut used: HashMap<String, usize> = HashMap::new();
    let mut openers: HashMap<String, usize> = HashMap::new();
    for s in rows {
        let all = words(s.name);
        let long = s.name.chars().count();
        if !(3..=24).contains(&long) {
            out.push(format!("{}: {long} letters, 3 to 24 allowed", s.name));
        }
        if s.name != s.name.trim() || !s.name.chars().all(|c| c.is_ascii_alphanumeric() || " '-,.?!&:".contains(c)) {
            out.push(format!("{}: only plain letters, digits and ' - , . ? ! & :", s.name));
        }
        for w in &all {
            if WORN_OUT.split_whitespace().any(|worn| worn == w) {
                out.push(format!("{}: the word {w} is worn out", s.name));
            }
            if !small.contains(&w.as_str()) {
                let n = used.entry(w.clone()).or_default();
                *n += 1;
                if *n == 4 {
                    out.push(format!("{}: the word {w} for the fourth time", s.name));
                }
            }
        }
        *openers.entry(all.first().cloned().unwrap_or_default()).or_default() += 1;
    }
    for (word, n) in openers {
        let most = if word == "the" { 12 } else { 3 };
        if n > most {
            out.push(format!("{n} names begin with {word}, {most} are allowed"));
        }
    }
    out
}

fn check(name: &str) {
    let chapter = PLANS.iter().position(|p| p.name == name).unwrap() + 1;
    let wrong = problems(chapter);
    assert!(wrong.is_empty(), "{} problems in {name}:\n  {}", wrong.len(), wrong.join("\n  "));
}

macro_rules! chapters {
    ($($name:ident)*) => { $(#[test] fn $name() { check(stringify!($name)); })* };
}
chapters!(reeds meadow grove campfire moon cold watchers rain sky);

#[test]
fn names_differ_and_rows_are_valid() {
    let mut names: HashMap<Vec<String>, &str> = HashMap::new();
    for s in &LAKE {
        // "Teapot, Upset" and "Upset Teapot" are the same name.
        let mut key: Vec<_> = words(s.name).into_iter().filter(|w| w != "the" && w != "a").collect();
        key.sort();
        if let Some(other) = names.insert(key, s.name) {
            panic!("{} and {other} are the same name", s.name);
        }
        assert!(s.min_mm < s.max_mm, "{} has an empty size range", s.name);
        assert!(s.times != 0 && s.times <= time::ALL, "{}", s.name);
        assert!(s.zones != 0 && s.zones <= zone::ALL, "{}", s.name);
    }
}

#[test]
fn no_two_fish_look_alike() {
    for (n, a) in LAKE.iter().enumerate() {
        for b in &LAKE[..n] {
            let same = a.shape == b.shape && a.pattern == b.pattern && a.extra == b.extra;
            let far: i32 = a.colors.iter().zip(b.colors).map(|(&a, b)| distance(a, b)).sum();
            assert!(!same || far >= 95, "{} looks like {}", a.name, b.name);
        }
    }
}

#[test]
fn ids_resolve() {
    assert_eq!(get(0).unwrap().name, "Pond Minnow");
    assert_eq!(get(99).unwrap().name, "First Light");
    assert_eq!(get(100).unwrap().name, LAKE[100].name);
    assert!(get(999).is_some());
    assert!(get(1000).is_none());
}
