//! The burrow of the tailor as the game shows it, and parts of it enlarged:
//!   cargo run --release -p pup-client --example soul_tailor [rough]

use pup_client::art_pup::{self, FEET, Frame};
use pup_client::art_room;
use pup_client::art_trader::{self, Pose};
use pup_client::canvas::{Canvas, LIT, OPAQUE, bayer};
use pup_client::light::lit_by;
use pup_client::scene::room::TraderView;
use pup_client::scene::{PupView, Scene, View};
use pup_shared::look::{Look, Slot, presets};
use pup_shared::map::Map;
use pup_shared::proto::Dir;
use pup_shared::room::{ROOMS, px};
use std::path::Path;

/// Writes an uncompressed PNG of a part, enlarged `zoom` times.
fn save(c: &Canvas, (left, top, w, h): (i32, i32, i32, i32), zoom: i32, name: &str) {
    let (w, h) = (w * zoom, h * zoom);
    let mut raw = Vec::with_capacity(((w * 3 + 1) * h) as usize);
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let p = c.get(left + x / zoom, top + y / zoom);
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
    println!("{}", path.display());
}

/// All pixels of a picture of this size.
fn grid(w: i32, h: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)))
}

fn dressed(breed: usize, hat: u8, body: u8, neck: u8) -> Look {
    let mut look = presets()[breed].1;
    look.put_on(Slot::Hat, hat);
    look.put_on(Slot::Body, body);
    look.put_on(Slot::Neck, neck);
    look
}

type Cast = ((f32, f32), Look, Dir, Frame);

/// As `scene::room` puts it together. `dark` is 0.0 by day and 1.0 at night.
fn show(pose: Option<Pose>, cast: &[Cast], dark: Option<f32>, ms: u32) -> Canvas {
    let room = ROOMS[0];
    let it = art_room::paint(0);
    let mut c = it.back;
    let mut all = it.front;
    all.extend(art_room::tailor::living(ms));
    for (at, _, _, _) in cast {
        let (x, y) = px(*at);
        for (dx, dy) in (-3..4).flat_map(|dy: i32| (-9..10).map(move |dx: i32| (dx, dy))) {
            if dx * dx + dy * dy * 9 < 70 {
                c.blend(x + dx, y + dy, 0x2C1650, 84);
            }
        }
    }
    for (at, look, dir, frame) in cast {
        let (x, y) = px(*at);
        let mut art = Canvas::new(art_pup::W, FEET.1);
        art.draw(&art_pup::draw(look, *dir, *frame, false), 0, 0, false);
        all.push((art, x - FEET.0, y));
    }
    if let Some(pose) = pose {
        let art = art_trader::draw(0, pose);
        let (x, y) = px(room.trader);
        let left = x - art.w / 2;
        all.insert(0, (art, left, y));
    }
    all.sort_by_key(|a| a.2);
    for (art, x, y) in &all {
        c.draw(art, *x, y - art.h, false);
    }
    let Some(dark) = dark else { return c };
    let (day, night) = ([238.0f32, 230.0, 236.0], [158.0f32, 134.0, 176.0]);
    for (x, y) in grid(c.w, c.h) {
        let p = c.get(x, y);
        if p < OPAQUE {
            continue;
        }
        let mut light: [f32; 3] = std::array::from_fn(|n| day[n] + (night[n] - day[n]) * dark);
        let pups = cast.iter().map(|k| (px(k.0).0, px(k.0).1 - 16, 34, 0x464242, dark));
        for (lx, ly, r, color, s) in it.lights.iter().map(|l| (l.0, l.1, l.2, l.3, 0.2 + dark * 0.5)).chain(pups) {
            let d = ((x - lx) as f32).hypot((y - ly) as f32 * 1.25) / r as f32;
            let near = (1.0 - d).max(0.0);
            let level = (((near * near * 1.15 * 112.0) as i32 + bayer(x, y)) >> 4) as f32 / 7.0;
            for (n, l) in light.iter_mut().enumerate() {
                *l += (color >> (16 - n * 8) & 255) as f32 * s * level;
            }
        }
        c.set(x, y, lit_by(p & 0xFF_FFFF, light.map(|l| l as i32)));
    }
    c
}

fn plan() -> Canvas {
    let room = ROOMS[0];
    let map = Map::of_room(0);
    let mut c = show(Some(Pose::Idle), &[], None, 0);
    for (x, y) in grid(c.w, c.h) {
        let blocked = room.plan[(y / 16) as usize].as_bytes()[(x / 16) as usize] == b'#';
        if blocked && (x + y) % 3 == 0 {
            c.blend(x, y, 0xFF2020, 150);
        } else if map.walkable(x, y) && (x + y) % 4 == 0 {
            c.blend(x, y, 0x40FF80, 110);
        }
    }
    for ware in room.wares {
        let ((x, y), (w, h)) = (px(ware.at), px(ware.size));
        for k in 0..w {
            c.set(x - w / 2 + k, y, 0x00FFFF);
            c.set(x - w / 2 + k, y - h, 0x00FFFF);
        }
        for k in 0..h {
            c.set(x - w / 2, y - k, 0x00FFFF);
            c.set(x + w / 2, y - k, 0x00FFFF);
        }
    }
    let points = [(room.talk, 0xFFFF00), (room.door, 0x00FF00), (room.trader, 0xFF00FF)];
    for (p, color) in points.into_iter().chain(room.seats.iter().map(|s| (*s, 0x40A0FF))) {
        let (x, y) = px(p);
        c.rect(x - 2, y - 2, 5, 5, 0x000000);
        c.rect(x - 1, y - 1, 3, 3, color);
    }
    c
}

