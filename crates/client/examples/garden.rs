//! Renders the things for gardens to PNG files, to look at them closely:
//!   cargo run --release -p pup-client --example garden
//! writes `previews/garden_*.png`; names of sheets after `--` choose some.

use pup_client::art_decor::{Moving, draw, draw_moving, glow, looks};
use pup_client::art_props;
use pup_client::art_pup::{self, Frame};
use pup_client::canvas::{Canvas, LIT, OPAQUE, shade};
use pup_client::light::{daylight, lit_by};
use pup_shared::look::presets;
use pup_shared::map::{Prop, hash, noise};
use pup_shared::proto::Dir;
use std::path::Path;

/// Writes an uncompressed PNG, enlarged `zoom` times.
fn save(c: &Canvas, zoom: i32, name: &str) {
    let (w, h) = (c.w * zoom, c.h * zoom);
    let mut raw = Vec::with_capacity(((w * 3 + 1) * h) as usize);
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let p = c.get(x / zoom, y / zoom);
            raw.extend([(p >> 16) as u8, (p >> 8) as u8, p as u8]);
        }
    }
    let mut zlib = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        zlib.push(blocks.peek().is_none() as u8);
        zlib.extend((block.len() as u16).to_le_bytes());
        zlib.extend((!(block.len() as u16)).to_le_bytes());
        zlib.extend(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for byte in &raw {
        a = (a + *byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    zlib.extend((b << 16 | a).to_be_bytes());

    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8; 4], data: &[u8]| {
        png.extend((data.len() as u32).to_be_bytes());
        let body = [kind.as_slice(), data].concat();
        let mut crc = !0u32;
        for byte in &body {
            crc ^= *byte as u32;
            for _ in 0..8 {
                crc = if crc & 1 == 1 { crc >> 1 ^ 0xEDB8_8320 } else { crc >> 1 };
            }
        }
        png.extend(&body);
        png.extend((!crc).to_be_bytes());
    };
    let mut head = Vec::new();
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &zlib);
    chunk(b"IEND", &[]);
    std::fs::create_dir_all("previews").unwrap();
    let path = Path::new("previews").join(name);
    std::fs::write(&path, png).unwrap();
    println!("{} ({w}x{h})", path.display());
}

const GOLDEN: [u32; 5] = [0xB55C76, 0xC66C7E, 0xD67E86, 0xE39390, 0xEFAC9C];
const FROSTY: [u32; 5] = [0x36457A, 0x41548A, 0x4E6599, 0x5E78A8, 0x7590BA];

/// A lawn in the colours of the moss, golden or frosty.
fn lawn(w: i32, h: i32, frosty: bool) -> Canvas {
    let mut c = Canvas::new(w, h);
    let tones = if frosty { FROSTY } else { GOLDEN };
    for y in 0..h {
        for x in 0..w {
            let v =
                noise(x, y, 26, 7) * 2.6 + noise(x, y * 2, 5, 8) * 0.9 + (hash(x, y, 9) % 5 == 0) as i32 as f32 * 0.5;
            c.set(x, y, tones[(v as usize).min(4)]);
        }
    }
    c
}

/// What stands on a lawn.
#[derive(Clone, Copy)]
enum It {
    Thing(Prop, usize),
    Turned(Prop, usize),
    /// A breed, where it looks, and whether it sits on the ground.
    Pup(usize, Dir, bool),
    /// A pup on the thing at the same place.
    Guest(usize, Prop),
}
use It::*;

