//! The building mode. Whatever the player does is seen at once: strokes are
//! tried on a copy of the isle, and the server hears about them when the
//! finger is lifted.

mod history;
mod strokes;
#[cfg(test)]
mod tests;

use super::{App, key};
use crate::art_props;
use crate::scene::place::{Picture, Standing};
use crate::scene::plan::Plan;
use history::History;
use pup_shared::isle::{Edit, ISLE_SLOT, ITEMS, Isle, Make, NO_FISH, NO_WALL, No, Rules, Thing, shows_fish};
use pup_shared::map::{Map, Object, Prop, TILE, hash};
use pup_shared::proto::ClientMsg;
use strokes::{Line, Paint, between, in_parts, take_all, tile_of};

/// A press that moves less than this, in pixels of the art, moves nothing.
const TREMBLE: f32 = 3.0;
/// How fast keys move the view, and how fast it goes on while something is
/// carried to the edge of the screen.
const VIEW_PER_SEC: f32 = 260.0;
const CARRIED_PER_SEC: f32 = 120.0;
const EDGE: f32 = 12.0;
/// The middle of the screen may leave the land by so many pixels.
const MARGIN: f32 = 48.0;
/// Sounds of a stroke are not closer together than this.
const SOUND_EVERY_MS: f64 = 90.0;
/// The same refusal is told once in this time.
const AGAIN_MS: f64 = 1200.0;
/// The server takes so many edits more than are sent to it at once.
const SPARE_EDITS: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tool {
    #[default]
    Hand,
    Put,
    Take,
    Door,
}

/// What the second tool puts down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Held {
    item: u8,
    look: u8,
    flip: bool,
    fish: u16,
}

/// What the finger or button does that is held down.
enum Press {
    /// Nothing, until the next one.
    Idle,
    Paint(Paint),
    Wall(Line, u8),
    /// Something new. It can still be moved until it is let go.
    Put(Thing),
    /// A thing that is carried, where it was taken hold of, and where the
    /// press began on the screen.
    Carry { thing: Thing, grip: (i32, i32), from: (f32, f32), moved: bool },
    Take(Sweep),
    Door((i32, i32)),
}

/// A stroke that takes away whatever it touches.
struct Sweep {
    /// Everything as it was, from front to back: what comes to light under
    /// something else stays.
    before: Vec<Standing>,
    things: Vec<u16>,
    walls: Vec<(u8, u8, u8)>,
    last: (i32, i32),
}

#[derive(Default)]
pub(super) struct Building {
    on: bool,
    tool: Tool,
    held: Option<Held>,
    /// How many tiles wide the ground is painted, less one.
    wider: i32,
    /// Where the pointer is on the screen.
    point: Option<(f32, f32)>,
    press: Option<Press>,
    picked: Option<u16>,
    history: History,
    /// How fast the view moves, and when it was last moved by hand.
    speed: (f32, f32),
    moved_at: f64,
    /// What the page knows.
    told_built: Option<[usize; 5]>,
    told_picked: Option<Thing>,
    sound_at: f64,
    refused: Option<(String, f64)>,
}

impl Building {
    pub fn is_on(&self) -> bool {
        self.on
    }
}

fn new_thing(held: Held, id: u16, (x, y): (i32, i32)) -> Thing {
    let at = |v: i32| v.clamp(0, u16::MAX as i32) as u16;
    Thing { id, item: held.item, look: held.look, flip: held.flip, x: at(x), y: at(y), fish: held.fish }
}

fn standing(thing: &Thing) -> Option<Standing> {
    let (x, y) = (thing.x as i32, thing.y as i32);
    let kind = thing.kind()?;
    Some(Standing::of(&Object { kind, look: thing.look, flip: thing.flip, x, y, id: thing.id, fish: thing.fish }))
}

fn door(x: i32, y: i32) -> Standing {
    Standing::of(&Object { kind: Prop::Door, look: 0, flip: false, x, y, id: 0, fish: NO_FISH })
}

