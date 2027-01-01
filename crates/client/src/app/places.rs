//! Going from the lake to an isle and from one isle to the next, and what
//! pups use at every place: its door and its seats.

use super::harbour::{Behind, Door, TABLE};
use super::rooms::Inside;
use super::{Actor, App, facing, json, list};
use pup_shared::isle::Isle;
use pup_shared::map::{Map, Object, Prop};
use pup_shared::proto::{ClientMsg, Dir, Friend, Goal, Host, Pose, ServerMsg, Trust};
use pup_shared::room::of_place;

/// How long clouds take to close over a place, and to open over the next one.
const CLOSING_SECS: f32 = 0.42;
const OPENING_SECS: f32 = 0.7;

/// The isle where the player is.
pub(super) struct Visit {
    /// The `who` of the pup it belongs to.
    pub owner: u32,
    pub may_build: bool,
    /// The rows of `ITEMS` that the owner has bought.
    pub stock: Vec<u8>,
    /// The isle as the server knows it.
    pub real: Isle,
    /// With everything that is on its way to the server.
    pub planned: Isle,
    /// What the scene shows: also what is just being drawn.
    pub shown: Isle,
}

/// News that wait until the player can be shown the next place.
pub(super) struct Passage {
    held: Vec<ServerMsg>,
    /// It is the same place again after a lost connection, so no clouds come.
    /// The news only wait for the player's own pup.
    quiet: bool,
}

impl App {
    /// Goes somewhere else, as soon as the server knows what was built here.
    pub fn travel(&mut self, goal: Goal) {
        // Whatever is still on its way was meant for this place.
        self.build(false);
        if self.send_all_edits() {
            self.leaving = None;
            self.tell_server(ClientMsg::Travel(goal));
        } else {
            self.leaving = Some(goal);
        }
    }

    pub fn set_isle(&mut self, title: &str, open: bool) {
        self.tell_server(ClientMsg::SetIsle { title: title.into(), open });
    }

    pub fn invite(&mut self, who: u32) {
        self.tell_server(ClientMsg::Invite { who });
    }

    pub fn set_trust(&mut self, who: u32, trust: Trust) {
        self.tell_server(ClientMsg::SetTrust { who, trust });
    }

    pub fn new_link(&mut self) {
        self.tell_server(ClientMsg::NewLink);
    }

    pub fn ask_isles(&mut self) {
        self.tell_server(ClientMsg::AskIsles);
    }

    pub(super) fn on_isles(&mut self, title: &str, open: bool, link: &str, friends: &[Friend], hosts: &[Host]) {
        let friend = |f: &Friend| {
            let place = f.at.map_or(-1, i64::from);
            format!("[{},{},{},{place}]", f.who, json(&f.name), f.trust as u8)
        };
        let host = |h: &Host| format!("[{},{},{},{},{}]", h.who, json(&h.name), json(&h.title), h.pups, h.open);
        let fields = format!(
            "\"title\":{},\"open\":{open},\"link\":{},\"friends\":{},\"hosts\":{}",
            json(title),
            json(link),
            list(friends, friend),
            list(hosts, host),
        );
        self.event("isles", &fields);
    }

    // --- the way there -------------------------------------------------------------

    /// Keeps news about another place until clouds have closed over this one.
    /// Returns what can be told right now.
    pub(super) fn hold_back(&mut self, msg: ServerMsg) -> Option<ServerMsg> {
        if let ServerMsg::Welcome { .. } = msg {
            self.passage = None;
            return Some(msg);
        }
        if let Some(passage) = &mut self.passage {
            passage.held.push(msg);
            if passage.quiet && self.is_expected() {
                self.arrive();
            }
            return None;
        }
        let ServerMsg::Place { owner, .. } = &msg else { return Some(msg) };
        let (to, from) = (*owner, self.place_id());
        let quiet = to == from;
        if quiet && to == 0 {
            return Some(msg);
        }
        self.passage = Some(Passage { held: vec![msg], quiet });
        if !quiet {
            self.build(false);
            self.stop_plans();
            self.heading = None;
            self.scene.close();
        }
        None
    }

    /// Whether the player's own pup is among the news.
    fn is_expected(&self) -> bool {
        let is_mine = |m: &ServerMsg| matches!(m, ServerMsg::Player(p) if Some(p.id) == self.me);
        self.passage.as_ref().is_some_and(|p| p.held.iter().any(is_mine))
    }

    /// Hears everything that was held back.
    fn arrive(&mut self) {
        let Some(passage) = self.passage.take() else { return };
        // The first news are about whose isle it is, and the pup comes last.
        self.who = self.who.or_else(|| {
            passage.held.iter().find_map(|m| match m {
                ServerMsg::Player(p) if Some(p.id) == self.me => Some(p.who),
                _ => None,
            })
        });
        for msg in passage.held {
            self.on_message(msg);
        }
    }

