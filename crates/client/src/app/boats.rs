//! Boats in the browser: renting one from the boatkeeper, rowing, and everybody
//! who sits in them.

use super::{App, BEHIND_SECS, SYLLABLE_MS, facing, key};
use crate::art_boat::{RESTS, STROKE};
use crate::art_keeper;
use crate::scene::{BoatView, boats};
use pup_shared::boat::{self, AHEAD, BOAT_SLOT, Boat, HEADINGS, MOORINGS, PRICE, SPEED};
use pup_shared::map::{Prop, TILE};
use pup_shared::proto::{ClientMsg, Motion, Pose};
use std::collections::{BTreeMap, HashMap, VecDeque};

/// How quickly a boat comes to its speed, and how lazily it loses it again.
const PULLS: f32 = 3.4;
const GLIDES: f32 = 1.5;
/// A boat turns by an eighth in this time.
const TURN_MS: f64 = 95.0;
/// Pictures of the oars in a second.
const STROKES: f32 = 6.5;
/// Boats keep this far from each other, gently.
const ROOM: f32 = 36.0;
/// So many boats glide between the pixels of the world at the same time.
const SMOOTH: usize = 3;
const WAKE_MS: f64 = 1900.0;
/// Without an answer the boatkeeper waits until the pup has gone so far away.
const WAITS: f32 = 56.0;
/// The boatkeeper talks for so long.
const TALKS_MS: f64 = 1500.0;
/// He is so much taller than a pup, which matters to what stands over his head.
const TALLER: i32 = 20;

pub(super) struct Craft {
    /// As the server knows it. The player's own one is ahead of that.
    boat: Boat,
    x: f32,
    y: f32,
    speed: (f32, f32),
    /// Where it points while it is drawn, and when it turned to there.
    heading: u8,
    turned: f64,
    /// How far the oars are in their stroke.
    stroke: f32,
    rows: bool,
    wake: VecDeque<(f32, f32, (f32, f32), f64)>,
}

#[derive(Default)]
pub(super) struct Fleet {
    boats: BTreeMap<u32, Craft>,
    sent: Option<Boat>,
    /// The player walks to the boats to rent one, or rows home to get out.
    rent_after: bool,
    land_after: bool,
    /// Since when the boatkeeper waits for an answer.
    asked: Option<f64>,
}

impl Fleet {
    pub fn clear(&mut self) {
        self.boats.clear();
        self.sent = None;
        self.stop();
    }

    pub fn stop(&mut self) {
        (self.rent_after, self.land_after) = (false, false);
    }

    pub fn holds(&self, id: u32) -> bool {
        self.holding(id).is_some()
    }

    fn holding(&self, id: u32) -> Option<&Craft> {
        self.boats.values().find(|c| c.boat.holds(id))
    }
}

/// The wanted heading comes an eighth closer, on the shorter way.
fn turn(from: u8, to: u8) -> u8 {
    match (to + HEADINGS - from) % HEADINGS {
        0 => from,
        n if n <= HEADINGS / 2 => (from + 1) % HEADINGS,
        _ => (from + HEADINGS - 1) % HEADINGS,
    }
}

impl App {
    pub(super) fn in_boat(&self) -> bool {
        self.me.is_some_and(|id| self.fleet.holding(id).is_some())
    }

    /// The player's own boat, if it rows itself.
    fn rows(&self) -> Option<&Craft> {
        self.fleet.boats.get(&self.me?)
    }

    // --- news ---------------------------------------------------------------

    pub(super) fn on_boats(&mut self, all: Vec<Boat>) {
        let before = self.in_boat();
        for boat in all {
            let mine = self.me == Some(boat.rower);
            let fresh = !self.fleet.boats.contains_key(&boat.rower);
            let c = self.fleet.boats.entry(boat.rower).or_insert_with(|| Craft {
                boat,
                x: boat.x as f32,
                y: boat.y as f32,
                speed: (0.0, 0.0),
                heading: boat.heading,
                turned: 0.0,
                stroke: 0.0,
                rows: false,
                wake: VecDeque::new(),
            });
            let crew = c.boat.guest != boat.guest;
            if mine && !fresh {
                // Only who is in it is news to the one who rows.
                c.boat.guest = boat.guest;
            } else {
                c.boat = boat;
            }
            if mine && fresh {
                self.fleet.sent = Some(boat);
            }
            for id in [Some(boat.rower), boat.guest].into_iter().flatten() {
                if let Some(a) = self.actors.get_mut(&id) {
                    a.player.motion.pose = Pose::Sit;
                    if a.player.bobber.is_none() && !(mine && !fresh) {
                        a.player.motion.dir = boat::looks(boat.heading);
                    }
                }
            }
            if (fresh || crew) && self.me.is_some_and(|id| boat.holds(id)) {
                self.stop_plans();
                self.heading = None;
                self.sound("board");
                let guest = boat.guest.unwrap_or(0);
                self.event("afloat", &format!("\"on\":true,\"rows\":{mine},\"with\":{}", if mine { guest } else { boat.rower }));
            }
        }
        self.place_crews();
        if !before && self.in_boat() {
            self.sent = self.mine().map(|a| a.player.motion).unwrap_or_default();
        }
    }

