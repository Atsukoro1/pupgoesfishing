//! A place to be, the lake or an isle: its map, and everything that is worked
//! out once from it, so that a frame only has to look it up.

use crate::art_decor;
use crate::art_props::{self, Sprite};
use crate::art_sleeper;
use crate::art_walls;
use crate::canvas::OPAQUE;
use crate::ground::{self, Ground};
use crate::scene::{Light, MOON};
use crate::theme::OWN;
use pup_shared::map::{Map, Object, Prop, TILE, Tile, hash, noise};
use std::collections::HashMap;

/// Paths are searched on a grid of this many pixels.
pub const GRID: i32 = 8;
const REEDS: usize = 4;

/// Which picture something has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Picture {
    Thing(Prop, u8),
    /// A row in `isle::WALLS`, and where the wall goes on.
    Wall(u8, [bool; 4]),
    Reeds(u8),
    /// Beside a bridge: which one, on its right side, and which piece.
    Rope(u8, bool, u8),
    /// The sleeper while it is scratched.
    Sleeper(art_sleeper::Pose),
}

/// All pictures of things. Each is drawn when it is needed for the first time.
#[derive(Default)]
pub struct Sprites(HashMap<Picture, Sprite>);

impl Sprites {
    pub fn get(&mut self, picture: Picture) -> &Sprite {
        self.0.entry(picture).or_insert_with(|| match picture {
            Picture::Thing(kind, look) => art_props::draw(kind, look as usize),
            Picture::Wall(wall, arms) => art_walls::draw(wall, arms),
            Picture::Reeds(look) => art_props::reeds(look as usize),
            Picture::Rope(bridge, right, piece) => ground::rope(bridge, right, piece).0,
            Picture::Sleeper(pose) => art_sleeper::draw(pose),
        })
    }

    /// The first of these things whose picture is at a point of the world.
    pub fn first_at<'a>(&self, things: &'a [Standing], point: (i32, i32)) -> Option<&'a Standing> {
        things.iter().find(|it| self.covers(it, point))
    }

    /// Whether there is something of a picture at a point of the world. What
    /// was never drawn was never seen.
    fn covers(&self, it: &Standing, (x, y): (i32, i32)) -> bool {
        self.0.get(&it.picture).is_some_and(|s| {
            let foot = if it.flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
            let (col, row) = (x - it.x + foot, y - it.y + s.foot.1);
            s.art.solid(if it.flip { s.art.w - 1 - col } else { col }, row)
        })
    }
}

/// Something that never moves from its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub picture: Picture,
    pub flip: bool,
    pub x: i32,
    pub y: i32,
    /// The `isle::Thing` it is, or 0.
    pub id: u16,
    /// The species it shows, or `isle::NO_FISH`.
    pub fish: u16,
}

impl Standing {
    pub fn of(o: &Object) -> Self {
        let look = o.look as usize % art_props::looks(o.kind);
        Standing { picture: Picture::Thing(o.kind, look as u8), flip: o.flip, x: o.x, y: o.y, id: o.id, fish: o.fish }
    }

    /// The wall on a tile.
    pub fn wall(wall: u8, arms: [bool; 4], (tx, ty): (i32, i32)) -> Self {
        let (x, y) = (tx * TILE + art_walls::FOOT.0, ty * TILE + art_walls::FOOT.1);
        Standing { picture: Picture::Wall(wall, arms), flip: false, x, y, id: 0, fish: pup_shared::isle::NO_FISH }
    }

    pub fn kind(&self) -> Option<Prop> {
        match self.picture {
            Picture::Thing(kind, _) => Some(kind),
            _ => None,
        }
    }

    pub fn look(&self) -> usize {
        match self.picture {
            Picture::Thing(_, look) | Picture::Reeds(look) => look as usize,
            Picture::Wall(wall, _) => wall as usize,
            Picture::Rope(..) => 0,
            Picture::Sleeper(_) => 0,
        }
    }

    /// The tile of a wall.
    pub fn tile(&self) -> (i32, i32) {
        (self.x.div_euclid(TILE), self.y.div_euclid(TILE))
    }

    /// Low seats are drawn before whoever sits on them or walks over them.
    pub fn front(&self) -> i32 {
        match self.kind() {
            Some(Prop::Cushion) => self.y - 14,
            Some(Prop::MoonBench) => self.y - 16,
            _ => self.y,
        }
    }
}

/// Pixels of the world: left, top, right and bottom, the last two not included.
pub type Area = [i32; 4];

