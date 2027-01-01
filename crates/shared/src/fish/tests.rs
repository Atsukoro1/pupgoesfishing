//! What the table of fish has to keep to. That every fish is a real one is up
//! to whoever writes a row.

use super::*;
use std::collections::{HashMap, HashSet};

const RARITIES: [Rarity; 5] = [Common, Uncommon, Rare, Epic, Legendary];
/// Kinds of water in the home of every chapter, see `Island::homes`.
const WATERS: [u8; 10] = [AZ, AZ, S | D, AZ, S | D, D, S | D, S | D, AZ, S | D];

fn distance(a: u32, b: u32) -> i32 {
    [16, 8, 0].iter().map(|s| ((a >> s & 255) as i32 - (b >> s & 255) as i32).abs()).sum()
}

/// At home, something of every rarity bites at every hour in any weather.
#[test]
fn every_chapter_bites_at_home() {
    for (chapter, rows) in LAKE.chunks(CHAPTER).enumerate() {
        for time in [DN, DY, DK, NT] {
            for zone in [S, R, D].into_iter().filter(|z| WATERS[chapter] & z != 0) {
                for wrong in [Rain, Clear] {
                    for (rarity, least) in RARITIES.into_iter().zip([8, 5, 3, 1, 1]) {
                        let bites = |s: &&Species| {
                            s.rarity == rarity && s.times & time != 0 && s.zones & zone != 0 && s.weather != wrong
                        };
                        let n = rows.iter().filter(bites).count();
                        assert!(n >= least, "only {n} {rarity:?} in chapter {chapter} at time {time}, zone {zone}, not {wrong:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn chapters_go_from_common_to_legendary() {
    for (chapter, rows) in LAKE.chunks(CHAPTER).enumerate() {
        assert!(rows.is_sorted_by_key(|s| s.rarity), "chapter {chapter}");
        assert_eq!(CHAPTERS[chapter].mascot as usize / CHAPTER, chapter, "the mascot is from another chapter");
    }
}

#[test]
fn rows_are_valid() {
    let mut names = HashSet::new();
    for s in &LAKE {
        assert!(names.insert(s.name.to_lowercase()), "{} is there twice", s.name);
        assert!((3..=24).contains(&s.name.len()), "{} has {} letters", s.name, s.name.len());
        assert!(s.name.chars().all(|c| c.is_ascii_alphabetic() || " '-".contains(c)), "{}", s.name);
        assert!(s.min_mm >= 10 && s.max_mm as u32 * 10 >= s.min_mm as u32 * 12, "{} has a strange size", s.name);
        assert!(s.times != 0 && s.times <= time::ALL, "{}", s.name);
        assert!(s.zones != 0 && s.zones <= zone::ALL, "{}", s.name);
    }
}

#[test]
fn every_shape_and_pattern_is_used() {
    for shape in Shape::ALL {
        assert!(LAKE.iter().any(|s| s.shape == shape), "{shape:?}");
    }
    for pattern in Pattern::ALL {
        assert!(LAKE.iter().any(|s| s.pattern == pattern), "{pattern:?}");
    }
}

#[test]
fn no_two_fish_look_alike() {
    let mut groups: HashMap<_, Vec<&Species>> = HashMap::new();
    for s in &LAKE {
        groups.entry((s.shape, s.pattern)).or_default().push(s);
    }
    let mut same = Vec::new();
    for group in groups.values() {
        for (n, a) in group.iter().enumerate() {
            for b in &group[..n] {
                let far: i32 = a.colors.iter().zip(b.colors).map(|(&a, b)| distance(a, b)).sum();
                if far < 95 {
                    same.push(format!("{} looks like {} ({far})", a.name, b.name));
                }
            }
        }
    }
    assert!(same.is_empty(), "{}", same.join("\n"));
}

#[test]
fn ids_resolve() {
    assert_eq!(get(0).unwrap().name, "Common Minnow");
    assert_eq!(get(100).unwrap().name, LAKE[100].name);
    assert!(get(999).is_some());
    assert!(get(1000).is_none());
}
