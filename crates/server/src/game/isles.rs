//! The isles of the pups: opening and saving them, building on them, and the
//! keys that their owners give away.

use super::travel::{INVITED_MS, nearest};
use super::{Game, LAKE, Session, saved};
use pup_shared::isle::{Edit, Isle, LAND_SLOT, ISLE_SLOT, MAX_TITLE_CHARS, NO_FISH, No, Rules, Thing, each_of};
use pup_shared::map::Map;
use pup_shared::proto::{Friend, Host, Motion, Pose, ServerMsg, Trust, clean_text};
use pup_shared::room::{ROOMS, of_place};
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

/// So many pups may have a key to one isle.
pub(super) const MOST_GUESTS: usize = 100;
/// A list of isles to visit is not longer than this.
const MOST_HOSTS: usize = 40;
/// Changes are saved together, at the latest ten seconds after the first.
const SAVE_AFTER_MS: u64 = 9_000;
/// The same pup is not asked again, or told about its key, before this has
/// passed.
const ASK_AGAIN_MS: u64 = 20_000;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum About {
    Invitation,
    Key,
}

/// The lake, the insides of its shops, and the isles that are open: those where
/// somebody is or whose owner is in the game.
pub(super) struct Places {
    pub lake: Map,
    pub rooms: [Map; ROOMS.len()],
    pub isles: HashMap<u32, Home>,
}

impl Places {
    pub fn new() -> Self {
        Places { lake: Map::lake(), rooms: std::array::from_fn(|n| Map::of_room(n as u8)), isles: HashMap::new() }
    }

    pub fn map(&self, place: u32) -> &Map {
        match of_place(place) {
            Some(shop) => &self.rooms[shop as usize],
            None => self.isles.get(&place).map_or(&self.lake, |home| &home.map),
        }
    }
}

/// An isle, and all that is known about it.
pub(super) struct Home {
    pub isle: Isle,
    pub map: Map,
    /// The name of its owner, who need not be in the game.
    pub name: String,
    /// Empty if the owner has not chosen one.
    title: String,
    pub open: bool,
    link: String,
    /// Everybody with a key, and everybody who was sent away.
    pub guests: HashMap<u32, Trust>,
    /// Rows of `ITEMS` that the owner has bought.
    owned: HashSet<u8>,
    /// What tanks and the like showed before they were changed or taken away.
    shown: HashMap<u16, u16>,
    /// When changes have to be saved, if there are any.
    save_at: Option<u64>,
}

fn title_or(title: &str, name: &str) -> String {
    if title.is_empty() { format!("{name}'s isle") } else { title.to_string() }
}

impl Home {
    pub fn title(&self) -> String {
        title_or(&self.title, &self.name)
    }

    pub fn trust(&self, who: u32) -> Trust {
        self.guests.get(&who).copied().unwrap_or_default()
    }

    /// How many pups have a key.
    pub fn keys(&self) -> usize {
        self.guests.values().filter(|trust| trust.has_key()).count()
    }

    /// Whether a pup may come without having been invited just now.
    pub fn lets_in(&self, who: u32) -> bool {
        let trust = self.trust(who);
        trust.has_key() || self.open && trust != Trust::Away
    }

    pub fn may_build(&self, owner: u32, who: u32) -> bool {
        who == owner || self.trust(who) == Trust::Build
    }

    /// Whoever moves a tank leaves the fish in it, and can take back what they
    /// did to it, even if they have never caught that fish.
    fn known_fish(&self, edit: &Edit) -> [Option<u16>; 2] {
        let before = |thing: &Thing| self.shown.get(&thing.id).copied();
        match edit {
            Edit::Change(thing) => [self.isle.thing(thing.id).map(|t| t.fish), before(thing)],
            Edit::Put(thing) if self.isle.thing(thing.id).is_none() => [None, before(thing)],
            _ => [None; 2],
        }
    }

