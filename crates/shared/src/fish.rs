//! Fish species, all of them real. Every location owns a block of 1000 ids, and a species id is
//! `location * 1000 + row`. Players' collections store these ids, so rows may
//! only be appended, never removed or reordered.

/// The family a fish looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Angelfish,
    Angler,
    Arapaima,
    Archerfish,
    Arowana,
    Bannerfish,
    Barb,
    Barracuda,
    Barreleye,
    Bass,
    Basslet,
    Betta,
    Bichir,
    Birdwrasse,
    Blenny,
    Blobfish,
    Bonefish,
    Boxfish,
    Bream,
    Butterflyfish,
    Carp,
    Catfish,
    Chimaera,
    Cichlid,
    Clownfish,
    Cobia,
    Cod,
    Corydoras,
    Damsel,
    Disc,
    Dolphinfish,
    Dorado,
    Dory,
    Dragonet,
    Drum,
    EagleRay,
    Eel,
    Elephantnose,
    Fangtooth,
    Filefish,
    Firefish,
    Flatfish,
    Flyingfish,
    Foxface,
    Frogfish,
    Gar,
    Glassfish,
    Goatfish,
    Goblin,
    Goby,
    Goldfish,
    Gourami,
    Grayling,
    Grenadier,
    Grouper,
    Gulper,
    Guppy,
    Gurnard,
    Halfbeak,
    Hammerhead,
    Hatchet,
    Herring,
    Jack,
    Killifish,
    Knifefish,
    Lancetfish,
    Lanternfish,
    Leaffish,
    Lionfish,
    Loach,
    Lobefin,
    Lookdown,
    Lumpfish,
    Lungfish,
    Mackerel,
    Manta,
    Milkfish,
    Minnow,
    Mola,
    Moray,
    Mudskipper,
    Mullet,
    Napoleon,
    Needlefish,
    Opah,
    Paddlefish,
    Parrotfish,
    Perch,
    Pike,
    Pipefish,
    Piranha,
    Pleco,
    Pomfret,
    Puffer,
    Ray,
    ReefAngel,
    Remora,
    Ribbon,
    Roach,
    Roosterfish,
    Roughy,
    Sailfin,
    Sailfish,
    Sawfish,
    Scorpionfish,
    Sculpin,
    Seabream,
    Seadragon,
    Seahorse,
    Shark,
    Snakehead,
    Snapper,
    Snook,
    Squirrelfish,
    Stickleback,
    Sturgeon,
    Sunfish,
    Swordfish,
    Tang,
    Tetra,
    Thresher,
    Tigerperch,
    Toadfish,
    TorpedoRay,
    Triggerfish,
    Tripod,
    Trout,
    Tuna,
    Viperfish,
    WhaleShark,
    Wolffish,
    Wrasse,
}

