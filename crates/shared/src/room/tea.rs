//! The home of the tea lady: a platform in a tree above the lake, with one low
//! round table for everybody.

use super::{Room, Ware};

pub const ROOM: Room = Room {
    plan: &[
        "########################",
        "########################",
        "########################",
        "########################",
        "########################",
        "########################",
        "########################",
        "##########...........###",
        "###.#####............###",
        "##...#############....##",
        "##.......#########....##",
        "####.....#########....##",
        "####..................##",
        "####.................###",
        "###########..###########",
    ],
    door: (12.0, 14.3),
    // She lies on the branch above the table; this is the floor below her.
    trader: (13.38, 11.63),
    talk: (12.2, 12.7),
    seats: &[(9.85, 8.72), (16.95, 8.72), (8.3, 10.3), (18.4, 10.3), (15.35, 12.5)],
    wares: &[
        // The kettle, the cups of the guests, and the jars.
        Ware { at: (8.9, 4.8), size: (3.2, 2.9), part: 0 },
        Ware { at: (19.8, 5.8), size: (5.0, 1.7), part: 0 },
        Ware { at: (2.9, 4.8), size: (4.0, 1.5), part: 0 },
        // Lights in cups on the chest, and a tree in one by the railing.
        Ware { at: (2.0, 7.1), size: (1.7, 1.3), part: 0 },
        Ware { at: (21.4, 8.6), size: (1.6, 2.2), part: 0 },
    ],
};
