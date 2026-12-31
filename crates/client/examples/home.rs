//! Sheets of the furniture, to look at without a browser:
//!   cargo run --release -p pup-client --example home

use pup_client::art_decor::{self, Moving};
use pup_client::art_fish;
use pup_client::art_props::{self, Sprite};
use pup_client::art_pup::{self, FEET, Frame};
use pup_client::canvas::{Canvas, LIT, OPAQUE, mix, shade};
use pup_shared::fish;
use pup_shared::look::{Look, Slot, presets};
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

#[derive(Clone, Copy, PartialEq)]
enum Ground {
    Golden,
    Frosty,
    /// Boards with a wall behind them, at night.
    Room,
}

/// The colours of the real ground, in the layers it is painted with.
fn lay(c: &mut Canvas, ground: Ground, from: i32, to: i32) {
    const GOLDEN: [u32; 5] = [0xB55C76, 0xC66C7E, 0xD67E86, 0xE39390, 0xEFAC9C];
    const FROSTY: [u32; 5] = [0x36457A, 0x41548A, 0x4E6599, 0x5E78A8, 0x7590BA];
    const BOARDS: [u32; 4] = [0xDB9C72, 0xE8AF82, 0xF2C296, 0xCD8B69];
    let tones = if ground == Ground::Frosty { FROSTY } else { GOLDEN };
    for y in from..to {
        for x in 0..c.w {
            let color = if ground == Ground::Room {
                let joint = y % 8 == 7 || (x + y / 8 * 23) % 48 == 0;
                if joint { 0xB07258 } else { BOARDS[hash((x + y / 8 * 23) / 48, y / 8, 9) as usize % 4] }
            } else {
                let layer = |y: i32| {
                    let y = y + [0, 2, 1, 4, 0, 3, 1, 5, 2, 0, 3][hash(x, 0, 55) as usize % 11];
                    let v = noise(x, y, 54, 57) * 0.55 + noise(x, y, 21, 58) * 0.3 + noise(x, y, 8, 59) * 0.15;
                    1 + (v > 0.45) as usize + (v > 0.6) as usize
                };
                let color = tones[layer(y)];
                if layer(y - 1) > layer(y) { shade(color, 87) } else { color }
            };
            c.set(x, y, color);
        }
    }
}

fn shadow(c: &mut Canvas, x: i32, y: i32, half: i32) {
    let ry = (half as f32 * 0.38).max(2.0);
    for dy in -(ry as i32)..=ry as i32 {
        for dx in -half..=half {
            let d = (dx * dx) as f32 / (half * half) as f32 + (dy * dy) as f32 / (ry * ry);
            if d <= 1.0 {
                c.blend(x + dx, y + dy, 0x2C1650, 84);
            }
        }
    }
}

/// Something in a picture: its place, and how it looks.
#[derive(Clone, Copy)]
enum Cast {
    Thing { kind: Prop, look: usize, flip: bool, fish: Option<u16> },
    Pup { breed: usize, dir: Dir, sits: bool, lift: i32 },
}

fn dressed(breed: usize) -> Look {
    let mut look = presets()[breed % presets().len()].1;
    let row = |n: usize| (hash(breed as i32, n as i32, 7) % 9) as u8;
    look.put_on(Slot::Hat, if breed % 3 == 0 { row(1) } else { 0 });
    look.put_on(Slot::Body, row(2));
    look.put_on(Slot::Neck, row(3) % 5);
    look
}

fn draw_cast(c: &mut Canvas, (x, y): (i32, i32), cast: &Cast, clock: u32) {
    match *cast {
        Cast::Thing { kind, look, flip, fish } => {
            let s: Sprite = art_props::draw(kind, look);
            if s.shadow > 0 {
                shadow(c, x + s.shadow / 5, y - 1, s.shadow);
            }
            let foot = if flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
            c.draw(&s.art, x - foot, y - s.foot.1, flip);
            let fish = fish.map(|id| art_fish::draw(&fish::species_of(0)[id as usize], id));
            art_decor::draw_moving(c, kind, look, &Moving { foot: (x, y), flip, clock, fish: fish.as_ref() });
        }
        Cast::Pup { breed, dir, sits, lift } => {
            if !sits {
                shadow(c, x, y, 8);
            }
            let art = art_pup::draw(&dressed(breed), dir, if sits { Frame::Sit } else { Frame::Stand }, false);
            c.draw(&art, x - FEET.0, y - FEET.1 - lift, false);
        }
    }
}

