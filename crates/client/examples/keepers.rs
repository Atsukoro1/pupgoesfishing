//! Sheets of three traders and their shops, to look at without a browser:
//!   cargo run --release -p pup-client --example keepers

use pup_client::art_pup::{self, FEET, Frame};
use pup_client::art_trader::{self, Pose};
use pup_client::art_props;
use pup_client::art_toys::{self, Moment};
use pup_client::canvas::{Canvas, OPAQUE};
use pup_client::scene::room::TraderView;
use pup_client::scene::{PupView, Scene, View};
use pup_shared::look::{Look, presets};
use pup_shared::map::{Map, Prop};
use pup_shared::proto::Dir;
use pup_shared::room;
use pup_shared::toys::State;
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


const POSES: [Pose; 7] = [Pose::Idle, Pose::Blink, Pose::TalkA, Pose::TalkB, Pose::Happy, Pose::Busy0, Pose::Busy1];

fn breed(n: usize) -> Look {
    presets()[n % presets().len()].1
}

/// All poses in two rows, with real pups beside them.
fn trader(name: &str, draw: fn(Pose) -> Canvas) {
    let one = draw(Pose::Idle);
    let wide = one.w + 2;
    let mut c = Canvas::new(wide * 4 + 76, (one.h + 6) * 2);
    c.px.fill(OPAQUE | 0xC79A86);
    for (n, pose) in POSES.into_iter().enumerate() {
        let n = n as i32;
        let (x, y) = (2 + n % 4 * wide + n / 4 * wide / 2, 3 + n / 4 * (one.h + 6));
        c.draw(&draw(pose), x, y, false);
    }
    for (n, (x, row)) in [(wide * 4 + 20, 1), (wide * 4 + 54, 1), (wide * 4 + 20, 2), (wide * 4 + 54, 2)].into_iter().enumerate() {
        let pup = art_pup::draw(&breed([0, 3, 5, 8][n]), [Dir::Down, Dir::Left][n % 2], Frame::Stand, false);
        c.draw(&pup, x - FEET.0, row * (one.h + 6) - 4 - FEET.1, false);
    }
    save(&c, 6, &format!("trader-{name}.png"));
}

fn px((x, y): (f32, f32)) -> (i32, i32) {
    ((x * 16.0) as i32, (y * 16.0) as i32)
}

/// A room as the game shows it, with its trader and three pups in it. With
/// `plan` everything that is in the way is red, and what one can click green.
fn room(shop: u8, hour: f32, plan: bool, pose: Pose) -> Canvas {
    let place = room::ROOMS[shop as usize];
    let map = Map::of_room(shop);
    let (wide, high) = (map.w * 16, map.h * 16);
    let mut scene = Scene::new(wide, high);
    scene.show_room(map);
    let (one, two) = (px(place.talk), px(place.seats[0]));
    let cast = [(0, one, Dir::Up, Frame::Stand), (5, two, Dir::Right, Frame::Sit), (8, (168, 152), Dir::Down, Frame::Stand)];
    let art: Vec<Canvas> = cast.iter().map(|c| art_pup::draw(&breed(c.0), c.2, c.3, false)).collect();
    let pups: Vec<PupView> = cast
        .iter()
        .zip(&art)
        .map(|(c, art)| PupView {
            x: c.1.0, y: c.1.1, art, sitting: c.3 == Frame::Sit, line: None, fled: None, emote: None, prize: None,
            exhaling: false, between: None, front: c.1.1, lift: 0, asks: None, caged: false, cup: None,
        })
        .collect();
    let trader = Some(TraderView { at: px(place.trader), pose, exhaling: false });
    let view = View {
        corner: (0, 0), clock: 41_300, now_ms: 0, minute: hour * 60.0, rain: 0.0, me: Some(one), mark: None,
        deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader,
    };
    scene.render(&view, &pups, &[]);
    let mut c = scene.frame.clone();
    if plan {
        for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))) {
            if place.plan[y as usize / 16].as_bytes()[x as usize / 16] == b'#' && (x + y) % 2 == 0 {
                c.blend(x, y, 0xFF2020, 130);
            }
        }
        for ware in place.wares {
            let ((x, y), (w, h)) = (px(ware.at), px(ware.size));
            for dx in 0..=w {
                c.set(x - w / 2 + dx, y, 0x40FF60);
                c.set(x - w / 2 + dx, y - h, 0x40FF60);
            }
            for dy in 0..=h {
                c.set(x - w / 2, y - dy, 0x40FF60);
                c.set(x - w / 2 + w, y - dy, 0x40FF60);
            }
        }
    }
    c
}

/// Toys as they stand in the shop, and furniture, each with its number.
fn goods() {
    let mut art: Vec<(String, Canvas)> = Vec::new();
    for n in 0..5 {
        art.push((format!("toy {n}"), art_toys::draw(&State::new(n).unwrap(), Moment::default())));
    }
    for kind in [
        Prop::Pot, Prop::FlowerBed, Prop::Lamp, Prop::Clock, Prop::Cushion, Prop::TeaTable, Prop::Stool, Prop::Rug,
        Prop::BirdHouse, Prop::Candles, Prop::Shelf, Prop::Stove, Prop::Tank, Prop::Table, Prop::Pinwheel, Prop::Crate,
    ] {
        for look in 0..art_props::looks(kind) {
            art.push((format!("{kind:?} {look}"), art_props::draw(kind, look).art));
        }
    }
    let mut c = Canvas::new(480, 400);
    c.px.fill(OPAQUE | 0x8A6A78);
    let (mut x, mut y, mut tall) = (4, 4, 0);
    for (name, one) in &art {
        if x + one.w > 476 {
            (x, y, tall) = (4, y + tall + 4, 0);
        }
        println!("{name}: {}x{} at {x},{y}", one.w, one.h);
        c.draw(one, x, y, false);
        x += one.w + 4;
        tall = tall.max(one.h);
    }
    save(&c, 4, "goods.png");
}

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let on = |name: &str| wanted.is_empty() || wanted.iter().any(|w| w == name);
    if wanted.iter().any(|w| w == "goods") {
        goods();
    }
    let mut all = Canvas::new(40 * 8, 50 * 3);
    all.px.fill(OPAQUE | 0xC79A86);
    if on("pups") {
        for n in 0..24 {
            let dir = if n < 16 { Dir::Down } else { Dir::Right };
            all.draw(&art_pup::draw(&breed(n), dir, Frame::Stand, false), n as i32 % 8 * 40, n as i32 / 8 * 50, false);
        }
        save(&all, 6, "pups.png");
    }
    for (name, draw) in [
        ("toys", art_trader::toys::draw as fn(Pose) -> Canvas),
        ("garden", art_trader::garden::draw),
        ("tea", art_trader::tea::draw),
    ] {
        if on(name) {
            trader(name, draw);
            let shop = ["tailor", "rods", "toys", "garden", "tea"].iter().position(|n| *n == name).unwrap() as u8;
            save(&room(shop, 18.9, false, Pose::Idle), 3, &format!("room-{name}.png"));
            save(&room(shop, 12.0, false, Pose::Busy1), 3, &format!("room-{name}-day.png"));
            save(&room(shop, 23.5, false, Pose::TalkB), 3, &format!("room-{name}-night.png"));
            save(&room(shop, 12.0, true, Pose::Happy), 3, &format!("room-{name}-plan.png"));
        }
    }
}
