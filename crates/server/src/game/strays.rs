//! Fish that got away with somebody's float. They swim around the lake until a
//! line lands them, and whoever holds it. One pup has at most one of them.

use super::{Game, LAKE, LineState, SEEN_FROM, got_away, saved};
use crate::db::Landed;
use pup_shared::drift::{DASH_MS, Run, Way};
use pup_shared::look::Slot;
use pup_shared::proto::{self, LogEntry, ServerMsg};
use pup_shared::rules::Catch;
use std::collections::HashMap;

/// A line that is so close to the float gets the fish,
pub(super) const HOOKS: f32 = 24.0;
/// and this long both floats bob side by side before it bites.
const NIBBLES_MS: u64 = 3_000;
/// Floats of pups that are not in the game fill the lake up to this many,
const MOST: usize = 12;
/// unless the pup was away for longer.
const FORGOTTEN_MS: u64 = 14 * 24 * 60 * 60_000;

/// The saved part of a fish that swims around.
#[derive(Clone, Debug, PartialEq)]
pub struct Stray {
    pub who: u32,
    pub name: String,
    pub color: u32,
    pub catch: Catch,
    /// The fight is the same every time.
    pub seed: u32,
    /// How often it got away.
    pub tired: u8,
    pub run: Run,
    /// When its pup was last in the game.
    pub seen_ms: u64,
}

struct Swimmer {
    stray: Stray,
    way: Way,
    held: Option<u32>,
}

pub(super) struct Strays {
    all: HashMap<u32, Swimmer>,
    /// Those that are in the water for everybody to see.
    out: Vec<u32>,
}

impl Strays {
    pub fn new(saved: Vec<Stray>) -> Self {
        let all = saved.into_iter().map(|stray| (stray.who, Swimmer { way: Way::new(stray.run, stray.who), stray, held: None }));
        Strays { all: all.collect(), out: Vec::new() }
    }

    /// The fish with the float of this pup.
    pub fn get(&self, who: u32) -> Option<&Stray> {
        self.all.get(&who).map(|s| &s.stray)
    }

    pub fn message(&self) -> ServerMsg {
        let shown = self.out.iter().filter_map(|who| self.all.get(who));
        ServerMsg::Strays(
            shown
                .map(|Swimmer { stray, held, .. }| proto::Stray {
                    who: stray.who,
                    name: stray.name.clone(),
                    color: stray.color,
                    rarity: stray.catch.rarity(),
                    shadow: stray.catch.shadow(),
                    run: stray.run,
                    held: *held,
                })
                .collect(),
        )
    }
}

impl Swimmer {
    fn goes(&mut self, run: Run) {
        self.held = None;
        self.stray.run = run;
        self.way = Way::new(run, self.stray.who);
    }
}

impl Game {
    /// Decides which floats are in the water.
    pub(super) fn fill_lake(&mut self, now: u64) {
        // What is on a line stays, whoever comes or goes.
        let stays = |who: &u32| self.strays.all[who].held.is_some() || self.players.values().any(|s| s.who() == *who);
        let (mut out, mut rest): (Vec<u32>, Vec<u32>) = self.strays.all.keys().partition(|who| stays(who));
        rest.retain(|who| now < self.strays.all[who].stray.seen_ms + FORGOTTEN_MS);
        rest.sort_by_key(|who| (std::cmp::Reverse(self.strays.all[who].stray.seen_ms), *who));
        out.sort();
        out.extend(rest.iter().take(MOST.saturating_sub(out.len())));
        self.strays.out = out;
    }

    /// Tells everybody at the lake which floats swim around now.
    fn tell_strays(&mut self, now: u64) {
        self.fill_lake(now);
        let msg = self.strays.message();
        self.tell(LAKE, &msg);
    }

    /// The pup comes, and so does its float if it was gone.
    pub(super) fn float_comes(&mut self, who: u32, now: u64) {
        if self.strays.all.contains_key(&who) && !self.strays.out.contains(&who) {
            self.tell_strays(now);
        }
    }

    pub(super) fn rename_float(&mut self, who: u32, name: String, now: u64) {
        if let Some(s) = self.strays.all.get_mut(&who) {
            s.stray.name = name;
            self.tell_strays(now);
        }
    }