const fn thing(kind: Prop, look: usize) -> Cast {
    Cast::Thing { kind, look, flip: false, fish: None }
}

const fn turned(kind: Prop, look: usize) -> Cast {
    Cast::Thing { kind, look, flip: true, fish: None }
}

const fn showing(kind: Prop, look: usize, fish: u16) -> Cast {
    Cast::Thing { kind, look, flip: false, fish: Some(fish) }
}

const fn pup(breed: usize, dir: Dir) -> Cast {
    Cast::Pup { breed, dir, sits: false, lift: 0 }
}

/// The pup that sits on a thing, and where its feet are from those of the thing.
fn sitter(kind: Prop, breed: usize, dir: Dir) -> Option<(i32, Cast)> {
    let seat = kind.seat()?;
    Some((-seat.up, Cast::Pup { breed, dir, sits: true, lift: seat.lift }))
}

/// Whoever sits on a thing is drawn after it, though its feet are behind.
fn in_front(cast: &Cast) -> i32 {
    if matches!(cast, Cast::Pup { sits: true, .. }) { 8 } else { 0 }
}

/// Groups of things in rows on one kind of ground. The width of a group is
/// what its members need.
fn rows(ground: Ground, groups: &[Vec<(i32, i32, Cast)>], clock: u32) -> Canvas {
    const WIDE: i32 = 500;
    let mut placed = Vec::new();
    let (mut x, mut y, mut line, mut tall) = (6, 6, Vec::new(), 0);
    for group in groups {
        let mut area = (0, 0, 0, 0);
        for (dx, dy, cast) in group {
            let (left, up, right, down) = match cast {
                Cast::Thing { kind, look, flip, .. } => {
                    let s = art_props::draw(*kind, *look);
                    let foot = if *flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
                    (foot, s.foot.1, s.art.w - foot, s.art.h - s.foot.1)
                }
                Cast::Pup { lift, .. } => (14, 34 + lift, 14, 4),
            };
            area = (area.0.max(left - dx), area.1.max(up - dy), area.2.max(right + dx), area.3.max(down + dy));
        }
        if x + area.0 + area.2 > WIDE - 6 {
            placed.extend(line.drain(..).map(|(x, group): (i32, _)| (x, y + tall, group)));
            (x, y, tall) = (6, y + tall + 10, 0);
        }
        line.push((x + area.0, group));
        x += area.0 + area.2 + 6;
        tall = tall.max(area.1);
    }
    placed.extend(line.drain(..).map(|(x, group)| (x, y + tall, group)));
    let mut c = Canvas::new(WIDE, y + tall + 12);
    let high = c.h;
    lay(&mut c, ground, 0, high);
    for (x, y, group) in placed {
        let mut group = group.clone();
        group.sort_by_key(|(_, dy, cast)| dy + in_front(cast));
        for (dx, dy, cast) in &group {
            draw_cast(&mut c, (x + dx, y + dy), cast, clock);
        }
    }
    c
}

fn below(a: &Canvas, b: &Canvas) -> Canvas {
    let mut c = Canvas::new(a.w.max(b.w), a.h + b.h);
    c.px.fill(OPAQUE);
    c.draw(a, 0, 0, false);
    c.draw(b, 0, a.h, false);
    c
}

/// Every look of these kinds, with a pup beside it, and one that sits on it.
fn sheet(name: &str, kinds: &[Prop]) {
    let mut groups = Vec::new();
    let mut breed = 0;
    for &kind in kinds {
        for look in 0..art_props::looks(kind) {
            let s = art_props::draw(kind, look);
            let fish = some_fish(kind, look);
            let it = |fish| Cast::Thing { kind, look, flip: false, fish };
            breed += 1;
            let mut group = vec![(0, 0, it(None))];
            if kind.seat().is_none() || look == 0 {
                group.push((s.art.w - s.foot.0 + 12, 0, pup(breed, Dir::Down)));
            }
            groups.push(group);
            if let Some((dy, cast)) = sitter(kind, breed + 5, Dir::Down) {
                groups.push(vec![(0, 0, it(None)), (0, dy, cast)]);
            }
            if fish.is_some() {
                groups.push(vec![(0, 0, it(fish))]);
            }
        }
    }
    save(&below(&rows(Ground::Golden, &groups, 4_000), &rows(Ground::Frosty, &groups, 4_000)), 3, name);
}

