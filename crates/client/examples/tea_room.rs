//! The room of the tea lady, in the light of the game:
//!   cargo run --release -p pup-client --example tea_room [what]

use pup_client::art_pup::{self, FEET, Frame};
use pup_client::art_room;
use pup_client::art_trader::{self, POSES, Pose};
use pup_client::canvas::{Canvas, LIT, OPAQUE, bayer, mix};
use pup_client::light::{lit_by, sky};
use pup_shared::look::presets;
use pup_shared::proto::Dir;
use pup_shared::room::{self, px};
use std::path::Path;

const SHOP: u8 = 4;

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
    println!("previews/{name}");
}

fn is_window(color: u32) -> bool {
    color & 255 > color >> 16 & 255
}

fn places(w: i32, h: i32) -> impl Iterator<Item = (i32, i32)> {
    (0..h).flat_map(move |y| (0..w).map(move |x| (x, y)))
}

struct Shot {
    minute: f32,
    /// 0.0 by day to 1.0 in the night, as the game reckons it.
    night: f32,
    pose: Option<Pose>,
    pups: Vec<(usize, (i32, i32), Dir, Frame)>,
    clock: u32,
}

/// The same as `Scene::render_room` does.
fn render(shot: &Shot) -> Canvas {
    let place = room::ROOMS[SHOP as usize];
    let painted = art_room::paint(SHOP);
    let mut back = painted.back;
    let tones = sky(shot.minute);
    for (x, y) in places(back.w, back.h) {
        let p = back.get(x, y);
        let near = |l: &&(i32, i32, i32, u32)| is_window(l.3) && (l.0 - x).pow(2) + (l.1 - y).pow(2) < (l.2 * 2 / 3).pow(2);
        if (LIT..OPAQUE).contains(&p) && is_window(p) && painted.lights.iter().any(|l| near(&l)) {
            let light = (p >> 16 & 255) * 3 + (p >> 8 & 255) * 5 + (p & 255) * 2;
            back.glow(x, y, tones[(light / 520).min(4) as usize]);
        }
    }
    let mut c = Canvas::new(back.w, back.h);
    c.px.fill(LIT | 0x3B2C5A);
    c.draw(&back, 0, 0, false);
    let mut things = painted.front;
    let alive = art_room::tea::living(shot.clock);
    for (art, x, y) in alive.iter().filter(|a| a.2 == 0) {
        c.draw(art, *x, *y, false);
    }
    things.extend(alive.into_iter().filter(|a| a.2 > 0));
    let mut order: Vec<(i32, i32, Canvas, i32, i32)> = things.into_iter().map(|(art, x, y)| (y, 1, art.clone(), x, y - art.h)).collect();
    if let Some(pose) = shot.pose {
        let (x, y) = px(place.trader);
        let art = art_trader::draw(SHOP, pose);
        order.push((y, 0, art.clone(), x - art.w / 2, y - art.h));
    }
    for (n, (x, y), dir, frame) in &shot.pups {
        let art = art_pup::draw(&presets()[*n].1, *dir, *frame, false);
        order.push((*y, 0, art, x - FEET.0, y - FEET.1));
    }
    order.sort_by_key(|o| (o.0, o.1));
    for (_, _, art, x, y) in &order {
        c.draw(art, *x, *y, false);
    }
    // The light.
    const DAY: [f32; 3] = [238.0, 230.0, 236.0];
    const NIGHT: [f32; 3] = [158.0, 134.0, 176.0];
    let night = shot.night;
    let mut glow = vec![std::array::from_fn::<i32, 3, _>(|n| (DAY[n] + (NIGHT[n] - DAY[n]) * night) as i32); c.px.len()];
    let noon = sky(shot.minute)[3];
    let mut shine = |cx: i32, cy: i32, radius: i32, color: [f32; 3]| {
        for (x, y) in places(c.w, c.h) {
            let (dx, dy) = ((x - cx) as f32, (y - cy) as f32 * 1.25);
            let near = (1.0 - dx.hypot(dy) / radius as f32).max(0.0);
            let level = (near * near * 1.15 * 112.0) as i32;
            if level > 0 {
                let step = ((level + bayer(x, y)) >> 4 & 15) as f32 / 7.0;
                for n in 0..3 {
                    glow[(y * c.w + x) as usize][n] += (color[n] * step) as i32;
                }
            }
        }
    };
    for &(x, y, radius, color) in &painted.lights {
        let (color, strength) = if is_window(color) { (mix(color, noon, 200), 0.34 * (1.0 - night) + 0.12) } else { (color, 0.2 + night * 0.5) };
        shine(x, y, radius, [16, 8, 0].map(|s| (color >> s & 255) as f32 * strength));
    }
    for p in &shot.pups {
        shine(p.1.0, p.1.1 - 16, 34, [70.0, 62.0, 66.0].map(|v| v * night));
    }
    for (p, light) in c.px.iter_mut().zip(&glow) {
        if *p >= OPAQUE {
            *p = OPAQUE | lit_by(*p & 0xFF_FFFF, *light);
        }
    }
    c
}