    pub(super) fn on_ashore(&mut self, id: u32, at: Motion) {
        let sat = self.fleet.holding(id).map(|c| c.boat.rower);
        if sat == Some(id) {
            self.fleet.boats.remove(&id);
        } else if let Some(c) = sat.and_then(|rower| self.fleet.boats.get_mut(&rower)) {
            c.boat.guest = None;
        }
        let mine = self.me == Some(id);
        let Some(a) = self.actors.get_mut(&id) else { return };
        let far = (a.x - at.x as f32).hypot(a.y - at.y as f32);
        a.player.motion = at;
        (a.x, a.y, a.dir, a.speed) = (at.x as f32, at.y as f32, at.dir, 0.0);
        if !mine {
            return;
        }
        self.sent = at;
        self.fleet.sent = None;
        self.stop_plans();
        self.heading = None;
        self.again = None;
        self.deeds.retain(|d| d.a != id && d.b != id);
        self.sound("board");
        self.event("afloat", "\"on\":false");
        if far > 150.0 {
            // As on every longer way, clouds open over where it is now.
            self.look_at(at.x as f32, at.y as f32 - super::EYES);
            self.clouds = 1.0;
        }
    }

    pub(super) fn on_row_back(&mut self, boat: Boat) {
        self.path.clear();
        self.fleet.land_after = false;
        self.fleet.sent = Some(boat);
        if let Some(c) = self.fleet.boats.get_mut(&boat.rower) {
            c.boat = boat;
            (c.x, c.y, c.speed) = (boat.x as f32, boat.y as f32, (0.0, 0.0));
        }
        self.place_crews();
    }

    // --- the boatkeeper --------------------------------------------------------

    /// The mooring whose free boat is at a point of the world, or the
    /// boatkeeper: where to go for a boat.
    fn quay_at(&self, (x, y): (i32, i32)) -> Option<usize> {
        if !self.scene.place.map.is_lake() {
            return None;
        }
        let (kx, ky) = boat::keeper();
        if (x - kx).abs() < 20 && (-56..4).contains(&(y - ky)) {
            return (0..MOORINGS).min_by_key(|n| (boat::mooring(*n).stand.1 - ky).abs());
        }
        let hit = |n: &usize| {
            let (bx, by) = boat::mooring(*n).boat;
            (x - bx).abs() < 25 && (-13..11).contains(&(y - by)) && self.is_moored(*n)
        };
        (0..MOORINGS).find(hit)
    }

    /// A free boat lies there as long as no other one is in its place.
    fn is_moored(&self, n: usize) -> bool {
        let (x, y) = boat::mooring(n).boat;
        self.fleet.boats.values().all(|c| (c.x - x as f32).abs() > 46.0 || (c.y - y as f32).abs() > 17.0)
    }

    /// The pup goes to the boats. There the boatkeeper asks.
    fn go_to_boats(&mut self, from: (i32, i32), n: usize) {
        if boat::at_mooring(from).is_some() {
            return self.ask_for_boat();
        }
        if self.playing() {
            return self.notice("Stand up from the board first.");
        }
        if !self.walk_right_to(from, boat::mooring(n).stand) {
            return self.notice("There is no way to the boats from here.");
        }
        self.fleet.rent_after = true;
        self.mark = self.path.first().map(|&end| (end, self.now));
        self.straighten(from);
    }

    fn ask_for_boat(&mut self) {
        let Some(a) = self.mine_mut() else { return };
        let (kx, ky) = boat::keeper();
        a.player.motion.dir = facing(kx as f32 - a.x, ky as f32 - a.y);
        a.player.motion.pose = Pose::Stand;
        self.send_motion();
        self.fleet.asked = Some(self.now);
        let first = !self.owned.contains(&(BOAT_SLOT, 0));
        let can = first || self.coins >= PRICE;
        self.event("boatkeeper", &format!("\"on\":true,\"price\":{},\"can\":{can}", if first { 0 } else { PRICE }));
    }

    pub(super) fn end_asking(&mut self) {
        if self.fleet.asked.take().is_some() {
            self.event("boatkeeper", "\"on\":false");
        }
    }

    /// Takes the boat that the boatkeeper has offered, or not.
    pub fn rent(&mut self, yes: bool) {
        if self.fleet.asked.is_none() {
            return;
        }
        self.end_asking();
        if yes {
            self.stop_plans();
            self.send_motion();
            self.tell_server(ClientMsg::Rent);
        }
    }

    /// The usual key, for getting in and out at the boats. Returns whether that
    /// is what it was for.
    pub fn board(&mut self) -> bool {
        if self.passage.is_some() || self.building.is_on() || !self.scene.place.map.is_lake() {
            return false;
        }
        let here = self.mine().map(|a| (a.x as i32, a.y as i32));
        if let Some(c) = self.me.and_then(|id| self.fleet.holding(id)) {
            let near = boat::can_land((c.x as i32, c.y as i32));
            if near {
                self.get_out();
            }
            return near;
        }
        let (kx, ky) = boat::keeper();
        // From the square one comes to his back, at the edge of the quay. Another
        // pup there goes first.
        let back = if self.neighbour().is_none() { -50 } else { -29 };
        let beside = |at: &(i32, i32)| (at.0 - kx).abs() < 34 && (back..30).contains(&(at.1 - ky));
        if let Some(from) = here.filter(|at| boat::at_mooring(*at).is_none() && beside(at)) {
            self.stop_plans();
            self.go_to_boats(from, 0);
            return true;
        }
        let near = here.is_some_and(|at| boat::at_mooring(at).is_some());
        if near && self.fleet.asked.is_some() {
            self.end_asking();
        } else if near {
            self.stop_plans();
            self.ask_for_boat();
        }
        near
    }

