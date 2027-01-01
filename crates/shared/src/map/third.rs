//! The third island, in the east: the harbour of lanterns, an old little town
//! in the sky where it always feels like early evening. A street of crooked
//! shops and a bell tower stand around an open square. The square ends at a quay
//! of stone beside a wide dark lake, with boats to go out on it, and a walk
//! leads all around it. Nobody on land can cast as far as its heart. In the
//! south the water runs over the edge of the island.
//! What the houses look like is in `art_decor/harbour*.rs` of the client, and
//! the colours of the ground, the light and the air in its `theme.rs`.

use super::land::{Island, Put, Shape, Site, oval, pebble, wobble};
use super::{LARGE, LILAC, MEDIUM, MINT, Prop, SMALL, look};

/// As warm as nature, for the small sounds of the evening. It has a song of its
/// own in `web/quay.js`.
pub const WARMTH: f32 = 1.0;

/// Where buildings stand, each behind a way and with its front towards the
/// viewer. The places are tiles of this island; add `ISLAND.at` for the world.
/// Nothing else stands there and no grass grows there. In front of every one
/// of them three pups have room.
pub const SITES: [Site; 6] = [
    // name, the middle of the foot of its front, width and depth
    Site { name: "tailor", front: (16.8, 14.0), size: (5.6, 4.8) },
    Site { name: "bell tower", front: (25.0, 14.9), size: (3.6, 4.0) },
    Site { name: "toy shop", front: (33.2, 14.1), size: (5.8, 4.8) },
    Site { name: "rod maker", front: (10.4, 20.6), size: (5.0, 4.4) },
    Site { name: "tea house", front: (37.4, 25.9), size: (6.2, 4.6) },
    Site { name: "home and garden", front: (11.1, 30.9), size: (6.0, 4.6) },
];

pub const ISLAND: Island = Island {
    at: (87, 58),
    shape,
    ways: &[
        // From the landing of the magic bridge into the street of shops.
        (&[(11.2, 3.6), (11.5, 7.0), (11.6, 10.6), (13.0, 14.8), (16.8, 15.8), (25.0, 16.4), (33.2, 16.0), (35.4, 17.2), (33.8, 19.6)], 1.1),
        // From the landing of the other bridge, past the rod maker, to the square.
        (&[(2.8, 22.6), (6.0, 23.0), (10.4, 22.4), (14.0, 21.2), (17.4, 19.4), (21.0, 18.4)], 1.05),
        (&[(13.0, 14.8), (16.6, 17.0), (20.6, 18.0)], 0.95),
        // Behind the tea house and all around the lake.
        (&[
            (34.6, 16.8), (38.4, 18.6), (42.2, 21.0), (46.8, 23.8), (51.6, 27.4), (56.0, 32.6),
            (58.3, 39.8), (57.2, 47.2), (52.2, 54.0), (44.4, 58.4), (35.0, 59.9), (26.0, 58.5),
            (18.0, 54.2), (12.9, 47.8), (11.0, 40.6), (10.9, 36.0), (11.1, 32.6), (7.3, 29.9), (6.1, 26.4), (6.7, 23.1),
        ], 0.95),
    ],
    plazas: &[
        (SQUARE.0, SQUARE.1, SQUARE.2), (20.6, 18.4, 3.3), (29.8, 18.2, 3.5), (20.6, 21.0, 1.9), (29.6, 20.9, 2.1),
        (11.2, 4.5, 1.5), (3.6, 22.6, 1.5), (11.1, 32.6, 1.5), (15.9, 15.7, 2.0), (17.8, 15.7, 2.0), (32.2, 15.9, 2.0), (34.2, 15.9, 2.0), (32.4, 20.8, 1.4), (32.4, 18.8, 2.0),
    ],
    glades: &[
        (7.6, 10.0, 4.5), (17.6, 9.8, 3.6), (32.6, 9.8, 3.6), (25.0, 9.4, 3.0), (39.0, 13.4, 4.0), (6.0, 18.4, 3.4),
        (38.6, 20.0, 3.4), (11.7, 28.4, 3.2), (50.0, 22.6, 4.4), (60.6, 34.0, 4.2), (60.0, 48.0, 4.4),
        (50.0, 59.0, 3.6), (33.0, 62.0, 3.6), (13.6, 54.4, 4.2), (6.6, 42.0, 4.0), (14.8, 36.8, 2.6),
    ],
    // African waters along the quay, and the coral reef in the east, where
    // the water leaves.
    homes: &[
        (4, 18, 26), (4, 24, 28), (4, 30, 26), (4, 20, 35), (4, 33, 35), (4, 19, 43), (4, 29, 44),
        (7, 46, 31), (7, 50, 39), (7, 40, 42), (7, 47, 48), (7, 38, 51), (7, 42, 58), (7, 25, 52),
    ],
    places: PLACES,
    grass: Some(8),
    banks: &[
        (&[(3.6, 12.6), (6.4, 13.4), (9.2, 12.4)], 9.0),
        (&[(38.6, 15.0), (41.0, 15.8), (43.2, 15.2)], 8.0),
        (&[(28.4, 61.9), (33.4, 62.5), (38.0, 62.1)], 8.0),
        (&[(60.0, 37.6), (62.0, 38.4), (64.2, 37.8)], 8.0),
    ],
};