impl App {
    /// Begins or ends building.
    pub fn build(&mut self, on: bool) {
        if on == self.building.on || (on && self.passage.is_some()) {
            return;
        }
        if on {
            match &self.visit {
                None => return self.notice("The lake belongs to everybody. Build on your own isle."),
                Some(v) if !v.may_build => return self.notice("Only pups with a building key can change this isle."),
                _ => {}
            }
            self.stop_plans();
            self.heading = None;
            // The view stays where it is.
            self.camera = (self.camera.0 + self.ahead.0, self.camera.1 + self.ahead.1);
            self.ahead = (0.0, 0.0);
        }
        let b = &mut self.building;
        b.on = on;
        (b.press, b.point, b.speed) = (None, None, (0.0, 0.0));
        self.pick(None);
        self.event("building", &format!("\"on\":{on}"));
        if on {
            self.building.told_built = None;
            self.tell_built();
        }
    }

    pub fn build_tool(&mut self, n: u32) {
        let tool = [Tool::Hand, Tool::Put, Tool::Take, Tool::Door][n as usize % 4];
        if tool != self.building.tool {
            self.building.press = None;
            self.building.tool = tool;
            self.pick(None);
        }
    }

    pub fn build_item(&mut self, row: u32, look: u32, flip: bool, fish: u32) {
        let known = ITEMS.get(row as usize).filter(|i| look < i.looks as u32);
        self.building.press = None;
        self.building.held = known.map(|_| Held { item: row as u8, look: look as u8, flip, fish: fish as u16 });
    }

    pub fn build_brush(&mut self, wide: u32) {
        self.building.wider = wide.clamp(1, 3) as i32 - 1;
    }

    pub fn build_point(&mut self, to: Option<(f32, f32)>) {
        self.building.point = to;
    }

    pub fn build_cancel(&mut self) {
        self.building.press = None;
    }

    // --- what is allowed -------------------------------------------------------------

    /// Asks something about the isle with everything that is on its way.
    fn judge<T>(&self, ask: impl FnOnce(&Isle, &Rules) -> T) -> Option<T> {
        let visit = self.visit.as_ref()?;
        let owns = |row| self.can_use(row);
        let caught = |fish| self.log.contains_key(&fish) || visit.planned.things.iter().any(|t| t.fish == fish);
        Some(ask(&visit.planned, &Rules { owns: &owns, caught: &caught }))
    }

    /// Whatever the owner of the isle has bought is for everybody who builds here.
    fn can_use(&self, row: u8) -> bool {
        let Some(visit) = &self.visit else { return false };
        let mine = self.who == Some(visit.owner);
        if mine { self.owned.contains(&(ISLE_SLOT, row)) } else { visit.stock.contains(&row) }
    }

    fn trial(&self, edit: &Edit) -> Result<Edit, No> {
        self.judge(|isle, rules| isle.clone().apply(edit, rules)).unwrap_or(Err(""))
    }

    /// Whether an edit can be made, or has been made already.
    fn allows(&self, edit: &Edit) -> bool {
        self.trial(edit).map_or_else(|why| why.is_empty(), |_| true)
    }

    /// Carries edits out as one step, or says why not.
    fn commit(&mut self, edits: Vec<Edit>) -> bool {
        let mut history = std::mem::take(&mut self.building.history);
        let made = self.judge(|isle, rules| {
            let mut isle = isle.clone();
            history.make(&mut isle, edits, rules).map(|()| isle)
        });
        self.building.history = history;
        self.go_on_with(made)
    }

    /// Goes on with the isle that came out, or says why there is none.
    fn go_on_with(&mut self, made: Option<Result<Isle, No>>) -> bool {
        match made {
            Some(Ok(isle)) => {
                if let Some(visit) = &mut self.visit {
                    visit.planned = isle;
                }
                self.send_edits();
                self.tell_changes();
                true
            }
            Some(Err(why)) if !why.is_empty() => {
                self.notice(why);
                false
            }
            _ => false,
        }
    }

    fn send_edits(&mut self) {
        if self.mine().is_none() || self.passage.is_some() {
            return;
        }
        while let Some(edit) = self.building.history.next_to_send(self.now) {
            self.tell_server(ClientMsg::Build(edit));
        }
        if let Some(goal) = self.leaving.take() {
            self.travel(goal);
        }
    }

    /// Before the pup goes away. False if there are still more edits than the
    /// server takes at once.
    pub(super) fn send_all_edits(&mut self) -> bool {
        if self.mine().is_some() && self.building.history.unsent() > SPARE_EDITS {
            return false;
        }
        for edit in self.building.history.rest() {
            self.tell_server(ClientMsg::Build(edit));
        }
        true
    }

