//! Renders the game's art to PNG files without a browser:
//!   cargo run --release -p pup-client --example preview -- fish pups

use pup_client::art_fish;
use pup_client::art_pup::{self, Frame};
use pup_client::art_toys::{self, Moment};
use pup_client::canvas::{Canvas, OPAQUE, mix};
use pup_client::dice;
use pup_client::scene::{AnswerView, FishView, LineView, PupView, Scene, StrayView, ToyView, View};
use pup_shared::fish;
use pup_shared::proto::Dir;
use pup_shared::map::land::REALMS;
use pup_shared::map::{CAST_RANGE, TILE};
use pup_shared::look::{Look, PARTS, SLOTS, Slot, items, presets};
use pup_shared::rng::Rng;
use pup_shared::together::DEEDS;
use pup_shared::toys::{self, State, TOYS};
use pup_shared::whale;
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
    let now = Moment { clock: 41_300, age: 9.0, turned: 0.7, lit: None };
    let music = kind == toys::BOOMBOX;
    ToyView { x, y, art: art_toys::draw(&state, now), lift: 0, shadow: 14, music, spark: None, bubbles: Vec::new(), glows: None }
}

fn toy_sheet() {
    let (w, h) = (art_toys::W, art_toys::H);
    let mut sheet = filled(TOYS.len() as i32 * w, h * 2, 0x6FA05A);
    for kind in 0..TOYS.len() as u8 {
        for (row, age) in [(0, 9.0), (1, 0.2)] {
            let now = Moment { clock: 460 * 90 + row as u32 * 200, age, turned: row as f32 * 1.4, lit: (row == 1).then_some(1) };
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
            cup: tea(c),
            art,
            sitting: c.4,
            emote: None,
            prize: None,
            exhaling: false,
            between: None,
            fled: None,
            line: c.5.map(|(dx, dy)| {
                assert!(dx * dx + dy * dy <= CAST_RANGE * CAST_RANGE);
                let colors = dressed(c.2).dye(Slot::Rod);
                // Something else on every line.
                let hooked = name.starts_with("pull").then(|| {
                    let (rarity, shadow) = if dx < 0 { (4, 20) } else if dx < 40 { (0, 7) } else { (2, 14) };
                    FishView { rarity, shadow, age: 2.3, pulled: false, hits: 0 }
                });
                LineView { bobber: (c.0 + dx, c.1 + dy), colors, calls: false, fish: hooked, age: 30.0 }
            }),
        })
        .collect();
    // The night of a nearly full moon; without the whale unless asked for.
    let whale = name.starts_with("whale").then(|| whale_near(centre));
    let now_ms = whale.unwrap_or(1_795_400_000_000 / whale::EVERY_MS * whale::EVERY_MS + 300_000);
    let me = cast.first().map(|c| (c.0, c.1));
    let answers = match cast.first().and_then(|c| Some((c, c.5?))).filter(|_| name.starts_with("whale_answers")) {
        Some((c, (dx, dy))) => vec![AnswerView { to: (c.0 + dx, c.1 + dy), rarity: 3, age: 0.9 }],
        None => Vec::new(),
    };
    let strays = if name.starts_with("strays") { strays(centre) } else { Vec::new() };
    let corner = scene.corner((centre.0 as f32, centre.1 as f32));
    let view = View { corner: (corner.0 as i32, corner.1 as i32), clock: 41_300, now_ms, minute: hour * 60.0, rain, me, mark: None, deeds: Vec::new(), holds: Vec::new(), strays, answers, doors: doors(scene, cast), bell: Some(1_480), trader: None };
    scene.render(&view, &pups, toys);
    save(&scene.frame, 3, name);
}

/// Whoever sits between the tables of the tea house has a cup.
fn tea(c: &Cast) -> Option<pup_client::art_decor::Cup> {
    use pup_shared::map::Prop;
    let map = pup_shared::map::Map::lake();
    let near = |o: &pup_shared::map::Object| o.kind == Prop::TeaTable && (o.x - c.0).abs() < 70 && (o.y - c.1).abs() < 40;
    (c.4 && c.5.is_none() && map.objects.iter().any(near))
        .then(|| pup_client::art_decor::Cup { dir: c.3, arm: art_pup::arm(&dressed(c.2)), sips: c.0 % 3 == 0 })
}

/// The doors before which somebody stands.
fn doors(scene: &Scene, cast: &[Cast]) -> Vec<pup_client::scene::DoorView> {
    use pup_client::art_decor::{DOORS, door_of};
    let all = scene.place.map.objects.iter().filter_map(|o| Some((door_of(o.kind, o.look as usize)?, o)));
    all.map(|(number, o)| pup_client::scene::DoorView { number, at: (o.x + DOORS[number], o.y), open: 1.0 })
        .filter(|d| cast.iter().any(|c| (c.0 - d.at.0).abs() < 10 && (4..18).contains(&(c.1 - d.at.1))))
        .collect()
}