/// Draws everything from back to front like the scene does.
fn put(c: &mut Canvas, clock: u32, all: &[(It, i32, i32)]) {
    let mut all = all.to_vec();
    all.sort_by_key(|(it, _, y)| match it {
        Guest(..) => *y * 2 + 1,
        _ => *y * 2,
    });
    for (it, x, y) in all {
        let foot = |half: i32, c: &mut Canvas| {
            let high = (half as f32 * 0.38).max(2.0);
            for dy in -(high as i32)..=high as i32 {
                for dx in -half..=half {
                    let d = (dx * dx) as f32 / (half * half) as f32 + (dy * dy) as f32 / (high * high);
                    if d <= 1.0 && (d < 0.75 || (x + dx + y + dy) & 1 == 0) {
                        c.blend(x + dx + half / 5, y + dy - 1, 0x2C1650, 84);
                    }
                }
            }
        };
        match it {
            Thing(kind, look) | Turned(kind, look) => {
                let flip = matches!(it, Turned(..));
                let art = art_props::draw(kind, look);
                if art.shadow > 0 {
                    foot(art.shadow, c);
                }
                let left = if flip { art.art.w - 1 - art.foot.0 } else { art.foot.0 };
                let ground = c.get(x, (y + 3).min(c.h - 1)) & 0xFF_FFFF;
                c.draw(&art.art, x - left, y - art.foot.1, flip);
                for &(col, row) in &art.roots {
                    let col = if flip { art.art.w - 1 - col } else { col };
                    for k in 0..(hash(x + col, y, 108) % 5) as i32 - 1 {
                        c.set(x - left + col, y - art.foot.1 + row - k, shade(ground, 94 + k * 9));
                    }
                }
                draw_moving(c, kind, look, &Moving { foot: (x, y), flip, clock, fish: None });
            }
            Pup(breed, dir, sits) => {
                foot(8, c);
                let frame = if sits { Frame::Sit } else { Frame::Stand };
                let art = art_pup::draw(&presets()[breed % 14].1, dir, frame, false);
                c.draw(&art, x - art_pup::FEET.0, y - art_pup::FEET.1, false);
            }
            Guest(breed, kind) => {
                let seat = kind.seat().expect("nobody sits on that");
                let art = art_pup::draw(&presets()[breed % 14].1, Dir::Down, Frame::Sit, false);
                c.draw(&art, x - art_pup::FEET.0, y - seat.up - seat.lift - art_pup::FEET.1, false);
            }
        }
    }
}

/// Darkness falls, and whatever shines lights up its surroundings.
fn night(c: &mut Canvas, all: &[(It, i32, i32)]) {
    let dark = daylight(23.0 * 60.0);
    let lights: Vec<_> = all
        .iter()
        .filter_map(|(it, x, y)| match it {
            Thing(kind, look) => glow(*kind, *look).map(|g| (x + g.at.0, y - g.at.1, g)),
            Turned(kind, look) => glow(*kind, *look).map(|g| (x - g.at.0, y - g.at.1, g)),
            _ => None,
        })
        .collect();
    for y in 0..c.h {
        for x in 0..c.w {
            let p = c.get(x, y);
            if (LIT..OPAQUE).contains(&p) {
                continue;
            }
            let mut light = dark.map(|v| v as i32);
            for (lx, ly, g) in &lights {
                let (dx, dy) = ((x - lx) as f32, (y - ly) as f32 * 1.25);
                let near = (1.0 - (dx * dx + dy * dy).sqrt() / g.radius as f32).max(0.0);
                let steps = (near * near * 1.15 * 7.0).floor() / 7.0;
                for (sum, part) in light.iter_mut().zip(g.color) {
                    *sum += (part as f32 * steps) as i32;
                }
            }
            c.set(x, y, lit_by(p & 0xFF_FFFF, light));
        }
    }
}

/// Lays rows of things out below each other. Every group of a row has its foot
/// in the middle of its width; a row that is full goes on below.
struct Shelf {
    all: Vec<(It, i32, i32)>,
    row: Vec<(It, i32)>,
    x: i32,
    y: i32,
}

const WIDE: i32 = 420;

impl Shelf {
    fn new() -> Self {
        Shelf { all: Vec::new(), row: Vec::new(), x: 6, y: 4 }
    }

    /// The width of a picture and how far left of its foot it begins.
    fn size(it: It) -> (i32, i32) {
        match it {
            Thing(kind, look) => {
                let art = draw(kind, look);
                (art.art.w, art.foot.0)
            }
            Turned(kind, look) => {
                let art = draw(kind, look);
                (art.art.w, art.art.w - 1 - art.foot.0)
            }
            _ => (24, 12),
        }
    }

    fn add(&mut self, group: &[It]) {
        let wide: i32 = group.iter().filter(|it| !matches!(it, Guest(..))).map(|&it| Self::size(it).0 + 4).sum();
        if self.x + wide > WIDE {
            self.finish_row();
        }
        for &it in group {
            if let Guest(..) = it {
                let under = self.row.last().expect("a guest needs a seat").1;
                self.row.push((it, under));
                continue;
            }
            let (wide, left) = Self::size(it);
            self.row.push((it, self.x + left));
            self.x += wide + 4;
        }
    }

