//! The climates of the three islands. How warm a point is, is kept as a number
//! from 0 (the magic island) to 255 (nature); isles use all that lies between.
//! The third island is not between the two: it has one number of its own, and
//! everything that it looks like is in `THIRD`.

use pup_shared::map::land::Realm;

/// Stands for the third island wherever a number says how warm something is.
/// No isle has this number, see `of_isle`.
pub const OWN: u8 = 1;
/// Steps of the light from the cold to the warm side, and one of its own.
pub const SIDES: usize = 17;
/// The last one of them.
const OWN_SIDE: usize = SIDES - 1;

pub fn climate(realm: Realm) -> u8 {
    match realm {
        Realm::Nature => 255,
        Realm::Magic => 0,
        Realm::Third => OWN,
    }
}

/// How warm an isle is, from 0.0 to 1.0, as such a number.
pub fn of_isle(warm: f32) -> u8 {
    match (warm.clamp(0.0, 1.0) * 255.0) as u8 {
        OWN => OWN + 1,
        other => other,
    }
}

/// The step of the light for such a number.
pub fn side(warm: i32, dither: i32) -> usize {
    if warm == OWN as i32 { OWN_SIDE } else { ((warm + dither) / 16).clamp(0, OWN_SIDE as i32 - 1) as usize }
}

/// Such a number for a step of the light.
pub fn of_side(side: usize) -> i32 {
    if side == OWN_SIDE { OWN as i32 } else { side as i32 * 17 }
}

/// How much of the warm atmosphere there is at a step of the light.
pub fn feel(side: usize) -> f32 {
    if side == OWN_SIDE { THIRD.air } else { side as f32 / (OWN_SIDE - 1) as f32 }
}

pub struct Theme {
    // The ground, from dark to light.
    pub moss: [u32; 5],
    pub bloom: [u32; 5],
    pub sand: [u32; 3],
    pub wet_sand: u32,
    pub stone: [u32; 4],
    /// Docks, and the ends of the bridges.
    pub wood: [u32; 4],
    pub gap: u32,
    /// What hangs below it.
    pub rock: [u32; 4],
    /// The flowers in the meadows, and their middle.
    pub flowers: [u32; 3],
    pub heart: u32,
    /// From the shore to the depths, by day and under a low sun.
    pub water: [u32; 6],
    pub water_dusk: [u32; 6],
    /// Colour of the light, 1.0 is that of the sky.
    pub light: [f32; 3],
    /// How much it has of the sunbeams and strong colours of nature (1.0), or
    /// of the mist and pale colours of the magic island (0.0).
    pub air: f32,
    /// Dark and bright colours lean towards these, by day.
    pub low: u32,
    pub high: u32,
    /// What drifts through the air.
    pub drifts: [u32; 3],
}

/// The harbour: sage and old stones, dark teal water, and light as if the sun
/// had just gone behind the roofs.
pub const THIRD: Theme = Theme {
    moss: [0x4B6365, 0x58736D, 0x688575, 0x7F9C82, 0x9EB695],
    bloom: [0x5F7B6E, 0x718E76, 0x87A282, 0xA2B893, 0xC2CFAA],
    sand: [0xB8A694, 0xCAB8A2, 0xDCCCB4],
    wet_sand: 0x8F8280,
    stone: [0xB3A6AD, 0xBEB1B4, 0xCABEBC, 0xA99BA6],
    wood: [0x93694F, 0xA37859, 0xB48966, 0x835B48],
    gap: 0x432B3C,
    rock: [0x3A2F46, 0x54455A, 0x766570, 0xA08C88],
    flowers: [0xFFF0D2, 0xE4C2E6, 0xFFD08C],
    heart: 0xD98A4A,
    water: [0x9CCFC2, 0x5C9F9E, 0x387C86, 0x285F72, 0x204A62, 0x1B3A54],
    water_dusk: [0xC4C4CC, 0x80A2B4, 0x4A84A0, 0x356888, 0x285072, 0x203E5E],
    light: [0.98, 0.93, 0.95],
    air: 0.78,
    low: 0x35285C,
    high: 0xFFE2B4,
    drifts: [0xFFE9B4, 0xFFC98C, 0xFFF4DC],
};
