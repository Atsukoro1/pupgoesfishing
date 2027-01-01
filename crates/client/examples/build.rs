//! Writes pictures of an isle and of the building mode to `previews/`:
//!   cargo run --release -p pup-client --example build -- day night tools items

use pup_client::app::App;
use pup_client::canvas::{Canvas, OPAQUE, mix};
use pup_client::scene::sample;
use pup_shared::isle::{Edit, ISLE_SLOT, ITEMS, Isle, NO_FISH, Rules, Thing};
use pup_shared::look::presets;
use pup_shared::map::{TILE, Tile};
use pup_shared::proto::{Dir, Motion, Player, Pose, ServerMsg};
use pup_shared::rules::minute_of_day;
use pup_shared::voice::Voice;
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
    let head = [&(w as u32).to_be_bytes()[..], &(h as u32).to_be_bytes(), &[8, 2, 0, 0, 0]].concat();
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &zlib);
    chunk(b"IEND", &[]);
    std::fs::create_dir_all("previews").unwrap();
    let path = Path::new("previews").join(name);
    std::fs::write(&path, png).unwrap();
    println!("{} ({w}x{h})", path.display());
}

fn row(name: &str) -> u8 {
    ITEMS.iter().position(|i| i.name == name).unwrap_or_else(|| panic!("no {name}")) as u8
}

/// An isle where somebody has built for a while: a house of two rooms, a
/// garden with a pond, and a place to sit.
fn home() -> Isle {
    let mut isle = Isle::new(4);
    isle.follow(&Edit::Grow(1));
    let all = Rules { owns: &|_| true, caught: &|_| true };
    for thing in isle.things.clone() {
        isle.apply(&Edit::Take(thing.id), &all).unwrap();
    }
    let mut ground = |x: std::ops::Range<u8>, y: std::ops::Range<u8>, tile: Tile| {
        let tiles = y.flat_map(|y| x.clone().map(move |x| (x, y, tile.code()))).collect();
        let _ = isle.apply(&Edit::Ground(tiles), &all);
    };
    ground(33..62, 25..47, Tile::Moss);
    ground(35..45, 27..34, Tile::Boards(0));
    ground(41..45, 27..34, Tile::Checks(1));
    ground(33..45, 36..38, Tile::Path);
    ground(47..49, 32..44, Tile::Path);
    ground(33..41, 40..46, Tile::Shallow);
    ground(34..40, 41..45, Tile::Deep);
    ground(39..41, 40..42, Tile::Reeds);
    ground(41..43, 41..45, Tile::Sand);
    ground(36..38, 38..43, Tile::Dock);
    ground(52..60, 27..32, Tile::Bloom);
    ground(51..56, 38..43, Tile::Slabs);
    ground(57..61, 34..37, Tile::Soil);
    ground(57..61, 40..45, Tile::Snow);
    let mut walls = |tiles: Vec<(i32, i32)>, wall: u8| {
        let tiles = tiles.into_iter().map(|t| (t.0 as u8, t.1 as u8, wall)).collect();
        let _ = isle.apply(&Edit::Walls(tiles), &all);
    };
    let mut around: Vec<_> = (34..=45).flat_map(|x| [(x, 26), (x, 34)]).collect();
    around.extend((27..34).flat_map(|y| [(34, y), (45, y)]));
    walls(around, 11);
    walls((27..32).map(|y| (40, y)).collect(), 11);
    walls(vec![(37, 34), (42, 34), (43, 26), (37, 26)], 12);
    walls(vec![(39, 34)], 13);
    walls((50..=61).map(|x| (x, 26)).collect(), 4);
    walls((50..=61).map(|x| (x, 33)).collect(), 0);
    walls(vec![(55, 33)], 1);
    walls((50..=56).map(|x| (x, 44)).collect(), 6);
    let mut put = |name: &str, look: u8, x: f32, y: f32| {
        let (x, y) = ((x * TILE as f32) as u16, (y * TILE as f32) as u16);
        let fish = if name.starts_with("Fish") { 2 } else { NO_FISH };
        let thing = Thing { id: 0, item: row(name), look, flip: false, x, y, fish };
        if let Err(why) = isle.apply(&Edit::Put(thing), &all) {
            println!("{name} at {x},{y}: {why}");
        }
    };
    for (name, look, x, y) in [
        ("Rug", 1, 37.5, 31.6), ("Armchair", 0, 36.2, 29.6), ("Table", 0, 38.0, 30.6), ("Stool", 1, 39.2, 30.6),
        ("Bookshelf", 0, 36.0, 28.2), ("Fireplace", 0, 38.2, 28.0), ("Standing lamp", 0, 39.5, 28.4),
        ("Stove", 0, 41.9, 28.2), ("Fish tank", 0, 43.8, 28.6), ("Bed", 2, 43.8, 31.8), ("Candles", 0, 38.0, 30.0),
        ("Grandfather clock", 0, 41.4, 32.8), ("Fish on a board", 0, 42.0, 30.4),
        ("Cloud tree", 2, 51.6, 29.4), ("Cloud tree", 7, 59.0, 28.8), ("Bush", 1, 53.6, 28.6), ("Mushroom", 1, 56.0, 30.4),
        ("Flower bed", 1, 58.0, 35.0), ("Flower bed", 3, 60.0, 35.0), ("Pumpkin", 1, 59.0, 36.4),
        ("Campfire", 0, 53.5, 40.6), ("Cushion", 1, 52.0, 41.0), ("Cushion", 2, 55.0, 41.2), ("Moon bench", 0, 53.5, 39.4),
        ("Jelly lantern", 0, 46.4, 36.0), ("Jelly lantern", 2, 50.0, 36.0), ("Fountain", 0, 53.5, 36.4),
        ("Well", 0, 44.6, 43.0), ("Swing", 0, 60.0, 31.8), ("Snow pup", 0, 59.4, 43.0), ("Willow", 0, 35.0, 40.2),
        ("Letterbox", 0, 45.8, 32.6), ("Parasol", 0, 42.6, 45.0), ("Deck chair", 0, 41.6, 44.2), ("Little house", 0, 48.0, 28.0),
    ] {
        put(name, look, x, y);
    }
    isle
}

