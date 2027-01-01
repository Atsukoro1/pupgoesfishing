//! The reeling minigame. A marker swings across a bar and the player taps when
//! it is inside the target. A common fish takes one hit, a legendary one five,
//! and three snapped lines lose it. The better the taps, the likelier something
//! rarer takes the line after the last one, and then one more hit is needed.
//!
//! Everything follows from the seed and the tap times, so the server replays
//! the same game from the taps instead of trusting a score from the browser.

use crate::rng::Rng;

pub const BAR: u32 = 1000;
pub const MISSES_TO_LOSE: u32 = 3;
/// How long the player has to react to a bite before the pup handles it alone.
pub const BITE_WINDOW_MS: u64 = 4_000;
/// A reel with no tap for this long counts as lost.
pub const TAP_TIMEOUT_MS: u64 = 12_000;
/// Allowed difference between the reported tap time and the server's clock.
pub const TAP_TOLERANCE_MS: u64 = 1_000;
/// After the last hit the water is still for this long, before the fish jumps
/// out or something else takes the line. The browser waits, not the server.
pub const CALM_MS: u64 = 250;
/// So long the float stays under when something rarer has taken the line.
pub const DIVE_MS: u64 = 600;
/// What a hit beside the gold is worth for the quality, out of 100.
const GREEN: u32 = 50;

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

    /// The gold in the middle of the target reaches this far to both sides.
    pub fn half_gold(&self) -> u32 {
        self.half_width / 2
    }

    fn hit(&self, t_ms: u32) -> Option<Tap> {
        let off = self.marker(t_ms).abs_diff(self.centre);
        if off <= self.half_gold() {
            Some(Tap::Gold)
        } else {
            (off <= self.half_width).then_some(Tap::Green)
        }
    }
}

/// Where a tap was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    Miss,
    Green,
    Gold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The fish is still on the line.
    On,
    /// That was the last hit it took. Carries the quality, `0..=100`.
    Done(u32),
    Lost,
}

#[derive(Clone, Debug)]
pub struct Reel {
    seed: u32,
    attempt: u32,
    /// How rare the fish is that is on the line now, from 0 to 4.
    pub rarity: u8,
    /// Something rarer took the line. That happens only once.
    pub pulled: bool,
    /// How often it got away before, which makes the target wider.
    tired: u32,
    pub hits: u32,
    /// Lines that are snapped now.
    pub misses: u32,
    /// Every one that ever snapped, and what all hits were worth.
    snapped: u32,
    score: u32,
}

impl Reel {
    pub fn new(seed: u32, rarity: u8) -> Self {
        Self { seed, attempt: 0, rarity: rarity.min(4), pulled: false, tired: 0, hits: 0, misses: 0, snapped: 0, score: 0 }
    }

    /// The same fish again, after it got away with a float. Nothing else takes
    /// the line from it.
    pub fn again(seed: u32, rarity: u8, tired: u8) -> Self {
        Self { tired: tired as u32, pulled: true, ..Self::new(seed, rarity) }
    }

    /// How many hits this fish takes in all.
    pub fn needs(&self) -> u32 {
        self.rarity as u32 + 1
    }

    /// The swing to tap on now. It gets faster and narrower with every hit.
    pub fn swing(&self) -> Swing {
        let mut rng = Rng::new((self.seed as u64) << 8 | self.attempt as u64 & 0xFF);
        let hits = self.hits.min(4);
        Swing {
            period_ms: 2_000 - 160 * hits - rng.below(200),
            centre: rng.range(200, 800),
            half_width: (120 - 6 * hits + 20 * self.tired).min(200),
        }
    }

    /// `t_ms` is the time since this swing appeared.
    pub fn tap(&mut self, t_ms: u32) -> (Tap, Step) {
        let tap = self.swing().hit(t_ms).unwrap_or(Tap::Miss);
        self.attempt += 1;
        match tap {
            Tap::Miss => {
                self.misses += 1;
                self.snapped += 1;
                return (tap, if self.misses == MISSES_TO_LOSE { Step::Lost } else { Step::On });
            }
            Tap::Green => self.score += GREEN,
            Tap::Gold => {
                self.score += 100;
                // And it mends a line.
                self.misses = self.misses.saturating_sub(1);
            }
        }
        self.hits += 1;
        (tap, if self.hits >= self.needs() { Step::Done(self.quality()) } else { Step::On })
    }

