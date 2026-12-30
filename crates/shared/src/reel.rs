//! The reeling minigame. A marker swings across a bar and the player taps when
//! it is inside the target. Three hits land the fish, three misses lose it.
//!
//! Everything follows from the seed and the tap times, so the server replays
//! the same game from the taps instead of trusting a score from the browser.

use crate::rng::Rng;

pub const BAR: u32 = 1000;
pub const HITS_TO_LAND: u32 = 3;
pub const MISSES_TO_LOSE: u32 = 3;
/// How long the player has to react to a bite before the pup handles it alone.
pub const BITE_WINDOW_MS: u64 = 4_000;
/// A reel with no tap for this long counts as lost.
pub const TAP_TIMEOUT_MS: u64 = 12_000;
/// Allowed difference between the reported tap time and the server's clock.
pub const TAP_TOLERANCE_MS: u64 = 1_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swing {
    pub period_ms: u32,
    pub centre: u32,
    pub half_width: u32,
}

impl Swing {
    /// Marker position on the bar, `0..=BAR`, going back and forth.
    pub fn marker(&self, t_ms: u32) -> u32 {
        let phase = (t_ms % self.period_ms) * 2 * BAR / self.period_ms;
        if phase <= BAR { phase } else { 2 * BAR - phase }
    }

    /// 40 at the edge of the target, 100 in the middle, `None` outside it.
    fn score(&self, t_ms: u32) -> Option<u32> {
        let off = self.marker(t_ms).abs_diff(self.centre);
        (off <= self.half_width).then(|| 40 + 60 * (self.half_width - off) / self.half_width)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Hit,
    Miss,
    /// The fish is on the dock. Carries the quality, `0..=100`.
    Landed(u32),
    Lost,
}

#[derive(Clone, Debug)]
pub struct Reel {
    seed: u32,
    attempt: u32,
    pub hits: u32,
    pub misses: u32,
    score: u32,
}

impl Reel {
    pub fn new(seed: u32) -> Self {
        Self { seed, attempt: 0, hits: 0, misses: 0, score: 0 }
    }

    /// The swing to tap on now. It gets faster and narrower with every hit.
    pub fn swing(&self) -> Swing {
        let mut rng = Rng::new((self.seed as u64) << 8 | self.attempt as u64);
        Swing {
            period_ms: 2_000 - 300 * self.hits - rng.below(200),
            centre: rng.range(200, 800),
            half_width: 120 - 20 * self.hits,
        }
    }

    /// `t_ms` is the time since this swing appeared.
    pub fn tap(&mut self, t_ms: u32) -> Step {
        let score = self.swing().score(t_ms);
        self.attempt += 1;
        match score {
            Some(points) => {
                self.hits += 1;
                self.score += points;
                if self.hits == HITS_TO_LAND {
                    // Each miss costs a tenth of the quality.
                    let average = self.score / HITS_TO_LAND;
                    Step::Landed(average * (10 - self.misses) / 10)
                } else {
                    Step::Hit
                }
            }
            None => {
                self.misses += 1;
                if self.misses == MISSES_TO_LOSE { Step::Lost } else { Step::Miss }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First moment at which the marker is on the centre of the target.
    fn perfect(s: &Swing) -> u32 {
        (0..s.period_ms).min_by_key(|&t| s.marker(t).abs_diff(s.centre)).unwrap()
    }

    fn outside(s: &Swing) -> u32 {
        (0..s.period_ms).find(|&t| s.score(t).is_none()).unwrap()
    }

    #[test]
    fn perfect_taps_land_a_perfect_fish() {
        for seed in 0..500 {
            let mut reel = Reel::new(seed);
            assert_eq!(reel.tap(perfect(&reel.swing())), Step::Hit);
            assert_eq!(reel.tap(perfect(&reel.swing())), Step::Hit);
            let Step::Landed(q) = reel.tap(perfect(&reel.swing())) else { panic!("not landed") };
            assert!((97..=100).contains(&q), "quality {q}");
        }
    }

    #[test]
    fn three_misses_lose_the_fish() {
        let mut reel = Reel::new(9);
        assert_eq!(reel.tap(outside(&reel.swing())), Step::Miss);
        assert_eq!(reel.tap(outside(&reel.swing())), Step::Miss);
        assert_eq!(reel.tap(outside(&reel.swing())), Step::Lost);
    }

    #[test]
    fn a_miss_lowers_the_quality() {
        let mut reel = Reel::new(5);
        reel.tap(outside(&reel.swing()));
        reel.tap(perfect(&reel.swing()));
        reel.tap(perfect(&reel.swing()));
        let Step::Landed(q) = reel.tap(perfect(&reel.swing())) else { panic!("not landed") };
        assert!(q <= 90);
    }
}