pub struct Place {
    pub map: Map,
    /// For every point of the grid whether a pup can stand there, and whether
    /// it can go on to the point below.
    pub ways: Vec<(bool, bool)>,
    pub(crate) ground: Ground,
    /// Whatever stands, from back to front, and what lies flat below it.
    pub(crate) standing: Vec<Standing>,
    pub(crate) flat: Vec<Standing>,
    /// Lilies and ice: which one, and where.
    pub(crate) floating: Vec<(usize, i32, i32)>,
    pub(super) lamps: Vec<Light>,
    /// Where the dark water of the harbour mirrors a light, half how wide.
    pub(super) mirrored: Vec<(i32, i32, i32)>,
    pub(crate) fires: Vec<(i32, i32)>,
    /// Everything that crackles, also fires behind a grate.
    hearths: Vec<(i32, i32)>,
    pub(crate) sleeper: Option<(i32, i32)>,
    /// Where fish jump when it thumps.
    pub waters: Vec<(i32, i32)>,
    /// For every row of the world, where the sky can be seen.
    pub(crate) gaps: Vec<Vec<(i32, i32)>>,
}

impl Place {
    pub fn new(map: Map) -> Self {
        let ground = Ground::paint(&map);
        let mut place = Place {
            ways: ways(&map),
            map,
            ground,
            standing: Vec::new(),
            flat: Vec::new(),
            floating: Vec::new(),
            lamps: Vec::new(),
            mirrored: Vec::new(),
            fires: Vec::new(),
            hearths: Vec::new(),
            sleeper: None,
            waters: Vec::new(),
            gaps: Vec::new(),
        };
        place.furnish();
        place.find_all_gaps();
        place
    }

    /// The inside of a shop. It is painted as a whole, see `scene::room`.
    pub fn inside(map: Map) -> Self {
        Place {
            ways: ways(&map),
            ground: Ground::none(map.w * TILE, map.h * TILE),
            map,
            standing: Vec::new(),
            flat: Vec::new(),
            floating: Vec::new(),
            lamps: Vec::new(),
            mirrored: Vec::new(),
            fires: Vec::new(),
            hearths: Vec::new(),
            sleeper: None,
            waters: Vec::new(),
            gaps: Vec::new(),
        }
    }

    /// Goes on with a map that differs a little. The ground is painted again
    /// around some tiles, and pups may walk differently on some others. Returns
    /// the pixels that were painted.
    pub fn change(&mut self, map: Map, ground: &[(i32, i32)], ways: &[(i32, i32)]) -> Option<Area> {
        self.map = map;
        let painted = (!ground.is_empty()).then(|| self.ground.repaint(&self.map, ground));
        if let Some([_, top, _, bottom]) = painted {
            self.find_gaps(top.max(0), bottom.min(self.ground.h));
        }
        self.furnish();
        self.renew_ways(ways);
        painted
    }

    /// Goes on with a map where all of the ground looks different.
    pub fn repaint(&mut self, map: Map) {
        self.ground = Ground::paint(&map);
        self.map = map;
        self.find_all_gaps();
        self.furnish();
        self.ways = ways(&self.map);
    }

    /// Columns and rows of `ways`.
    pub fn grid(&self) -> (i32, i32) {
        grid(&self.map)
    }

    /// Looks again where pups can walk on these tiles and beside them.
    fn renew_ways(&mut self, tiles: &[(i32, i32)]) {
        const PER_TILE: i32 = TILE / GRID;
        let (gw, gh) = self.grid();
        let mut around: Vec<i32> = Vec::with_capacity(tiles.len() * 36);
        for &(tx, ty) in tiles {
            for gy in (ty - 1) * PER_TILE..(ty + 2) * PER_TILE {
                for gx in (tx - 1) * PER_TILE..(tx + 2) * PER_TILE {
                    if (0..gw).contains(&gx) && (0..gh).contains(&gy) {
                        around.push(gy * gw + gx);
                    }
                }
            }
        }
        around.sort_unstable();
        around.dedup();
        for i in around {
            self.ways[i as usize] = way(&self.map, i);
        }
    }

