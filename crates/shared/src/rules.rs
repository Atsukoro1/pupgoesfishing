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

/// Chance weight. `quality` is 0 for idle fishing and up to 100 for a perfect
/// reel, which makes rarer fish up to five times as likely to be picked.
fn weight(rarity: Rarity, quality: u32) -> u32 {
    let (base, boost) = match rarity {
        Rarity::Common => (1000, 0),
        Rarity::Uncommon => (450, 1),
        Rarity::Rare => (120, 2),
        Rarity::Epic => (60, 3),
        Rarity::Legendary => (20, 4),
    };
    base * (100 + quality.min(100) * boost) / 100
}

pub fn roll(c: &Conditions, quality: u32, rng: &mut Rng) -> Option<Catch> {
    let all = fish::species_of(c.location);
    let total: u32 = all.iter().filter(|s| bites(s, c)).map(|s| weight(s.rarity, quality)).sum();
    if total == 0 {
        return None;
    }
    let mut pick = rng.below(total);
    for (row, s) in all.iter().enumerate().filter(|(_, s)| bites(s, c)) {
        let w = weight(s.rarity, quality);
        if pick < w {
            // Average of two rolls: middling sizes are usual, records are not.
            let (lo, hi) = (s.min_mm as u32, s.max_mm as u32);
            let size = (rng.range(lo, hi) + rng.range(lo, hi)) / 2;
            return Some(Catch {
                species: c.location * IDS_PER_LOCATION + row as u16,
                size_mm: size as u16,
                shiny: rng.one_in(SHINY_ONE_IN),
            });
        }
        pick -= w;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fish::zone;

    const TIMES: [u8; 4] = [time::DAWN, time::DAY, time::DUSK, time::NIGHT];
    const ZONES: [u8; 3] = [zone::SHORE, zone::REEDS, zone::DEEP];

    #[test]
    fn something_common_always_bites() {
        for time in TIMES {
            for zone in ZONES {
                for raining in [false, true] {
                    let c = Conditions { location: 0, zone, time, raining };
                    let n = fish::species_of(0)
                        .iter()
                        .filter(|s| s.rarity == Rarity::Common && bites(s, &c))
                        .count();
                    assert!(n >= 4, "only {n} common fish for {c:?}");
                }
            }
        }
    }

    #[test]
    fn every_fish_can_be_caught_and_rolls_are_valid() {
        let mut rng = Rng::new(7);
        let mut seen = [false; 100];
        for time in TIMES {
            for zone in ZONES {
                for raining in [false, true] {
                    let c = Conditions { location: 0, zone, time, raining };
                    for _ in 0..20_000 {
                        let got = roll(&c, 100, &mut rng).unwrap();
                        let s = fish::get(got.species).unwrap();
                        assert!(bites(s, &c));
                        assert!((s.min_mm..=s.max_mm).contains(&got.size_mm));
                        assert!(value(&got) > 0);
                        seen[got.species as usize] = true;
                    }
                }
            }
        }
        let missing: Vec<_> =
            (0..100u16).filter(|&i| !seen[i as usize]).map(|i| fish::get(i).unwrap().name).collect();
        assert!(missing.is_empty(), "never caught: {missing:?}");
    }

    #[test]
    fn reeling_well_beats_idling() {
        let c = Conditions { location: 0, zone: zone::DEEP, time: time::NIGHT, raining: false };
        let rare = |quality| {
            let mut rng = Rng::new(42);
            (0..50_000)
                .filter(|_| {
                    let got = roll(&c, quality, &mut rng).unwrap();
                    fish::get(got.species).unwrap().rarity >= Rarity::Rare
                })
                .count()
        };
        assert!(rare(100) > rare(0) * 3 / 2);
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
