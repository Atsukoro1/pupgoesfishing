//! Shows the ground of isles and the walls on it, in `previews/`:
//!   cargo run --release -p pup-client --example isle -- grounds walls joined isle

use pup_client::art_props::{self, Sprite};
use pup_client::art_walls;
use pup_client::canvas::{Canvas, LIT, OPAQUE, bayer, mix, shade};
use pup_client::ground::{Ground, SHADED, WORLD_H, WORLD_W};
use pup_client::light;
use pup_shared::isle::{Edit, ITEMS, Isle, Make, NO_FISH, Rules, Thing, WALLS};
use pup_shared::map::{Map, Prop, TILE, Tile, noise};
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

const ALL: Rules = Rules { owns: &|_| true, caught: &|_| true };

/// An isle that is built from drawings.
struct Builder(Isle);

impl Builder {
    fn new(climate: u8) -> Self {
        let mut isle = Isle::new(1);
        isle.follow(&Edit::Grow(2));
        for t in isle.things.clone() {
            isle.follow(&Edit::Take(t.id));
        }
        let mut it = Builder(isle);
        it.does(Edit::Climate(climate));
        // The door waits in a corner, out of the pictures.
        it.door(70, 52);
        it
    }

    fn does(&mut self, edit: Edit) {
        if let Err(why) = self.0.apply(&edit, &ALL) {
            println!("{why} {edit:?}");
        }
    }

    fn door(&mut self, tx: i32, ty: i32) {
        self.ground((tx - 2, ty - 2), &["mmmmm"; 4]);
        self.does(Edit::Door((tx * TILE + 8) as u16, (ty * TILE) as u16));
    }

    /// Every letter is a tile; a point changes nothing.
    fn ground(&mut self, (x, y): (i32, i32), rows: &[&str]) {
        let tile = |letter: char| match letter {
            ' ' => Tile::Void,
            'm' => Tile::Moss,
            'b' => Tile::Bloom,
            's' => Tile::Sand,
            'p' => Tile::Path,
            '=' => Tile::Dock,
            '~' => Tile::Shallow,
            'r' => Tile::Reeds,
            'D' => Tile::Deep,
            'g' => Tile::Soil,
            '#' => Tile::Slabs,
            '*' => Tile::Snow,
            '0'..='3' => Tile::Boards(letter as u8 - b'0'),
            '4'..='7' => Tile::Checks(letter as u8 - b'4'),
            'W' => Tile::Carpet(0),
            'X' => Tile::Carpet(1),
            'Y' => Tile::Carpet(2),
            'Z' => Tile::Carpet(3),
            other => panic!("no tile for {other}"),
        };
        for (dy, row) in rows.iter().enumerate() {
            let tiles: Vec<_> = row
                .chars()
                .enumerate()
                .filter(|(_, letter)| *letter != '.')
                .map(|(dx, letter)| ((x + dx as i32) as u8, (y + dy as i32) as u8, tile(letter).code()))
                .collect();
            if !tiles.is_empty() {
                let _ = self.0.apply(&Edit::Ground(tiles), &ALL);
            }
        }
    }

    /// `first` is the plain wall of a style; `o` is its window and `g` its gate.
    fn walls(&mut self, (x, y): (i32, i32), first: u8, rows: &[&str]) {
        let style = WALLS[first as usize].style;
        let of = |part| WALLS.iter().position(|w| w.style == style && w.part == part).map_or(first, |n| n as u8);
        for (dy, row) in rows.iter().enumerate() {
            for (dx, letter) in row.chars().enumerate() {
                let wall = match letter {
                    '#' => first,
                    'o' => of(pup_shared::isle::Part::Window),
                    'g' => of(pup_shared::isle::Part::Gate),
                    _ => continue,
                };
                self.does(Edit::Walls(vec![((x + dx as i32) as u8, (y + dy as i32) as u8, wall)]));
            }
        }
    }