    /// Each snapped line costs a tenth.
    fn quality(&self) -> u32 {
        self.score / self.hits.max(1) * 10u32.saturating_sub(self.snapped) / 10
    }

    /// Nothing but gold, and more than a lucky tap or two.
    pub fn flawless(&self) -> bool {
        self.hits >= 3 && self.quality() == 100
    }

    /// Something rarer took the line. Every line is whole again.
    pub fn pulls_again(&mut self, rarity: u8) {
        self.rarity = rarity.min(4);
        self.pulled = true;
        self.misses = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// First moment at which a tap is like this.
    fn when(s: &Swing, tap: Tap) -> u32 {
        (0..s.period_ms).find(|&t| s.hit(t).unwrap_or(Tap::Miss) == tap).unwrap()
    }

    fn tap(reel: &mut Reel, tap: Tap) -> Step {
        let (got, step) = reel.tap(when(&reel.swing(), tap));
        assert_eq!(got, tap);
        step
    }

    #[test]
    fn rarer_fish_take_more_taps() {
        for seed in 0..500 {
            for rarity in 0..5 {
                let mut reel = Reel::new(seed, rarity);
                for _ in 0..rarity {
                    assert_eq!(tap(&mut reel, Tap::Gold), Step::On);
                }
                assert_eq!(tap(&mut reel, Tap::Gold), Step::Done(100));
                assert_eq!(reel.flawless(), rarity >= 2);
            }
        }
    }

    #[test]
    fn a_tired_fish_is_easier() {
        for seed in 0..200 {
            let (new, again) = (Reel::new(seed, 3), Reel::again(seed, 3, 2));
            let (a, b) = (new.swing(), again.swing());
            assert_eq!((a.period_ms, a.centre, a.half_width + 40), (b.period_ms, b.centre, b.half_width));
            let last = Reel::again(seed, 4, u8::MAX).swing();
            assert!(last.half_width <= last.centre && last.centre + last.half_width <= BAR);
        }
    }

    #[test]
    fn three_misses_lose_the_fish() {
        let mut reel = Reel::new(9, 0);
        assert_eq!(tap(&mut reel, Tap::Miss), Step::On);
        assert_eq!(tap(&mut reel, Tap::Miss), Step::On);
        assert_eq!(tap(&mut reel, Tap::Miss), Step::Lost);
    }

    #[test]
    fn green_and_misses_lower_the_quality() {
        let mut reel = Reel::new(5, 1);
        tap(&mut reel, Tap::Green);
        assert_eq!(tap(&mut reel, Tap::Gold), Step::Done(75));
        let mut reel = Reel::new(5, 0);
        tap(&mut reel, Tap::Miss);
        assert_eq!(tap(&mut reel, Tap::Gold), Step::Done(90));
    }

    #[test]
    fn gold_mends_a_line() {
        let mut reel = Reel::new(5, 4);
        tap(&mut reel, Tap::Miss);
        tap(&mut reel, Tap::Miss);
        tap(&mut reel, Tap::Green);
        assert_eq!(reel.misses, 2);
        tap(&mut reel, Tap::Gold);
        assert_eq!(reel.misses, 1);
        assert_eq!(tap(&mut reel, Tap::Miss), Step::On);
        assert_eq!(tap(&mut reel, Tap::Miss), Step::Lost);
    }

    #[test]
    fn a_pull_takes_one_more_hit() {
        for rarity in 0..4 {
            let mut reel = Reel::new(3, rarity);
            tap(&mut reel, Tap::Miss);
            while tap(&mut reel, Tap::Green) == Step::On {}
            reel.pulls_again(rarity + 1);
            assert_eq!(reel.misses, 0);
            assert_eq!(tap(&mut reel, Tap::Miss), Step::On);
            assert!(matches!(tap(&mut reel, Tap::Green), Step::Done(_)));
        }
    }
}
