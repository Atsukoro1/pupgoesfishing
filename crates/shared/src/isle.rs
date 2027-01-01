//! The islands that pups build themselves. Every pup has one, adrift in the
//! same sky as the lake, and invites others to it.
//!
//! An isle has the coordinates of a map of the usual size (`W` x `H` tiles) and
//! lies in its middle. It only changes through `apply`, in the same order on
//! the server and in every browser, so all of them always hold the same isle.

use crate::map::{CORAL, LARGE, LILAC, MEDIUM, MINT, Prop, SMALL, TILE, Tile, hash, noise};

/// Things for the isle are owned like clothes, in a slot of their own after
/// the toys, by their row in `ITEMS`.
pub const ISLE_SLOT: u8 = 6;
/// Larger isles, by their row in `LEVELS`.
pub const LAND_SLOT: u8 = 7;

pub const MAX_THINGS: usize = 400;
/// The most tiles in one `Edit`, so that it fits into one message.
pub const MAX_TILES: usize = 300;
/// So many things can be put down, changed or taken away with one edit.
pub const MAX_MANY: usize = 75;
pub const MAX_TITLE_CHARS: usize = 24;
/// A thing that shows no fish.
pub const NO_FISH: u16 = u16::MAX;
/// No wall on this tile.
pub const NO_WALL: u8 = u8::MAX;

pub struct Level {
    pub name: &'static str,
    pub price: u32,
    /// Width and height in tiles.
    pub size: (i32, i32),
}

pub static LEVELS: [Level; 3] = [
    Level { name: "Islet", price: 0, size: (24, 18) },
    Level { name: "Isle", price: 1500, size: (34, 26) },
    Level { name: "Great isle", price: 6000, size: (48, 36) },
];

/// What the ground looks like, from the golden side of the lake to the blue
/// one, and how warm it is there. The music follows it too.
pub static CLIMATES: [(&str, f32); 3] = [("Golden", 1.0), ("Lilac", 0.5), ("Frosty", 0.0)];

// --- walls ---------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Style {
    Fence,
    Rope,
    Hedge,
    Stone,
    Timber,
    Plaster,
    Crystal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Solid,
    Window,
    /// Pups walk through it.
    Gate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Wall {
    pub style: Style,
    pub part: Part,
}

const fn w(style: Style, part: Part) -> Wall {
    Wall { style, part }
}

/// Walls are stored by their row here. Only ever add to the end.
pub static WALLS: [Wall; 17] = [
    w(Style::Fence, Part::Solid),
    w(Style::Fence, Part::Gate),
    w(Style::Rope, Part::Solid),
    w(Style::Rope, Part::Gate),
    w(Style::Hedge, Part::Solid),
    w(Style::Hedge, Part::Gate),
    w(Style::Stone, Part::Solid),
    w(Style::Stone, Part::Gate),
    w(Style::Timber, Part::Solid),
    w(Style::Timber, Part::Window),
    w(Style::Timber, Part::Gate),
    w(Style::Plaster, Part::Solid),
    w(Style::Plaster, Part::Window),
    w(Style::Plaster, Part::Gate),
    w(Style::Crystal, Part::Solid),
    w(Style::Crystal, Part::Window),
    w(Style::Crystal, Part::Gate),
];

// --- the catalogue ---------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Make {
    /// Paints the ground. Looks are colours: the code of the tile is this one
    /// plus the look.
    Ground(Tile),
    /// The first row in `WALLS`; looks are the rows after it.
    Wall(u8),
    Thing(Prop),
}

pub static GROUPS: [&str; 7] = ["Ground", "Walls", "Plants", "Lights", "Home", "Garden", "Wonders"];

pub struct Item {
    pub name: &'static str,
    /// Paid once; then it can be used as often as there is room.
    pub price: u32,
    /// A row in `GROUPS`.
    pub group: u8,
    pub make: Make,
    pub looks: u8,
}

const fn g(name: &'static str, price: u32, tile: Tile, looks: u8) -> Item {
    Item { name, price, group: 0, make: Make::Ground(tile), looks }
}
const fn wall(name: &'static str, price: u32, first: u8, looks: u8) -> Item {
    Item { name, price, group: 1, make: Make::Wall(first), looks }
}
const fn t(name: &'static str, price: u32, group: u8, kind: Prop, looks: u8) -> Item {
    Item { name, price, group, make: Make::Thing(kind), looks }
}

