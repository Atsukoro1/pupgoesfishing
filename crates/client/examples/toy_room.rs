//! The toy maker's room, to look at without a browser:
//!   cargo run --release -p pup-client --example toy_room [name] [x y w h zoom]
//! It is lit by the same rules as in `scene/room.rs`, in the evening.

use pup_client::art_pup::{self, FEET, Frame, H};
use pup_client::art_room::toys;
use pup_client::art_trader::{self, Pose};
use pup_client::canvas::{Canvas, LIT, OPAQUE, bayer, mix};
use pup_client::light::{lit_by, sky};
use pup_shared::look::presets;
use pup_shared::proto::Dir;
use pup_shared::room::{px, toys::ROOM};

#[path = "toy_room/png.rs"]
mod png;

const DARK: [u32; 5] = [0x3B2C5A, 0x30244E, 0x271D43, 0x1F1739, 0x191230];
const RIM: i32 = 12;

#[derive(Clone, Copy)]
struct Shot {
    ms: u32,
    night: f32,
    who: bool,
    lit: bool,
    plan: bool,
    pose: Pose,
}

fn room(s: Shot) -> Canvas {
    let back = toys::back();
    let (w, h) = (back.w, back.h);
    let mut c = Canvas::new(w + RIM * 2, h + RIM * 2);
    let all = (c.w, c.h);
    for (x, y) in (0..all.1).flat_map(|y| (0..all.0).map(move |x| (x, y))) {
        let (x0, y0) = (x - RIM, y - RIM);
        let across = (-x0).max(x0 - w + 1).max(0) as f32;
        let down = (-y0).max(y0 - h + 1).max(0) as f32;
        let far = across.hypot(down * 1.2) / 17.0 + (bayer(x0, y0) - 8) as f32 / 15.0;
        c.glow(x, y, DARK[(far.max(0.0) as usize).min(4)]);
    }
    let lights = toys::lights();
    let cool = |p: u32| p & 255 > p >> 16 & 255;
    let tones = sky(if s.night > 0.6 { 21.0 * 60.0 } else { 12.0 * 60.0 });
    for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
        let p = back.get(x, y);
        if p < LIT {
            continue;
        }
        let pane = p < OPAQUE && cool(p) && lights.iter().any(|l| cool(l.3) && (l.0 - x).pow(2) + (l.1 - y).pow(2) < (l.2 * 2 / 3).pow(2));
        let level = ((p >> 16 & 255) * 3 + (p >> 8 & 255) * 5 + (p & 255) * 2) / 520;
        c.px[((y + RIM) * c.w + x + RIM) as usize] = if pane { LIT | tones[level.min(4) as usize] } else { p };
    }
    let mut things = toys::front();
    things.extend(toys::living(s.ms));
    // Pups and the trader are drawn before whatever has the same foot.
    let mut order: Vec<(i32, i32, Canvas, i32)> = things.into_iter().map(|(art, x, foot)| (foot * 2 + 1, x, art, foot)).collect();
    if s.who {
        let (x, y) = px(ROOM.trader);
        let it = art_trader::draw(2, s.pose);
        order.push((y * 2, x - it.w / 2, it, y));
        let pups = [
            (0, px(ROOM.talk), Dir::Up, Frame::Stand),
            (5, px(ROOM.seats[0]), Dir::Right, Frame::Sit),
            (8, px(ROOM.seats[2]), Dir::Down, Frame::Sit),
        ];
        for (n, (x, y), dir, frame) in pups {
            order.push((y * 2, x - FEET.0, art_pup::draw(&presets()[n].1, dir, frame, false), y + H - FEET.1 - 1));
        }
    }
    order.sort_by_key(|o| o.0);
    for (_, x, art, foot) in &order {
        c.draw(art, x + RIM, foot - art.h + RIM, false);
    }
    if s.lit {
        let dark = [(238.0, 158.0), (230.0, 134.0), (236.0, 176.0)].map(|(d, n): (f32, f32)| d + (n - d) * s.night);
        let noon = tones[3];
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            let p = c.get(x + RIM, y + RIM);
            if p < OPAQUE {
                continue;
            }
            let mut light = dark;
            let mut shine = |lx: i32, ly: i32, radius: i32, color: u32, strength: f32| {
                let near = (1.0 - ((x - lx) as f32).hypot((y - ly) as f32 * 1.25) / radius as f32).max(0.0);
                let level = (((near * near * 1.15 * 7.0 * 16.0) as i32 + bayer(x, y)) >> 4) as f32 / 7.0;
                for (k, l) in light.iter_mut().enumerate() {
                    *l += (color >> (16 - k * 8) & 255) as f32 * strength * level;
                }
            };
            for &(lx, ly, radius, color) in &lights {
                match cool(color) {
                    true => shine(lx, ly, radius, mix(color, noon, 200), 0.34 * (1.0 - s.night) + 0.12),
                    false => shine(lx, ly, radius, color, 0.2 + s.night * 0.5),
                }
            }
            if s.who {
                for (px, py) in [px(ROOM.talk), px(ROOM.seats[0]), px(ROOM.seats[2])] {
                    shine(px, py - 16, 34, 0x463E42, s.night);
                }
            }
            c.set(x + RIM, y + RIM, lit_by(p & 0xFF_FFFF, light.map(|l| l as i32)));
        }
    }
    if s.plan {
        for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            let shut = ROOM.plan[y as usize / 16].as_bytes()[x as usize / 16] == b'#';
            if shut && (x + y) % 2 == 0 || x % 16 == 0 && y % 4 == 0 || y % 16 == 0 && x % 4 == 0 {
                c.blend(x + RIM, y + RIM, if shut { 0xFF2020 } else { 0xFFFFFF }, 120);
            }
        }
        for ware in ROOM.wares {
            let ((x, y), (w, h)) = (px(ware.at), px(ware.size));
            let (x, y) = (x + RIM - w / 2, y + RIM - h);
            for d in 0..=w {
                c.set(x + d, y, 0x40FF60);
                c.set(x + d, y + h, 0x40FF60);
            }
            for d in 0..=h {
                c.set(x, y + d, 0x40FF60);
                c.set(x + w, y + d, 0x40FF60);
            }
        }
        let spots = [(ROOM.door, 0xFFFF40), (ROOM.talk, 0x40FFFF), (ROOM.trader, 0xFF60FF)];
        for (at, color) in spots.into_iter().chain(ROOM.seats.iter().map(|s| (*s, 0xFFA020))) {
            let (x, y) = px(at);
            c.rect(x + RIM - 2, y + RIM - 2, 5, 5, color);
        }
    }
    c
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args.first().map_or("all", String::as_str);
    let num = |n: usize, or: i32| args.get(n).and_then(|a| a.parse().ok()).unwrap_or(or);
    let usual = Shot { ms: 9_000, night: 1.0, who: true, lit: true, plan: false, pose: Pose::Busy0 };
    let shot = |s: Shot, name: &str| {
        let c = room(s);
        let (x, y, w, h) = (num(1, 0), num(2, 0), num(3, c.w), num(4, c.h));
        let mut cut = Canvas::new(w, h);
        cut.px.fill(OPAQUE);
        cut.draw(&c, -x, -y, false);
        png::save(&cut, num(5, 3), name);
    };
    match name {
        "all" => {
            shot(usual, "soul-toys.png");
            shot(Shot { who: false, ms: 22_500, ..usual }, "soul-toys-empty.png");
            shot(Shot { plan: true, lit: false, ..usual }, "soul-toys-plan.png");
        }
        "rough" => shot(usual, "soul-toys-rough.png"),
        "day" => shot(Shot { night: 0.0, ..usual }, "toys-day.png"),
        "turn" => {
            // The line in eight moments.
            for n in 0..8 {
                shot(Shot { who: false, ms: n * 4_300, ..usual }, &format!("toys-turn-{n}.png"));
            }
        }
        "plain" => shot(Shot { lit: false, ..usual }, "toys-plain.png"),
        "empty" => shot(Shot { who: false, ms: num(6, 26_000) as u32, ..usual }, "toys-empty-part.png"),
        "speed" => {
            let start = std::time::Instant::now();
            for n in 0..200 {
                std::hint::black_box(toys::living(n * 33));
            }
            println!("living: {:?} a frame", start.elapsed() / 200);
            let start = std::time::Instant::now();
            std::hint::black_box((toys::back(), toys::front()));
            println!("painting: {:?}", start.elapsed());
        }
        _ => shot(Shot { ms: num(6, 9_000) as u32, ..usual }, "toys-part.png"),
    }
}