    // --- strokes -----------------------------------------------------------------------

    pub fn build_press(&mut self, x: f32, y: f32) {
        if !self.building.on {
            return;
        }
        self.refresh();
        self.building.point = Some((x, y));
        let at = self.world_at((x, y));
        let press = match self.building.tool {
            Tool::Hand => {
                let thing = self.thing_at(at);
                self.pick(thing.map(|t| t.id));
                thing.map(|thing| {
                    let grip = (thing.x as i32 - at.0, thing.y as i32 - at.1);
                    Press::Carry { thing, grip, from: (x, y), moved: false }
                })
            }
            Tool::Put => self.press_with_item(at),
            Tool::Take => {
                let place = &self.scene.place;
                let before = place.from_the_front().copied().collect();
                let mut sweep = Sweep { before, things: Vec::new(), walls: Vec::new(), last: at };
                if self.sweep(&mut sweep, at) {
                    self.stroke_sound("take");
                }
                Some(Press::Take(sweep))
            }
            Tool::Door => Some(Press::Door(at)),
        };
        self.building.press = Some(press.unwrap_or(Press::Idle));
    }

    fn press_with_item(&mut self, at: (i32, i32)) -> Option<Press> {
        let held = self.building.held?;
        let item = &ITEMS[held.item as usize];
        if item.price > 0 && !self.can_use(held.item) {
            self.notice("That has to be bought first.");
            return None;
        }
        match item.make {
            Make::Ground(first) => {
                let paint = Paint::new(first.code() + held.look, self.building.wider + 1, at);
                self.stroke_sound("paint");
                Some(Press::Paint(paint))
            }
            Make::Wall(first) => {
                self.stroke_sound("put");
                Some(Press::Wall(Line::new(at), first + held.look))
            }
            Make::Thing(_) => {
                let thing = self.held_thing(held, at);
                // The second click of a double click would hide one thing
                // behind the other.
                let same = |t: &Thing| Thing { id: thing.id, ..*t } == thing;
                if self.visit.as_ref().is_some_and(|v| v.planned.things.iter().any(same)) {
                    return None;
                }
                if self.allows(&Edit::Put(thing)) {
                    self.sound("put");
                }
                Some(Press::Put(thing))
            }
        }
    }

    /// The thing in the hand as it would stand at the pointer. What lies flat
    /// has its middle there.
    fn held_thing(&self, held: Held, (x, y): (i32, i32)) -> Thing {
        let kind = match ITEMS[held.item as usize].make {
            Make::Thing(kind) => Some(kind),
            _ => None,
        };
        let down = kind.filter(|k| k.is_flat()).map_or(0, |k| art_props::draw(k, held.look as usize).art.h / 2);
        let fish = if kind.is_some_and(shows_fish) { held.fish } else { NO_FISH };
        new_thing(Held { fish, ..held }, self.unused_id(), (x, y + down))
    }

    /// A number for something new. Others may put something down at the same
    /// moment, so it must not be the next one in the row.
    fn unused_id(&self) -> u16 {
        let me = self.me.unwrap_or(0) as i32;
        let taken = |id: u16| self.visit.as_ref().is_some_and(|v| v.planned.thing(id).is_some());
        let count = self.building.history.count() as i32;
        (0..).map(|n| (hash(me, count, 73 + n) % 60_000) as u16 + 1).find(|id| !taken(*id)).unwrap_or(1)
    }

    pub fn build_drag(&mut self, x: f32, y: f32) {
        self.building.point = Some((x, y));
        let to = self.world_at((x, y));
        let Some(mut press) = self.building.press.take() else { return };
        match &mut press {
            Press::Idle => {}
            Press::Paint(paint) => {
                let before = paint.tiles.len();
                paint.draw_to(to);
                if paint.tiles.len() > before {
                    self.stroke_sound("paint");
                }
            }
            Press::Wall(line, _) => {
                let before = line.tiles().len();
                line.draw_to(to);
                if line.tiles().len() > before {
                    self.stroke_sound("put");
                }
            }
            Press::Put(thing) => {
                if let Some(held) = self.building.held {
                    *thing = Thing { id: thing.id, ..self.held_thing(held, to) };
                }
            }
            Press::Carry { thing, grip, from, moved } => {
                *moved |= (x - from.0).hypot(y - from.1) > TREMBLE;
                if *moved {
                    let at = |v: i32| v.clamp(0, u16::MAX as i32) as u16;
                    (thing.x, thing.y) = (at(to.0 + grip.0), at(to.1 + grip.1));
                }
            }
            Press::Take(sweep) => {
                let mut some = false;
                for at in between(sweep.last, to, 2) {
                    some |= self.sweep(sweep, at);
                }
                sweep.last = to;
                if some {
                    self.stroke_sound("take");
                }
            }
            Press::Door(at) => *at = to,
        }
        self.building.press = Some(press);
    }