/// One that has just won, one that swims and one that rests.
fn strays((x, y): (i32, i32)) -> Vec<StrayView> {
    let at = |dx: i32, dy: i32| ((x + dx) as f32, (y + dy) as f32);
    let wake = |from: (f32, f32), (hx, hy): (f32, f32), old: f32| {
        (0..90).map(|n| n as f32).map(|n| (from.0 - hx * n * 2.0, from.1 - hy * n * 2.0, (hx, hy), old + n / 90.0 * (1.0 - old))).collect()
    };
    let stray = |at: (f32, f32), heading, swims, color, rarity, shadow, wake| StrayView { at, heading, swims, color, rarity, shadow, wake };
    let (won, swims, rests) = (at(40, -96), at(-120, -60), at(110, -40));
    vec![
        stray(won, (0.96, -0.28), true, 0xEC7867, 4, 20, wake(won, (0.96, -0.28), 0.0)),
        stray(swims, (-0.9, 0.43), true, 0x6FB7E8, 3, 14, wake(swims, (-0.9, 0.43), 0.35)),
        stray(rests, (0.5, 0.86), false, 0xF2C14E, 2, 10, Vec::new()),
    ]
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
    use pup_shared::map::{NATURE, PIER_Y};
    // Places on the warm island are told in its own tiles.
    let at = |x: i32, y: i32| ((x + NATURE.0) * 16, (y + NATURE.1) * 16);
    let mut scene = Scene::new(480, 270);
    let (sx, sy) = scene.place.map.spawn;
    // The top of the south dock.
    let dock = (0..sy).step_by(4).find(|&y| y > at(0, 30).1 && scene.place.map.walkable(sx, y)).unwrap();
    let pair: [Cast; 4] = [
        (sx - 40, dock + 10, [0, 1, 0, 2, 0], Dir::Up, true, Some((-20, -64))),
        (sx + 8, dock + 8, [2, 9, 2, 0, 1], Dir::Up, true, Some((10, -58))),
        (sx + 56, dock + 12, [5, 0, 0, 3, 2], Dir::Right, true, Some((66, 6))),
        (sx - 6, dock + 70, [12, 8, 0, 0, 0], Dir::Down, false, None),
    ];
    shot(&mut scene, "dock_day.png", (sx, dock + 10), 11.0, 0.0, &pair);
    shot(&mut scene, "dock_dusk.png", (sx, dock + 10), 18.6, 0.0, &pair);
    shot(&mut scene, "dock_night.png", (sx, dock + 10), 23.0, 0.0, &pair);
    shot(&mut scene, "pull_day.png", (sx, dock + 10), 11.0, 0.0, &pair);
    shot(&mut scene, "pull_night.png", (sx, dock + 10), 23.0, 0.0, &pair);
    shot(&mut scene, "strays_day.png", (sx, dock + 10), 11.0, 0.0, &pair[1..]);
    shot(&mut scene, "strays_night.png", (sx, dock + 10), 23.0, 0.0, &pair[1..]);
    shot(&mut scene, "dock_rain.png", (sx, dock + 10), 13.0, 1.0, &pair);

    let camp = (at(63, 62).0 + 8, at(63, 62).1);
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
    let west = (0..500).rev().find(|&x| scene.place.map.walkable(x, PIER_Y * 16 + 14)).unwrap();
    let reeds: [Cast; 2] = [
        (west - 8, PIER_Y * 16 + 12, [7, 0, 0, 2, 1], Dir::Up, true, Some((44, -40))),
        (west - 46, PIER_Y * 16 + 28, [8, 12, 0, 0, 2], Dir::Down, true, Some((6, 44))),
    ];
    shot(&mut scene, "reeds_dawn.png", (west - 10, PIER_Y * 16 + 16), 6.3, 0.0, &reeds);
    shot(&mut scene, "beams_morning.png", at(34, 35), 7.5, 0.0, &[]);
    let sleeper = (at(28, 58).0 + 30, at(28, 58).1);
    shot(&mut scene, "sleeper_day.png", sleeper, 15.5, 0.0, &[]);
    shot(&mut scene, "sleeper_night.png", sleeper, 22.0, 0.0, &[]);
    let visitor = |x: i32, y: i32| [(x, y, [3, 2, 7, 3, 0], Dir::Up, false, None)];
    shot(&mut scene, "moontree_day.png", (72 * 16, 23 * 16), 10.0, 0.0, &visitor(73 * 16, 26 * 16));
    shot(&mut scene, "moontree_night.png", (72 * 16, 23 * 16), 23.0, 0.0, &visitor(73 * 16, 26 * 16));
    shot(&mut scene, "ribs_day.png", (90 * 16, 28 * 16), 12.0, 0.0, &visitor(91 * 16, 31 * 16));
    shot(&mut scene, "door_night.png", (56 * 16, 10 * 16), 21.5, 0.0, &visitor(52 * 16, 11 * 16));
    shot(&mut scene, "stairs_day.png", (75 * 16, 10 * 16), 13.0, 0.0, &visitor(77 * 16, 11 * 16));
    let edge = at(41, 68);
    shot(&mut scene, "edge_day.png", at(44, 66), 14.0, 0.0, &visitor(edge.0, edge.1 + 4));
    shot(&mut scene, "watchers_dusk.png", (79 * 16, 36 * 16), 18.0, 0.0, &visitor(80 * 16, 37 * 16));
    let hollow = at(15, 48);
    shot(&mut scene, "hollow_day.png", at(13, 45), 10.0, 0.0, &visitor(hollow.0, hollow.1));
    let gate = at(48, 61);
    shot(&mut scene, "gate_day.png", at(48, 58), 12.0, 0.0, &visitor(gate.0, gate.1));
    shot(&mut scene, "square_day.png", (112 * 16, 76 * 16), 12.0, 0.0, &visitor(112 * 16, 77 * 16));
}

