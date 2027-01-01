//! Inside the shops of the harbour: the way in and out, the trader, and a cup
//! of tea.
//!
//! What a trader says is up to the page. Here it only breathes, works, looks up
//! and moves its mouth, and everybody in the shop sees the same.

use super::harbour::Behind;
use super::{Actor, App, EYES, SYLLABLE_MS, facing};
use crate::art_trader::Pose as Mien;
use crate::scene::room::TraderView;
use pup_shared::map::{Prop, TILE};
use pup_shared::proto::{ClientMsg, Dir, Goal, Pose};
use pup_shared::room::{self, ROOMS, Room, Ware};
use std::collections::HashMap;

/// The number of the trader among the pups, for its bubble and its voice.
pub const TRADER: u32 = u32::MAX - 1;
/// Which of the shops is the tea house.
const TEA: u8 = 4;
/// How far a room may be from the edges of a screen that it does not fit on.
const MARGIN: (f32, f32) = (20.0, 26.0);
/// Whoever talks with the trader has gone away when it is this far.
const EARSHOT: f32 = 22.0;
/// A second request to leave waits for so long.
const LEAVES_MS: f64 = 1_500.0;
/// The trader looks up, and says hello a moment later.
const LOOKS_MS: f64 = 4_200.0;
const HELLO_MS: f64 = 800.0;
const HAPPY_MS: f64 = 2_600.0;
/// So long it pours tea, and then the cup is there.
const POURS_MS: f64 = 2_400.0;
const CUP_MS: f64 = 1_500.0;
/// It works for a while, and then rests, in seconds.
const WORKS: (u64, u64) = (10, 24);
const STROKE_MS: u64 = 430;

/// The shop where the player is.
pub(super) struct Inside {
    pub shop: u8,
    /// When the player came in.
    since: f64,
    /// Until when the trader talks, is happy, pours, and looks at somebody.
    talks: f64,
    happy: f64,
    pours: f64,
    looks: f64,
    /// Whom it still has to greet, and when.
    hello: Vec<(u32, f64)>,
    /// Where the player stands and talks with it.
    talk: Option<(f32, f32)>,
    /// When the player asked to get out.
    leaves: f64,
    /// Since when pups have been sitting.
    seated: HashMap<u32, f64>,
}

impl Inside {
    pub fn new(shop: u8, now: f64) -> Self {
        Inside {
            shop,
            since: now,
            talks: f64::MIN,
            happy: f64::MIN,
            pours: f64::MIN,
            looks: now + LOOKS_MS,
            hello: Vec::new(),
            talk: None,
            leaves: f64::MIN,
            seated: HashMap::new(),
        }
    }

    fn room(&self) -> &'static Room {
        ROOMS[self.shop as usize % ROOMS.len()]
    }
}

impl App {
    /// The player is at the lake, and not on an isle or in a shop.
    pub(super) fn at_lake(&self) -> bool {
        self.visit.is_none() && self.inside.is_none()
    }

    /// The number of the place where the player is, as the server knows it.
    pub(super) fn place_id(&self) -> u32 {
        let inside = self.inside.as_ref().map(|i| room::place_of(i.shop));
        self.visit.as_ref().map(|v| v.owner).or(inside).unwrap_or(0)
    }

    /// World position of the top left corner of the screen. A room is in its
    /// middle, or follows the pup if it does not fit.
    pub(super) fn room_corner(&self) -> (f32, f32) {
        let map = &self.scene.place.map;
        let fit = |at: f32, view: i32, size: i32, margin: f32| {
            let (view, size) = (view as f32, (size * TILE) as f32);
            if view >= size + margin { ((size - view) / 2.0).floor() } else { (at - view / 2.0).clamp(-margin, size + margin - view) }
        };
        let (w, h) = (self.scene.frame.w, self.scene.frame.h);
        (fit(self.camera.0, w, map.w, MARGIN.0), fit(self.camera.1, h, map.h, MARGIN.1) + self.ahead.1)
    }

    // --- in and out ------------------------------------------------------------------

