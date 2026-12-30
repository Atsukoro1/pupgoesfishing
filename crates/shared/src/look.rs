//! How a pup looks. The body is free to design: a style for every part, any
//! colour for every area, and a small hand-drawn mark. Clothes and rods are
//! bought with coins and can then be dyed freely.
//!
//! Saved games and messages store row numbers from the tables below, so rows
//! may only be appended, never removed or reordered.

/// Body parts, as positions in `Look::parts`.
pub mod part {
    pub const BUILD: usize = 0;
    pub const EARS: usize = 1;
    pub const MUZZLE: usize = 2;
    pub const EYES: usize = 3;
    pub const CHEEKS: usize = 4;
    pub const HAIR: usize = 5;
    pub const TAIL: usize = 6;
    pub const FACE: usize = 7;
    pub const CHEST: usize = 8;
    pub const BODY: usize = 9;
    pub const PAWS: usize = 10;
    pub const COUNT: usize = 11;
}

/// Coloured areas, as positions in `Look::colors`.
pub mod tint {
    pub const FUR: usize = 0;
    pub const EAR: usize = 1;
    pub const EAR_INNER: usize = 2;
    pub const MUZZLE: usize = 3;
    pub const NOSE: usize = 4;
    pub const EYE_LEFT: usize = 5;
    pub const EYE_RIGHT: usize = 6;
    pub const HAIR: usize = 7;
    pub const HAIR_TIP: usize = 8;
    pub const TAIL: usize = 9;
    pub const TAIL_TIP: usize = 10;
    pub const FACE: usize = 11;
    pub const CHEST: usize = 12;
    pub const BODY: usize = 13;
    pub const PAWS: usize = 14;
    pub const CHEEKS: usize = 15;
    pub const COUNT: usize = 16;
}

/// What the creator shows for one body part.
pub struct Part {
    pub name: &'static str,
    pub styles: &'static [&'static str],
    /// Colour areas edited together with this part, with their labels.
    pub tints: &'static [(usize, &'static str)],
}