/// The game with an isle in it, at a minute of the day.
struct Shown {
    app: App,
    now: f64,
}

impl Shown {
    fn new(isle: &Isle, minute: u32, (w, h): (i32, i32)) -> Self {
        let day = 1_795_392_000_000;
        let server_ms = (0..1440).map(|m| day + m * 60_000).find(|ms| minute_of_day(*ms) as u32 == minute).unwrap();
        let mut shown = Shown { app: App::new(w, h, server_ms), now: 0.0 };
        let owned = (0..ITEMS.len() as u8).map(|row| (ISLE_SLOT, row)).collect();
        shown.hear(&ServerMsg::Welcome { id: 1, code: String::new(), server_ms, raining: false, coins: 0, owned, log: vec![], bynames: vec![] });
        let place = ServerMsg::Place { owner: 9, name: "Rex".into(), title: "Home".into(), build: true, isle: isle.to_bytes() };
        shown.hear(&place);
        let (sx, sy) = isle.spawn();
        let pup = |id: u32, look: usize, x: i32, y: i32, pose: Pose, dir: Dir| Player {
            id,
            who: 8 + id,
            name: "Rex".into(),
            look: presets()[look].1,
            voice: Voice::of(1),
            profile: Default::default(),
            motion: Motion { x: x as u16, y: y as u16, dir, pose },
            bobber: None,
        };
        shown.hear(&ServerMsg::Player(pup(2, 5, 579, 471, Pose::Sit, Dir::Down)));
        shown.hear(&ServerMsg::Player(pup(3, 3, 832, 654, Pose::Sit, Dir::Right)));
        shown.hear(&ServerMsg::Player(pup(4, 9, 701, 503, Pose::Sit, Dir::Down)));
        shown.hear(&ServerMsg::Player(pup(1, 1, sx, sy + 6, Pose::Stand, Dir::Down)));
        shown.run(3000.0);
        shown
    }

    fn hear(&mut self, msg: &ServerMsg) {
        self.app.on_server(&msg.encode(), self.now);
    }

    fn run(&mut self, ms: f64) {
        let end = self.now + ms;
        while self.now < end {
            self.now += 16.0;
            self.app.frame(self.now);
        }
    }

    /// The point of the screen that shows a point of the world.
    fn on_screen(&self, x: f32, y: f32) -> (f32, f32) {
        let corner = self.app.corner();
        (x - corner.0, y - corner.1)
    }
}

/// All of an isle, larger than any screen.
fn overview(minute: u32, name: &str) {
    let isle = home();
    let mut shown = Shown::new(&isle, minute, (620, 460));
    shown.app.build(true);
    shown.run(50.0);
    // Without the lines of the building mode.
    shown.app.build(false);
    shown.app.frame(shown.now);
    save(&shown.app.scene.frame, 2, name);
}