/// When the pool of the whale lies in the water that it visits next to a place.
fn whale_near((x, y): (i32, i32)) -> u64 {
    let (x, y) = whale::waters().into_iter().min_by_key(|at| (at.0 - x).pow(2) + (at.1 - y).pow(2)).unwrap();
    (1_795_400_000_000u64..).step_by(50).find(|now| whale::at(*now).is_some_and(|w| w.pool().0 == x && w.depth(x, y) > 0.9)).unwrap()
}

/// The whale and its pool over the lake of every island at every hour, on screens
/// of three sizes.
fn whales() {
    for (size, w, h) in [("", 560, 320), ("_flat", 506, 234), ("_phone", 146, 316)] {
        let mut scene = Scene::new(w, h);
        for (realm, name) in REALMS.into_iter().zip(["nature", "magic", "harbour"]) {
            // Pups that fish where the whale comes closest to the shore.
            let map = &scene.place.map;
            let waters = whale::waters().into_iter().filter(|at| map.realm(at.0, at.1) == realm);
            let stands: Vec<(i32, i32)> = (0..map.w * map.h).map(|i| (i % map.w * TILE + 8, i / map.w * TILE + 12)).filter(|at| map.walkable(at.0, at.1)).collect();
            let far = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).pow(2) + (a.1 - b.1 - 40).pow(2);
            let (_, me, to) = waters.flat_map(|to| stands.iter().map(move |at| (far(*at, to), *at, to))).min().unwrap();
            let mut pups = stands.clone();
            pups.sort_by_key(|at| (at.0 - me.0).pow(2) + (at.1 - me.1).pow(2));
            pups.retain(|at| *at == me || (at.0 - me.0).abs() >= 24 && map.cast_zone(*at, (at.0 - me.0 + to.0, to.1)).is_some());
            let cast: Vec<Cast> = pups[..3.min(pups.len())].iter().zip([[2, 9, 2, 0, 1], [0, 1, 0, 2, 0], [5, 0, 0, 3, 2]]).map(|(at, look)| {
                let line = (to.0 - me.0, to.1 - at.1);
                (at.0, at.1, look, if line.1 < 0 { Dir::Up } else { Dir::Down }, true, Some(line))
            }).collect();
            let centre = ((me.0 + to.0) / 2, (me.1 + to.1) / 2 - 24);
            for (time, hour) in [("dawn", 5.3), ("day", 11.0), ("sunset", 17.6), ("dusk", 18.8), ("night", 23.5)] {
                if size.is_empty() || ["day", "night"].contains(&time) {
                    shot(&mut scene, &format!("whale_{name}_{time}{size}.png"), centre, hour, 0.0, &cast);
                }
            }
            shot(&mut scene, &format!("whale_answers_{name}{size}.png"), centre, 11.0, 0.0, &cast);
        }
    }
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

/// Every part of the sleeper that moves, one after the other.
fn sleeper_sheet() {
    use pup_client::art_sleeper::{self, Pose};
    let asleep = Pose::default();
    let eye = |lid: u8, gaze: u8| Pose { lid, gaze, ..asleep };
    let poses = [
        asleep,
        Pose { ears: [1, 0], ..asleep },
        Pose { ears: [2, 3], paw: 1, ..asleep },
        Pose { ears: [1, 2], paw: 2, ..asleep },
        eye(1, 1), eye(2, 1), eye(3, 0), eye(3, 1), eye(3, 2),
    ];
    let (w, h) = (176, 112);
    let mut sheet = filled(3 * w, 3 * h, 0xD67E86);
    for (n, pose) in poses.into_iter().enumerate() {
        sheet.draw(&art_sleeper::draw(pose).art, n as i32 % 3 * w + 2, n as i32 / 3 * h + 1, false);
    }
    save(&sheet, 3, "sleeper.png");
}