    fn put(&mut self, kind: Prop, look: u8, tx: f32, ty: f32) {
        let item = ITEMS.iter().position(|i| i.make == Make::Thing(kind)).unwrap() as u8;
        let (x, y) = ((tx * TILE as f32) as u16, (ty * TILE as f32) as u16);
        self.does(Edit::Put(Thing { id: 0, item, look, flip: false, x, y, fish: NO_FISH }));
    }

    fn map(&self) -> Map {
        Map::of_isle(&self.0, 1)
    }
}

/// A part of the world by day: left, top, width and height in pixels.
fn picture(map: &Map, [x0, y0, w, h]: [i32; 4]) -> Canvas {
    let ground = Ground::paint(map);
    let (sky, water) = (light::sky(720.0), light::water(720.0, 0.0));
    let mut c = Canvas::new(w, h);
    let on_map = |p: &(i32, i32)| (0..WORLD_W).contains(&p.0) && (0..WORLD_H).contains(&p.1);
    for (x, y) in (0..w * h).map(|n| (x0 + n % w, y0 + n / w)).filter(on_map) {
        let i = (y * WORLD_W + x) as usize;
        let ripple = ((noise(x, y * 2, 14, 7) - 0.5) * 36.0) as i32 + bayer(x, y) / 2 - 4;
        let color = match (ground.land[i], ground.depth[i] as i32) {
            (land, _) if land >= OPAQUE => land,
            (_, 0) => {
                let level = noise(x + y / 3, y, 60, 3) * 4.0 + bayer(x, y) as f32 / 30.0 + 0.6;
                sky[(level as usize).min(4)]
            }
            (shaded, depth) => {
                let tones = &water[ground.warm[i] as usize * (light::WATER_STEPS - 1) / 255];
                let color = tones[match depth + ripple {
                    ..=22 => 0,
                    ..=54 => 1,
                    ..=98 => 2,
                    ..=144 => 3,
                    ..=206 => 4,
                    _ => 5,
                }];
                let color = if depth < 6 { mix(color, 0xF4FBF6, 190) } else { color };
                if shaded == SHADED { shade(color, 70) } else { color }
            }
        };
        c.set(x - x0, y - y0, color);
    }
    // Walls and things from back to front.
    let mut standing: Vec<(i32, i32, bool, Sprite)> = Vec::new();
    for (tx, ty) in (0..96 * 72).map(|i| (i % 96, i / 96)) {
        if let Some(wall) = map.wall(tx, ty) {
            let (x, y) = (tx * TILE + art_walls::FOOT.0, ty * TILE + art_walls::FOOT.1);
            standing.push((y, x, false, art_walls::draw(wall, map.wall_arms(tx, ty))));
        }
    }
    standing.extend(map.objects.iter().map(|o| (o.y, o.x, o.flip, art_props::draw(o.kind, o.look as usize))));
    standing.sort_by_key(|s| (s.0, s.1));
    for (y, x, flip, s) in &standing {
        let half = s.shadow;
        for (dx, dy) in (-half..=half).flat_map(|dx| (-half..=half).map(move |dy| (dx, dy))) {
            if (dx * dx) as f32 + (dy * dy) as f32 * 7.0 <= (half * half) as f32 {
                c.blend(x + half / 5 + dx - x0, y - 1 + dy - y0, 0x2C1650, 84);
            }
        }
        let foot = if *flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
        c.draw(&s.art, x - foot - x0, y - s.foot.1 - y0, *flip);
        for &(col, row) in &s.roots {
            let (wx, wy) = (x - foot + if *flip { s.art.w - 1 - col } else { col }, y - s.foot.1 + row);
            let soil = ground.land[((wy + 2) * WORLD_W + wx) as usize];
            if soil >= OPAQUE && matches!(map.tile_at(wx, wy + 2), Tile::Moss | Tile::Bloom) {
                for k in 0..(pup_shared::map::hash(wx, *y, 108) % 5) as i32 - 1 {
                    c.set(wx - x0, wy - y0 - k, shade(soil & 0xFF_FFFF, 94 + k * 9));
                }
            }
        }
    }
    for p in c.px.iter_mut().filter(|p| **p >= LIT) {
        *p |= OPAQUE;
    }
    c
}

