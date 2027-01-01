//! Sheets of the tailor and the rod maker, and of their rooms:
//!   cargo run --release -p pup-client --example tailor_rods

use pup_client::art_pup::{self, FEET, Frame};
use pup_client::art_trader::{self, POSES, Pose};
use pup_client::art_room;
use pup_client::canvas::Canvas;
use pup_client::scene::room::TraderView;
use pup_client::scene::{PupView, Scene, View};
use pup_shared::look::{Look, Slot, presets};
use pup_shared::map::Map;
use pup_shared::proto::Dir;
use pup_shared::room::{ROOMS, px};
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


fn dressed(breed: usize, hat: u8, body: u8, neck: u8) -> Look {
    let mut look = presets()[breed].1;
    look.put_on(Slot::Hat, hat);
    look.put_on(Slot::Body, body);
    look.put_on(Slot::Neck, neck);
    look
}

fn pup(c: &mut Canvas, look: &Look, (x, y): (i32, i32), dir: Dir, frame: Frame) {
    c.draw(&art_pup::draw(look, dir, frame, false), x - FEET.0, y - FEET.1, false);
}

/// All poses of a trader in two rows, with two pups beside.
fn trader(name: &str, draw: fn(Pose) -> Canvas) {
    let size = draw(Pose::Idle);
    let (w, h) = (size.w + 2, size.h + 6);
    let mut sheet = Canvas::new(w * 4 + 76, h * 2);
    for y in 0..sheet.h {
        for x in 0..sheet.w {
            sheet.set(x, y, if (x / 8 + y / 8) % 2 == 0 { 0xC9A48C } else { 0xC29C86 });
        }
    }
    for (n, pose) in POSES.into_iter().enumerate() {
        let art = draw(pose);
        assert_eq!((art.w, art.h), (size.w, size.h));
        sheet.draw(&art, n as i32 % 4 * w, n as i32 / 4 * h + 3, false);
    }
    for (row, (a, b)) in [(dressed(0, 0, 0, 1), dressed(5, 2, 7, 0)), (dressed(3, 0, 2, 0), dressed(2, 1, 0, 2))].iter().enumerate() {
        let y = row as i32 * h + h - 5;
        pup(&mut sheet, a, (w * 4 + 20, y), Dir::Down, Frame::Stand);
        pup(&mut sheet, b, (w * 4 + 54, y), Dir::Down, Frame::Talk);
    }
    save(&sheet, 6, &format!("trader-{name}.png"));
}

/// A room as the game shows it, with its trader and pups in it.
fn room(shop: u8, pose: Pose, hour: f32, cast: &[(f32, f32, Look, Dir, Frame)], name: &str) {
    let map = Map::of_room(shop);
    let (w, h) = (map.w * 16 + 32, map.h * 16 + 24);
    let mut scene = Scene::new(w, h);
    scene.show_room(map);
    let art: Vec<Canvas> = cast.iter().map(|c| art_pup::draw(&c.2, c.3, c.4, false)).collect();
    let pups: Vec<PupView> = (cast.iter().zip(&art))
        .map(|(c, art)| {
            let (x, y) = px((c.0, c.1));
            PupView {
                x, y, front: y, lift: 0, asks: None, caged: false, cup: None, art, sitting: c.4 == Frame::Sit, line: None,
                fled: None, emote: None, prize: None, exhaling: false, between: None,
            }
        })
        .collect();
    let trader = TraderView { at: px(ROOMS[shop as usize].trader), pose, exhaling: false };
    let view = View {
        corner: (-16, -8), clock: 41_300, now_ms: 1_795_400_300_000, minute: hour * 60.0, rain: 0.0, me: None, mark: None,
        deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader: Some(trader),
    };
    scene.render(&view, &pups, &[]);
    save(&scene.frame, 3, &format!("room-{name}.png"));
}

/// The bare picture of a room: what is in the way is red, wares have frames,
/// and points are where the trader, those who talk and those who sit are.
fn plan(shop: u8, name: &str) {
    let (room, it) = (ROOMS[shop as usize], art_room::paint(shop));
    let (mut c, trader, at) = (it.back, art_trader::draw(shop, Pose::Idle), px(room.trader));
    c.draw(&trader, at.0 - trader.w / 2, at.1 - trader.h, false);
    for (art, x, y) in &it.front {
        c.draw(art, *x, y - art.h, false);
    }
    for (x, y) in (0..c.h).flat_map(|y| (0..room.plan[0].len() as i32 * 16).map(move |x| (x, y))) {
        if room.plan[(y / 16) as usize].as_bytes()[(x / 16) as usize] == b'#' && (x + y) % 3 == 0 {
            c.blend(x, y, 0xFF0000, 150);
        }
    }
    for ware in room.wares {
        let ((x, y), (w, h)) = (px(ware.at), px(ware.size));
        let (left, right) = (x - w / 2, x + w / 2);
        for (from, to) in [((left, y), (right, y)), ((left, y - h), (right, y - h)), ((left, y), (left, y - h)), ((right, y), (right, y - h))] {
            c.line(from, to, 0x00FFFF);
        }
    }
    let points = [(room.talk, 0xFFFF00), (room.door, 0x00FF00), (room.trader, 0xFF00FF)];
    for (p, color) in points.into_iter().chain(room.seats.iter().map(|s| (*s, 0x0000FF))) {
        let (x, y) = px(p);
        c.rect(x - 1, y - 1, 3, 3, color);
    }
    save(&c, 3, &format!("room-{name}-plan.png"));
}

fn rooms() {
    let cast = |talk: (f32, f32), seat: (f32, f32)| {
        vec![
            (talk.0, talk.1, dressed(2, 1, 0, 2), Dir::Up, Frame::Stand),
            (seat.0, seat.1, dressed(0, 0, 7, 0), Dir::Down, Frame::Sit),
            (talk.0 + 4.0, talk.1 + 1.6, dressed(5, 2, 2, 0), Dir::Left, Frame::Stand),
        ]
    };
    for (shop, name) in [(0, "tailor"), (1, "rods")] {
        let room_of = ROOMS[shop as usize];
        let cast = cast(room_of.talk, room_of.seats[0]);
        room(shop, Pose::TalkA, 21.0, &cast, name);
        room(shop, Pose::Busy1, 13.0, &cast, &format!("{name}-day"));
        room(shop, Pose::Happy, 18.6, &cast, &format!("{name}-dusk"));
        plan(shop, name);
    }
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    if only != "rooms" {
        trader("tailor", art_trader::tailor::draw);
        trader("rods", art_trader::rods::draw);
    }
    if only != "traders" {
        rooms();
    }
}