    pub fn build_release(&mut self) {
        let Some(press) = self.building.press.take() else { return };
        let edits = Self::edits_of(&press);
        match press {
            Press::Carry { thing, moved, .. } => {
                if moved && self.commit(vec![Edit::Change(thing)]) {
                    self.sound("put");
                }
            }
            Press::Door(_) => {
                if self.commit(edits) {
                    self.sound("put");
                }
            }
            _ if edits.is_empty() => {}
            _ => {
                self.commit(edits);
            }
        }
    }

    /// Notes what a stroke that takes away finds at a point. Returns whether
    /// that is something new.
    fn sweep(&self, sweep: &mut Sweep, at: (i32, i32)) -> bool {
        match self.scene.sprites.first_at(&sweep.before, at) {
            Some(it) if it.id != 0 => {
                let new = !sweep.things.contains(&it.id);
                if new {
                    sweep.things.push(it.id);
                }
                new
            }
            it => {
                let tile = it.map_or(tile_of(at), |it| it.tile());
                let wall = (tile.0 as u8, tile.1 as u8, NO_WALL);
                let is_there = |it: &Standing| matches!(it.picture, Picture::Wall(..)) && it.tile() == tile;
                let new = !sweep.walls.contains(&wall) && sweep.before.iter().any(is_there);
                if new {
                    sweep.walls.push(wall);
                }
                new
            }
        }
    }

    /// What a press does when it ends now.
    fn edits_of(press: &Press) -> Vec<Edit> {
        match press {
            Press::Idle | Press::Carry { .. } => Vec::new(),
            Press::Paint(paint) => in_parts(&paint.tiles, Edit::Ground).collect(),
            Press::Wall(line, wall) => {
                let tiles: Vec<_> = line.tiles().iter().map(|t| (t.0 as u8, t.1 as u8, *wall)).collect();
                in_parts(&tiles, Edit::Walls).collect()
            }
            Press::Put(thing) => vec![Edit::Put(*thing)],
            Press::Take(sweep) => {
                take_all(&sweep.things).chain(in_parts(&sweep.walls, Edit::Walls)).collect()
            }
            Press::Door((x, y)) => vec![Edit::Door((*x).max(0) as u16, (*y).max(0) as u16)],
        }
    }

    /// Sounds of a long stroke keep some distance.
    fn stroke_sound(&mut self, name: &str) {
        if self.now - self.building.sound_at >= SOUND_EVERY_MS {
            self.building.sound_at = self.now;
            self.sound(name);
        }
    }

    // --- the picked thing ---------------------------------------------------------------

    /// The thing whose picture is at a point, the one in front first. Small
    /// ones can also be picked from a little beside them.
    fn thing_at(&self, (x, y): (i32, i32)) -> Option<Thing> {
        let isle = &self.visit.as_ref()?.planned;
        let around = [(0, 0), (0, 2), (2, 0), (-2, 0), (0, -2), (3, 3), (-3, 3), (3, -3), (-3, -3), (0, 5)];
        around.iter().find_map(|(dx, dy)| {
            let found = self.scene.place.at(&self.scene.sprites, (x + dx, y + dy));
            found.filter(|it| it.id != 0).find_map(|it| isle.thing(it.id).copied())
        })
    }

    /// Whether the hand or the broom would find something at a point.
    pub(super) fn can_pick(&self, at: (i32, i32)) -> bool {
        match self.building.tool {
            Tool::Hand => self.thing_at(at).is_some(),
            Tool::Take => self.doomed_at(at).is_some(),
            _ => false,
        }
    }

    /// What would be taken away at a point.
    fn doomed_at(&self, at: (i32, i32)) -> Option<Standing> {
        let place = &self.scene.place;
        let is_wall = |it: &Standing| matches!(it.picture, Picture::Wall(..));
        let seen = place.at(&self.scene.sprites, at).find(|it| it.id != 0 || is_wall(it)).copied();
        seen.or_else(|| place.from_the_front().find(|it| is_wall(it) && it.tile() == tile_of(at)).copied())
    }