fn some_fish(kind: Prop, look: usize) -> Option<u16> {
    pup_shared::isle::shows_fish(kind).then_some([42, 28, 66][look % 3])
}

/// Every picture by itself, as the buttons show it: nothing moves on it.
fn stills() {
    let mut art = Vec::new();
    for kind in KINDS {
        art.extend((0..art_props::looks(kind)).map(|look| art_props::draw(kind, look).art));
    }
    let mut c = Canvas::new(500, 440);
    lay(&mut c, Ground::Golden, 0, 440);
    let (mut x, mut y, mut tall) = (4, 4, 0);
    for one in &art {
        if x + one.w > 496 {
            (x, y, tall) = (4, y + tall + 4, 0);
        }
        c.draw(one, x, y, false);
        x += one.w + 4;
        tall = tall.max(one.h);
    }
    save(&c, 3, "home_still.png");
}

const KINDS: [Prop; 16] = [
    Prop::Stool,
    Prop::Table,
    Prop::Rug,
    Prop::Armchair,
    Prop::Bed,
    Prop::Shelf,
    Prop::Stove,
    Prop::Bath,
    Prop::Clock,
    Prop::Piano,
    Prop::Tank,
    Prop::Trophy,
    Prop::Lamp,
    Prop::Candles,
    Prop::Garland,
    Prop::Fireplace,
];

/// Things that move at four moments, and turned round.
fn moments() {
    let kinds = [
        Prop::Table,
        Prop::Shelf,
        Prop::Stove,
        Prop::Bath,
        Prop::Clock,
        Prop::Piano,
        Prop::Tank,
        Prop::Trophy,
        Prop::Lamp,
        Prop::Candles,
        Prop::Garland,
        Prop::Fireplace,
    ];
    let mut sheet = Canvas::new(1, 1);
    for (n, clock) in [600, 11_050, 16_400, 37_300].into_iter().enumerate() {
        let mut groups = Vec::new();
        for kind in kinds {
            for look in 0..art_props::looks(kind) {
                groups.push(vec![(0, 0, Cast::Thing { kind, look, flip: n == 3, fish: some_fish(kind, look) })]);
            }
        }
        let part = rows(if n % 2 == 0 { Ground::Golden } else { Ground::Frosty }, &groups, clock);
        sheet = if n == 0 { part } else { below(&sheet, &part) };
    }
    save(&sheet, 3, "home_moving.png");
}

/// Fish of every shape in every tank and on both boards.
fn aquarium() {
    let groups: Vec<_> = [0u16, 5, 9, 16, 26, 43, 48, 61, 120, 210, 305, 330, 414, 512, 640, 777]
        .into_iter()
        .filter(|id| (*id as usize) < fish::species_of(0).len())
        .enumerate()
        .flat_map(|(n, id)| {
            let kinds = [(Prop::Tank, 0), (Prop::Tank, 1), (Prop::Tank, 2), (Prop::Trophy, 0), (Prop::Trophy, 1)];
            let (kind, look) = kinds[n % 5];
            let next = kinds[(n + 3) % 5];
            [vec![(0, 0, showing(kind, look, id))], vec![(0, 0, showing(next.0, next.1, id))]]
        })
        .collect();
    save(&rows(Ground::Golden, &groups, 21_000), 3, "home_fish.png");
}

/// What a lamp does in the dark, much simpler than in the game.
fn at_night(c: &mut Canvas, lamps: &[(i32, i32, bool, Prop, usize)]) {
    let lights: Vec<_> = lamps
        .iter()
        .filter_map(|&(x, y, flip, kind, look)| {
            let g = art_decor::glow(kind, look)?;
            Some((x + if flip { -g.at.0 } else { g.at.0 }, y - g.at.1, g.radius, g.color))
        })
        .collect();
    for y in 0..c.h {
        for x in 0..c.w {
            let p = c.get(x, y);
            if p >> 24 == LIT >> 24 {
                continue;
            }
            let mut light = [92, 98, 168];
            for (lx, ly, radius, color) in &lights {
                let (dx, dy) = ((x - lx) as f32, (y - ly) as f32 * 1.25);
                let near = (1.0 - (dx * dx + dy * dy).sqrt() / *radius as f32).max(0.0);
                for n in 0..3 {
                    light[n] += (color[n] as f32 * near * near) as i32;
                }
            }
            c.set(x, y, pup_client::light::lit_by(p & 0xFF_FFFF, light));
        }
    }
}