    /// The pup has left. Its float stays a while.
    pub(super) fn float_stays(&mut self, who: u32, now: u64) {
        if let Some(s) = self.strays.all.get_mut(&who) {
            s.stray.seen_ms = now;
        }
    }

    /// Lets go what no line holds any more, and hooks what comes close to one.
    pub(super) fn tick_strays(&mut self, now: u64) {
        let mut changed = false;
        for who in &self.strays.out {
            let Some(s) = self.strays.all.get_mut(who) else { continue };
            if let Some(id) = s.held {
                let line = self.players.get(&id).and_then(|p| p.line.as_ref());
                if line.is_none_or(|line| line.stray != Some(*who)) {
                    s.goes(Run { since: now, dash: false, ..s.stray.run });
                    saved("a float", self.db.save_stray(&s.stray));
                    changed = true;
                }
                continue;
            }
            // Just let go or won, it swims off first.
            if now < s.stray.run.since + DASH_MS {
                continue;
            }
            let spot = s.way.at(now);
            let near = self.players.iter_mut().filter(|(_, p)| p.place == LAKE).find_map(|(id, p)| {
                let line = p.line.as_mut()?;
                let free = line.stray.is_none() && matches!(line.state, LineState::Waiting { idle: false, .. });
                let close = (line.at.0 as f32 - spot.x).hypot(line.at.1 as f32 - spot.y) < HOOKS;
                (free && close).then_some((*id, line))
            });
            if let Some((id, line)) = near {
                line.stray = Some(*who);
                // It has nothing to do with the star whale.
                line.under = false;
                line.state = LineState::Waiting { until: now + NIBBLES_MS, idle: false };
                s.goes(Run { at: (spot.x as u16, spot.y as u16), since: now, dash: false });
                s.held = Some(id);
                changed = true;
            }
        }
        if changed {
            self.tell_strays(now);
        }
    }

    /// A fish has won a fight. Returns what the pup hears about it.
    pub(super) fn breaks_loose(&mut self, id: u32, fight: Fight, now: u64) -> &'static str {
        let Fight { catch, seed, stray, hits, at } = fight;
        let lost = got_away(catch.rarity());
        let run = Run { at, since: now, dash: true };
        let Some(s) = self.players.get(&id) else { return lost };
        let who = s.who();
        if let Some(owner) = stray {
            let Some(other) = self.strays.all.get_mut(&owner).filter(|_| hits > 0) else { return lost };
            other.stray.tired = other.stray.tired.saturating_add(1);
            other.goes(run);
            saved("a float", self.db.save_stray(&other.stray));
            self.tell_strays(now);
            return if owner == who { "It got away again, and your float with it!" } else { "It got away again, float and all!" };
        }
        // Without a single hit it was no fight, and a known rare one is not
        // worth the way.
        let worth = catch.rarity() > SEEN_FROM || (catch.rarity() == SEEN_FROM && !s.log.contains_key(&catch.species));
        if hits == 0 || !worth || s.place != LAKE {
            return lost;
        }
        // Only for a rarer one the last one is given up, and never in a fight.
        if self.strays.all.get(&who).is_some_and(|old| old.held.is_some() || old.stray.catch.rarity() >= catch.rarity()) {
            return lost;
        }
        let stray = Stray {
            who,
            name: s.name.clone(),
            color: s.look.dye(Slot::Rod)[2],
            catch,
            seed,
            tired: 0,
            run,
            seen_ms: now,
        };
        saved("a float", self.db.save_stray(&stray));
        self.strays.all.insert(who, Swimmer { way: Way::new(run, who), stray, held: None });
        self.tell_strays(now);
        match catch.rarity() {
            4 => "A legendary fish got away with your float!",
            3 => "An epic fish got away with your float!",
            _ => "A rare fish got away with your float!",
        }
    }

    /// The pup has landed the fish with somebody's float. If it was not its own,
    /// the other one gets the page in the book, but no coins: two friends should
    /// not lose fish on purpose.
    pub(super) fn brought_home(&mut self, id: u32, owner: u32, now: u64) {
        let Some(Swimmer { stray, .. }) = self.strays.all.remove(&owner) else { return };
        let Some((by, name)) = self.players.get(&id).map(|s| (s.who(), s.name.clone())) else { return };
        // First the float is gone, and then the news.
        self.tell_strays(now);
        let landed = Landed { catch: stray.catch, by, name };
        if by == owner {
            saved("a float", self.db.drop_stray(owner));
        } else if let Some(there) = self.session_of(owner) {
            saved("a float", self.db.landed_stray(owner, &landed));
            self.comes_home(there, landed, now);
        } else {
            saved("a float", self.db.bring_home(owner, &landed));
        }
    }

    /// The player has heard of it.
    pub(super) fn on_heard(&mut self, id: u32) {
        if let Some(s) = self.players.get(&id) {
            saved("a float", self.db.forget_landed(s.account));
        }
    }

    /// The fish of a pup that is in the game was landed by another one.
    fn comes_home(&mut self, id: u32, landed: Landed, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let before = s.profile();
        let entry = add_to_book(&mut s.log, &landed.catch);
        s.smell = Some(landed.catch.species);
        let (after, coins) = (s.profile(), s.coins);
        saved("a catch", self.db.save_catch(s.account, &entry, coins));
        self.send(id, &home(landed, entry));
        if before != after {
            self.tell_profile(id);
        }
        self.from_book(id, now);
    }

    /// What was landed while the pup was away is in its book already, but the
    /// player does not know.
    pub(super) fn hear_of_home(&mut self, id: u32) {
        let Some(s) = self.players.get(&id) else { return };
        match self.db.landed(s.account) {
            Ok(Some(landed)) => {
                if let Some(entry) = s.log.get(&landed.catch.species).copied() {
                    self.send(id, &home(landed, entry));
                }
            }
            Ok(None) => {}
            Err(e) => eprintln!("could not read a float: {e}"),
        }
    }
}

