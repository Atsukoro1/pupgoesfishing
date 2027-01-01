//! The room of the gardener, to look at without a browser:
//!   cargo run --release -p pup-client --example soul_garden -- [rough]

use pup_client::art_pup::{self, Frame};
use pup_client::art_room;
use pup_client::art_trader::Pose;
use pup_client::canvas::{Canvas, LIT, OPAQUE, mix};
use pup_client::light::lit_by;
use pup_client::scene::room::TraderView;
use pup_client::scene::{PupView, Scene, View};
use pup_shared::look::{Slot, presets};
use pup_shared::map::Map;
use pup_shared::proto::Dir;
use pup_shared::room::{self, ROOMS};

const SHOP: u8 = 3;
/// How much darkness is left around the room.
const AROUND: i32 = 8;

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
    std::fs::write(format!("previews/{name}"), png).unwrap();
    println!("previews/{name} ({w}x{h})");
}

/// Position, breed, hat, direction, sitting.
type Cast = (i32, i32, usize, u8, Dir, bool);

fn shot(scene: &mut Scene, hour: f32, ms: u32, pose: Option<Pose>, cast: &[Cast]) -> Canvas {
    let art: Vec<Canvas> = cast.iter().map(|c| {
        let mut look = presets()[c.2 % presets().len()].1;
        look.put_on(Slot::Hat, c.3);
        art_pup::draw(&look, c.4, if c.5 { Frame::Sit } else { Frame::Stand }, false)
    }).collect();
    let pups: Vec<PupView> = cast.iter().zip(&art).map(|(c, art)| PupView {
        x: c.0, y: c.1, front: c.1, lift: 0, asks: None, caged: false, cup: None, art, sitting: c.5, emote: None, prize: None,
        exhaling: false, between: None, fled: None, line: None,
    }).collect();
    let trader = pose.map(|pose| TraderView { at: room::px(ROOMS[SHOP as usize].trader), pose, exhaling: false });
    let view = View {
        corner: (-AROUND, -AROUND), clock: 41_300, now_ms: 1_795_400_000_000, minute: hour * 60.0, rain: 0.0,
        me: cast.first().map(|c| (c.0, c.1)), mark: None, deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(),
        bell: None, trader,
    };
    scene.render(&view, &pups, &[]);
    let mut frame = scene.frame.clone();
    // Until a helper connects it, what lives is laid over the finished picture.
    for (art, x, y) in art_room::garden::living(ms) {
        for (n, p) in (0..).zip(&art.px).filter(|(_, p)| **p >= LIT) {
            let (px, py) = (x + n % art.w + AROUND, y - art.h + n / art.w + AROUND);
            let hidden = cast.iter().any(|c| c.1 > y && (px - AROUND - c.0).abs() < 12 && (c.1 - 34..c.1).contains(&(py - AROUND)));
            if !hidden {
                frame.set(px, py, if *p >= OPAQUE { lit_by(*p & 0xFF_FFFF, [238, 205, 200]) } else { *p & 0xFF_FFFF });
            }
        }
    }
    frame
}

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let rough = wanted.iter().any(|w| w == "rough");
    let map = Map::of_room(SHOP);
    let (w, h) = (map.w * 16 + AROUND * 2, map.h * 16 + AROUND * 2);
    let mut scene = Scene::new(w, h);
    scene.show_room(Map::of_room(SHOP));
    let it = ROOMS[SHOP as usize];
    let talk = room::px(it.talk);
    let seat = |n: usize| room::px(it.seats[n]);
    let cast = [
        (talk.0, talk.1, 0, 0, Dir::Up, false), (seat(0).0, seat(0).1, 3, 2, Dir::Right, true), (260, 206, 5, 0, Dir::Left, false),
    ];
    if wanted.iter().any(|w| w == "living") {
        // Everything that moves, in six moments one below the other.
        let mut all = Canvas::new(200, 6 * 30);
        all.px.fill(OPAQUE | 0x6A5A50);
        for row in 0..6 {
            let mut x = 2;
            for (art, _, _) in art_room::garden::living(row as u32 * 700) {
                let top = (0..art.h).find(|y| (0..art.w).any(|x| art.solid(x, *y))).unwrap_or(0);
                let mut own = Canvas::new(art.w, 28);
                own.draw(&art, 0, -top, false);
                all.draw(&own, x, row * 30 + 1, false);
                x += art.w + 3;
            }
        }
        save(&all, 8, "garden-living.png");
        return;
    }
    let hour = 18.2;
    let name = if rough { "soul-garden-rough" } else { "soul-garden" };
    save(&shot(&mut scene, hour, 1_000, Some(Pose::Busy1), &cast), 3, &format!("{name}.png"));
    let empty = shot(&mut scene, hour, 1_000, None, &[]);
    save(&empty, 3, &format!("{name}-empty.png"));
    // Parts from close by.
    for (n, (x, y)) in [(0, 0), (136, 0), (272, 0), (0, 136), (136, 136), (272, 136)].into_iter().enumerate() {
        let mut close = Canvas::new(136, 136);
        let all = shot(&mut scene, hour, 1_000, Some(Pose::Busy1), &cast);
        close.draw(&all, -x, -y, false);
        save(&close, 6, &format!("garden-close-{n}.png"));
    }
    for (what, hour) in [("day", 12.0), ("night", 23.5)] {
        save(&shot(&mut scene, hour, 2_000, Some(Pose::Idle), &cast), 2, &format!("garden-{what}.png"));
    }
    let mut plan = empty;
    for (y, x) in (0..map.h * 16).flat_map(|y| (0..map.w * 16).map(move |x| (y, x))) {
        let blocked = it.plan[(y / 16) as usize].as_bytes()[(x / 16) as usize] == b'#';
        let grid = x % 16 == 0 || y % 16 == 0;
        let (px, py) = (x + AROUND, y + AROUND);
        let p = plan.get(px, py) & 0xFF_FFFF;
        let p = if blocked { mix(p, 0xE03050, 110) } else if map.walkable(x, y) { mix(p, 0x60FF90, 40) } else { p };
        plan.set(px, py, if grid { mix(p, 0, 70) } else { p });
    }
    let mut dot = |at: (f32, f32), color: u32| {
        let (x, y) = room::px(at);
        plan.ellipse((x + AROUND) as f32, (y + AROUND) as f32, 3.0, 3.0, color);
    };
    dot(it.door, 0xFFFFFF);
    dot(it.talk, 0x40C0FF);
    dot(it.trader, 0xFF8020);
    it.seats.iter().for_each(|s| dot(*s, 0xFFE040));
    for ware in it.wares {
        let ((x, y), (w, h)) = (room::px(ware.at), room::px(ware.size));
        let (l, t) = (x - w / 2 + AROUND, y - h + AROUND);
        for (a, b) in [((l, t), (l + w, t)), ((l, t + h), (l + w, t + h)), ((l, t), (l, t + h)), ((l + w, t), (l + w, t + h))] {
            plan.line(a, b, 0xFFFFFF);
        }
    }
    save(&plan, 3, "soul-garden-plan.png");
}
