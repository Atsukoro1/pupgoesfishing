//! Clock, bite timing and catch rolls. Only the server rolls catches; the
//! client uses the same code for the clock and for showing fish details.

use crate::fish::{self, IDS_PER_LOCATION, Rarity, Species, Weather, time};
use crate::rng::Rng;

const HOUR_MS: u64 = 60 * 60 * 1000;
const DAY_MS: u64 = 24 * HOUR_MS;

/// Seconds until the next catch while the player is away working.
pub const IDLE_BITE_SECS: (u32, u32) = (45, 120);
/// Seconds until a bite after casting by hand.
pub const ACTIVE_BITE_SECS: (u32, u32) = (4, 12);
pub const SHINY_ONE_IN: u32 = 512;

/// Days from 1 January 1970 to a date.
fn day_number(year: u64, month: u64, day: u64) -> u64 {
    // Years that start in March have the leap day at the very end.
    let (y, m) = if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    365 * y + y / 4 - y / 100 + y / 400 + (153 * m + 2) / 5 + day - 1 - 719_468
}

/// Real time at the lake, in milliseconds since 1970. Every player shares the
/// clock of Prague, wherever they are: UTC+1, and UTC+2 between the last
/// Sundays of March and October, changing at 01:00 UTC.
pub fn lake_ms(unix_ms: u64) -> u64 {
    let mut year = 1970 + unix_ms / DAY_MS / 366;
    while day_number(year + 1, 1, 1) * DAY_MS <= unix_ms {
        year += 1;
    }
    let last_sunday = |month| {
        let end = day_number(year, month, 31);
        // 1 January 1970 was a Thursday.
        (end - (end + 4) % 7) * DAY_MS + HOUR_MS
    };
    let summer = (last_sunday(3)..last_sunday(10)).contains(&unix_ms);
    unix_ms + if summer { 2 * HOUR_MS } else { HOUR_MS }
}

/// Minute of the day at the lake, `0..1440`.
pub fn minute_of_day(unix_ms: u64) -> u32 {
    (lake_ms(unix_ms) % DAY_MS / 60_000) as u32
}

/// Age of the real moon: 0.0 is new, 0.5 full, and 1.0 new again.
pub fn moon_age(unix_ms: u64) -> f32 {
    const MONTH_MS: f64 = 29.530_588_853 * 86_400_000.0;
    const NEW_MOON_MS: f64 = 947_182_440_000.0; // 6 January 2000, 18:14 UTC
    ((unix_ms as f64 - NEW_MOON_MS) / MONTH_MS).rem_euclid(1.0) as f32
}

