//! Renders the game's art to PNG files without a browser:
//!   cargo run --release -p pup-client --example preview -- fish pups

use pup_client::art_fish;
use pup_client::art_pup::{self, Frame};
use pup_client::art_toys::{self, Moment};
use pup_client::canvas::{Canvas, OPAQUE, mix};
use pup_client::dice;
use pup_client::scene::{LineView, PupView, Scene, ToyView, View};
use pup_shared::fish;
use pup_shared::proto::Dir;
use pup_shared::map::CAST_RANGE;
use pup_shared::look::{Look, PARTS, SLOTS, Slot, items, presets};
use pup_shared::rng::Rng;
use pup_shared::together::DEEDS;
use pup_shared::toys::{self, State, TOYS};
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

/// Like `Canvas::draw`, but respects half transparent pixels.
fn draw_soft(to: &mut Canvas, src: &Canvas, x: i32, y: i32) {
    for sy in 0..src.h {
        for sx in 0..src.w {
            let p = src.get(sx, sy);
            to.blend(x + sx, y + sy, p & 0xFF_FFFF, (p >> 24) as i32 * 256 / 255);
        }
    }
}

fn filled(w: i32, h: i32, color: u32) -> Canvas {
    let mut c = Canvas::new(w, h);
    c.px.fill(OPAQUE | color);
    c
}

fn fish_sheet() {
    // One picture for every chapter of the book.
    for (chapter, fish) in fish::species_of(0).chunks(fish::CHAPTER).enumerate() {
        let (cols, cell_w, cell_h) = (10, art_fish::W + 2, art_fish::H + 2);
        let mut sheet = filled(cols * cell_w, 10 * cell_h, 0x2B6377);
        for (i, s) in fish.iter().enumerate() {
            let (cx, cy) = (i as i32 % cols * cell_w, i as i32 / cols * cell_h);
            if (cx / cell_w + cy / cell_h) % 2 == 1 {
                sheet.rect(cx, cy, cell_w, cell_h, mix(0x2B6377, 0x1D4A60, 110));
            }
            let id = (chapter * fish::CHAPTER + i) as u16;
            draw_soft(&mut sheet, &art_fish::draw(s, id), cx + 1, cy + 1);
        }
        save(&sheet, 3, &format!("fish{}.png", chapter + 1));
    }
}

/// Puts pups on a chequered lawn, `cols` in a row.
fn lawn(cols: i32, pups: &[(Look, Dir, Frame)], name: &str) {
    let (w, h) = (art_pup::W, art_pup::H - 2);
    let rows = (pups.len() as i32 + cols - 1) / cols;
    let mut sheet = filled(cols * w, rows * h, 0x6FA05A);
    for (n, (look, dir, frame)) in pups.iter().enumerate() {
        let (col, row) = (n as i32 % cols, n as i32 / cols);
        if (col + row) % 2 == 1 {
            sheet.rect(col * w, row * h, w, h, 0x659655);
        }
        sheet.draw(&art_pup::draw(look, *dir, *frame, false), col * w, row * h - 1, false);
    }
    save(&sheet, 4, name);
}

/// What the creator's dice does, plus some clothes.
fn random_look(rng: &mut Rng) -> Look {
    let mut look = Look::default();
    dice::roll(&mut look, rng);
    for slot in SLOTS {
        if rng.one_in(3) {
            look.put_on(slot, rng.below(items(slot).len() as u32) as u8);
        }
    }
    look
}