    fn pick(&mut self, id: Option<u16>) {
        self.building.picked = id;
        self.tell_picked();
    }

    fn picked(&self) -> Option<Thing> {
        self.visit.as_ref()?.planned.thing(self.building.picked?).copied()
    }

    fn change_picked(&mut self, change: impl FnOnce(&mut Thing), sound: &str) {
        let Some(mut thing) = self.picked() else { return };
        change(&mut thing);
        if self.commit(vec![Edit::Change(thing)]) {
            self.sound(sound);
        }
    }

    pub fn build_turn(&mut self) {
        match &mut self.building.press {
            Some(Press::Carry { thing, moved, .. }) => {
                (thing.flip, *moved) = (!thing.flip, true);
                return;
            }
            Some(Press::Put(thing)) => thing.flip = !thing.flip,
            _ => {}
        }
        if self.picked().is_some() {
            return self.change_picked(|t| t.flip = !t.flip, "put");
        }
        if let Some(held) = &mut self.building.held {
            held.flip = !held.flip;
            self.tell_held();
        }
    }

    pub fn build_look(&mut self, look: u32) {
        if self.picked().is_some_and(|t| t.look as u32 != look) {
            self.change_picked(|t| t.look = look as u8, "paint");
        }
    }

    pub fn build_fish(&mut self, fish: u32) {
        if self.picked().is_some_and(|t| t.fish as u32 != fish) {
            self.change_picked(|t| t.fish = fish as u16, "put");
        }
    }

    pub fn build_take(&mut self) {
        let Some(thing) = self.picked() else { return };
        self.building.press = None;
        if self.commit(vec![Edit::Take(thing.id)]) {
            self.sound("take");
        }
    }

    pub fn build_copy(&mut self) {
        let Some(t) = self.picked() else { return };
        self.building.press = None;
        self.building.held = Some(Held { item: t.item, look: t.look, flip: t.flip, fish: t.fish });
        self.building.tool = Tool::Put;
        self.pick(None);
        self.tell_held();
        self.event("tool", "\"n\":1");
    }

    pub fn build_climate(&mut self, n: u32) {
        if self.building.on && self.visit.as_ref().is_some_and(|v| v.planned.climate as u32 != n) {
            self.commit(vec![Edit::Climate(n.min(255) as u8)]);
        }
    }

    // --- there and back ------------------------------------------------------------------

    pub fn build_undo(&mut self) {
        self.turn_back(false);
    }

    pub fn build_redo(&mut self) {
        self.turn_back(true);
    }

    fn turn_back(&mut self, again: bool) {
        if !self.building.on {
            return;
        }
        // What has only begun is forgotten first.
        if self.building.press.take().is_some_and(|p| !Self::edits_of(&p).is_empty()) {
            return;
        }
        let mut history = std::mem::take(&mut self.building.history);
        let turned = self.judge(|isle, rules| {
            let mut isle = isle.clone();
            history.turn(&mut isle, again, rules).map(|done| done.map(|first| (isle, first)))
        });
        self.building.history = history;
        match turned.flatten() {
            None => {}
            Some(Ok((isle, first))) => {
                let kind = if let Edit::Many(edits) = &first { edits.first() } else { None };
                self.sound(match kind.unwrap_or(&first) {
                    Edit::Ground(_) | Edit::Climate(_) => "paint",
                    Edit::Take(_) => "take",
                    _ => "put",
                });
                self.go_on_with(Some(Ok(isle)));
            }
            Some(Err(_)) => {
                self.notice(if again { "That cannot be done again any more." } else { "That cannot be undone any more." });
                self.tell_built();
            }
        }
    }

    // --- news ------------------------------------------------------------------------------

    pub(super) fn on_built(&mut self, by: u32, edit: Edit) {
        self.answered(Some(by) == self.me, Some(&edit));
    }

    pub(super) fn on_not_built(&mut self, why: &str) {
        self.answered(true, None);
        if why.is_empty() {
            return;
        }
        // A whole stroke may be refused for the same reason.
        let now = self.now;
        let known = self.building.refused.as_ref().is_some_and(|(old, at)| old == why && now - at < AGAIN_MS);
        if !known {
            self.building.refused = Some((why.into(), now));
            self.notice(why);
        }
    }