/// The open square beside the water: middle and radius.
pub const SQUARE: (f32, f32, f32) = (25.0, 18.4, 4.4);
/// The quay of stone where it ends: first column and row, and how long it is.
/// It is two tiles deep.
pub const QUAY: (i32, i32, i32) = (18, 22, 16);
/// The jetty that leads from there into the water: first column and first row,
/// and how long it is.
pub const JETTY: (i32, i32, i32) = (24, 24, 4);
/// The floor of planks at the western end of the quay where the boathouse
/// stands, and the pier that leads from there along the boats: first column
/// and row, width and length.
pub const BOATYARD: [(i32, i32, i32, i32); 2] = [(14, 24, 7, 3), (17, 27, 2, 6)];
/// Where the boatkeeper stands.
pub const KEEPER: (f32, f32) = (19.3, 25.7);
/// Where the free boats lie, and where a pup stands to get in and out: the
/// middle of the boat and the feet of the pup, in tiles of this island.
pub const MOORINGS: [((f32, f32), (f32, f32)); 4] = [
    ((20.3, 28.0), (18.5, 28.2)),
    ((20.3, 29.5), (18.5, 29.7)),
    ((20.3, 31.0), (18.5, 31.2)),
    ((20.3, 32.5), (18.5, 32.7)),
];
/// The long jetty in the east, for those who stay on land, and its wide end:
/// first column and row, width and length.
pub const LONG_JETTY: [(i32, i32, i32, i32); 2] = [(48, 33, 9, 2), (48, 32, 2, 4)];
/// The terrace of the tea house: first column and row, and width. It is three
/// tiles deep, and boards two tiles wide lead there from the quay.
pub const DECK: (i32, i32, i32) = (32, 26, 9);
/// Where the way crosses the stream: first column and row, and width.
pub const FOOTBRIDGE: (i32, i32, i32) = (40, 58, 5);

/// Whether a tile of the world belongs to the quay, which is laid of stone.
pub fn on_quay(tx: i32, ty: i32) -> bool {
    let (x, y) = (tx - ISLAND.at.0 - QUAY.0, ty - ISLAND.at.1 - QUAY.1);
    (0..QUAY.2).contains(&x) && (0..2).contains(&y)
}

/// The middle of the stream that runs from the lake to the edge.
fn stream(y: f32) -> f32 {
    42.4 + (y - 58.0) * 0.06
}

/// How many tiles inside of the lake a tile lies, without the stream. Less
/// than 0 is land.
fn lake(x: i32, y: i32) -> f32 {
    // Water along the whole quay, a bay for the boats, and the wide water.
    let town = (1.0 - pebble(x, y, (24.8, 27.9), (9.4, 5.1))) / 0.5;
    let bay = (1.0 - oval(x, y, (21.6, 32.5), (5.8, 6.4))) / 0.33;
    let wide = (1.0 - oval(x, y, (35.0, 40.8), (20.5, 16.0))) / 0.115;
    // A cape for the lighthouse.
    let cape = (oval(x, y, (54.6, 47.8), (5.2, 2.5)) - 1.0) / 0.6;
    // The tea house stands on dry land, and only its terrace is over the water.
    let (x1, y1) = (x as f32, y as f32);
    let tea = (33.5 - x1).max(x1 - 40.5).max(y1 - 25.5);
    // And the sands of the quiet beach.
    let sands = (oval(x, y, (23.2, 57.2), (6.6, 3.9)) - 1.0) / 0.5;
    (town.max(bay).max(wide).min(cape).min(sands) - wobble(x, y) * 1.3).min(tea)
}