    /// Somebody has come in after the player.
    pub(super) fn newcomer(&mut self, id: u32) {
        let now = self.now;
        let Some(inside) = self.inside.as_mut().filter(|i| now > i.since + 50.0) else { return };
        inside.looks = now + LOOKS_MS;
        inside.hello.push((id, now + HELLO_MS));
        let at = room::px(inside.room().door);
        self.heard("shopbell", at);
    }

    /// Goes back to the harbour.
    pub fn leave_room(&mut self) {
        let now = self.now;
        if self.passage.is_some() {
            return;
        }
        let Some(inside) = self.inside.as_mut().filter(|i| now > i.leaves + LEAVES_MS) else { return };
        inside.leaves = now;
        self.stop_plans();
        self.tell_server(ClientMsg::Travel(Goal::Lake));
    }

    /// What is at a point of the room, and where one goes for it.
    pub(super) fn in_room_at(&self, (x, y): (i32, i32)) -> Option<(Behind, (i32, i32))> {
        let room = self.inside.as_ref()?.room();
        let (tx, ty) = room::px(room.trader);
        let (w, h) = self.trader_size;
        if (x - tx).abs() < (w / 2 - 2).max(12) && (ty - h..ty + 10).contains(&y) {
            return Some((Behind::Trader, self.talk_place()?));
        }
        let door = room::px(room.door);
        if (x - door.0).abs() < 22 && y > door.1 - 9 {
            return Some((Behind::Out, door));
        }
        let hit = |w: &&Ware| {
            let (at, size) = (room::px(w.at), room::px(w.size));
            (x - at.0).abs() <= size.0 / 2 + 1 && (at.1 - size.1 - 1..=at.1 + 1).contains(&y)
        };
        let n = room.wares.iter().position(|w| hit(&w))?;
        Some((Behind::Ware(n as u8), self.before_ware(&room.wares[n])))
    }

    /// Where the player stands to talk: in front of the trader, or beside the
    /// pup that stands there already.
    fn talk_place(&self) -> Option<(i32, i32)> {
        let (x, y) = room::px(self.inside.as_ref()?.room().talk);
        let free = |at: &(i32, i32)| self.clear_way(*at, *at) && !self.is_taken_within(*at, 12);
        [0, -15, 15, -30, 30, -44, 44].map(|dx| (x + dx, y)).into_iter().find(free).or(Some((x, y)))
    }

    /// The best place to look at something on show: below it, as near as one
    /// can come.
    fn before_ware(&self, ware: &Ware) -> (i32, i32) {
        let (x, y) = room::px(ware.at);
        let free = |at: &(i32, i32)| self.clear_way(*at, *at);
        let rows = (6..72).step_by(4).flat_map(|down| [0, -8, 8, -18, 18].map(|dx| (x + dx, y + down)));
        let sides = (-8..40).step_by(8).flat_map(|down| [-16, 16, -26, 26, -38, 38].map(|dx| (x + dx, y + down)));
        rows.chain(sides).find(free).unwrap_or((x, y + 10))
    }

    pub(super) fn go_in_room(&mut self, from: (i32, i32), way: Behind, to: (i32, i32)) {
        self.door_after = Some(way);
        if (from.0 - to.0).abs() < 14 && (from.1 - to.1).abs() < 12 && self.clear_way(from, to) {
            self.path = vec![to];
            return;
        }
        if !self.standing_near(to).is_some_and(|to| self.walk_right_to(from, to)) {
            self.door_after = None;
            return;
        }
        self.mark = self.path.first().map(|&end| (end, self.now));
        self.straighten(from);
    }