pub static PARTS: [Part; part::COUNT] = [
    Part { name: "Body", styles: &["Regular", "Round", "Small"], tints: &[(tint::FUR, "Fur")] },
    Part {
        name: "Ears",
        styles: &[
            "Pointed", "Tall", "Floppy", "Long", "Puffs", "Folded", "Round", "Bat", "Spaniel",
            "One up",
        ],
        tints: &[(tint::EAR, "Outside"), (tint::EAR_INNER, "Inside")],
    },
    Part {
        name: "Muzzle",
        styles: &["Classic", "Broad", "Small", "Long", "Beard", "Fur colour"],
        tints: &[(tint::MUZZLE, "Muzzle"), (tint::NOSE, "Nose")],
    },
    Part {
        name: "Eyes",
        styles: &["Round", "Big", "Sleepy", "Happy", "Dots", "Lashes", "Stern", "Wink"],
        tints: &[(tint::EYE_LEFT, "Left"), (tint::EYE_RIGHT, "Right")],
    },
    Part {
        name: "Cheeks",
        styles: &["None", "Blush", "Freckles", "Big blush"],
        tints: &[(tint::CHEEKS, "Colour")],
    },
    Part {
        name: "Hair",
        styles: &[
            "None", "Tuft", "Fringe", "Curls", "Mohawk", "Long", "Bob", "Ponytail", "Messy",
            "Pigtails",
        ],
        tints: &[(tint::HAIR, "Hair"), (tint::HAIR_TIP, "Tips")],
    },
    Part {
        name: "Tail",
        styles: &["Curl", "Stub", "Pompom", "Otter", "Thin", "Fluffy", "Feather", "None"],
        tints: &[(tint::TAIL, "Tail"), (tint::TAIL_TIP, "Tip")],
    },
    Part {
        name: "Face marking",
        styles: &[
            "None", "Blaze", "Mask", "Brows", "Eye patch", "Two patches", "Half face", "Spots",
            "Cap", "Stripes", "Star",
        ],
        tints: &[(tint::FACE, "Colour")],
    },
    Part {
        name: "Chest",
        styles: &["Belly", "Bib", "Plain"],
        tints: &[(tint::CHEST, "Colour")],
    },
    Part {
        name: "Body marking",
        styles: &["None", "Saddle", "Spots", "Stripes", "Belt", "Patches", "Dipped", "Speckles"],
        tints: &[(tint::BODY, "Colour")],
    },
    Part {
        name: "Paws",
        styles: &["Socks", "Toes", "Long socks", "Plain"],
        tints: &[(tint::PAWS, "Colour")],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Slot {
    Hat,
    Face,
    Neck,
    Body,
    Rod,
}

pub const SLOTS: [Slot; 5] = [Slot::Hat, Slot::Face, Slot::Neck, Slot::Body, Slot::Rod];
pub const SLOT_NAMES: [&str; 5] = ["Hat", "Glasses", "Neck", "Clothes", "Rod"];

/// How the client draws an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    None,
    // Hats
    Brim,
    Bucket,
    Beanie,
    Cap,
    Captain,
    Flowers,
    Frog,
    Headphones,
    Wizard,
    Crown,
    Mushroom,
    Bow,
    Nightcap,
    Halo,
    // Face
    RoundGlasses,
    SquareGlasses,
    Sunglasses,
    Eyepatch,
    Wheat,
    CheekFlower,
    Monocle,
    // Neck
    Collar,
    Bell,
    Bandana,
    Scarf,
    BowTie,
    Garland,
    // Clothes
    Shirt,
    Hoodie,
    Striped,
    Sweater,
    Vest,
    Dungarees,
    Raincoat,
    Cape,
    // Rods only differ in colour.
    Rod,
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub name: &'static str,
    pub style: Style,
    /// Colours before dyeing.
    pub colors: [u32; 3],
    /// Price in coins. Only what every pup starts with is free: nothing on,
    /// and the first rod.
    pub price: u32,
}

const fn i(name: &'static str, style: Style, colors: [u32; 3], price: u32) -> Item {
    Item { name, style, colors, price }
}

#[rustfmt::skip]
static HATS: &[Item] = &[
    i("No hat",         Style::None,       [0; 3], 0),
    i("Straw hat",      Style::Brim,       [0xE6C36A, 0xF6E0A0, 0xB5483A], 40),
    i("Beanie",         Style::Beanie,     [0xC8453C, 0xF2E7DA, 0x8C2A2E], 40),
    i("Bucket hat",     Style::Bucket,     [0x7E9A5B, 0xA9C07F, 0x566E3E], 60),
    i("Cap",            Style::Cap,        [0x3F6FB0, 0x7FA9DD, 0x294B80], 60),
    i("Bow",            Style::Bow,        [0xEF86A5, 0xFFC4D2, 0xBC4F75], 90),
    i("Nightcap",       Style::Nightcap,   [0x7F8FD0, 0xF4F1E2, 0xF5D76B], 120),
    i("Captain's cap",  Style::Captain,    [0xF4F4EE, 0xE0B548, 0x2C3A5A], 200),
    i("Flower crown",   Style::Flowers,    [0xF29BB2, 0xFFF0B8, 0x6FA45B], 200),
    i("Headphones",     Style::Headphones, [0x3B3F4C, 0xF07F5A, 0x23262F], 250),
    i("Frog hat",       Style::Frog,       [0x6DBB5A, 0xC7EFA0, 0x3E7F3B], 350),
    i("Mushroom cap",   Style::Mushroom,   [0xD2453B, 0xFFF4E4, 0xF3E3C8], 350),
    i("Wizard hat",     Style::Wizard,     [0x4B3F8F, 0xF5D76B, 0x2F2762], 900),
    i("Halo",           Style::Halo,       [0xFFE58A, 0xFFF8DC, 0xE8B84A], 2500),
    i("Crown",          Style::Crown,      [0xF3C33C, 0xFFF0A6, 0xD0433F], 5000),
];

#[rustfmt::skip]
static FACES: &[Item] = &[
    i("Nothing",        Style::None,          [0; 3], 0),
    i("Wheat stalk",    Style::Wheat,         [0xB99A4B, 0xE9CE78, 0x8A6E30], 25),
    i("Round glasses",  Style::RoundGlasses,  [0x4A3B3F, 0xCFE8F2, 0x2A2226], 80),
    i("Square glasses", Style::SquareGlasses, [0x2D2F3A, 0xCFE8F2, 0x1B1C24], 80),
    i("Cheek flower",   Style::CheekFlower,   [0xF7B6C6, 0xF7D35E, 0x6FA45B], 120),
    i("Sunglasses",     Style::Sunglasses,    [0x23232E, 0x6E7FA8, 0x15151C], 180),
    i("Eyepatch",       Style::Eyepatch,      [0x2B2730, 0x54495C, 0x17141A], 220),
    i("Monocle",        Style::Monocle,       [0xE8BC4C, 0xF8E9AE, 0x9C7424], 600),
];

#[rustfmt::skip]
static NECKS: &[Item] = &[
    i("Nothing",     Style::None,    [0; 3], 0),
    i("Collar",      Style::Collar,  [0xC8453C, 0xF1C94F, 0x8C2A2E], 30),
    i("Bandana",     Style::Bandana, [0xD0433F, 0xFFE9DC, 0x922C30], 40),
    i("Woolly scarf",Style::Scarf,   [0xC9573F, 0xF3D9A8, 0x8E3630], 80),
    i("Bow tie",     Style::BowTie,  [0x3F6FB0, 0x7FA9DD, 0x294B80], 100),
    i("Bell collar", Style::Bell,    [0x4F8F7A, 0xF5D04E, 0x2F5F50], 150),
    i("Garland",     Style::Garland, [0xF29BB2, 0xFFF0B8, 0x6FA45B], 200),
];

#[rustfmt::skip]
static CLOTHES: &[Item] = &[
    i("Just fur",       Style::None,      [0; 3], 0),
    i("T-shirt",        Style::Shirt,     [0x6FA8C9, 0xE9F3F5, 0x487A9C], 50),
    i("Hoodie",         Style::Hoodie,    [0x8D94A1, 0xC5CBD3, 0x5F6674], 120),
    i("Sailor shirt",   Style::Striped,   [0xF3F5F4, 0x34588F, 0xB9C5CE], 160),
    i("Fishing vest",   Style::Vest,      [0x8A8656, 0xC7C391, 0x5B5838], 180),
    i("Dungarees",      Style::Dungarees, [0x47699B, 0xF1C94F, 0x2F4A72], 220),
    i("Raincoat",       Style::Raincoat,  [0xF4C430, 0xFFF0A8, 0xBC8E1E], 220),
    i("Knitted sweater",Style::Sweater,   [0xB8463F, 0xF6E9D2, 0x7E2C2E], 260),
    i("Cape",           Style::Cape,      [0xC23A48, 0xF7E9A0, 0x7F2438], 1200),
];

/// Colours are the rod, its handle and the bobber.
#[rustfmt::skip]
static RODS: &[Item] = &[
    i("Trusty stick",   Style::Rod, [0x8A6140, 0x5E3F29, 0xD9443C], 0),
    i("Bamboo rod",     Style::Rod, [0xC9B45C, 0x7A8A3E, 0xE9E4D4], 100),
    i("Painted rod",    Style::Rod, [0x3D7FA6, 0x24465F, 0xF3D15A], 250),
    i("Bone rod",       Style::Rod, [0xEFE8D6, 0xB7A98D, 0xE4DCC5], 500),
    i("Candy cane",     Style::Rod, [0xE85D6B, 0xFFFFFF, 0x7BD0A7], 700),
    i("Moonlight rod",  Style::Rod, [0xAEB9EA, 0x4B5290, 0xFFF6C2], 2000),
    i("Golden rod",     Style::Rod, [0xF5C843, 0x96601D, 0xFFFFFF], 6000),
];

pub fn items(slot: Slot) -> &'static [Item] {
    match slot {
        Slot::Hat => HATS,
        Slot::Face => FACES,
        Slot::Neck => NECKS,
        Slot::Body => CLOTHES,
        Slot::Rod => RODS,
    }
}

