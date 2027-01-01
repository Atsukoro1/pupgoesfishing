//! The home of the rod maker, in the light of the game:
//!   cargo run --release -p pup-client --example room_rods

use pup_client::art_pup::{self, FEET, Frame};
use pup_client::art_room::{self, rods};
use pup_client::art_trader::{self, POSES, Pose};
use pup_client::canvas::{Canvas, LIT, OPAQUE, bayer, mix};
use pup_client::light::{lit_by, sky};
use pup_shared::look::{Look, Slot, presets};
use pup_shared::proto::Dir;
use pup_shared::map::Map;
use pup_shared::room::{px, rods::ROOM};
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
    std::fs::write(Path::new("previews").join(name), png).unwrap();
}

fn cut(c: &Canvas, x: i32, y: i32, w: i32, h: i32) -> Canvas {
    let mut part = Canvas::new(w, h);
    part.draw(c, -x, -y, false);
    part
}

fn dressed(breed: usize, hat: u8, body: u8, neck: u8) -> Look {
    let mut look = presets()[breed].1;
    look.put_on(Slot::Hat, hat);
    look.put_on(Slot::Body, body);
    look.put_on(Slot::Neck, neck);
    look
}

/// A pup: where, how it looks, where it looks, and what it does.
type Actor = ((i32, i32), Look, Dir, Frame);

fn cast() -> Vec<Actor> {
    vec![
        (px(ROOM.talk), dressed(2, 1, 0, 2), Dir::Up, Frame::Stand),
        (px(ROOM.seats[0]), dressed(0, 0, 7, 0), Dir::Down, Frame::Sit),
        ((272, 218), dressed(5, 2, 2, 0), Dir::Left, Frame::Stand),
    ]
}

/// How dark it is outside, 1.0 at night, and the minute of the day.
#[derive(Clone, Copy)]
struct Hour(f32, f32);
const EVENING: Hour = Hour(0.85, 19.3 * 60.0);
const DAY: Hour = Hour(0.0, 12.0 * 60.0);

/// As `scene/room.rs` does it.
fn room(pose: Option<Pose>, cast: &[Actor], ms: u32, hour: Hour) -> Canvas {
    let it = art_room::paint(1);
    let mut c = it.back;
    let is_window = |p: u32| p & 255 > p >> 16 & 255;
    let windows: Vec<_> = it.lights.iter().filter(|l| is_window(l.3)).collect();
    for y in 0..c.h {
        for x in 0..c.w {
            let p = c.get(x, y);
            if (LIT..OPAQUE).contains(&p) && is_window(p) && windows.iter().any(|l| (l.0 - x).pow(2) + (l.1 - y).pow(2) < (l.2 * 2 / 3).pow(2)) {
                let light = (p >> 16 & 255) * 3 + (p >> 8 & 255) * 5 + (p & 255) * 2;
                c.glow(x, y, sky(hour.1)[(light / 520).min(4) as usize]);
            }
        }
    }
    for p in c.px.iter_mut().filter(|p| **p < LIT) {
        *p = LIT | 0x3B2C5A;
    }
    let mut all: Vec<(Canvas, i32, i32)> = it.front;
    for (art, x, y) in rods::living(ms) {
        if y == 0 {
            c.draw(&art, x, 0, false);
        } else {
            all.push((art, x, y));
        }
    }
    if let Some(pose) = pose {
        let trader = art_trader::draw(1, pose);
        let (x, y) = px(ROOM.trader);
        all.push((trader.clone(), x - trader.w / 2, y));
    }
    for &((x, y), ref look, dir, frame) in cast {
        for dx in -8..8i32 {
            for dy in -2..3i32 {
                if dx * dx + dy * dy * 9 < 60 && frame != Frame::Sit {
                    c.blend(x + dx, y + dy, 0x2C1650, 84);
                }
            }
        }
        let art = cut(&art_pup::draw(look, dir, frame, false), 0, 0, art_pup::W, FEET.1);
        all.push((art, x - FEET.0, y));
    }
    all.sort_by_key(|a| a.2);
    for (art, x, y) in &all {
        c.draw(art, *x, y - art.h, false);
    }
    let light = |x: i32, y: i32| {
        let mut sum = [[238.0, 158.0], [230.0, 134.0], [236.0, 176.0]].map(|[d, n]: [f32; 2]| d + (n - d) * hour.0);
        let mut add = |lx: i32, ly: i32, r: i32, color: u32, strong: f32| {
            let (dx, dy) = ((x - lx) as f32, (y - ly).abs() as f32 * 1.25);
            let near = (1.0 - (dx * dx + dy * dy).sqrt() / r as f32).max(0.0);
            let level = (near * near * 1.15 * 7.0 * 16.0) as i32;
            if level == 0 {
                return;
            }
            let step = ((level + bayer(x, y)) >> 4 & 15) as f32 / 7.0;
            for (n, s) in sum.iter_mut().enumerate() {
                *s += (color >> (16 - n * 8) & 255) as f32 * strong * step;
            }
        };
        for &(lx, ly, r, color) in &it.lights {
            if is_window(color) {
                add(lx, ly, r, mix(color, sky(hour.1)[3], 200), 0.34 * (1.0 - hour.0) + 0.12);
            } else {
                add(lx, ly, r, color, 0.2 + hour.0 * 0.5);
            }
        }
        for p in cast {
            add(p.0.0, p.0.1 - 16, 34, 0x463E42, hour.0);
        }
        sum.map(|s| s as i32)
    };
    for y in 0..c.h {
        for x in 0..c.w {
            let p = c.get(x, y);
            if p >= OPAQUE {
                c.set(x, y, lit_by(p & 0xFF_FFFF, light(x, y)));
            }
        }
    }
    c
}