    /// Lets clouds close and open. Returns true while the old place is seen.
    pub(super) fn travels(&mut self, dt: f32) -> bool {
        let leaving = self.passage.as_ref().is_some_and(|p| !p.quiet);
        if !leaving {
            // The next place takes a moment to be painted, and then the first
            // step would be far too long.
            self.clouds = (self.clouds - dt.min(0.034) / OPENING_SECS).max(0.0);
            return false;
        }
        self.clouds = (self.clouds + dt / CLOSING_SECS).min(1.0);
        if self.clouds >= 1.0 && self.is_expected() {
            self.arrive();
            return false;
        }
        self.scene.draw_left_behind();
        self.draw_clouds();
        true
    }

    /// Nobody looks, so no clouds are needed.
    pub(super) fn arrive_unseen(&mut self) {
        if self.is_expected() {
            self.arrive();
        }
        self.clouds = 0.0;
    }

    pub(super) fn draw_clouds(&mut self) {
        let (clock, minute) = (self.now as u64 as u32 & 0x3FFF_FFFF, self.minute());
        self.scene.draw_curtain(self.clouds, clock, minute);
    }

    /// The player is at a place now. Everybody who is there follows.
    pub(super) fn enter(&mut self, owner: u32, name: String, title: String, may_build: bool, bytes: &[u8]) {
        let isle = if owner == 0 { None } else { Isle::from_bytes(bytes) };
        let shop = of_place(owner);
        if owner != 0 && shop.is_none() && isle.is_none() {
            return;
        }
        let same = owner == self.place_id();
        self.actors.clear();
        self.toys.clear();
        self.strays.clear();
        self.fleet.clear();
        self.end_asking();
        self.answers.clear();
        self.offers.clear();
        self.deeds.clear();
        self.holds.clear();
        self.lifted.clear();
        self.tug = None;
        self.stop_plans();
        self.sleeper = Default::default();
        self.heading = None;
        self.mark = None;
        (self.bite, self.reeling, self.again) = (None, None, None);
        self.casting = f64::MIN;
        self.arrived = !same;
        self.forget_edits(!same || !may_build);
        let mine = owner != 0 && self.who == Some(owner);
        let (level, climate) = isle.as_ref().map_or((0, 0), |i| (i.level, i.climate));
        let old = self.visit.take();
        match (isle, old) {
            // What is different is painted before the next picture.
            (Some(isle), Some(old)) if same => {
                self.visit = Some(Visit { owner, may_build, stock: old.stock, planned: isle.clone(), real: isle, shown: old.shown });
            }
            (Some(isle), _) => {
                self.scene.show_isle(Map::of_isle(&isle, owner));
                self.visit = Some(Visit { owner, may_build, stock: Vec::new(), planned: isle.clone(), shown: isle.clone(), real: isle });
            }
            (None, _) => match shop {
                Some(shop) => self.scene.show_room(Map::of_room(shop)),
                None => self.scene.show_lake(),
            },
        }
        self.inside = shop.map(|shop| Inside::new(shop, self.now));
        self.trader_size = (0, 0);
        let whose = format!("\"owner\":{owner},\"name\":{},\"title\":{}", json(&name), json(&title));
        let rest = format!("\"mine\":{mine},\"build\":{may_build},\"level\":{level},\"climate\":{climate},\"room\":{}", shop.map_or(-1, i32::from));
        self.event("place", &format!("{whose},{rest}"));
        if self.building.is_on() {
            self.tell_built();
        }
    }

    // --- the door --------------------------------------------------------------------

    /// The door whose picture is at a point of the world, or that of the house
    /// there: where it stands.
    pub(super) fn door_at(&self, (x, y): (i32, i32)) -> Option<Door> {
        let door = self.scene.place.map.objects.iter().find(|o| o.kind == Prop::Door);
        let door = door.filter(|door| (x - door.x).abs() < 17 && (-50..6).contains(&(y - door.y)));
        door.map(|door| (Behind::Isles, (door.x, door.y))).or_else(|| self.house_at((x, y)))
    }

    pub(super) fn go_to_door(&mut self, from: (i32, i32), (way, door): Door) {
        let before = (door.0, door.1 + 10);
        self.door_after = Some(way);
        if (from.0 - before.0).abs() < 14 && (from.1 - before.1).abs() < 12 && self.clear_way(from, before) {
            // The last steps, to stand right before it.
            self.path = vec![before];
            return;
        }
        let reached = self.standing_near(before).is_some_and(|to| self.walk_right_to(from, to));
        if !reached {
            self.door_after = None;
            return self.notice("There is no way to the door from here.");
        }
        self.mark = self.path.first().map(|&end| (end, self.now));
        self.straighten(from);
    }