/// Pups at the ears, at moments of the day and on windows of all shapes.
fn sleeper_scenes() {
    use pup_client::art_pup::{Act, Arm};
    use pup_client::art_sleeper::Pose;
    use pup_client::scene::sleeper::NapView;
    use pup_shared::sleeper;
    let thumps = vec![(140, 8), (700, 7), (1260, 6), (1820, 5), (2380, 4), (2940, 3)];
    let scratched = || NapView { shape: Pose { ears: [2, 0], paw: 1, ..Pose::default() }, thumps: thumps.clone(), ..NapView::default() };
    let both = || NapView { shape: Pose { ears: [1, 2], paw: 2, ..Pose::default() }, thumps: thumps.clone(), ..NapView::default() };
    let looks = |gaze: u8| NapView { shape: Pose { ears: [1, 1], lid: 3, gaze, ..Pose::default() }, awake: true, ..NapView::default() };
    let glad = || NapView { glad: Some(2300), ..NapView::default() };
    let (wide, phone, upright) = ((560, 320), (506, 234), (146, 316));
    let shots: [(&str, (i32, i32), f32, usize, NapView); 12] = [
        ("ear_one_day.png", wide, 14.0, 1, scratched()),
        ("ear_two_day.png", phone, 11.0, 2, both()),
        ("ear_eye_day.png", phone, 11.0, 2, looks(1)),
        ("ear_eye_evening.png", wide, 18.9, 2, looks(0)),
        ("ear_eye_night.png", wide, 23.0, 2, looks(2)),
        ("ear_eye_phone_night.png", phone, 23.0, 2, looks(1)),
        ("ear_one_upright.png", upright, 14.0, 1, scratched()),
        ("ear_eye_upright_evening.png", upright, 18.9, 2, looks(0)),
        ("ear_eye_upright_night.png", upright, 23.0, 2, looks(2)),
        ("ear_close_day.png", (230, 130), 11.0, 2, both()),
        ("ear_close_night.png", (230, 130), 22.0, 2, looks(0)),
        ("ear_glad.png", phone, 16.0, 2, glad()),
    ];
    for (name, (w, h), hour, count, nap) in shots {
        let mut scene = Scene::new(w, h);
        let at = sleeper::on(&scene.place.map).unwrap();
        let act = |up: bool| Frame::Act(Act { arm: Arm::Scratch(up && !nap.awake), blush: true, ..Act::default() });
        let looks = [[2, 3, 2, 3, 1], [9, 5, 7, 0, 2]].map(dressed);
        let art = [(Dir::Right, true), (Dir::Left, false)].map(|(dir, up)| (dir, act(up)));
        let art: Vec<Canvas> = looks.iter().zip(art).map(|(look, (dir, act))| art_pup::draw(look, dir, act, true)).collect();
        let pups: Vec<PupView> = art
            .iter()
            .take(count)
            .enumerate()
            .map(|(ear, art)| {
                let (x, y) = sleeper::spot(at, ear);
                PupView {
                    x, y, front: at.1 + 1, lift: 0, asks: None, caged: false, art, sitting: false, emote: None,
                    prize: None, exhaling: false, between: None, fled: None, line: None, cup: None,
                }
            })
            .collect();
        scene.nap = nap;
        let (x, y) = sleeper::spot(at, count - 1);
        // The camera looks at the whole head, as in the game.
        let head = at.0 + (sleeper::EARS[0].0 + sleeper::EARS[1].0) / 2;
        let corner = scene.corner((head as f32, y as f32 - 30.0));
        let view = View {
            corner: (corner.0 as i32, corner.1 as i32),
            clock: 41_300,
            now_ms: 1_795_400_300_000,
            minute: hour * 60.0,
            rain: 0.0,
            me: Some((x, y)),
            mark: None,
            deeds: Vec::new(),
            holds: Vec::new(),
            strays: Vec::new(),
            answers: Vec::new(),
            doors: Vec::new(),
            bell: None,
            trader: None,
        };
        scene.render(&view, &pups, &[]);
        save(&scene.frame, match w { 146 => 4, 230 => 6, _ => 3 }, name);
    }
}

/// The fish by the dock, each a little further in its leap.
fn leaps() {
    let mut scene = Scene::new(230, 130);
    scene.nap.thumps = (0..6).map(|n| (230 + n * 110, 2 * n)).collect();
    let middle = scene.place.waters[0];
    shot(&mut scene, "ear_fish.png", middle, 11.0, 0.0, &[]);
}

fn whole_map() {
    let (w, h) = (pup_client::ground::WORLD_W, pup_client::ground::WORLD_H);
    let mut scene = Scene::new(w, h);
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
        strays: Vec::new(),
        answers: Vec::new(),
        doors: Vec::new(),
        bell: None, trader: None,
    };
    scene.render(&view, &[], &[]);
    save(&scene.frame, 1, "map.png");
}