const CORNER: (i32, i32) = (25, 19);

/// Every ground beside the others, alone and in lines, in all climates.
fn grounds() {
    const ROWS: [&str; 34] = [
        "                                              ",
        " mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm   ",
        " mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm ",
        " mm~mmsmmpmmgmm*mmbmm#mm0mm4mmWmm=mmDmmrmmmmmm",
        " mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
        " mm~~~mmsssmmpppmmgggmm***mm###mm111mm555mmXXXmmm",
        " mmmm~mmmmsmmmmpmmmmgmmmm*mmmm#mmmm1mmmm5mmmmXmmm",
        " mmmm~~mmmssmmmppmmmggmmm**mmm##mmm11mmm55mmmXXmm",
        " mmmmm~~mmmssmmmppmmmggmmm**mmm##mmm11mmm55mmmXXm",
        " mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
        " mmm~mmmmmsmmmmmpmmmmmgmmmmm*mmmmmbmmmmmmmmmmmmmm",
        " mm~mmmmmsmmmmmpmmmmmgmmmmm*mmmmmbmmmmmmmmmmmmmmm",
        " m~mmmmmsmmmmmpmmmmmgmmmmm*mmmmmbmmmmmmmmmmmmmmmm",
        " mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
        " mmm~~~~~~mmmssssssmmmppppmmmmmggggggmmmm*****mmm",
        " mm~~~DD~~~mmssssssmmpppppppmmmggggggmmm*******mm",
        " mm~~DDDD~~mssssssssmppppppppmmggggggmmm********m",
        " mm~~~DDD~~~sssssssssppppppppmmggggggmm*********m",
        " mmm~~~~~~~~mssssssmmmppppppmmmggggggmmm*******mm",
        " mmmm~rr~~~mmmsssmmmmmmpppmmmmmmmmmmmmmmm****mmmm",
        " mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
        " mm######m0000m1111m2222m3333mm4444m5555m6666m7777",
        " mm######m0000m1111m2222m3333mm4444m5555m6666m7777",
        " mm######m0000m1111m2222m3333mm4444m5555m6666m7777",
        " mm######mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm",
        " bb######bWWWWWbXXXXXbYYYYYbZZZZZbbbbb~~~~~~~~~~~",
        "  bbbbbbbbWWWWWbXXXXXbYYYYYbZZZZZbbbbb~~m~~s~~*~~",
        "  bbbbbbbbWWWWWbXXXXXbYYYYYbZZZZZbb====~~~~~~~~~~",
        "  sssbbbbbWWWWWbXXXXXbYYYYYbZZZZZbbbbb~~D~~mm~~~ ",
        "   sssbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb~~~~~~~~  ",
        "   ~~~ssb  bbbb  *** ggg ## 00 WW pp   b~~~~     ",
        "    ~~~    bb     *  gg  ## 00 WW pp  ====       ",
        "                                                 ",
        "                                                 ",
    ];
    for (climate, name) in ["golden", "lilac", "frosty"].iter().enumerate() {
        let mut b = Builder::new(climate as u8);
        b.ground(CORNER, &[" ".repeat(46).as_str(); 34]);
        b.ground(CORNER, &ROWS.map(|r| &r[..r.len().min(46)]));
        let area = [CORNER.0 * TILE - 8, CORNER.1 * TILE, 47 * TILE, 34 * TILE + 50];
        save(&picture(&b.map(), area), 2, &format!("ground_{name}.png"));
    }
}