    /// Does what somebody who has caught these fish wants.
    fn apply(&mut self, edit: &Edit, caught: &dyn Fn(u16) -> bool) -> Result<Edit, No> {
        if let Edit::Many(edits) = edit {
            // One by one, so that every tank has only its own fish.
            return each_of(edits, |edit| self.apply(edit, caught));
        }
        let known = self.known_fish(edit);
        let old = match edit {
            Edit::Change(Thing { id, .. }) | Edit::Take(id) => self.isle.thing(*id).copied(),
            _ => None,
        };
        let rules = Rules {
            owns: &|row| self.owned.contains(&row),
            caught: &|fish| caught(fish) || known.contains(&Some(fish)),
        };
        let done = self.isle.apply(edit, &rules)?;
        if let Some(old) = old.filter(|old| old.fish != NO_FISH) {
            self.shown.insert(old.id, old.fish);
        }
        Ok(done)
    }

    pub fn stock(&self) -> ServerMsg {
        let mut rows: Vec<u8> = self.owned.iter().copied().collect();
        rows.sort();
        ServerMsg::Stock(rows)
    }

    fn changed(&mut self, owner: u32, now: u64) {
        self.map = Map::of_isle(&self.isle, owner);
        self.save_at.get_or_insert(now + SAVE_AFTER_MS);
    }
}

/// Play goes on without what could not be read.
fn read<T: Default>(what: &str, result: rusqlite::Result<T>) -> T {
    result.unwrap_or_else(|e| {
        eprintln!("could not read {what}: {e}");
        T::default()
    })
}

impl Game {
    // --- opening and saving --------------------------------------------------

    /// Makes an isle ready to be visited. False if there is none.
    pub(super) fn open_home(&mut self, owner: u32, now: u64) -> bool {
        if !self.places.isles.contains_key(&owner)
            && let Some(home) = read("an isle", self.load_home(owner, now))
        {
            self.places.isles.insert(owner, home);
        }
        self.places.isles.contains_key(&owner)
    }

    fn load_home(&self, owner: u32, now: u64) -> rusqlite::Result<Option<Home>> {
        let Some(found) = self.db.load_isle(owner)? else { return Ok(None) };
        // An isle where nobody can arrive is as good as none.
        let sound = |isle: &Isle| {
            let map = Map::of_isle(isle, owner);
            nearest(&map, map.spawn).is_some()
        };
        let mut isle = match found.isle(owner).filter(sound) {
            Some(isle) => isle,
            None => {
                eprintln!("the isle of account {owner} is broken, so it begins anew");
                let isle = Isle::new(owner);
                self.db.replace_broken_isle(owner, &isle.to_bytes(), now)?;
                isle
            }
        };
        let rows = |slot: u8| found.owned.iter().filter(move |o| o.0 == slot).map(|o| o.1);
        // What was paid for is there, whatever became of the isle.
        let land = rows(LAND_SLOT).max().unwrap_or(0);
        if land > isle.level {
            isle.follow(&Edit::Grow(land));
        }
        Ok(Some(Home {
            map: Map::of_isle(&isle, owner),
            isle,
            owned: rows(ISLE_SLOT).collect(),
            shown: HashMap::new(),
            name: found.name,
            title: found.title,
            open: found.open,
            link: found.link,
            guests: found.guests.into_iter().collect(),
            save_at: None,
        }))
    }

    /// Opens the player's own isle, and makes one if there is none yet.
    pub(super) fn own_home(&mut self, id: u32, now: u64) -> Option<u32> {
        let who = self.players.get(&id)?.who();
        if !self.open_home(who, now) {
            saved("a new isle", self.db.create_isle(who));
        }
        if !self.open_home(who, now) {
            self.notice(id, "Your isle is lost in the clouds right now. Please try again later.");
            return None;
        }
        Some(who)
    }

    /// Saves an isle if it has changed. False if that did not work.
    fn save_home(&mut self, owner: u32, now: u64) -> bool {
        let Some(home) = self.places.isles.get_mut(&owner) else { return true };
        if home.save_at.is_none() {
            return true;
        }
        let result = self.db.save_isle(owner, &home.isle.to_bytes());
        let ok = result.is_ok();
        home.save_at = (!ok).then_some(now + SAVE_AFTER_MS);
        saved("an isle", result);
        ok
    }

    /// Saves an isle when the last pup has left, and forgets it when its owner
    /// is not in the game either.
    pub(super) fn close_home(&mut self, owner: u32, now: u64) {
        let any = |of: fn(&Session) -> u32| self.players.values().any(|s| of(s) == owner);
        let (visited, owner_here) = (any(|s| s.place), any(|s| s.who()));
        if !visited && self.save_home(owner, now) && !owner_here {
            self.places.isles.remove(&owner);
        }
    }

