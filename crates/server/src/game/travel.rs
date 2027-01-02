//! Going from place to place: who may come where, and what is seen on arrival.

use super::isles::{Home, MOST_GUESTS};
use super::{Game, LAKE, LineState, SEEN_FROM, Session, saved};
use crate::db::Stay;
use pup_shared::map::Map;
use pup_shared::proto::{Dir, Goal, Motion, ServerMsg, Trust};
use pup_shared::room::of_place;

/// So many pups fit on an isle. The last place is kept for its owner.
pub(super) const MOST_PUPS: usize = 40;
/// How long an invitation is good for. A visit may last longer.
pub(super) const INVITED_MS: u64 = 10 * 60 * 1000;
pub(super) const CLOSED: &str = "That isle is closed to you. Ask its pup for an invitation.";
/// The nearest place to stand is searched in rings, this many pixels apart
const RING: i32 = 4;
/// and not further away than this many rings.
const RINGS: i32 = 48;

pub(super) fn nearest(map: &Map, (x, y): (i32, i32)) -> Option<(i32, i32)> {
    (0..=RINGS).find_map(|ring| {
        let around = (-ring..=ring).flat_map(|n| [(n, -ring), (n, ring), (-ring, n), (ring, n)]);
        around
            .filter(|(dx, dy)| map.walkable(x + dx * RING, y + dy * RING))
            .min_by_key(|(dx, dy)| dx * dx + dy * dy)
            .map(|(dx, dy)| (x + dx * RING, y + dy * RING))
    })
}

/// Whether something stands right in front of a pup.
pub(super) fn is_hidden(map: &Map, (x, y): (i32, i32)) -> bool {
    map.objects.iter().any(|o| !o.kind.is_flat() && (o.x - x).abs() < 16 && (1..36).contains(&(o.y - y)))
}

impl Game {
    /// New pups arrive next to each other, not on top of each other, and best
    /// where they can be seen.
    pub(super) fn arrival(&mut self, place: u32) -> (u16, u16) {
        let map = self.places.map(place);
        let (sx, sy) = nearest(map, map.spawn).unwrap_or(map.spawn);
        let mut best = ((sx, sy), 0);
        for n in 0..40 {
            // Further away the more pups there are.
            let wide = 12 + n * 2;
            let (dx, dy) = (self.rng.range(0, wide * 2) as i32 - wide as i32, self.rng.range(0, wide) as i32 - 8);
            let steps = dx.abs().max(dy.abs()).max(1);
            if !(0..=steps).all(|i| map.walkable(sx + dx * i / steps, sy + dy * i / steps)) {
                continue;
            }
            let at = (sx + dx, sy + dy);
            let others = self.players.values().filter(|s| s.place == place);
            let others = others.map(|s| (s.motion.x as i32, s.motion.y as i32));
            let room = others.map(|o| (o.0 - at.0).pow(2) + (o.1 - at.1).pow(2)).min().unwrap_or(i32::MAX);
            let room = if is_hidden(map, at) { room.min(12 * 12) } else { room };
            if room > best.1 {
                best = (at, room);
            }
            if room >= 26 * 26 {
                break;
            }
        }
        (best.0.0 as u16, best.0.1 as u16)
    }

    /// Shows a player the place where it is now, and everybody there the pup.
    pub(super) fn arrive(&mut self, id: u32) {
        let Some(s) = self.players.get(&id) else { return };
        let (place, me) = (s.place, s.player(id));
        let sign = match self.places.isles.get(&place) {
            Some(home) => ServerMsg::Place {
                owner: place,
                name: home.name.clone(),
                title: home.title(),
                build: home.may_build(place, me.who),
                isle: home.isle.to_bytes(),
            },
            None => {
                let (name, title) = (String::new(), String::new());
                ServerMsg::Place { owner: place, name, title, build: false, isle: Vec::new() }
            }
        };
        let here = self.players.iter().filter(|(other, s)| **other != id && s.place == place);
        let stock = self.places.isles.get(&place).map(Home::stock);
        let mut news: Vec<_> = std::iter::once(sign).chain(stock).chain(here.map(|(id, s)| ServerMsg::Player(s.player(*id)))).collect();
        news.extend(self.toys_in(place).into_iter().map(|toy| ServerMsg::Toy(toy.clone())));
        news.extend(self.holds_in(place));
        news.extend(self.listeners_in(place, id));
        // A rare fish may be on a line already.
        news.extend(self.players.iter().filter(|(other, s)| **other != id && s.place == place).filter_map(|(other, s)| {
            let (LineState::Bite { catch, .. } | LineState::Reeling { catch, .. }) = &s.line.as_ref()?.state else { return None };
            (catch.rarity() >= SEEN_FROM).then(|| ServerMsg::Hooked { id: *other, fish: Some((catch.rarity(), catch.shadow())) })
        }));
        if place == LAKE {
            news.push(self.strays.message());
            news.extend(self.boats_message());
            news.extend(self.sleeper.message());
        }
        for msg in news {
            self.send(id, &msg);
        }
        self.tell(place, &ServerMsg::Player(me));
        let to = self.listens_to(id);
        if to != 0 {
            self.tell(place, &ServerMsg::Listens { id, to });
        }
    }