fn tools() {
    let isle = home();
    let mut shown = Shown::new(&isle, 760, (480, 270));
    shown.app.build(true);
    let item = |name: &str| row(name) as u32;
    let picture = |shown: &mut Shown, name: &str| {
        shown.run(64.0);
        save(&shown.app.scene.frame, 3, name);
    };
    let to = |shown: &Shown, x: f32, y: f32| shown.on_screen(x * TILE as f32, y * TILE as f32);

    // The hand: a thing is picked, then carried to a good and a bad place.
    let grip = to(&shown, 48.0, 27.4);
    shown.app.build_press(grip.0, grip.1);
    shown.app.build_release();
    picture(&mut shown, "build_picked.png");
    shown.app.build_press(grip.0, grip.1);
    let end = to(&shown, 52.0, 31.0);
    shown.app.build_drag(end.0, end.1);
    picture(&mut shown, "build_carried.png");
    let end = to(&shown, 48.4, 30.4);
    shown.app.build_drag(end.0, end.1);
    picture(&mut shown, "build_refused.png");
    shown.app.build_cancel();

    // Walls and floors are really there while they are drawn.
    shown.app.build_tool(1);
    shown.app.build_item(item("Timber wall"), 0, false, 65535);
    let stroke = |shown: &mut Shown, points: &[(f32, f32)]| {
        for (n, p) in points.iter().enumerate() {
            let at = to(shown, p.0, p.1);
            if n == 0 { shown.app.build_press(at.0, at.1) } else { shown.app.build_drag(at.0, at.1) }
        }
    };
    let at = to(&shown, 50.5, 35.5);
    shown.app.build_point(Some(at));
    picture(&mut shown, "build_wall_ghost.png");
    stroke(&mut shown, &[(50.5, 35.5), (58.6, 35.8), (58.4, 41.5), (51.0, 41.4)]);
    picture(&mut shown, "build_walls.png");
    shown.app.build_cancel();
    shown.app.build_item(item("Carpet"), 2, false, 65535);
    shown.app.build_brush(3);
    stroke(&mut shown, &[(50.5, 36.5), (58.6, 37.8), (52.4, 40.5)]);
    picture(&mut shown, "build_floor.png");
    shown.app.build_cancel();
    shown.app.build_item(item("Cloud tree"), 8, false, 65535);
    let at = to(&shown, 46.5, 38.0);
    shown.app.build_point(Some(at));
    picture(&mut shown, "build_thing.png");

    // Taking away, and the door.
    shown.app.build_tool(2);
    let at = to(&shown, 51.6, 28.0);
    shown.app.build_point(Some(at));
    picture(&mut shown, "build_take.png");
    shown.app.build_tool(3);
    let at = to(&shown, 48.0, 38.6);
    shown.app.build_point(Some(at));
    picture(&mut shown, "build_door.png");
}

/// Something new is about to be put down in the dark.
fn at_night() {
    let mut shown = Shown::new(&home(), 1370, (480, 270));
    shown.app.build(true);
    shown.app.build_tool(1);
    shown.app.build_item(row("Fountain") as u32, 1, false, 65535);
    shown.app.build_point(Some(shown.on_screen(52.0 * TILE as f32, 30.6 * TILE as f32)));
    shown.run(64.0);
    save(&shown.app.scene.frame, 3, "build_night.png");
}

/// The pictures on the buttons, on the colour of the page.
fn items() {
    let mut scene = pup_client::scene::Scene::new(32, 32);
    let all: Vec<Canvas> = ITEMS
        .iter()
        .enumerate()
        .flat_map(|(row, item)| (0..item.looks as usize).map(move |look| (row, look)))
        .map(|(row, look)| scene.draw_item(row, look))
        .collect();
    let (w, h) = (sample::SIZE.0 + 4, sample::SIZE.1 + 4);
    let cols = 20;
    let mut sheet = Canvas::new(cols * w, (all.len() as i32 + cols - 1) / cols * h);
    sheet.px.fill(OPAQUE | 0xF7E2CC);
    for (n, art) in (0..).zip(&all) {
        let (x, y) = (n % cols * w, n / cols * h);
        if (n % cols + n / cols) % 2 == 1 {
            sheet.rect(x, y, w, h, mix(0xF7E2CC, 0xE8C4A8, 120));
        }
        sheet.draw(art, x + 2, y + 2, false);
    }
    save(&sheet, 2, "items.png");
}

fn main() {
    let wanted: Vec<String> = std::env::args().skip(1).collect();
    let on = |name: &str| wanted.is_empty() || wanted.iter().any(|w| w == name);
    if on("day") {
        overview(760, "isle_day.png");
    }
    if on("night") {
        overview(1370, "isle_night.png");
        at_night();
    }
    if on("tools") {
        tools();
    }
    if on("items") {
        items();
    }
}