    pub(super) fn tick_isles(&mut self, now: u64) {
        let late = self.places.isles.iter().filter(|(_, home)| home.save_at.is_some_and(|at| now >= at));
        for owner in late.map(|(owner, _)| *owner).collect::<Vec<_>>() {
            self.save_home(owner, now);
            self.close_home(owner, now);
        }
        // An invitation lasts as long as the visit that it led to.
        self.invites.retain(|(owner, guest), until| {
            now < *until || self.players.values().any(|s| s.place == *owner && s.who() == *guest)
        });
        self.told.retain(|_, at| now < *at + ASK_AGAIN_MS);
    }

    // --- building --------------------------------------------------------------

    /// Every edit has exactly one answer, or the browser would lose count.
    pub(super) fn on_build(&mut self, id: u32, edit: &Edit, now: u64) {
        match self.build(id, edit, now) {
            Ok((place, edit)) => {
                self.tell(place, &ServerMsg::Built { by: id, edit });
                self.settle(place);
            }
            Err(why) => self.send(id, &ServerMsg::NotBuilt(why.into())),
        }
    }

    fn build(&mut self, id: u32, edit: &Edit, now: u64) -> Result<(u32, Edit), No> {
        const AT_THE_LAKE: No = "The lake belongs to everybody. Build on your own isle.";
        let s = self.players.get_mut(&id).ok_or(AT_THE_LAKE)?;
        let home = self.places.isles.get_mut(&s.place).ok_or(AT_THE_LAKE)?;
        if !home.may_build(s.place, s.who()) {
            return Err("Only pups with a building key can change this isle.");
        }
        if !s.edits.take(1.0, now) {
            return Err("Not so fast! Your paws need a moment.");
        }
        // Everybody there has to paint the whole isle anew for this.
        if matches!(edit, Edit::Climate(_)) && !s.lights.take(1.0, now) {
            return Err("The light needs a moment to change.");
        }
        let done = home.apply(edit, &|fish| s.log.contains_key(&fish))?;
        home.changed(s.place, now);
        Ok((s.place, done))
    }

    /// After a change some pups, lines and toys are where nothing can be.
    fn settle(&mut self, place: u32) {
        let map = self.places.map(place);
        let (mut moved, mut lost) = (Vec::new(), Vec::new());
        for (id, s) in self.players.iter_mut().filter(|(_, s)| s.place == place) {
            let at = (s.motion.x as i32, s.motion.y as i32);
            if !map.walkable(at.0, at.1) {
                let (x, y) = nearest(map, at).unwrap_or(map.spawn);
                s.motion = Motion { x: x as u16, y: y as u16, pose: Pose::Stand, ..s.motion };
                s.moved = true;
                s.stood = (s.motion.x, s.motion.y);
                moved.push((*id, s.motion));
            }
            let from = (s.stood.0 as i32, s.stood.1 as i32);
            if let Some(line) = &mut s.line {
                match map.cast_zone(from, (line.at.0 as i32, line.at.1 as i32)) {
                    Some(zone) => line.zone = zone,
                    None => lost.push(*id),
                }
            }
        }
        let buried = |toy: &&pup_shared::toys::Placed| !map.walkable(toy.x as i32, toy.y as i32);
        let buried: Vec<u32> = self.toys_in(place).into_iter().filter(buried).map(|toy| toy.owner).collect();
        for (id, motion) in moved {
            self.send(id, &ServerMsg::MoveBack(motion));
            self.walked(id, motion);
        }
        for id in lost {
            self.lose_line(id);
        }
        for owner in buried {
            self.pack_toy(owner);
            self.notice(owner, "There is no room for your toy any more, so you packed it up.");
        }
    }

    pub(super) fn item_bought(&mut self, id: u32, row: u8) {
        if let Some(who) = self.players.get(&id).map(|s| s.who())
            && let Some(home) = self.places.isles.get_mut(&who)
        {
            home.owned.insert(row);
            let stock = home.stock();
            self.tell(who, &stock);
        }
    }

