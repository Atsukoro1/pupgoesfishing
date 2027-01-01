//! The cold island on top: blue moss, crystals and bare trees around a lake
//! with ice on it, where a tree carries the moon.

use super::land::{Island, Put, Shape, oval, wobble};
use super::{LARGE, MEDIUM, Prop, SMALL, SNOW, look};

pub const ISLAND: Island = Island {
    at: (0, 0),
    shape,
    ways: &[
        // From the door below the stairs and the crystals to the bones.
        (&[
            (52.0, 10.4), (60.0, 9.9), (69.0, 9.9), (77.6, 11.2), (84.6, 14.2), (89.4, 18.8),
            (91.4, 24.0), (91.2, 30.0), (90.6, 35.0), (91.0, 41.0),
        ], 0.98),
        // The other way around: past the crystals in the west to the bridge.
        (&[
            (52.0, 10.4), (46.0, 12.4), (41.0, 16.0), (38.4, 21.4), (39.2, 27.0), (43.4, 32.0),
            (51.4, 35.6), (59.0, 35.8), (67.0, 36.4), (74.0, 36.8), (79.6, 36.4),
        ], 0.98),
        (&[(51.6, 35.8), (51.8, 39.4)], 1.05),
        // Through the watchers to the bones.
        (&[(79.6, 36.4), (85.0, 37.4), (90.8, 36.6)], 0.95),
        // To the moon tree.
        (&[(85.0, 25.0), (91.4, 25.0)], 0.9),
    ],
    plazas: &[(52.0, 10.2, 1.9), (79.6, 36.3, 2.3), (51.8, 37.0, 1.6), (90.9, 38.8, 1.6)],
    glades: &[
        (79.6, 36.3, 5.0), (62.0, 6.6, 5.0), (89.5, 12.5, 4.5), (96.0, 17.0, 3.5), (36.0, 17.0, 4.5),
        (36.4, 27.0, 4.0), (62.0, 38.4, 3.5), (96.0, 33.0, 3.5), (46.0, 35.6, 3.0),
    ],
    homes: &[
        (6, 81, 27), (6, 80, 20), (6, 48, 22), // by the bones, and below the crystals on both sides
        (9, 65, 24), (9, 71, 17), (9, 69, 31), // around the moon tree, and below the stairs
    ],
    places: PLACES,
    grass: Some(4),
    banks: &[
        (&[(93.4, 18.6), (96.0, 19.4), (98.6, 18.8)], 8.0),
        (&[(34.0, 21.6), (35.6, 22.4), (37.2, 22.0)], 7.0),
        (&[(56.6, 8.9), (60.0, 9.0), (64.4, 8.9)], 5.0),
    ],
};

/// The small island in the lake, where the moon tree stands.
pub const ISLET: (i32, i32) = (71, 24);

/// A long island with a cape in the south-east, where the watchers look down
/// on both bridges.
fn shape(x: i32, y: i32) -> Shape {
    let rough = wobble(x, y);
    let main = (1.0 - oval(x, y, (66.0, 20.8), (34.4, 16.6)) - rough * 0.3) / 0.1;
    let west = (1.0 - oval(x, y, (47.0, 27.0), (15.0, 12.4)) - rough * 0.3) / 0.15;
    let cape = (1.0 - oval(x, y, (85.0, 31.0), (12.6, 10.8)) - rough * 0.3) / 0.17;
    // The side behind the bones goes down to the bridge in one bow.
    let flank = (1.0 - oval(x, y, (89.6, 27.0), (10.8, 12.0)) - rough * 0.3) / 0.17;
    // The shore between the two bridges, with room for what grows there.
    let south = (1.0 - oval(x, y, (66.0, 35.0), (15.0, 5.4)) - rough * 0.3) / 0.3;
    let north = (1.0 - oval(x, y, (62.0, 11.0), (15.0, 7.0)) - rough * 0.3) / 0.2;
    // An open water with a bay below the door and one towards the bridge, and
    // one around the small island that reaches up to the crystals.
    let open = oval(x, y, (54.4, 22.4), (12.4, 7.2))
        .min(oval(x, y, (49.4, 19.0), (7.0, 4.8)))
        .min(oval(x, y, (51.2, 26.6), (6.4, 4.8)));
    let round = oval(x, y, (71.6, 24.4), (12.6, 8.8)).min(oval(x, y, (76.6, 18.8), (6.2, 4.4)));
    let lake = open.min(round).min(oval(x, y, (62.0, 23.4), (9.0, 5.6))) + rough * 0.5;
    // Between them a cape with a bush on it, from where a line reaches far out.
    let cape_of_ice = oval(x, y, (62.8, 14.8), (5.4, 3.0)) + rough * 0.5;
    let islet = oval(x, y, (ISLET.0 as f32, ISLET.1 as f32), (5.5, 4.5)) + rough * 0.4;
    Shape {
        land: main.max(cape).max(north).max(west).max(south).max(flank),
        water: ((1.0 - lake) / 0.15).min((islet - 1.0) / 0.4).min((cape_of_ice - 1.0) / 0.4),
        beach: ((1.2 - lake) / 0.15).min((islet - 0.55) / 0.3).min((cape_of_ice - 0.5) / 0.3),
        deep: ((0.66 - lake) / 0.13).min((islet - 1.9) / 0.55).min((cape_of_ice - 2.0) / 0.6),
    }
}