/// Every bridge close up, by day and at night, with pups on it.
fn bridges() {
    let mut scene = Scene::new(560, 320);
    let all = scene.place.map.bridges.clone();
    for (b, name) in all.iter().zip(["magic", "third", "round"]) {
        let at = |t: f32, side: f32| {
            let (x, y) = b.point(t, side);
            (x as i32, y as i32)
        };
        let across = (b.to.0 - b.from.0).abs() > (b.to.1 - b.from.1).abs();
        let seat = if across { -14.0 } else { 19.0 };
        let (one, two) = (at(0.5 - 12.0 / b.long(), seat), at(0.5 + 12.0 / b.long(), seat));
        let (three, four) = (at(0.2, -7.0), at(0.24, 9.0));
        let (away, back) = if across { (Dir::Right, Dir::Left) } else { (Dir::Up, Dir::Down) };
        let cast: [Cast; 4] = [
            (one.0, one.1 + 2, [0, 1, 0, 2, 0], if across { Dir::Up } else { Dir::Right }, true, None),
            (two.0, two.1 + 2, [5, 0, 3, 0, 0], if across { Dir::Up } else { Dir::Right }, true, None),
            (three.0, three.1, [12, 8, 0, 0, 0], away, false, None),
            (four.0, four.1, [3, 0, 7, 3, 0], back, false, None),
        ];
        for (x, y) in cast.iter().map(|c| (c.0, c.1)) {
            assert!(scene.place.map.walkable(x, y), "nobody can be at {x} {y} on the bridge {name}");
        }
        let middle = at(0.5, 0.0);
        shot(&mut scene, &format!("bridge_{name}_day.png"), middle, 12.0, 0.0, &cast);
        shot(&mut scene, &format!("bridge_{name}_night.png"), middle, 21.8, 0.0, &cast);
    }
}

/// The lower edges of the three islands at the game's zoom.
fn depth() {
    let mut scene = Scene::new(560, 320);
    for (name, x, y) in [("nature", 41, 112), ("magic", 64, 46), ("third", 113, 98), ("shops", 112, 74), ("water", 113, 86), ("nature-west", 20, 102), ("magic-east", 84, 47), ("magic-shore", 66, 36), ("magic-side", 95, 28), ("third-side", 126, 86), ("nature-bays", 9, 80)] {
        shot(&mut scene, &format!("depth-{name}.png"), (x * 16, y * 16), 12.0, 0.0, &[]);
    }
    shot(&mut scene, "depth-night.png", (113 * 16, 92 * 16), 22.0, 0.0, &[]);
}


/// The houses of the harbour side by side with somebody in front of each, as
/// large as they are drawn and nothing else around them.
fn shops() {
    use pup_client::art_props::{draw, looks};
    use pup_shared::map::Prop;
    let mut all: Vec<_> = (0..looks(Prop::Shop)).map(|n| (Prop::Shop, n)).collect();
    all.insert(2, (Prop::BellTower, 0));
    let (cell, tall) = (136, 178);
    let mut sheet = filled(cell * 3, tall * 2, 0x73866C);
    for (n, (kind, look)) in all.iter().enumerate() {
        let it = draw(*kind, *look);
        let (x, y) = (n as i32 % 3 * cell + cell / 2, n as i32 / 3 * tall + tall - 20);
        sheet.rect(x - cell / 2, y - 8, cell, 28, 0xBDABA2);
        sheet.draw(&it.art, x - it.foot.0, y - it.foot.1, false);
        let moving = pup_client::art_decor::Moving { foot: (x, y), flip: false, clock: 41_300, fish: None };
        pup_client::art_decor::draw_moving(&mut sheet, *kind, *look, &moving);
        let pup = art_pup::draw(&dressed([n as u8 * 2 + 1, 0, 0, 0, 0]), Dir::Up, Frame::Stand, false);
        sheet.draw(&pup, x - 4 - art_pup::FEET.0, y + 15 - art_pup::FEET.1, false);
    }
    save(&sheet, 4, "shops.png");
}

/// The lake of the harbour: the boats at the quay, its shores and its heart,
/// by day, in the evening and at night.
fn lake_scenes() {
    use pup_shared::map::{TILE, third};
    let at = |x: f32, y: f32| (((x + third::ISLAND.at.0 as f32) * TILE as f32) as i32, ((y + third::ISLAND.at.1 as f32) * TILE as f32) as i32);
    let pup = |x: f32, y: f32, look: [u8; 5], dir: Dir, sits: bool, line: Option<(i32, i32)>| -> Cast {
        let (x, y) = at(x, y);
        (x, y, look, dir, sits, line)
    };
    let cast = [
        pup(20.7, 26.5, [0, 1, 0, 2, 0], Dir::Left, false, None),
        pup(18.4, 31.0, [5, 0, 3, 0, 0], Dir::Right, false, None),
        pup(28.0, 23.7, [9, 2, 0, 0, 1], Dir::Down, true, Some((6, 36))),
        pup(48.9, 33.8, [8, 12, 0, 0, 2], Dir::Left, true, Some((-70, 10))),
        pup(49.0, 35.4, [3, 0, 7, 0, 0], Dir::Left, true, None),
        pup(22.9, 55.8, [6, 0, 0, 0, 0], Dir::Up, true, None),
        pup(25.4, 55.2, [10, 11, 0, 0, 0], Dir::Left, false, None),
        pup(54.6, 48.9, [12, 8, 0, 0, 0], Dir::Left, false, None),
        pup(12.0, 44.0, [2, 0, 4, 0, 0], Dir::Down, false, None),
    ];
    let mut scene = Scene::new(560, 320);
    for c in &cast {
        assert!(scene.place.map.walkable(c.0, c.1), "nobody can be at {} {}", c.0, c.1);
    }
    let places = [
        ("quay", (24.0, 28.0)), ("heart", (32.6, 41.6)), ("beach", (26.0, 52.0)), ("cape", (48.0, 48.0)),
        ("jetty", (50.0, 32.0)), ("willows", (16.0, 44.0)), ("falls", (43.0, 60.0)),
    ];
    for (name, (x, y)) in places {
        for (when, hour) in [("day", 12.0), ("evening", 18.4), ("night", 22.5)] {
            shot(&mut scene, &format!("lake-{name}-{when}.png"), at(x, y), hour, 0.0, &cast);
        }
    }
}