/// Everything that is in the way is red; talk yellow, door green, trader
/// purple, seats blue, wares in frames.
fn plan() -> Canvas {
    let mut c = room(None, &[], 0, DAY);
    let map = Map::of_room(1);
    for y in 0..c.h {
        for x in 0..c.w {
            let blocked = ROOM.plan[(y / 16) as usize].as_bytes()[(x / 16) as usize] == b'#';
            if blocked && (x + y) % 3 == 0 {
                c.blend(x, y, 0xFF0000, 150);
            }
            if map.walkable(x, y) && (x % 4, y % 4) == (0, 0) {
                c.set(x, y, 0x60FF90);
            }
        }
    }
    for ware in ROOM.wares {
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
    let seats = ROOM.seats.iter().map(|s| (*s, 0x3060FF));
    for (p, color) in [(ROOM.talk, 0xFFFF00), (ROOM.door, 0x00FF00), (ROOM.trader, 0xFF00FF)].into_iter().chain(seats) {
        let (x, y) = px(p);
        c.rect(x - 1, y - 1, 3, 3, color);
    }
    c
}

/// All the poses of the trader, and two pups beside them.
fn trader() -> Canvas {
    let size = art_trader::draw(1, Pose::Idle);
    let (w, h) = (size.w + 4, size.h + 6);
    let mut sheet = Canvas::new(w * 4, h * 2);
    sheet.rect(0, 0, w * 4, h * 2, 0x8A6A5C);
    for (n, pose) in POSES.into_iter().enumerate() {
        sheet.draw(&art_trader::draw(1, pose), n as i32 % 4 * w + 2, n as i32 / 4 * h + 3, false);
    }
    let pup = art_pup::draw(&dressed(0, 0, 0, 1), Dir::Down, Frame::Stand, false);
    sheet.draw(&pup, w * 3 + 20, h * 2 - pup.h, false);
    sheet
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let full = room(Some(Pose::TalkA), &cast(), 20_000, EVENING);
    match args.first().map_or("", String::as_str) {
        "rough" => save(&full, 3, "soul-rods-rough.png"),
        // A part, enlarged: x y w h.
        "part" => {
            let n: Vec<i32> = args[1..].iter().map(|a| a.parse().unwrap()).collect();
            save(&cut(&full, n[0], n[1], n[2], n[3]), 6, "part.png");
            save(&cut(&room(None, &[], 20_000, EVENING), n[0], n[1], n[2], n[3]), 6, "part-empty.png");
        }
        "parts" => {
            let empty = room(None, &[], 20_000, EVENING);
            for (n, (x, y)) in [(0, 0), (128, 0), (256, 0), (0, 128), (128, 128), (256, 128)].into_iter().enumerate() {
                save(&cut(if n < 3 { &empty } else { &full }, x, y, 128, 128), 7, &format!("part-{n}.png"));
            }
        }
        _ => {}
    }
    if args.first().is_some_and(|a| a == "alive") {
        for n in 0..8 {
            save(&room(Some(Pose::Busy0), &cast(), 2_400 + n * 190, EVENING), 2, &format!("alive-{n}.png"));
            save(&room(None, &[], n * 1_400, EVENING), 2, &format!("swims-{n}.png"));
        }
    }
    save(&full, 3, "soul-rods.png");
    save(&room(None, &[], 20_000, EVENING), 3, "soul-rods-empty.png");
    save(&room(Some(Pose::Busy0), &cast(), 20_000, DAY), 3, "soul-rods-day.png");
    save(&room(Some(Pose::Busy0), &cast(), 20_000, Hour(1.0, 23.5 * 60.0)), 3, "soul-rods-night.png");
    save(&plan(), 3, "soul-rods-plan.png");
    save(&trader(), 6, "soul-rods-trader.png");
}