fn crop(c: &Canvas, x: i32, y: i32, w: i32, h: i32) -> Canvas {
    let mut out = Canvas::new(w, h);
    for (px, py) in places(w, h) {
        out.px[(py * w + px) as usize] = c.get(x + px, y + py);
    }
    out
}

fn plan(c: &mut Canvas) {
    let place = room::ROOMS[SHOP as usize];
    for (x, y) in places(c.w, c.h) {
        if place.plan[y as usize / 16].as_bytes()[x as usize / 16] == b'#' && (x + y) % 2 == 0 {
            c.blend(x, y, 0xFF2020, 150);
        }
    }
    let mut cross = |p: (f32, f32), color: u32| {
        let (x, y) = px(p);
        for d in -4..=4 {
            c.set(x + d, y, color);
            c.set(x, y + d, color);
        }
    };
    place.seats.iter().for_each(|s| cross(*s, 0x50E0FF));
    cross(place.talk, 0xFFFF40);
    cross(place.door, 0xFFFFFF);
    cross(place.trader, 0xFF50FF);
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let what = args.first().map_or("all", String::as_str);
    let place = room::ROOMS[SHOP as usize];
    let seat = |n: usize| px(place.seats[n]);
    let guests = vec![
        (0, px(place.talk), Dir::Up, Frame::Stand),
        (5, seat(0), Dir::Down, Frame::Sit),
        (8, seat(3), Dir::Down, Frame::Sit),
    ];
    let clock = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(4_000);
    let evening = |pose, pups| Shot { minute: 19.3 * 60.0, night: 0.55, pose, pups, clock };
    let full = evening(Some(Pose::Busy1), guests.clone());
    let empty = evening(None, vec![]);
    match what {
        "round" => save(&render(&full), 3, "round.png"),
        "crops" => {
            let c = render(&full);
            for (n, (x, y)) in [(0, 0), (128, 0), (256, 0), (0, 120), (128, 120), (256, 120)].into_iter().enumerate() {
                save(&crop(&c, x, y, 128, 120), 7, &format!("crop{n}.png"));
            }
        }
        "crop" => {
            let n: Vec<i32> = args[2..].iter().map(|a| a.parse().unwrap()).collect();
            let c = render(if n.len() > 5 { &empty } else { &full });
            save(&crop(&c, n[0], n[1], n[2], n[3]), n[4], "crop.png");
        }
        "hours" => {
            let all: Vec<_> = (1..6).map(|n| (8, seat(n - 1), [Dir::Down, Dir::Down, Dir::Right, Dir::Left, Dir::Right][n - 1], Frame::Sit)).collect();
            save(&render(&Shot { minute: 12.0 * 60.0, night: 0.0, pose: Some(Pose::Idle), pups: all.clone(), clock }), 2, "soul-tea-noon.png");
            save(&render(&Shot { minute: 23.0 * 60.0, night: 1.0, pose: Some(Pose::Happy), pups: all, clock }), 2, "soul-tea-night.png");
        }
        "trader" => {
            let one = art_trader::draw(SHOP, Pose::Idle);
            let mut c = Canvas::new((one.w + 4) * 7, one.h + 4);
            c.px.fill(OPAQUE | 0x6A5A9A);
            for (n, pose) in POSES.into_iter().enumerate() {
                c.draw(&art_trader::draw(SHOP, pose), 2 + n as i32 * (one.w + 4), 2, false);
            }
            save(&c, 3, "trader-tea.png");
        }
        "time" => {
            let start = std::time::Instant::now();
            let painted = art_room::paint(SHOP);
            println!("the room takes {:?}, {} pictures in front", start.elapsed(), painted.front.len());
            let start = std::time::Instant::now();
            let n: usize = (0..1_000).map(|n| art_room::tea::living(n * 16).len()).sum();
            println!("what moves takes {:?} a frame, {} pictures", start.elapsed() / 1_000, n / 1_000);
        }
        "living" => {
            let mut sheet = Canvas::new(150 * 4, 110 * 2);
            for n in 0..8 {
                let c = render(&Shot { minute: 19.3 * 60.0, night: 0.55, pose: Some(Pose::Idle), pups: vec![], clock: n as u32 * 1_500 });
                sheet.draw(&crop(&c, 120, 0, 148, 108), n % 4 * 150, n / 4 * 110, false);
            }
            save(&sheet, 3, "living.png");
        }
        _ => {
            save(&render(&full), 3, "soul-tea.png");
            save(&render(&empty), 3, "soul-tea-empty.png");
            let mut c = render(&empty);
            plan(&mut c);
            save(&c, 3, "soul-tea-plan.png");
        }
    }
}