/// Everything to build with. Rows are saved, so only ever add to the end.
pub static ITEMS: &[Item] = &[
    g("Open sky", 0, Tile::Void, 1),
    g("Moss", 0, Tile::Moss, 1),
    g("Meadow", 0, Tile::Bloom, 1),
    g("Sand", 0, Tile::Sand, 1),
    g("Stone path", 0, Tile::Path, 1),
    g("Shallow water", 0, Tile::Shallow, 1),
    g("Reeds", 40, Tile::Reeds, 1),
    g("Deep water", 60, Tile::Deep, 1),
    g("Dock", 60, Tile::Dock, 1),
    g("Garden soil", 60, Tile::Soil, 1),
    g("Stone slabs", 120, Tile::Slabs, 1),
    g("Snow", 150, Tile::Snow, 1),
    g("Floor boards", 150, Tile::Boards(0), 4),
    g("Kitchen tiles", 200, Tile::Checks(0), 4),
    g("Carpet", 250, Tile::Carpet(0), 4),
    wall("Picket fence", 0, 0, 2),
    wall("Rope and posts", 80, 2, 2),
    wall("Hedge", 150, 4, 2),
    wall("Stone wall", 220, 6, 2),
    wall("Timber wall", 300, 8, 3),
    wall("Plaster wall", 450, 11, 3),
    wall("Crystal wall", 900, 14, 3),
    t("Tuft", 0, 2, Prop::Tuft, 8),
    t("Bush", 0, 2, Prop::Bush, 15),
    t("Cloud tree", 0, 2, Prop::CloudTree, 12),
    t("Rock", 0, 2, Prop::Rock, 4),
    t("Mushroom", 60, 2, Prop::Mushroom, 9),
    t("Fern", 90, 2, Prop::Spiral, 15),
    t("Bare tree", 90, 2, Prop::BoneTree, 3),
    t("Willow", 200, 2, Prop::Willow, 1),
    t("Flower bed", 50, 2, Prop::FlowerBed, 6),
    t("Flower pot", 40, 2, Prop::Pot, 6),
    t("Pumpkin", 60, 2, Prop::Pumpkin, 3),
    t("Jelly lantern", 0, 3, Prop::Lantern, 4),
    t("Candles", 60, 3, Prop::Candles, 3),
    t("Standing lamp", 120, 3, Prop::Lamp, 4),
    t("String of lights", 180, 3, Prop::Garland, 3),
    t("Campfire", 200, 3, Prop::Fire, 1),
    t("Fireplace", 400, 3, Prop::Fireplace, 2),
    t("Cushion", 0, 4, Prop::Cushion, 4),
    t("Stool", 40, 4, Prop::Stool, 4),
    t("Table", 80, 4, Prop::Table, 3),
    t("Rug", 100, 4, Prop::Rug, 6),
    t("Armchair", 160, 4, Prop::Armchair, 4),
    t("Bed", 220, 4, Prop::Bed, 4),
    t("Bookshelf", 180, 4, Prop::Shelf, 2),
    t("Stove", 260, 4, Prop::Stove, 2),
    t("Bathtub", 320, 4, Prop::Bath, 2),
    t("Grandfather clock", 350, 4, Prop::Clock, 2),
    t("Piano", 700, 4, Prop::Piano, 2),
    t("Fish tank", 500, 4, Prop::Tank, 3),
    t("Fish on a board", 150, 4, Prop::Trophy, 2),
    t("Signpost", 30, 5, Prop::Sign, 1),
    t("Letterbox", 50, 5, Prop::Letterbox, 3),
    t("Crate", 40, 5, Prop::Crate, 2),
    t("Barrel", 40, 5, Prop::Barrel, 2),
    t("Bird house", 80, 5, Prop::BirdHouse, 3),
    t("Pinwheel", 60, 5, Prop::Pinwheel, 4),
    t("Deck chair", 90, 5, Prop::DeckChair, 4),
    t("Parasol", 120, 5, Prop::Parasol, 4),
    t("Swing", 200, 5, Prop::Swing, 2),
    t("Hammock", 220, 5, Prop::Hammock, 3),
    t("Flower arch", 240, 5, Prop::Arch, 4),
    t("Tent", 280, 5, Prop::Tent, 4),
    t("Well", 300, 5, Prop::Well, 1),
    t("Market stall", 380, 5, Prop::Stall, 4),
    t("Fountain", 600, 5, Prop::Fountain, 2),
    t("Little house", 1200, 5, Prop::Hut, 4),
    t("Snow pup", 80, 6, Prop::SnowPup, 2),
    t("Pup statue", 300, 6, Prop::Statue, 3),
    t("Telescope", 350, 6, Prop::Telescope, 1),
    t("Crystal", 200, 6, Prop::Crystal, 6),
    t("Giant rib", 250, 6, Prop::Rib, 4),
    t("Giant skull", 800, 6, Prop::Skull, 1),
    t("Watcher", 500, 6, Prop::Watcher, 4),
    t("Moon bench", 600, 6, Prop::MoonBench, 1),
    t("Stairs to nowhere", 900, 6, Prop::Stairs, 1),
    t("Moon tree", 3000, 6, Prop::MoonTree, 1),
];

/// The row of the item that a tile or a wall belongs to.
pub fn row_of_ground(tile: Tile) -> Option<u8> {
    let code = tile.code();
    ITEMS.iter().position(|i| matches!(i.make, Make::Ground(first) if (first.code()..first.code() + i.looks).contains(&code))).map(|n| n as u8)
}

pub fn row_of_wall(wall: u8) -> Option<u8> {
    ITEMS.iter().position(|i| matches!(i.make, Make::Wall(first) if (first..first + i.looks).contains(&wall))).map(|n| n as u8)
}