pub fn item(slot: Slot, row: u8) -> Option<&'static Item> {
    items(slot).get(row as usize)
}

pub fn slot(n: u8) -> Option<Slot> {
    SLOTS.get(n as usize).copied()
}

/// The mark is drawn on a square of this many pixels a side.
pub const MARK_SIDE: usize = 5;
pub const MARK: usize = MARK_SIDE * MARK_SIDE;
/// Colours to draw the mark with. Number 0 is an empty pixel.
pub static MARK_COLORS: [u32; 16] = [
    0x000000, 0x2A2232, 0xFFFDF4, 0x9A9CA8, 0xD9443C, 0xF08A3C, 0xF7D35E, 0x7CBF5A, 0x3E8F6A,
    0x5FC4CF, 0x3F74BD, 0x6A5BC0, 0xB478D8, 0xF29BB2, 0x8A5A3C, 0xE3BE8F,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub parts: [u8; part::COUNT],
    /// 0xRRGGBB for every coloured area.
    pub colors: [u32; tint::COUNT],
    /// The item worn in every slot, in the order of `SLOTS`.
    pub wear: [u8; 5],
    /// The colours each worn item is dyed with.
    pub dyes: [[u32; 3]; 5],
    pub mark: [u8; MARK],
}

/// Fixed size of an encoded look.
pub const LOOK_BYTES: usize = part::COUNT + tint::COUNT * 3 + 5 + 5 * 9 + MARK;