fn pup_sheets() {
    let all = [Dir::Down, Dir::Right, Dir::Up];
    let breeds = |dir| presets().iter().map(move |(_, look)| (*look, dir, Frame::Stand));
    let mut sheet: Vec<_> = all.into_iter().flat_map(breeds).collect();
    sheet.extend(presets().iter().map(|(_, look)| (*look, Dir::Down, Frame::Sit)));
    lawn(14, &sheet, "presets.png");

    // Every style of every part, from three sides.
    let base = presets()[8].1;
    let mut parts = Vec::new();
    for dir in all {
        for (part, count) in [(1, 10), (5, 10), (6, 8), (7, 11), (2, 6), (3, 8)] {
            for style in 0..count {
                let mut look = base;
                look.colors[7] = 0xE8743A;
                look.colors[8] = 0xF7D35E;
                look.colors[9] = 0x6A5BC0;
                look.colors[1] = 0x46435A;
                look.colors[0] = 0x8A8FA8;
                look.parts[part] = style;
                parts.push((look, dir, Frame::Stand));
            }
        }
    }
    lawn(18, &parts, "parts.png");

    let mut clothes = Vec::new();
    for slot in &SLOTS[..4] {
        for row in 1..items(*slot).len() as u8 {
            for dir in all {
                let mut look = presets()[(row as usize * 3 + *slot as usize) % 12].1;
                look.put_on(*slot, row);
                clothes.push((look, dir, Frame::Stand));
            }
        }
    }
    lawn(18, &clothes, "clothes.png");

    let mut rng = Rng::new(20);
    let mut custom: Vec<_> = (0..42)
        .map(|n| (random_look(&mut rng), if n % 7 == 5 { Dir::Right } else { Dir::Down }, if n % 5 == 4 { Frame::Sit } else { Frame::Stand }))
        .collect();
    // A hand-drawn heart as the pup's own mark.
    const HEART: [u8; 25] = [0, 4, 0, 4, 0, 4, 13, 4, 4, 4, 4, 4, 4, 4, 4, 0, 4, 4, 4, 0, 0, 0, 4, 0, 0];
    for (n, look) in custom.iter_mut().enumerate().filter(|(n, _)| n % 6 == 0) {
        look.0.mark = HEART;
        look.0.parts[10] = (n % 4) as u8;
    }
    lawn(14, &custom, "custom.png");
    // Every muzzle with the mouth open.
    let mut talk = Vec::new();
    for dir in [Dir::Down, Dir::Right] {
        for muzzle in 0..PARTS[2].styles.len() as u8 {
            let mut look = presets()[(muzzle % 6) as usize].1;
            look.parts[2] = muzzle;
            talk.push((look, dir, Frame::Stand));
            talk.push((look, dir, Frame::Talk));
        }
    }
    lawn(PARTS[2].styles.len() as i32 * 2, &talk, "talk.png");
}

/// Position, breed, hat, clothes, neckwear and rod, direction, sitting, line.
type Cast = (i32, i32, [u8; 5], Dir, bool, Option<(i32, i32)>);

fn dressed([breed, hat, clothes, neck, rod]: [u8; 5]) -> Look {
    let all = presets();
    let mut look = all[breed as usize % all.len()].1;
    look.put_on(Slot::Hat, hat);
    look.put_on(Slot::Body, clothes);
    look.put_on(Slot::Neck, neck);
    look.put_on(Slot::Rod, rod);
    look
}

fn shot(scene: &mut Scene, name: &str, centre: (i32, i32), hour: f32, rain: f32, cast: &[Cast]) {
    shot_with(scene, name, centre, hour, rain, cast, &[]);
}

/// A toy in the middle of being used.
fn used(kind: u8) -> State {
    let mut state = State::new(kind).unwrap();
    if let State::Table(t) = &mut state {
        for (a, b) in [(52, 36), (12, 28), (62, 45), (1, 18), (61, 34), (5, 26)] {
            // Columns for one game, squares for the other.
            assert!(if kind == toys::FOUR { t.board.play((a + b) % 7, 0, 0) } else { t.board.play(a, b, 0) });
        }
    }
    state
}

fn toy(kind: u8, (x, y): (i32, i32)) -> ToyView {
    let state = used(kind);
    let now = Moment { clock: 41_300, age: 9.0, turned: 0.7 };
    let music = kind == toys::BOOMBOX;
    ToyView { x, y, art: art_toys::draw(&state, now), lift: 0, shadow: 14, music }
}

fn toy_sheet() {
    let (w, h) = (art_toys::W, art_toys::H);
    let mut sheet = filled(TOYS.len() as i32 * w, h * 2, 0x6FA05A);
    for kind in 0..TOYS.len() as u8 {
        for (row, age) in [(0, 9.0), (1, 0.2)] {
            let now = Moment { clock: 460 * 90 + row as u32 * 200, age, turned: row as f32 * 1.4 };
            sheet.draw(&art_toys::draw(&used(kind), now), kind as i32 * w, row * h, false);
        }
    }
    save(&sheet, 6, "toys.png");
}