    fn finish_row(&mut self) {
        let high = |it: &It| match it {
            Thing(kind, look) | Turned(kind, look) => draw(*kind, *look).foot.1,
            _ => 34,
        };
        let foot = self.y + self.row.iter().map(|r| high(&r.0)).max().unwrap_or(0) + 2;
        self.all.extend(self.row.drain(..).map(|(it, x)| (it, x, foot)));
        (self.x, self.y) = (6, foot + 10);
    }
}

/// The same things by day on both kinds of moss, and by night.
fn day_and_night(all: &[(It, i32, i32)], (w, h): (i32, i32), name: &str) {
    let mut sheet = Canvas::new(w, h * 3);
    for part in 0..3 {
        let mut c = lawn(w, h, part == 1);
        put(&mut c, 41_300, all);
        if part == 2 {
            night(&mut c, all);
        }
        sheet.draw(&c, 0, h * part, false);
    }
    save(&sheet, 3, &format!("garden_{name}.png"));
}

/// Every look of some kinds with a pup beside it, or on it if it is a seat.
fn sheet(name: &str, kinds: &[Prop]) {
    let mut shelf = Shelf::new();
    let mut breed = 0;
    for &kind in kinds {
        for look in 0..looks(kind) {
            breed += 1;
            let it = Thing(kind, look);
            if kind.seat().is_some() {
                shelf.add(&[it, it, Guest(breed, kind)]);
            } else {
                shelf.add(&[it, Pup(breed, Dir::Down, false)]);
            }
        }
        shelf.finish_row();
    }
    day_and_night(&shelf.all, (WIDE, shelf.y), name);
}

/// Whatever moves, at four moments and turned round.
fn moments() {
    let moving: [(Prop, &[usize]); 12] = [
        (Prop::BirdHouse, &[0, 1, 2]),
        (Prop::Pinwheel, &[0, 1, 2, 3]),
        (Prop::Barrel, &[0]),
        (Prop::Well, &[0]),
        (Prop::Stall, &[0, 1, 2, 3]),
        (Prop::Hut, &[0, 1, 2, 3]),
        (Prop::Parasol, &[1]),
        (Prop::Swing, &[0, 1]),
        (Prop::SnowPup, &[0, 1]),
        (Prop::Statue, &[1, 2]),
        (Prop::Telescope, &[0]),
        (Prop::Fountain, &[0, 1]),
    ];
    let mut shelf = Shelf::new();
    for (kind, look) in moving.iter().flat_map(|(kind, looks)| looks.iter().map(move |&look| (*kind, look))) {
        shelf.add(&[Thing(kind, look), Turned(kind, look)]);
    }
    shelf.finish_row();
    let mut sheet = Canvas::new(WIDE, shelf.y * 4);
    for (n, clock) in [150, 1900, 3300, 4700].into_iter().enumerate() {
        let mut c = lawn(WIDE, shelf.y, n % 2 == 1);
        put(&mut c, clock, &shelf.all);
        sheet.draw(&c, 0, shelf.y * n as i32, false);
    }
    save(&sheet, 3, "garden_moments.png");
}

