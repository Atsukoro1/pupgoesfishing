//! Pictures of everything to build with, for the buttons of the page.

use super::place::{Picture, Standing};
use super::{Breeze, Hour, Scene, View, each_pixel};
use crate::backdrop::Painter;
use crate::canvas::{Canvas, LIT, OPAQUE, mix};
use crate::ground::Ground;
use crate::light::sky;
use pup_shared::isle::{Edit, ITEMS, Isle, Make, NO_FISH, Rules, WALLS, shows_fish};
use pup_shared::map::{Map, Object, Prop, TILE, Tile};

/// The size of the pictures.
pub const SIZE: (i32, i32) = (40, 40);
/// How large a piece of ground is.
const PIECE: i32 = 32;
/// Every kind of ground has a field of its own on an isle that nobody sees:
/// tiles from one to the next, and how many lie side by side.
const FIELD: i32 = 6;
const FIELDS: i32 = 8;
/// Where the fields begin.
const FIRST: (i32, i32) = (24, 18);
/// A fish that anybody may have caught.
const COMMON_FISH: u16 = 2;
/// Room to draw a thing before its size is known.
const ROOM: i32 = 240;
const PLUM: u32 = 0x3A2342;

/// Broad daylight.
fn noon() -> View {
    View { corner: (0, 0), clock: 5_200, now_ms: 0, minute: 750.0, rain: 0.0, me: None, mark: None, deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader: None }
}

impl Scene {
    pub fn draw_item(&mut self, row: usize, look: usize) -> Canvas {
        let Some(item) = ITEMS.get(row).filter(|i| look < i.looks as usize) else {
            return Canvas::new(SIZE.0, SIZE.1);
        };
        match item.make {
            Make::Ground(first) => self.draw_piece(Tile::from_code(first.code() + look as u8).unwrap_or(first)),
            Make::Wall(first) => self.draw_wall(first + look as u8),
            Make::Thing(kind) => self.draw_thing(kind, look),
        }
    }

    /// A piece of ground with round corners.
    fn draw_piece(&mut self, tile: Tile) -> Canvas {
        if self.pieces.is_empty() {
            self.pieces = self.paint_pieces();
        }
        let mut c = Canvas::new(SIZE.0, SIZE.1);
        let Some(piece) = self.pieces.get(tile.code() as usize) else { return c };
        let (left, top) = ((SIZE.0 - PIECE) / 2, (SIZE.1 - PIECE) / 2);
        for (x, y) in (0..PIECE).flat_map(|y| (0..PIECE).map(move |x| (x, y))) {
            let (dx, dy) = (x.min(PIECE - 1 - x), y.min(PIECE - 1 - y));
            if dx + dy < 3 {
                continue;
            }
            let p = piece.get(x, y);
            let lit = match (x.min(y), (PIECE - 1 - x).min(PIECE - 1 - y)) {
                (0, _) => mix(p, 0xFFFFFF, 96),
                (_, 0) => mix(p, PLUM, 70),
                _ => p & 0xFF_FFFF,
            };
            c.set(left + x, top + y, lit);
        }
        c.outline();
        if tile == Tile::Reeds {
            for (look, x, y) in [(0, 15, 22), (2, 27, 26), (1, 19, 33)] {
                let s = self.sprites.get(Picture::Reeds(look));
                c.draw(&s.art, x - s.foot.0, y - s.foot.1, false);
            }
        }
        c
    }

    /// All kinds of ground at once: painting one of them takes as long.
    fn paint_pieces(&self) -> Vec<Canvas> {
        let codes: Vec<u8> = (0..=u8::MAX).map_while(|code| Tile::from_code(code).map(|_| code)).collect();
        let corner = |code: u8| {
            let n = code as i32;
            (FIRST.0 + n % FIELDS * FIELD, FIRST.1 + n / FIELDS * FIELD)
        };
        let mut isle = Isle::new(0);
        isle.follow(&Edit::Grow(2));
        let all = Rules { owns: &|_| true, caught: &|_| true };
        for thing in std::mem::take(&mut isle.things) {
            let _ = isle.apply(&Edit::Take(thing.id), &all);
        }
        // Out of the way of the fields.
        let _ = isle.apply(&Edit::Ground((66..71).flat_map(|x| (48..53).map(move |y| (x, y, 1))).collect()), &all);
        let _ = isle.apply(&Edit::Door(68 * 16 + 8, 50 * 16), &all);
        for code in &codes {
            let (left, top) = corner(*code);
            let shore = shore(*code).map_or(*code, Tile::code);
            let field = (0..FIELD * FIELD).map(|n| {
                let (x, y) = (n % FIELD, n / FIELD);
                let edge = x.min(y) == 0 || x.max(y) == FIELD - 1;
                ((left + x) as u8, (top + y) as u8, if edge { shore } else { *code })
            });
            let _ = isle.apply(&Edit::Ground(field.collect()), &all);
        }
        let (ground, view) = (Ground::paint(&Map::of_isle(&isle, 0)), noon());
        let hour = Hour::of(&view);
        let painter = Painter::new(&ground, &self.noise, &view, &hour);
        let heavens = sky(view.minute);
        let piece = |code: u8| {
            let (tx, ty) = corner(code);
            // Water is best known by its shore.
            let inset = if shore(code) == Some(Tile::Sand) { TILE - 7 } else { (FIELD * TILE - PIECE) / 2 };
            let (left, top) = (tx * TILE + inset, ty * TILE + inset);
            let mut c = Canvas::new(PIECE, PIECE);
            for (y, row) in (top..).zip(c.px.chunks_exact_mut(PIECE as usize)) {
                painter.colors(left, y, row);
                for (x, p) in (left..).zip(row).filter(|(_, p)| **p < LIT) {
                    *p = OPAQUE | self.sky_at(x, y, view.clock as i32, &heavens, 0);
                }
            }
            c
        };
        codes.into_iter().map(piece).collect()
    }