/// Every wall in runs, corners and rooms.
fn walls() {
    const PLAN: [&str; 14] = [
        "#   ###   #   ####g##o##o###",
        "    ..#   #   #     #     # ",
        "      #   o   #     #     # ",
        "#o#       g   #     g     # ",
        "  #       #   o     #     o ",
        "  ##  #   #   #######     # ",
        "      #       #     #     # ",
        " #   ###      #     o     # ",
        "###   #   #   ##    #     # ",
        " #       ##   #     #     # ",
        "          #   ##o##g##g##### ",
        "                            ",
        "o  g   #o##g###             ",
        "                            ",
    ];
    const STYLES: [(u8, &str); 7] =
        [(0, "fence"), (2, "rope"), (4, "hedge"), (6, "stone"), (8, "timber"), (11, "plaster"), (14, "crystal")];
    for (first, name) in STYLES {
        let mut b = Builder::new(0);
        b.ground(CORNER, &["mmmmmmmmmmmmmmmmmmmmmmmmmmmmmmmm"; 18]);
        if first >= 8 {
            b.ground((CORNER.0 + 16, CORNER.1 + 3), &["000000555555"; 11]);
        }
        b.walls((CORNER.0 + 2, CORNER.1 + 3), first, &PLAN);
        let area = [CORNER.0 * TILE, CORNER.1 * TILE, 32 * TILE, 18 * TILE];
        save(&picture(&b.map(), area), 3, &format!("wall_{name}.png"));
    }
}

/// Different walls that touch each other, across and to the back.
fn joined() {
    // A letter for every style, in the order of their names below.
    const PLAN: [&str; 12] = [
        "fffhhhsssrrrtttpppcccfff",
        "                        ",
        "f  h  s  r  t  p  c  h h",
        "f  h  s  r  t  p  c  h h",
        "h  s  r  t  p  c  f  f r",
        "h  s  r  t  p  c  f  f r",
        "",
        " t   t   p   p   c   h s",
        " t   t   p   p   c   h s",
        "ftf  thh sps rpr hch s s",
        " t   t   p   p   c   h s",
        " f   h   s   r   h   s f",
    ];
    let mut b = Builder::new(0);
    b.ground(CORNER, &["m".repeat(28).as_str(); 17]);
    for (letter, first) in [('f', 0), ('r', 2), ('h', 4), ('s', 6), ('t', 8), ('p', 11), ('c', 14)] {
        let rows = PLAN.map(|row| row.chars().map(|c| if c == letter { '#' } else { ' ' }).collect::<String>());
        b.walls((CORNER.0 + 2, CORNER.1 + 3), first, &rows.each_ref().map(String::as_str));
    }
    save(&picture(&b.map(), [CORNER.0 * TILE, CORNER.1 * TILE, 28 * TILE, 17 * TILE]), 3, "wall_joined.png");
}

