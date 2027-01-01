//! Life at the harbour of lanterns: pups go to its shops, drink tea on the
//! cushions before the tea house and ring the bell of the tower.
//!
//! Nobody is told that a door is open: it is, for as long as somebody stands
//! before it and looks at it, and so everybody sees the same.

use super::{Actor, App};
use crate::art_decor::{self, Cup, DOORS, RINGS_MS, TEA_HOUSE, TOWER};
use crate::art_pup;
use crate::scene::DoorView;
use pup_shared::map::{Map, Prop};
use pup_shared::proto::{ClientMsg, Dir, Goal, Pose};
use pup_shared::room::place_of;

/// How long a door takes to open, and to fall shut.
const OPENS_SECS: f32 = 0.22;
const SHUTS_SECS: f32 = 0.45;
/// The door opens and its bell is heard before the pup is inside.
const STEPS_IN_MS: f64 = 420.0;
/// Around the tables of the tea house everybody has a cup, and sees the table.
pub(super) const TABLE: i32 = 72;
/// A sip of tea now and then.
const SIPS_EVERY_MS: u64 = 6_700;
const SIP_MS: u64 = 1_100;

/// What is behind a door.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Behind {
    /// The way to the isles.
    Isles,
    /// A shop: the tailor, the rod maker, the toy shop, home and garden, or the
    /// tea house.
    Shop(u8),
    Bell,
    /// In a shop: who sells things there, one of them on show, or the way out.
    Trader,
    Ware(u8),
    Out,
}

/// A door, and where its threshold is.
pub(super) type Door = (Behind, (i32, i32));

struct Leaf {
    number: usize,
    at: (i32, i32),
    open: f32,
}

pub(super) struct Harbour {
    leaves: Vec<Leaf>,
    /// The player has just come. Doors that are open already make no sound.
    fresh: bool,
    /// The shop that the pup is about to enter, and when.
    entering: Option<(u8, f64)>,
    /// The view is moved down by so much, to see the pup above the wares.
    sink: f32,
    /// When somebody rang the bell.
    rung: Option<f64>,
}

fn way(number: usize) -> Behind {
    match number {
        TOWER => Behind::Bell,
        TEA_HOUSE => Behind::Shop(4),
        n => Behind::Shop(n as u8),
    }
}

/// Whether a pup stands right before a door.
fn is_before((x, y): (i32, i32), a: &Actor) -> bool {
    (a.x - x as f32).abs() < 10.0 && (3.0..18.0).contains(&(a.y - y as f32))
}

impl Harbour {
    pub fn new(lake: &Map) -> Self {
        let doors = lake.objects.iter().filter_map(|o| Some((art_decor::door_of(o.kind, o.look as usize)?, o)));
        let leaves = doors.map(|(number, o)| Leaf { number, at: (o.x + DOORS[number], o.y), open: 0.0 });
        Harbour { leaves: leaves.collect(), fresh: true, entering: None, sink: 0.0, rung: None }
    }

    /// Something else came into the player's mind.
    pub fn stop(&mut self) {
        self.entering = None;
    }

    pub fn sink(&self) -> f32 {
        self.sink
    }
}

impl App {
    /// The shop or the tower whose picture is at a point of the world.
    pub(super) fn house_at(&self, point: (i32, i32)) -> Option<Door> {
        if !self.at_lake() {
            return None;
        }
        // Lines with lanterns are so thin that one means what is behind them.
        let mut seen = self.scene.place.at(&self.scene.sprites, point).filter(|it| it.kind() != Some(Prop::LanternLine));
        let it = seen.next()?;
        let number = art_decor::door_of(it.kind()?, it.look())?;
        Some((way(number), (it.x + DOORS[number], it.y)))
    }

    /// The door before which the pup stands.
    fn door_ahead(&self) -> Option<Door> {
        let me = self.mine().filter(|a| a.player.motion.pose != Pose::Sit)?;
        let isles = self.scene.place.map.objects.iter().filter(|o| o.kind == Prop::Door).map(|o| (Behind::Isles, (o.x, o.y)));
        let harbour = self.harbour.leaves.iter().filter(|_| self.at_lake()).map(|l| (way(l.number), l.at));
        isles.chain(harbour).find(|(_, at)| is_before(*at, me))
    }

    /// Goes in where the pup stands. Returns whether there is a door.
    pub fn go_in(&mut self) -> bool {
        if self.passage.is_some() || self.building.is_on() || self.playing() || self.bite.is_some() || self.reeling.is_some() {
            return false;
        }
        if self.inside.is_some() {
            self.key_in_room();
            return true;
        }
        let Some(door) = self.door_ahead() else { return false };
        if self.harbour.entering.is_none() {
            self.stop_plans();
            let from = self.position();
            self.go_to_door((from.0 as i32, from.1 as i32), door);
        }
        true
    }