impl Shape {
    pub const ALL: [Shape; 132] = {
        use Shape::*;
        [
            Angelfish, Angler, Arapaima, Archerfish, Arowana, Bannerfish, Barb, Barracuda, Barreleye, Bass, Basslet,
            Betta, Bichir, Birdwrasse, Blenny, Blobfish, Bonefish, Boxfish, Bream, Butterflyfish, Carp, Catfish,
            Chimaera, Cichlid, Clownfish, Cobia, Cod, Corydoras, Damsel, Disc, Dolphinfish, Dorado, Dory, Dragonet,
            Drum, EagleRay, Eel, Elephantnose, Fangtooth, Filefish, Firefish, Flatfish, Flyingfish, Foxface, Frogfish,
            Gar, Glassfish, Goatfish, Goblin, Goby, Goldfish, Gourami, Grayling, Grenadier, Grouper, Gulper, Guppy,
            Gurnard, Halfbeak, Hammerhead, Hatchet, Herring, Jack, Killifish, Knifefish, Lancetfish, Lanternfish,
            Leaffish, Lionfish, Loach, Lobefin, Lookdown, Lumpfish, Lungfish, Mackerel, Manta, Milkfish, Minnow, Mola,
            Moray, Mudskipper, Mullet, Napoleon, Needlefish, Opah, Paddlefish, Parrotfish, Perch, Pike, Pipefish,
            Piranha, Pleco, Pomfret, Puffer, Ray, ReefAngel, Remora, Ribbon, Roach, Roosterfish, Roughy, Sailfin,
            Sailfish, Sawfish, Scorpionfish, Sculpin, Seabream, Seadragon, Seahorse, Shark, Snakehead, Snapper, Snook,
            Squirrelfish, Stickleback, Sturgeon, Sunfish, Swordfish, Tang, Tetra, Thresher, Tigerperch, Toadfish,
            TorpedoRay, Triggerfish, Tripod, Trout, Tuna, Viperfish, WhaleShark, Wolffish, Wrasse,
        ]
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pattern {
    Plain,
    /// Dark back and bright sides, as most fish of open water have them.
    Silver,
    Spots,
    /// Fine dots all over.
    Dots,
    Stripes,
    /// One line from the eye to the tail.
    Line,
    /// Many thin bands from back to belly.
    Bands,
    /// Three broad ones.
    Bars,
    /// Blotches that hang over the back.
    Saddles,
    Scales,
    Gradient,
    Patches,
    Marble,
    Rings,
    Net,
    /// Winding lines.
    Maze,
    /// A single spot near the tail.
    EyeSpot,
    /// The head has the accent colour.
    Masked,
    /// The rear half has it.
    Halves,
    /// Organs that glow in the dark of the deep.
    Lights,
}

impl Pattern {
    pub const ALL: [Pattern; 20] = {
        use Pattern::*;
        [
            Plain, Silver, Spots, Dots, Stripes, Line, Bands, Bars, Saddles, Scales, Gradient,
            Patches, Marble, Rings, Net, Maze, EyeSpot, Masked, Halves, Lights,
        ]
    };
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

/// One row of a table.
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
        0 => &LAKE,
        _ => &[],
    }
}

pub fn get(id: u16) -> Option<&'static Species> {
    species_of(id / IDS_PER_LOCATION).get((id % IDS_PER_LOCATION) as usize)
}

/// The words that rows are written in.
mod words {
    pub use super::Pattern::*;
    pub use super::Rarity::*;
    pub use super::Shape::*;
    pub use super::Weather::{Any, Clear, Rain};
    pub use super::time::{ALL as AL, DAWN as DN, DAY as DY, DUSK as DK, NIGHT as NT};
    pub use super::zone::{ALL as AZ, DEEP as D, REEDS as R, SHORE as S};
    pub use super::Species;
    pub(super) use super::f;
}
#[cfg(test)]
use words::*;

mod lake;
mod streams;
mod asia;
mod amazon;
mod africa;
mod deep;
mod cold;
mod reef;
mod coast;
mod ocean;
#[cfg(test)]
mod tests;

/// Fish in a chapter of the book.
pub const CHAPTER: usize = 100;
/// The chapter that comes with the rain instead of living in one place.
pub const RAIN: usize = 8;

