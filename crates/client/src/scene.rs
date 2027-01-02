//! Draws one frame of the world: the sky below, ground, moving water,
//! everything standing on it from back to front, weather and creatures, and
//! finally the light of the hour.

mod curtain;
pub mod boats;
pub mod place;
pub mod plan;
pub mod room;
pub mod sample;
pub mod sleeper;
mod whale;

use crate::art_decor::{self, Cup, Moving};
use crate::art_fish;
use crate::art_hold;
use crate::art_keeper;
use crate::art_props::{self, FALL, Sprite, smooth, watcher_eye};
use crate::art_sleeper::{self, CHIMNEY, NOSE};
use crate::art_pup;
use crate::art_toys;
use crate::backdrop::{Backdrop, Painter, Textures, tex, tones};
use crate::canvas::{Canvas, LIT, OPAQUE, bayer, mix, shade};
use crate::deeds;
use crate::ground::{SHADED, WORLD_H, WORLD_W};
use crate::light::{around, daylight, lit_by, sky};
use crate::mood::Mood;
use crate::pairs::Bgr;
use crate::theme::{OWN, SIDES, THIRD};
use place::{Picture, Place, Sprites, Standing};
use plan::Plan;
use room::{Chamber, TraderView};
use pup_shared::isle::NO_FISH;
use pup_shared::map::land::Realm;
use pup_shared::map::{MAGIC, Map, NATURE, Prop, TILE, Tile, hash, third};
use pup_shared::{fish, rules};
pub use boats::BoatView;
pub use whale::AnswerView;
use whale::Pool;
use sleeper::NapView;
use std::collections::HashMap;

/// A pup as it appears this frame.
#[derive(Clone, Copy)]
pub struct PupView<'a> {
    pub x: i32,
    pub y: i32,
    pub art: &'a Canvas,
    pub sitting: bool,
    pub line: Option<LineView>,
    /// What was on it before, as long as it is in sight.
    pub fled: Option<FledView>,
    /// Number of the emote shown over the head.
    pub emote: Option<u8>,
    pub prize: Option<Prize<'a>>,
    /// Breathing out: head and shoulders sink by a pixel.
    pub exhaling: bool,
    /// How far it stands from its pixel, if it is between two, see `Walker`.
    pub between: Option<(f32, f32)>,
    /// It hides whatever is further back than this row.
    pub front: i32,
    /// Pixels above the ground.
    pub lift: i32,
    /// What it asks another pup for.
    pub asks: Option<u8>,
    /// It stands in a cage, which is taller than the pup.
    pub caged: bool,
    /// It sits at the table of the tea house.
    pub cup: Option<Cup>,
}

/// A pup in a cage, or on the leash of another one.
pub struct HoldView {
    pub cage: bool,
    pub held: art_hold::End,
    /// The other end of the leash, and its colours.
    pub by: Option<(art_hold::End, [u32; 3])>,
    /// A leash and the front of a cage are drawn after everything up to this
    /// row, and the back of a cage after this one.
    pub front: i32,
    pub back: i32,
    /// Milliseconds since it began; below 0 the cage still comes down.
    pub age: i32,
    /// Milliseconds since the cage was opened, 0 if it is closed.
    pub gone: i32,
    /// Somebody wants to get out.
    pub shake: bool,
}

/// A pup on its way, cut out of the finished picture. The page lays it over
/// the world, so that it can stand between two pixels of the world, and walks
/// as smoothly as the screen allows.
pub struct Walker {
    /// Its place on the frame, and how much further right and down it stands.
    pub at: (i32, i32),
    pub part: (f32, f32),
    /// 0 where something hides it.
    pub px: Vec<u32>,
}

/// The size of its picture, with room for the shadow.
pub const WALKER: (i32, i32) = (art_pup::W, art_pup::H + 1);

/// A fish that jumps out of the water and is held up.
#[derive(Clone, Copy)]
pub struct Prize<'a> {
    pub art: &'a Canvas,
    /// Seconds since it was caught, and how long it is shown.
    pub age: f32,
    pub lasts: f32,
    /// Where it left the water.
    pub from: Option<(i32, i32)>,
}

/// A toy as it appears this frame.
pub struct ToyView {
    pub x: i32,
    pub y: i32,
    pub art: Canvas,
    /// Pixels above the ground.
    pub lift: i32,
    /// Half the width of its shadow.
    pub shadow: i32,
    /// Notes rise from it.
    pub music: bool,
    /// The firefly, while it is out of its jar.
    pub spark: Option<SparkView>,
    pub bubbles: Vec<BubbleView>,
    /// Something of it that glows, from its foot, and the colour.
    pub glows: Option<((i32, i32), u32)>,
}

/// The firefly that pups run after.
#[derive(Clone, Copy)]
pub struct SparkView {
    pub x: i32,
    pub y: i32,
    /// Pixels above the ground.
    pub up: i32,
    pub bright: f32,
}

/// A bubble over the ground at `x` and `y`.
#[derive(Clone, Copy)]
pub struct BubbleView {
    pub x: i32,
    pub y: i32,
    pub up: i32,
    pub size: i32,
    pub tint: u32,
    /// From 0 to 1 while it bursts.
    pub burst: f32,
}