#[allow(clippy::too_many_arguments)]
fn shot_with(
    scene: &mut Scene, name: &str, centre: (i32, i32), hour: f32, rain: f32, cast: &[Cast], toys: &[ToyView],
) {
    let art: Vec<Canvas> = cast
        .iter()
        .map(|c| {
            let frame = if c.4 { Frame::Sit } else { Frame::Stand };
            art_pup::draw(&dressed(c.2), c.3, frame, false)
        })
        .collect();
    let pups: Vec<PupView> = cast
        .iter()
        .zip(&art)
        .map(|(c, art)| PupView {
            x: c.0,
            y: c.1,
            front: c.1,
            lift: 0,
            asks: None,
            caged: false,
            art,
            sitting: c.4,
            emote: None,
            prize: None,
            exhaling: false,
            between: None,
            line: c.5.map(|(dx, dy)| {
                assert!(dx * dx + dy * dy <= CAST_RANGE * CAST_RANGE);
                let colors = dressed(c.2).dye(Slot::Rod);
                LineView { bobber: (c.0 + dx, c.1 + dy), colors, biting: false, age: 30.0 }
            }),
        })
        .collect();
    // The night of a nearly full moon; without the whale unless asked for.
    let now_ms = 1_795_400_000_000 / 540_000 * 540_000 + if name.starts_with("whale") { 62_000 } else { 300_000 };
    let me = cast.first().map(|c| (c.0, c.1));
    let whale = Scene::whale_at(now_ms).map(|w| (w.0, w.1 + 50));
    let centre = whale.unwrap_or(centre);
    let corner = scene.corner((centre.0 as f32, centre.1 as f32));
    let view = View { corner: (corner.0 as i32, corner.1 as i32), clock: 41_300, now_ms, minute: hour * 60.0, rain, me, mark: None, deeds: Vec::new(), holds: Vec::new() };
    scene.render(&view, &pups, toys);
    save(&scene.frame, 3, name);
}

/// Every prop in every look, on the ground it stands on.
fn props() {
    use pup_client::art_props::{draw, lily, looks, reeds};
    use pup_shared::map::Prop;
    let kinds = [
        Prop::CloudTree, Prop::Bush, Prop::Willow, Prop::Mushroom, Prop::Spiral, Prop::Tuft, Prop::Rock,
        Prop::Lantern, Prop::Sign, Prop::Cushion, Prop::MoonBench, Prop::Fire, Prop::PaperBoat, Prop::Crystal,
        Prop::BoneTree, Prop::Watcher, Prop::Rib, Prop::Skull, Prop::Door, Prop::Stairs, Prop::MoonTree,
        Prop::Sleeper, Prop::Islet,
    ];
    let mut art: Vec<Canvas> =
        kinds.iter().flat_map(|&kind| (0..looks(kind)).map(move |look| draw(kind, look).art)).collect();
    art.extend((0..4).map(|v| reeds(v).art));
    art.extend((0..8).map(lily));
    art.push(pup_client::art_props::whale());
    let mut sheet = Canvas::new(900, 1400);
    sheet.rect(0, 0, 900, 1400, 0xD67E86);
    let (mut x, mut y, mut tall) = (4, 4, 0);
    for a in &art {
        if x + a.w > 896 {
            (x, y, tall) = (4, y + tall + 6, 0);
        }
        sheet.draw(a, x, y, false);
        x += a.w + 4;
        tall = tall.max(a.h);
    }
    let mut cut = Canvas::new(900, y + tall + 4);
    cut.draw(&sheet, 0, 0, false);
    save(&cut, 2, "props.png");
}