impl Default for Look {
    fn default() -> Self {
        presets()[0].1
    }
}

impl Look {
    pub fn item(&self, slot: Slot) -> &'static Item {
        item(slot, self.wear[slot as usize]).unwrap_or(&items(slot)[0])
    }

    pub fn dye(&self, slot: Slot) -> [u32; 3] {
        self.dyes[slot as usize]
    }

    /// Puts an item on in its original colours.
    pub fn put_on(&mut self, slot: Slot, row: u8) {
        if let Some(item) = item(slot, row) {
            self.wear[slot as usize] = row;
            self.dyes[slot as usize] = item.colors;
        }
    }

    pub fn to_bytes(&self) -> [u8; LOOK_BYTES] {
        let mut out = [0; LOOK_BYTES];
        let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        let bytes = self
            .parts
            .into_iter()
            .chain(self.colors.into_iter().flat_map(rgb))
            .chain(self.wear)
            .chain(self.dyes.into_iter().flatten().flat_map(rgb))
            .chain(self.mark);
        out.iter_mut().zip(bytes).for_each(|(to, from)| *to = from);
        out
    }

    /// `None` if the size is wrong or a row does not exist.
    pub fn from_bytes(bytes: &[u8]) -> Option<Look> {
        if bytes.len() != LOOK_BYTES {
            return None;
        }
        let (parts, rest) = bytes.split_first_chunk()?;
        let (colors, rest) = rest.split_at_checked(tint::COUNT * 3)?;
        let (wear, rest) = rest.split_first_chunk()?;
        let (dyes, mark) = rest.split_at_checked(5 * 9)?;
        let rgb = |from: &[u8], n: usize| {
            u32::from_be_bytes([0, from[n * 3], from[n * 3 + 1], from[n * 3 + 2]])
        };
        let look = Look {
            parts: *parts,
            colors: std::array::from_fn(|n| rgb(colors, n)),
            wear: *wear,
            dyes: std::array::from_fn(|s| std::array::from_fn(|n| rgb(dyes, s * 3 + n))),
            mark: mark.try_into().ok()?,
        };
        let known = look.parts.iter().zip(&PARTS).all(|(p, part)| (*p as usize) < part.styles.len())
            && SLOTS.iter().all(|s| item(*s, look.wear[*s as usize]).is_some())
            && look.mark.iter().all(|m| (*m as usize) < MARK_COLORS.len());
        known.then_some(look)
    }
}

