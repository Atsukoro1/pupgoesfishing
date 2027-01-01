//! The warm island in the south-west, where pups arrive: autumn trees around a
//! lake with the big dock, and the giant sleeper beside it.

use super::land::{Island, Put, Shape, oval, pebble, wobble};
use super::{APRICOT, CORAL, LARGE, LILAC, MEDIUM, MINT, Prop, SMALL, look};

pub const ISLAND: Island = Island {
    at: (-1, 36),
    shape,
    ways: &[
        // From the sleeper past the dock to the fire.
        (&[(27.0, 64.6), (31.0, 65.0), (38.0, 64.4), (46.0, 63.6), (55.0, 64.2), (60.0, 62.6)], 1.05),
        // Up to the dock.
        (&[(48.0, 64.0), (47.6, 60.0), (48.0, 56.0), (48.0, 52.5)], 1.05),
        // From the sleeper past the mushrooms and the reeds to the northern
        // shore and the bridge there.
        (&[
            (25.5, 65.0), (22.0, 61.0), (18.6, 55.0), (15.2, 49.0), (14.2, 42.0), (14.2, 34.6),
            (16.0, 29.4), (21.0, 26.2), (28.0, 25.2), (37.0, 24.6), (44.0, 25.2), (50.0, 25.0),
        ], 0.98),
        (&[(50.0, 25.4), (50.0, 22.8)], 1.05),
        // On to the other bridge, and down to the fire.
        (&[(50.0, 25.0), (57.0, 25.4), (63.6, 27.0), (69.0, 30.6), (72.0, 36.6), (72.6, 45.6)], 0.98),
        (&[(72.6, 45.6), (76.6, 46.0)], 1.05),
        (&[(72.6, 45.6), (73.0, 51.0), (71.8, 56.6), (68.6, 60.2), (65.0, 61.5)], 0.98),
    ],
    plazas: &[(63.5, 62.2, 3.7), (50.0, 24.6, 1.7), (72.8, 45.8, 1.8)],
    glades: &[
        (36.5, 57.5, 5.5), (43.0, 59.0, 3.0), (64.0, 57.0, 6.5), (55.0, 60.0, 3.5), (30.0, 58.0, 5.0),
        (9.6, 47.0, 5.0), (8.0, 36.0, 4.0), (13.0, 27.4, 4.5), (41.0, 68.4, 3.0), (75.0, 38.0, 4.0),
        (33.0, 22.6, 4.0), (57.0, 23.0, 4.0), (62.0, 27.6, 2.4), (74.6, 54.0, 3.0),
    ],
    homes: &[
        (0, 33, 31), (0, 25, 27), // the lake: the quiet north
        (1, 20, 35), (1, 34, 49), (1, 50, 46), // the boardwalk, the reeds beside the dock, and the dock
        (2, 24, 44), // the shore below the willows, towards the sleeper
        (3, 42, 52), (3, 62, 48), // under the autumn trees on both sides of the dock
        (5, 50, 36), // over the moon
    ],
    places: PLACES,
    grass: Some(0),
    banks: &[
        (&[(33.0, 67.6), (40.0, 69.7), (48.0, 69.2), (54.0, 68.0)], 10.0),
        (&[(27.0, 53.4), (30.0, 54.0), (33.6, 53.2)], 7.0),
        (&[(68.6, 62.4), (72.0, 61.2), (74.6, 58.8)], 9.0),
    ],
};

