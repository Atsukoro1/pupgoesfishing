//! Fish species. Every location owns a block of 1000 ids, and a species id is
//! `location * 1000 + row`. Players' collections store these ids, so rows may
//! only be appended, never removed or reordered.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Tiny,
    Slim,
    Deep,
    Round,
    Long,
    Eel,
    Flat,
    Whisker,
    Armored,
    Fancy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    Plain,
    Spots,
    Stripes,
    Bands,
    Scales,
    Gradient,
    Patches,
    Glow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    Any,
    Clear,
    Rain,
}

/// Bit masks for the part of the day a fish bites in.
pub mod time {
    pub const DAWN: u8 = 1;
    pub const DAY: u8 = 2;
    pub const DUSK: u8 = 4;
    pub const NIGHT: u8 = 8;
    pub const ALL: u8 = 15;
}

/// Bit masks for the kind of water a fish lives in.
pub mod zone {
    pub const SHORE: u8 = 1;
    pub const REEDS: u8 = 2;
    pub const DEEP: u8 = 4;
    pub const ALL: u8 = 7;
}

#[derive(Clone, Copy, Debug)]
pub struct Species {
    pub name: &'static str,
    pub shape: Shape,
    pub pattern: Pattern,
    /// Body, belly and accent colours as 0xRRGGBB.
    pub colors: [u32; 3],
    pub rarity: Rarity,
    pub times: u8,
    pub zones: u8,
    pub weather: Weather,
    pub min_mm: u16,
    pub max_mm: u16,
}

#[allow(clippy::too_many_arguments)]
const fn f(
    name: &'static str,
    shape: Shape,
    pattern: Pattern,
    colors: [u32; 3],
    rarity: Rarity,
    times: u8,
    zones: u8,
    weather: Weather,
    min_mm: u16,
    max_mm: u16,
) -> Species {
    Species { name, shape, pattern, colors, rarity, times, zones, weather, min_mm, max_mm }
}

pub const IDS_PER_LOCATION: u16 = 1000;

pub fn species_of(location: u16) -> &'static [Species] {
    match location {
        0 => LAKE,
        _ => &[],
    }
}

pub fn get(id: u16) -> Option<&'static Species> {
    species_of(id / IDS_PER_LOCATION).get((id % IDS_PER_LOCATION) as usize)
}

use Pattern::*;
use Rarity::*;
use Shape::*;
use Weather::{Any, Clear, Rain};
use time::{ALL as AL, DAWN as DN, DAY as DY, DUSK as DK, NIGHT as NT};
use zone::{ALL as AZ, DEEP as D, REEDS as R, SHORE as S};