    /// Takes a pup to a place that it may enter.
    pub(super) fn go(&mut self, id: u32, to: u32, now: u64) {
        self.ashore(id);
        self.lose_line(id);
        self.forget_offers(id);
        if let Some(place) = self.players.get(&id).map(|s| s.place) {
            self.forget_holds(id, place);
        }
        self.rise(id);
        self.pack_toy(id);
        let Some((from, mut lake)) = self.players.get(&id).map(|s| (s.place, s.lake)) else { return };
        // Out of a shop there is only its door.
        if let Some(shop) = of_place(from).or(of_place(to)) {
            lake = self.before_door(shop);
        } else if from == LAKE {
            lake = self.players.get(&id).map(|s| (s.motion.x, s.motion.y));
        }
        let left = lake.filter(|&(x, y)| to == LAKE && self.places.lake.walkable(x as i32, y as i32));
        let inside = of_place(to).map(|_| self.on_the_mat(to));
        let (x, y) = left.or(inside).unwrap_or_else(|| self.arrival(to));
        let Some(s) = self.players.get_mut(&id) else { return };
        (s.place, s.lake) = (to, lake);
        let dir = if inside.is_some() { Dir::Up } else { Dir::Down };
        s.motion = Motion { x, y, dir, ..Motion::default() };
        s.moved = false;
        if let Some(s) = self.players.get(&id) {
            self.save_place(s, now);
        }
        self.tell(from, &ServerMsg::Left(id));
        self.close_home(from, now);
        self.arrive(id);
    }

    pub(super) fn save_place(&self, s: &Session, now: u64) {
        let here = (s.motion.x, s.motion.y);
        let (at, stay) = if s.place == LAKE {
            (Some(here), None)
        } else if let Some(shop) = of_place(s.place) {
            // Shops close behind whoever leaves the game.
            (self.before_door(shop).or(s.lake), None)
        } else {
            let until = if self.invites.contains_key(&(s.place, s.who())) { now + INVITED_MS } else { 0 };
            (s.lake, Some(Stay { isle: s.place, at: here, until }))
        };
        saved("a position", self.db.save_place(s.account, at, stay, now));
    }

    /// Whether a pup that was on an isle when it left the game may still be
    /// there.
    pub(super) fn may_return(&mut self, who: u32, stay: &Stay, now: u64) -> bool {
        if now < stay.until {
            let until = self.invites.entry((stay.isle, who)).or_default();
            *until = stay.until.max(*until);
        }
        let back = self.open_home(stay.isle, now) && self.may_visit(who, stay.isle, now) && self.has_room(who, stay.isle);
        if !back {
            self.close_home(stay.isle, now);
        }
        back
    }

    fn may_visit(&self, who: u32, isle: u32, now: u64) -> bool {
        let invited = self.invites.get(&(isle, who)).is_some_and(|until| now < *until);
        who == isle || self.places.isles.get(&isle).is_some_and(|home| home.lets_in(who) || invited && home.trust(who) != Trust::Away)
    }

    fn has_room(&self, who: u32, isle: u32) -> bool {
        let guests = self.players.values().filter(|s| s.place == isle && s.who() != isle).count();
        who == isle || guests < MOST_PUPS - 1
    }

    pub(super) fn on_travel(&mut self, id: u32, goal: Goal, now: u64) {
        let Some((who, place)) = self.players.get(&id).map(|s| (s.who(), s.place)) else { return };
        let (to, key) = match goal {
            Goal::Lake | Goal::Isle(LAKE) => (LAKE, false),
            Goal::Isle(isle) => (isle, false),
            Goal::Link(link) => match self.use_link(id, &link, now) {
                Some(found) => found,
                None => return,
            },
        };
        if to == place {
            if !key {
                self.notice(id, "You are here already.");
            }
        } else if let Some(shop) = of_place(to) {
            if self.may_go_in(id, shop) {
                self.go(id, to, now);
            }
        } else if to == LAKE || self.may_enter(id, who, to, now) {
            self.go(id, to, now);
        } else {
            self.close_home(to, now);
        }
        if key && let Some(home) = self.places.isles.get(&to) {
            let text = format!("You have a key to {} now. Come back whenever you like!", home.title());
            self.notice(id, &text);
        }
    }

    /// Finds the isle that a link leads to, and whether the pup got a key to
    /// it for the first time.
    fn use_link(&mut self, id: u32, link: &str, now: u64) -> Option<(u32, bool)> {
        let (who, name) = self.players.get(&id).map(|s| (s.who(), s.name.clone()))?;
        let isle = self.db.isle_of_link(link).unwrap_or_else(|e| {
            eprintln!("could not look up a link: {e}");
            None
        });
        let Some(isle) = isle else {
            self.notice(id, "This invitation is no longer good. Ask for a new one.");
            return None;
        };
        self.open_home(isle, now);
        let welcome = self.may_visit(who, isle, now);
        let Some(home) = self.places.isles.get_mut(&isle).filter(|home| isle != who && !home.trust(who).has_key()) else {
            return Some((isle, false));
        };
        if home.trust(who) == Trust::Away {
            self.notice(id, CLOSED);
            self.close_home(isle, now);
            return None;
        }
        if home.keys() >= MOST_GUESTS {
            // Without a key it depends on how else the pup may come in.
            if welcome {
                return Some((isle, false));
            }
            self.notice(id, "All the keys to that isle are given away.");
            self.close_home(isle, now);
            return None;
        }
        home.guests.insert(who, Trust::Visit);
        saved("a key", self.db.save_trust(isle, who, Trust::Visit));
        if let Some(owner) = self.session_of(isle) {
            self.notice_of(owner, who, format!("{name} used your link and has a key to your isle now."));
        }
        Some((isle, true))
    }

    /// Opens an isle for a pup, or tells it why it cannot go there.
    fn may_enter(&mut self, id: u32, who: u32, isle: u32, now: u64) -> bool {
        if who == isle {
            return self.own_home(id, now).is_some();
        }
        if !self.open_home(isle, now) || !self.may_visit(who, isle, now) {
            self.notice(id, CLOSED);
            return false;
        }
        let room = self.has_room(who, isle);
        if !room {
            self.notice(id, "That isle is full of pups right now. Try again in a while.");
        }
        room
    }
}