/// How far inside the heart of the lake a place is, from 0.0 at its edge to
/// 1.0 in its middle, and less than 0.0 outside. In tiles of this island.
pub fn heart(x: f32, y: f32) -> f32 {
    let (dx, dy) = ((x - HEART.0) / 8.2, (y - HEART.1) / 4.2);
    1.0 - dx * dx - dy * dy
}

/// The middle of that, in tiles of this island.
pub const HEART: (f32, f32) = (32.6, 42.1);

/// From the shore to here it is shallow, and the open water begins, in tiles.
const OPEN: f32 = 4.2;

/// A broad shield with a shoulder below the magic bridge and a balcony towards
/// the warm island, and behind it the round land that holds the lake.
fn shape(x: i32, y: i32) -> Shape {
    let rough = wobble(x, y);
    let main = (1.0 - oval(x, y, (23.6, 18.8), (22.2, 16.4)) - rough * 0.26) / 0.11;
    let shoulder = (1.0 - oval(x, y, (12.6, 9.2), (8.6, 7.2)) - rough * 0.26) / 0.22;
    let balcony = (1.0 - oval(x, y, (9.4, 22.6), (9.4, 9.2)) - rough * 0.26) / 0.2;
    let round = (1.0 - oval(x, y, (34.5, 40.3), (31.0, 23.8)) - rough * 0.2) / 0.08;
    // Between the balcony and that there is no bay.
    let flank = (1.0 - oval(x, y, (8.4, 33.0), (7.8, 8.4)) - rough * 0.26) / 0.22;
    let lake = lake(x, y);
    let aside = (x as f32 - stream(y as f32)).abs();
    let runs = |half: f32| if y >= 55 { 1.0 - aside / half } else { -9.0 };
    let quiet_beach = (1.0 - oval(x, y, (24.6, 55.3), (5.6, 2.3))) / 0.35;
    Shape {
        land: main.max(shoulder).max(balcony).max(round).max(flank),
        water: lake.max(runs(1.3) * 1.3),
        // No sand where the tea house stands.
        beach: if (34..41).contains(&x) && y < 26 { -9.0 } else { (lake + 0.9).max(runs(1.9) * 1.6).max(quiet_beach) },
        // The darkest water is the heart's alone.
        deep: ((lake - 2.4) / 2.0).min(0.06 + heart(x as f32 + 0.5, y as f32 + 0.5).max(0.0) * 1.2),
    }
}

/// Where reeds grow in the shallow water: in the west, far from the boats.
pub(super) fn reedy(x: i32, y: i32) -> bool {
    x < 22 && (40..53).contains(&y)
}

/// See `Map::riches`. In tiles of this island.
pub(super) fn riches(x: f32, y: f32) -> u8 {
    match () {
        _ if heart(x, y) > 0.0 => 2,
        _ if lake(x as i32, y as i32) > OPEN => 1,
        _ => 0,
    }
}

/// Whether a tile belongs to the lake and not to the stream that leaves it.
pub(super) fn in_lake(x: i32, y: i32) -> bool {
    lake(x, y) > 0.0
}