fn scenes() {
    let mut scene = Scene::new(480, 270);
    let (sx, sy) = scene.place.map.spawn;
    // The top of the south dock.
    let dock = (0..sy).step_by(4).find(|&y| y > 480 && scene.place.map.walkable(sx, y)).unwrap();
    let pair: [Cast; 4] = [
        (sx - 40, dock + 10, [0, 1, 0, 2, 0], Dir::Up, true, Some((-20, -64))),
        (sx + 8, dock + 8, [2, 9, 2, 0, 1], Dir::Up, true, Some((10, -58))),
        (sx + 56, dock + 12, [5, 0, 0, 3, 2], Dir::Right, true, Some((66, 6))),
        (sx - 6, dock + 70, [12, 8, 0, 0, 0], Dir::Down, false, None),
    ];
    shot(&mut scene, "dock_day.png", (sx, dock + 10), 11.0, 0.0, &pair);
    shot(&mut scene, "dock_dusk.png", (sx, dock + 10), 18.6, 0.0, &pair);
    shot(&mut scene, "dock_night.png", (sx, dock + 10), 23.0, 0.0, &pair);
    shot(&mut scene, "dock_rain.png", (sx, dock + 10), 13.0, 1.0, &pair);

    let camp = (63 * 16 + 8, 62 * 16);
    let circle: [Cast; 4] = [
        (camp.0 - 34, camp.1 - 2, [3, 3, 7, 0, 0], Dir::Right, true, None),
        (camp.0 + 34, camp.1 - 2, [6, 0, 3, 0, 0], Dir::Left, true, None),
        (camp.0 - 6, camp.1 - 27, [13, 0, 0, 3, 0], Dir::Down, true, None),
        (camp.0 + 8, camp.1 + 22, [10, 11, 0, 0, 0], Dir::Up, true, None),
    ];
    shot(&mut scene, "campfire_day.png", (camp.0 - 30, camp.1 - 12), 10.5, 0.0, &circle);
    shot(&mut scene, "campfire_night.png", (camp.0, camp.1 - 12), 22.0, 0.0, &circle);

    // An evening with toys on the meadow by the fire.
    let (px, py) = (camp.0 - 96, camp.1 + 36);
    let table = |x: i32, y: i32, a: [u8; 5], b: [u8; 5]| -> [Cast; 2] {
        let (dx, dy) = toys::SEAT;
        [(x - dx, y + dy, a, Dir::Right, true, None), (x + dx, y + dy, b, Dir::Left, true, None)]
    };
    let mut players = table(px, py, [0, 1, 5, 0, 0], [5, 9, 2, 0, 0]).to_vec();
    players.extend(table(px + 98, py + 26, [3, 0, 7, 0, 0], [12, 5, 0, 6, 0]));
    players.push((px + 34, py - 40, [2, 10, 0, 0, 0], Dir::Down, false, None));
    players.push((px + 74, py - 26, [9, 0, 0, 3, 0], Dir::Left, false, None));
    let out = [
        toy(toys::CHESS, (px, py)),
        toy(toys::FOUR, (px + 98, py + 26)),
        toy(toys::BOOMBOX, (px + 2, py - 48)),
        toy(toys::BALL, (px + 54, py - 30)),
        toy(toys::DICE, (px + 44, py + 34)),
    ];
    let middle = (px + 40, py - 6);
    shot_with(&mut scene, "toys_day.png", middle, 13.0, 0.0, &players, &out);
    shot_with(&mut scene, "toys_night.png", middle, 21.6, 0.0, &players, &out);

    // The far end of the boardwalk.
    let west = (0..500).rev().find(|&x| scene.place.map.walkable(x, 34 * 16 + 14)).unwrap();
    let reeds: [Cast; 2] = [
        (west - 8, 34 * 16 + 12, [7, 0, 0, 2, 1], Dir::Up, true, Some((44, -40))),
        (west - 46, 35 * 16 + 12, [8, 12, 0, 0, 2], Dir::Down, true, Some((6, 44))),
    ];
    shot(&mut scene, "reeds_dawn.png", (west - 10, 35 * 16), 6.3, 0.0, &reeds);
    shot(&mut scene, "beams_morning.png", (34 * 16, 35 * 16), 7.5, 0.0, &[]);
    shot(&mut scene, "sleeper_day.png", (28 * 16 + 30, 58 * 16), 15.5, 0.0, &[]);
    shot(&mut scene, "sleeper_night.png", (28 * 16 + 30, 58 * 16), 22.0, 0.0, &[]);
    let visitor = |x: i32, y: i32| [(x, y, [3, 2, 7, 3, 0], Dir::Up, false, None)];
    shot(&mut scene, "moontree_day.png", (62 * 16, 27 * 16), 10.0, 0.0, &visitor(62 * 16, 30 * 16));
    shot(&mut scene, "moontree_night.png", (62 * 16, 27 * 16), 23.0, 0.0, &visitor(62 * 16, 30 * 16));
    shot(&mut scene, "ribs_day.png", (84 * 16, 40 * 16), 12.0, 0.0, &visitor(85 * 16, 43 * 16));
    shot(&mut scene, "door_night.png", (42 * 16, 11 * 16), 21.5, 0.0, &visitor(36 * 16, 12 * 16));
    shot(&mut scene, "stairs_day.png", (60 * 16, 10 * 16), 13.0, 0.0, &visitor(64 * 16, 11 * 16));
    shot(&mut scene, "whale_dusk.png", (46 * 16, 36 * 16), 18.4, 0.0, &[]);
    shot(&mut scene, "edge_day.png", (44 * 16, 67 * 16), 14.0, 0.0, &visitor(41 * 16, 68 * 16 + 4));
    shot(&mut scene, "watchers_dusk.png", (73 * 16, 50 * 16), 18.0, 0.0, &visitor(74 * 16, 51 * 16));
    shot(&mut scene, "hollow_day.png", (13 * 16, 45 * 16), 10.0, 0.0, &visitor(15 * 16, 48 * 16));
    shot(&mut scene, "gate_day.png", (48 * 16, 58 * 16), 12.0, 0.0, &visitor(48 * 16, 61 * 16));
}