/// Whoever and whatever moves about, for drawing from back to front.
#[derive(Clone, Copy)]
enum Mover<'a> {
    Pup(&'a PupView<'a>),
    Toy(&'a ToyView),
    Leash(&'a HoldView),
    Boat(&'a BoatView, &'a [PupView<'a>]),
    /// Half a cage, the back one or the front one.
    Cage(&'a HoldView, bool),
}

impl Mover<'_> {
    fn y(&self) -> i32 {
        match self {
            Mover::Pup(p) => p.front,
            Mover::Toy(t) => t.y,
            Mover::Boat(b, _) => b.at.1 + 7,
            Mover::Leash(h) => (h.held.y.max(h.by.map_or(0, |b| b.0.y)) + 2).max(h.front),
            Mover::Cage(h, true) => (h.held.y + 4).max(h.front),
            Mover::Cage(h, false) => (h.held.y - 4).max(h.back),
        }
    }
}

/// Seconds until a cast lands on the water, and until a fish is in the hand.
const FLIGHT: f32 = 0.42;
const JUMP: f32 = 0.5;

#[derive(Clone, Copy)]
pub struct LineView {
    pub bobber: (i32, i32),
    /// Rod, handle and bobber colours.
    pub colors: [u32; 3],
    /// It is the player's own, and something bites.
    pub calls: bool,
    /// What is known to hang on it.
    pub fish: Option<FishView>,
    /// Seconds since the cast began.
    pub age: f32,
}

/// A fish on a line, which drags the float about.
#[derive(Clone, Copy)]
pub struct FishView {
    /// From 0 to 4.
    pub rarity: u8,
    /// Half the length of its shadow.
    pub shadow: u8,
    /// Seconds since it took the line, and whether from another fish.
    pub age: f32,
    pub pulled: bool,
    /// Hits in the reel since then; each brings it closer.
    pub hits: u32,
}

/// A fish that got away.
#[derive(Clone, Copy)]
pub struct FledView {
    pub shadow: u8,
    /// Seconds since then.
    pub age: f32,
    pub from: Tug,
    /// Away from the pup, one pixel long.
    pub away: (f32, f32),
}

/// So long the float is under after something rarer has taken the line, in
/// seconds, and so long a fish takes to swim out of sight.
const UNDER: f32 = 0.6;
const FLEES: f32 = 0.9;
/// And so long the float takes back to where it was thrown.
const SLACKENS: f32 = 0.35;

/// Where a float is, how its fish swims, and how well the fish can be seen.
#[derive(Clone, Copy)]
pub struct Tug {
    pub float: (f32, f32),
    fish: (f32, f32),
    heading: (f32, f32),
    strength: f32,
}

/// A fish that swims around with the float of a pup.
pub struct StrayView {
    /// Where the float is, and where the fish in front of it looks.
    pub at: (f32, f32),
    pub heading: (f32, f32),
    pub swims: bool,
    pub color: u32,
    pub rarity: u8,
    /// 0 while the fish is drawn on somebody's line.
    pub shadow: u8,
    /// Where it was, where it looked there, and how far that has faded.
    pub wake: Vec<(f32, f32, (f32, f32), f32)>,
}

pub struct View {
    /// World position of the top left corner of the frame.
    pub corner: (i32, i32),
    /// Runs on for animation, in milliseconds.
    pub clock: u32,
    /// Unix time in milliseconds, for what everybody sees at the same moment.
    pub now_ms: u64,
    /// Minute of the day at the lake.
    pub minute: f32,
    /// 0.0 dry to 1.0 raining, so that rain can fade in.
    pub rain: f32,
    /// The player's own feet; trees in front of them turn see-through.
    pub me: Option<(i32, i32)>,
    /// Where the player clicked to walk, and how far the mark has faded.
    pub mark: Option<((i32, i32), f32)>,
    /// What pups do together.
    pub deeds: Vec<DeedView>,
    /// Leashes and cages.
    pub holds: Vec<HoldView>,
    pub strays: Vec<StrayView>,
    /// Calls of the star whale.
    pub answers: Vec<AnswerView>,
    /// The doors of the harbour that are not shut.
    pub doors: Vec<DoorView>,
    /// Milliseconds since somebody rang the bell there.
    pub bell: Option<i32>,
    /// Who sells things in the shop where the player is.
    pub trader: Option<TraderView>,
}

/// A door before which somebody stands, or from which somebody just left.
pub struct DoorView {
    /// Its number, see `art_decor::DOORS`, and where its threshold is.
    pub number: usize,
    pub at: (i32, i32),
    /// From 0.0 to 1.0.
    pub open: f32,
}

/// Something two pups do together, for the hearts and sparks over them.
pub struct DeedView {
    pub deed: u8,
    /// Milliseconds since it began.
    pub age: i32,
    /// The mouths of the one who asked and the other one.
    pub a: (i32, i32),
    pub b: (i32, i32),
}

struct Light {
    x: i32,
    y: i32,
    radius: i32,
    color: [i32; 3],
}

/// The light at one moment, for the cold and the warm side and for the third
/// island.
pub struct Hour {
    cold: [i32; 3],
    warm: [i32; 3],
    own: [i32; 3],
    /// 0.0 by day to 1.0 in the middle of the night.
    pub dark: f32,
}

/// The moon that lies in the warm lake, in front of the dock.
pub const MOON: (i32, i32, i32) = (NATURE.0 * TILE + 780, NATURE.1 * TILE + 574, 92);

pub struct Scene {
    /// Where the player is.
    pub place: Place,
    /// The lake is kept while the player is on an isle or in a shop.
    lake: Option<Place>,
    /// The last shop that the player went into.
    chamber: Option<Chamber>,
    pub frame: Canvas,
    /// What the boatkeeper does, if he does not decide that himself.
    pub keeper: Option<art_keeper::Pose>,
    /// What the building mode shows.
    pub plan: Option<Plan>,
    /// The boats on the water, and their pictures.
    pub boats: Vec<BoatView>,
    hulls: boats::Hulls,
    /// What the big sleeper does.
    pub nap: NapView,
    pub sprites: Sprites,
    lilies: Vec<Canvas>,
    whale: Canvas,
    /// What the whale of stars does to the water in this frame.
    pool: Option<Pool>,
    /// The fish in tanks and on boards.
    fish: HashMap<u16, Canvas>,
    /// Every kind of ground, for the buttons of the building mode.
    pieces: Vec<Canvas>,
    noise: Textures,
    pub(crate) backdrop: Backdrop,
    /// The light on every pixel of the screen.
    glow: Vec<Bgr>,
    /// How round lights fade, by their radius.
    halos: HashMap<i32, Halo>,
    pub(crate) mood: Mood,
    /// The back and the front of the cage.
    cages: [Canvas; 2],
    /// The pups that are between two pixels in this frame.
    pub walkers: Vec<Walker>,
    /// The last picture of a place, while clouds close over it.
    left_behind: Option<Canvas>,
}

/// A quarter of a round light, in sixteenths of the steps it fades in.
struct Halo {
    wide: i32,
    level: Vec<u8>,
}

impl Halo {
    fn new(radius: i32) -> Self {
        let (wide, tall) = (radius + 1, radius * 4 / 5 + 1);
        let level = (0..wide * tall)
            .map(|i| {
                let (dx, dy) = ((i % wide) as f32, (i / wide) as f32 * 1.25);
                let near = (1.0 - (dx * dx + dy * dy).sqrt() / radius as f32).max(0.0);
                (near * near * 1.15 * 7.0 * 16.0) as u8
            })
            .collect();
        Halo { wide, level }
    }
}

pub const FOAM: u32 = 0xF4FBF6;
/// The light of a fish by its rarity.
const TINTS: [u32; 5] = [0xC9C0D6, 0xA8E38F, 0x8FC4FF, 0xD9A0F5, 0xFFD98A];

impl Scene {
    pub fn new(width: i32, height: i32) -> Self {
        Scene {
            place: Place::new(Map::lake()),
            lake: None,
            chamber: None,
            frame: Canvas::new(width, height),
            keeper: None,
            plan: None,
            boats: Vec::new(),
            hulls: boats::Hulls::new(),
            nap: NapView::default(),
            sprites: Sprites::default(),
            walkers: Vec::new(),
            lilies: (0..8).map(art_props::lily).collect(),
            whale: art_props::whale(),
            pool: None,
            fish: HashMap::new(),
            pieces: Vec::new(),
            noise: Textures::new(),
            backdrop: Backdrop::new(width, height),
            glow: lights(width, height),
            halos: HashMap::new(),
            mood: Mood::new(width, height),
            left_behind: None,
            cages: [art_hold::cage(false), art_hold::cage(true)],
        }
    }

    /// Goes to an isle. The ground of the last one makes room first.
    pub fn show_isle(&mut self, map: Map) {
        if self.place.map.is_lake() {
            let isle = Place::new(map);
            self.lake = Some(std::mem::replace(&mut self.place, isle));
        } else if self.place.map.room().is_some() {
            self.place = Place::new(map);
        } else {
            self.place.repaint(map);
        }
        self.backdrop.forget_all();
    }

    pub fn show_lake(&mut self) {
        if let Some(lake) = self.lake.take() {
            self.place = lake;
            self.backdrop.forget_all();
        }
    }

    /// The map of the isle has changed a little, see `Place::change`.
    pub fn change(&mut self, map: Map, ground: &[(i32, i32)], ways: &[(i32, i32)]) {
        if let Some(area) = self.place.change(map, ground, ways) {
            self.backdrop.forget(area);
        }
    }

    /// All of the isle looks different.
    pub fn repaint(&mut self, map: Map) {
        self.place.repaint(map);
        self.backdrop.forget_all();
    }

    pub fn resize(&mut self, width: i32, height: i32) {
        self.frame = Canvas::new(width, height);
        self.backdrop = Backdrop::new(width, height);
        self.mood = Mood::new(width, height);
        self.glow = lights(width, height);
    }

    /// How warm a place is, how near the fire, how near the star whale and how
    /// far in the harbour, from 0.0 to 1.0, and on which side the whale is, from
    /// -1.0 to 1.0. The music follows these, and turns from one into the other on
    /// the bridges.
    pub fn surroundings(&self, (x, y): (i32, i32), now_ms: u64) -> [f32; 5] {
        let map = &self.place.map;
        let whale = map.whale(now_ms);
        let bridge = map.bridges.iter().find(|b| b.holds(x, y)).map(|b| (b.ends, b.at(x as f32, y as f32).0));
        let (warmth, harbour) = match bridge {
            Some(([a, Realm::Third], t)) => (a.warmth(), t),
            Some(([a, b], t)) => (a.warmth() + (b.warmth() - a.warmth()) * t, 0.0),
            None => (map.warmth(x.div_euclid(TILE), y.div_euclid(TILE)), (map.is_lake() && map.realm(x, y) == Realm::Third) as i32 as f32),
        };
        let near = |px: i32, py: i32, reach: f32| (1.0 - ((px - x) as f32).hypot((py - y) as f32) / reach).max(0.0);
        if map.room().is_some() {
            // The song of the harbour is heard through the walls.
            return [map.warmth(0, 0), 0.0, 0.0, 1.0, 0.0];
        }
        [
            warmth,
            self.place.near_fire(near),
            whale.map_or(0.0, |w| near(w.x, w.y, 900.0)),
            harbour,
            whale.map_or(0.0, |w| ((w.x - x) as f32 / 320.0).clamp(-1.0, 1.0)),
        ]
    }

    /// The top left corner of the frame with a point in the middle, but never
    /// beyond the edge of the world.
    pub fn corner(&self, centre: (f32, f32)) -> (f32, f32) {
        let fit = |c: f32, view: i32, world: i32| (c - (view / 2) as f32).clamp(0.0, (world - view).max(0) as f32);
        (fit(centre.0, self.frame.w, self.place.ground.w), fit(centre.1, self.frame.h, self.place.ground.h))
    }

    pub fn render(&mut self, view: &View, pups: &[PupView], toys: &[ToyView]) {
        if self.place.map.room().is_some() {
            self.pool = None;
            return self.render_room(view, pups);
        }
        let cam = view.corner;
        let hour = Hour::of(view);
        self.pool = self.place.map.whale(view.now_ms).map(|whale| Pool::new(whale, &hour, view.minute));
        self.draw_ground(cam, view, &hour);
        self.draw_pool(cam, view, &hour);
        self.draw_fish_shadows(cam, view.clock, &hour);
        self.draw_followers(cam, view.clock, &hour);
        self.draw_hooked(cam, view.clock, &hour, pups);
        self.draw_glints(cam, view.clock, &hour);
        self.draw_mirrored(cam, view.clock, &hour);
        self.draw_strays(cam, view, &hour);
        self.draw_floating(cam, view.clock);
        self.draw_keels(cam, view);
        self.draw_ripples(cam, view, pups);
        self.draw_leaps(cam);
        self.draw_flat(cam, view);
        self.draw_grid(cam, &hour);
        self.draw_mark(cam, view);
        self.draw_standing(cam, view, pups, toys);
        self.draw_whale(cam, view);
        self.draw_smoke(cam, view.clock);
        self.draw_fog(cam, &hour);
        if self.place.map.is_lake() {
            self.draw_jellies(cam, view.clock);
        }
        self.draw_drifting(cam, view);
        self.light_up(cam, view, &hour, pups, toys);
        self.mood.lay(&mut self.frame, cam, view, &hour, &self.place.ground, &self.backdrop, &self.glow);
        self.draw_rain(cam, view);
        self.draw_notes(cam, view, toys);
        self.draw_sparks(cam, view, toys);
        self.cut_walkers();
        self.draw_plan(cam, view);
        self.draw_overhead(cam, view, pups);
    }

    /// Draws a pup and notes which pixels are its own.
    fn draw_walker(&mut self, cam: (i32, i32), view: &View, p: &PupView, part: (f32, f32)) {
        let at = (p.x - cam.0 - art_pup::FEET.0, p.y - cam.1 - art_pup::FEET.1);
        let place = |n: i32| (at.0 + n % WALKER.0, at.1 + n / WALKER.0);
        let size = 0..WALKER.0 * WALKER.1;
        let before: Vec<u32> = size.clone().map(|n| self.frame.get(place(n).0, place(n).1)).collect();
        self.draw_pup(cam, view, p);
        let own = |n: i32| {
            let new = self.frame.get(place(n).0, place(n).1);
            if new == before[n as usize] { 0 } else { new }
        };
        let px = size.map(own).collect();
        self.walkers.push(Walker { at, part, px });
    }

    /// Shows every pixel of the walkers together with what the frame has there.
    fn each_walker_pixel(&mut self, change: impl Fn(&mut u32, u32)) {
        for walker in &mut self.walkers {
            for (n, p) in walker.px.iter_mut().enumerate().filter(|(_, p)| **p != 0) {
                let n = n as i32;
                change(p, self.frame.get(walker.at.0 + n % WALKER.0, walker.at.1 + n / WALKER.0));
            }
        }
    }

    /// Draws something that walkers behind it can be seen through. Whatever
    /// else is drawn over a walker hides it.
    fn see_through(&mut self, draw: impl FnOnce(&mut Canvas)) {
        self.each_walker_pixel(|p, now| *p = if *p == now { now } else { 0 });
        draw(&mut self.frame);
        self.each_walker_pixel(|p, now| *p = now);
    }

    /// Lifts the walkers off the finished picture.
    fn cut_walkers(&mut self) {
        self.each_walker_pixel(|p, now| *p = OPAQUE | now);
        // They stand up to a pixel further right and down than they were
        // drawn. What comes to light there continues what is next to it.
        for walker in &self.walkers {
            let (w, h) = WALKER;
            let own = |x: i32, y: i32| (0..w).contains(&x) && (0..h).contains(&y) && walker.px[(y * w + x) as usize] != 0;
            for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| own(x, y)) {
                let next = [(-1, 0), (0, -1), (-1, -1)].into_iter().find(|d| !own(x + d.0, y + d.1));
                if let Some((dx, dy)) = next {
                    let (px, py) = (walker.at.0 + x, walker.at.1 + y);
                    if px + dx >= 0 && py + dy >= 0 {
                        self.frame.set(px, py, self.frame.get(px + dx, py + dy));
                    }
                }
            }
        }
    }

    fn draw_ground(&mut self, cam: (i32, i32), view: &View, hour: &Hour) {
        let painter = Painter::new(&self.place.ground, &self.noise, view, hour);
        let painter = if self.place.map.is_lake() { painter.with_moon(view) } else { painter };
        self.backdrop.follow(cam, &painter);
        let heavens = sky(view.minute);
        let night = (hour.dark * 256.0) as i32;
        let w = self.frame.w;
        for sy in 0..self.frame.h {
            let (y, from) = (sy + cam.1, (sy * w) as usize);
            self.backdrop.copy_colors(y, &mut self.frame.px[from..][..w as usize]);
            for &(left, right) in &self.place.gaps[y as usize] {
                for sx in (left - cam.0).max(0)..(right - cam.0).min(w) {
                    let color =
                        self.sky_at(sx + cam.0 * 3 / 5, sy + cam.1 * 3 / 5, view.clock as i32, &heavens, night);
                    // The shadow of a bridge on the clouds.
                    let dim = self.place.ground.land[self.place.ground.index(sx + cam.0, y)] as i32;
                    let color = if dim > 0 { mix(color, [0x6A74C0, 0x0C0A24][(night > 128) as usize], dim) } else { color };
                    self.frame.px[from + sx as usize] = LIT | color;
                }
            }
        }
    }

    /// Clouds and stars far below the island. They move less than the ground
    /// when the camera moves, which makes the island float.
    fn sky_at(&self, x: i32, y: i32, t: i32, tones: &[u32; 5], night: i32) -> u32 {
        let r = hash(x, y, 95);
        if night > 60 && r % 330 == 0 {
            let twinkle = (t as f32 / 600.0 + (r >> 12) as f32).sin() > -0.4;
            return if twinkle { [0xFFFFFF, 0xCFE0FF, 0xFFE3F2][(r >> 20) as usize % 3] } else { tones[4] };
        }
        let drift = t / 420;
        let a = tex(&self.noise.clouds, (x + drift + y / 3) / 2, y - x / 4);
        let b = tex(&self.noise.clouds, (x - y / 2) / 4 + 50, (y + x / 5) / 2 - drift / 2);
        let v = a * 3 + b * 4;
        let level = (v - 480) as f32 / 170.0 + (bayer(x, y) - 8) as f32 / 40.0;
        tones[(level.max(0.0) as usize).min(4)]
    }

    fn water_depth(&self, x: i32, y: i32) -> u8 {
        let ground = &self.place.ground;
        if ground.has(x, y) { ground.depth[ground.index(x, y)] } else { 0 }
    }

    /// Whether it is as on the warm island: petals and seeds in the air, and no
    /// snow. So it is on the third one.
    fn is_warm(&self, x: i32, y: i32) -> bool {
        self.warm_at(x, y) > 128 || self.warm_at(x, y) == OWN
    }

    fn warm_at(&self, x: i32, y: i32) -> u8 {
        self.place.ground.warm[self.place.ground.index(x, y)]
    }

    /// Fish gliding under the surface: dark by day, softly glowing at night.
    fn draw_fish_shadows(&mut self, cam: (i32, i32), clock: u32, hour: &Hour) {
        let lake = self.place.map.is_lake();
        // In ponds the fish stay near a place that is known to be water, and
        // so most of the places looked at have none.
        let count = if lake { 380 } else { 160 };
        for n in 0..count {
            let part = |k: i32| hash(n, k, 96) as f32 / u32::MAX as f32;
            let home = if lake {
                (part(1) * WORLD_W as f32, part(2) * WORLD_H as f32)
            } else {
                (260.0 + part(1) * 1000.0, 270.0 + part(2) * 520.0)
            };
            let depth = self.water_depth(home.0 as i32, home.1 as i32);
            if depth <= if lake { 90 } else { 40 } {
                continue;
            }
            let t = clock as f32 / (5200.0 + part(3) * 5000.0) + part(4) * 9.0;
            let room = if lake { 1.0 } else { 0.4 };
            let (rx, ry) = ((40.0 + part(5) * 70.0) * room, (14.0 + part(6) * 26.0) * room);
            let (x, y) = (home.0 + t.sin() * rx, home.1 + (t * 1.7).cos() * ry);
            let (vx, vy) = (t.cos() * rx, -(t * 1.7).sin() * 1.7 * ry);
            let speed = (vx * vx + vy * vy).sqrt().max(0.01);
            let (ux, uy) = (vx / speed, vy / speed);
            // A few are far too big for this lake.
            let half = if lake && n % 15 == 0 { 17 } else { 4 + (part(7) * 6.0) as i32 };
            let wiggle = (clock as f32 / if half > 12 { 420.0 } else { 160.0 } + part(8) * 6.0).sin();
            let tint = [0x9FF3E4, 0xF7B8DC, 0xBFC2FF][n as usize % 3];
            self.fish_shadow(cam, hour, (x, y), (ux, uy), half, wiggle, (tint, 40, 1.0));
        }
        if lake {
            self.draw_great_ones(cam, clock, hour);
        }
    }

    /// What lives in the heart of the harbour lake is large and slow. It comes
    /// up now and then, and sinks again.
    fn draw_great_ones(&mut self, cam: (i32, i32), clock: u32, hour: &Hour) {
        let at = |v: f32, by: i32| (v + by as f32) * TILE as f32;
        let middle = (at(third::HEART.0, third::ISLAND.at.0), at(third::HEART.1, third::ISLAND.at.1));
        for (n, half) in [(0, 27), (1, 21), (2, 32)] {
            let t = clock as f32 / (9000.0 + n as f32 * 2300.0) + n as f32 * 2.1;
            let seen = ((clock as f32 / (7400.0 + n as f32 * 3100.0) + n as f32 * 1.9).sin() * 1.6 + 0.5).clamp(0.0, 1.0);
            let (rx, ry) = (72.0 - n as f32 * 12.0, 30.0 - n as f32 * 5.0);
            let at = (middle.0 + t.sin() * rx, middle.1 + (t * 1.6).cos() * ry);
            let (vx, vy) = (t.cos() * rx, -(t * 1.6).sin() * 1.6 * ry);
            let speed = vx.hypot(vy).max(0.01);
            let wiggle = (clock as f32 / 700.0 + n as f32).sin() * 0.8;
            self.fish_shadow(cam, hour, at, (vx / speed, vy / speed), half, wiggle, (0x7FA4E4, 150, seen * if hour.dark > 0.35 { 0.5 } else { 1.2 }));
        }
    }

    /// The shadow of a fish around a point, seen from above. Of `look` the first
    /// is how it glows at night, the second how deep the water must be, and the
    /// third how well it is seen.
    #[allow(clippy::too_many_arguments)]
    fn fish_shadow(
        &mut self, cam: (i32, i32), hour: &Hour, (x, y): (f32, f32), (ux, uy): (f32, f32), half: i32, wiggle: f32, look: (u32, u8, f32),
    ) {
        let (tint, deep, strength) = look;
        let reach = half * 3 / 2 + 2;
        let (fx, fy) = (x as i32 - cam.0, y as i32 - cam.1);
        if fx < -reach || fy < -reach || fx > self.frame.w + reach || fy > self.frame.h + reach {
            return;
        }
        for py in y as i32 - reach..=y as i32 + reach {
            for px in x as i32 - reach..=x as i32 + reach {
                // Position along the body from the nose back, and across it.
                let (dx, dy) = (px as f32 - x, py as f32 - y);
                let along = -(dx * ux + dy * uy) / half as f32;
                let across = dy * ux - dx * uy - wiggle * (along + 1.0) * 0.12 * half as f32;
                // The large ones have fins and a strong tail.
                let (fins, neck) = if half > 18 { ((1.0 - (along + 0.1).abs() * 5.0).max(0.0) * 0.3, 0.1) } else { (0.0, 0.0) };
                let thick = match along {
                    a if a.abs() <= 1.0 => ((1.0 - a * a).sqrt() * 0.34 + fins).max(if a > 0.0 { neck } else { 0.0 }) * half as f32 + 0.3,
                    a if (1.0..1.5).contains(&a) => (a - 0.9) * half as f32 * 0.7,
                    _ => 0.0,
                };
                let (fx, fy) = (px - cam.0, py - cam.1);
                if across.abs() < thick && self.water_depth(px, py) > deep && self.frame.solid(fx, fy) {
                    // In the pool of the whale they glow at any time.
                    let dark = if self.pool.is_some_and(|pool| pool.holds(px, py)) { 1.4 } else { hour.dark };
                    if half > 18 && deep > 0 && dark <= 0.35 {
                        // So deep down it is dark already.
                        self.frame.blend(fx, fy, 0x090A22, (84.0 * strength) as i32);
                    } else if dark > 0.35 {
                        let under = self.frame.get(fx, fy);
                        let base = if under < OPAQUE { under } else { lit_by(under, hour.cold) };
                        self.frame.glow(fx, fy, mix(base & 0xFF_FFFF, tint, (dark * 92.0 * strength) as i32));
                    } else {
                        self.frame.blend(fx, fy, 0x2A2560, (66.0 * strength) as i32);
                    }
                }
            }
        }
    }

    /// Where the fish of a line drags its float. It swims in flat circles, the
    /// wider the rarer it is, as far as there is water.
    pub fn tug(&self, pup: (i32, i32), bobber: (i32, i32), fish: &FishView) -> Tug {
        let at = (bobber.0 as f32, bobber.1 as f32);
        let (dx, dy) = (at.0 - pup.0 as f32, at.1 - pup.1 as f32);
        let far = dx.hypot(dy).max(1.0);
        let away = (dx / far, dy / far);
        // While the float is under, the fish comes in and has it only then.
        let held = if fish.pulled { (fish.age - UNDER).max(0.0) } else { fish.age };
        let wide = [3.0, 5.0, 8.0, 11.0, 14.0][fish.rarity.min(4) as usize];
        let up = if away.1 < 0.0 { -1.0 } else { 1.0 };
        let wet = |x: f32, y: f32| self.water_depth((at.0 + x) as i32, (at.1 + y) as i32) > 0;
        let wide = [1.0, 0.5].map(|part| wide * part).into_iter().find(|w| wet(*w, 0.0) && wet(-w, 0.0) && wet(0.0, up * w * 0.7)).unwrap_or(0.0);
        let turn = held * std::f32::consts::TAU / (1.1 + fish.shadow as f32 * 0.05);
        let wide = wide * smooth((held / 0.5).min(1.0));
        let near = (fish.hits.min(4) * 3) as f32;
        let near = if wet(-away.0 * near, -away.1 * near) { near } else { 0.0 };
        let drag = (turn.sin() * wide - away.0 * near, up * (1.0 - turn.cos()) * wide * 0.35 - away.1 * near);
        let float = (at.0 + drag.0, at.1 + drag.1);
        // It glides in from the deep and then turns with the float.
        let comes = smooth((fish.age / 0.5).min(1.0));
        let (sx, sy) = (turn.cos(), up * turn.sin() * 0.35);
        let heading = (sx * comes - away.0 * (1.0 - comes) * 1.1, sy * comes - away.1 * (1.0 - comes) * 1.1);
        let long = heading.0.hypot(heading.1).max(0.01);
        let back = (1.0 - comes) * 34.0;
        Tug {
            float,
            fish: (float.0 + away.0 * back, float.1 + away.1 * back + 3.0),
            heading: (heading.0 / long, heading.1 / long),
            strength: comes,
        }
    }

    /// What hangs on the lines, and what just got away from them.
    fn draw_hooked(&mut self, cam: (i32, i32), clock: u32, hour: &Hour, pups: &[PupView]) {
        for p in pups {
            if let Some(f) = p.fled.filter(|f| f.shadow > 0 && (0.0..FLEES).contains(&f.age)) {
                let t = f.age / FLEES;
                let far = t * t * 90.0;
                let at = (f.from.fish.0 + f.away.0 * far, f.from.fish.1 + f.away.1 * far);
                // It turns away first.
                let turned = smooth((t * 4.0).min(1.0));
                let (was, to) = (f.from.heading, f.away);
                let (hx, hy) = (was.0 + (to.0 * 1.1 - was.0) * turned, was.1 + (to.1 * 1.1 - was.1) * turned);
                let long = hx.hypot(hy).max(0.01);
                let wiggle = (clock as f32 / 60.0).sin() * 1.6;
                self.fish_shadow(cam, hour, at, (hx / long, hy / long), f.shadow as i32, wiggle, (TINTS[0], 0, 2.2 * f.from.strength * (1.0 - t)));
            }
            let Some((line, fish)) = p.line.filter(|l| l.age >= FLIGHT).and_then(|l| Some((l, l.fish?))) else { continue };
            let tug = self.tug((p.x, p.y), line.bobber, &fish);
            let wiggle = (clock as f32 / (60.0 + fish.shadow as f32 * 9.0)).sin() * 1.3;
            self.known_fish(cam, clock, hour, (fish.rarity, fish.shadow), tug.fish, tug.heading, wiggle, tug.strength);
        }
    }

    /// A fish whose rarity can be seen: something rare has a light around it.
    #[allow(clippy::too_many_arguments)]
    fn known_fish(
        &mut self, cam: (i32, i32), clock: u32, hour: &Hour, (rarity, shadow): (u8, u8), at: (f32, f32), heading: (f32, f32), wiggle: f32, strength: f32,
    ) {
        let tint = TINTS[rarity.min(4) as usize];
        let (x, y) = (at.0 as i32, at.1 as i32);
        let (wide, tall) = (shadow as i32 * 3 / 2 + 12, shadow as i32 * 4 / 5 + 10);
        let (sx, sy) = (x - cam.0, y - cam.1);
        if sx < -wide || sy < -tall || sx > self.frame.w + wide || sy > self.frame.h + tall {
            return;
        }
        if rarity >= 2 {
            let pulse = 0.8 + (clock as f32 / 300.0).sin() * 0.2;
            for py in -tall..=tall {
                for px in -wide..=wide {
                    let r = (px as f32 / wide as f32).hypot(py as f32 / tall as f32);
                    let (fx, fy) = (sx + px, sy + py);
                    if r < 1.0 && self.water_depth(x + px, y + py) > 0 && self.frame.solid(fx, fy) {
                        // Two steps of light, woven into each other.
                        let light = (1.0 - r) * 3.0 + if (px + py) & 1 == 0 { 0.25 } else { -0.25 };
                        self.frame.blend(fx, fy, tint, (light.round().clamp(0.0, 3.0) * 58.0 * pulse * strength) as i32);
                    }
                }
            }
        }
        self.fish_shadow(cam, hour, at, heading, shadow as i32, wiggle, (tint, 0, 2.2 * strength));
    }

    /// Floats that fish drag around, with their wakes.
    fn draw_strays(&mut self, cam: (i32, i32), view: &View, hour: &Hour) {
        let clock = view.clock;
        for (n, s) in view.strays.iter().enumerate() {
            // Two lines of foam that part and fade.
            for (i, &(x, y, (hx, hy), age)) in s.wake.iter().enumerate() {
                let (sx, sy) = (x - cam.0 as f32, y - cam.1 as f32);
                if sx < -12.0 || sy < -12.0 || sx > self.frame.w as f32 + 12.0 || sy > self.frame.h as f32 + 12.0 {
                    continue;
                }
                let wide = 1.5 + age * 8.0;
                let strength = ((1.0 - age).max(0.0) * 190.0) as i32;
                for side in [-wide, wide] {
                    // Broken into short strokes, as all light on these waves.
                    if (i as i32 + side as i32).rem_euclid(5) == 4 {
                        continue;
                    }
                    let (px, py) = ((x - hy * side) as i32, (y + hx * side * 0.7) as i32);
                    if self.water_depth(px, py) > 0 {
                        self.frame.blend(px - cam.0, py - cam.1, FOAM, strength);
                        self.frame.blend(px + 1 - cam.0, py - cam.1, FOAM, strength / 2);
                    }
                }
            }
            if s.shadow > 0 {
                let ahead = (s.shadow + 5) as f32;
                let fish = (s.at.0 + s.heading.0 * ahead, s.at.1 + s.heading.1 * ahead + 2.0);
                let pace = if s.swims { 70.0 } else { 130.0 };
                let wiggle = (clock as f32 / (pace + s.shadow as f32 * 9.0)).sin() * if s.swims { 1.2 } else { 0.6 };
                self.known_fish(cam, clock, hour, (s.rarity, s.shadow), fish, s.heading, wiggle, 1.0);
            }
            let (x, y) = (s.at.0.round() as i32, s.at.1.round() as i32);
            if self.water_depth(x, y) == 0 {
                continue;
            }
            if !s.swims {
                for late in [0, 1200] {
                    let t = ((clock + late + n as u32 * 700) % 2400) as f32 / 2400.0;
                    self.ring(cam, x, y + 1, 2.0 + t * 9.0, ((1.0 - t) * 150.0) as i32);
                }
            }
            let (bx, by) = (x - cam.0, y - cam.1 + ((clock as f32 / 420.0 + n as f32).sin() * 0.9).round() as i32);
            self.float(bx, by, s.color);
            self.frame.blend(bx - 1, by, 0x123049, 110);
            self.frame.blend(bx, by, 0x123049, 110);
            self.frame.blend(bx + 1, by, 0x123049, 110);
            // It flashes now and then, so that it is found on a small screen.
            let flash = (clock / 90 + n as u32 * 9) % 24;
            if flash < 4 {
                let long = if flash == 1 || flash == 2 { 2 } else { 1 };
                for d in -long..=long {
                    self.frame.glow(bx + d, by - 5, FOAM);
                    self.frame.glow(bx, by - 5 + d, FOAM);
                }
            }
        }
    }

    /// The float of a line, with its foot on the water.
    fn float(&mut self, bx: i32, y: i32, color: u32) {
        self.frame.rect(bx - 1, y - 4, 3, 2, color);
        self.frame.rect(bx - 1, y - 2, 3, 2, 0xFFFDF4);
        self.frame.set(bx - 1, y - 4, shade(color, 124));
        self.frame.set(bx, y - 5, shade(color, 60));
    }

    /// Where the float of a line is, in the world.
    fn float_of(&self, p: &PupView, line: &LineView) -> (i32, i32) {
        let (x, y) = line.bobber;
        let float = if let Some(fish) = &line.fish {
            self.tug((p.x, p.y), (x, y), fish).float
        } else if let Some(f) = p.fled.filter(|f| (0.0..SLACKENS).contains(&f.age)) {
            let t = smooth(f.age / SLACKENS);
            let (fx, fy) = f.from.float;
            (fx + (x as f32 - fx) * t, fy + (y as f32 - fy) * t)
        } else {
            return (x, y);
        };
        (float.0.round() as i32, float.1.round() as i32)
    }

    /// Light on the waves: short flat strokes that grow and shrink again, in
    /// drifting groups with calm water between them.
    fn draw_glints(&mut self, cam: (i32, i32), clock: u32, hour: &Hour) {
        const CELL: (i32, i32) = (19, 7);
        let t = clock as i32;
        let night = (hour.dark * 150.0) as i32;
        for gy in cam.1 / CELL.1 - 1..=(cam.1 + self.frame.h) / CELL.1 + 1 {
            for gx in cam.0 / CELL.0 - 1..=(cam.0 + self.frame.w) / CELL.0 + 1 {
                let r = hash(gx, gy, 110) as i32 & 0xFF_FFFF;
                let life = 2600 + r % 2400;
                let (turn, age) = ((t + r) / life, (t + r) % life);
                let r = hash(gx + turn * 57, gy, 111) as i32 & 0xFF_FFFF;
                let group = tex(&self.noise.clouds, gx * 7 + t / 900, gy * 5 - t / 1400);
                if group < 122 + r % 30 {
                    continue;
                }
                let swell = (age as f32 / life as f32 * std::f32::consts::PI).sin();
                let half = (swell * (2 + r / 32 % 6) as f32).round() as i32;
                let x = gx * CELL.0 + r / 512 % CELL.0 + age / 700;
                let y = gy * CELL.1 + r / 16_384 % CELL.1;
                // A second stroke hangs under one end of the first.
                let under = if r & 1 == 0 { 1..=half + 1 } else { -half - 1..=-1 };
                let strokes = (-half..=half).map(|dx| (dx, 0, 116)).chain(under.map(|dx| (dx, 1, 58)));
                for (dx, dy, strength) in strokes {
                    let (px, py) = (x + dx, y + dy);
                    let (fx, fy) = (px - cam.0, py - cam.1);
                    let open = self.water_depth(px, py) > 20
                        && self.place.ground.land[self.place.ground.index(px, py)] != SHADED;
                    if half == 0 || !open || !self.frame.solid(fx, fy) {
                        continue;
                    }
                    let under = self.frame.get(fx, fy);
                    let lit = mix(under & 0xFF_FFFF, FOAM, strength);
                    if under < OPAQUE || night > 0 {
                        let tint = if self.is_warm(px, py) { 0xFFD2E4 } else { 0xA6F4F2 };
                        let base = if under < OPAQUE { under } else { lit_by(lit, hour.at(self.warm_at(px, py) as i32)) };
                        self.frame.glow(fx, fy, mix(base & 0xFF_FFFF, tint, night * strength / 116));
                    } else {
                        self.frame.set(fx, fy, lit);
                    }
                }
            }
        }
    }

    /// Lanterns in the dark water of the harbour: strokes of gold that the
    /// waves pull apart.
    fn draw_mirrored(&mut self, cam: (i32, i32), clock: u32, hour: &Hour) {
        let mirrored = std::mem::take(&mut self.place.mirrored);
        let t = clock as f32 / 620.0;
        let boats = self.boat_mirrors();
        for &(x, y, half) in mirrored.iter().chain(&boats) {
            let long = 15 + half * 2;
            let (sx, sy) = (x - cam.0, y - cam.1);
            if sx < -20 || sy < -40 || sx > self.frame.w + 20 || sy > self.frame.h + 40 {
                continue;
            }
            for dy in -long..=long {
                let near = 1.0 - (dy as f32 / long as f32).abs();
                // Flat strokes, some of them missing where a wave turns away.
                let r = hash(x, dy.div_euclid(2), 153) as i32 & 0xFFFF;
                let wave = (t + r as f32 * 0.01).sin();
                if (dy + (t * 1.5) as i32).rem_euclid(4) == 3 || (near < 0.55 && wave < -0.5) {
                    continue;
                }
                let wide = (half as f32 * (near * 1.3).min(1.0) + wave * 1.5).round() as i32;
                let aside = ((dy as f32 * 0.5 + t).sin() * 1.1 + (r % 3 - 1) as f32 * (1.0 - near) * 2.0).round() as i32;
                for dx in -wide..=wide {
                    let (px, py) = (x + dx + aside, y + dy);
                    let (fx, fy) = (px - cam.0, py - cam.1);
                    let under = self.frame.get(fx, fy);
                    if self.water_depth(px, py) < 8 || under == 0 {
                        continue;
                    }
                    let inner = dx.abs() * 2 < wide && near > 0.3;
                    let strength = 50 + (near * 120.0) as i32 + if inner { 40 } else { 0 };
                    let gold = if inner { 0xFFD890 } else { 0xF79A58 };
                    if hour.dark > 0.05 && under >= OPAQUE {
                        let base = lit_by(under & 0xFF_FFFF, hour.at(OWN as i32));
                        self.frame.glow(fx, fy, mix(base, gold, strength));
                    } else {
                        self.frame.blend(fx, fy, gold, strength * 3 / 4);
                    }
                }
            }
        }
        self.place.mirrored = mirrored;
    }

    fn draw_floating(&mut self, cam: (i32, i32), clock: u32) {
        for &(kind, x, y) in &self.place.floating {
            let drift = ((clock as f32 / 1700.0 + x as f32).sin() * 1.3).round() as i32;
            self.frame.draw(&self.lilies[kind], x - cam.0 + drift - 6, y - cam.1 - 4, false);
        }
    }

    fn ring(&mut self, cam: (i32, i32), x: i32, y: i32, radius: f32, strength: i32) {
        let steps = (radius * 7.0) as i32 + 6;
        for i in 0..steps {
            let angle = i as f32 / steps as f32 * std::f32::consts::TAU;
            let px = x + (angle.cos() * radius).round() as i32;
            let py = y + (angle.sin() * radius * 0.5).round() as i32;
            if self.water_depth(px, py) > 0 {
                self.frame.blend(px - cam.0, py - cam.1, FOAM, strength);
            }
        }
    }

    fn draw_ripples(&mut self, cam: (i32, i32), view: &View, pups: &[PupView]) {
        for p in pups {
            if let Some(Prize { age, from: Some(at), .. }) = p.prize {
                self.splash(cam, at, age);
            }
            let Some(line) = p.line.filter(|l| l.age >= FLIGHT) else { continue };
            self.splash(cam, line.bobber, line.age - FLIGHT);
            let at = self.float_of(p, &line);
            let biting = line.calls || line.fish.is_some();
            if let Some(fish) = line.fish.filter(|f| f.pulled) {
                self.splash(cam, at, fish.age);
                self.splash(cam, at, fish.age - UNDER);
            }
            let span = if biting { 500 } else { 2400 };
            for k in 0..2 {
                let t = ((view.clock + k * span / 2) % span) as f32 / span as f32;
                let reach = if biting { 13.0 } else { 9.0 };
                self.ring(cam, at.0, at.1 + 1, 2.0 + t * reach, ((1.0 - t) * 190.0) as i32);
            }
        }
        let drops = (view.rain * 46.0) as i32;
        for n in 0..drops {
            let life = 900;
            let turn = view.clock as i32 / life + n;
            let t = ((view.clock as i32 + n * 71) % life) as f32 / life as f32;
            let r = hash(n, turn, 97) as i32 & 0xFF_FFFF;
            let (x, y) = (cam.0 + r % self.frame.w, cam.1 + r / 700 % self.frame.h);
            self.ring(cam, x, y, 1.0 + t * 5.0, ((1.0 - t) * 130.0) as i32);
        }
    }

    /// Something broke the surface `age` seconds ago: two wide rings, and
    /// drops that fly up and fall back.
    fn splash(&mut self, cam: (i32, i32), (x, y): (i32, i32), age: f32) {
        const LASTS: f32 = 0.6;
        if !(0.0..LASTS).contains(&age) {
            return;
        }
        let t = age / LASTS;
        self.ring(cam, x, y, 3.0 + t * 15.0, ((1.0 - t) * 230.0) as i32);
        self.ring(cam, x, y, 2.0 + t * 8.0, ((1.0 - t) * 230.0) as i32);
        for n in 0..9 {
            let side = (n - 4) as f32;
            let up = 16.0 + (hash(n, x, 112) % 9) as f32;
            let (dx, dy) = (side * 3.2 * t, -(t * (1.0 - t)) * 4.0 * up);
            let (px, py) = (x + dx.round() as i32 - cam.0, y + dy.round() as i32 - cam.1);
            self.frame.set(px, py, FOAM);
            if n % 2 == 0 {
                self.frame.blend(px, py + 1, FOAM, 150);
            }
        }
    }

    /// Four corners that close in on the place the player walks to.
    fn draw_mark(&mut self, cam: (i32, i32), view: &View) {
        let Some(((x, y), t)) = view.mark else { return };
        let (x, y) = (x - cam.0, y - cam.1);
        let far = 4 + ((1.0 - t) * 5.0) as i32;
        let strength = ((1.0 - t) * 400.0).min(230.0) as i32;
        for (sx, sy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            let (cx, cy) = (x + sx * far, y + sy * (far * 2 / 3));
            for (dx, dy) in [(0, 0), (-sx, 0), (-2 * sx, 0), (0, -sy)] {
                self.frame.blend(cx + dx, cy + dy + 1, 0x2C1650, strength / 2);
                self.frame.blend(cx + dx, cy + dy, 0xFFFBE8, strength);
            }
        }
    }

    fn draw_standing(&mut self, cam: (i32, i32), view: &View, pups: &[PupView], toys: &[ToyView]) {
        self.walkers.clear();
        let boats = std::mem::take(&mut self.boats);
        // Whoever sits in a boat is drawn with it.
        let ashore = pups.iter().enumerate().filter(|(n, _)| !boats.iter().any(|b| b.sitters.contains(n)));
        let mut order: Vec<Mover> = toys.iter().map(Mover::Toy).chain(ashore.map(|(_, p)| Mover::Pup(p))).collect();
        order.extend(boats.iter().map(|b| Mover::Boat(b, pups)));
        for hold in &view.holds {
            if hold.cage {
                order.extend([Mover::Cage(hold, false), Mover::Cage(hold, true)]);
            } else if hold.age >= 0 {
                order.push(Mover::Leash(hold));
            }
        }
        order.sort_by_key(Mover::y);
        let mut next = order.into_iter().peekable();
        let standing = std::mem::take(&mut self.place.standing);
        let lifted = self.plan.as_ref().and_then(|p| p.lifted);
        let (top, bottom) = (cam.1 - 110, cam.1 + self.frame.h + 150);
        for s in &standing {
            while let Some(m) = next.next_if(|m| m.y() <= s.front()) {
                self.draw_mover(cam, view, m);
            }
            let near = s.y > top && s.y < bottom && s.x > cam.0 - 110 && s.x < cam.0 + self.frame.w + 110;
            if near && (s.id == 0 || Some(s.id) != lifted) {
                self.draw_prop(cam, view, s);
            }
        }
        for m in next {
            self.draw_mover(cam, view, m);
        }
        self.place.standing = standing;
        self.boats = boats;
        self.each_walker_pixel(|p, now| *p = if *p == now { now } else { 0 });
    }

    fn draw_leash(&mut self, cam: (i32, i32), hold: &HoldView) {
        let here = |end: art_hold::End| art_hold::End { x: end.x - cam.0, y: end.y - cam.1, ..end };
        if let Some((by, tint)) = hold.by {
            art_hold::bind(&mut self.frame, here(by), here(hold.held), tint);
        }
    }

    fn draw_cage(&mut self, cam: (i32, i32), hold: &HoldView, front: bool) {
        let lift = if hold.gone > 0 { Some(art_hold::rise(hold.gone)) } else { art_hold::fall(hold.age) };
        let Some(lift) = lift else { return };
        let shake = if hold.shake { hold.age / 45 % 2 * 2 - 1 } else { 0 };
        let (x, y) = (hold.held.x - cam.0, hold.held.y - cam.1);
        if !front {
            self.shadow(x, y + 3, (25 - lift / 9).max(6));
        }
        let cages = std::mem::take(&mut self.cages);
        self.frame.draw(&cages[front as usize], x + shake - art_hold::FEET.0, y - lift - art_hold::FEET.1, false);
        self.cages = cages;
    }

    fn draw_mover(&mut self, cam: (i32, i32), view: &View, mover: Mover) {
        match mover {
            Mover::Leash(h) => self.draw_leash(cam, h),
            Mover::Boat(b, pups) => self.draw_boat(cam, view, b, pups),
            Mover::Cage(h, front) => self.draw_cage(cam, h, front),
            Mover::Pup(p) => match p.between {
                Some(part) => self.draw_walker(cam, view, p, part),
                None => self.draw_pup(cam, view, p),
            },
            Mover::Toy(t) => {
                let (x, y) = (t.x - cam.0, t.y - cam.1);
                if t.shadow > 0 {
                    self.shadow(x + 1, y, (t.shadow - t.lift / 4).max(3));
                }
                self.frame.draw(&t.art, x - art_toys::FOOT.0, y - art_toys::FOOT.1 - t.lift, false);
            }
        }
    }

    /// The firefly with its halo, and bubbles that show the light of the sky.
    fn draw_sparks(&mut self, cam: (i32, i32), view: &View, toys: &[ToyView]) {
        for s in toys.iter().filter_map(|t| t.spark) {
            let (x, y) = (s.x - cam.0, s.y - s.up - cam.1);
            for dy in -13..=13 {
                for dx in -13..=13i32 {
                    let far = (dx as f32).hypot(dy as f32);
                    if far < 13.0 {
                        self.frame.blend(x + dx, y + dy, 0xFFE884, ((1.0 - far / 13.0).powi(2) * 230.0 * s.bright) as i32);
                    }
                }
            }
            // Wings that are never still, and a body like a small lamp.
            let wing = view.clock / 50 % 2;
            for side in [-1, 1] {
                self.frame.set(x + side * 2, y - 2 - wing as i32, 0xEAF6FF);
                self.frame.set(x + side * 3, y - 2 - wing as i32 * 2, 0xC8E2F4);
            }
            let body = mix(0xE0A83C, 0xFFFBD2, (s.bright * 256.0) as i32);
            self.frame.rect(x - 1, y - 1, 3, 3, body);
            self.frame.set(x, y + 2, body);
            self.frame.set(x, y - 2, 0x3A2C4E);
            let ray = 4 + (view.clock / 160 % 3) as i32;
            if s.bright > 0.7 {
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    self.frame.set(x + dx * ray, y + dy * ray, 0xFFF6C0);
                }
            }
        }
        for b in toys.iter().flat_map(|t| &t.bubbles) {
            let (x, y, r) = (b.x - cam.0, b.y - b.up - cam.1, b.size);
            let tint = [0xBDEBFF, 0xF9C6EA, 0xD6C8FF, 0xC9F7DF][b.tint as usize % 4];
            if b.burst > 0.0 {
                let far = r as f32 + b.burst * 5.0;
                for n in 0..7 {
                    let a = n as f32 * 0.9;
                    self.frame.blend(x + (a.cos() * far) as i32, y + (a.sin() * far) as i32, tint, ((1.0 - b.burst) * 256.0) as i32);
                }
                continue;
            }
            for dy in -r..=r {
                for dx in -r..=r {
                    let far = ((dx * dx + dy * dy) as f32).sqrt();
                    let t = if far > r as f32 + 0.4 { 0 } else if far > r as f32 - 0.8 { 190 } else { 38 };
                    if t > 0 {
                        self.frame.blend(x + dx, y + dy, tint, t);
                    }
                }
            }
            if r > 2 {
                self.frame.set(x - r / 2, y - r / 2, 0xFFFFFF);
                self.frame.set(x - r / 2 + 1, y - r / 2, 0xFFFFFF);
                self.frame.blend(x + r / 2, y + r / 2, 0xFFFFFF, 130);
            }
        }
    }

    /// Music that can be seen: notes that sway upwards.
    fn draw_notes(&mut self, cam: (i32, i32), view: &View, toys: &[ToyView]) {
        const NOTES: [[&str; 6]; 2] = [
            ["..nn.", "..n.n", "..n..", ".nn..", "nnn..", ".n..."],
            [".nnnn", ".n..n", ".n..n", "nn.nn", "nn.nn", "....."],
        ];
        for t in toys.iter().filter(|t| t.music) {
            for n in 0..3 {
                let life = 2400;
                let clock = view.clock as i32 + n * life / 3 + t.x * 31;
                let (age, turn) = (clock % life, clock / life);
                let r = hash(n, turn, 121) as i32 & 0xFFFF;
                let sway = (age as f32 / 260.0 + r as f32).sin() * 3.0;
                let (x, y) = (t.x - cam.0 + r % 27 - 15 + sway as i32, t.y - cam.1 - 26 - age / 70);
                if age > life * 9 / 10 {
                    continue;
                }
                let color = [0xFFE08A, 0xF7A8C4, 0x9CF0EA][(r / 32) as usize % 3];
                let rows = &NOTES[(r / 128) as usize % 2];
                for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                    self.frame.stamp(x + dx, y + dy, rows, false, |_, _, _| Some(0x3A2C4E));
                }
                self.frame.stamp(x, y, rows, false, |_, _, _| Some(color));
            }
        }
    }

    fn shadow(&mut self, x: i32, y: i32, half: i32) {
        let ry = (half as f32 * 0.38).max(2.0);
        self.see_through(|frame| {
            for dy in -(ry as i32)..=ry as i32 {
                for dx in -half..=half {
                    let d = (dx * dx) as f32 / (half * half) as f32 + (dy * dy) as f32 / (ry * ry);
                    if d <= 1.0 && (d < 0.75 || (x + dx + y + dy) & 1 == 0) {
                        frame.blend(x + dx, y + dy, 0x2C1650, 84);
                    }
                }
            }
        });
    }

    /// Rugs and the like lie under everybody's feet.
    fn draw_flat(&mut self, cam: (i32, i32), view: &View) {
        let flat = std::mem::take(&mut self.place.flat);
        let lifted = self.plan.as_ref().and_then(|p| p.lifted);
        for it in flat.iter().filter(|it| Some(it.id) != lifted) {
            self.draw_prop(cam, view, it);
        }
        self.place.flat = flat;
    }

    fn draw_prop(&mut self, cam: (i32, i32), view: &View, it: &Standing) {
        // The boatkeeper is never quite still.
        let posed;
        let it = if it.kind() == Some(Prop::Boatkeeper) {
            let near = view.me.is_some_and(|(x, y)| (x - it.x).abs() < 44 && (y - it.y).abs() < 36);
            let pose = self.keeper.unwrap_or_else(|| art_keeper::pose_at(view.clock, near));
            posed = Standing { picture: Picture::Thing(Prop::Boatkeeper, pose as u8), ..*it };
            &posed
        } else {
            it
        };
        let (sx, sy) = (it.x - cam.0, it.y - cam.1);
        let mut sprites = std::mem::take(&mut self.sprites);
        // What was never drawn cannot be clicked, so the usual picture is needed
        // as well.
        let mut s = sprites.get(it.picture);
        let sleeper = it.kind() == Some(Prop::Sleeper);
        if sleeper && self.nap.shape != art_sleeper::Pose::default() {
            s = sprites.get(Picture::Sleeper(self.nap.shape));
        }
        if s.shadow > 0 && !it.kind().is_some_and(Prop::is_flat) {
            self.shadow(sx + s.shadow / 5, sy - 1, s.shadow);
        }
        // See-through while the player stands behind it, or two pups who kiss.
        let pairs = view.deeds.iter().flat_map(|d| [d.a, d.b]).map(|(x, y)| (x, y + 13));
        let faded = self.plan.is_none() && view.me.into_iter().chain(pairs).any(|feet| hides(it, s, feet) && !(sleeper && at_ear(it, feet)));
        let breeze = Breeze { swing: self.swing_of(it), ..Breeze::over(it, s, view) };
        if faded {
            self.see_through(|frame| each_pixel(s, it, cam, &breeze, |x, y, p| frame.blend(x, y, p & 0xFF_FFFF, 96)));
        } else {
            let frame = &mut self.frame;
            each_pixel(s, it, cam, &breeze, |x, y, p| {
                if p >= OPAQUE { frame.set(x, y, p & 0xFF_FFFF) } else { frame.glow(x, y, p) }
            });
            self.grow_over(cam, it, s);
        }
        match it.kind() {
            Some(Prop::Fire) => self.draw_flames(sx, sy - 11, view),
            Some(Prop::Watcher) => self.draw_eye(cam, view, it),
            Some(Prop::Sleeper) => self.draw_petals(sx, sy),
            Some(Prop::Islet) if it.look() == 3 => {
                self.draw_fall(sx + if it.flip { -FALL.0 } else { FALL.0 }, sy + FALL.1 + breeze.lift, view.clock);
            }
            Some(Prop::PaperBoat) => {
                let sway = (view.clock as f32 / 1400.0).sin();
                self.ring(cam, it.x, it.y - 1, 25.0 + sway * 2.0, 110);
                self.ring(cam, it.x, it.y - 1, 31.0 - sway * 2.0, 60);
            }
            Some(Prop::WaterLight) => {
                let sway = (view.clock as f32 / 1500.0 + it.x as f32).sin();
                self.ring(cam, it.x, it.y - 1, 13.0 + sway * 1.5, 80);
            }
            Some(Prop::Rowboat) => {
                let sway = (view.clock as f32 / 1700.0 + 1.0).sin();
                self.ring(cam, it.x - 4, it.y - 2, 29.0 + sway * 2.0, 90);
            }
            _ if !faded => {
                self.draw_what_moves(cam, view, it);
                self.draw_harbour((sx, sy), view, it, s);
            }
            _ => {}
        }
        self.sprites = sprites;
    }

    /// Water, flames or a fish on something that somebody built.
    fn draw_what_moves(&mut self, cam: (i32, i32), view: &View, it: &Standing) {
        let Some(kind) = it.kind() else { return };
        let species = fish::get(it.fish).filter(|_| it.fish != NO_FISH);
        let fish = species.map(|s| &*self.fish.entry(it.fish).or_insert_with(|| art_fish::draw(s, it.fish)));
        let foot = (it.x - cam.0, it.y - cam.1);
        art_decor::draw_moving(&mut self.frame, kind, it.look(), &Moving { foot, flip: it.flip, clock: view.clock, fish });
    }

    /// An open door of the harbour, and its bell while it rings.
    fn draw_harbour(&mut self, foot: (i32, i32), view: &View, it: &Standing, s: &Sprite) {
        let Some(number) = it.kind().and_then(|kind| art_decor::door_of(kind, it.look())) else { return };
        if let Some(door) = view.doors.iter().find(|d| d.number == number) {
            art_decor::draw_open(&mut self.frame, s, number, foot, door.open);
            self.see_through(|frame| art_decor::light_before(frame, number, foot, door.open));
        }
        if let Some(age) = view.bell.filter(|_| number == art_decor::TOWER) {
            art_decor::draw_bell(&mut self.frame, foot, age);
        }
    }

    /// Blades of the ground itself grow over the feet.
    fn grow_over(&mut self, cam: (i32, i32), it: &Standing, s: &Sprite) {
        let foot = if it.flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
        for &(col, row) in &s.roots {
            let wx = it.x - foot + if it.flip { s.art.w - 1 - col } else { col };
            let wy = it.y - s.foot.1 + row;
            let soil = self.place.ground.land[self.place.ground.index(wx, wy + 2)];
            let wild = matches!(self.place.map.tile_at(wx, wy + 2), Tile::Moss | Tile::Bloom);
            if soil < OPAQUE || !wild {
                continue;
            }
            for k in 0..(hash(wx, it.y, 108) % 5) as i32 - 1 {
                self.frame.set(wx - cam.0, wy - cam.1 - k, shade(soil & 0xFF_FFFF, 94 + k * 9));
            }
        }
    }

    /// Water that pours off an islet and turns to mist.
    fn draw_fall(&mut self, x: i32, y: i32, clock: u32) {
        for dx in -5..=5i32 {
            let long = 74 + (hash(dx, 1, 109) % 26) as i32;
            for dy in 0..long {
                let run = (dy * 2 - clock as i32 / 14 + dx * 23).rem_euclid(26);
                let t = 220 - dy * 220 / long;
                let color = if run < 7 { 0xFFFFFF } else if dx.abs() > 3 { 0xA4E2E8 } else { 0x86D6E0 };
                self.frame.blend(x + dx + (dy as f32 * 0.05).sin() as i32, y + dy, color, t);
            }
        }
    }

    /// The eye of a standing stone: it opens now and then, always when the
    /// player comes near, and looks at them.
    fn draw_eye(&mut self, cam: (i32, i32), view: &View, it: &Standing) {
        let (x, eye) = (it.x, watcher_eye(it.look(), it.flip));
        let (ex, ey) = (x + eye.0, it.y + eye.1);
        let me = view.me.map(|(mx, my)| ((mx - ex) as f32, (my - 16 - ey) as f32));
        let far = me.map_or(f32::MAX, |(dx, dy)| (dx * dx + dy * dy).sqrt());
        let clock = view.clock as i32 + x * 37;
        let awake = far < 110.0 || hash(clock / 5000, x, 104) % 3 == 0;
        if !awake || clock % 3700 < 140 {
            return;
        }
        let (lx, ly) = match me {
            Some((dx, dy)) if far < 320.0 => (dx / far.max(1.0) * 2.6, dy / far.max(1.0) * 1.3),
            _ => ((clock as f32 / 1900.0).sin() * 2.6, 0.0),
        };
        for dy in -4..=4i32 {
            for dx in -7..=7i32 {
                let (fx, fy) = (dx as f32 / 6.8, dy as f32 / 4.3);
                if fx * fx + fy * fy > 1.0 {
                    continue;
                }
                let (ix, iy) = (dx as f32 - lx, dy as f32 - ly);
                let d = ix * ix + iy * iy;
                let color = match d {
                    d if d < 2.2 => 0x1B1238,
                    d if d < 11.0 => 0x6FF0E6,
                    d if d < 15.0 => 0x3A8FB8,
                    _ => 0xF4F0FF,
                };
                self.frame.glow(ex - cam.0 + dx, ey - cam.1 + dy, color);
            }
        }
        self.frame.glow(ex - cam.0 + lx as i32 - 1, ey - cam.1 + ly as i32 - 1, 0xFFFFFF);
    }

    fn draw_flames(&mut self, x: i32, y: i32, view: &View) {
        let t = view.clock as i32 / 85;
        let strength = 1.0 - view.rain * 0.45;
        for dx in -5..=5i32 {
            let flicker = (hash(dx.div_euclid(2), t, 98) % 7) as f32;
            let tall = ((12.0 - (dx * dx) as f32 * 0.42 + flicker) * strength) as i32;
            for dy in 0..tall.max(0) {
                let heat = dy as f32 / tall as f32 + dx.abs() as f32 * 0.09;
                let color = match heat {
                    h if h < 0.28 => 0xFFF6C8,
                    h if h < 0.52 => 0xFFD257,
                    h if h < 0.78 => 0xF79436,
                    _ => 0xE65C7E,
                };
                self.frame.glow(x + dx, y - dy, color);
            }
        }
        for n in 0..5 {
            let life = 1500;
            let age = (view.clock as i32 + n * 317) % life;
            let r = hash(n, (view.clock as i32 + n * 317) / life, 99) as i32 & 0xFFFF;
            let drift = r % 13 - 6 + ((age as f32 / 180.0 + n as f32).sin() * 2.0) as i32;
            self.frame.glow(x + drift, y - 12 - age / 46, if age < 800 { 0xFFD257 } else { 0xE86A9A });
        }
    }

    fn draw_pup(&mut self, cam: (i32, i32), view: &View, p: &PupView) {
        let (x, y) = (p.x - cam.0, p.y - cam.1);
        if x < -160 || y < -160 || x > self.frame.w + 160 || y > self.frame.h + 160 {
            return;
        }
        // Whoever sits high up throws no shadow on the seat.
        if p.lift == 0 {
            self.shadow(x, y, 8);
        }
        let behind = p.line.is_some_and(|l| l.bobber.1 < p.y - 12);
        if let Some(line) = p.line.filter(|_| behind) {
            self.draw_line(cam, view.clock, p, line);
        }
        let (left, top) = (x - art_pup::FEET.0, y - art_pup::FEET.1 - p.lift);
        self.frame.draw(p.art, left, top, false);
        if p.exhaling {
            // Everything above the belly moves down over it.
            for row in (0..art_pup::FEET.1 - 5).rev() {
                for col in 0..p.art.w {
                    if p.art.solid(col, row) {
                        let (px, py) = (left + col, top + row + 1);
                        self.frame.set(px, py, p.art.get(col, row) & 0xFF_FFFF);
                    }
                }
            }
        }
        if let Some(line) = p.line.filter(|_| !behind) {
            self.draw_line(cam, view.clock, p, line);
        }
        if let Some(cup) = &p.cup {
            art_decor::draw_cup(&mut self.frame, (x, y - p.lift), cup, view.clock);
        }
    }

    fn draw_line(&mut self, cam: (i32, i32), clock: u32, p: &PupView, line: LineView) {
        let [rod, handle, float] = line.colors;
        let at = self.float_of(p, &line);
        let (bx, by) = (at.0 - cam.0, at.1 - cam.1);
        let biting = line.calls || line.fish.is_some();
        let under = line.fish.is_some_and(|f| f.pulled && f.age < UNDER);
        let (px, py) = (p.x - cam.0, p.y - cam.1 - p.lift);
        let (dx, dy) = ((bx - px) as f32, (by - py) as f32);
        let far = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / far, dy / far);
        let hand = (px + (ux * 7.0) as i32, py - if p.sitting { 7 } else { 9 } + (uy * 2.0) as i32);
        // The larger the fish, the lower it bends the rod.
        let bend = line.fish.map_or(0, |f| f.shadow as i32 / 3);
        let tug = if biting { (clock as i32 / 70) % 2 * 2 + bend } else { 0 };
        // The rod swings back over the shoulder before it throws.
        let flying = (line.age / FLIGHT).clamp(0.0, 1.0);
        let swing = ((flying - 0.1) * 3.0).clamp(-0.3, 1.0);
        let tip = (hand.0 + (ux * 24.0 * swing) as i32, hand.1 - 17 + (uy * 11.0 * swing) as i32 + tug);
        let tip = if swing < 1.0 { (tip.0, tip.1 - 5) } else { tip };
        self.frame.line((hand.0, hand.1 + 1), (tip.0, tip.1 + 1), shade(rod, 42));
        self.frame.line(hand, tip, rod);
        let grip = (hand.0 + (tip.0 - hand.0) / 4, hand.1 + (tip.1 - hand.1) / 4);
        self.frame.line(hand, grip, handle);

        let air = ((flying - 0.3) / 0.7).clamp(0.0, 1.0);
        let (bx, by) = if air < 1.0 {
            let (fx, fy) = ((bx - tip.0) as f32 * air, (by - tip.1) as f32 * air);
            (tip.0 + fx as i32, tip.1 + fy as i32 - ((air * (1.0 - air)) * 96.0) as i32 + 3)
        } else {
            (bx, by)
        };

        // The line hangs in a curve, tight during a bite.
        let sag = if biting { 1.0 } else { 7.0 * air };
        let steps = far as i32 + 10;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let x = tip.0 as f32 + (bx - tip.0) as f32 * t;
            let y = tip.1 as f32 + (by - 3 - tip.1) as f32 * t + (t * (1.0 - t)) * 4.0 * sag;
            self.frame.blend(x.round() as i32, y.round() as i32, 0xF6F3E6, 150);
        }
        let dip = if air < 1.0 {
            0
        } else if biting {
            (clock as i32 / 90) % 3
        } else {
            ((clock as f32 / 520.0 + p.x as f32).sin() * 0.9).round() as i32
        };
        if under {
            return;
        }
        let y = by + dip;
        self.float(bx, y, float);
        if air < 1.0 {
            return;
        }
        self.frame.blend(bx - 1, y, 0x123049, 110);
        self.frame.blend(bx, y, 0x123049, 110);
        self.frame.blend(bx + 1, y, 0x123049, 110);
    }

    /// Jellyfish that swim through the air of the magic island.
    fn draw_jellies(&mut self, cam: (i32, i32), clock: u32) {
        for n in 0..14 {
            let part = |k: i32| hash(n, k, 106) as f32 / u32::MAX as f32;
            let t = clock as f32 / (9000.0 + part(1) * 7000.0) + part(2) * 7.0;
            let x = (MAGIC.0 * TILE) as f32 + 520.0 + part(3) * 1080.0 + t.sin() * 70.0;
            let y = (MAGIC.1 * TILE) as f32 + 90.0 + part(4) * 520.0 + (t * 1.3).cos() * 40.0;
            let (x, y) = (x as i32, y as i32);
            if self.is_warm(x, y) {
                continue;
            }
            // Bells pump: narrow while they push, wide while they glide.
            let beat = (clock as f32 / 620.0 + part(5) * 6.0).sin();
            let (rx, ry) = (7.0 + beat * 1.2, 6.0 - beat * 0.8);
            let tones: [u32; 3] = if n % 2 == 0 { [0xE6FBFF, 0x9FE4FF, 0x5AA8EE] } else { [0xFBEFFF, 0xDAB4FF, 0x9A78EC] };
            let (fx, fy) = (x - cam.0, y - cam.1 + (beat * 2.0) as i32);
            if fx < -20 || fy < -30 || fx > self.frame.w + 20 || fy > self.frame.h + 20 {
                continue;
            }
            for dy in -8..=16i32 {
                for dx in -10..=10i32 {
                    let (nx, ny) = (dx as f32 / rx, dy as f32 / ry);
                    if dy <= 1 && nx * nx + ny * ny <= 1.0 {
                        let rim = nx * nx + ny * ny > 0.6 || dy == 1;
                        let (color, t) = if rim { (tones[1], 220) } else { (tones[2], 130) };
                        self.shimmer(fx + dx, fy + dy, color, t);
                    } else if dy > 1 && dx % 3 == 0 && dx.abs() < 7 {
                        let wave = ((dy as f32 * 0.5 - clock as f32 / 300.0 + dx as f32).sin() * 1.4) as i32;
                        self.shimmer(fx + dx + wave, fy + dy, tones[1], 210 - dy * 12);
                    }
                }
            }
            self.shimmer(fx - 3, fy - 3, tones[0], 256);
            self.shimmer(fx - 2, fy - 4, tones[0], 256);
        }
    }

    /// Mixes in a colour that shines by itself.
    fn shimmer(&mut self, x: i32, y: i32, color: u32, t: i32) {
        if self.frame.solid(x, y) {
            let under = self.frame.get(x, y) & 0xFF_FFFF;
            self.frame.glow(x, y, mix(under, color, t));
        }
    }

    fn draw_smoke(&mut self, cam: (i32, i32), clock: u32) {
        let chimney = self.place.sleeper.map(|s| (s.0 + CHIMNEY.0, s.1 + CHIMNEY.1, 3.6));
        let mut sources: Vec<(i32, i32, f32)> = chimney.into_iter().collect();
        sources.extend(self.place.fires.iter().map(|f| (f.0, f.1 - 32, 2.0)));
        for (x, y, size) in sources {
            for n in 0..7 {
                let life = 5600.0;
                let t = ((clock as f32 + n as f32 * life / 7.0) % life) / life;
                let cx = x as f32 + t * 13.0 + (t * 7.0 + n as f32).sin() * 2.5 - cam.0 as f32;
                let cy = y as f32 - t * 38.0 - cam.1 as f32;
                let r = size * (0.5 + t);
                for py in (cy - r) as i32..=(cy + r) as i32 {
                    for px in (cx - r) as i32..=(cx + r) as i32 {
                        let (dx, dy) = (px as f32 - cx, py as f32 - cy);
                        if dx * dx + dy * dy <= r * r {
                            self.frame.blend(px, py, 0xFBE9F2, ((1.0 - t) * 110.0) as i32);
                        }
                    }
                }
            }
        }
        self.draw_puffs(cam);
        let Some((hx, hy)) = self.place.sleeper.filter(|_| !self.nap.awake) else { return };
        // The sleeper dreams.
        for n in 0..3 {
            let life = 5400;
            let age = (clock as i32 + n * life / 3) % life;
            let size = 3 + age / 1500;
            let x = hx + NOSE.0 + age / 260 + ((age as f32 / 700.0).sin() * 3.0) as i32 - cam.0;
            let y = hy + NOSE.1 - age / 110 - cam.1;
            if age > life - 500 && age / 60 % 2 == 0 {
                continue;
            }
            for k in 0..=size {
                for (px, py) in [(x + k, y), (x + k, y + size), (x + size - k, y + k)] {
                    self.frame.glow(px, py, 0xFFF4DE);
                }
            }
        }
    }

    fn draw_fog(&mut self, cam: (i32, i32), hour: &Hour) {
        let w = self.frame.w as usize;
        let ground = &self.place.ground;
        for (sy, row) in self.frame.px.chunks_exact_mut(w).enumerate() {
            let y = sy as i32 + cam.1;
            let first = (y * ground.w + cam.0) as usize;
            // The clouds between the islands stay as they are.
            let pool = self.pool.filter(|pool| pool.crosses(y));
            let mut x = 0;
            for part in self.backdrop.mist(y) {
                for (p, &thick) in row[x..].iter_mut().zip(part) {
                    let thick = match pool {
                        Some(pool) if ground.depth[first + x] > 0 && pool.holds(x as i32 + cam.0, y) => thick / 3,
                        _ => thick,
                    };
                    if thick > 0 {
                        let warm = ground.warm[first + x] as i32;
                        *p = misty(*p, thick as i32, warm, hour);
                    }
                    x += 1;
                }
            }
        }
    }

    /// Petals and seeds on the warm side; snow that rises on the cold side.
    fn draw_drifting(&mut self, cam: (i32, i32), view: &View) {
        for n in 0..70 {
            let (x, y) = self.wander(cam, view.clock, n, (0.010, 0.006), 100);
            let (wx, wy) = (x + cam.0, y + cam.1);
            if n < 26 && self.is_warm(wx, wy) {
                let own = self.warm_at(wx, wy) == OWN;
                let color = if own { THIRD.drifts } else { [0xFFC9D2, 0xFFF1DC, 0xFFE08E] }[n as usize % 3];
                self.frame.set(x, y, color);
                if (view.clock / 260 + n as u32) % 3 != 0 {
                    self.frame.set(x + 1, y, shade(color, 86));
                }
            }
            let (x, y) = self.wander(cam, view.clock, n, (0.003, -0.011), 107);
            if !self.is_warm(x + cam.0, y + cam.1) && self.frame.solid(x, y) {
                self.shimmer(x, y, 0xF4FBFF, 210);
                if n % 4 == 0 {
                    self.shimmer(x + 1, y, 0xF4FBFF, 150);
                    self.shimmer(x, y + 1, 0xF4FBFF, 150);
                }
            }
        }
    }

    /// A drifting point that stays in the world while the camera moves.
    fn wander(&self, cam: (i32, i32), clock: u32, n: i32, speed: (f32, f32), seed: u32) -> (i32, i32) {
        let (w, h) = (self.frame.w + 40, self.frame.h + 40);
        let r = hash(n, 0, seed) as i32 & 0xFF_FFFF;
        let t = clock as f32;
        let sway = (t / 900.0 + n as f32 * 1.7).sin() * 7.0;
        let x = r % w + (t * speed.0) as i32 + sway as i32 - cam.0;
        let y = r / 1000 % h + (t * speed.1) as i32 + (sway * 0.5) as i32 - cam.1;
        (x.rem_euclid(w) - 20, y.rem_euclid(h) - 20)
    }

    fn light_up(&mut self, cam: (i32, i32), view: &View, hour: &Hour, pups: &[PupView], toys: &[ToyView]) {
        if !hour.has_lamps() {
            return;
        }
        let tones = tones(hour);
        let w = self.frame.w as usize;
        for (sy, row) in self.glow.chunks_exact_mut(w).enumerate() {
            let mut glow = row.iter_mut();
            for part in self.backdrop.tone(sy as i32 + cam.1) {
                part.iter().zip(&mut glow).for_each(|(&t, g)| *g = tones[t as usize % (SIDES * 2)]);
            }
        }

        {
            let flicker = (hash(view.clock as i32 / 110, 0, 101) % 9) as i32;
            let pulse = |l: &Light| 1.0 + (view.clock as f32 / 1100.0 + l.x as f32).sin() * 0.07;
            let mut lights: Vec<Light> = self
                .place
                .lamps
                .iter()
                .map(|l| Light { color: l.color.map(|c| (c as f32 * pulse(l)) as i32), ..*l })
                .chain(self.place.fires.iter().map(|&(x, y)| Light {
                    x,
                    y: y - 14,
                    radius: 116 + flicker,
                    color: [300, 164, 92],
                }))
                .collect();
            for line in pups.iter().filter_map(|p| p.line) {
                let (x, y) = line.bobber;
                let radius = if line.fish.is_some_and(|f| f.rarity >= 2) { 30 } else { 17 };
                lights.push(Light { x, y, radius, color: [120, 96, 70] });
            }
            lights.extend(view.strays.iter().map(|s| {
                let (x, y) = (s.at.0 as i32, s.at.1 as i32);
                Light { x, y, radius: 34, color: [120, 96, 70] }
            }));
            lights.extend(self.boat_lights());
            lights.extend(view.doors.iter().map(|d| {
                let color = [104.0, 66.0, 34.0].map(|c| (c * d.open) as i32);
                Light { x: d.at.0, y: d.at.1 - 6, radius: 60, color }
            }));
            // Pups stay easy to see in the dark.
            lights.extend(pups.iter().map(|p| Light { x: p.x, y: p.y - 16, radius: 36, color: [92, 84, 96] }));
            lights.extend(toys.iter().map(|t| Light { x: t.x, y: t.y - 10, radius: 44, color: [150, 120, 92] }));
            lights.extend(toys.iter().filter_map(|t| t.spark).map(|s| {
                let color = [230.0, 196.0, 92.0].map(|c: f32| (c * s.bright) as i32);
                Light { x: s.x, y: s.y - s.up / 2, radius: 64, color }
            }));
            lights.extend(toys.iter().filter_map(|t| Some((t, t.glows?))).map(|(t, ((dx, dy), c))| {
                let color = [c >> 16 & 255, c >> 8 & 255, c & 255].map(|c| c as i32);
                Light { x: t.x + dx, y: t.y + dy, radius: 36, color }
            }));
            for l in &mut lights {
                // In the harbour they are lit before all others.
                let strength = if self.warm_at(l.x, l.y) == OWN { (hour.dark * 1.9).min(1.0) } else { hour.dark };
                l.color = l.color.map(|c| (c as f32 * strength) as i32);
            }
            lights.iter().for_each(|l| self.shine(cam, l));
            self.draw_fireflies(cam, view, hour.dark);
        }
    }

    /// Adds a round light in soft steps.
    fn shine(&mut self, cam: (i32, i32), l: &Light) {
        let (cx, cy) = (l.x - cam.0, l.y - cam.1);
        let (w, h) = (self.frame.w, self.frame.h);
        let tall = l.radius * 4 / 5;
        let (left, right) = ((cx - l.radius).max(0), (cx + l.radius).min(w));
        if left >= right {
            return;
        }
        let halo = self.halos.entry(l.radius).or_insert_with(|| Halo::new(l.radius));
        let steps: [Bgr; 16] = std::array::from_fn(|n| {
            let [r, g, b] = l.color.map(|c| (c as f32 * (n as f32 / 7.0)) as i16);
            [b, g, r, 0]
        });
        for y in (cy - tall).max(0)..(cy + tall).min(h) {
            let fade = &halo.level[((y - cy).abs() * halo.wide) as usize..][..halo.wide as usize];
            let glow = &mut self.glow[(y * w + left) as usize..(y * w + right) as usize];
            for (g, x) in glow.iter_mut().zip(left..) {
                let level = fade[(x - cx).unsigned_abs() as usize];
                if level > 0 {
                    let add = steps[(level as usize + bayer(x + cam.0, y + cam.1) as usize) >> 4 & 15];
                    // Somebody may put very many lamps in one place.
                    *g = std::array::from_fn(|c| g[c].saturating_add(add[c]));
                }
            }
        }
    }

    fn draw_fireflies(&mut self, cam: (i32, i32), view: &View, dark: f32) {
        let count = ((dark - 0.35).max(0.0) * 80.0 * (1.0 - view.rain)) as i32;
        for n in 0..count {
            let (x, y) = self.wander(cam, view.clock, n, (0.003, -0.002), 102);
            let blink = (view.clock as f32 / 700.0 + n as f32 * 2.3).sin();
            let (wx, wy) = (x + cam.0, y + cam.1);
            if blink < -0.1 || !self.place.ground.has(wx, wy) || self.water_depth(wx, wy) > 90 {
                continue;
            }
            let (color, body) =
                if self.is_warm(wx, wy) { ([170, 150, 50], 0xFFF6A8) } else { ([50, 150, 170], 0xB8FFF6) };
            self.shine(cam, &Light { x: wx, y: wy, radius: 11, color });
            self.frame.glow(x, y, body);
        }
    }

    /// Bites, prizes and emotes, drawn after the light so they are easy to see.
    fn draw_overhead(&mut self, cam: (i32, i32), view: &View, pups: &[PupView]) {
        for p in pups {
            let tall = if p.caged { 64 } else if p.sitting { 34 } else { 36 };
            let (x, y) = (p.x - cam.0, p.y - cam.1 - tall);
            if let Some(Prize { art: fish, age, lasts, from }) = p.prize {
                // Jumps out of the water in an arc, hangs in the air and
                // sinks away.
                let jump = (age / JUMP).min(1.0);
                let sink = ((age - lasts + 0.3) / 0.3).max(0.0);
                let top = y - 26 + (sink * 8.0) as i32;
                let (fx, fy) = from.map_or((x, y - 6), |f| (f.0 - cam.0, f.1 - cam.1));
                let arc = (jump * (1.0 - jump)) * 4.0 * 30.0;
                let px = fx + ((x - fx) as f32 * jump).round() as i32;
                let py = fy + ((top - fy) as f32 * jump - arc).round() as i32;
                if jump >= 1.0 {
                    for n in 0..6 {
                        let angle = n as f32 * 1.05 + view.clock as f32 / 700.0;
                        let (sx, sy) = (angle.cos() * 25.0, angle.sin() * 13.0);
                        self.frame.set(x + sx as i32, top + sy as i32, 0xFFF3B8);
                    }
                }
                self.frame.draw(fish, px - fish.w / 2, py - fish.h / 2, jump < 1.0 && fx > x);
            } else if p.line.is_some_and(|l| l.calls) {
                let hop = (view.clock as i32 / 90 % 4 - 2).abs();
                self.bubble(x, y - 4 - hop, 4);
            } else if let Some(n) = p.emote {
                let hop = (view.clock as i32 / 220 % 2).abs();
                self.bubble(x, y - 4 - hop, n);
            } else if let Some(deed) = p.asks {
                let hop = (view.clock as i32 / 180 % 6 - 4).max(0);
                self.icon_bubble(x, y - 4 - hop, deeds::icon(deed));
            }
        }
        for d in &view.deeds {
            let on_screen = |p: (i32, i32)| (p.0 - cam.0, p.1 - cam.1);
            deeds::sparkle(&mut self.frame, d.deed, d.age, on_screen(d.a), on_screen(d.b));
        }
    }

    fn bubble(&mut self, x: i32, y: i32, emote: u8) {
        const ICONS: [[&str; 7]; 8] = [
            [".......", ".rr.rr.", "rrrrrrr", "rrrrrrr", ".rrrrr.", "..rrr..", "...r..."],
            [".......", ".k...k.", ".k...k.", ".......", "k.....k", ".k...k.", "..kkk.."],
            [".......", ".k...k.", "k.k.k.k", ".......", ".kkkkk.", ".krrrk.", "..kkk.."],
            [".......", ".k...k.", ".k...k.", ".b...b.", ".bkkkb.", ".k...k.", "......."],
            ["..ooo..", "..ooo..", "..ooo..", "...o...", ".......", "...o...", "...o..."],
            ["..bbb..", ".b...b.", ".....b.", "...bb..", "...b...", ".......", "...b..."],
            ["bbbb...", "..b....", ".b.....", "bbbb...", "....bbb", ".....b.", "....bbb"],
            [".......", "tt...tt", "ttttttt", ".ttttt.", "ttttttt", "tt...tt", "......."],
        ];
        if let Some(icon) = ICONS.get(emote as usize) {
            self.icon_bubble(x, y, icon);
        }
    }

    fn icon_bubble(&mut self, x: i32, y: i32, icon: &[&str]) {
        let (left, top) = (x - 7, y - 15);
        self.frame.rect(left + 1, top - 1, 12, 14, 0x3A3348);
        self.frame.rect(left - 1, top + 1, 16, 10, 0x3A3348);
        self.frame.rect(left, top, 14, 12, 0x3A3348);
        self.frame.rect(left + 1, top, 12, 12, 0xFFFDF4);
        self.frame.rect(left, top + 1, 14, 10, 0xFFFDF4);
        for n in 0..3 {
            self.frame.rect(left + 5 + n, top + 12 + n, 5 - n * 2, 1, 0xFFFDF4);
            self.frame.set(left + 4 + n, top + 12 + n, 0x3A3348);
            self.frame.set(left + 10 - n, top + 12 + n, 0x3A3348);
        }
        self.frame.stamp(left + 3, top + 2, icon, false, |l, _, _| {
            Some(match l {
                'r' => 0xE2574C,
                'b' => 0x4F86C6,
                'o' => 0xF08A3C,
                't' => 0xC9A06A,
                'p' => 0xF29BB2,
                'w' => 0xFFFFFF,
                'n' => 0x8C6BD0,
                _ => 0x3A3348,
            })
        });
    }

    /// Soft rain: a few thin drops, hardly brighter than what is behind them.
    fn draw_rain(&mut self, cam: (i32, i32), view: &View) {
        let count = (view.rain * 80.0) as i32;
        let (w, h) = (self.frame.w + 60, self.frame.h + 40);
        for n in 0..count {
            let r = hash(n, 0, 103) as i32 & 0xFF_FFFF;
            let fall = (view.clock as i64 * (17 + n as i64 % 5 * 2) / 100) as i32;
            let y = (r / 900 + fall - cam.1).rem_euclid(h) - 20;
            // The wind leans it a little.
            let x = (r % w - fall / 4 - cam.0).rem_euclid(w) - 30;
            for k in 0..5 {
                self.frame.blend(x + k / 4, y - k, 0xB9CBEA, 74 - k * 12);
            }
        }
    }
}