/// What stands where: kind, look, mirrored, and the place in tiles.
#[rustfmt::skip]
const PLACES: &[Put] = {
    use Prop::*;
    &[
        // The door at the far end, between crystals.
        (Door, 0, false, 52.0, 8.4),
        (Crystal, look(1, LARGE), false, 48.2, 8.6),
        (Crystal, look(1, SMALL), true, 49.6, 9.2),
        (Crystal, look(0, MEDIUM), true, 55.4, 8.2),
        (Lantern, 3, false, 54.6, 12.6),

        // A bare grove on the northern edge.
        (BoneTree, LARGE, false, 61.2, 7.4),
        (BoneTree, MEDIUM, true, 65.0, 6.4),
        (BoneTree, SMALL, false, 58.8, 8.4),
        (Bush, look(SNOW, MEDIUM), false, 63.0, 8.2),
        (Bush, look(SNOW, SMALL), true, 66.8, 7.6),
        (Rock, 2, false, 60.0, 8.8),
        (Lantern, 2, false, 68.4, 8.2),

        // The stairs that lead to a seat in the sky.
        (Stairs, 0, false, 72.0, 8.2),
        (Islet, 7, false, 81.8, 3.2),
        (Spiral, look(SNOW, MEDIUM), false, 80.6, 9.4),
        (Spiral, look(SNOW, SMALL), true, 78.6, 8.9),

        // The crystal corner in the north-east.
        (Crystal, look(0, LARGE), false, 88.4, 13.0),
        (Crystal, look(1, MEDIUM), false, 90.8, 14.8),
        (Crystal, look(0, SMALL), true, 86.6, 11.6),
        (Bush, look(SNOW, MEDIUM), true, 92.4, 16.4),
        (Lantern, 2, false, 81.6, 14.0),
        (Bush, look(SNOW, MEDIUM), false, 63.4, 13.6),
        (Crystal, look(0, SMALL), true, 65.4, 13.2),

        // The way through the bones of a star whale.
        (BoneTree, LARGE, true, 96.6, 15.8),
        (BoneTree, SMALL, false, 94.6, 17.0),
        (Skull, 0, false, 95.4, 21.0),
        (Rib, 0, false, 91.4, 25.6),
        (Rib, 1, false, 91.3, 28.2),
        (Rib, 2, false, 91.0, 30.8),
        (Rib, 3, false, 90.7, 33.4),
        (Rock, 2, true, 96.0, 29.0),
        (Bush, look(SNOW, SMALL), true, 96.2, 33.6),
        (BoneTree, MEDIUM, false, 95.6, 36.4),
        (Lantern, 2, false, 87.2, 23.2),

        // The circle of watchers on the cape.
        (Watcher, 0, false, 79.6, 32.8),
        (Watcher, 1, false, 83.6, 34.0),
        (Watcher, 2, true, 75.8, 34.2),
        (Watcher, 3, false, 75.4, 38.0),
        (Watcher, 2, false, 82.6, 40.0),
        (Crystal, look(1, SMALL), false, 86.0, 40.0),
        (Lantern, 3, false, 87.6, 35.0),

        // The southern shore, between the two bridges.
        (Crystal, look(0, MEDIUM), false, 60.6, 38.6),
        (Crystal, look(1, SMALL), true, 62.4, 39.0),
        (Bush, look(SNOW, MEDIUM), false, 65.6, 38.4),
        (Lantern, 2, false, 61.0, 33.4),
        (Crystal, look(1, MEDIUM), false, 59.0, 32.2),
        (Bush, look(SNOW, SMALL), false, 57.0, 32.8),
        (Bush, look(SNOW, SMALL), true, 47.4, 36.0),
        (BoneTree, SMALL, true, 45.6, 35.2),

        // Crystals and bare trees in the west.
        (BoneTree, LARGE, false, 36.0, 17.4),
        (BoneTree, SMALL, true, 38.6, 15.0),
        (Crystal, look(1, MEDIUM), false, 34.6, 19.6),
        (Bush, look(SNOW, SMALL), false, 36.6, 19.4),
        (Lantern, 3, false, 41.6, 19.4),
        (Crystal, look(0, LARGE), true, 36.0, 27.0),
        (Crystal, look(1, SMALL), false, 37.8, 28.4),
        (Spiral, look(SNOW, LARGE), false, 40.0, 32.4),
        (Lantern, 2, false, 45.8, 31.4),

        // The moon tree has the small island to itself.
        (MoonTree, 0, false, 71.0, 24.2),
        (MoonBench, 0, false, 73.4, 24.6),

        // Small islands adrift.
        (Islet, 4, false, 110.0, 13.0),
        (Islet, 6, false, 102.6, 6.0),
        (Islet, 5, false, 24.0, 9.6),
        (Islet, 6, true, 30.6, 33.6),
        (Islet, 6, false, 84.6, 60.0),
        (Islet, 5, true, 128.6, 41.0),
    ]
};