const NO_MARK: [u8; MARK] = [0; MARK];
const DARK: u32 = 0x2A2232;
const EYE: u32 = 0x6A5A86;
const PINK: u32 = 0xE9919C;

/// Colours for a natural coat; single areas can then be changed.
const fn coat(fur: u32, light: u32, dark: u32) -> [u32; tint::COUNT] {
    [
        fur, fur, PINK, light, DARK, EYE, EYE, dark, light, fur, light, light, light, dark, light,
        PINK,
    ]
}

const fn with<const N: usize>(
    mut colors: [u32; tint::COUNT],
    changes: [(usize, u32); N],
) -> [u32; tint::COUNT] {
    let mut n = 0;
    while n < N {
        colors[changes[n].0] = changes[n].1;
        n += 1;
    }
    colors
}

const fn pup(parts: [u8; part::COUNT], colors: [u32; tint::COUNT]) -> Look {
    let mut dyes = [[0; 3]; 5];
    dyes[4] = RODS[0].colors;
    Look { parts, colors, wear: [0; 5], dyes, mark: NO_MARK }
}

/// Starting points for the creator: well-known breeds and a few dreams.
#[rustfmt::skip]
static PRESETS: [(&str, Look); 14] = [
    //                   build ears muz eyes chk hair tail face chest body paws
    ("Shiba",       pup([0, 0, 0, 0, 1, 0, 0, 3, 0, 0, 0], coat(0xD98A45, 0xF7E3C3, 0x9A5528))),
    ("Labrador",    pup([0, 2, 0, 0, 1, 0, 3, 0, 0, 0, 0], with(coat(0xE9D3A6, 0xFFF6E2, 0xB89668),
        [(tint::EAR, 0xB89668), (tint::TAIL_TIP, 0xE9D3A6)]))),
    ("Corgi",       pup([0, 1, 0, 0, 1, 0, 1, 1, 0, 0, 0], coat(0xDD8E45, 0xFFF1DB, 0x9A5528))),
    ("Beagle",      pup([0, 2, 0, 0, 1, 0, 4, 1, 0, 1, 0], with(coat(0xB9713F, 0xFFF3DF, 0x4A2F28),
        [(tint::EAR, 0x7B4B32)]))),
    ("Dachshund",   pup([2, 3, 3, 0, 0, 0, 4, 3, 1, 0, 0], with(coat(0x5E3828, 0xC98A55, 0x3E241C),
        [(tint::EAR, 0x43271E)]))),
    ("Husky",       pup([0, 0, 0, 0, 0, 0, 6, 2, 0, 0, 0], with(coat(0x6F7888, 0xF1F4F6, 0x464C5C),
        [(tint::EYE_LEFT, 0x5FC4E8), (tint::EYE_RIGHT, 0x5FC4E8)]))),
    ("Poodle",      pup([0, 4, 2, 0, 1, 3, 2, 0, 2, 0, 3], with(coat(0xF1EEEA, 0xFFFFFF, 0xCFC8C6),
        [(tint::HAIR, 0xF1EEEA)]))),
    ("Dalmatian",   pup([0, 2, 0, 0, 0, 0, 4, 7, 2, 2, 3], with(coat(0xF4F2EE, 0xFFFFFF, 0x33303C),
        [(tint::EAR, 0x33303C), (tint::FACE, 0x33303C)]))),
    ("Border collie", pup([0, 5, 0, 0, 0, 0, 6, 1, 0, 0, 0], with(coat(0x2F2D3A, 0xF7F5F0, 0x1D1B26),
        [(tint::EYE_RIGHT, 0x5FC4E8)]))),
    ("Bernese",     pup([1, 2, 1, 0, 0, 0, 5, 1, 1, 0, 0], with(coat(0x2B2730, 0xFBF4E8, 0x8A4A2A),
        [(tint::MUZZLE, 0xC9743C), (tint::PAWS, 0xC9743C)]))),
    ("Spaniel",     pup([0, 8, 1, 1, 0, 0, 1, 1, 0, 5, 1], with(coat(0xA8552F, 0xFBEFDD, 0xFBEFDD),
        [(tint::EAR, 0x8A4025)]))),
    ("Schnauzer",   pup([0, 5, 4, 0, 0, 0, 1, 3, 1, 0, 0], coat(0x6C6E7A, 0xE6E7EA, 0x43444F))),
    ("Bubblegum",   pup([0, 7, 2, 1, 3, 9, 5, 10, 0, 6, 2], with(coat(0xF6B3CB, 0xFFF0F4, 0xB7A2EE),
        [(tint::HAIR, 0x9ADBE8), (tint::HAIR_TIP, 0xB7A2EE), (tint::TAIL, 0x9ADBE8),
         (tint::TAIL_TIP, 0xB7A2EE), (tint::EYE_LEFT, 0x5B8FE0), (tint::EYE_RIGHT, 0x5B8FE0)]))),
    ("Stardust",    pup([0, 1, 0, 1, 2, 5, 6, 10, 1, 7, 2], with(coat(0x39386E, 0xB9B4F0, 0xF5E7A0),
        [(tint::EAR_INNER, 0x8F7FE0), (tint::HAIR, 0x6D5FD0), (tint::HAIR_TIP, 0xF5A8E0),
         (tint::FACE, 0xF5E7A0), (tint::EYE_LEFT, 0xF5C84E), (tint::EYE_RIGHT, 0x66D9E8),
         (tint::CHEEKS, 0xF5E7A0)]))),
];