pub fn time_mask(minute: u32) -> u8 {
    match minute / 60 {
        5..=7 => time::DAWN,
        8..=16 => time::DAY,
        17..=19 => time::DUSK,
        _ => time::NIGHT,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Conditions {
    pub location: u16,
    /// One bit from `fish::zone`.
    pub zone: u8,
    /// One bit from `fish::time`.
    pub time: u8,
    pub raining: bool,
    /// The chapter whose fish like this water most, see `Map::home`.
    pub home: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Catch {
    pub species: u16,
    pub size_mm: u16,
    pub shiny: bool,
}

fn bites(s: &Species, c: &Conditions) -> bool {
    s.zones & c.zone != 0
        && s.times & c.time != 0
        && match s.weather {
            Weather::Any => true,
            Weather::Clear => !c.raining,
            Weather::Rain => c.raining,
        }
}

/// Chances of the five rarities in 10 000 when the pup fishes alone, and how
/// much a perfect reel adds to them: up to five times as many legendary fish.
/// How many species there are of a rarity does not matter.
const ODDS: [(u32, u32); 5] = [(7670, 0), (1940, 1), (320, 2), (53, 3), (17, 4)];
/// A fish that is not in the pup's book yet comes this much sooner than
/// another one of the same rarity,
const CURIOUS: u32 = 2;
/// and so does one in its home waters. Rain is at home wherever it falls.
const AT_HOME: u32 = 10;

/// The rarity from 0 to 4 that a bite turns out to be. Its luck is drawn when it
/// bites, anything up to `u32::MAX`; `quality` is 0 for idle fishing and up to
/// 100 for a perfect reel, which never makes it less rare.
fn rarity_of(luck: u32, quality: u32) -> usize {
    let chances = ODDS.map(|(base, boost)| base * (100 + quality.min(100) * boost));
    let all: u32 = chances.iter().sum();
    let mut pick = ((luck as u64 * all as u64) >> 32) as u32;
    for (rarity, chance) in chances.into_iter().enumerate() {
        if pick < chance {
            return rarity;
        }
        pick -= chance;
    }
    0
}

/// How rare the fish on the hook is at least, however it is reeled in.
pub fn at_least(luck: u32) -> u8 {
    rarity_of(luck, 0) as u8
}

/// Rolls a catch: how rare it is follows from `luck`, and then it is one of the
/// fish that bite here and now. `known` tells whether the pup caught a species
/// before.
pub fn roll(c: &Conditions, quality: u32, luck: u32, known: impl Fn(u16) -> bool, rng: &mut Rng) -> Option<Catch> {
    let all = fish::species_of(c.location);
    let id = |row: usize| c.location * IDS_PER_LOCATION + row as u16;
    let weight = |row: usize| {
        let chapter = row / fish::CHAPTER;
        let home = chapter == c.home as usize || chapter == fish::RAIN && c.raining;
        (if known(id(row)) { 1 } else { CURIOUS }) * (if home { AT_HOME } else { 1 })
    };
    let wanted = rarity_of(luck, quality);
    // Should nothing so rare bite here, something simpler does.
    for rarity in (0..=wanted).rev() {
        let here = || all.iter().enumerate().filter(|(_, s)| s.rarity as usize == rarity && bites(s, c));
        let mut pick = rng.below(here().map(|(row, _)| weight(row)).sum());
        for (row, s) in here() {
            let w = weight(row);
            if pick < w {
                // Average of two rolls: middling sizes are usual, records are not.
                let (lo, hi) = (s.min_mm as u32, s.max_mm as u32);
                let size = (rng.range(lo, hi) + rng.range(lo, hi)) / 2;
                return Some(Catch { species: id(row), size_mm: size as u16, shiny: rng.one_in(SHINY_ONE_IN) });
            }
            pick -= w;
        }
    }
    None
}

/// Coins for a catch: 75 % to 125 % of the rarity's price by size, five times
/// that for a shiny one.
pub fn value(c: &Catch) -> u32 {
    let Some(s) = fish::get(c.species) else { return 0 };
    let base = match s.rarity {
        Rarity::Common => 4,
        Rarity::Uncommon => 12,
        Rarity::Rare => 40,
        Rarity::Epic => 150,
        Rarity::Legendary => 800,
    };
    let span = (s.max_mm - s.min_mm) as u32;
    let over = c.size_mm.clamp(s.min_mm, s.max_mm) as u32 - s.min_mm as u32;
    let coins = base * (75 + 50 * over / span) / 100;
    coins * if c.shiny { 5 } else { 1 }
}

/// How many times its price the first fish of a kind pays.
const FIRST_TIMES: u32 = 3;

/// Coins that a pup gets for a catch. `first` is a kind it never had before.
pub fn reward(c: &Catch, first: bool) -> u32 {
    value(c) * if first { FIRST_TIMES } else { 1 }
}

/// A fish of a rarity from 0 to 4 is about one in this many, without and with
/// a perfect reel.
pub fn one_in(rarity: usize) -> [u32; 2] {
    [0, 100].map(|quality| {
        let chance = |(base, boost): (u32, u32)| base * (100 + quality * boost);
        let all: u32 = ODDS.into_iter().map(chance).sum();
        let this = chance(ODDS[rarity]);
        (all + this / 2) / this
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fish::zone;

    #[test]
    fn rarer_fish_are_rarer_and_pay_more() {
        let odds: Vec<_> = (0..5).map(one_in).collect();
        assert!(odds.is_sorted_by(|a, b| a[0] < b[0]), "{odds:?}");
        assert!(odds[2..].iter().all(|[alone, perfect]| perfect < alone), "{odds:?}");
        let mut best = 0;
        for rarity in [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary] {
            let row = fish::species_of(0).iter().position(|s| s.rarity == rarity).unwrap();
            let c = Catch { species: row as u16, size_mm: fish::species_of(0)[row].min_mm, shiny: false };
            assert!(value(&c) > best);
            assert_eq!(reward(&c, true), value(&c) * 3);
            assert_eq!(reward(&c, false), value(&c));
            best = value(&c);
        }
    }

    #[test]
    fn a_better_reel_never_makes_it_less_rare() {
        for n in 0..200_000u32 {
            let luck = n * 21_474;
            let all: Vec<_> = [0, 25, 50, 75, 100].map(|quality| rarity_of(luck, quality)).into();
            assert!(all.is_sorted(), "{all:?} for {luck}");
            assert_eq!(all[0], at_least(luck) as usize);
        }
        assert_eq!((at_least(0), at_least(u32::MAX)), (0, 4));
    }

    const TIMES: [u8; 4] = [time::DAWN, time::DAY, time::DUSK, time::NIGHT];
    const ZONES: [u8; 3] = [zone::SHORE, zone::REEDS, zone::DEEP];

    fn everywhere() -> impl Iterator<Item = Conditions> {
        TIMES.into_iter().flat_map(|time| {
            ZONES.into_iter().flat_map(move |zone| {
                [false, true].map(|raining| Conditions { location: 0, zone, time, raining, home: 0 })
            })
        })
    }

    #[test]
    fn every_rarity_bites_everywhere() {
        for c in everywhere() {
            for (rarity, least) in [60, 40, 25, 12, 8].into_iter().enumerate() {
                let n = fish::species_of(0).iter().filter(|s| s.rarity as usize == rarity && bites(s, &c)).count();

                assert!(n >= least, "only {n} of rarity {rarity} for {c:?}");
            }
        }
    }

    #[test]
    fn every_fish_can_be_caught_and_rolls_are_valid() {
        let mut rng = Rng::new(7);
        let mut seen = vec![false; fish::species_of(0).len()];
        for n in 0..8_000 {
            for c in everywhere() {
                // Known fish step back and every water has its turn, so this ends soon.
                let c = Conditions { home: (n % 10) as u8, ..c };
                let luck = rng.next_u64() as u32;
                let got = roll(&c, 100, luck, |id| seen[id as usize], &mut rng).unwrap();
                let s = fish::get(got.species).unwrap();
                assert!(bites(s, &c));
                assert!((s.min_mm..=s.max_mm).contains(&got.size_mm));
                assert!(value(&got) > 0);
                seen[got.species as usize] = true;
            }
        }
        let missing: Vec<_> =
            seen.iter().enumerate().filter(|(_, s)| !**s).map(|(i, _)| fish::get(i as u16).unwrap().name).collect();
        assert!(missing.is_empty(), "never caught: {missing:?}");
    }

    /// Coins and chances are those of the first version with 100 fish.
    #[test]
    fn the_odds_stay_as_they_were() {
        for (quality, coins, odds) in [(0, 8.27, [76.7, 19.4, 3.2, 0.53, 0.17]), (100, 16.04, [60.2, 30.1, 7.5, 1.62, 0.65])] {
            let mut rng = Rng::new(3);
            let (mut sum, mut seen, rolls) = (0, [0; 5], 480_000);
            for _ in 0..rolls / 24 {
                for c in everywhere() {
                    let luck = rng.next_u64() as u32;
                    let got = roll(&c, quality, luck, |id| id % 2 == 0, &mut rng).unwrap();
                    assert!(fish::get(got.species).unwrap().rarity as u8 >= at_least(luck));
                    sum += value(&Catch { shiny: false, ..got });
                    seen[fish::get(got.species).unwrap().rarity as usize] += 1;
                }
            }
            let mean = sum as f32 / rolls as f32;
            let parts = seen.map(|n| n as f32 * 100.0 / rolls as f32);
            println!("quality {quality}: {mean} coins, {parts:?}");
            assert!((mean / coins - 1.0).abs() < 0.04, "{mean} coins instead of {coins}");
            for (is, was) in parts.into_iter().zip(odds) {
                assert!((is / was - 1.0f32).abs() < 0.12, "{is} % instead of {was} %");
            }
        }
    }

    #[test]
    fn home_waters_are_worth_a_walk() {
        let mut rng = Rng::new(5);
        for home in 0..10 {
            let (zone, raining) = (if home == 5 { zone::DEEP } else { zone::SHORE }, home as usize == fish::RAIN);
            let c = Conditions { location: 0, zone, time: time::DUSK, raining, home };
            let at_home = (0..20_000)
                .filter(|_| {
                    let luck = rng.next_u64() as u32;
                    roll(&c, 0, luck, |_| true, &mut rng).unwrap().species / 100 == home as u16
                })
                .count();
            println!("chapter {home}: {} %", at_home / 200);
            assert!(at_home > 6_000, "only {at_home} fish of chapter {home} in its own water");
        }
    }

    #[test]
    fn clock_follows_prague_through_the_year() {
        // Seconds since 1970, taken from `TZ=Europe/Prague date`.
        for (unix, hour, minute) in [
            (0, 1, 0),
            (1_798_630_185, 12, 29),     // 30 December 2026
            (1_774_745_999, 1, 59),      // the last second of winter 2026
            (1_774_746_000, 3, 0),       // and the first of summer
            (1_792_889_999, 2, 59),      // the last second of summer 2026
            (1_792_890_000, 2, 0),       // and the first of winter
            (1_835_438_400, 13, 0),      // 29 February 2028
        ] {
            assert_eq!(minute_of_day(unix * 1000), hour * 60 + minute, "at {unix}");
        }
    }

    #[test]
    fn moon_is_full_when_it_was() {
        // 28 September 2015, 02:50 UTC, a lunar eclipse.
        let age = moon_age(1_443_408_600_000);
        assert!((age - 0.5).abs() < 0.03, "{age}");
    }

    #[test]
    fn parts_of_the_day_cover_it() {
        assert_eq!(time_mask(0), time::NIGHT);
        assert_eq!(time_mask(6 * 60), time::DAWN);
        assert_eq!(time_mask(12 * 60), time::DAY);
        assert_eq!(time_mask(18 * 60), time::DUSK);
        assert_eq!(time_mask(23 * 60), time::NIGHT);
    }
}