/// The boatkeeper in all his poses beside pups, and what stands at the lake.
fn lake_sheet() {
    use pup_client::art_keeper::{self, POSES};
    use pup_client::art_props::{draw, looks};
    use pup_shared::map::Prop;
    let (w, h) = (62, 64);
    let mut sheet = filled(w * 4 + 70, h * 2, 0xC8A487);
    for (n, pose) in POSES.iter().enumerate() {
        sheet.draw(&art_keeper::draw(*pose), n as i32 % 4 * w, n as i32 / 4 * h + 4, false);
    }
    for (n, dir) in [Dir::Down, Dir::Left, Dir::Down].iter().enumerate() {
        let pup = art_pup::draw(&dressed([n as u8 * 4, n as u8, 0, 0, 0]), *dir, Frame::Stand, false);
        let (x, y) = if n < 2 { (w * 4 + 14 + n as i32 * 28, h - 4) } else { (w * 3 + 34, h * 2 - 4) };
        sheet.draw(&pup, x - art_pup::FEET.0, y - art_pup::FEET.1, false);
    }
    save(&sheet, 6, "keeper.png");
    let mut sheet = filled(300, 130, 0x688575);
    sheet.rect(190, 0, 110, 130, 0x204A62);
    let pup = art_pup::draw(&dressed([3, 2, 0, 0, 0]), Dir::Up, Frame::Stand, false);
    let mut put = |kind: Prop, look: u8, x: i32, y: i32| {
        let it = draw(kind, look as usize);
        sheet.draw(&it.art, x - it.foot.0, y - it.foot.1, false);
    };
    put(Prop::Boathouse, 0, 54, 118);
    put(Prop::Boatkeeper, 0, 100, 119);
    put(Prop::Lighthouse, 0, 152, 120);
    (0..looks(Prop::WaterLight) as u8).for_each(|n| put(Prop::WaterLight, n, 214 + n as i32 * 30, 60));
    put(Prop::Rowboat, 0, 240, 110);
    sheet.draw(&pup, 122 - art_pup::FEET.0, 122 - art_pup::FEET.1, false);
    save(&sheet, 5, "lake-things.png");
}

/// Pups that hold a cup, and below them the same ones while they take a sip.
fn cups() {
    use pup_client::art_decor::{Cup, draw_cup};
    let mut sheet = filled(6 * 44, 2 * 56, 0xC98A62);
    for n in 0..12 {
        let look = dressed([n as u8 % 6 * 3, 0, n as u8 % 6, 0, 0]);
        let dir = [Dir::Right, Dir::Left, Dir::Down][n as usize % 3];
        let (x, y) = (n % 6 * 44 + 22, n / 6 * 56 + 50);
        sheet.draw(&art_pup::draw(&look, dir, Frame::Sit, false), x - art_pup::FEET.0, y - art_pup::FEET.1, false);
        draw_cup(&mut sheet, (x, y), &Cup { dir, arm: art_pup::arm(&look), sips: n > 5 }, 1_300 + n as u32 * 370);
    }
    save(&sheet, 7, "cups.png");
}