/// The cage and the leash around pups that look every way.
fn holds() {
    use pup_client::{art_hold, art_pup};
    use pup_shared::proto::Dir;
    let mut sheet = filled(5 * 60, 2 * 84, 0xD67E86);
    for n in 0..5 {
        let look = dressed([n as u8 * 3, n as u8, 0, n as u8, 0]);
        let dir = [Dir::Down, Dir::Right, Dir::Left, Dir::Up, Dir::Down][n];
        let frame = if n == 4 { art_pup::Frame::Sit } else { art_pup::Frame::Stand };
        let art = art_pup::draw(&look, dir, frame, false);
        let (x, y) = (n as i32 * 60 + 30, 72);
        for front in [false, true] {
            sheet.draw(&art_hold::cage(front), x - art_hold::FEET.0, y - art_hold::FEET.1, false);
            if !front {
                sheet.draw(&art, x - art_pup::FEET.0, y - art_pup::FEET.1, false);
            }
        }
        sheet.draw(&art, x - art_pup::FEET.0, y + 84 - art_pup::FEET.1, false);
        let end = |x: i32, dir: Dir| art_hold::End { x, y: y + 84, lift: 0, sits: n == 4, dir };
        let by = end(x + if n % 2 == 0 { 28 } else { -28 }, Dir::Down);
        art_hold::bind(&mut sheet, by, end(x, dir), art_hold::tint(&look));
    }
    save(&sheet, 5, "holds.png");
}

/// Every deed at eight moments, each row with other pups.
fn deed_sheet() {
    use pup_client::deeds;
    let (w, h) = deeds::still_size(7);
    let count = deeds::MOMENTS;
    let mut sheet = filled(count * w, DEEDS.len() as i32 * h, 0x6FA05A);
    for (row, deed) in DEEDS.iter().enumerate() {
        let a = dressed([row as u8 * 2, 1 + row as u8, 0, row as u8, 0]);
        let b = dressed([row as u8 * 2 + 1, 0, row as u8, 0, 0]);
        for n in 0..count {
            let age = deed.lasts_ms as i32 * (2 * n + 1) / (2 * count);
            if (n + row as i32) % 2 == 1 {
                sheet.rect(n * w, row as i32 * h, w, h, 0x659655);
            }
            sheet.draw(&deeds::still(row as u8, Some(age), &a, &b), n * w, row as i32 * h, false);
        }
    }
    save(&sheet, 3, "deeds.png");
}

fn whole_map() {
    let mut scene = Scene::new(1536, 1152);
    let view = View {
        corner: (0, 0),
        clock: 41_300,
        now_ms: 1_795_400_300_000,
        minute: 720.0,
        rain: 0.0,
        me: None,
        mark: None,
        deeds: Vec::new(),
        holds: Vec::new(),
    };
    scene.render(&view, &[], &[]);
    save(&scene.frame, 1, "map.png");
}

fn main() {
    for what in std::env::args().skip(1) {
        match what.as_str() {
            "fish" => fish_sheet(),
            "shapes" => shape_sheets(),
            "pups" => pup_sheets(),
            "scenes" => scenes(),
            "deeds" => deed_sheet(),
            "holds" => holds(),
            "map" => whole_map(),
            "toys" => toy_sheet(),
            "props" => props(),
            other => eprintln!("unknown preview: {other}"),
        }
    }
}