    /// Collects everything that stands, floats and shines.
    fn furnish(&mut self) {
        let Place { map, ground, standing, flat, floating, lamps, mirrored, fires, hearths, sleeper, waters, .. } = self;
        [&mut *standing, flat].into_iter().for_each(Vec::clear);
        [&mut *fires, hearths].into_iter().for_each(Vec::clear);
        floating.clear();
        lamps.clear();
        mirrored.clear();
        *sleeper = None;
        for o in &map.objects {
            let it = Standing::of(o);
            if o.kind.is_flat() { &mut *flat } else { &mut *standing }.push(it);
            match o.kind {
                Prop::Fire => fires.push((o.x, o.y)),
                Prop::Sleeper => *sleeper = Some((o.x, o.y)),
                _ => {}
            }
            if matches!(o.kind, Prop::Fire | Prop::Fireplace) {
                hearths.push((o.x, o.y));
            }
            if ground.warm[ground.index(o.x, o.y)] == OWN && map.is_lake() {
                // As far below its foot as it is above it. What is in a house is
                // mirrored a little further out, beyond its terrace.
                let spots: &[(i32, i32, i32)] = match (o.kind, o.look) {
                    (Prop::Lantern, _) => &[(0, 32, 4)],
                    (Prop::Rowboat, _) => &[(25, 14, 3)],
                    (Prop::WaterLight, _) => &[(0, 11, 3)],
                    (Prop::Boathouse, _) => &[(-27, 34, 3)],
                    (Prop::Lighthouse, _) => &[(0, 86, 7)],
                    (Prop::Shop, 4) => &[(-53, 70, 4), (-34, 72, 6), (0, 74, 8), (34, 72, 6), (53, 68, 4)],
                    _ => &[],
                };
                mirrored.extend(spots.iter().map(|&(dx, down, half)| (o.x + dx, o.y + down, half)));
            }
            shine(&it, |dx, up, radius, color| {
                let dx = if o.flip { -dx } else { dx };
                lamps.push(Light { x: o.x + dx, y: o.y - up, radius, color });
            });
        }
        for (n, b) in (0..).zip(&map.bridges) {
            for (right, piece) in [false, true].into_iter().flat_map(|r| (0..ground::pieces(b)).map(move |p| (r, p))) {
                let (x, y) = ground::rope(n, right, piece).1;
                standing.push(Standing { picture: Picture::Rope(n, right, piece), flip: false, x, y, id: 0, fish: pup_shared::isle::NO_FISH });
            }
        }
        *waters = sleeper.map_or(Vec::new(), |at| super::sleeper::waters(map, at));
        let lake = map.is_lake();
        for ty in 0..map.h {
            for tx in 0..map.w {
                if let Some(wall) = map.wall(tx, ty) {
                    standing.push(Standing::wall(wall, map.wall_arms(tx, ty), (tx, ty)));
                }
                if !map.tile(tx, ty).is_water() {
                    continue;
                }
                // In the tiles of the island, so that it can be moved.
                let (ox, oy) = if lake { map.realm(tx * TILE, ty * TILE).island().at } else { (0, 0) };
                let (lx, ly) = (tx - ox, ty - oy);
                let r = hash(lx, ly, 93);
                let (x, y) = (tx * TILE, ty * TILE);
                let clear = (-1..=1).all(|d| map.tile(tx, ty + d).is_water())
                    && (-1..=2).all(|d| map.tile(tx + d, ty).is_water());
                let climate = ground.warm[ground.index(x, y)];
                let warm = climate > 128 || climate == OWN;
                let pick = (r / 7) as usize % 4 + if warm { 0 } else { 4 };
                if map.tile(tx, ty) == Tile::Reeds {
                    // Reeds stand together in clumps. Where somebody planted
                    // them there is at least one.
                    let thick = noise(lx, ly, 3, 99);
                    let count = if thick > 0.56 { 2 } else { (thick > 0.4 || !lake) as i32 };
                    for k in 0..count {
                        let jump = hash(lx, ly + k * 100, 94) as i32 & 0xFFFF;
                        standing.push(Standing {
                            picture: Picture::Reeds(((jump / 200) as usize % REEDS) as u8),
                            flip: jump % 2 == 0,
                            x: x + 2 + jump % 12,
                            y: y + 6 + jump / 16 % 10,
                            id: 0,
                            fish: pup_shared::isle::NO_FISH,
                        });
                    }
                    if clear && r % 6 == 0 {
                        floating.push((pick, x, y));
                    }
                } else if clear {
                    // Pads and ice drift together in fields, with open water between.
                    // And none where the harbour lake is wide.
                    let wide = map.riches(x + TILE / 2, y + TILE / 2) > 0;
                    let field = !wide && noise(lx, ly, 7, 98) > if warm { 0.7 } else { 0.62 };
                    let over_moon = lake && (x - MOON.0).pow(2) + (y - MOON.1).pow(2) < (MOON.2 + 14).pow(2);
                    if field && !over_moon && r % if warm { 4 } else { 3 } == 0 {
                        floating.push((pick, x + r as i32 / 32 % 9 - 4, y + r as i32 / 512 % 9 - 4));
                    }
                }
            }
        }
        standing.sort_by_key(|s| (s.front(), s.x));
    }

    fn find_all_gaps(&mut self) {
        self.gaps.resize(self.ground.h as usize, Vec::new());
        self.find_gaps(0, self.ground.h);
    }