/// The harbour with pups that stroll, look at shops, drink tea and fish.
fn harbour() {
    use pup_shared::map::third;
    let at = |x: f32, y: f32| {
        let tile = |v: f32, by: i32| (v * TILE as f32) as i32 + by * TILE;
        (tile(x, third::ISLAND.at.0), tile(y, third::ISLAND.at.1))
    };
    let pup = |x: f32, y: f32, look: [u8; 5], dir: Dir, sits: bool, line: Option<(i32, i32)>| -> Cast {
        let (x, y) = at(x, y);
        (x, y, look, dir, sits, line)
    };
    let strolling = [
        pup(23.6, 19.0, [0, 1, 0, 2, 0], Dir::Right, false, None),
        pup(25.2, 19.4, [5, 0, 3, 0, 0], Dir::Left, false, None),
    ];
    // At the window of the tailor, before the toys and at the rods, and one on
    // the quay with a line in the water.
    let mut square = strolling.to_vec();
    square.extend([
        pup(17.9, 14.65, [3, 0, 0, 3, 0], Dir::Up, false, None),
        pup(34.8, 14.75, [12, 0, 7, 0, 0], Dir::Up, false, None),
        pup(10.0, 21.25, [7, 0, 0, 2, 0], Dir::Up, false, None),
        pup(27.9, 23.7, [9, 2, 0, 0, 1], Dir::Down, true, Some((6, 26))),
    ]);
    // At the end of the jetty, at the tea and before the house with the garden.
    let mut water = strolling.to_vec();
    water.extend([
        pup(24.6, 27.7, [8, 12, 0, 0, 2], Dir::Left, true, Some((-44, 30))),
        pup(33.9, 28.32, [6, 0, 0, 0, 0], Dir::Right, true, None),
        pup(36.9, 28.32, [10, 11, 0, 0, 0], Dir::Left, true, None),
        pup(9.9, 32.2, [4, 0, 2, 0, 0], Dir::Up, false, None),
    ]);
    let mut scene = Scene::new(560, 320);
    for c in square.iter().chain(&water) {
        assert!(scene.place.map.walkable(c.0, c.1), "nobody can be at {} {}", c.0, c.1);
    }
    let (north, south) = (at(25.0, 15.7), at(24.6, 26.2));
    shot(&mut scene, "scene-day.png", north, 12.0, 0.0, &square);
    shot(&mut scene, "scene-evening.png", south, 18.4, 0.0, &water);
    shot(&mut scene, "scene-water-day.png", south, 12.0, 0.0, &water);
    shot(&mut scene, "scene-square-evening.png", north, 18.4, 0.0, &square);
    shot(&mut scene, "scene-night.png", south, 22.0, 0.0, &water);
}

/// Three boats far out on the harbour lake, at one hour.
fn boats_at(scene: &mut Scene, hour: f32) -> Canvas {
    use pup_client::art_boat::RESTS;
    use pup_client::scene::{BoatView, boats};
    use pup_shared::boat::{AHEAD, looks, seat};
    let (cx, cy) = ((87 + 33) * 16, (58 + 42) * 16 + 4);
    // Where, heading, oars, and who: with a line out or not.
    let fleet = [(-62, -34, 1u8, 6u8, vec![(3usize, None), (8, None)]), (48, 24, 4, RESTS, vec![(0, Some((-52, 34))), (12, Some((-30, -44)))]), (100, -28, 6, 2, vec![(5, None)])];
    let all = presets();
    let arts: Vec<Vec<Canvas>> = fleet.iter().map(|b| b.4.iter().map(|who| art_pup::draw(&all[who.0].1, looks(b.2), Frame::Sit, false)).collect()).collect();
    let (mut pups, mut views) = (Vec::new(), Vec::new());
    for (b, arts) in fleet.iter().zip(&arts) {
        let (at, bob) = ((cx + b.0, cy + b.1), boats::bob(41_300, cx + b.0));
        let first = pups.len();
        for (n, (who, art)) in b.4.iter().zip(arts).enumerate() {
            let (dx, dy) = seat(b.2, n == 1, b.4.len() == 1);
            let (x, y) = (at.0 + dx, at.1 + dy);
            let line = who.1.map(|(dx, dy): (i32, i32)| LineView { bobber: (x + dx, y + dy), colors: all[who.0].1.dye(Slot::Rod), calls: false, fish: None, age: 30.0 });
            pups.push(PupView { x, y, front: y, lift: boats::seat(bob), asks: None, caged: false, art, sitting: true, emote: None, prize: None, exhaling: false, between: None, fled: None, line, cup: None });
        }
        let (ax, ay) = AHEAD[b.2 as usize];
        let wake = (0..if b.3 == RESTS { 0 } else { 31 }).rev().map(|n| n as f32).map(|n| (at.0 as f32 - ax * (17.0 + n * 3.5), at.1 as f32 - ay * (11.0 + n * 3.5), (ax, ay), n / 31.0)).collect();
        views.push(BoatView { at, heading: b.2, stroke: b.3, sitters: (first..pups.len()).collect(), between: None, bob, wake });
    }
    scene.boats = views;
    let corner = scene.corner((cx as f32, cy as f32));
    let view = View { corner: (corner.0 as i32, corner.1 as i32), clock: 41_300, now_ms: 1_795_400_300_000, minute: hour * 60.0, rain: 0.0, me: None, mark: None, deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader: None };
    scene.render(&view, &pups, &[]);
    scene.frame.clone()
}