/// Whether something in front of these feet hides who stands there.
fn hides(it: &Standing, s: &Sprite, (x, y): (i32, i32)) -> bool {
    let (tall, reach) = match it.picture {
        Picture::Thing(Prop::Islet | Prop::Rib | Prop::Post | Prop::LanternLine | Prop::Rowboat | Prop::WaterLight | Prop::Boatkeeper, _) | Picture::Reeds(_) | Picture::Rope(..) => return false,
        // Low fences hide nobody, and beside the pup some more of a high wall
        // opens, or it would only be seen through a slit.
        Picture::Wall(..) if s.foot.1 < 25 => return false,
        Picture::Wall(..) => (s.foot.1, 23),
        _ if s.art.h <= 40 => return false,
        _ => (s.art.h, s.art.w / 2 - 4),
    };
    y < it.y - 4 && y - 8 > it.y - tall && (x - it.x).abs() < reach
}

/// Whether a pup stands where it scratches the sleeper, in front of it.
fn at_ear(it: &Standing, feet: (i32, i32)) -> bool {
    let far = |ear: usize| {
        let to = pup_shared::sleeper::spot((it.x, it.y), ear);
        (to.0 - feet.0).abs().max((to.1 - feet.1).abs())
    };
    // Beside the head it hides nothing on the last steps either.
    far(0) <= 8 || far(1) <= 2
}