    /// Looks for the sky in some rows of the world.
    fn find_gaps(&mut self, top: i32, bottom: i32) {
        for y in top..bottom {
            let row = (y * self.ground.w) as usize..((y + 1) * self.ground.w) as usize;
            let pixels = self.ground.land[row.clone()].iter().zip(&self.ground.depth[row]);
            let found = &mut self.gaps[y as usize];
            found.clear();
            for (x, _) in (0..).zip(pixels).filter(|(_, (land, depth))| **land < OPAQUE && **depth == 0) {
                match found.last_mut() {
                    Some(gap) if gap.1 == x => gap.1 += 1,
                    _ => found.push((x, x + 1)),
                }
            }
        }
    }

    /// How near something that crackles is, from 0.0 to 1.0.
    pub(super) fn near_fire(&self, near: impl Fn(i32, i32, f32) -> f32) -> f32 {
        self.hearths.iter().map(|f| near(f.0, f.1, 230.0)).fold(0.0, f32::max)
    }

    /// Everything there is, from front to back: first what stands, then what
    /// lies.
    pub fn from_the_front(&self) -> impl Iterator<Item = &Standing> {
        self.standing.iter().rev().chain(self.flat.iter().rev())
    }

    /// Everything whose picture is at a point, from front to back.
    pub fn at<'a>(&'a self, sprites: &'a Sprites, point: (i32, i32)) -> impl Iterator<Item = &'a Standing> {
        self.from_the_front().filter(move |s| sprites.covers(s, point))
    }
}

/// Columns and rows of the grid on which paths are searched.
fn grid(map: &Map) -> (i32, i32) {
    (map.w * TILE / GRID, map.h * TILE / GRID)
}

fn ways(map: &Map) -> Vec<(bool, bool)> {
    let (gw, gh) = grid(map);
    (0..gw * gh).map(|i| way(map, i)).collect()
}

/// Whether a pup can stand at a point of the grid, and go on to the one below.
fn way(map: &Map, i: i32) -> (bool, bool) {
    let gw = grid(map).0;
    let (x, y) = (i % gw * GRID + GRID / 2, i / gw * GRID + GRID / 2);
    // Some things are so low that they fit between two points.
    let open = map.walkable(x, y);
    (open, open && [2, 4, 6].iter().all(|d| map.walkable(x, y + d)))
}

/// The light of a lamp or of something that glows by itself: how far to the
/// right and up it is, its radius and its colour.
fn shine(it: &Standing, mut light: impl FnMut(i32, i32, i32, [i32; 3])) {
    let (Some(kind), look) = (it.kind(), it.look()) else { return };
    let (colour, size) = (look / 3, look as i32 % 3);
    match kind {
        Prop::Lantern => light(0, 30, 80, [[256, 170, 84], [256, 146, 150], [84, 186, 270], [160, 130, 280]][look]),
        Prop::Post => light(9, 30, 84, [[256, 170, 84], [84, 186, 270], [256, 196, 110]][look]),
        Prop::Sleeper => {
            light(-3, 14, 56, [256, 176, 84]);
            light(41, 14, 60, [256, 176, 84]);
        }
        Prop::Mushroom => {
            let color = if colour == 2 { [210, 130, 200] } else { [230, 160, 90] };
            light(0, [10, 30, 44][size as usize], [22, 42, 86][size as usize], color);
        }
        Prop::Crystal => light(0, 12 + size * 14, 28 + size * 24, [[60, 140, 200], [130, 96, 210]][colour]),
        Prop::BoneTree => light(0, 34 + size * 24, 30 + size * 20, [50, 110, 140]),
        Prop::Spiral => {
            let color = if colour == 4 { [70, 120, 180] } else { [170, 150, 80] };
            light(2, 40 + size * 20, 30 + size * 12, color);
        }
        Prop::Willow => light(0, 40, 72, [170, 150, 80]),
        Prop::MoonTree => light(0, 74, 150, [230, 196, 250]),
        Prop::MoonBench => light(0, 12, 46, [210, 170, 90]),
        Prop::Door => light(0, 26, 64, [230, 120, 170]),
        Prop::Stairs => light(48, 34, 70, [90, 170, 220]),
        Prop::Skull => light(3, 22, 40, [70, 110, 200]),
        Prop::PaperBoat => light(28, 32, 48, [240, 180, 90]),
        // Its light flickers, see `Scene::light_up`.
        Prop::Fire => {}
        _ => {
            for g in art_decor::lights(kind, look) {
                light(g.at.0, g.at.1, g.radius, g.color);
            }
        }
    }
}