/// Whether a kind of thing shows a fish from the book of whoever put it there.
pub fn shows_fish(kind: Prop) -> bool {
    matches!(kind, Prop::Tank | Prop::Trophy)
}

// --- the isle --------------------------------------------------------------------

/// Something that stands on the isle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thing {
    /// Never 0, and never used for two things at once.
    pub id: u16,
    /// Its row in `ITEMS`.
    pub item: u8,
    pub look: u8,
    pub flip: bool,
    /// The bottom centre in world pixels.
    pub x: u16,
    pub y: u16,
    /// The species shown in a tank or on a board, or `NO_FISH`.
    pub fish: u16,
}

impl Thing {
    pub fn kind(&self) -> Option<Prop> {
        match ITEMS.get(self.item as usize)?.make {
            Make::Thing(kind) => Some(kind),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Column, row and `Tile::code` of tiles.
    Ground(Vec<(u8, u8, u8)>),
    /// Column, row and row in `WALLS`, or `NO_WALL`.
    Walls(Vec<(u8, u8, u8)>),
    /// Something new. An id of 0, or one that is taken, is replaced.
    Put(Thing),
    /// The thing with this id is moved, turned round or looks different.
    Change(Thing),
    Take(u16),
    /// The door to the lake, where everybody arrives.
    Door(u16, u16),
    Climate(u8),
    /// More land. Only the server says this, after it was paid for.
    Grow(u8),
    /// Up to `MAX_MANY` things at once: only `Put`, `Change` and `Take`. What
    /// cannot be done is left out.
    Many(Vec<Edit>),
}

/// What the one who builds may use.
pub struct Rules<'a> {
    /// Whether the isle's owner has bought a row of `ITEMS`.
    pub owns: &'a dyn Fn(u8) -> bool,
    /// Whether the builder has caught a species.
    pub caught: &'a dyn Fn(u16) -> bool,
}

/// Why something cannot be built, for the player to read.
pub type No = &'static str;

const OUTSIDE: No = "That is outside your isle.";
const UNKNOWN: No = "That cannot be built.";
const UNPAID: No = "That has to be bought first.";

/// Carries out all that is in `Edit::Many`, and reports what was done.
pub fn each_of(edits: &[Edit], mut apply: impl FnMut(&Edit) -> Result<Edit, No>) -> Result<Edit, No> {
    let single = |e: &Edit| matches!(e, Edit::Put(_) | Edit::Change(_) | Edit::Take(_));
    if edits.len() > MAX_MANY || !edits.iter().all(single) {
        return Err(UNKNOWN);
    }
    let (mut done, mut why) = (Vec::new(), None);
    for edit in edits {
        match apply(edit) {
            Ok(edit) => done.push(edit),
            Err(no) => why = why.or(Some(no)),
        }
    }
    if done.is_empty() { Err(why.unwrap_or(UNKNOWN)) } else { Ok(Edit::Many(done)) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Isle {
    /// A row in `LEVELS`.
    pub level: u8,
    /// A row in `CLIMATES`.
    pub climate: u8,
    pub door: (u16, u16),
    /// `Tile`s of the whole largest area, row by row.
    ground: Vec<Tile>,
    /// Rows in `WALLS` or `NO_WALL`.
    walls: Vec<u8>,
    pub things: Vec<Thing>,
    next: u16,
}

/// The map that isles were made for, in tiles. What is saved counts from its
/// corner, so it stays as it is even though the lake needs a larger one.
pub const W: i32 = 96;
pub const H: i32 = 72;

/// The largest area. Isles are stored with this size from the beginning.
pub const AREA: (i32, i32) = (48, 36);
/// Its first column and row on the map.
pub const CORNER: (i32, i32) = ((W - AREA.0) / 2, (H - AREA.1) / 2);
const FORMAT: u8 = 1;

fn index(tx: i32, ty: i32) -> Option<usize> {
    let (x, y) = (tx - CORNER.0, ty - CORNER.1);
    ((0..AREA.0).contains(&x) && (0..AREA.1).contains(&y)).then(|| (y * AREA.0 + x) as usize)
}

impl Isle {
    /// A small green place to begin with: some trees, a pond, and a path from
    /// the door to the water. No two are the same.
    pub fn new(seed: u32) -> Self {
        let tiles = (AREA.0 * AREA.1) as usize;
        let mut isle = Isle {
            level: 0,
            climate: 0,
            door: ((W / 2 * TILE) as u16, ((H / 2 - 5) * TILE) as u16),
            ground: vec![Tile::Void; tiles],
            walls: vec![NO_WALL; tiles],
            things: Vec::new(),
            next: 1,
        };
        let (mx, my) = ((W / 2) as f32, (H / 2) as f32);
        // The pond lies on the left or on the right.
        let side = if hash(seed as i32, 1, 71) & 1 == 0 { 1.0 } else { -1.0 };
        for ty in 0..H {
            for tx in 0..W {
                let Some(i) = index(tx, ty).filter(|_| isle.inside(tx, ty)) else { continue };
                let (x, y) = (tx as f32 + 0.5, ty as f32 + 0.5);
                let wobble = noise(tx, ty, 5, seed) - 0.5;
                let round = |cx: f32, cy: f32, rx: f32, ry: f32| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2);
                let rim = round(mx, my, 11.6, 8.4) + wobble * 0.36;
                let pond = round(mx + side * 4.6, my + 2.6, 4.4, 3.2) + wobble * 0.3;
                isle.ground[i] = if rim > 1.0 {
                    Tile::Void
                } else if pond < 0.4 {
                    Tile::Deep
                } else if pond < 1.0 {
                    Tile::Shallow
                } else if pond < 1.5 {
                    Tile::Sand
                } else if noise(tx, ty, 6, seed ^ 9) > 0.56 {
                    Tile::Bloom
                } else {
                    Tile::Moss
                };
            }
        }
        for ty in H / 2 - 5..H / 2 + 1 {
            for tx in W / 2 - 1..=W / 2 {
                if let Some(i) = index(tx, ty).filter(|&i| !isle.ground[i].is_water()) {
                    isle.ground[i] = Tile::Path;
                }
            }
        }
        let look = |colour: u8, size: u8| colour * 3 + size;
        // Where things stand: tiles from the middle, away from the pond.
        let first: [(Prop, u8, f32, f32); 11] = [
            (Prop::CloudTree, look(CORAL, LARGE), -7.4, -2.6),
            (Prop::CloudTree, look(CORAL, SMALL), -5.2, -3.4),
            (Prop::CloudTree, look(LILAC, MEDIUM), 6.6, -3.0),
            (Prop::Bush, look(CORAL, MEDIUM), -8.6, -0.8),
            (Prop::Bush, look(MINT, SMALL), 8.2, -1.8),
            (Prop::Lantern, 0, -2.2, -3.6),
            (Prop::Lantern, 0, 2.2, -3.6),
            (Prop::Cushion, 1, -3.4, 2.4),
            (Prop::Cushion, 3, -5.2, 2.8),
            (Prop::Rock, 0, -7.2, 3.2),
            (Prop::Tuft, 1, -1.8, 4.4),
        ];
        for (kind, look, dx, dy) in first {
            let Some(item) = ITEMS.iter().position(|i| i.make == Make::Thing(kind)) else { continue };
            let (x, y) = ((mx + dx * side) * TILE as f32, (my + dy) * TILE as f32);
            if matches!(isle.tile(x as i32 / TILE, y as i32 / TILE), Tile::Moss | Tile::Bloom | Tile::Path | Tile::Sand) {
                let id = isle.next;
                isle.next += 1;
                isle.things.push(Thing { id, item: item as u8, look, flip: side < 0.0, x: x as u16, y: y as u16, fish: NO_FISH });
            }
        }
        isle
    }

    /// First column and row on the map, and the size, all in tiles.
    pub fn area(&self) -> (i32, i32, i32, i32) {
        let (w, h) = LEVELS[(self.level as usize).min(LEVELS.len() - 1)].size;
        ((W - w) / 2, (H - h) / 2, w, h)
    }

    /// Whether a tile of the map belongs to the land that may be built on.
    pub fn inside(&self, tx: i32, ty: i32) -> bool {
        let (x, y, w, h) = self.area();
        (x..x + w).contains(&tx) && (y..y + h).contains(&ty)
    }

    pub fn tile(&self, tx: i32, ty: i32) -> Tile {
        index(tx, ty).map_or(Tile::Void, |i| self.ground[i])
    }

    pub fn wall(&self, tx: i32, ty: i32) -> Option<u8> {
        index(tx, ty).map(|i| self.walls[i]).filter(|w| *w != NO_WALL)
    }

    pub fn thing(&self, id: u16) -> Option<&Thing> {
        self.things.iter().find(|t| t.id == id)
    }

    /// Where pups arrive: in front of the door.
    pub fn spawn(&self) -> (i32, i32) {
        (self.door.0 as i32, self.door.1 as i32 + 12)
    }

    /// The door and the ground before it have to stay as they are.
    fn is_doorstep(&self, tx: i32, ty: i32) -> bool {
        let at = |x: i32, y: i32| (x.div_euclid(TILE), y.div_euclid(TILE));
        let (x, y) = (self.door.0 as i32, self.door.1 as i32);
        let ((left, top), (right, bottom)) = (at(x - 16, y - 8), at(x + 16, y + 18));
        (left..=right).contains(&tx) && (top..=bottom).contains(&ty)
    }

    fn check(&self, thing: &Thing, rules: &Rules) -> Result<(), No> {
        let item = ITEMS.get(thing.item as usize).ok_or(UNKNOWN)?;
        let Make::Thing(kind) = item.make else { return Err(UNKNOWN) };
        if thing.look >= item.looks {
            return Err(UNKNOWN);
        }
        if item.price > 0 && !(rules.owns)(thing.item) {
            return Err(UNPAID);
        }
        if thing.fish != NO_FISH && !(shows_fish(kind) && (rules.caught)(thing.fish)) {
            return Err("Catch that fish first.");
        }
        let (x, y) = (thing.x as i32, thing.y as i32);
        let (tx, ty) = (x / TILE, (y - 1).max(0) / TILE);
        if !self.inside(tx, ty) {
            return Err(OUTSIDE);
        }
        if self.tile(tx, ty) == Tile::Void {
            return Err("There is only sky there.");
        }
        let (dx, dy) = (self.door.0 as i32 - x, self.door.1 as i32 - y);
        let (half, high) = kind.solid(thing.look).unwrap_or((-99, 0));
        if dx.abs() < half + 16 && (-8..high + 16).contains(&-dy) {
            return Err("The door needs some room.");
        }
        Ok(())
    }

    /// Changes the isle, and returns what was really done: tiles that cannot
    /// change are left out, and new things have their id.
    pub fn apply(&mut self, edit: &Edit, rules: &Rules) -> Result<Edit, No> {
        match edit {
            Edit::Ground(tiles) => self.lay(tiles, rules),
            Edit::Walls(tiles) => self.wall_up(tiles, rules),
            Edit::Put(thing) => {
                self.check(thing, rules)?;
                if self.things.len() >= MAX_THINGS {
                    return Err("Your isle is full. Take something away first.");
                }
                let mut thing = *thing;
                if thing.id == 0 || self.thing(thing.id).is_some() {
                    thing.id = self.fresh_id();
                }
                self.next = self.next.max(thing.id.wrapping_add(1)).max(1);
                self.things.push(thing);
                Ok(Edit::Put(thing))
            }
            Edit::Change(thing) => {
                self.check(thing, rules)?;
                let old = self.things.iter_mut().find(|t| t.id == thing.id).ok_or("That is gone already.")?;
                *old = *thing;
                Ok(edit.clone())
            }
            Edit::Take(id) => {
                let n = self.things.iter().position(|t| t.id == *id).ok_or("That is gone already.")?;
                self.things.remove(n);
                Ok(edit.clone())
            }
            Edit::Door(x, y) => {
                let old = std::mem::replace(&mut self.door, (*x, *y));
                let (x, y) = (*x as i32, *y as i32);
                let room = (0..W * H).map(|i| (i % W, i / W)).filter(|t| self.is_doorstep(t.0, t.1)).all(|(tx, ty)| {
                    let tile = self.tile(tx, ty);
                    self.inside(tx, ty) && tile != Tile::Void && !tile.is_water() && self.wall(tx, ty).is_none()
                });
                let clear = self.things.iter().all(|t| {
                    let (half, high) = t.kind().and_then(|k| k.solid(t.look)).unwrap_or((-99, 0));
                    (x - t.x as i32).abs() >= half + 16 || !(-8..high + 16).contains(&(t.y as i32 - y))
                });
                // Far off the map there are no tiles that could be wrong.
                if !self.inside(x / TILE, y / TILE) || !room || !clear {
                    self.door = old;
                    return Err("The door needs dry land and some room around it.");
                }
                Ok(edit.clone())
            }
            Edit::Climate(n) if (*n as usize) < CLIMATES.len() => {
                self.climate = *n;
                Ok(edit.clone())
            }
            Edit::Many(edits) => each_of(edits, |edit| self.apply(edit, rules)),
            Edit::Climate(_) | Edit::Grow(_) => Err(UNKNOWN),
        }
    }

    /// What `apply` reported is done to another copy of the same isle.
    pub fn follow(&mut self, done: &Edit) {
        if let Edit::Grow(level) = done {
            self.level = (*level).min(LEVELS.len() as u8 - 1);
            return;
        }
        let _ = self.apply(done, &Rules { owns: &|_| true, caught: &|_| true });
    }

    fn fresh_id(&self) -> u16 {
        // After very many changes the numbers begin anew.
        (self.next.max(1)..u16::MAX).chain(1..self.next.max(1)).find(|id| self.thing(*id).is_none()).unwrap_or(1)
    }

    fn lay(&mut self, tiles: &[(u8, u8, u8)], rules: &Rules) -> Result<Edit, No> {
        // All of it is checked first: what is refused must not change anything.
        let may_lay = |&(x, y, code): &(u8, u8, u8)| {
            let tile = Tile::from_code(code).ok_or(UNKNOWN)?;
            let row = row_of_ground(tile).ok_or(UNKNOWN)?;
            let paid = ITEMS[row as usize].price == 0 || (rules.owns)(row);
            if paid { Ok((x, y, tile)) } else { Err(UNPAID) }
        };
        let tiles = tiles.iter().take(MAX_TILES).map(may_lay).collect::<Result<Vec<_>, No>>()?;
        let mut done = Vec::new();
        let mut why = OUTSIDE;
        for (x, y, tile) in tiles {
            let (tx, ty) = (x as i32, y as i32);
            let Some(i) = index(tx, ty).filter(|_| self.inside(tx, ty)) else { continue };
            let dry = tile != Tile::Void && !tile.is_water();
            if !dry && self.is_doorstep(tx, ty) {
                why = "The door needs solid ground.";
                continue;
            }
            let held = |t: &Thing| t.x as i32 / TILE == tx && (t.y as i32 - 1).max(0) / TILE == ty;
            if tile == Tile::Void && (self.walls[i] != NO_WALL || self.things.iter().any(held)) {
                why = "Something still stands there.";
                continue;
            }
            if self.ground[i] == tile {
                why = "";
                continue;
            }
            self.ground[i] = tile;
            done.push((x, y, tile.code()));
        }
        if done.is_empty() { Err(why) } else { Ok(Edit::Ground(done)) }
    }

    fn wall_up(&mut self, tiles: &[(u8, u8, u8)], rules: &Rules) -> Result<Edit, No> {
        let tiles = &tiles[..tiles.len().min(MAX_TILES)];
        // All of it is checked first: what is refused must not change anything.
        for &(_, _, wall) in tiles.iter().filter(|t| t.2 != NO_WALL) {
            let row = row_of_wall(wall).ok_or(UNKNOWN)?;
            if ITEMS[row as usize].price > 0 && !(rules.owns)(row) {
                return Err(UNPAID);
            }
        }
        let mut done = Vec::new();
        let mut why = OUTSIDE;
        for &(x, y, wall) in tiles {
            let (tx, ty) = (x as i32, y as i32);
            let Some(i) = index(tx, ty).filter(|_| self.inside(tx, ty)) else { continue };
            if wall != NO_WALL && self.is_doorstep(tx, ty) {
                why = "The door needs some room.";
                continue;
            }
            if wall != NO_WALL && self.ground[i] == Tile::Void {
                why = "There is only sky there.";
                continue;
            }
            if self.walls[i] == wall {
                why = "";
                continue;
            }
            self.walls[i] = wall;
            done.push((x, y, wall));
        }
        if done.is_empty() { Err(why) } else { Ok(Edit::Walls(done)) }
    }

    /// What has to be done to take back an edit that `apply` reported. Ask
    /// before the edit is made.
    pub fn undo_of(&self, done: &Edit) -> Option<Edit> {
        let before = |tiles: &[(u8, u8, u8)], old: &dyn Fn(usize) -> u8| {
            tiles.iter().filter_map(|&(x, y, _)| Some((x, y, old(index(x as i32, y as i32)?)))).collect()
        };
        Some(match done {
            Edit::Ground(tiles) => Edit::Ground(before(tiles, &|i| self.ground[i].code())),
            Edit::Walls(tiles) => Edit::Walls(before(tiles, &|i| self.walls[i])),
            Edit::Put(thing) => Edit::Take(thing.id),
            Edit::Change(thing) => Edit::Change(*self.thing(thing.id)?),
            Edit::Take(id) => Edit::Put(*self.thing(*id)?),
            Edit::Door(..) => Edit::Door(self.door.0, self.door.1),
            Edit::Climate(_) => Edit::Climate(self.climate),
            Edit::Many(edits) => {
                // Each one is taken back from the isle that it was done to.
                let mut isle = self.clone();
                let mut back = Vec::with_capacity(edits.len());
                for edit in edits {
                    back.push(isle.undo_of(edit)?);
                    isle.follow(edit);
                }
                back.reverse();
                Edit::Many(back)
            }
            Edit::Grow(_) => return None,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = vec![FORMAT, self.level, self.climate];
        for n in [self.door.0, self.door.1, self.next, self.things.len() as u16] {
            out.extend(n.to_le_bytes());
        }
        out.extend(self.ground.iter().map(|t| t.code()));
        out.extend(&self.walls);
        self.things.iter().for_each(|t| t.write(&mut out));
        out
    }

    /// `None` if this is no isle. Everything in it is checked, because it
    /// comes from a file or from the network.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let tiles = (AREA.0 * AREA.1) as usize;
        let (head, rest) = bytes.split_first_chunk::<11>()?;
        let word = |n: usize| u16::from_le_bytes([head[n], head[n + 1]]);
        let (ground, rest) = rest.split_at_checked(tiles)?;
        let (walls, rest) = rest.split_at_checked(tiles)?;
        let count = word(9) as usize;
        let right = head[0] == FORMAT
            && (head[1] as usize) < LEVELS.len()
            && (head[2] as usize) < CLIMATES.len()
            && count <= MAX_THINGS
            && rest.len() == count * Thing::BYTES
            && walls.iter().all(|w| *w == NO_WALL || (*w as usize) < WALLS.len());
        if !right {
            return None;
        }
        let things: Vec<Thing> = rest.chunks_exact(Thing::BYTES).map(Thing::read).collect::<Option<_>>()?;
        Some(Isle {
            level: head[1],
            climate: head[2],
            door: (word(3), word(5)),
            ground: ground.iter().map(|c| Tile::from_code(*c)).collect::<Option<_>>()?,
            walls: walls.to_vec(),
            things,
            next: word(7),
        })
    }
}

impl Thing {
    pub const BYTES: usize = 11;

    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend(self.id.to_le_bytes());
        out.extend([self.item, self.look, self.flip as u8]);
        for n in [self.x, self.y, self.fish] {
            out.extend(n.to_le_bytes());
        }
    }

    pub fn read(b: &[u8]) -> Option<Self> {
        let word = |n: usize| Some(u16::from_le_bytes([*b.get(n)?, *b.get(n + 1)?]));
        let (item, look) = (*b.get(2)?, *b.get(3)?);
        let known = ITEMS.get(item as usize).filter(|i| matches!(i.make, Make::Thing(_)) && look < i.looks);
        known?;
        Some(Thing { id: word(0)?, item, look, flip: *b.get(4)? != 0, x: word(5)?, y: word(7)?, fish: word(9)? })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;
    use crate::rng::Rng;

    const ALL: Rules = Rules { owns: &|_| true, caught: &|_| true };
    const POOR: Rules = Rules { owns: &|_| false, caught: &|_| false };

    fn row(name: &str) -> u8 {
        ITEMS.iter().position(|i| i.name == name).unwrap() as u8
    }

    fn thing(name: &str, x: i32, y: i32) -> Thing {
        Thing { id: 0, item: row(name), look: 0, flip: false, x: x as u16, y: y as u16, fish: NO_FISH }
    }

    #[test]
    fn the_catalogue_holds_together() {
        assert!(ITEMS.len() < 255);
        for (n, item) in ITEMS.iter().enumerate() {
            assert!((item.group as usize) < GROUPS.len() && item.looks > 0, "{}", item.name);
            for look in 0..item.looks {
                match item.make {
                    Make::Ground(first) => {
                        let tile = Tile::from_code(first.code() + look).expect(item.name);
                        assert_eq!(row_of_ground(tile), Some(n as u8), "{}", item.name);
                    }
                    Make::Wall(first) => {
                        assert_eq!(row_of_wall(first + look), Some(n as u8), "{}", item.name);
                        assert_eq!(WALLS[(first + look) as usize].style, WALLS[first as usize].style);
                    }
                    Make::Thing(_) => {}
                }
            }
        }
        // Every group has something for a pup without coins, or nearly.
        for (n, group) in GROUPS.iter().enumerate() {
            let least = ITEMS.iter().filter(|i| i.group as usize == n).map(|i| i.price).min();
            assert!(least.is_some_and(|p| p <= 80), "{group}");
        }
    }

    #[test]
    fn a_new_isle_is_a_place_to_be() {
        for seed in 0..300 {
            let isle = Isle::new(seed);
            let map = Map::of_isle(&isle, seed);
            assert!(map.walkable(map.spawn.0, map.spawn.1), "{seed}: nobody can arrive");
            assert!(isle.things.len() >= 7, "{seed}: only {} things", isle.things.len());
            // The water can be reached from the door on foot.
            let mut seen = std::collections::HashSet::from([map.spawn]);
            let mut next = vec![map.spawn];
            let mut fishing = false;
            while let Some((x, y)) = next.pop() {
                fishing |= [(60, 0), (-60, 0), (0, 60)].iter().any(|d| map.cast_zone((x, y), (x + d.0, y + d.1)).is_some());
                for (dx, dy) in [(4, 0), (-4, 0), (0, 4), (0, -4)] {
                    let to = (x + dx, y + dy);
                    if map.walkable(to.0, to.1) && seen.insert(to) {
                        next.push(to);
                    }
                }
            }
            assert!(fishing && seen.len() > 600, "{seed}: {} places, fishing {fishing}", seen.len());
        }
    }

    #[test]
    fn isles_survive_being_saved() {
        let mut isle = Isle::new(5);
        isle.apply(&Edit::Walls(vec![(44, 38, 9), (45, 38, 10)]), &ALL).unwrap();
        isle.apply(&Edit::Put(Thing { fish: 7, ..thing("Fish tank", 44 * 16, 39 * 16) }), &ALL).unwrap();
        let bytes = isle.to_bytes();
        assert_eq!(Isle::from_bytes(&bytes), Some(isle));
        for cut in 0..bytes.len() {
            assert_eq!(Isle::from_bytes(&bytes[..cut]), None);
        }
        let mut rng = Rng::new(3);
        for _ in 0..3000 {
            let mut broken = bytes.clone();
            for _ in 0..3 {
                let at = rng.below(broken.len() as u32) as usize;
                broken[at] = rng.below(256) as u8;
            }
            if let Some(isle) = Isle::from_bytes(&broken) {
                let map = Map::of_isle(&isle, 1);
                map.walkable(700, 500);
            }
        }
    }

    #[test]
    fn building_has_rules() {
        let mut isle = Isle::new(2);
        let (x, y) = (45 * 16, 37 * 16);
        assert_eq!(isle.apply(&Edit::Put(thing("Bed", x, y)), &POOR), Err(UNPAID));
        assert!(isle.apply(&Edit::Put(thing("Bed", x, y)), &ALL).is_ok());
        assert!(isle.apply(&Edit::Put(thing("Rock", 100, 100)), &ALL).is_err(), "far outside");
        assert!(isle.apply(&Edit::Put(thing("Rock", isle.door.0 as i32, isle.door.1 as i32 + 6)), &ALL).is_err(), "on the doorstep");
        let tank = Thing { fish: 12, ..thing("Fish tank", x, y) };
        assert!(isle.apply(&Edit::Put(tank), &Rules { owns: &|_| true, caught: &|_| false }).is_err());
        assert_eq!(isle.apply(&Edit::Ground(vec![(44, 36, Tile::Carpet(2).code())]), &POOR), Err(UNPAID));
        // The ground before the door stays, the rest of the stroke is done.
        let step = (isle.door.0 as i32 / 16, isle.door.1 as i32 / 16);
        let stroke = Edit::Ground(vec![(step.0 as u8, step.1 as u8, 0), (44, 33, Tile::Sand.code())]);
        let done = isle.apply(&stroke, &POOR).unwrap();
        assert_eq!(done, Edit::Ground(vec![(44, 33, Tile::Sand.code())]));
        assert!(isle.apply(&Edit::Grow(2), &ALL).is_err(), "nobody grows an isle without paying");
        assert_eq!(isle.level, 0);
        isle.follow(&Edit::Grow(1));
        assert_eq!(isle.area(), (31, 23, 34, 26));
    }

    #[test]
    fn what_is_refused_changes_nothing() {
        let mut isle = Isle::new(2);
        let before = isle.clone();
        let (sand, slabs) = (Tile::Sand.code(), Tile::Slabs.code());
        for edit in [
            Edit::Ground(vec![(44, 33, sand), (45, 33, slabs)]),
            Edit::Ground(vec![(44, 33, sand), (45, 33, 99)]),
            Edit::Walls(vec![(44, 33, 0), (45, 33, 9)]),
            Edit::Walls(vec![(44, 33, 0), (45, 33, 99)]),
            Edit::Door(60_000, 60_000),
            Edit::Door(0, u16::MAX),
        ] {
            assert!(isle.apply(&edit, &POOR).is_err(), "{edit:?}");
            assert_eq!(isle, before, "after {edit:?}");
        }
    }

    #[test]
    fn everything_can_be_taken_back() {
        let mut rng = Rng::new(9);
        let mut isle = Isle::new(4);
        isle.follow(&Edit::Grow(2));
        let mut other = isle.clone();
        let mut past = Vec::new();
        let mut done_count = 0;
        for _ in 0..6000 {
            let tile = |rng: &mut Rng, code: u8| (rng.range(24, 71) as u8, rng.range(18, 53) as u8, code);
            let any = isle.things.get(rng.below(isle.things.len().max(1) as u32) as usize).copied();
            let new = |rng: &mut Rng| {
                let row = rng.below(ITEMS.len() as u32) as u8;
                let look = rng.below(ITEMS[row as usize].looks as u32) as u8;
                Thing { id: rng.below(40) as u16, item: row, look, flip: rng.one_in(2), x: rng.range(384, 1150) as u16, y: rng.range(288, 860) as u16, fish: NO_FISH }
            };
            let edit = match rng.below(8) {
                0 => {
                    let code = rng.below(24) as u8;
                    Edit::Ground((0..20).map(|_| tile(&mut rng, code)).collect())
                }
                1 => {
                    let wall = if rng.one_in(3) { NO_WALL } else { rng.below(WALLS.len() as u32) as u8 };
                    Edit::Walls((0..12).map(|_| tile(&mut rng, wall)).collect())
                }
                2 | 3 => Edit::Put(new(&mut rng)),
                4 => Edit::Change(Thing { id: any.map_or(1, |t| t.id), ..new(&mut rng) }),
                5 => Edit::Take(any.map_or(1, |t| t.id)),
                6 => {
                    let some = isle.things.iter().filter(|t| t.id % 3 == 0).take(MAX_MANY - 1);
                    let mut many: Vec<_> = some.map(|t| Edit::Take(t.id)).collect();
                    many.push(Edit::Put(new(&mut rng)));
                    Edit::Many(many)
                }
                _ => Edit::Door(rng.range(400, 1100) as u16, rng.range(300, 800) as u16),
            };
            let mut trial = isle.clone();
            if let Ok(done) = trial.apply(&edit, &ALL) {
                past.push((isle.undo_of(&done).unwrap(), isle.clone()));
                isle = trial;
                other.follow(&done);
                assert_eq!(isle, other, "the copies differ after {done:?}");
                done_count += 1;
                let map = Map::of_isle(&isle, 1);
                assert!(map.walkable(map.spawn.0, map.spawn.1), "nobody can arrive after {done:?}");
            }
        }
        assert!(done_count > 2000, "{done_count}");
        // Some steps cannot be taken back in a world that has not changed since,
        // so each is tried right where it happened.
        for (undo, before) in past.into_iter().rev().take(400) {
            isle.apply(&undo, &ALL).unwrap_or_else(|why| panic!("{undo:?}: {why}"));
            let sorted = |i: &Isle| {
                let mut i = i.clone();
                i.things.sort_by_key(|t| t.id);
                (i.things, i.ground, i.walls, i.door)
            };
            assert_eq!(sorted(&isle), sorted(&before), "after {undo:?}");
        }
    }
}