pub fn presets() -> &'static [(&'static str, Look)] {
    &PRESETS
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn tables_are_consistent() {
        for slot in SLOTS {
            assert_eq!(items(slot)[0].price, 0, "{slot:?}");
            assert!(items(slot)[1..].iter().all(|i| i.price > 0), "{slot:?}: only the start is free");
            let names: HashSet<_> = items(slot).iter().map(|i| i.name).collect();
            assert_eq!(names.len(), items(slot).len(), "{slot:?}");
        }
        // Every colour area can be reached in the creator exactly once.
        let mut tints: Vec<_> = PARTS.iter().flat_map(|p| p.tints).map(|t| t.0).collect();
        tints.sort();
        assert_eq!(tints, (0..tint::COUNT).collect::<Vec<_>>());
    }

    #[test]
    fn looks_survive_a_round_trip() {
        for (name, look) in presets() {
            let mut look = *look;
            look.put_on(Slot::Hat, 7);
            look.dyes[3] = [0x010203, 0xFFFFFF, 0xA0B0C0];
            look.mark[24] = 15;
            assert_eq!(Look::from_bytes(&look.to_bytes()), Some(look), "{name}");
        }
    }

    #[test]
    fn impossible_looks_are_rejected() {
        let good = Look::default().to_bytes();
        assert!(Look::from_bytes(&good[1..]).is_none());
        assert!(Look::from_bytes(&[&good[..], &[0]].concat()).is_none());
        let wear = part::COUNT + tint::COUNT * 3;
        for at in [part::EARS, wear, LOOK_BYTES - 1] {
            let mut bad = good;
            bad[at] = 200;
            assert!(Look::from_bytes(&bad).is_none(), "byte {at}");
        }
    }
}