/// How the wind bends something at one moment, and lifts what hovers.
struct Breeze {
    wind: f32,
    gust: f32,
    /// How far the top hangs to one side after a push.
    swing: f32,
    lift: i32,
    /// The hovering part moves as one, the rows at its edge stretch.
    split: i32,
}

impl Breeze {
    fn over(it: &Standing, s: &Sprite, view: &View) -> Self {
        let wind = view.clock as f32 / 1000.0;
        let gust = 0.75 + (wind * 0.37 + it.x as f32 * 0.004).sin() * 0.35 + view.rain * 0.5;
        let lift = ((wind * 1.1 + it.x as f32 * 0.7).sin() * s.hover.1).round() as i32;
        Breeze { wind, gust, swing: 0.0, lift, split: s.hover.0 + lift }
    }
}

/// Shows every pixel of a thing with its place on the frame.
fn each_pixel(s: &Sprite, it: &Standing, cam: (i32, i32), breeze: &Breeze, mut put: impl FnMut(i32, i32, u32)) {
    let foot = if it.flip { s.art.w - 1 - s.foot.0 } else { s.foot.0 };
    let (left, up) = (it.x - cam.0 - foot, it.y - cam.1 - s.foot.1);
    let width = s.art.w as usize;
    // Most things stand still, and there may be hundreds of them.
    let sways = s.sway * breeze.gust != 0.0 || breeze.swing != 0.0;
    for row in breeze.lift.min(0)..s.art.h {
        let from = if row < breeze.split { row - breeze.lift } else { row };
        if !(0..s.art.h).contains(&from) {
            continue;
        }
        let shift = if sways {
            let height = (s.foot.1 - row).max(0) as f32 / s.art.h as f32;
            let wave = (breeze.wind * 1.5 + it.x as f32 * 0.03 + row as f32 * 0.05).sin();
            (wave * breeze.gust * s.sway * height * height + breeze.swing * height).round() as i32
        } else {
            0
        };
        let pixels = &s.art.px[from as usize * width..][..width];
        for (col, p) in (0..).zip(pixels).filter(|(_, p)| **p >= LIT) {
            put(left + if it.flip { s.art.w - 1 - col } else { col } + shift, up + row, *p);
        }
    }
}