    /// The pup stands where it wanted to go.
    pub(super) fn arrive_in_room(&mut self, way: Behind) {
        let Some(room) = self.inside.as_ref().map(Inside::room) else { return };
        if way == Behind::Out {
            return self.leave_room();
        }
        let at = match way {
            Behind::Ware(n) => room.wares.get(n as usize).map_or((0, 0), |w| room::px(w.at)),
            _ => room::px(room.trader),
        };
        let now = self.now;
        let Some(a) = self.mine_mut() else { return };
        let (dx, dy) = (at.0 as f32 - a.x, at.1 as f32 - a.y);
        a.player.motion.dir = if way == Behind::Trader || dy < 0.0 && dx.abs() < 20.0 { Dir::Up } else { facing(dx, dy) };
        a.player.motion.pose = Pose::Stand;
        let here = (a.x, a.y);
        self.send_motion();
        let Some(inside) = &mut self.inside else { return };
        match way {
            Behind::Ware(n) => {
                let part = room.wares.get(n as usize).map_or(0, |w| w.part);
                self.event("ware", &format!("\"n\":{},\"part\":{part}", self.inside.as_ref().map_or(0, |i| i.shop)));
            }
            _ => {
                inside.talk = Some(here);
                inside.looks = now + LOOKS_MS;
                self.trader_event("ask", 0);
            }
        }
    }

    /// The usual key: out if the pup on the mat looks there, and else to the
    /// trader.
    pub(super) fn key_in_room(&mut self) {
        let Some((me, inside)) = self.mine().zip(self.inside.as_ref()) else { return };
        let door = room::px(inside.room().door);
        let from = (me.x as i32, me.y as i32);
        let on_mat = (from.0 - door.0).abs() < 16 && from.1 > door.1 - 8;
        if on_mat && me.player.motion.dir == Dir::Down {
            return self.leave_room();
        }
        self.stop_plans();
        if let Some(to) = self.talk_place() {
            self.go_in_room(from, Behind::Trader, to);
        }
    }

    // --- the trader --------------------------------------------------------------------

    fn trader_event(&mut self, what: &str, id: u32) {
        self.event("trader", &format!("\"what\":\"{what}\",\"id\":{id}"));
    }

    /// The trader moves its mouth for so long.
    pub(super) fn trader_talks(&mut self, ms: f64) {
        let now = self.now;
        if let Some(inside) = &mut self.inside {
            inside.talks = now + ms;
            inside.looks = inside.looks.max(now + ms + 900.0);
        }
    }

    pub fn please_trader(&mut self) {
        let now = self.now;
        if let Some(inside) = &mut self.inside {
            inside.happy = now + HAPPY_MS;
        }
    }

    /// Goes to a free cushion, where there will be tea. False if all are taken.
    pub fn have_tea(&mut self) -> bool {
        let Some(me) = self.mine().filter(|_| self.inside.as_ref().is_some_and(|i| i.shop == TEA)) else { return false };
        let (from, sits) = ((me.x as i32, me.y as i32), me.player.motion.pose == Pose::Sit);
        if sits {
            return true;
        }
        let seats = self.scene.place.map.objects.iter().filter(|o| o.kind == Prop::Cushion).map(|o| (o.x, o.y));
        let free = seats.filter(|at| !self.is_taken(*at));
        let Some(at) = free.min_by_key(|at| (at.0 - from.0).pow(2) + (at.1 - from.1).pow(2)) else { return false };
        self.stop_plans();
        let Some(seat) = self.free_seat(at) else { return false };
        let Some(to) = self.standing_near(seat.0).filter(|to| self.walk_right_to(from, *to)) else { return false };
        self.mark = Some((to, self.now));
        self.sit_after = Some(seat);
        self.straighten(from);
        true
    }

    /// Whether the cup that was poured for a pup is there by now.
    pub(super) fn has_tea(&self, id: u32) -> bool {
        self.inside.as_ref().is_some_and(|i| i.shop == TEA && i.seated.get(&id).is_some_and(|since| self.now > since + CUP_MS))
    }