use pup_shared::fish::{Extra, Pattern, Rarity, Shape, Species, Weather};

const SHAPES: [Shape; 38] = {
    use Shape::*;
    [
        Tiny, Slim, Deep, Round, Long, Eel, Flat, Whisker, Armored, Fancy, Seahorse, Ray, Puffer, Sword, Angler, Axolotl,
        Squid, Crab, Turtle, Jelly, Shrimp, Snail, Frog, Whale, Duck, Dogfish, Letter, Teapot, Boat, Cloud, Key, Crescent,
        Umbrella, Bones, Sock, Eye, Leaf, Comet,
    ]
};
const PATTERNS: [Pattern; 20] = {
    use Pattern::*;
    [
        Plain, Spots, Stripes, Bands, Scales, Gradient, Patches, Glow, Checks, Rings, Zigzag, Starry, Halves, Masked, Knit,
        Marble, Scribble, Opal, Drip, Hearts,
    ]
};
const EXTRAS: [Extra; 18] = {
    use Extra::*;
    [
        Crown, Scarf, Lure, Wings, Sprig, Candle, Bubbles, Moustache, Toadstool, Starlet, Blossom, Nightcap, Bow,
        Spectacles, Satchel, Notes, Steam, Icicles,
    ]
};
const PALETTES: [[u32; 3]; 6] = [
    [0xE9A24E, 0xFFF0C8, 0x9C3F4E], [0x6FA8C9, 0xF1F7F5, 0xF2C94C], [0xD96F8E, 0xFFE3E0, 0x4C5B94],
    [0x7DB37A, 0xF3F0C2, 0xB5573A], [0x5B5F97, 0xC9CDEB, 0xFFD98A], [0xF0E6D2, 0xFFFFFF, 0x4A7FA8],
];

fn sample(shape: Shape, pattern: Pattern, colors: [u32; 3], extra: Option<Extra>) -> Species {
    Species {
        name: "", shape, pattern, colors, rarity: Rarity::Common, times: 15, zones: 7, weather: Weather::Any,
        min_mm: 1, max_mm: 2, extra,
    }
}

fn grid(cols: i32, all: &[Species], scale: i32, name: &str) {
    let (cw, ch) = (art_fish::W + 2, art_fish::H + 2);
    let rows = (all.len() as i32 + cols - 1) / cols;
    let mut sheet = filled(cols * cw, rows * ch, 0x2B6377);
    for (i, s) in all.iter().enumerate() {
        let (cx, cy) = (i as i32 % cols * cw, i as i32 / cols * ch);
        if (cx / cw + cy / ch) % 2 == 1 {
            sheet.rect(cx, cy, cw, ch, mix(0x2B6377, 0x1D4A60, 110));
        }
        draw_soft(&mut sheet, &art_fish::draw(s, i as u16), cx + 1, cy + 1);
    }
    save(&sheet, scale, name);
}

fn shape_sheets() {
    let plain: Vec<_> = SHAPES.iter().enumerate().map(|(n, &s)| sample(s, Pattern::Plain, PALETTES[n % 6], None)).collect();
    grid(8, &plain, 4, "shapes.png");
    let dark: Vec<_> = SHAPES.iter().map(|&s| sample(s, Pattern::Plain, [0x101010; 3], None)).collect();
    grid(8, &dark, 3, "silhouettes.png");
    let on = [Shape::Deep, Shape::Whale, Shape::Letter, Shape::Turtle, Shape::Sock, Shape::Seahorse];
    let patterns: Vec<_> = PATTERNS.iter().flat_map(|&p| on.iter().enumerate().map(move |(n, &s)| sample(s, p, PALETTES[(n + p as usize) % 6], None))).collect();
    grid(12, &patterns, 3, "patterns.png");
    let mut worn = Vec::new();
    for (n, &s) in SHAPES.iter().enumerate() {
        for (k, &e) in EXTRAS.iter().enumerate() {
            worn.push(sample(s, Pattern::Plain, PALETTES[(n + k) % 6], Some(e)));
        }
    }
    grid(18, &worn, 2, "extras.png");
}