    pub(super) fn land_bought(&mut self, id: u32, level: u8, now: u64) {
        let Some(who) = self.own_home(id, now) else { return };
        let Some(home) = self.places.isles.get_mut(&who) else { return };
        let edit = Edit::Grow(level);
        home.isle.follow(&edit);
        home.changed(who, now);
        self.save_home(who, now);
        self.tell(who, &ServerMsg::Built { by: 0, edit });
    }

    // --- the owner's desk --------------------------------------------------------

    pub(super) fn on_set_isle(&mut self, id: u32, title: &str, open: bool, now: u64) {
        let Some(who) = self.own_home(id, now) else { return };
        let Some(home) = self.places.isles.get_mut(&who) else { return };
        let title = clean_text(title, MAX_TITLE_CHARS);
        // The usual title goes along with the name of the pup.
        home.title = if title == title_or("", &home.name) { String::new() } else { title };
        // Whoever is there already may stay until the owner sends them away.
        home.open = open;
        saved("a title", self.db.save_sign(who, &home.title, open));
        self.tell_isles(id, now);
    }

    /// Whether a pup may hear this from an owner now. Then it is not told the
    /// next time.
    fn may_tell(&mut self, owner: u32, guest: u32, about: About, now: u64) -> bool {
        let key = (owner, guest, about);
        let may = self.told.get(&key).is_none_or(|at| now >= *at + ASK_AGAIN_MS);
        if may {
            self.told.insert(key, now);
        }
        may
    }

    pub(super) fn on_new_link(&mut self, id: u32, now: u64) {
        let Some(who) = self.own_home(id, now) else { return };
        match self.db.change_link(who) {
            Ok(link) => {
                if let Some(home) = self.places.isles.get_mut(&who) {
                    home.link = link;
                }
                self.tell_isles(id, now);
            }
            Err(e) => {
                eprintln!("could not change a link: {e}");
                self.notice(id, "There is no new link right now. Please try again later.");
            }
        }
    }

    pub(super) fn on_invite(&mut self, id: u32, guest: u32, now: u64) {
        let Some(who) = self.own_home(id, now).filter(|who| *who != guest) else { return };
        let found = self.session_of(guest).and_then(|to| Some((to, self.players.get(&to)?)));
        let Some((to, pup)) = found else {
            return self.notice(id, "They are not in the game right now.");
        };
        let (name, place) = (pup.name.clone(), pup.place);
        if place == who {
            return self.notice(id, &format!("{name} is on your isle already."));
        }
        if !self.may_tell(who, guest, About::Invitation, now) {
            return self.notice(id, &format!("You have just invited {name}. Give them a moment."));
        }
        let Some(home) = self.places.isles.get_mut(&who) else { return };
        let invited = ServerMsg::Invited { who, name: home.name.clone(), title: home.title() };
        // Whoever was sent away is welcome again.
        if home.trust(guest) == Trust::Away {
            home.guests.remove(&guest);
            saved("a key", self.db.save_trust(who, guest, Trust::None));
            self.tell_isles(id, now);
        }
        self.invites.insert((who, guest), now + INVITED_MS);
        self.send(to, &invited);
        self.notice(id, &format!("Your invitation is on its way to {name}."));
    }

    pub(super) fn on_set_trust(&mut self, id: u32, guest: u32, trust: Trust, now: u64) {
        let Some(who) = self.own_home(id, now).filter(|who| *who != guest) else { return };
        let session = self.session_of(guest);
        let Some(home) = self.places.isles.get_mut(&who) else { return };
        let before = home.trust(guest);
        let new_key = !before.has_key() && trust.has_key();
        let stranger = !before.has_key() && before != Trust::Away;
        if session.is_none() && (new_key || stranger && trust == Trust::Away) {
            self.notice(id, "They are not in the game right now.");
        } else if new_key && home.keys() >= MOST_GUESTS {
            self.notice(id, "You have given away all your keys. Take one back first.");
        } else {
            if trust == Trust::None {
                home.guests.remove(&guest);
            } else {
                home.guests.insert(guest, trust);
            }
            if !trust.has_key() {
                self.invites.remove(&(who, guest));
            }
            saved("a key", self.db.save_trust(who, guest, trust));
            if let Some(to) = session {
                self.tell_trust(to, who, before, trust, now);
            }
        }
        self.tell_isles(id, now);
    }