/// In the south and the west the shores are those of the lake there was before
/// there were three islands.
fn shape(x: i32, y: i32) -> Shape {
    let rough = wobble(x, y);
    let coast = oval(x, y, (48.0, 37.0), (44.0, 33.0)) + rough * 0.3;
    // Its sides bulge around the mushrooms, the lilac trees and the bushes in
    // the east, with bays between them that let the sky in.
    let bounds = pebble(x, y, (41.0, 46.6), (36.0, 25.4))
        .min(oval(x, y, (9.4, 47.6), (6.6, 6.2)))
        .min(oval(x, y, (74.6, 37.0), (4.6, 5.0)))
        .min(oval(x, y, (74.4, 53.6), (5.4, 6.2)))
        + rough * 0.3;
    let bays = oval(x, y, (2.6, 41.8), (5.2, 2.5)).min(oval(x, y, (79.2, 42.3), (3.8, 2.4))) + rough * 0.5;
    let lake = oval(x, y, (48.0, 33.0), (31.0, 19.0)) + rough * 0.55;
    let basin = pebble(x, y, (39.5, 41.5), (28.5, 13.6)) + rough * 0.5;
    // A cape in the north-east, from where a line reaches the deep.
    let cape = oval(x, y, (61.6, 27.0), (5.4, 4.0)) + rough * 0.6;
    Shape {
        land: ((1.0 - coast) / 0.055).min((1.0 - bounds) / 0.1).min((bays - 1.0) / 0.4),
        water: ((1.0 - lake) / 0.085).min((1.0 - basin) / 0.17).min((cape - 1.0) / 0.4),
        beach: ((1.14 - lake) / 0.085).min((1.24 - basin) / 0.17).min((cape - 0.52) / 0.3),
        deep: ((0.62 - lake) / 0.067).min((0.56 - basin) / 0.14).min((cape - 2.0) / 0.6),
    }
}