/// A pixel with mist in front of it.
fn misty(p: u32, thick: i32, warm: i32, hour: &Hour) -> u32 {
    let color = if warm < 127 && warm != OWN as i32 { 0xD3E4FA } else { 0xFBE6EC };
    // Mist over a glow does not get its darkness later.
    if p < OPAQUE { LIT | mix(p, lit_by(color, hour.at(warm)), thick) } else { OPAQUE | mix(p, color, thick) }
}

/// Room for the light of every pixel, and for one more after an odd number.
fn lights(width: i32, height: i32) -> Vec<Bgr> {
    vec![[0; 4]; (width * height) as usize + 1]
}

impl Hour {
    pub fn of(view: &View) -> Self {
        let sun = daylight(view.minute);
        let dull = [1.0 - view.rain * 0.2, 1.0 - view.rain * 0.17, 1.0 - view.rain * 0.08];
        let side = |tint: [f32; 3]| std::array::from_fn(|c| (sun[c] * dull[c] * tint[c]) as i32);
        // Under a low sun the harbour lies in violet shade already, and its
        // lanterns are what is golden.
        let low = around(view.minute, 18.7, 2.2);
        let evening = [THIRD.light[0] - low * 0.18, THIRD.light[1] + low * 0.03, THIRD.light[2] + low * 0.2];
        let bright = (sun[0] * dull[0] + sun[1] * dull[1] + sun[2] * dull[2]) / 750.0;
        Hour {
            cold: side([0.84, 0.93, 1.06]),
            warm: side([1.03, 0.99, 0.94]),
            own: side(evening),
            dark: (1.0 - bright).clamp(0.0, 0.6) / 0.6,
        }
    }