/// What stands where. Keep the square, the ways, the fronts of the shops and
/// both landings free.
#[rustfmt::skip]
const PLACES: &[Put] = {
    use Prop::*;
    &[
        (Shop, 0, false, 16.8, 14.0),
        (BellTower, 0, false, 25.0, 14.9),
        (Shop, 2, false, 33.2, 14.1),
        (Shop, 1, false, 10.4, 20.6),
        (Shop, 4, false, 37.4, 25.9),
        (Shop, 3, false, 11.1, 30.9),
        // From the roof of the tailor to the tower, and on to the toy shop.
        (LanternLine, 0, false, 20.9, 15.0),
        (LanternLine, 1, false, 29.1, 15.0),

        // Lights along the ways and on the quay.
        (Lantern, 0, false, 15.3, 18.9),
        (Lantern, 0, false, 37.3, 17.2),
        (Lantern, 0, false, 21.6, 22.9),
        (Lantern, 0, false, 31.0, 22.9),
        (Lantern, 0, false, 4.5, 25.0),
        (Lantern, 0, false, 8.7, 37.4),
        (Lantern, 0, false, 11.0, 49.6),
        (Lantern, 0, false, 31.0, 61.4),
        (Lantern, 0, false, 46.8, 59.9),
        (Lantern, 0, false, 60.3, 42.4),
        (Lantern, 0, false, 54.4, 28.0),

        // What a harbour needs: the house of the boats with its keeper.
        (Boathouse, 0, false, 16.3, 25.6),
        (Boatkeeper, 0, false, KEEPER.0, KEEPER.1),
        (Crate, 0, false, 23.1, 22.9),

        // Lanterns float around the heart of the lake.
        (WaterLight, 0, false, 23.4, 44.2),
        (WaterLight, 1, false, 24.9, 38.9),
        (WaterLight, 0, false, 31.6, 36.9),
        (WaterLight, 2, false, 38.6, 37.8),
        (WaterLight, 0, false, 42.0, 42.9),
        (WaterLight, 1, false, 37.0, 47.0),
        (WaterLight, 2, false, 29.0, 47.4),

        // In front of the shop for home and garden.
        (Pot, 1, false, 15.0, 30.7),
        (Pot, 3, false, 13.9, 31.4),
        (Lamp, 0, false, 15.0, 33.3),
        // Two places for tea beside the water.
        (TeaTable, 0, false, 35.4, 28.1),
        (Cushion, 3, false, 33.9, 28.2),
        (Cushion, 2, false, 36.9, 28.2),
        (Cushion, 0, false, 39.4, 28.3),

        // The end of the long jetty, and the light on the cape.
        (Lantern, 0, false, 48.4, 32.5),
        (Cushion, 1, false, 48.9, 33.7),
        (Cushion, 3, false, 48.9, 35.3),
        (Lighthouse, 0, false, 52.6, 48.2),

        // The quiet beach.
        (MoonBench, 0, false, 23.0, 55.7),
        (Lantern, 0, false, 27.0, 56.0),

        // Trees behind the street and at the edges.
        (CloudTree, look(MINT, LARGE), false, 7.0, 10.4),
        (CloudTree, look(MINT, SMALL), true, 4.6, 12.0),
        (Bush, look(MINT, MEDIUM), false, 8.8, 12.0),
        (CloudTree, look(MINT, MEDIUM), false, 21.2, 10.4),
        (CloudTree, look(LILAC, MEDIUM), true, 28.7, 10.5),
        (CloudTree, look(MINT, LARGE), true, 39.8, 14.0),
        (Bush, look(LILAC, MEDIUM), true, 37.6, 14.9),
        (Bush, look(MINT, MEDIUM), false, 3.0, 19.8),

        // The willows in the west, over the reeds.
        (Willow, 0, false, 14.2, 39.6),
        (Willow, 0, true, 15.6, 49.6),
        (Bush, look(MINT, SMALL), false, 13.6, 42.4),
        (CloudTree, look(MINT, LARGE), false, 6.6, 42.6),
        (CloudTree, look(MINT, SMALL), true, 8.4, 44.4),
        (Bush, look(LILAC, MEDIUM), false, 7.6, 46.8),
        (CloudTree, look(LILAC, LARGE), false, 13.2, 56.0),
        (Bush, look(LILAC, SMALL), true, 15.6, 57.2),

        // The far shore: open meadows, and a few trees on the hills.
        (Bush, look(MINT, MEDIUM), true, 37.2, 61.9),
        (Mushroom, look(LILAC, SMALL), false, 35.6, 62.4),
        (CloudTree, look(MINT, MEDIUM), false, 51.6, 60.0),
        (Bush, look(MINT, SMALL), false, 53.6, 59.4),
        (CloudTree, look(LILAC, MEDIUM), true, 61.0, 50.4),
        (Bush, look(LILAC, MEDIUM), false, 59.2, 52.0),
        (CloudTree, look(MINT, LARGE), false, 61.8, 34.8),
        (CloudTree, look(MINT, SMALL), true, 63.4, 36.4),
        (CloudTree, look(LILAC, LARGE), true, 50.4, 22.4),
        (CloudTree, look(MINT, SMALL), false, 53.2, 23.8),
        (Bush, look(LILAC, MEDIUM), false, 47.6, 21.6),
        (Rock, 1, false, 45.0, 26.2),
    ]
};
