//! How a pup sounds when it talks. Nothing is spoken: the page turns every
//! chat message into babble, and these numbers say what the babble is like.

use crate::rng::Rng;

/// The page has a sound for each of them, in the same order (`web/voice.js`).
pub const KINDS: [&str; 6] = ["Soft", "Chirpy", "Airy", "Gruff", "Kazoo", "Squeaky"];
pub const VOICE_BYTES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voice {
    /// A row of `KINDS`.
    pub kind: u8,
    /// These go from 0 to 100.
    pub pitch: u8,
    pub speed: u8,
    /// How far the vowels are apart: 0 speaks in one tone, 100 sings.
    pub melody: u8,
}

impl Voice {
    /// The voice of a pup that has not chosen one. Every seed sounds different.
    pub fn of(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x766F_6963_65);
        Voice {
            kind: rng.below(KINDS.len() as u32) as u8,
            pitch: rng.range(25, 80) as u8,
            speed: rng.range(40, 65) as u8,
            melody: rng.range(40, 75) as u8,
        }
    }

    pub fn to_bytes(self) -> [u8; VOICE_BYTES] {
        [self.kind, self.pitch, self.speed, self.melody]
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let &[kind, pitch, speed, melody] = bytes else { return None };
        let known = (kind as usize) < KINDS.len() && pitch.max(speed).max(melody) <= 100;
        known.then_some(Voice { kind, pitch, speed, melody })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_voices_are_valid_and_differ() {
        let voices: Vec<_> = (0..200).map(Voice::of).collect();
        for v in &voices {
            assert_eq!(Voice::from_bytes(&v.to_bytes()), Some(*v));
        }
        assert!((0..KINDS.len()).all(|k| voices.iter().any(|v| v.kind as usize == k)));
        assert_ne!(voices[1], voices[2]);
    }

    #[test]
    fn impossible_voices_are_rejected() {
        assert_eq!(Voice::from_bytes(&[6, 50, 50, 50]), None);
        assert_eq!(Voice::from_bytes(&[0, 101, 50, 50]), None);
        assert_eq!(Voice::from_bytes(&[0, 50, 50]), None);
    }
}