    /// Back to the quay, from wherever the boat is.
    pub fn get_out(&mut self) {
        if self.in_boat() {
            self.tell_server(ClientMsg::Ashore);
        }
    }

    /// What can be done with another pup as far as boats go: 1 it could take
    /// the player along, 2 the player could take it along, and then also 4
    /// water is between them, or 8 both sit in one boat. Of 1 and 2, whoever
    /// asks gets into the boat of the other one.
    pub fn aboard(&self, id: u32) -> u32 {
        let Some(me) = self.me else { return 0 };
        match (self.fleet.holding(me), self.fleet.holding(id)) {
            (None, None) => 0,
            (Some(a), Some(b)) if a.boat.rower == b.boat.rower => 8,
            (a, b) => {
                let seat = |c: Option<&Craft>, who: u32| c.is_some_and(|c| c.boat.rower == who && c.boat.guest.is_none());
                let (theirs, mine) = (seat(b, id), seat(a, me));
                // Nobody is called away from another boat that is full.
                4 | theirs as u32 | ((mine && (theirs || b.is_none())) as u32) << 1
            }
        }
    }

    /// Where the boatkeeper is on the screen, and whether it can be
    /// seen, see `labels`.
    pub fn keeper_spot(&self) -> [i32; 3] {
        let (x, y) = boat::keeper();
        let corner = self.corner();
        let (w, h) = (self.scene.frame.w as f32, self.scene.frame.h as f32);
        let (x, y) = (x as f32 - corner.0, (y - TALLER) as f32 - corner.1);
        let seen = self.scene.place.map.is_lake() && self.clouds < 0.4 && (-20.0..w + 20.0).contains(&x) && (0.0..h + 50.0).contains(&y);
        [(x * super::PARTS).round() as i32, (y * super::PARTS).round() as i32, seen as i32]
    }

    // --- clicks -------------------------------------------------------------------

    /// A click on land near the boats goes there. Returns whether it did.
    pub(super) fn click_boats(&mut self, from: (i32, i32), to: (i32, i32)) -> bool {
        let Some(n) = self.quay_at(to) else { return false };
        self.go_to_boats(from, n);
        true
    }

    /// What a click would do as far as boats go, see `pointing`.
    pub(super) fn pointing_boats(&self, to: (i32, i32)) -> Option<u32> {
        let quay = self.quay_at(to).is_some();
        if !self.in_boat() {
            return quay.then_some(if self.playing() { 1 } else { 4 });
        }
        if quay || (boat::at_mooring(to).is_some() && !self.on_open_water(to)) {
            return Some(4);
        }
        let near = self.mine().is_some_and(|a| self.scene.place.map.cast_zone((a.x as i32, a.y as i32), to).is_some());
        Some(if near { 2 } else if self.scene.place.map.tile_at(to.0, to.1).is_water() { 1 } else { 0 })
    }

    /// A click on the world from a boat.
    pub(super) fn click_afloat(&mut self, from: (i32, i32), to: (i32, i32)) {
        let home = self.quay_at(to).or_else(|| boat::at_mooring(to)).filter(|_| !self.on_open_water(to));
        if let Some(n) = home {
            return self.row_home(from, n);
        }
        if let Some(who) = self.stray_at(to) {
            return self.cast_for_stray(from, who, to);
        }
        if self.scene.place.map.cast_zone(from, to).is_some() {
            return self.cast(to);
        }
        if self.rows().is_none() {
            let name = self.me.and_then(|id| self.fleet.holding(id)).and_then(|c| self.actors.get(&c.boat.rower)).map(|a| a.player.name.clone());
            let name = name.unwrap_or_else(|| "The other pup".into());
            return self.notice(&format!("{name} rows this boat. Cast a little closer."));
        }
        self.row_to(from, to);
    }

    /// Water where no free boat lies.
    fn on_open_water(&self, to: (i32, i32)) -> bool {
        self.scene.place.map.tile_at(to.0, to.1).is_water() && self.quay_at(to).is_none()
    }

    fn row_home(&mut self, from: (i32, i32), n: usize) {
        let here = self.me.and_then(|id| self.fleet.holding(id)).map(|c| (c.x as i32, c.y as i32));
        if here.is_some_and(boat::can_land) {
            return self.get_out();
        }
        if self.rows().is_some() {
            self.row_to(from, boat::mooring(n).boat);
            self.fleet.land_after = !self.path.is_empty();
        }
    }

    /// Plans the way of the boat as close to a point as the water allows.
    fn row_to(&mut self, from: (i32, i32), to: (i32, i32)) {
        let far = |p: (i32, i32)| (p.0 - to.0).pow(2) + (p.1 - to.1).pow(2);
        let from = self.rows().map_or(from, |c| (c.x.round() as i32, c.y.round() as i32));
        let Some(end) = self.waters_from(from).into_keys().min_by_key(|p| far(*p)) else { return };
        self.find_water_way(|p| p == end);
        if self.scene.place.map.rowable(to.0, to.1) && self.path.first().is_some_and(|&p| self.clear_water(p, to)) {
            self.path.insert(0, to);
        }
        self.mark = self.path.first().map(|&end| (end, self.now));
        self.straighten(from);
    }

