//! The room of the tailor: a round burrow with a deep chair in the middle.

use super::{Room, Ware};

pub const ROOM: Room = Room {
    plan: &[
        "######################",
        "######################",
        "######################",
        "######################",
        "######################",
        "######################",
        "######################",
        "######################",
        "######################",
        "###.....#.######...###",
        "###..............#.###",
        "####.#..........######",
        "#######.#.......######",
        "##########..##########",
        "##########..##########",
    ],
    door: (11.0, 14.4),
    trader: (12.9, 8.75),
    talk: (11.9, 10.8),
    // Two balls of wool, the stool and the pile of cloth.
    seats: &[(4.5, 11.7), (7.5, 12.5), (9.5, 9.5), (18.25, 10.6)],
    wares: &[
        // The tree with the hats, the wool that wears glasses, the scarves
        // before the nest and the clothes on the line.
        Ware { at: (8.1, 7.3), size: (3.6, 5.4), part: 0 },
        Ware { at: (17.25, 9.2), size: (2.9, 2.6), part: 1 },
        Ware { at: (4.5, 6.4), size: (4.6, 2.6), part: 2 },
        Ware { at: (16.5, 5.5), size: (5.2, 3.2), part: 3 },
    ],
};