    /// The isle has changed, or an edit of the player was refused.
    fn answered(&mut self, mine: bool, done: Option<&Edit>) {
        let Some(visit) = &mut self.visit else { return };
        let b = &mut self.building;
        let renamed = if mine { b.history.answered(&visit.real, done) } else { Vec::new() };
        if let Some(edit) = done {
            visit.real.follow(edit);
        }
        visit.planned = b.history.plan(&visit.real);
        for (old, new) in renamed {
            b.picked = b.picked.map(|id| if id == old { new } else { id });
            if let Some(Press::Carry { thing, .. }) = &mut b.press
                && thing.id == old
            {
                thing.id = new;
            }
        }
        self.tell_changes();
    }

    pub(super) fn on_stock(&mut self, rows: Vec<u8>) {
        self.event("stock", &format!("\"rows\":{rows:?}"));
        if let Some(visit) = &mut self.visit {
            visit.stock = rows;
        }
    }

    pub(super) fn on_may_build(&mut self, may: bool) {
        if let Some(visit) = &mut self.visit {
            visit.may_build = may;
        }
        self.event("maybuild", &format!("\"build\":{may}"));
        if !may {
            self.build(false);
        }
    }

    /// The pup is somewhere else, or the connection was lost.
    pub(super) fn forget_edits(&mut self, all: bool) {
        self.building.press = None;
        self.leaving = None;
        if all {
            self.build(false);
            self.building.history = History::default();
            self.building.told_built = None;
        } else {
            self.building.history.lose_waiting();
        }
    }

    fn tell_changes(&mut self) {
        self.tell_picked();
        self.tell_built();
    }

    /// Tells the page what there is on the isle, if that is news.
    pub(super) fn tell_built(&mut self) {
        let Some(visit) = &self.visit else { return };
        let (isle, history) = (&visit.planned, &self.building.history);
        let (undo, redo) = (history.can_undo(), history.can_redo());
        let now = [isle.things.len(), undo as usize, redo as usize, isle.level as usize, isle.climate as usize];
        if self.building.told_built.replace(now) != Some(now) {
            let [things, .., level, climate] = now;
            let steps = format!("\"undo\":{undo},\"redo\":{redo}");
            let fields = format!("\"things\":{things},{steps},\"level\":{level},\"climate\":{climate}");
            self.event("built", &fields);
        }
    }

    /// Tells the page about the picked thing, if that is news.
    fn tell_picked(&mut self) {
        // Where it stands is no news.
        let now = self.picked().map(|t| Thing { x: 0, y: 0, ..t });
        if now.is_none() {
            self.building.picked = None;
        }
        if self.building.told_picked != now {
            self.building.told_picked = now;
            let fields = now.map_or("\"id\":0,\"item\":-1,\"look\":0,\"flip\":false,\"fish\":65535".into(), |t| {
                format!("\"id\":{},\"item\":{},\"look\":{},\"flip\":{},\"fish\":{}", t.id, t.item, t.look, t.flip, t.fish)
            });
            self.event("picked", &fields);
        }
    }

    fn tell_held(&mut self) {
        let fields = self.building.held.map_or("\"item\":-1,\"look\":0,\"flip\":false,\"fish\":65535".into(), |h| {
            format!("\"item\":{},\"look\":{},\"flip\":{},\"fish\":{}", h.item, h.look, h.flip, h.fish)
        });
        self.event("held", &fields);
    }

    // --- every frame -------------------------------------------------------------------------

    /// The isle with the stroke that is being made.
    fn wanted(&self) -> Option<Isle> {
        let edits = self.building.press.as_ref().map_or(Vec::new(), Self::edits_of);
        self.judge(|isle, rules| {
            let mut isle = isle.clone();
            for edit in &edits {
                let _ = isle.apply(edit, rules);
            }
            isle
        })
    }

    /// Shows what has changed on the isle, and sends what waits.
    pub(super) fn refresh(&mut self) {
        self.send_edits();
        let (Some(wanted), Some(visit)) = (self.wanted(), &mut self.visit) else { return };
        if wanted == visit.shown {
            return;
        }
        let shown = std::mem::replace(&mut visit.shown, wanted);
        let map = Map::of_isle(&visit.shown, visit.owner);
        if shown.climate != visit.shown.climate {
            return self.scene.repaint(map);
        }
        let (ground, ways) = differences(&shown, &visit.shown);
        self.scene.change(map, &ground, &ways);
    }