/// The room through the eyes of the game itself.
fn in_the_game(cast: &[Cast], hour: f32, name: &str) {
    let room = ROOMS[0];
    let mut scene = Scene::new(480, 270);
    scene.show_room(Map::of_room(0));
    let art: Vec<Canvas> = cast.iter().map(|k| art_pup::draw(&k.1, k.2, k.3, false)).collect();
    let pups: Vec<PupView> = (cast.iter().zip(&art))
        .map(|(k, art)| {
            let (x, y) = px(k.0);
            let sitting = k.3 == Frame::Sit;
            PupView {
                x, y, art, sitting, front: y, lift: 0, asks: None, caged: false, cup: None, emote: None, prize: None,
                exhaling: false, between: None, fled: None, line: None,
            }
        })
        .collect();
    let corner = ((22 * 16 - 480) / 2, (15 * 16 - 270) / 2);
    let trader = Some(TraderView { at: px(room.trader), pose: Pose::Idle, exhaling: false });
    let view = View {
        corner, clock: 41_300, now_ms: 1_795_400_000_000, minute: hour * 60.0, rain: 0.0, me: cast.first().map(|k| px(k.0)), mark: None,
        deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader,
    };
    scene.render(&view, &pups, &[]);
    save(&scene.frame, (0, 0, 480, 270), 3, name);
}

fn main() {
    let room = ROOMS[0];
    let cast: Vec<Cast> = vec![
        (room.talk, dressed(2, 1, 0, 2), Dir::Up, Frame::Stand),
        (room.seats[0], dressed(0, 0, 7, 0), Dir::Down, Frame::Sit),
        ((9.3, 12.1), dressed(5, 2, 2, 0), Dir::Left, Frame::Stand),
    ];
    let all = |c: &Canvas| (0, 0, c.w, c.h);
    let name = |n: &str| match std::env::args().nth(1).as_deref() {
        Some("rough") => format!("soul-tailor-rough{n}.png"),
        _ => format!("soul-tailor{n}.png"),
    };
    let full = show(Some(Pose::Busy0), &cast, Some(1.0), 900);
    save(&full, all(&full), 3, &name(""));
    let empty = show(None, &[], Some(1.0), 900);
    save(&empty, all(&empty), 3, &name("-empty"));
    let plan = plan();
    save(&plan, all(&plan), 3, &name("-plan"));
    let raw = show(None, &[], None, 900);
    save(&raw, all(&raw), 3, "raw.png");
    for (n, part) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)].into_iter().enumerate() {
        save(&full, (part.0 * 116, part.1 * 120, 120, 120), 6, &format!("part-{n}.png"));
    }
    save(&full, (150, 62, 112, 100), 8, "her.png");
    let seats: Vec<Cast> = (room.seats.iter().enumerate())
        .map(|(n, s)| (*s, dressed(n * 2 + 1, n as u8, n as u8, 0), Dir::Down, Frame::Sit))
        .collect();
    let day = show(Some(Pose::TalkB), &seats, Some(0.0), 400);
    save(&day, all(&day), 3, "day.png");
    reached();
    let mut poses = Canvas::new(7 * 58, 58);
    for (n, pose) in art_trader::POSES.into_iter().enumerate() {
        for (x, y) in grid(58, 58) {
            poses.set(n as i32 * 58 + x, y, 0x722842);
        }
        poses.draw(&art_trader::draw(0, pose), n as i32 * 58 + 1, 2, false);
    }
    save(&poses, all(&poses), 4, "poses.png");
    in_the_game(&cast, 20.5, "game-evening.png");
    in_the_game(&cast, 12.0, "game-day.png");
    assert!(it_glows(&full));
    // The moving pictures, one above the other, and how long it takes to paint.
    let mut strip = Canvas::new(8 * 64, 120);
    for n in 0..8 {
        let now = show(Some([Pose::Busy0, Pose::Busy1][n as usize % 2]), &[], Some(1.0), n * 260);
        for (x, y) in grid(64, 120) {
            strip.set(n as i32 * 64 + x, y, now.get(if y < 60 { 138 } else { 228 } + x, y % 60 + if y < 60 { 40 } else { 56 }));
        }
    }
    save(&strip, all(&strip), 3, "living.png");
    let began = std::time::Instant::now();
    let it = art_room::paint(0);
    println!("painted in {:?}, {} in front", began.elapsed(), it.front.len());
}

/// From where one talks to her, one gets to the door and to every seat, and
/// there is room for six pups that do not step on each other.
fn reached() {
    let (room, map) = (ROOMS[0], Map::of_room(0));
    let mut seen = std::collections::HashSet::new();
    let mut todo = vec![px(room.talk)];
    while let Some((x, y)) = todo.pop() {
        if map.walkable(x, y) && seen.insert((x, y)) {
            todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
        }
    }
    for p in room.seats.iter().chain([&room.door]) {
        assert!(seen.contains(&px(*p)), "{p:?} is out of reach");
    }
    let mut stand: Vec<(i32, i32)> = Vec::new();
    for p in map_order(&seen) {
        if stand.iter().all(|s| (s.0 - p.0).abs() >= 24 || (s.1 - p.1).abs() >= 16) {
            stand.push(p);
        }
    }
    println!("door and {} seats reached, {} pups have room", room.seats.len(), stand.len());
}

fn map_order(seen: &std::collections::HashSet<(i32, i32)>) -> Vec<(i32, i32)> {
    let mut all: Vec<_> = seen.iter().copied().collect();
    all.sort_by_key(|p| (p.1, p.0));
    all
}

fn it_glows(c: &Canvas) -> bool {
    c.px.iter().any(|p| *p >= LIT)
}
