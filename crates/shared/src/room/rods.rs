//! The home of the rod maker: his old boat, upside down, with the lake in it.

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
        "##########....##########",
        "#######.......##########",
        "#############....#######",
        "#############....#######",
        "#############........###",
        "########..............##",
        "#########..#..........##",
        "###########.........####",
        "###########..###########",
    ],
    door: (12.0, 15.5),
    trader: (9.75, 9.9),
    talk: (9.75, 12.4),
    // Two on the edge beside him with their paws in the water, a coil of rope
    // near the stove, and a bucket.
    seats: &[(7.35, 8.9), (12.3, 8.9), (15.4, 10.7), (20.4, 11.7)],
    wares: &[
        // What dries under the keel, and what waits in the trap.
        Ware { at: (12.0, 4.0), size: (12.0, 3.0), part: 0 },
        Ware { at: (21.9, 15.0), size: (2.6, 5.4), part: 0 },
    ],
};
