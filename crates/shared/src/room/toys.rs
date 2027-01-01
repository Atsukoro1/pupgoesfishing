//! The room of the toy maker: a workshop under the roof, and a railway that
//! runs around all of it.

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
        "########################",
        "########################",
        "########################",
        "####...##.......########",
        "##....###............###",
        "#....................###",
        "#####..............#####",
        "#####.....#..#....######",
        "###########..###########",
    ],
    door: (12.0, 15.3),
    trader: (12.75, 9.5),
    talk: (12.75, 11.0),
    // Before his bed, on a tin of paint, and two in the tub.
    seats: &[(5.75, 10.07), (6.5, 12.07), (18.0, 11.07), (20.125, 11.07)],
    wares: &[
        // The boombox, the chess on his suitcase, the game that the marbles
        // fall through, the ball on his bed, the dice, and the ducks.
        Ware { at: (15.4, 9.3), size: (2.2, 1.6), part: 0 },
        Ware { at: (8.0, 11.3), size: (2.0, 1.7), part: 0 },
        Ware { at: (19.3, 8.3), size: (1.9, 1.8), part: 0 },
        Ware { at: (5.9, 6.8), size: (1.1, 1.1), part: 0 },
        Ware { at: (2.4, 8.3), size: (1.6, 1.0), part: 0 },
        Ware { at: (10.1, 7.5), size: (3.2, 1.7), part: 0 },
    ],
};