    /// Looks after everything that goes on in a room.
    pub(super) fn keep_room(&mut self) {
        if self.inside.is_none() || self.passage.is_some() {
            return;
        }
        if self.trader_size == (0, 0) {
            self.trader_size = self.scene.trader_size();
        }
        let now = self.now;
        let (Some(me), Some(id)) = (self.mine().map(|a| (a.x, a.y, a.player.motion)), self.me) else { return };
        let Some(inside) = &mut self.inside else { return };
        if inside.talks == f64::MIN && self.clouds <= 0.4 {
            // The first hello is for the player.
            inside.talks = now;
            inside.looks = now + LOOKS_MS;
            inside.hello.push((id, now + HELLO_MS * 0.6));
        }
        let mut said = Vec::new();
        inside.hello.retain(|(id, when)| {
            if now >= *when {
                said.push(("hello", *id));
            }
            now < *when
        });
        if inside.talk.is_some_and(|at| (at.0 - me.0).hypot(at.1 - me.1) > EARSHOT) {
            inside.talk = None;
            said.push(("away", id));
        }
        let fresh = now < inside.since + 600.0;
        let before = std::mem::take(&mut inside.seated);
        for (who, a) in &self.actors {
            let m = a.player.motion;
            if m.pose != Pose::Sit || !Self::is_there(a) || self.scene.place.map.objects.iter().all(|o| (o.x - m.x as i32).abs() > 6 || (o.y - m.y as i32).abs() > 6) {
                continue;
            }
            let since = before.get(who).copied().unwrap_or(if fresh { now - 60_000.0 } else { now });
            inside.seated.insert(*who, since);
            if since == now && inside.shop == TEA {
                inside.pours = now + POURS_MS;
                said.push(("tea", *who));
            }
        }
        // Whoever walks on over the mat is out.
        let door = room::px(inside.room().door);
        let (x, y) = (me.0, me.1);
        let walks = me.2.pose == Pose::Walk && me.2.dir == Dir::Down && self.path.is_empty();
        let at_end = y >= door.1 as f32 + 3.0 || y > door.1 as f32 - 4.0 && !self.scene.place.map.walkable(x as i32, y as i32 + 2);
        let out = walks && (x - door.0 as f32).abs() < 17.0 && at_end;
        for (what, id) in said {
            if what != "hello" || self.actors.contains_key(&id) {
                self.trader_event(what, id);
            }
        }
        if out {
            self.leave_room();
        }
    }

    /// Whether a pup is drawn where it is, and not still on the way.
    fn is_there(a: &Actor) -> bool {
        let m = a.player.motion;
        (a.x - m.x as f32).abs() + (a.y - m.y as f32).abs() < 1.5
    }

    pub(super) fn trader_view(&self) -> Option<TraderView> {
        let inside = self.inside.as_ref()?;
        let room = inside.room();
        let (now, clock) = (self.now, self.now as u64);
        let talk = room::px(room.talk);
        let near = |a: &Actor| (a.x as i32 - talk.0).abs() < 54 && (a.y as i32 - talk.1).abs() < 22;
        let works = (self.server_ms() / 1_000 + inside.shop as u64 * 5) % WORKS.1 < WORKS.0;
        let stroke = if self.server_ms() / STROKE_MS % 2 == 0 { Mien::Busy0 } else { Mien::Busy1 };
        let calm = now > inside.looks && !self.actors.values().any(near);
        let pose = if now < inside.talks {
            [Mien::TalkA, Mien::TalkB][(clock / SYLLABLE_MS % 2) as usize]
        } else if now < inside.happy {
            Mien::Happy
        } else if now < inside.pours || works && calm {
            stroke
        } else if clock % 3_700 < 130 {
            Mien::Blink
        } else {
            Mien::Idle
        };
        let exhaling = matches!(pose, Mien::Idle | Mien::Blink) && clock % 3_000 < 1_300;
        Some(TraderView { at: room::px(room.trader), pose, exhaling })
    }

    /// Where the trader stands on the screen, as one of `labels`. Its bubble is
    /// over its head, however tall it is.
    pub(super) fn trader_label(&self) -> Option<(u32, f32, f32, bool)> {
        let room = self.inside.as_ref()?.room();
        let (corner, (x, y)) = (self.corner(), room::px(room.trader));
        let over = (self.trader_size.1 as f32 - EYES * 3.0).max(0.0);
        Some((TRADER, x as f32 - corner.0, y as f32 - over - corner.1, false))
    }
}

#[cfg(test)]
mod tests;