/// A small isle with a house of two rooms, a garden, a pond, a path and a dock.
fn isle() {
    const GROUND: [&str; 26] = [
        "           mmmmm   mmmm           ",
        "       mmmmmmmmmmmmmmmmmmm        ",
        "     mmmmbbmmmmmmmmmmmmmmmmmm     ",
        "    m0000005555555mmmmmmmmmmmm    ",
        "   mm0000005555555mmmmmmmmmmmmm   ",
        "   mm0000005555555mmmmggggggmmm   ",
        "  mmm0XX0005555555mmmmggggggmmmm  ",
        "  mmm0XX0005555555mmmmggggggmmmm  ",
        "  mmm0000005555555mmmmmmmmmmmmmm  ",
        " mmmm0000005555555mmmmggggggmmmmm ",
        " mbbm0000005555555mmmmmmmmmmmmmmm ",
        " bbbmmmmpmmmmpmmmmmmmmmpmmmmmmmmm ",
        " bbbbmmmpppppppppppppppppmmmmmmmm ",
        " bbbbbmmmmmpppmmmmmmmmmmppmmmmmmm ",
        " bbbbmmmmmmpmmmmmmmmmmmmmppmmmmm  ",
        " mbbmmmmmmppmmssssmmmmmmmmpmmbbm  ",
        "  mmmmmmmppmss~~~sssmmmmmmppbbbm  ",
        "  mmmmmmmpmms~~~~~~~ssmmmmmppbbm  ",
        "   m####ppmms~~~DD~~~smmmmmmppmm  ",
        "   m####pmmm~~~DDDD~=====ppppmm   ",
        "    ####mmmm~~~~DD~~~~~mmmmmmm    ",
        "     mmmmmmmr~~~~~~~~sssmmmm      ",
        "       mmmmmrrr~~~~ssssmmmm       ",
        "         mmmmmrrsssssmmmm         ",
        "            mmmmmmmmmmm           ",
        "               mmmm               ",
    ];
    const HOUSE: [&str; 8] = [
        "##o##o##o##o#",
        "#     #     #",
        "#     #     #",
        "#     g     o",
        "#     #     #",
        "#     #     #",
        "#     #     #",
        "#o#g##o#g##o#",
    ];
    const GARDEN: [&str; 8] = [
        "##########",
        "#        #",
        "#        #",
        "#        g",
        "#        #",
        "#        #",
        "#        #",
        "###g######",
    ];
    const THINGS: [(Prop, u8, f32, f32); 33] = [
        (Prop::CloudTree, 0, 3.4, 4.8),
        (Prop::CloudTree, 7, 9.6, 2.9),
        (Prop::CloudTree, 4, 30.6, 7.4),
        (Prop::CloudTree, 2, 2.6, 13.6),
        (Prop::CloudTree, 1, 4.6, 16.4),
        (Prop::CloudTree, 5, 30.0, 16.8),
        (Prop::Bush, 1, 18.6, 3.6),
        (Prop::Bush, 4, 18.6, 11.4),
        (Prop::Bush, 10, 26.4, 22.0),
        (Prop::Bush, 0, 30.5, 12.0),
        (Prop::Lantern, 0, 10.6, 11.9),
        (Prop::Lantern, 0, 17.4, 14.0),
        (Prop::Lantern, 0, 24.2, 18.4),
        (Prop::Lantern, 0, 11.6, 16.2),
        (Prop::Cushion, 0, 8.8, 6.6),
        (Prop::Cushion, 1, 6.6, 8.6),
        (Prop::Cushion, 3, 15.4, 6.4),
        (Prop::Cushion, 2, 5.4, 19.4),
        (Prop::Cushion, 0, 7.0, 20.4),
        (Prop::Fire, 0, 6.6, 18.9),
        (Prop::Tuft, 0, 22.6, 6.0),
        (Prop::Tuft, 1, 24.6, 6.2),
        (Prop::Tuft, 2, 26.4, 5.9),
        (Prop::Tuft, 3, 23.6, 7.7),
        (Prop::Tuft, 0, 25.4, 7.8),
        (Prop::Tuft, 1, 27.2, 7.6),
        (Prop::Tuft, 2, 22.8, 9.7),
        (Prop::Tuft, 3, 25.0, 9.8),
        (Prop::Tuft, 1, 27.2, 9.7),
        (Prop::Rock, 0, 20.5, 24.0),
        (Prop::Rock, 1, 11.0, 22.4),
        (Prop::Bush, 6, 13.2, 14.9),
        (Prop::Tuft, 2, 20.6, 16.0),
    ];
    for (climate, house, garden, name) in [(0, 11, 0, "golden"), (1, 8, 4, "lilac"), (2, 14, 6, "frosty")] {
        let (x, y) = (31, 21);
        let mut b = Builder::new(climate);
        b.ground((24, 18), &[" ".repeat(48).as_str(); 36]);
        b.ground((x, y), &GROUND);
        b.door(x + 27, y + 19);
        b.walls((x + 5, y + 3), house, &HOUSE);
        b.walls((x + 20, y + 3), garden, &GARDEN);
        for (kind, look, tx, ty) in THINGS {
            b.put(kind, look, x as f32 + tx, y as f32 + ty);
        }
        let area = [x * TILE - 24, y * TILE - 50, 34 * TILE + 48, 26 * TILE + 120];
        save(&picture(&b.map(), area), 3, &format!("isle_{name}.png"));
    }
}

fn main() {
    for what in std::env::args().skip(1) {
        match what.as_str() {
            "grounds" => grounds(),
            "walls" => walls(),
            "joined" => joined(),
            "isle" => isle(),
            other => eprintln!("unknown preview: {other}"),
        }
    }
}