    /// Two tiles of a wall. Gates and windows have some plain wall beside them.
    fn draw_wall(&mut self, wall: u8) -> Canvas {
        let style = WALLS[wall as usize].style;
        let plain = WALLS.iter().position(|w| w.style == style).unwrap_or(wall as usize) as u8;
        let mut c = Canvas::new(ROOM, ROOM);
        for (n, wall, arms) in [(0, plain, [false, true, false, false]), (1, wall, [true, false, false, false])] {
            let s = self.sprites.get(Picture::Wall(wall, arms));
            c.draw(&s.art, ROOM / 2 + n * TILE - s.foot.0, ROOM / 2 - s.foot.1, false);
        }
        fitted(&c)
    }

    fn draw_thing(&mut self, kind: Prop, look: usize) -> Canvas {
        let fish = if shows_fish(kind) { COMMON_FISH } else { NO_FISH };
        let (x, y) = (ROOM / 2, ROOM * 3 / 4);
        let it = Standing::of(&Object { kind, look: look as u8, flip: false, x, y, id: 0, fish });
        let view = noon();
        let frame = std::mem::replace(&mut self.frame, Canvas::new(ROOM, ROOM));
        let s = self.sprites.get(it.picture);
        let still = Breeze { wind: 0.0, gust: 0.0, swing: 0.0, lift: 0, split: 0 };
        let art = &mut self.frame;
        each_pixel(s, &it, (0, 0), &still, |x, y, p| {
            if p >= OPAQUE { art.set(x, y, p & 0xFF_FFFF) } else { art.glow(x, y, p) }
        });
        if kind == Prop::Fire {
            self.draw_flames(x, y - 11, &view);
        } else {
            self.draw_what_moves((0, 0), &view, &it);
        }
        fitted(&std::mem::replace(&mut self.frame, frame))
    }
}

/// What lies around a kind of water.
fn shore(code: u8) -> Option<Tile> {
    match Tile::from_code(code)? {
        Tile::Shallow | Tile::Reeds => Some(Tile::Sand),
        Tile::Deep => Some(Tile::Shallow),
        _ => None,
    }
}

/// The part of a picture where something is: left, top, right and bottom.
fn bounds(c: &Canvas) -> Option<[i32; 4]> {
    let solid = || (0..c.w * c.h).map(|i| (i % c.w, i / c.w)).filter(|&(x, y)| c.solid(x, y));
    let (left, right) = (solid().map(|p| p.0).min()?, solid().map(|p| p.0).max()?);
    let (top, bottom) = (solid().map(|p| p.1).min()?, solid().map(|p| p.1).max()?);
    Some([left, top, right + 1, bottom + 1])
}

/// Puts a picture into the middle, smaller by whole steps if it is too large.
fn fitted(c: &Canvas) -> Canvas {
    let mut out = Canvas::new(SIZE.0, SIZE.1);
    let Some([left, top, right, bottom]) = bounds(c) else { return out };
    let (w, h) = (right - left, bottom - top);
    let by = (1..).find(|by| (w + by - 1) / by <= SIZE.0 && (h + by - 1) / by <= SIZE.1).unwrap_or(1);
    let (across, down) = ((w + by - 1) / by, (h + by - 1) / by);
    let (dx, dy) = ((SIZE.0 - across) / 2, (SIZE.1 - down) / 2);
    for (x, y) in (0..down).flat_map(|y| (0..across).map(move |x| (x, y))) {
        // The part that is left over lies on both sides.
        let from = (left - (across * by - w) / 2 + x * by, top - (down * by - h) / 2 + y * by);
        if let Some(p) = one_of(c, from, by) {
            out.set(dx + x, dy + y, p & 0xFF_FFFF);
        }
    }
    out
}

/// The pixel that stands for a square of them: the colour that most others
/// are close to, so that small pictures stay clear.
fn one_of(c: &Canvas, (x, y): (i32, i32), size: i32) -> Option<u32> {
    let all: Vec<u32> = (0..size * size).map(|n| c.get(x + n % size, y + n / size)).filter(|p| *p >= LIT).collect();
    if (all.len() as i32) * 2 < size * size {
        return None;
    }
    let part = |p: u32, n: u32| (p >> (n * 8) & 255) as i32;
    let far = |a: u32, b: u32| (0..3).map(|n| (part(a, n) - part(b, n)).abs()).sum::<i32>();
    all.iter().copied().min_by_key(|p| all.iter().map(|q| far(*p, *q)).sum::<i32>())
}