    /// Whether it is dark enough to see lamps and fires shine.
    pub fn has_lamps(&self) -> bool {
        self.dark > 0.05
    }

    /// How much light the shadow of a cloud takes away in the daytime.
    pub fn cloud_shadow(&self) -> i32 {
        ((1.0 - self.dark * 2.5) * 26.0).max(0.0) as i32
    }

    /// The light where the ground is `warm`, from 0 to 255, see `theme`.
    pub fn at(&self, warm: i32) -> [i32; 3] {
        if warm == OWN as i32 {
            return self.own;
        }
        std::array::from_fn(|c| self.cold[c] + (self.warm[c] - self.cold[c]) * warm / 255)
    }
}

/// The reflection of a moon that is not in the sky, in its real phase.
pub struct Moon {
    /// Cosine of the phase: 1.0 new, -1.0 full.
    phase: f32,
    waxing: bool,
    strength: f32,
    /// Dark side, seas, bright side and rim.
    tones: [u32; 4],
}

impl Moon {
    pub fn of(view: &View) -> Self {
        const DAY: [u32; 4] = [0x7466C4, 0xC3A2F0, 0xF3CFFA, 0xFFE9FF];
        const NIGHT: [u32; 4] = [0x5A4E9A, 0xE6D2EC, 0xFFF3D8, 0xFFFFFF];
        let age = rules::moon_age(view.now_ms);
        let night = around(view.minute, 0.0, 6.5).max(around(view.minute, 24.0, 6.5));
        let night = (night * 2.4).min(1.0);
        Moon {
            phase: (age * std::f32::consts::TAU).cos(),
            waxing: age < 0.5,
            strength: 0.5 + night * 0.5,
            tones: std::array::from_fn(|n| mix(DAY[n], NIGHT[n], (night * 256.0) as i32)),
        }
    }