    pub(super) fn arrive_at_door(&mut self, way: Behind) {
        if self.inside.is_some() {
            return self.arrive_in_room(way);
        }
        if way != Behind::Isles {
            if let Some(a) = self.mine_mut() {
                a.player.motion.dir = Dir::Up;
                a.player.motion.pose = Pose::Stand;
            }
            self.send_motion();
            return self.arrive_at_house(way);
        }
        let door = self.scene.place.map.objects.iter().find(|o| o.kind == Prop::Door).map(|o| (o.x, o.y));
        let Some((a, (x, y))) = self.mine_mut().zip(door) else { return };
        // Something may have come in the way.
        if (a.x - x as f32).hypot(a.y - y as f32) > 40.0 {
            return;
        }
        a.player.motion.dir = Dir::Up;
        self.send_motion();
        self.event("door", "");
    }

    // --- seats -------------------------------------------------------------------------

    /// Where a pup sits on something.
    fn seat_on(o: &Object) -> Option<(i32, i32)> {
        o.kind.seat().map(|s| (o.x, o.y - s.up))
    }

    /// The seat at a point if nobody sits there: where to sit on it, and which
    /// way to look.
    pub(super) fn free_seat(&self, point: (i32, i32)) -> Option<((i32, i32), Dir)> {
        let (x, y) = point;
        let place = &self.scene.place;
        // Whatever stands in front of a seat hides it. Cushions are so small
        // that a click may also go a little beside them.
        let seen = place.at(&self.scene.sprites, point).next().filter(|it| it.kind().is_some_and(|k| k.seat().is_some()));
        let seat = match seen {
            Some(it) => place.map.objects.iter().find(|o| (o.x, o.y) == (it.x, it.y) && Some(o.kind) == it.kind())?,
            None => place.map.objects.iter().find(|o| {
                o.kind.seat().is_some_and(|s| s.lift == 0) && (x - o.x).abs() < 14 && (-12..5).contains(&(y - o.y))
            })?,
        };
        let at = Self::seat_on(seat)?;
        (!self.is_taken(at)).then(|| (at, self.view_from(seat, at)))
    }

    /// Whether somebody else is at a seat.
    pub(super) fn is_taken(&self, at: (i32, i32)) -> bool {
        self.is_taken_within(at, 9)
    }

    pub(super) fn is_taken_within(&self, at: (i32, i32), far: i32) -> bool {
        self.actors.iter().any(|(id, a)| {
            Some(*id) != self.me && (a.x as i32 - at.0).abs() < far && (a.y as i32 - at.1).abs() < far
        })
    }

    /// Whoever sits on a cushion or a stool turns to the fire or the table.
    fn view_from(&self, seat: &Object, at: (i32, i32)) -> Dir {
        if !matches!(seat.kind, Prop::Cushion | Prop::Stool) {
            return Dir::Down;
        }
        if self.inside.is_some() {
            // To whoever may sit at the other side of the table.
            let others = self.scene.place.map.objects.iter().filter(|o| (o.x, o.y) != (seat.x, seat.y));
            let beside = others.filter(|o| (o.y - seat.y).abs() < 24 && (o.x - seat.x).abs() < 76).min_by_key(|o| (o.x - seat.x).abs());
            return beside.map_or(Dir::Down, |o| if o.x < seat.x { Dir::Left } else { Dir::Right });
        }
        let far = |o: &Object| (o.x - at.0).abs().max((o.y - 4 - at.1).abs());
        let worth = |o: &&Object| match o.kind {
            Prop::Fire | Prop::Fireplace => far(o) < 80,
            Prop::Table | Prop::Piano => far(o) < 34,
            Prop::TeaTable => far(o) < TABLE,
            _ => false,
        };
        let goal = self.scene.place.map.objects.iter().filter(worth).min_by_key(|o| far(o));
        goal.map_or(Dir::Down, |o| facing((o.x - at.0) as f32, (o.y - 4 - at.1) as f32))
    }

    /// How high above the ground a pup sits, and the row where it hides what
    /// it sits on.
    pub(super) fn seat_of(&self, a: &Actor) -> Option<(i32, i32)> {
        if a.player.motion.pose != Pose::Sit {
            return None;
        }
        let near = |p: (i32, i32)| (a.x - p.0 as f32).abs() < 4.0 && (a.y - p.1 as f32).abs() < 4.0;
        let on = self.scene.place.map.objects.iter().find(|o| Self::seat_on(o).is_some_and(near))?;
        on.kind.seat().map(|s| (s.lift, on.y + 1))
    }
}