pub struct Chapter {
    pub title: &'static str,
    /// Where its fish are at home, see `homes` in the files of `map/`.
    pub home: &'static str,
    /// A line shows for every quarter of the chapter that was caught.
    pub verse: [&'static str; 4],
    /// The fish on its flag.
    pub mascot: u16,
}

#[rustfmt::skip]
pub const CHAPTERS: [Chapter; 10] = [
    Chapter {
        title: "The Lake", mascot: 43,
        home: "At home in the quiet north of the warm lake.",
        verse: [
            "Carp find food with their barbels, which can taste.",
            "A tench hides in the mud while the lake is frozen over.",
            "Every eel in here was born in the Sargasso Sea.",
            "Lake sturgeons can live for more than a hundred years.",
        ],
    },
    Chapter {
        title: "Rivers & Streams", mascot: 132,
        home: "At home among the reeds, by the boardwalk and around the dock.",
        verse: [
            "Sculpins have no swim bladder. They hop along the bottom.",
            "A male stickleback builds the nest and guards the eggs.",
            "Trout need cold water with plenty of air in it.",
            "Sturgeons were here before most of the dinosaurs.",
        ],
    },
    Chapter {
        title: "Asian Waters", mascot: 204,
        home: "At home on the shore below the willows.",
        verse: [
            "Gouramis breathe air with an organ called the labyrinth.",
            "An archerfish shoots down insects with a jet of water.",
            "Male bettas keep their eggs in a nest of bubbles.",
            "The Mekong giant catfish has no teeth when it is grown.",
        ],
    },
    Chapter {
        title: "The Amazon", mascot: 341,
        home: "At home under the autumn trees on both sides of the dock.",
        verse: [
            "Discus feed their young with the skin of their sides.",
            "The stripe of a neon tetra fades while it sleeps.",
            "An electric eel is not an eel. It is a knifefish.",
            "The arapaima has to come up for air every few minutes.",
        ],
    },
    Chapter {
        title: "African Waters", mascot: 407,
        home: "At home in the lantern harbour, along the quay.",
        verse: [
            "Many cichlids carry their eggs in the mouth.",
            "An elephantnose fish finds its way with weak electricity.",
            "Lungfish sleep through the dry season in a cocoon.",
            "Some killifish live for only a few months, between rains.",
        ],
    },
    Chapter {
        title: "The Deep Sea", mascot: 548,
        home: "At home over the moon. Cast far from the end of the dock.",
        verse: [
            "Three quarters of the fish down here make their own light.",
            "The lure of an anglerfish glows because of bacteria.",
            "Every night lanternfish swim up to feed, and down again.",
            "The coelacanth was thought extinct until 1938.",
        ],
    },
    Chapter {
        title: "Cold Seas", mascot: 604,
        home: "At home on the cold island, by the bones and below the crystals.",
        verse: [
            "Icefish have clear blood, without any red in it.",
            "Salmon find the river they were born in by its smell.",
            "A wolffish grows new teeth every year.",
            "Greenland sharks can live for more than 250 years.",
        ],
    },
    Chapter {
        title: "The Coral Reef", mascot: 702,
        home: "At home in the harbour, where the water runs over the edge.",
        verse: [
            "All clownfish are born male. Some become female later.",
            "Cleaner wrasses have customers who wait in line.",
            "Parrotfish bite off coral and leave white sand behind.",
            "With seahorses it is the father who carries the young.",
        ],
    },
    Chapter {
        title: "Coast & Estuary", mascot: 866,
        home: "At home wherever it rains.",
        verse: [
            "Mudskippers breathe through their skin while it is wet.",
            "Rain washes food into the bay, and everybody comes.",
            "Drums make their sound with the swim bladder.",
            "The saw of a sawfish feels the heartbeat of its prey.",
        ],
    },
    Chapter {
        title: "The Open Ocean", mascot: 971,
        home: "At home around the moon tree and below the stairs.",
        verse: [
            "Flyingfish can glide for more than two hundred metres.",
            "Tuna keep their muscles warmer than the sea.",
            "An ocean sunfish lays more eggs than any other fish.",
            "The whale shark is the biggest fish, and eats plankton.",
        ],
    },
];

/// All chapters one after the other: a chapter is `row / CHAPTER`.
static LAKE: [Species; 1000] = {
    let chapters: [&[Species; CHAPTER]; 10] = [
        &lake::FISH, &streams::FISH, &asia::FISH, &amazon::FISH, &africa::FISH, &deep::FISH, &cold::FISH, &reef::FISH, &coast::FISH, &ocean::FISH,
    ];
    let mut all = [lake::FISH[0]; 1000];
    let mut row = 0;
    while row < all.len() {
        all[row] = chapters[row / CHAPTER][row % CHAPTER];
        row += 1;
    }
    all
};