    /// Its colour and how strongly it shows at a point of the lake.
    pub fn at(&self, x: i32, y: i32) -> Option<(u32, i32)> {
        let (dx, dy) = (x - MOON.0, y - MOON.1);
        let d2 = dx * dx + dy * dy;
        if d2 > (MOON.2 + 10).pow(2) {
            return None;
        }
        if d2 > MOON.2 * MOON.2 {
            return Some((0xE8D9F6, (self.strength * 46.0) as i32));
        }
        let (u, v) = (dx as f32 / MOON.2 as f32, dy as f32 / MOON.2 as f32);
        let edge = (1.0 - v * v).max(0.0).sqrt() * self.phase;
        let bright = if self.waxing { u > edge } else { u < -edge };
        if !bright {
            return Some((self.tones[0], (self.strength * 90.0) as i32));
        }
        // Seas and craters.
        const CRATERS: [(f32, f32, f32); 9] = [
            (-0.42, -0.3, 0.3), (-0.1, -0.5, 0.17), (-0.62, 0.22, 0.2), (-0.2, 0.18, 0.13), (0.35, -0.35, 0.24),
            (0.5, 0.25, 0.28), (0.1, 0.55, 0.2), (-0.38, 0.62, 0.12), (0.2, 0.0, 0.1),
        ];
        let pit = CRATERS.iter().any(|&(cx, cy, r)| {
            let (px, py) = (u - cx, v - cy);
            px * px + py * py < r * r
        });
        let tone = if pit { 1 } else if d2 > (MOON.2 - 5).pow(2) { 3 } else { 2 };
        Some((self.tones[tone], (self.strength * if pit { 176.0 } else { 208.0 }) as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pup_shared::proto::Dir;
    use crate::art_pup::Frame;
    use pup_shared::look::Look;
    
    #[test]
    fn the_music_turns_on_the_bridges() {
        let scene = Scene::new(8, 8);
        let map = &scene.place.map;
        let at = |p: (f32, f32)| {
            let [warm, _, _, harbour, _] = scene.surroundings((p.0 as i32, p.1 as i32), 0);
            (warm, harbour)
        };
        assert_eq!(at((map.spawn.0 as f32, map.spawn.1 as f32)), (1.0, 0.0));
        for b in &map.bridges {
            let mut before = at(b.point(0.0, 0.0));
            for n in 1..=100 {
                let now = at(b.point(n as f32 / 100.0, 0.0));
                // What is not heard at all may jump.
                assert!((now.1 - before.1).abs() < 0.04, "{before:?} {now:?}");
                assert!((now.0 - before.0).abs() < 0.04 || now.1 > 0.96, "{before:?} {now:?}");
                before = now;
            }
            assert_eq!(before.1 > 0.96, b.ends[1] == Realm::Third);
        }
    }

    #[test]
    fn walkers_lie_exactly_where_they_were_cut_out() {
        let art = art_pup::draw(&Look::default(), Dir::Right, Frame::Walk(1), false);
        let mut scene = Scene::new(200, 150);
        let (x, y) = scene.place.map.spawn;
        // In the open, behind each other, at the edge and behind a tree.
        let tree = scene.place.standing.iter().find(|s| s.kind() == Some(Prop::CloudTree)).map(|s| (s.x, s.y)).unwrap();
        for places in [vec![(x, y)], vec![(x, y), (x + 9, y + 6)], vec![(x - 98, y)], vec![(tree.0 + 5, tree.1 - 12)], vec![(tree.0, tree.1 - 14), (tree.0 + 6, tree.1 - 10)]] {
            let (ox, oy) = places[0];
            let corner = if places[0].0 == x - 98 { (x - 100, y - 75) } else { (ox - 100, oy - 75) };
            let view = View { corner, clock: 41_300, now_ms: 1_795_400_300_000, minute: 1200.0, rain: 0.3, me: Some(places[0]), mark: None, deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader: None };
            let mut picture = |between| {
                let pups: Vec<PupView> = places
                    .iter()
                    .map(|&(x, y)| PupView { x, y, front: y, lift: 0, asks: None, caged: false, cup: None, art: &art, sitting: false, line: None, fled: None, emote: None, prize: None, exhaling: false, between })
                    .collect();
                scene.render(&view, &pups, &[]);
                let mut whole = scene.frame.clone();
                for w in &scene.walkers {
                    for (n, p) in w.px.iter().enumerate().filter(|(_, p)| **p != 0) {
                        whole.set(w.at.0 + n as i32 % WALKER.0, w.at.1 + n as i32 / WALKER.0, *p);
                    }
                }
                (scene.walkers.len(), whole.px)
            };
            // Twice, because the glow of a lamp is collected now and then.
            picture(None);
            let (none, plain) = picture(None);
            let (count, laid) = picture(Some((0.0, 0.0)));
            assert_eq!((none, count), (0, places.len()));
            assert!(plain == laid, "{places:?} look different");
        }
    }
}
