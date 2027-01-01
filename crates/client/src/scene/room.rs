//! The inside of a shop: a lit room in the middle of a soft darkness.

use super::place::Place;
use super::{Hour, Light, Mover, PupView, Scene, View};
use crate::art_room::{self, Painted};
use crate::art_trader::{self, Pose};
use crate::canvas::{Canvas, LIT, OPAQUE, bayer, mix};
use crate::light::{lit_by, sky};
use pup_shared::map::{Map, hash};
use std::collections::HashMap;

/// The darkness around a room, from its walls outwards.
const DARK: [u32; 5] = [0x3B2C5A, 0x30244E, 0x271D43, 0x1F1739, 0x191230];
/// How many pixels each of them is wide.
const STEP: f32 = 17.0;
/// The light inside by day and by night, without any lamp.
const DAY: [f32; 3] = [238.0, 230.0, 236.0];
const NIGHT: [f32; 3] = [158.0, 134.0, 176.0];

/// A trader as it appears this frame.
pub struct TraderView {
    pub at: (i32, i32),
    pub pose: Pose,
    /// Breathing out: everything above the belly sinks by a pixel.
    pub exhaling: bool,
}

/// What is painted of a room.
pub(super) struct Chamber {
    shop: u8,
    painted: Painted,
    trader: HashMap<Pose, Canvas>,
    /// The panes of the windows: where in `back`, and how bright, from 0 to 4.
    panes: Vec<(usize, u8)>,
}

/// Painters give windows a cool light, and lamps a warm one.
fn is_window(color: u32) -> bool {
    color & 255 > color >> 16 & 255
}

impl Chamber {
    fn new(shop: u8) -> Self {
        let painted = art_room::paint(shop);
        let windows: Vec<_> = painted.lights.iter().filter(|l| is_window(l.3)).collect();
        let back = &painted.back;
        let pane = |n: usize, p: u32| {
            let (x, y) = (n as i32 % back.w, n as i32 / back.w);
            let near = |l: &&&(i32, i32, i32, u32)| (l.0 - x).pow(2) + (l.1 - y).pow(2) < (l.2 * 2 / 3).pow(2);
            let glass = (LIT..OPAQUE).contains(&p) && is_window(p) && windows.iter().any(|l| near(&l));
            let light = (p >> 16 & 255) * 3 + (p >> 8 & 255) * 5 + (p & 255) * 2;
            glass.then_some((n, (light / 520).min(4) as u8))
        };
        let panes = back.px.iter().enumerate().filter_map(|(n, p)| pane(n, *p)).collect();
        Chamber { shop, painted, trader: HashMap::new(), panes }
    }

    /// The sky of the hour behind the windows.
    fn look_out(&mut self, minute: f32) {
        let tones = sky(minute);
        for &(n, level) in &self.panes {
            self.painted.back.px[n] = LIT | tones[level as usize];
        }
    }
}

impl Scene {
    /// Goes into a shop.
    pub fn show_room(&mut self, map: Map) {
        let Some(shop) = map.room() else { return };
        let old = std::mem::replace(&mut self.place, Place::inside(map));
        if old.map.is_lake() {
            self.lake = Some(old);
        }
        if self.chamber.as_ref().is_none_or(|c| c.shop != shop) {
            self.chamber = Some(Chamber::new(shop));
        }
        self.backdrop.forget_all();
    }

    /// How tall the trader of this room is.
    pub fn trader_size(&mut self) -> (i32, i32) {
        self.chamber.as_mut().map_or((0, 0), |c| {
            let it = c.trader.entry(Pose::Idle).or_insert_with(|| art_trader::draw(c.shop, Pose::Idle));
            (it.w, it.h)
        })
    }

    pub(super) fn render_room(&mut self, view: &View, pups: &[PupView]) {
        let Some(mut room) = self.chamber.take() else { return };
        let cam = view.corner;
        let hour = Hour::of(view);
        room.look_out(view.minute);
        self.draw_darkness(cam, &room.painted.back);
        self.frame.draw(&room.painted.back, -cam.0, -cam.1, false);
        let living = art_room::living(room.shop, view.clock);
        for (art, left, _) in living.iter().filter(|it| it.2 == 0) {
            self.frame.draw(art, left - cam.0, -cam.1, false);
        }
        self.draw_mark(cam, view);
        self.draw_inside(cam, view, &mut room, &living, pups);
        self.light_room(cam, view, &hour, &room.painted.lights, pups);
        self.draw_dust(cam, view.clock, &room.painted.back);
        self.cut_walkers();
        self.draw_overhead(cam, view, pups);
        self.chamber = Some(room);
    }

    fn draw_darkness(&mut self, cam: (i32, i32), back: &Canvas) {
        let w = self.frame.w;
        for (sy, row) in (0..).zip(self.frame.px.chunks_exact_mut(w as usize)) {
            let y = sy + cam.1;
            let down = (-y).max(y - back.h + 1).max(0) as f32;
            for (sx, p) in (0..).zip(row) {
                let x = sx + cam.0;
                let across = (-x).max(x - back.w + 1).max(0) as f32;
                let far = across.hypot(down * 1.2) / STEP + (bayer(x, y) - 8) as f32 / 15.0;
                *p = LIT | DARK[(far.max(0.0) as usize).min(DARK.len() - 1)];
            }
        }
    }