/// What stands where: kind, look, mirrored, and the place in tiles.
#[rustfmt::skip]
const PLACES: &[Put] = {
    use Prop::*;
    &[
        // The way to the dock: two ferns bow to each other over it.
        (Spiral, look(MINT, LARGE), false, 45.4, 57.4),
        (Spiral, look(MINT, LARGE), true, 50.3, 57.4),
        (Lantern, 0, false, 45.3, 62.0),
        (Sign, 0, false, 50.6, 62.2),
        (PaperBoat, 0, false, 55.6, 50.4),

        // The grove between the sleeper and the dock, tall in the middle.
        (CloudTree, look(CORAL, LARGE), false, 36.6, 58.0),
        (CloudTree, look(APRICOT, MEDIUM), false, 40.2, 57.0),
        (CloudTree, look(CORAL, SMALL), true, 33.4, 57.2),
        (Bush, look(APRICOT, MEDIUM), false, 38.6, 59.3),
        (Bush, look(CORAL, SMALL), false, 34.6, 59.4),
        (Mushroom, look(CORAL, SMALL), false, 41.6, 58.8),
        (Rock, 0, false, 32.2, 59.0),

        // The sleeper and the garden.
        (Sleeper, 0, false, 28.5, 63.0),
        (CloudTree, look(APRICOT, LARGE), true, 27.8, 56.4),
        (CloudTree, look(CORAL, MEDIUM), false, 31.6, 55.2),
        (Bush, look(CORAL, MEDIUM), false, 24.4, 56.6),
        (Bush, look(APRICOT, MEDIUM), true, 34.4, 62.8),
        (Mushroom, look(CORAL, MEDIUM), false, 35.8, 62.4),
        (Mushroom, look(CORAL, SMALL), true, 36.8, 63.0),
        (Lantern, 1, false, 33.2, 66.6),
        (Lantern, 1, false, 23.0, 64.2),

        // A seat on the southern edge, looking out into the sky.
        (MoonBench, 0, false, 41.0, 68.6),
        (Lantern, 0, false, 43.4, 68.4),
        (Bush, look(LILAC, MEDIUM), false, 38.6, 69.0),
        (Bush, look(CORAL, SMALL), true, 37.0, 69.4),

        // The fire, sheltered by a half circle of trees.
        (Fire, 0, false, 63.5, 62.3),
        (MoonBench, 0, false, 63.5, 60.4),
        (Cushion, 2, false, 61.2, 62.1),
        (Cushion, 1, false, 65.8, 62.0),
        (Cushion, 0, false, 62.2, 64.0),
        (Cushion, 3, false, 64.9, 63.9),
        (CloudTree, look(CORAL, LARGE), true, 60.4, 57.2),
        (CloudTree, look(APRICOT, LARGE), false, 66.6, 56.8),
        (CloudTree, look(APRICOT, MEDIUM), true, 57.0, 58.6),
        (CloudTree, look(CORAL, MEDIUM), false, 70.2, 57.8),
        (Bush, look(CORAL, MEDIUM), false, 63.4, 57.6),
        (Bush, look(APRICOT, SMALL), false, 58.8, 59.4),
        (Bush, look(LILAC, SMALL), true, 68.6, 58.4),
        (Lantern, 0, false, 59.2, 60.6),
        (Lantern, 0, false, 68.2, 63.4),
        (Rock, 1, false, 58.2, 66.6),

        // The mushroom hollow in the west.
        (Mushroom, look(LILAC, LARGE), false, 9.4, 46.4),
        (Mushroom, look(LILAC, MEDIUM), true, 11.9, 47.6),
        (Mushroom, look(CORAL, MEDIUM), false, 7.0, 48.2),
        (Mushroom, look(LILAC, SMALL), false, 10.4, 49.0),
        (Mushroom, look(CORAL, SMALL), true, 8.6, 50.2),
        (Rock, 0, true, 12.2, 44.2),
        (Lantern, 0, false, 16.8, 46.4),
        (Bush, look(LILAC, MEDIUM), false, 12.0, 53.6),
        (CloudTree, look(LILAC, MEDIUM), false, 10.6, 55.8),
        (CloudTree, look(CORAL, SMALL), false, 13.4, 57.0),

        // Willows over the reeds.
        (Willow, 0, false, 17.2, 39.4),
        (Willow, 0, true, 21.6, 46.6),
        (Rock, 1, false, 20.0, 47.0),
        (Lantern, 0, false, 12.2, 34.0),
        (CloudTree, look(MINT, SMALL), false, 25.6, 50.6),
        (Bush, look(MINT, MEDIUM), false, 27.4, 51.4),
        (Rock, 0, false, 24.0, 51.6),
        (CloudTree, look(MINT, LARGE), false, 8.0, 37.0),
        (CloudTree, look(MINT, SMALL), true, 10.6, 38.0),
        (Bush, look(MINT, MEDIUM), false, 7.4, 39.0),

        // Lilac trees and a look at the magic island from the northern shore.
        (CloudTree, look(LILAC, LARGE), false, 12.8, 28.6),
        (CloudTree, look(LILAC, MEDIUM), true, 15.4, 26.8),
        (Bush, look(LILAC, MEDIUM), false, 10.6, 30.4),
        (Bush, look(LILAC, SMALL), false, 14.0, 30.2),
        (Lantern, 3, false, 21.2, 29.0),
        (CloudTree, look(CORAL, MEDIUM), false, 31.6, 23.6),
        (CloudTree, look(APRICOT, SMALL), true, 34.4, 23.2),
        (Bush, look(APRICOT, MEDIUM), false, 28.8, 23.9),
        (Mushroom, look(CORAL, SMALL), false, 36.6, 23.3),
        (Lantern, 0, false, 41.0, 27.0),
        (CloudTree, look(APRICOT, MEDIUM), false, 56.4, 23.8),
        (CloudTree, look(LILAC, SMALL), false, 59.2, 24.2),
        (Bush, look(CORAL, MEDIUM), true, 53.8, 23.8),
        (Bush, look(CORAL, SMALL), false, 54.6, 27.4),
        (Mushroom, look(CORAL, SMALL), true, 44.6, 27.2),
        (Lantern, 1, false, 59.4, 28.6),
        (Cushion, 3, false, 61.4, 29.4),
        (Cushion, 1, false, 63.4, 29.2),
        (Rock, 0, false, 33.6, 27.0),

        // The eastern shore, before the bridge to the third island.
        (CloudTree, look(LILAC, LARGE), true, 74.6, 36.6),
        (CloudTree, look(CORAL, SMALL), false, 72.4, 32.6),
        (Bush, look(LILAC, MEDIUM), true, 75.4, 39.0),
        (Lantern, 0, false, 70.4, 40.6),
        (CloudTree, look(CORAL, MEDIUM), true, 75.2, 54.0),
        (Bush, look(APRICOT, MEDIUM), false, 73.6, 58.0),
        (Mushroom, look(CORAL, MEDIUM), false, 75.6, 50.6),
        (Mushroom, look(CORAL, SMALL), true, 74.9, 51.6),

        // Small islands adrift.
        (Islet, 3, false, 11.0, 7.0),
        (Islet, 2, false, 5.0, -13.0),
        (Islet, 0, false, 82.6, 69.4),
        (Islet, 2, true, 91.0, 92.6),
        (Islet, 1, false, 8.4, 79.0),
        (Islet, 1, true, 153.6, 82.0),
    ]
};