    /// The pup has come to a door of the harbour.
    pub(super) fn arrive_at_house(&mut self, way: Behind) {
        if self.door_ahead().is_none_or(|door| door.0 != way) {
            return;
        }
        match way {
            Behind::Shop(shop) => self.harbour.entering = Some((shop, self.now + STEPS_IN_MS)),
            Behind::Bell => self.tell_server(ClientMsg::Ring),
            _ => {}
        }
    }

    /// The player has closed what the trader showed.
    pub fn leave_shop(&mut self) {
        self.harbour.sink = 0.0;
    }

    /// The lower part of the screen is full of wares: the pup shall be seen
    /// in the middle of the rest.
    pub fn look_over_wares(&mut self, sink: f32) {
        self.harbour.sink = if self.inside.is_some() { sink } else { 0.0 };
    }

    /// Opens and shuts the doors, and lets the pup in.
    pub(super) fn keep_doors(&mut self, dt: f32) {
        if !self.at_lake() || self.mine().is_none() {
            self.harbour.fresh = true;
            return;
        }
        let mut rings = Vec::new();
        for leaf in &mut self.harbour.leaves {
            let waits = self.actors.values().any(|a| {
                let m = a.player.motion;
                m.pose == Pose::Stand && m.dir == Dir::Up && is_before(leaf.at, a)
            });
            let goal = if waits { 1.0 } else { 0.0 };
            if self.harbour.fresh {
                leaf.open = goal;
                continue;
            }
            if waits && leaf.open == 0.0 && leaf.number != TOWER {
                rings.push(leaf.at);
            }
            leaf.open += (goal - leaf.open).clamp(-dt / SHUTS_SECS, dt / OPENS_SECS);
        }
        self.harbour.fresh = false;
        for at in rings {
            self.heard("shopbell", at);
        }
        let Some((shop, _)) = self.harbour.entering.take_if(|(_, when)| self.now >= *when) else { return };
        // Somebody on the other end of a leash may have gone on.
        if self.door_ahead().is_some_and(|door| door.0 == Behind::Shop(shop)) {
            self.send_motion();
            self.tell_server(ClientMsg::Travel(Goal::Isle(place_of(shop))));
        }
    }

    /// A sound from a place, for the page to play as loud as it is there.
    pub(super) fn heard(&mut self, name: &str, (x, y): (i32, i32)) {
        self.event("heard", &format!("\"name\":\"{name}\",\"x\":{x},\"y\":{y}"));
    }

    pub(super) fn on_bell(&mut self) {
        self.harbour.rung = Some(self.now);
        if let Some(at) = self.harbour.leaves.iter().find(|l| l.number == TOWER).map(|l| l.at) {
            self.heard("bell", at);
        }
    }

    pub(super) fn door_views(&self) -> Vec<DoorView> {
        let leaves = self.harbour.leaves.iter().filter(|l| self.at_lake() && l.open > 0.0);
        leaves.map(|l| DoorView { number: l.number, at: l.at, open: l.open }).collect()
    }

    pub(super) fn bell_view(&self) -> Option<i32> {
        let age = self.now - self.harbour.rung.filter(|_| self.at_lake())?;
        (age < RINGS_MS as f64).then_some(age as i32)
    }

    /// The cup of a pup, if it sits at the tea house with nothing else to do.
    pub(super) fn cup_of(&self, id: u32, a: &Actor) -> Option<Cup> {
        let m = a.player.motion;
        if m.pose != Pose::Sit || a.player.bobber.is_some() || self.visit.is_some() || self.inside.is_some() && !self.has_tea(id) {
            return None;
        }
        let (x, y) = (a.x as i32, a.y as i32);
        if (a.x - m.x as f32).abs() + (a.y - m.y as f32).abs() > 1.5 {
            return None;
        }
        let all = &self.scene.place.map.objects;
        let near = |kind: Prop, far: i32| all.iter().any(|o| o.kind == kind && (o.x - x).abs() < far && (o.y - y).abs() < far);
        if self.inside.is_none() && !near(Prop::TeaTable, TABLE) || !near(Prop::Cushion, 6) {
            return None;
        }
        let sips = (self.now as u64 + id as u64 * 1_931) % SIPS_EVERY_MS < SIP_MS;
        Some(Cup { dir: m.dir, arm: art_pup::arm(&a.player.look), sips })
    }
}

#[cfg(test)]
pub(super) mod tests;