    // --- ways on the water ------------------------------------------------------------

    /// Whether a boat can go straight from one place to another.
    pub(super) fn clear_water(&self, a: (i32, i32), b: (i32, i32)) -> bool {
        let steps = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) / 4).max(1);
        (1..=steps).all(|n| self.scene.place.map.rowable(a.0 + (b.0 - a.0) * n / steps, a.1 + (b.1 - a.1) * n / steps))
    }

    /// Every place where the boat can get to, and where it comes from there.
    fn waters_from(&self, from: (i32, i32)) -> HashMap<(i32, i32), (i32, i32)> {
        let middle = |v: i32| v.div_euclid(TILE) * TILE + TILE / 2;
        let mut came = HashMap::from([(from, from)]);
        let mut queue = VecDeque::from([from]);
        while let Some(at) = queue.pop_front() {
            let (x, y) = (middle(at.0), middle(at.1));
            // The last ones are better only where nothing straight is shorter.
            for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let next = (x + dx * TILE, y + dy * TILE);
                if !came.contains_key(&next) && self.clear_water(at, next) {
                    came.insert(next, at);
                    queue.push_back(next);
                }
            }
        }
        came
    }

    /// Writes the way backwards, like `find_way`: to the place nearest to the
    /// boat where `done` holds.
    pub(super) fn find_water_way(&mut self, done: impl Fn((i32, i32)) -> bool) {
        self.path.clear();
        let Some(from) = self.rows().map(|c| (c.x.round() as i32, c.y.round() as i32)) else { return };
        let came = self.waters_from(from);
        let long = |mut p: (i32, i32)| {
            let mut n = 0;
            while p != from {
                (p, n) = (came[&p], n + 1);
            }
            n
        };
        let Some(end) = came.keys().copied().filter(|p| *p != from && done(*p)).min_by_key(|p| (long(*p), *p)) else { return };
        let mut at = end;
        while at != from {
            self.path.push(at);
            at = came[&at];
        }
    }

    // --- rowing -----------------------------------------------------------------------

    /// What `walk` is on land.
    pub(super) fn row(&mut self, dt: f32) {
        let Some(me) = self.me else { return };
        let finger = self.heading.map(|to| self.world_at(to));
        let keys = self.keys;
        // While somebody has a line out the boat lies still.
        let guest = self.fleet.boats.get(&me).and_then(|c| c.boat.guest);
        let tied = guest.and_then(|id| self.actors.get(&id)).is_some_and(|a| a.player.bobber.is_some());
        let lights = self.scene.place.map.objects.iter().filter(|o| o.kind == Prop::WaterLight).map(|o| (o.x as f32, o.y as f32));
        let others: Vec<(f32, f32)> = self.fleet.boats.iter().filter(|(id, _)| **id != me).map(|(_, c)| (c.x, c.y)).chain(lights).collect();
        // Together they sit side by side on the screen, not behind each other.
        let broadside = self.deeds.iter().any(|d| (d.a == me && Some(d.b) == guest) || (d.b == me && Some(d.a) == guest));
        let map = &self.scene.place.map;
        let Some(c) = self.fleet.boats.get_mut(&me) else {
            self.path.clear();
            return;
        };
        let held = |k: u8| (keys & k != 0) as i32 as f32;
        let mut go = (held(key::RIGHT) - held(key::LEFT), held(key::DOWN) - held(key::UP));
        let (mut pace, mut pulls) = (SPEED, PULLS);
        if go == (0.0, 0.0)
            && let Some((tx, ty)) = finger
        {
            go = (tx as f32 - c.x, ty as f32 - c.y);
            if go.0.hypot(go.1) < 14.0 {
                go = (0.0, 0.0);
            }
        } else if go == (0.0, 0.0)
            && let Some(&(tx, ty)) = self.path.last()
        {
            go = (tx as f32 - c.x, ty as f32 - c.y);
            let far = go.0.hypot(go.1);
            let last = self.path.len() == 1;
            if last {
                // Whoever aims for a place backs the oars before it.
                pace = pace.min(5.0 + far * 1.9);
                pulls *= 2.2;
            }
            if far < if last { 3.0 } else { 9.0 } {
                self.path.pop();
            }
        }
        let far = go.0.hypot(go.1);
        c.rows = far > 0.01;
        let want = if c.rows {
            let (ux, uy) = (go.0 / far, go.1 / far);
            let to = boat::heading(ux, uy);
            if c.heading != to && self.now - c.turned > TURN_MS && !(tied && broadside) {
                (c.heading, c.turned) = (turn(c.heading, to), self.now);
            }
            // It goes where it points, and slowly while it turns.
            let (ax, ay) = AHEAD[c.heading as usize];
            let along = (ax * ux + ay * uy).max(0.2);
            (ux * pace * along, uy * pace * along)
        } else {
            (0.0, 0.0)
        };
        if broadside && !c.rows && !matches!(c.heading, 0 | 4) && self.now - c.turned > TURN_MS {
            let to = if AHEAD[c.heading as usize].0 < 0.0 { 4 } else { 0 };
            (c.heading, c.turned) = (turn(c.heading, to), self.now);
        }
        let ease = 1.0 - (-dt * if c.rows { pulls } else { GLIDES }).exp();
        c.speed.0 += (want.0 - c.speed.0) * ease;
        c.speed.1 += (want.1 - c.speed.1) * ease;
        if tied {
            c.speed = (0.0, 0.0);
        } else if c.speed != (0.0, 0.0) {
            // Boats push each other aside instead of standing in the way, and
            // find their way around the floating lanterns.
            for (ox, oy) in others {
                let (dx, dy) = (c.x - ox, (c.y - oy) * 1.5);
                let near = dx.hypot(dy);
                if near < ROOM && near > 0.1 {
                    let push = (ROOM - near) * 5.0 * dt;
                    c.speed.0 += dx / near * push;
                    c.speed.1 += dy / near * push;
                }
            }
        }
        let pace = c.speed.0.hypot(c.speed.1);
        if pace > SPEED {
            c.speed = (c.speed.0 / pace * SPEED, c.speed.1 / pace * SPEED);
        }
        let free = |x: f32, y: f32| map.rowable(x.round() as i32, y.round() as i32);
        if !c.rows && pace < 4.0 {
            // Comes to rest on a whole pixel.
            c.speed = (0.0, 0.0);
            c.x += (c.x.round() - c.x).clamp(-dt * 6.0, dt * 6.0);
            c.y += (c.y.round() - c.y).clamp(-dt * 6.0, dt * 6.0);
        } else {
            let (dx, dy) = (c.speed.0 * dt, c.speed.1 * dt);
            let before = (c.x, c.y);
            if free(c.x + dx, c.y) { c.x += dx } else { c.speed.0 = 0.0 }
            if free(c.x, c.y + dy) { c.y += dy } else { c.speed.1 = 0.0 }
            if (c.x, c.y) == before && c.rows && !tied && self.now - c.turned > 400.0 {
                self.path.clear();
            }
        }
        (c.boat.x, c.boat.y) = (c.x.round() as u16, c.y.round() as u16);
        (c.boat.heading, c.boat.rows) = (c.heading, c.rows);
        if self.path.is_empty() && keys == 0 && c.rows && self.heading.is_none() {
            // That was the last stroke of the way.
            c.rows = false;
        }
        let (boat, still) = (c.boat, !c.rows);
        let casts = self.now - self.casting < 300.0;
        if let Some(a) = self.mine_mut().filter(|a| !casts && (!still || a.player.bobber.is_none())) {
            a.player.motion.dir = boat::looks(boat.heading);
        }
        if still && self.path.is_empty() {
            if std::mem::take(&mut self.fleet.land_after) {
                return self.get_out();
            }
            self.arrived_there();
        }
    }

    /// The own boat stops where it is, before a line goes out.
    pub(super) fn hold_water(&mut self) {
        let Some(c) = self.me.and_then(|id| self.fleet.boats.get_mut(&id)) else { return };
        c.speed = (0.0, 0.0);
        c.rows = false;
        (c.x, c.y) = (c.x.round(), c.y.round());
        (c.boat.x, c.boat.y, c.boat.rows) = (c.x as u16, c.y as u16, false);
        self.place_crews();
    }

    /// Tells the server where the boat is. Returns whether the player rows.
    pub(super) fn send_boat(&mut self) -> bool {
        let Some(boat) = self.rows().map(|c| c.boat) else { return false };
        let tied = boat.rows && boat.guest.and_then(|id| self.actors.get(&id)).is_some_and(|a| a.player.bobber.is_some());
        if self.fleet.sent != Some(boat) || tied {
            self.fleet.sent = Some(boat);
            self.sent_at = self.now;
            self.tell_server(ClientMsg::Row { x: boat.x, y: boat.y, heading: boat.heading, rows: boat.rows });
        }
        true
    }

    /// Moves the other boats, the oars and the pups, and ends the offer of the
    /// boatkeeper once the pup has gone.
    pub(super) fn go_on_with_boats(&mut self, dt: f32) {
        let (me, now) = (self.me, self.now);
        let mut dips = false;
        for (id, c) in &mut self.fleet.boats {
            let mut pace = c.speed.0.hypot(c.speed.1);
            if Some(*id) != me {
                let (dx, dy) = (c.boat.x as f32 - c.x, c.boat.y as f32 - c.y);
                let far = dx.hypot(dy);
                let wanted = if far < 0.01 { 0.0 } else { (far / BEHIND_SECS).clamp(SPEED * 0.25, SPEED * 3.0) };
                pace += (wanted - pace) * (1.0 - (-dt * 10.0).exp());
                let step = pace.max(SPEED * 0.2) * dt;
                if far <= step || far > 200.0 {
                    (c.x, c.y) = (c.boat.x as f32, c.boat.y as f32);
                } else {
                    (c.x, c.y) = (c.x + dx / far * step, c.y + dy / far * step);
                }
                c.speed = (pace, 0.0);
                c.rows = c.boat.rows;
                if c.heading != c.boat.heading && now - c.turned > TURN_MS {
                    (c.heading, c.turned) = (turn(c.heading, c.boat.heading), now);
                }
            }
            let in_water = |s: f32| s as u8 % STROKE >= STROKE / 2;
            let was = in_water(c.stroke);
            if c.rows {
                c.stroke = (c.stroke + dt * STROKES) % STROKE as f32;
            } else {
                c.stroke = 1.0;
            }
            dips |= Some(*id) == me && c.rows && in_water(c.stroke) && !was;
            let (ax, ay) = AHEAD[c.heading as usize % 8];
            let stern = (c.x - ax * 17.0, c.y - ay * 11.0);
            let moved = c.wake.back().is_none_or(|w| (w.0 - stern.0).hypot(w.1 - stern.1) > 3.5);
            if moved && pace > 14.0 {
                c.wake.push_back((stern.0, stern.1, (ax, ay), now));
            }
            while c.wake.front().is_some_and(|w| now - w.3 > WAKE_MS) {
                c.wake.pop_front();
            }
        }
        if dips {
            self.sound("oar");
        }
        self.place_crews();
        let (kx, ky) = boat::keeper();
        let gone = self.mine().is_none_or(|a| {
            let stand = (0..MOORINGS).map(|n| boat::mooring(n).stand).chain([(kx, ky)]);
            stand.map(|(x, y)| (a.x - x as f32).hypot(a.y - y as f32)).fold(f32::MAX, f32::min) > WAITS
        });
        if gone || self.in_boat() {
            self.end_asking();
        }
    }

    /// Everybody sits where the boat is.
    pub(super) fn place_crews(&mut self) {
        for c in self.fleet.boats.values() {
            let Boat { rower, guest, .. } = c.boat;
            for id in [Some(rower), guest].into_iter().flatten() {
                let Some(a) = self.actors.get_mut(&id) else { continue };
                let (dx, dy) = boat::seat(c.heading, guest == Some(id), guest.is_none());
                (a.x, a.y) = (c.x + dx as f32, c.y + dy as f32);
                let m = &mut a.player.motion;
                (m.x, m.y, m.pose) = (a.x.round() as u16, a.y.round() as u16, Pose::Sit);
                a.dir = m.dir;
                a.speed = 0.0;
            }
        }
    }

    /// The pup has come to where one rents a boat.
    pub(super) fn arrive_at_boats(&mut self) {
        if std::mem::take(&mut self.fleet.rent_after)
            && self.mine().is_some_and(|a| boat::at_mooring((a.x as i32, a.y as i32)).is_some())
        {
            self.ask_for_boat();
        }
    }

    // --- for the picture ------------------------------------------------------------

    /// How high a pup in a boat sits above the water.
    pub(super) fn seat_in_boat(&self, id: u32) -> Option<i32> {
        let c = self.fleet.holding(id)?;
        Some(boats::seat(boats::bob(self.clock(), c.x as i32)))
    }

    fn clock(&self) -> u32 {
        self.now as u64 as u32 & 0x3FFF_FFFF
    }

    /// All boats; `ids` are the pups in the order in which they are drawn.
    pub(super) fn boat_views(&self, ids: &[u32], middle: (f32, f32)) -> Vec<BoatView> {
        if !self.scene.place.map.is_lake() {
            return Vec::new();
        }
        let clock = self.clock();
        let lines = |c: &Craft| [Some(c.boat.rower), c.boat.guest].iter().flatten().any(|id| self.actors.get(id).is_some_and(|a| a.player.bobber.is_some()));
        let glides = |c: &&Craft| self.clouds == 0.0 && (c.x.fract(), c.y.fract()) != (0.0, 0.0) && !lines(c);
        let mut smooth: Vec<_> = self.fleet.boats.values().filter(glides).map(|c| ((c.x - middle.0).hypot(c.y - middle.1) as i32, c.boat.rower)).collect();
        smooth.sort_unstable();
        smooth.truncate(SMOOTH);
        let free = (0..MOORINGS).filter(|n| self.is_moored(*n)).map(|n| {
            let at = boat::mooring(n).boat;
            BoatView { at, heading: 0, stroke: RESTS, sitters: Vec::new(), between: None, bob: boats::bob(clock, at.0 + n as i32 * 31), wake: Vec::new() }
        });
        let taken = self.fleet.boats.values().map(|c| BoatView {
            at: (c.x as i32, c.y as i32),
            heading: c.heading,
            stroke: if c.rows { c.stroke as u8 % STROKE } else { RESTS },
            sitters: ids.iter().enumerate().filter(|(_, id)| c.boat.holds(**id)).map(|(n, _)| n).collect(),
            between: smooth.iter().any(|s| s.1 == c.boat.rower).then(|| (c.x.fract(), c.y.fract())),
            bob: boats::bob(clock, c.x as i32),
            wake: c.wake.iter().map(|&(x, y, to, since)| (x, y, to, ((self.now - since) / WAKE_MS) as f32)).collect(),
        });
        free.chain(taken).collect()
    }

    /// What the boatkeeper does while he talks. Otherwise he minds his rope.
    pub(super) fn keeper_pose(&self) -> Option<art_keeper::Pose> {
        use art_keeper::Pose::{TalkA, TalkB};
        let talks = self.fleet.asked.is_some_and(|since| self.now - since < TALKS_MS);
        talks.then(|| if self.now as u64 / SYLLABLE_MS % 2 == 0 { TalkA } else { TalkB })
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{drain, joined};
    use super::*;
    use pup_shared::proto::{Player, ServerMsg};

    /// The player at a mooring, and another pup beside it.
    fn at_quay() -> (App, u32, u32) {
        let mut app = joined();
        let me = app.me.unwrap();
        let (x, y) = boat::mooring(3).stand;
        let p = app.mine().unwrap().player.clone();
        let motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
        app.actors.clear();
        for id in [me, me + 1] {
            app.on_message(ServerMsg::Player(Player { id, who: id, motion, ..p.clone() }));
        }
        drain(&mut app);
        (app, me, me + 1)
    }

    fn boards(app: &mut App, rower: u32, guest: Option<u32>) {
        let (x, y) = boat::mooring(3).boat;
        app.on_boats(vec![Boat { rower, guest, x: x as u16, y: y as u16, heading: 0, rows: false }]);
    }

    /// Lets the game run, and returns every stroke that was sent.
    fn run(app: &mut App, frames: u32) -> Vec<ClientMsg> {
        let from = app.now;
        (1..=frames).for_each(|n| app.frame(from + n as f64 * 16.0));
        drain(app).0
    }

    fn here(app: &App, rower: u32) -> (f32, f32) {
        let c = &app.fleet.boats[&rower];
        (c.x, c.y)
    }

    #[test]
    fn the_boatkeeper_asks_before_anything_is_paid() {
        let (mut app, ..) = at_quay();
        assert!(app.board());
        let (sent, events) = drain(&mut app);
        assert!(!sent.contains(&ClientMsg::Rent));
        assert!(events.iter().any(|e| e.contains("\"boatkeeper\",\"on\":true,\"price\":0,\"can\":true")), "{events:?}");
        app.rent(false);
        assert!(!drain(&mut app).0.contains(&ClientMsg::Rent));
        // An answer without a question is none.
        app.rent(true);
        assert!(!drain(&mut app).0.contains(&ClientMsg::Rent));
        app.owned.insert((BOAT_SLOT, 0));
        app.coins = PRICE - 1;
        app.board();
        assert!(drain(&mut app).1.iter().any(|e| e.contains("\"price\":15,\"can\":false")));
        app.board();
        app.coins = PRICE;
        app.board();
        app.rent(true);
        assert!(drain(&mut app).0.contains(&ClientMsg::Rent));
    }

    #[test]
    fn whoever_stands_by_the_boatkeeper_is_taken_to_the_boats() {
        let (mut app, ..) = at_quay();
        let (x, y) = boat::keeper();
        let (aside, behind) = ((x + 16, y + 10), (x + 10, y - 40));
        for (click, beside) in [(false, aside), (true, aside), (false, behind)] {
            assert!(app.scene.place.map.walkable(beside.0, beside.1));
            let a = app.mine_mut().unwrap();
            (a.x, a.y) = (beside.0 as f32, beside.1 as f32);
            if click {
                assert!(app.click_boats(beside, (x, y - 40)), "the head of the boatkeeper");
            } else {
                assert!(app.board());
            }
            assert!(app.fleet.asked.is_none());
            run(&mut app, 120);
            assert!(app.fleet.asked.is_some());
            app.end_asking();
        }
    }

    #[test]
    fn a_boat_glides_and_stays_on_the_water() {
        let (mut app, me, _) = at_quay();
        boards(&mut app, me, None);
        assert!(app.in_boat());
        let from = here(&app, me);
        app.set_keys(key::DOWN | key::RIGHT);
        let sent = run(&mut app, 60);
        let strokes: Vec<_> = sent.iter().filter(|m| matches!(m, ClientMsg::Row { .. })).collect();
        assert!((7..14).contains(&strokes.len()), "{} strokes in a second", strokes.len());
        assert!(!sent.iter().any(|m| matches!(m, ClientMsg::Move(m) if m.pose != Pose::Sit)));
        let there = here(&app, me);
        let far = (there.0 - from.0).hypot(there.1 - from.1);
        assert!((40.0..SPEED).contains(&far), "{far} pixels in the first second");
        assert_eq!(app.fleet.boats[&me].heading, 1);
        // It glides on, and comes to rest on a whole pixel.
        app.set_keys(0);
        run(&mut app, 30);
        let on = here(&app, me);
        assert!((on.0 - there.0).hypot(on.1 - there.1) > 8.0);
        run(&mut app, 300);
        let rest = here(&app, me);
        assert_eq!((rest.0.fract(), rest.1.fract()), (0.0, 0.0));
        // Against every shore.
        for keys in [key::UP, key::LEFT, key::DOWN, key::RIGHT, key::UP | key::RIGHT, key::DOWN | key::LEFT] {
            app.set_keys(keys);
            for _ in 0..90 {
                run(&mut app, 6);
                let (x, y) = here(&app, me);
                assert!(app.scene.place.map.rowable(x.round() as i32, y.round() as i32), "{x} {y}");
            }
        }
    }

    #[test]
    fn a_click_rows_there_and_a_click_on_the_quay_goes_home() {
        let (mut app, me, _) = at_quay();
        boards(&mut app, me, None);
        let (x, y) = boat::mooring(3).boat;
        let from = (x, y);
        let to = (x + 230, y + 90);
        app.click_afloat(from, to);
        assert!(!app.path.is_empty());
        run(&mut app, 420);
        let at = here(&app, me);
        assert!((at.0 - to.0 as f32).hypot(at.1 - to.1 as f32) < 14.0, "{at:?} instead of {to:?}");
        // A cast ends where it is, and nothing moves the boat after it.
        app.click_afloat((at.0 as i32, at.1 as i32), (at.0 as i32 + 40, at.1 as i32 + 20));
        let sent = drain(&mut app).0;
        assert!(sent.iter().any(|m| matches!(m, ClientMsg::Cast { .. })), "{sent:?}");
        let at = here(&app, me);
        assert!(!run(&mut app, 40).iter().any(|m| matches!(m, ClientMsg::Row { .. })));
        assert_eq!(here(&app, me), at);
        app.click_afloat((at.0 as i32, at.1 as i32), boat::mooring(3).stand);
        let sent = run(&mut app, 500);
        assert!(sent.contains(&ClientMsg::Ashore));
        let stand = boat::mooring(3).stand;
        app.on_ashore(me, Motion { x: stand.0 as u16, y: stand.1 as u16, ..Motion::default() });
        assert!(!app.in_boat());
        assert!(app.fleet.boats.is_empty());
    }

    #[test]
    fn the_line_of_the_guest_holds_the_boat() {
        let (mut app, me, guest) = at_quay();
        boards(&mut app, me, Some(guest));
        app.actors.get_mut(&guest).unwrap().player.bobber = Some((900, 900));
        let from = here(&app, me);
        app.set_keys(key::RIGHT);
        let sent = run(&mut app, 60);
        assert_eq!(here(&app, me), from);
        // The server hears that somebody wants to go.
        assert!(sent.iter().filter(|m| matches!(m, ClientMsg::Row { rows: true, .. })).count() > 6);
        app.actors.get_mut(&guest).unwrap().player.bobber = None;
        run(&mut app, 60);
        assert!(here(&app, me).0 > from.0 + 30.0);
        // Both sit where the boat is, at every moment.
        let c = &app.fleet.boats[&me];
        for (id, sits) in [(me, false), (guest, true)] {
            let seat = boat::seat(c.heading, sits, false);
            let a = &app.actors[&id];
            assert_eq!((a.x, a.y), (c.x + seat.0 as f32, c.y + seat.1 as f32));
        }
    }

    #[test]
    fn a_guest_does_not_row() {
        let (mut app, me, rower) = at_quay();
        boards(&mut app, rower, Some(me));
        let from = here(&app, rower);
        app.set_keys(key::RIGHT);
        let sent = run(&mut app, 60);
        assert!(!sent.iter().any(|m| matches!(m, ClientMsg::Row { .. })));
        assert_eq!(here(&app, rower), from);
        assert_eq!(app.aboard(rower), 8);
    }

    #[test]
    fn it_is_known_who_has_a_seat_for_whom() {
        let (mut app, me, other) = at_quay();
        assert_eq!((app.aboard(other), app.aboard(other + 1)), (0, 0));
        boards(&mut app, other, None);
        assert_eq!(app.aboard(other), 4 | 1);
        boards(&mut app, me, None);
        assert_eq!(app.aboard(other), 4 | 1 | 2, "a seat in both boats");
        boards(&mut app, other, Some(other + 1));
        assert_eq!((app.aboard(other), app.aboard(other + 1)), (4, 4), "they are on their way already");
    }

    #[test]
    fn boats_are_seen_with_everybody_in_them() {
        let (mut app, me, guest) = at_quay();
        run(&mut app, 2);
        assert_eq!(app.scene.boats.len(), MOORINGS, "the free ones");
        boards(&mut app, me, Some(guest));
        run(&mut app, 2);
        assert_eq!(app.scene.boats.len(), MOORINGS, "one of them is taken");
        assert_eq!(app.scene.boats.last().unwrap().sitters.len(), 2);
        app.set_keys(key::RIGHT);
        run(&mut app, 200);
        assert_eq!(app.scene.boats.len(), MOORINGS + 1, "and there is always one more");
        assert!(app.scene.walkers.len() > 2, "it glides between the pixels");
        assert!(app.scene.boats.last().unwrap().wake.len() > 4);
    }

    #[test]
    fn boats_go_around_the_floating_lanterns() {
        let (mut app, me, _) = at_quay();
        let lights: Vec<_> = app.scene.place.map.objects.iter().filter(|o| o.kind == Prop::WaterLight).map(|o| (o.x, o.y)).collect();
        assert!(!lights.is_empty());
        for (lx, ly) in lights {
            for off in -3..=3 {
                app.fleet.boats.clear();
                app.on_boats(vec![Boat { rower: me, guest: None, x: (lx - 60) as u16, y: (ly + off) as u16, heading: 0, rows: false }]);
                app.set_keys(key::RIGHT);
                run(&mut app, 200);
                let at = here(&app, me);
                assert!(at.0 > lx as f32 + 34.0, "stuck at the lantern {lx} {ly}: {at:?}");
            }
        }
    }

    #[test]
    fn two_boats_slip_past_each_other() {
        let (mut app, me, other) = at_quay();
        boards(&mut app, me, None);
        let (x, y) = boat::mooring(3).boat;
        app.on_boats(vec![Boat { rower: other, guest: None, x: x as u16 + 90, y: y as u16 + 1, heading: 4, rows: false }]);
        app.set_keys(key::RIGHT);
        run(&mut app, 240);
        assert!(here(&app, me).0 > x as f32 + 150.0, "{:?}", here(&app, me));
    }
}