    pub fn build_pan(&mut self, dx: f32, dy: f32) {
        if self.building.on {
            self.building.moved_at = self.now;
            self.shift_view(dx, dy);
        }
    }

    /// Moves the view, but not far from the land.
    fn shift_view(&mut self, dx: f32, dy: f32) {
        let Some(visit) = &self.visit else { return };
        let (x, y, w, h) = visit.shown.area();
        let fit = |v: f32, from: i32, size: i32| {
            v.clamp((from * TILE) as f32 - MARGIN, ((from + size) * TILE) as f32 + MARGIN)
        };
        let wanted = (fit(self.camera.0 + dx, x, w), fit(self.camera.1 + dy, y, h));
        // At the edge of the world the middle of the screen stays behind.
        let corner = self.scene.corner(wanted);
        let half = |size: i32| (size / 2) as f32;
        self.camera = (corner.0 + half(self.scene.frame.w), corner.1 + half(self.scene.frame.h));
    }

    /// The view while building: keys move it, and whatever is carried to the
    /// edge of the screen takes it along.
    pub(super) fn move_view(&mut self, dt: f32) {
        let held = |k: u8| (self.keys & k != 0) as i32 as f32;
        let go = (held(key::RIGHT) - held(key::LEFT), held(key::DOWN) - held(key::UP));
        let far = go.0.hypot(go.1).max(1.0);
        let mut wanted = (go.0 / far * VIEW_PER_SEC, go.1 / far * VIEW_PER_SEC);
        let carries = matches!(self.building.press, Some(Press::Carry { moved: true, .. } | Press::Door(_)));
        if let Some(p) = self.building.point.filter(|_| carries) {
            let push = |v: f32, size: i32| {
                let way = (v > size as f32 - EDGE) as i32 - (v < EDGE) as i32;
                way as f32 * CARRIED_PER_SEC
            };
            wanted = (wanted.0 + push(p.0, self.scene.frame.w), wanted.1 + push(p.1, self.scene.frame.h));
        }
        let ease = 1.0 - (-dt * 14.0).exp();
        let b = &mut self.building;
        b.speed = (b.speed.0 + (wanted.0 - b.speed.0) * ease, b.speed.1 + (wanted.1 - b.speed.1) * ease);
        let speed = b.speed;
        let still = wanted == (0.0, 0.0) && speed.0.hypot(speed.1) < 6.0;
        if !still {
            self.shift_view(speed.0 * dt, speed.1 * dt);
        } else if self.now - b.moved_at > 160.0 {
            // Comes to rest on a whole pixel.
            b.speed = (0.0, 0.0);
            let rest = |v: f32| (v.round() - v).clamp(-dt * 6.0, dt * 6.0);
            self.camera = (self.camera.0 + rest(self.camera.0), self.camera.1 + rest(self.camera.1));
        }
        self.followed = self.mine().map_or(self.camera, |a| (a.x, a.y - super::EYES));
        // What is held stays under the pointer.
        if !still && let (Some(p), true) = (self.building.point, self.building.press.is_some()) {
            self.build_drag(p.0, p.1);
        }
    }

    /// What this frame shows of the player's plans.
    pub(super) fn plan(&self) -> Option<Plan> {
        let b = &self.building;
        let visit = self.visit.as_ref().filter(|_| b.on)?;
        let (x, y, w, h) = visit.shown.area();
        let mut plan = Plan { land: [x, y, x + w, y + h].map(|n| n * TILE), ..Plan::default() };
        plan.picked = self.picked().as_ref().and_then(standing);
        let at = b.point.map(|p| self.world_at(p));
        match &b.press {
            Some(Press::Carry { thing, moved: true, .. }) => {
                let allowed = self.trial(&Edit::Change(*thing)).is_ok();
                plan.lifted = Some(thing.id);
                plan.picked = standing(thing).filter(|_| allowed);
                plan.ghosts.extend(standing(thing).map(|it| (it, allowed)));
            }
            // As long as they can stand there they are really shown there.
            Some(Press::Put(thing)) if !self.allows(&Edit::Put(*thing)) => {
                plan.ghosts.extend(standing(thing).map(|it| (it, false)));
            }
            Some(press @ Press::Door((x, y))) if !Self::edits_of(press).iter().all(|e| self.allows(e)) => {
                plan.ghosts.push((door(*x, *y), false));
            }
            Some(Press::Paint(_)) => plan.brush = at.and_then(|at| self.brush_at(at)),
            Some(_) => {}
            None => {
                if let Some(at) = at {
                    self.plan_at(&mut plan, at);
                }
            }
        }
        Some(plan)
    }