/// The boats by day and in the evening, and from all sides: with one pup, with
/// two, and the oars of one stroke.
fn boat_sheet() {
    use pup_client::art_boat::{self, RESTS, STROKE, Sitter};
    use pup_shared::boat::{looks, seat};
    let (w, h, top) = (74, 74, 190);
    let mut sheet = filled(8 * w, top + 3 * h, 0x2F6A80);
    let mut scene = Scene::new(8 * w / 2, top);
    for (n, hour) in [12.5, 21.0].into_iter().enumerate() {
        sheet.draw(&boats_at(&mut scene, hour), n as i32 * 4 * w, 0, false);
    }
    let pups = presets();
    for (row, heading) in (0..3).flat_map(|row| (0..8).map(move |n| (row, n))) {
        let middle = (heading * w + w / 2, top + row * h + 50);
        let stroke = if row == 2 { heading as u8 % STROKE } else { RESTS };
        let way = if row == 2 { 0 } else { heading as u8 };
        let art = |n: usize| art_pup::draw(&pups[(n + heading as usize * 2) % pups.len()].1, looks(way), Frame::Sit, false);
        let arts = [art(3), art(8)];
        let all = (0..if row == 0 { 1 } else { 2 }).map(|n| Sitter { art: &arts[n], at: seat(way, n == 1, row == 0) });
        art_boat::draw(&mut sheet, middle, &art_boat::halves(way, stroke), &mut all.collect::<Vec<_>>());
    }
    save(&sheet, 3, "boat.png");
}

/// The games that are played by running about.
fn play() {
    use pup_client::scene::{BubbleView, SparkView};
    let mut scene = Scene::new(300, 170);
    let (x, y) = scene.place.map.spawn;
    let (x, y) = (x, y + 60);
    let mut song = toy(toys::SONG, (x - 60, y));
    song.art = art_toys::draw(&State::new(toys::SONG).unwrap(), Moment { lit: Some(2), ..Default::default() });
    song.glows = Some(art_toys::MUSHROOMS[2]);
    let mut jar = toy(toys::FIREFLY, (x, y));
    jar.spark = Some(SparkView { x: x + 20, y: y + 26, up: 22, bright: 1.0 });
    let mut tub = toy(toys::BUBBLES, (x + 60, y));
    tub.bubbles = (0..12).map(|n| BubbleView { x: x + 60 + (n * 37 % 90) - 40, y: y + n * 13 % 50 - 20, up: 20 + n, size: 3 + n % 4, tint: n as u32 % 4, burst: if n == 5 { 0.5 } else { 0.0 } }).collect();
    let lies = toy(toys::STICK, (x + 20, y + 40));
    let all = [song, jar, tub, lies];
    let mut box_ = toy(toys::JUKEBOX, (x - 20, y + 44));
    box_.art = art_toys::draw(&State::Jukebox { on: true }, Moment { clock: 900, ..Default::default() });
    box_.glows = Some(art_toys::ARCH);
    let all = { let [a, b, c, d] = all; [a, b, c, d, box_] };
    for (name, hour) in [("play_day.png", 13.0), ("play_night.png", 23.0)] {
        shot_with(&mut scene, name, (x, y), hour, 0.0, &[], &all);
    }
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
            "whales" => whales(),
            "sleeper" => {
                sleeper_sheet();
                sleeper_scenes();
                leaps();
            }
            "map" => whole_map(),
            "bridges" => bridges(),
            "depth" => depth(),
            "shops" => shops(),
            "cups" => cups(),
            "harbour" => harbour(),
            "boats" => boat_sheet(),
            "lake" => lake_sheet(),
            "lakes" => lake_scenes(),
            "toys" => toy_sheet(),
            "play" => play(),
            "props" => props(),
            other => eprintln!("unknown preview: {other}"),
        }
    }
}

use pup_shared::fish::{Pattern, Rarity, Shape, Species, Weather};

const PALETTES: [[u32; 3]; 6] = [
    [0xE9A24E, 0xFFF0C8, 0x9C3F4E], [0x6FA8C9, 0xF1F7F5, 0xF2C94C], [0xD96F8E, 0xFFE3E0, 0x4C5B94],
    [0x7DB37A, 0xF3F0C2, 0xB5573A], [0x5B5F97, 0xC9CDEB, 0xFFD98A], [0xF0E6D2, 0xFFFFFF, 0x4A7FA8],
];

fn sample(shape: Shape, pattern: Pattern, colors: [u32; 3]) -> Species {
    Species {
        name: "", shape, pattern, colors, rarity: Rarity::Common, times: 15, zones: 7, weather: Weather::Any,
        min_mm: 1, max_mm: 2,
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
    let plain: Vec<_> = Shape::ALL.iter().enumerate().map(|(n, &s)| sample(s, Pattern::Plain, PALETTES[n % 6])).collect();
    grid(10, &plain, 3, "shapes.png");
    let dark: Vec<_> = Shape::ALL.iter().map(|&s| sample(s, Pattern::Plain, [0x101010; 3])).collect();
    grid(10, &dark, 3, "silhouettes.png");
    let on = [Shape::Cichlid, Shape::Trout, Shape::Shark, Shape::Disc, Shape::Ray, Shape::Seahorse];
    let patterns: Vec<_> = Pattern::ALL.iter().flat_map(|&p| on.iter().enumerate().map(move |(n, &s)| sample(s, p, PALETTES[(n + p as usize) % 6]))).collect();
    grid(12, &patterns, 3, "patterns.png");
}