#[rustfmt::skip]
static LAKE: &[Species] = &[
    // Common
    f("Pond Minnow",         Tiny,    Plain,    [0x8FA3A0, 0xE4E8D8, 0x5C6E73], Common, AL, S|R, Any, 30, 90),
    f("Silver Roach",        Slim,    Scales,   [0x9FB2BF, 0xEAF0F0, 0xC8553D], Common, AL, AZ, Any, 100, 320),
    f("Common Bream",        Deep,    Scales,   [0x9A8B62, 0xE3D9B0, 0x5E5340], Common, AL, D|R, Any, 200, 550),
    f("Mud Carp",            Deep,    Plain,    [0x7A6242, 0xCDB78A, 0x4A3A28], Common, AL, D, Any, 250, 700),
    f("Striped Perch",       Slim,    Bands,    [0x7F9A4E, 0xEDE6BE, 0xD9662F], Common, AL, AZ, Any, 120, 400),
    f("Reed Rudd",           Slim,    Scales,   [0xB59A4C, 0xF1E7B5, 0xC9472F], Common, AL, R, Any, 120, 350),
    f("Pebble Gudgeon",      Tiny,    Spots,    [0x9C8F7B, 0xE2DAC6, 0x5B5248], Common, AL, S, Any, 60, 160),
    f("Bank Goby",           Tiny,    Patches,  [0x86785C, 0xD6CBAA, 0x4F4433], Common, AL, S, Any, 50, 140),
    f("Copper Loach",        Eel,     Bands,    [0xB0733F, 0xE8C79A, 0x6B3F22], Common, AL, S|R, Any, 60, 180),
    f("Green Sunfish",       Round,   Spots,    [0x5F8F5B, 0xE8D873, 0x2F6E78], Common, DN|DY, S|R, Any, 80, 250),
    f("Bluegill",            Round,   Bands,    [0x4F7396, 0xE6A15A, 0x263F5C], Common, DY|DK, S|D, Any, 90, 300),
    f("Lake Dace",           Slim,    Plain,    [0xA9B7A8, 0xF0F1E2, 0x6F8073], Common, AL, S|D, Any, 100, 280),
    f("Chub",                Long,    Scales,   [0x8C8D78, 0xE5E1C8, 0x55584A], Common, AL, D, Any, 200, 600),
    f("Ruffe",               Tiny,    Spots,    [0x9B8D57, 0xE6DDB0, 0x544B2C], Common, DK|NT, D, Any, 70, 200),
    f("Bleak",               Tiny,    Gradient, [0x7FA9B5, 0xF4F7F2, 0x4C7A8A], Common, DN|DY, AZ, Any, 60, 170),
    f("Stickleback",         Tiny,    Stripes,  [0x6F8F83, 0xE9C5A8, 0xB8442F], Common, AL, R, Any, 30, 80),
    f("Brown Bullhead",      Whisker, Plain,    [0x6B5540, 0xD3BF98, 0x3C2F25], Common, DK|NT, S|D, Any, 150, 420),
    f("Mossback Tench",      Deep,    Gradient, [0x5E6F3C, 0xC2B768, 0x39472A], Common, AL, R, Any, 180, 500),
    f("Jack Pike",           Long,    Spots,    [0x6E8850, 0xE4E2B8, 0x44592F], Common, DN|DY|DK, R, Any, 250, 550),
    f("Morning Smelt",       Tiny,    Gradient, [0xB3C7D6, 0xFFF3E0, 0xE7A98C], Common, DN, S|D, Any, 60, 180),
    f("Dewdrop Minnow",      Tiny,    Spots,    [0x9CCBC4, 0xF0FBF4, 0x5E9FA0], Common, DN, S|R, Any, 30, 80),
    f("Noon Shiner",         Slim,    Plain,    [0xE0C865, 0xFFF6CC, 0xB88A2E], Common, DY, S|D, Any, 80, 220),
    f("Lazy Carp",           Deep,    Scales,   [0xB88B4F, 0xF0D9A6, 0x7A5630], Common, DY, D|R, Any, 250, 700),
    f("Amber Rudd",          Slim,    Gradient, [0xD08A3C, 0xF8DDA0, 0x9A4A24], Common, DK, S|R, Any, 110, 320),
    f("Cricket Perch",       Slim,    Stripes,  [0x6D7B3D, 0xD9C98A, 0x3B4526], Common, DK, R|D, Any, 110, 330),
    f("Moth Loach",          Eel,     Patches,  [0x8A7D8C, 0xD8CFD6, 0x51465A], Common, NT, S|R, Any, 60, 170),
    f("Sleepy Catfish",      Whisker, Gradient, [0x59627A, 0xB9BFCC, 0x363C52], Common, NT, D, Any, 250, 750),
    f("Dusky Bream",         Deep,    Plain,    [0x5B5A70, 0xB3AFBF, 0x37364A], Common, NT, S|R|D, Any, 180, 480),
    f("Puddle Goby",         Tiny,    Plain,    [0x6C8794, 0xCFDCE0, 0x43586A], Common, AL, S, Rain, 40, 120),
    f("Drizzle Dace",        Slim,    Stripes,  [0x7C97AE, 0xDCE6EC, 0x4A6480], Common, AL, AZ, Rain, 90, 260),
    f("Sandy Gudgeon",       Tiny,    Gradient, [0xCDB483, 0xF6EBCB, 0x927A4E], Common, AL, S, Any, 60, 150),
    f("Lily Sunfish",        Round,   Plain,    [0x7FB069, 0xFBE8C8, 0xE58FA8], Common, DY, R, Any, 80, 220),
    f("Speckled Trout",      Long,    Spots,    [0x8B7F55, 0xEFE3BC, 0x43382A], Common, DN|DK, S|D, Any, 180, 500),
    f("Brook Trout",         Long,    Patches,  [0x55705F, 0xE8B98C, 0xC24F36], Common, DN|DY, D, Any, 160, 480),
    f("Whitefish",           Long,    Plain,    [0xBCC8CC, 0xFBFBF4, 0x87979E], Common, AL, D, Any, 200, 550),
    f("Leaf Bitterling",     Round,   Gradient, [0x93A85A, 0xE9EDC4, 0x5C7038], Common, AL, R, Any, 40, 110),
    // Uncommon
    f("Mirror Carp",         Deep,    Patches,  [0x8E7146, 0xE2CB97, 0xD9DDCF], Uncommon, AL, D, Any, 300, 850),
    f("Golden Tench",        Deep,    Plain,    [0xE0AE3E, 0xFBE7A3, 0xA36F1F], Uncommon, DN|DY, R, Any, 200, 520),
    f("Rainbow Trout",       Long,    Gradient, [0x6E9C8F, 0xF3E9D8, 0xD9647A], Uncommon, DN|DY|DK, D|S, Any, 220, 700),
    f("Reed Pike",           Long,    Stripes,  [0x7D8F43, 0xECE5AE, 0x48582A], Uncommon, AL, R, Any, 350, 950),
    f("Zander",              Long,    Bands,    [0x7E8A6A, 0xE8E6CF, 0x4B5643], Uncommon, DK|NT, D, Any, 300, 900),
    f("Burbot",              Eel,     Patches,  [0x6E5E3F, 0xCDB98B, 0x3B3122], Uncommon, NT, D, Any, 250, 800),
    f("River Eel",           Eel,     Plain,    [0x47503C, 0xB9B78E, 0x2C3327], Uncommon, NT, R|D, Any, 300, 1000),
    f("Orange Koi",          Fancy,   Plain,    [0xE9772E, 0xFFD6A0, 0xB44A1C], Uncommon, DN|DY, R|S, Any, 200, 650),
    f("White Koi",           Fancy,   Plain,    [0xEDEBE4, 0xFFFFFF, 0xC9BFB2], Uncommon, DN|DY, R|S, Any, 200, 650),
    f("Paddle Bream",        Deep,    Stripes,  [0x7B8E99, 0xDEE5E5, 0x4B5C68], Uncommon, AL, D, Any, 220, 600),
    f("Crimson Rudd",        Slim,    Scales,   [0xB83B3B, 0xF5C6A5, 0x7A2230], Uncommon, DY|DK, R, Any, 130, 380),
    f("Tiger Perch",         Slim,    Bands,    [0xE39A33, 0xFBE9BD, 0x3A2A22], Uncommon, DY, S|D, Any, 150, 430),
    f("Pumpkinseed",         Round,   Spots,    [0xE58B3A, 0xF9D77A, 0x2F8C93], Uncommon, DY|DK, S|R, Any, 90, 260),
    f("Biscuit Carp",        Deep,    Spots,    [0xC99A62, 0xF5E1BC, 0x8A5E35], Uncommon, DY, D|S, Any, 260, 720),
    f("Buttercup Sunfish",   Round,   Plain,    [0xF0C93B, 0xFFF3B8, 0xC48A1F], Uncommon, DY, R, Clear, 90, 240),
    f("Fern Loach",          Eel,     Stripes,  [0x5B8A52, 0xCFE0A8, 0x335530], Uncommon, AL, R, Any, 70, 200),
    f("Slate Catfish",       Whisker, Spots,    [0x5C6670, 0xBFC7CB, 0x363E47], Uncommon, DK|NT, D, Any, 300, 950),
    f("Cobalt Shiner",       Tiny,    Gradient, [0x3565B5, 0xCFE2F7, 0x1F3E7A], Uncommon, DN|DY, S|D, Any, 70, 190),
    f("Foggy Smelt",         Tiny,    Plain,    [0xC6CDD3, 0xF6F7F7, 0x98A3AD], Uncommon, DN, AZ, Any, 70, 200),
    f("Sunrise Trout",       Long,    Gradient, [0xE88F6A, 0xFFE9B8, 0xC4577A], Uncommon, DN, S|D, Clear, 220, 650),
    f("Sunset Perch",        Slim,    Gradient, [0xD9583B, 0xF9C46B, 0x7D3462], Uncommon, DK, AZ, Clear, 140, 420),
    f("Lantern Goby",        Tiny,    Glow,     [0x4A4A66, 0x8D8AA8, 0xF7D774], Uncommon, NT, S|R, Any, 50, 140),
    f("Raincoat Bream",      Deep,    Bands,    [0xF2C230, 0xFFF0B0, 0x3D6E8C], Uncommon, AL, D|R, Rain, 200, 560),
    f("Thunder Loach",       Eel,     Stripes,  [0x4B5470, 0xA9B4CC, 0xF0DD5B], Uncommon, AL, S|D, Rain, 80, 260),
    f("Violet Bitterling",   Round,   Gradient, [0x8C67B0, 0xF0DDF2, 0x583C7E], Uncommon, DK|DN, R, Any, 40, 120),
    f("Stone Flounder",      Flat,    Spots,    [0x8C8578, 0xD9D3C4, 0x5A544B], Uncommon, AL, S|D, Any, 150, 450),
    f("Barkfish",            Long,    Scales,   [0x6A4E35, 0xBE9E72, 0x3E2C1E], Uncommon, AL, R, Any, 200, 600),
    f("Plum Dace",           Slim,    Plain,    [0x7E4A73, 0xE3BFD3, 0x4E2A4D], Uncommon, DK|NT, S|D, Any, 110, 300),
    // Rare
    f("Kohaku Koi",          Fancy,   Patches,  [0xF4F0E8, 0xFFFFFF, 0xD93A2B], Rare, DN|DY, R|S, Any, 250, 750),
    f("Showa Koi",           Fancy,   Patches,  [0x2B2B33, 0xF3EDE2, 0xD8432E], Rare, DK|NT, R|S, Any, 250, 750),
    f("Leopard Catfish",     Whisker, Spots,    [0xD3A14E, 0xF6E3B2, 0x4A3018], Rare, DK|NT, D, Any, 350, 1200),
    f("Ghost Carp",          Deep,    Gradient, [0xD5DCE0, 0xFFFFFF, 0x9DB0BD], Rare, DN|NT, D|R, Any, 300, 900),
    f("Emerald Pike",        Long,    Scales,   [0x2E9466, 0xC8EBC0, 0x17573F], Rare, DN|DY|DK, R, Any, 450, 1200),
    f("Lake Sturgeon",       Armored, Plain,    [0x6F7468, 0xD2D2BF, 0x454A43], Rare, AL, D, Any, 600, 2000),
    f("Arctic Char",         Long,    Spots,    [0x4C6B7E, 0xE8693F, 0xF3DCC2], Rare, DN|DY, D, Any, 250, 750),
    f("Golden Trout",        Long,    Patches,  [0xE8B53C, 0xFFEDB0, 0xC4482F], Rare, DY, S|D, Clear, 220, 600),
    f("Ink Eel",             Eel,     Gradient, [0x23243A, 0x6B6C93, 0x12131F], Rare, NT, D|R, Any, 400, 1200),
    f("Moonlit Bream",       Deep,    Glow,     [0x7F8FC2, 0xE6ECFF, 0xF5F2C4], Rare, NT, AZ, Clear, 220, 600),
    f("Firefly Minnow",      Tiny,    Glow,     [0x3D4A35, 0x8A9A6A, 0xE8F56B], Rare, NT, R, Any, 30, 90),
    f("Rosy Dawnfish",       Round,   Gradient, [0xF09CA8, 0xFFF0DC, 0xD2607F], Rare, DN, S|R, Any, 100, 280),
    f("Ember Perch",         Slim,    Glow,     [0x7A2A22, 0xE8743A, 0xFFC04D], Rare, DK, S|D, Any, 160, 460),
    f("Storm Zander",        Long,    Bands,    [0x46536E, 0xBCC8DA, 0xE9E07A], Rare, AL, D, Rain, 350, 1000),
    f("Glass Bitterling",    Round,   Plain,    [0xC9E6E6, 0xF6FFFF, 0x86BEC6], Rare, DY, R, Any, 40, 110),
    f("Checkered Flounder",  Flat,    Patches,  [0xE4DCC8, 0xFFFFFF, 0x3C3A40], Rare, AL, S, Any, 180, 500),
    f("Velvet Tench",        Deep,    Plain,    [0x6A2C4F, 0xC98AA8, 0x3F1833], Rare, DK|NT, R, Any, 220, 560),
    f("Bonefin",             Armored, Bands,    [0xF1EBDA, 0xFFFFFF, 0xB9AD93], Rare, NT, S|D, Any, 300, 900),
    f("Butterfly Koi",       Fancy,   Gradient, [0xF2B84B, 0xFFF4D6, 0xE0607E], Rare, DY|DK, R, Any, 260, 800),
    f("Honey Sturgeon",      Armored, Scales,   [0xD79A35, 0xFBE3A4, 0x8C5A1C], Rare, DY|DK, D, Any, 600, 1800),
    // Epic
    f("Starry Sturgeon",     Armored, Glow,     [0x2C3564, 0x7D8CC9, 0xFFF3B0], Epic, NT, D, Clear, 800, 2400),
    f("Aurora Trout",        Long,    Glow,     [0x2F6F7E, 0xA4E8CF, 0xC98BF0], Epic, NT, D|S, Clear, 300, 850),
    f("Dragon Koi",          Fancy,   Scales,   [0xC62F2F, 0xF9D27A, 0x2A1A1E], Epic, DN|DK, R, Any, 400, 1100),
    f("Tennis Ball Puffer",  Round,   Stripes,  [0xC9E24A, 0xF3F9C4, 0xFFFFFF], Epic, DY, S, Any, 60, 70),
    f("Opal Pike",           Long,    Gradient, [0xBFE3E0, 0xFDF3FA, 0xE3A6D6], Epic, DN, R|D, Any, 500, 1300),
    f("Thunderback Catfish", Whisker, Glow,     [0x3A3F5E, 0x9AA5CF, 0xFFE95A], Epic, AL, D, Rain, 500, 1600),
    f("Royal Goldfish",      Fancy,   Scales,   [0xF7B52C, 0xFFF0B5, 0x7B3FA0], Epic, DY|DK, R|S, Any, 100, 350),
    f("Shadow Zander",       Long,    Stripes,  [0x1F1E2B, 0x5D5A78, 0xB03A5B], Epic, NT, D, Any, 400, 1100),
    f("Squeaky Sunfish",     Round,   Patches,  [0xF26D6D, 0xFFE3D6, 0x4FB6C9], Epic, DY, S|R, Clear, 90, 240),
    f("Cloud Carp",          Deep,    Gradient, [0xDCEBFA, 0xFFFFFF, 0xF6C6CF], Epic, DN, D, Any, 400, 1000),
    f("Amber Eel",           Eel,     Glow,     [0xA85A1C, 0xF6C66B, 0xFFE9A0], Epic, DK, R|D, Any, 500, 1400),
    // Legendary
    f("Old Whiskers",        Whisker, Patches,  [0x4C5A4A, 0xC9CDB0, 0xE9E6DA], Legendary, NT, D, Any, 1500, 2800),
    f("The Lake Moon",       Round,   Glow,     [0xF4F1D0, 0xFFFFFF, 0xBFD0FF], Legendary, NT, S|R, Clear, 400, 700),
    f("Grandmother Carp",    Deep,    Scales,   [0xD9A441, 0xFFF1C9, 0xEDEDED], Legendary, AL, D|R, Any, 1000, 1600),
    f("Rainmaker",           Armored, Glow,     [0x3C7FA8, 0xD3F1FA, 0x8FF0E4], Legendary, AL, AZ, Rain, 900, 2200),
    f("First Light",         Fancy,   Glow,     [0xFFD9A0, 0xFFFFFF, 0xFF9E7A], Legendary, DN, AZ, Clear, 500, 900),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn lake_has_100_distinct_valid_fish() {
        assert_eq!(LAKE.len(), 100);
        let names: HashSet<_> = LAKE.iter().map(|s| s.name).collect();
        assert_eq!(names.len(), LAKE.len());
        for s in LAKE {
            assert!(s.min_mm < s.max_mm, "{} has an empty size range", s.name);
            assert!(s.times != 0 && s.times <= time::ALL, "{}", s.name);
            assert!(s.zones != 0 && s.zones <= zone::ALL, "{}", s.name);
        }
    }

    #[test]
    fn ids_resolve() {
        assert_eq!(get(0).unwrap().name, "Pond Minnow");
        assert_eq!(get(99).unwrap().name, "First Light");
        assert!(get(100).is_none());
        assert!(get(1000).is_none());
    }
}