/// Small places as players might build them.
fn scenes() {
    use Prop::*;
    let market = [
        (Thing(Stall, 0), 50, 92),
        (Thing(Stall, 3), 128, 84),
        (Turned(Stall, 1), 206, 92),
        (Thing(Crate, 0), 14, 104),
        (Thing(Crate, 1), 90, 104),
        (Thing(Barrel, 1), 168, 102),
        (Thing(Fountain, 0), 128, 156),
        (Thing(FlowerBed, 1), 66, 160),
        (Thing(FlowerBed, 5), 190, 160),
        (Pup(2, Dir::Right, false), 88, 132),
        (Pup(6, Dir::Left, false), 172, 134),
        (Pup(4, Dir::Up, false), 52, 112),
        (Thing(Pinwheel, 3), 240, 112),
        (Thing(Pot, 1), 20, 150),
        (Thing(Pot, 5), 238, 154),
        (Pup(12, Dir::Up, false), 206, 112),
    ];
    let camp = [
        (Thing(Tent, 1), 58, 84),
        (Turned(Tent, 3), 200, 84),
        (Thing(Hammock, 0), 130, 70),
        (Guest(8, Hammock), 130, 70),
        (Thing(BirdHouse, 1), 14, 112),
        (Thing(Crate, 1), 98, 88),
        (Thing(Barrel, 1), 118, 126),
        (Pup(1, Dir::Right, true), 96, 130),
        (Pup(7, Dir::Left, true), 140, 130),
        (Thing(Pumpkin, 2), 38, 142),
        (Thing(Pumpkin, 0), 66, 152),
        (Thing(Tuft, 1), 150, 160),
        (Thing(Telescope, 0), 176, 122),
        (Pup(13, Dir::Right, false), 154, 104),
        (Thing(Swing, 1), 214, 176),
        (Guest(3, Swing), 214, 176),
        (Thing(Parasol, 1), 106, 178),
    ];
    let home = [
        (Thing(Hut, 0), 76, 96),
        (Thing(Letterbox, 2), 22, 122),
        (Thing(Arch, 0), 128, 164),
        (Pup(0, Dir::Down, false), 128, 158),
        (Thing(FlowerBed, 0), 26, 100),
        (Thing(FlowerBed, 3), 130, 100),
        (Thing(Well, 0), 206, 98),
        (Thing(DeckChair, 0), 186, 154),
        (Guest(10, DeckChair), 186, 154),
        (Thing(Parasol, 2), 216, 140),
        (Thing(DeckChair, 3), 240, 158),
        (Guest(5, DeckChair), 240, 158),
        (Thing(Pot, 4), 48, 104),
        (Thing(Pinwheel, 0), 62, 152),
        (Thing(FlowerBed, 2), 90, 166),
        (Thing(FlowerBed, 5), 164, 172),
        (Pup(9, Dir::Right, false), 84, 134),
    ];
    let winter = [
        (Thing(Hut, 2), 70, 100),
        (Thing(SnowPup, 0), 134, 112),
        (Turned(SnowPup, 1), 168, 142),
        (Thing(Statue, 2), 222, 100),
        (Thing(Arch, 2), 112, 172),
        (Pup(12, Dir::Down, false), 112, 166),
        (Thing(Statue, 0), 176, 96),
        (Thing(Pot, 4), 30, 112),
        (Thing(FlowerBed, 4), 66, 164),
        (Pup(5, Dir::Right, false), 108, 116),
        (Thing(Letterbox, 1), 22, 140),
        (Thing(Swing, 1), 226, 172),
        (Guest(13, Swing), 226, 172),
        (Thing(Tuft, 5), 62, 134),
    ];
    let (w, h) = (260, 182);
    let all: [(&[(It, i32, i32)], bool); 4] = [(&market, false), (&camp, false), (&home, false), (&winter, true)];
    for (name, dark) in [("scenes", false), ("scenes_night", true)] {
        let mut sheet = Canvas::new(w * 2, h * 2);
        for (n, (things, frosty)) in all.into_iter().enumerate() {
            let mut c = lawn(w, h, frosty);
            put(&mut c, 9_300, things);
            if dark {
                night(&mut c, things);
            }
            sheet.draw(&c, w * (n as i32 % 2), h * (n as i32 / 2), false);
        }
        save(&sheet, 3, &format!("garden_{name}.png"));
    }
}

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let is_wanted = |name: &str| wanted.is_empty() || wanted.iter().any(|w| w == name);
    let sheets: [(&str, &[Prop]); 6] = [
        ("plants", &[Prop::FlowerBed, Prop::Pot, Prop::Pumpkin]),
        ("arches", &[Prop::Arch]),
        ("things", &[Prop::Letterbox, Prop::Crate, Prop::Barrel, Prop::BirdHouse, Prop::Pinwheel]),
        ("houses", &[Prop::Well, Prop::Stall, Prop::Tent, Prop::Hut]),
        ("seats", &[Prop::DeckChair, Prop::Parasol, Prop::Swing, Prop::Hammock]),
        ("wonders", &[Prop::SnowPup, Prop::Statue, Prop::Telescope, Prop::Fountain]),
    ];
    for (name, kinds) in sheets.into_iter().filter(|s| is_wanted(s.0)) {
        sheet(name, kinds);
    }
    if is_wanted("moments") {
        moments();
    }
    if is_wanted("scenes") {
        scenes();
    }
}