/// Places as somebody would furnish them.
fn scene(name: &str, ground: Ground, night: bool, cast: &[(i32, i32, Cast)]) {
    let mut c = Canvas::new(320, 200);
    lay(&mut c, ground, 0, 200);
    if ground == Ground::Room {
        for y in 0..44 {
            for x in 0..320 {
                let stripe = x / 10 % 2 == 0;
                c.set(
                    x,
                    y,
                    if y > 39 { 0x9C5A50 } else { mix(if stripe { 0xF3DFF9 } else { 0xE6C6EC }, 0xCDB0EA, y * 3) },
                );
            }
        }
    }
    let mut cast: Vec<_> = cast.to_vec();
    cast.sort_by_key(|(_, y, it)| (!matches!(it, Cast::Thing { kind: Prop::Rug, .. }), y + in_front(it)));
    for (x, y, it) in &cast {
        draw_cast(&mut c, (*x, *y), it, 14_300);
    }
    if night {
        let lamps: Vec<_> = cast
            .iter()
            .filter_map(|(x, y, it)| match it {
                Cast::Thing { kind, look, flip, .. } => Some((*x, *y, *flip, *kind, *look)),
                Cast::Pup { .. } => None,
            })
            .collect();
        at_night(&mut c, &lamps);
    }
    save(&c, 4, name);
}

/// How long the moving part of everything takes in one frame.
fn cost() {
    let mut frame = Canvas::new(400, 240);
    for kind in KINDS {
        for look in 0..art_props::looks(kind) {
            let fish = some_fish(kind, look).map(|id| art_fish::draw(&fish::species_of(0)[id as usize], id));
            let start = std::time::Instant::now();
            for clock in 0..2000 {
                let it = Moving { foot: (200, 160), flip: false, clock: clock * 16, fish: fish.as_ref() };
                art_decor::draw_moving(&mut frame, kind, look, &it);
            }
            println!("{kind:?} {look}: {:.1} µs", start.elapsed().as_secs_f64() * 1e6 / 2000.0);
        }
    }
}

fn on(kind: Prop, x: i32, y: i32, breed: usize, dir: Dir) -> (i32, i32, Cast) {
    let (dy, cast) = sitter(kind, breed, dir).unwrap();
    (x, y + dy, cast)
}