/// How a fight ended that a pup lost.
pub(super) struct Fight {
    pub catch: Catch,
    pub seed: u32,
    /// Whose float the fish had already.
    pub stray: Option<u32>,
    pub hits: u32,
    /// Where the line was.
    pub at: (u16, u16),
}

fn home(Landed { catch, by, name }: Landed, entry: LogEntry) -> ServerMsg {
    ServerMsg::Home { who: by, by: name, size_mm: catch.size_mm, shiny: catch.shiny, entry }
}

/// One more fish on its page. Returns the page.
pub(super) fn add_to_book(log: &mut HashMap<u16, LogEntry>, catch: &Catch) -> LogEntry {
    let entry = log.entry(catch.species).or_insert(LogEntry { species: catch.species, count: 0, best_mm: 0, shinies: 0 });
    entry.count += 1;
    entry.best_mm = entry.best_mm.max(catch.size_mm);
    entry.shinies = entry.shinies.saturating_add(catch.shiny as u16);
    *entry
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Client, T0, code_of, game, join};
    use super::super::{By, Line, TICK_MS};
    use super::*;
    use pup_shared::proto::ClientMsg;
    use pup_shared::reel::Reel;
    use pup_shared::{fish, rules};

    fn of_rarity(rarity: u8) -> Catch {
        let species = (0..).find(|id| fish::get(*id).unwrap().rarity as u8 == rarity).unwrap();
        Catch { species, size_mm: 900, shiny: false }
    }

    /// Puts a fish on the line of a pup at the end of the dock, in a fight with so
    /// many hits.
    fn fight(g: &mut Game, id: u32, catch: Catch, hits: u32) {
        let mut reel = Reel::new(77, catch.rarity());
        reel.hits = hits;
        let state = LineState::Reeling { reel, seed: 77, catch, luck: 0, swing_from: T0 };
        g.players.get_mut(&id).unwrap().line = Some(Line::new(LAKE, (768, 600), 1, state, T0));
    }

    fn lose(g: &mut Game, c: &mut Client, catch: Catch, hits: u32, now: u64) -> Vec<proto::Stray> {
        fight(g, c.id, catch, hits);
        g.end_bite(c.id, None, now);
        strays(c).pop().unwrap_or_default()
    }

    fn strays(c: &mut Client) -> Vec<Vec<proto::Stray>> {
        c.read().into_iter().filter_map(|m| if let ServerMsg::Strays(all) = m { Some(all) } else { None }).collect()
    }

    /// Lays a line right beside the float of `who`.
    fn lay_line(g: &mut Game, id: u32, who: u32, idle: bool, now: u64) {
        let spot = g.strays.all[&who].way.at(now);
        let state = LineState::Waiting { until: now + 60_000, idle };
        let at = (spot.x as u16 + 5, spot.y as u16);
        g.players.get_mut(&id).unwrap().line = Some(Line::new(LAKE, at, 1, state, now));
    }

    fn who(g: &Game, c: &Client) -> u32 {
        g.players[&c.id].who()
    }

    #[test]
    fn only_a_fight_for_a_good_fish_costs_the_float() {
        let mut g = game();
        let mut a = join(&mut g, "", "Biscuit", T0);
        a.read();
        assert_eq!(lose(&mut g, &mut a, of_rarity(4), 0, T0), []);
        assert_eq!(lose(&mut g, &mut a, of_rarity(1), 1, T0), []);
        let rare = of_rarity(2);
        add_to_book(&mut g.players.get_mut(&a.id).unwrap().log, &rare);
        assert_eq!(lose(&mut g, &mut a, rare, 1, T0), []);
        let out = lose(&mut g, &mut a, of_rarity(3), 1, T0);
        assert_eq!((out.len(), out[0].rarity, out[0].run.dash, out[0].name.as_str()), (1, 3, true, "Biscuit"));
        // Another epic one just gets away, and a legendary one takes its place.
        assert_eq!(lose(&mut g, &mut a, of_rarity(3), 1, T0), []);
        assert_eq!(lose(&mut g, &mut a, of_rarity(4), 1, T0)[0].rarity, 4);
    }

    #[test]
    fn a_line_beside_the_float_gets_the_same_fish() {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let (owner, catch) = (who(&g, &a), of_rarity(3));
        lose(&mut g, &mut a, catch, 2, T0);
        // Nobody gets it while it dashes.
        lay_line(&mut g, b.id, owner, false, T0 + 5_000);
        g.tick(T0 + 5_000);
        assert!(g.strays.all[&owner].held.is_none());
        let mut now = T0 + 20_000;
        // A pup that fishes alone does not either.
        lay_line(&mut g, b.id, owner, true, now);
        g.tick(now);
        assert!(g.strays.all[&owner].held.is_none());
        lay_line(&mut g, b.id, owner, false, now);
        b.read();
        g.tick(now);
        assert_eq!(strays(&mut b).last().unwrap()[0].held, Some(b.id));
        now += NIBBLES_MS;
        g.tick(now);
        let bite = ServerMsg::Bite { seed: 77, rarity: 3, shadow: catch.shadow(), stray: Some((owner, 0)) };
        assert!(b.read().contains(&bite));
        // Nobody answers, so it swims on and is not tired.
        for _ in 0..50 {
            now += TICK_MS;
            g.tick(now);
        }
        let s = &g.strays.all[&owner];
        assert_eq!((s.held, s.stray.tired, s.stray.run.dash), (None, 0, false));
    }

    #[test]
    fn it_gets_tired_and_goes_when_the_line_does() {
        let mut g = game();
        let mut a = join(&mut g, "", "Biscuit", T0);
        let owner = who(&g, &a);
        lose(&mut g, &mut a, of_rarity(4), 3, T0);
        let now = T0 + 20_000;
        lay_line(&mut g, a.id, owner, false, now);
        g.tick(now);
        g.tick(now + NIBBLES_MS);
        g.handle(a.id, ClientMsg::StartReel, now + NIBBLES_MS);
        let LineState::Reeling { reel, .. } = &mut g.players.get_mut(&a.id).unwrap().line.as_mut().unwrap().state else { panic!() };
        reel.hits = 1;
        g.end_bite(a.id, None, now + 5_000);
        let s = &g.strays.all[&owner];
        assert_eq!((s.held, s.stray.tired, s.stray.run.dash), (None, 1, true));
        let now = now + 30_000;
        lay_line(&mut g, a.id, owner, false, now);
        g.tick(now);
        assert!(g.strays.all[&owner].held.is_some());
        g.pull_in(a.id);
        g.tick(now + TICK_MS);
        let s = &g.strays.all[&owner];
        assert_eq!((s.held, s.stray.tired, s.stray.run.dash), (None, 1, false));
    }

    /// `b` lands the fish of `owner`.
    fn land(g: &mut Game, b: &Client, owner: u32, now: u64) {
        lay_line(g, b.id, owner, false, now);
        g.tick(now);
        g.tick(now + NIBBLES_MS);
        g.end_bite(b.id, Some(By::Player { flawless: false }), now + NIBBLES_MS);
    }

    #[test]
    fn both_get_the_page_and_one_the_coins() {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let code = code_of(&mut a);
        let (owner, catch) = (who(&g, &a), of_rarity(3));
        let entry = |count| LogEntry { species: catch.species, count, best_mm: 900, shinies: 0 };
        lose(&mut g, &mut a, catch, 2, T0);
        land(&mut g, &b, owner, T0 + 20_000);
        let news = a.read();
        let home = |who, count| ServerMsg::Home { who, by: "Mochi".into(), size_mm: 900, shiny: false, entry: entry(count) };
        assert!(news.contains(&home(who(&g, &b), 1)), "{news:?}");
        assert!(news.contains(&ServerMsg::Strays(vec![])));
        assert_eq!(g.players[&a.id].smell, Some(catch.species));
        assert_eq!((g.players[&a.id].coins, g.players[&b.id].coins), (0, rules::reward(&catch, true)));

        // And once more while its pup is not there.
        b.read();
        lose(&mut g, &mut a, catch, 2, T0 + 40_000);
        g.leave(a.id, T0 + 41_000);
        land(&mut g, &b, owner, T0 + 60_000);
        let mut a = join(&mut g, &code, "", T0 + 80_000);
        let news = a.read();
        assert!(news.contains(&home(who(&g, &b), 2)), "{news:?}");
        assert!(matches!(&news[0], ServerMsg::Welcome { log, coins: 0, .. } if log[..] == [entry(2)]));
        // It hears of it until the browser has told the player.
        g.leave(a.id, T0 + 80_500);
        let mut a = join(&mut g, &code, "", T0 + 80_700);
        assert!(a.read().contains(&home(who(&g, &b), 2)));
        g.handle(a.id, ClientMsg::Heard, T0 + 80_800);
        g.leave(a.id, T0 + 81_000);
        let mut a = join(&mut g, &code, "", T0 + 82_000);
        assert!(!a.read().iter().any(|m| matches!(m, ServerMsg::Home { .. })));
    }

    #[test]
    fn a_held_float_stays_in_a_full_lake() {
        let mut g = game();
        let (mut a, b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let owner = who(&g, &a);
        lose(&mut g, &mut a, of_rarity(4), 1, T0);
        g.leave(a.id, T0 + 1_000);
        lay_line(&mut g, b.id, owner, false, T0 + 20_000);
        g.tick(T0 + 20_000);
        for _ in 0..MOST + 1 {
            let mut c = join(&mut g, "", "Rex", T0 + 20_100);
            lose(&mut g, &mut c, of_rarity(4), 1, T0 + 20_100);
        }
        assert!(g.strays.out.contains(&owner) && g.strays.out.len() == MOST + 2);
        // Casting right there again does not shake it off.
        let at = g.players[&b.id].line.as_ref().unwrap().at;
        g.handle(b.id, ClientMsg::Cast { x: at.0 + 3, y: at.1 }, T0 + 20_200);
        g.tick(T0 + 20_300);
        assert_eq!(g.strays.all[&owner].held, Some(b.id));
    }

    #[test]
    fn the_lake_remembers_floats() {
        let mut g = game();
        let mut a = join(&mut g, "", "Biscuit", T0);
        let out = lose(&mut g, &mut a, of_rarity(4), 2, T0);
        g.leave(a.id, T0 + 1_000);
        // As after a restart of the server.
        g.strays = Strays::new(g.db.load_strays().unwrap());
        g.fill_lake(T0 + 1_500);
        let mut b = join(&mut g, "", "Mochi", T0 + 2_000);
        assert_eq!(strays(&mut b).last(), Some(&out));
        let mut c = join(&mut g, "", "Rex", T0 + 3_000);
        assert_eq!(strays(&mut c).last(), Some(&out));
    }
}