    /// What a press at a point would do.
    fn plan_at(&self, plan: &mut Plan, at: (i32, i32)) {
        match (self.building.tool, self.building.held) {
            (Tool::Hand, _) => {}
            (Tool::Take, _) => plan.doomed.extend(self.doomed_at(at)),
            (Tool::Door, _) => {
                let edit = Edit::Door(at.0.max(0) as u16, at.1.max(0) as u16);
                plan.ghosts.push((door(at.0, at.1), self.allows(&edit)));
            }
            (Tool::Put, None) => {}
            (Tool::Put, Some(held)) => match ITEMS[held.item as usize].make {
                Make::Ground(_) => plan.brush = self.brush_at(at),
                Make::Wall(first) => {
                    let tile = tile_of(at);
                    let edit = Edit::Walls(vec![(tile.0 as u8, tile.1 as u8, first + held.look)]);
                    let arms = self.scene.place.map.wall_arms(tile.0, tile.1);
                    plan.ghosts.push((Standing::wall(first + held.look, arms, tile), self.allows(&edit)));
                }
                Make::Thing(_) => {
                    let thing = self.held_thing(held, at);
                    let allowed = self.allows(&Edit::Put(thing));
                    plan.ghosts.extend(standing(&thing).map(|it| (it, allowed)));
                }
            },
        }
    }

    /// The tiles under the brush, and whether they can be painted.
    fn brush_at(&self, at: (i32, i32)) -> Option<([i32; 4], bool)> {
        let held = self.building.held?;
        let Make::Ground(first) = ITEMS[held.item as usize].make else { return None };
        let wide = self.building.wider + 1;
        let (left, top) = Paint::corner(at, wide);
        let dab = Paint::new(first.code() + held.look, wide, at);
        let allowed = self.allows(&Edit::Ground(dab.tiles));
        Some(([left, top, left + wide, top + wide].map(|n| n * TILE), allowed))
    }
}

type Tiles = Vec<(i32, i32)>;

/// The tiles where the ground of two isles looks different, and those where
/// pups may walk differently.
fn differences(a: &Isle, b: &Isle) -> (Tiles, Tiles) {
    let (mut ground, mut ways) = (Vec::new(), Vec::new());
    // The larger of the two: an isle can grow.
    let (x, y, w, h) = if a.level > b.level { a.area() } else { b.area() };
    for at in (y..y + h).flat_map(|ty| (x..x + w).map(move |tx| (tx, ty))) {
        let painted = a.tile(at.0, at.1) != b.tile(at.0, at.1);
        if painted {
            ground.push(at);
        }
        if painted || a.wall(at.0, at.1) != b.wall(at.0, at.1) {
            ways.push(at);
        }
    }
    let mut stands = |kind: Prop, look: u8, x: i32, y: i32| {
        // Petals lie around trees and bushes.
        if matches!(kind, Prop::CloudTree | Prop::Bush) {
            ground.push((x.div_euclid(TILE), (y - 1).div_euclid(TILE)));
        }
        if let Some((half, high)) = kind.solid(look) {
            let (left, top) = ((x - half).div_euclid(TILE), (y - high).div_euclid(TILE));
            let (right, bottom) = ((x + half).div_euclid(TILE), y.div_euclid(TILE));
            ways.extend((top..=bottom).flat_map(|ty| (left..=right).map(move |tx| (tx, ty))));
        }
    };
    let mut gone = |a: &Isle, b: &Isle| {
        for t in a.things.iter().filter(|t| b.thing(t.id) != Some(t)) {
            if let Some(kind) = t.kind() {
                stands(kind, t.look, t.x as i32, t.y as i32);
            }
        }
        if a.door != b.door {
            stands(Prop::Door, 0, a.door.0 as i32, a.door.1 as i32);
        }
    };
    gone(a, b);
    gone(b, a);
    (ground, ways)
}