    /// Tells a pup that its key to an isle has changed.
    fn tell_trust(&mut self, id: u32, owner: u32, before: Trust, trust: Trust, now: u64) {
        let there = self.players.get(&id).is_some_and(|s| s.place == owner);
        let Some(home) = self.places.isles.get(&owner) else { return };
        let (name, title) = (&home.name, home.title());
        let (had, has) = (before.has_key(), trust.has_key());
        let text = match (before, trust) {
            _ if there && !has => format!("Your visit to {title} is over, so you are back at the lake."),
            _ if !had && !has || before == trust => return,
            _ if !has => format!("{name} has taken back the key to {title}."),
            (_, Trust::Build) => format!("{name} lets you build on {title}!"),
            (Trust::Build, _) => format!("You can visit {title} as before, but no longer build there."),
            _ => format!("{name} gave you a key to {title}. Come whenever you like!"),
        };
        if there && !has {
            self.go(id, LAKE, now);
            // It has to know why it is somewhere else.
            return self.notice(id, &text);
        }
        if there && (before == Trust::Build) != (trust == Trust::Build) {
            self.send(id, &ServerMsg::MayBuild(trust == Trust::Build));
        }
        let Some(guest) = self.players.get(&id).map(|s| s.who()) else { return };
        if there || self.may_tell(owner, guest, About::Key, now) {
            self.notice_of(id, owner, text);
        }
    }

    // --- lists --------------------------------------------------------------------

    pub(super) fn tell_isles(&mut self, id: u32, now: u64) {
        let Some(who) = self.own_home(id, now) else { return };
        let (friends, hosts) = (self.friends_of(who), self.hosts_for(who));
        let Some(home) = self.places.isles.get(&who) else { return };
        let isles = ServerMsg::Isles { title: home.title(), open: home.open, link: home.link.clone(), friends, hosts };
        self.send(id, &isles);
    }

    /// Everybody with a key first, then all other pups in the game and those who
    /// were sent away.
    fn friends_of(&self, who: u32) -> Vec<Friend> {
        let guests = read("the guests of an isle", self.db.guests_of(who)).into_iter();
        let mut friends: Vec<_> = guests.map(|g| Friend { who: g.who, name: g.name, trust: g.trust, at: None }).collect();
        for s in self.players.values().filter(|s| s.who() != who) {
            match friends.iter_mut().find(|f| f.who == s.who()) {
                Some(friend) => friend.at = Some(s.place),
                None => friends.push(Friend { who: s.who(), name: s.name.clone(), trust: Trust::None, at: Some(s.place) }),
            }
        }
        friends.sort_by_cached_key(|f| (!f.trust.has_key(), f.name.to_lowercase(), f.who));
        friends
    }

    /// Where a pup may go, the liveliest isles first.
    fn hosts_for(&self, who: u32) -> Vec<Host> {
        let mut pups: HashMap<u32, u8> = HashMap::new();
        for s in self.players.values() {
            let count = pups.entry(s.place).or_default();
            *count = count.saturating_add(1);
        }
        // Open or not, somebody has to be there or in the game to show them,
        let isles = self.places.isles.iter().filter(|(owner, home)| **owner != who && home.lets_in(who));
        let mut hosts: Vec<_> = isles
            .map(|(owner, home)| {
                let pups = pups.get(owner).copied().unwrap_or(0);
                Host { who: *owner, name: home.name.clone(), title: home.title(), pups, open: home.open }
            })
            .collect();
        // but a key opens the others too.
        let keys = read("the keys of a pup", self.db.keys_of(who)).into_iter();
        for key in keys.filter(|key| !self.places.isles.contains_key(&key.who)) {
            let title = title_or(&key.title, &key.name);
            hosts.push(Host { who: key.who, title, name: key.name, pups: 0, open: key.open });
        }
        hosts.sort_by_cached_key(|h| (Reverse(h.pups), h.title.to_lowercase(), h.who));
        hosts.truncate(MOST_HOSTS);
        hosts
    }
}

#[cfg(test)]
mod storm;
#[cfg(test)]
mod tests;