    /// Everything that stands in the room, from back to front.
    fn draw_inside(&mut self, cam: (i32, i32), view: &View, room: &mut Chamber, living: &[(Canvas, i32, i32)], pups: &[PupView]) {
        self.walkers.clear();
        let mut order: Vec<Mover> = pups.iter().map(Mover::Pup).collect();
        for hold in &view.holds {
            if hold.cage {
                order.extend([Mover::Cage(hold, false), Mover::Cage(hold, true)]);
            } else if hold.age >= 0 {
                order.push(Mover::Leash(hold));
            }
        }
        order.sort_by_key(Mover::y);
        let mut next = order.into_iter().peekable();
        let mut trader = view.trader.as_ref();
        let mut front: Vec<_> = room.painted.front.iter().chain(living.iter().filter(|it| it.2 != 0)).collect();
        front.sort_by_key(|f| f.2);
        for (art, left, foot) in front {
            if trader.is_some_and(|t| t.at.1 <= *foot) {
                self.draw_trader(cam, room.shop, &mut room.trader, trader.take());
            }
            while let Some(m) = next.next_if(|m| m.y() <= *foot) {
                self.draw_mover(cam, view, m);
            }
            let (x, y) = (left - cam.0, foot - art.h - cam.1);
            let hidden = |feet: (i32, i32)| {
                let (dx, dy) = (feet.0 - left, feet.1 - (foot - art.h));
                art.h > 40 && (4..art.w - 4).contains(&dx) && (8..art.h - 4).contains(&dy)
            };
            if view.me.is_some_and(hidden) {
                self.see_through(|frame| {
                    for (n, p) in (0..).zip(&art.px).filter(|(_, p)| **p >= LIT) {
                        frame.blend(x + n % art.w, y + n / art.w, p & 0xFF_FFFF, 96);
                    }
                });
            } else {
                self.frame.draw(art, x, y, false);
            }
        }
        self.draw_trader(cam, room.shop, &mut room.trader, trader);
        for m in next {
            self.draw_mover(cam, view, m);
        }
        self.each_walker_pixel(|p, now| *p = if *p == now { now } else { 0 });
    }

    fn draw_trader(&mut self, cam: (i32, i32), shop: u8, art: &mut HashMap<Pose, Canvas>, it: Option<&TraderView>) {
        let Some(it) = it else { return };
        let art = art.entry(it.pose).or_insert_with(|| art_trader::draw(shop, it.pose));
        let (left, top) = (it.at.0 - cam.0 - art.w / 2, it.at.1 - cam.1 - art.h);
        self.frame.draw(art, left, top, false);
        if it.exhaling {
            for row in (0..art.h * 3 / 5).rev() {
                for col in (0..art.w).filter(|col| art.solid(*col, row)) {
                    self.frame.set(left + col, top + row + 1, art.get(col, row) & 0xFF_FFFF);
                }
            }
        }
    }

    fn light_room(&mut self, cam: (i32, i32), view: &View, hour: &Hour, lights: &[(i32, i32, i32, u32)], pups: &[PupView]) {
        let night = (hour.dark + view.rain * 0.15).min(1.0);
        let [r, g, b] = std::array::from_fn(|c| (DAY[c] + (NIGHT[c] - DAY[c]) * night) as i16);
        self.glow.fill([b, g, r, 0]);
        let noon = sky(view.minute)[3];
        for &(x, y, radius, color) in lights {
            let pulse = 1.0 + (view.clock as f32 / 1_100.0 + x as f32).sin() * 0.05;
            let (color, strength) = match is_window(color) {
                true => (mix(color, noon, 200), 0.34 * (1.0 - night) + 0.12),
                false => (color, (0.2 + night * 0.5) * pulse),
            };
            let color = [16, 8, 0].map(|shift| ((color >> shift & 255) as f32 * strength) as i32);
            self.shine(cam, &Light { x, y, radius, color });
        }
        // As everywhere, pups stay easy to see in the dark.
        for p in pups {
            let color = [70.0, 62.0, 66.0].map(|c| (c * night) as i32);
            self.shine(cam, &Light { x: p.x, y: p.y - 16, radius: 34, color });
        }
        // Where lights meet it gets warm rather than glaring.
        let soft = |v: i16| if v > 236 { 236 + (v as i32 - 236) * 2 / 5 } else { v as i32 };
        for (p, [b, g, r, _]) in self.frame.px.iter_mut().zip(&self.glow) {
            if *p >= OPAQUE {
                *p = OPAQUE | lit_by(*p & 0xFF_FFFF, [soft(*r), soft(*g), soft(*b)]);
            } else {
                *p |= OPAQUE;
            }
        }
    }

    /// Specks that float through the light.
    fn draw_dust(&mut self, cam: (i32, i32), clock: u32, back: &Canvas) {
        for n in 0..16 {
            let part = |k: i32| (hash(n, k, 131) % 1_000) as f32 / 1_000.0;
            let t = clock as f32 / (5_000.0 + part(1) * 4_000.0) + part(2) * 9.0;
            let x = (part(3) * back.w as f32 + t.sin() * 14.0) as i32;
            let y = ((part(4) - clock as f32 / 90_000.0 * (0.6 + part(5))).rem_euclid(1.0) * back.h as f32) as i32;
            let seen = (t * 2.3).sin().max(0.0);
            if back.solid(x, y) {
                self.frame.blend(x - cam.0, y - cam.1, 0xFFF0C8, (seen * 130.0) as i32);
            }
        }
    }
}