fn scenes() {
    let living = [
        (160, 104, thing(Prop::Rug, 0)),
        (160, 66, thing(Prop::Fireplace, 0)),
        (100, 104, thing(Prop::Armchair, 0)),
        on(Prop::Armchair, 100, 104, 3, Dir::Down),
        (222, 106, turned(Prop::Armchair, 2)),
        on(Prop::Armchair, 222, 106, 5, Dir::Down),
        (160, 136, thing(Prop::Table, 1)),
        (54, 62, thing(Prop::Shelf, 0)),
        (260, 60, thing(Prop::Clock, 0)),
        (292, 74, thing(Prop::Lamp, 0)),
        (120, 178, thing(Prop::Stool, 2)),
        (28, 118, showing(Prop::Tank, 0, 43)),
        (190, 160, pup(8, Dir::Up)),
        (90, 62, thing(Prop::Stool, 0)),
        (300, 160, thing(Prop::Candles, 0)),
        (60, 172, thing(Prop::Table, 0)),
        (30, 172, thing(Prop::Stool, 3)),
        on(Prop::Stool, 30, 172, 1, Dir::Right),
        (250, 178, showing(Prop::Trophy, 0, 28)),
    ];
    scene("home_scene_living.png", Ground::Room, false, &living);
    scene("home_scene_living_night.png", Ground::Room, true, &living);
    let bedroom = [
        (76, 137, thing(Prop::Rug, 3)),
        (70, 104, thing(Prop::Bed, 2)),
        on(Prop::Bed, 70, 104, 12, Dir::Down),
        (160, 96, thing(Prop::Bed, 1)),
        on(Prop::Bed, 160, 96, 6, Dir::Down),
        (250, 98, thing(Prop::Bath, 0)),
        on(Prop::Bath, 250, 98, 2, Dir::Down),
        (24, 78, thing(Prop::Lamp, 1)),
        (116, 76, thing(Prop::Clock, 1)),
        (206, 66, thing(Prop::Shelf, 1)),
        (300, 62, thing(Prop::Lamp, 2)),
        (36, 194, thing(Prop::Piano, 0)),
        (84, 190, thing(Prop::Stool, 1)),
        (170, 170, showing(Prop::Tank, 1, 28)),
        (250, 176, thing(Prop::Bed, 0)),
        (296, 176, thing(Prop::Candles, 2)),
        (124, 130, pup(9, Dir::Right)),
    ];
    scene("home_scene_bedroom.png", Ground::Room, false, &bedroom);
    scene("home_scene_bedroom_night.png", Ground::Room, true, &bedroom);
    let party = [
        (60, 60, thing(Prop::Garland, 0)),
        (108, 60, thing(Prop::Garland, 0)),
        (156, 60, thing(Prop::Garland, 1)),
        (204, 60, thing(Prop::Garland, 2)),
        (252, 60, thing(Prop::Garland, 2)),
        (90, 160, thing(Prop::Rug, 5)),
        (90, 120, thing(Prop::Table, 0)),
        (56, 124, thing(Prop::Stool, 1)),
        on(Prop::Stool, 56, 124, 0, Dir::Right),
        (124, 124, thing(Prop::Stool, 0)),
        on(Prop::Stool, 124, 124, 10, Dir::Left),
        (180, 116, thing(Prop::Piano, 1)),
        (170, 126, pup(12, Dir::Up)),
        (250, 120, thing(Prop::Armchair, 1)),
        on(Prop::Armchair, 250, 120, 4, Dir::Down),
        (290, 110, thing(Prop::Lamp, 3)),
        (200, 176, thing(Prop::Rug, 2)),
        (270, 176, thing(Prop::Bath, 1)),
        on(Prop::Bath, 270, 176, 6, Dir::Down),
        (40, 180, thing(Prop::Candles, 1)),
        (120, 180, pup(2, Dir::Down)),
        (24, 90, thing(Prop::Stove, 0)),
    ];
    scene("home_scene_golden.png", Ground::Golden, false, &party);
    scene("home_scene_golden_night.png", Ground::Golden, true, &party);
    let frost = [
        (70, 100, thing(Prop::Fireplace, 1)),
        (70, 150, thing(Prop::Rug, 4)),
        (36, 130, thing(Prop::Armchair, 3)),
        on(Prop::Armchair, 36, 130, 7, Dir::Down),
        (160, 110, thing(Prop::Bed, 3)),
        on(Prop::Bed, 160, 110, 11, Dir::Down),
        (240, 90, thing(Prop::Stove, 1)),
        (280, 100, thing(Prop::Table, 2)),
        (280, 110, pup(1, Dir::Up)),
        (214, 170, showing(Prop::Tank, 2, 9)),
        (270, 176, showing(Prop::Trophy, 1, 43)),
        (150, 176, thing(Prop::Rug, 1)),
        (150, 165, pup(3, Dir::Left)),
        (108, 90, turned(Prop::Lamp, 0)),
        (36, 192, thing(Prop::Garland, 1)),
        (84, 192, thing(Prop::Garland, 1)),
    ];
    scene("home_scene_frosty.png", Ground::Frosty, false, &frost);
    scene("home_scene_frosty_night.png", Ground::Frosty, true, &frost);
}

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let on = |name: &str| wanted.is_empty() || wanted.iter().any(|w| w == name);
    for (name, kinds) in [
        ("stools", [Prop::Stool, Prop::Armchair].as_slice()),
        ("beds", &[Prop::Bed, Prop::Bath]),
        ("tables", &[Prop::Table, Prop::Shelf, Prop::Stove, Prop::Clock, Prop::Piano]),
        ("rugs", &[Prop::Rug]),
        ("lights", &[Prop::Lamp, Prop::Candles, Prop::Garland, Prop::Fireplace]),
        ("tanks", &[Prop::Tank, Prop::Trophy]),
    ] {
        if on(name) {
            sheet(&format!("home_{name}.png"), kinds);
        }
    }
    if wanted.iter().any(|w| w == "cost") {
        cost();
    }
    if on("still") {
        stills();
    }
    if on("moving") {
        moments();
    }
    if on("fish") {
        aquarium();
    }
    if on("scenes") {
        scenes();
    }
}
