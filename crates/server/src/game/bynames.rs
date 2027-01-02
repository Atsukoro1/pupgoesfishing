//! Bynames: who earns which, and what pups show of themselves. Most are noticed
//! as they happen, some follow from the book.

use super::{Game, Session, saved};
use pup_shared::byname::{self, Earned, MAX_SAYS_CHARS, Profile, SHOWN};
use pup_shared::proto::{ServerMsg, clean_text};
use pup_shared::toys::State;

/// What was going on is remembered for this long after a pup has left, so that
/// a reload or a lost connection does not spoil it.
const REMEMBER_MS: u64 = 15 * 60_000;
/// The pup fished alone for this long until its player was back "in five
/// minutes".
const LONG_MS: u64 = 3 * 60 * 60_000;
/// How far a boombox is heard, as in `boombox` of `web/toys.js`.
const HEARD: f32 = 340.0;

#[derive(Clone, Copy, Default)]
pub(super) struct Notes {
    /// The species that the player landed last.
    last: Option<u16>,
    /// Since when the pup fishes without its player.
    alone_since: Option<u64>,
    /// A leash led it away from its line, and its browser walks back to the water
    /// by itself. Until the next cast a step says nothing about the player.
    led_away: bool,
}

impl Session {
    /// The bynames that follow from the book and the tallies.
    fn reached(&self) -> Vec<u8> {
        let mut rows = byname::from_book(self.log.values());
        let all = byname::milestones(self.log.values(), &self.tallies);
        rows.extend(all.into_iter().filter(|m| m.1 >= m.2).map(|m| m.0));
        rows
    }

    pub(super) fn profile(&self) -> Profile {
        Profile {
            byname: self.byname.filter(|row| self.bynames.contains(row)).unwrap_or(byname::NONE),
            smell: self.smell,
            says: self.says.clone(),
            shows: byname::shows(&self.shows, self.log.values()),
        }
    }
}

impl Game {
    /// A pup earns a byname, unless it has it already. `friend` is the player who
    /// was part of it.
    pub(super) fn earn(&mut self, id: u32, row: u8, friend: Option<u32>, now: u64) {
        let friend = friend.and_then(|f| self.players.get(&f)).map(|f| (f.account, f.name.clone()));
        let Some(s) = self.players.get_mut(&id) else { return };
        if !s.bynames.insert(row) {
            return;
        }
        let (account, friend) = friend.unzip();
        saved("a byname", self.db.save_byname(s.account, row, now, account));
        let first = s.byname.is_none();
        let what = Earned { row, ms: now, friend: friend.unwrap_or_default() };
        self.tell_around(id, &ServerMsg::Earned { id, what });
        // The first one is worn at once, every other one is chosen.
        if first {
            self.on_wear(id, row);
        }
    }

    /// A pup has done once more what leads to a byname. A song counts by its length.
    pub(super) fn count(&mut self, id: u32, row: u8, song: Option<u32>, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        let mine = &mut s.tallies[row as usize];
        let count = song.map_or(mine.saturating_add(1), |notes| notes.max(*mine));
        if count == *mine {
            return;
        }
        *mine = count;
        saved("a tally", self.db.save_tally(s.account, row, count));
        self.send(id, &ServerMsg::Tally { row, count });
        self.from_book(id, now);
    }

    /// What follows from the book is there without a word when a pup comes that
    /// caught its fish before there were bynames.
    pub(super) fn earn_from_book(&mut self, id: u32) {
        let Some(s) = self.players.get_mut(&id) else { return };
        for row in s.reached() {
            if s.bynames.insert(row) {
                saved("a byname", self.db.save_byname(s.account, row, 0, None));
            }
        }
        if s.smell.is_none() {
            s.smell = s.log.values().max_by_key(|e| (e.count, e.species)).map(|e| e.species);
        }
        if s.byname.is_none() && s.bynames.contains(&byname::SMELLS) {
            s.byname = Some(byname::SMELLS);
            saved("a profile", self.db.save_self(s.account, s.byname, &s.says, &s.shows));
        }
    }

    /// A fish is out of the water. `reeled` tells whether the reel was flawless if
    /// the player did it, and not the pup alone.
    pub(super) fn landed(&mut self, id: u32, species: u16, reeled: Option<bool>, now: u64) {
        self.from_book(id, now);
        let Some(s) = self.players.get_mut(&id) else { return };
        let mut rows = Vec::new();
        if let Some(flawless) = reeled {
            if s.notes.last.replace(species) == Some(species) {
                rows.push(byname::SAME_AGAIN);
            }
            if flawless {
                rows.push(byname::ON_PURPOSE);
            }
            if pup_shared::fish::get(species).is_some_and(|f| f.shape == pup_shared::fish::Shape::Puffer) {
                rows.push(byname::PUFFER);
            }
        }
        for row in rows {
            self.earn(id, row, None, now);
        }
        if reeled.is_some() && self.caged(id) {
            let by = self.holds.get(&id).map(|h| h.by);
            self.earn(id, byname::FROM_A_CAGE, by, now);
        }
    }

    /// The book has changed, or one of the tallies.
    pub(super) fn from_book(&mut self, id: u32, now: u64) {
        let Some(s) = self.players.get(&id) else { return };
        for row in s.reached() {
            self.earn(id, row, None, now);
        }
    }

    /// From now on the pup fishes alone.
    pub(super) fn left_alone(&mut self, id: u32, now: u64) {
        if let Some(s) = self.players.get_mut(&id) {
            s.notes.alone_since.get_or_insert(now);
        }
    }

    /// The player did something that no browser does by itself.
    pub(super) fn is_back(&mut self, id: u32, now: u64) {
        let Some(s) = self.players.get_mut(&id) else { return };
        if s.notes.alone_since.take().is_some_and(|since| now.saturating_sub(since) >= LONG_MS) {
            self.earn(id, byname::FIVE_MINUTES, None, now);
        }
    }

    /// The pup took a step, which mostly means that its player is back.
    pub(super) fn stepped(&mut self, id: u32, now: u64) {
        if self.players.get(&id).is_some_and(|s| !s.notes.led_away) {
            self.is_back(id, now);
        }
    }

    /// Whether the steps of this pup may be those of its browser.
    pub(super) fn led_away(&mut self, id: u32, led: bool) {
        if let Some(s) = self.players.get_mut(&id) {
            s.notes.led_away = led;
        }
    }

    /// The leash in the paw of `by` cost this pup a fish.
    pub(super) fn spoiled(&mut self, id: u32, by: u32, now: u64) {
        self.earn(id, byname::BLAMES_LEASH, Some(by), now);
        self.earn(by, byname::SORRY_FISH, Some(id), now);
    }

    pub(super) fn danced(&mut self, a: u32, b: u32, place: u32, now: u64) {
        let music = |out: &super::toys::Out| {
            let near = |id: &u32| {
                let at = self.players.get(id).map(|s| (s.motion.x as f32, s.motion.y as f32));
                at.is_some_and(|(x, y)| (x - out.toy.x as f32).hypot(y - out.toy.y as f32) < HEARD)
            };
            matches!(out.toy.state, State::Boombox { tape: Some(_) }) && [a, b].iter().any(near)
        };
        if !self.toys.values().any(|out| out.place == place && music(out)) {
            self.earn(a, byname::NO_MUSIC, Some(b), now);
            self.earn(b, byname::NO_MUSIC, Some(a), now);
        }
    }

    /// Somebody said something, and it counts only if it was heard.
    pub(super) fn said(&mut self, id: u32, text: &str, now: u64) {
        let place = self.players.get(&id).map(|s| s.place);
        let heard = self.players.iter().any(|(other, s)| *other != id && Some(s.place) == place);
        if heard && byname::is_woof(text) {
            self.earn(id, byname::WOOF, None, now);
        }
    }

    pub(super) fn remember_notes(&mut self, account: i64, notes: Notes, now: u64) {
        self.notes.retain(|_, (_, left)| now < *left + REMEMBER_MS);
        self.notes.insert(account, (notes, now));
    }

    pub(super) fn recall_notes(&mut self, account: i64, now: u64) -> Notes {
        let old = self.notes.remove(&account).filter(|(_, left)| now < left + REMEMBER_MS);
        old.map(|(notes, _)| notes).unwrap_or_default()
    }

    // --- what the player decides ---------------------------------------------

    pub(super) fn on_wear(&mut self, id: u32, row: u8) {
        let Some(s) = self.players.get_mut(&id) else { return };
        if row == byname::NONE || s.bynames.contains(&row) {
            s.byname = Some(row);
            self.self_changed(id);
        }
    }

    pub(super) fn on_says(&mut self, id: u32, text: &str) {
        let Some(s) = self.players.get_mut(&id) else { return };
        s.says = clean_text(text, MAX_SAYS_CHARS);
        self.self_changed(id);
    }

    pub(super) fn on_show(&mut self, id: u32, fish: Vec<u16>) {
        let Some(s) = self.players.get_mut(&id) else { return };
        s.shows.clear();
        for species in fish.into_iter().take(SHOWN) {
            if s.log.contains_key(&species) && !s.shows.contains(&species) {
                s.shows.push(species);
            }
        }
        self.self_changed(id);
    }

    fn self_changed(&mut self, id: u32) {
        let Some(s) = self.players.get(&id) else { return };
        saved("a profile", self.db.save_self(s.account, s.byname, &s.says, &s.shows));
        self.tell_profile(id);
    }

    pub(super) fn tell_profile(&mut self, id: u32) {
        let Some(profile) = self.players.get(&id).map(|s| s.profile()) else { return };
        self.tell_around(id, &ServerMsg::Profile { id, profile });
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{Client, T0, code_of, game, join};
    use super::super::{By, Line, LineState, TICK_MS};
    use super::*;
    use pup_shared::proto::{ClientMsg, LogEntry, Motion};
    use pup_shared::reel::Reel;
    use pup_shared::together::{CAGE, DANCE, LEASH};

    fn two() -> (Game, Client, Client) {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let (x, y) = (g.places.lake.spawn.0 as u16, g.places.lake.spawn.1 as u16);
        g.players.get_mut(&a.id).unwrap().motion = Motion { x: x + 24, y, ..Motion::default() };
        g.players.get_mut(&b.id).unwrap().motion = Motion { x, y, ..Motion::default() };
        a.read();
        b.read();
        (g, a, b)
    }

    fn earned(c: &mut Client) -> Vec<(u32, u8, String)> {
        let news = c.read().into_iter().filter_map(|m| match m {
            ServerMsg::Earned { id, what } => Some((id, what.row, what.friend)),
            _ => None,
        });
        news.collect()
    }

    /// A line with a fish on it that the player is reeling in.
    fn hook(g: &mut Game, id: u32, now: u64) {
        let catch = pup_shared::rules::Catch { species: 5, size_mm: 300, shiny: false };
        let state = LineState::Reeling { reel: Reel::new(1, 0), seed: 1, catch, luck: 0, swing_from: now };
        g.players.get_mut(&id).unwrap().line = Some(Line::new(super::super::LAKE, (700, 500), 1, state, T0));
    }

    fn has(g: &Game, id: u32, row: u8) -> bool {
        g.players[&id].bynames.contains(&row)
    }

    #[test]
    fn the_first_fish_sticks_to_the_name() {
        let (mut g, mut a, mut b) = two();
        assert_eq!(g.players[&a.id].profile(), Profile::default());
        hook(&mut g, a.id, T0);
        g.end_bite(a.id, Some(By::Player { flawless: false }), T0);
        let news = b.read();
        let Some(ServerMsg::Caught { species, size_mm, shiny, .. }) = news.first() else { panic!("{news:?}") };
        assert!(news.iter().any(|m| matches!(m, ServerMsg::Earned { id, what } if *id == a.id && what.row == byname::SMELLS)));
        let Some(ServerMsg::Profile { id, profile }) = news.last() else { panic!("{news:?}") };
        let shown = byname::Shown { species: *species, best_mm: *size_mm, shiny: *shiny };
        assert_eq!((*id, profile.byname, profile.smell), (a.id, byname::SMELLS, Some(*species)));
        assert_eq!(profile.shows, [shown]);
        a.read();
        // It is earned only once, and another one is not put on by itself.
        g.earn(a.id, byname::SMELLS, None, T0);
        g.earn(a.id, byname::WOOF, None, T0);
        assert_eq!(earned(&mut a), [(a.id, byname::WOOF, String::new())]);
        assert_eq!(g.players[&a.id].byname, Some(byname::SMELLS));
    }

    #[test]
    fn everything_comes_back_with_the_code() {
        let mut g = game();
        let (mut a, b) = (join(&mut g, "", "Rex", T0), join(&mut g, "", "Mochi", T0));
        let code = code_of(&mut a);
        hook(&mut g, a.id, T0);
        g.end_bite(a.id, Some(By::Player { flawless: false }), T0);
        g.earn(a.id, byname::BLAMES_LEASH, Some(b.id), T0 + 7);
        let species = g.players[&a.id].smell.unwrap();
        g.handle(a.id, ClientMsg::Wear(byname::BLAMES_LEASH), T0);
        g.handle(a.id, ClientMsg::Says("  ask me\nabout  the shark ".into()), T0);
        g.handle(a.id, ClientMsg::Show(vec![species, species, 999]), T0);
        let before = g.players[&a.id].profile();
        assert_eq!((before.byname, before.says.as_str()), (byname::BLAMES_LEASH, "ask me about the shark"));
        assert_eq!(g.players[&a.id].shows, [species], "only fish from the book, and each of them once");
        g.leave(a.id, T0 + 10);
        g.handle(b.id, ClientMsg::Rename("Bára".into()), T0 + 10);
        let mut a = join(&mut g, &code, "", T0 + 20);
        assert_eq!(g.players[&a.id].profile(), before);
        let news = a.read();
        let ServerMsg::Welcome { bynames, .. } = &news[0] else { panic!("{news:?}") };
        // The friend goes by the new name.
        assert!(bynames.contains(&Earned { row: byname::BLAMES_LEASH, ms: T0 + 7, friend: "Bára".into() }));
    }

    #[test]
    fn nobody_wears_what_they_did_not_earn() {
        let (mut g, mut a, _) = two();
        for row in [byname::KNOWS_ALL, 15, 200] {
            g.handle(a.id, ClientMsg::Wear(row), T0);
        }
        assert_eq!(a.read(), []);
        g.earn(a.id, byname::SMELLS, None, T0);
        g.handle(a.id, ClientMsg::Wear(byname::NONE), T0);
        assert_eq!(g.players[&a.id].profile().byname, byname::NONE);
        // Whoever wants none gets none.
        g.earn(a.id, byname::WOOF, None, T0);
        assert_eq!(g.players[&a.id].profile().byname, byname::NONE);
    }

    #[test]
    fn a_full_book_from_before_counts() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let (code, account) = (code_of(&mut a), g.players[&a.id].account);
        g.leave(a.id, T0);
        for (species, count) in [(3, 2), (7, 9)] {
            g.db.save_catch(account, &LogEntry { species, count, best_mm: 4100, shinies: 1 }, 5).unwrap();
        }
        // As if it had been saved by an older version.
        g.db.forget_smell(account);
        let mut a = join(&mut g, &code, "", T0);
        let s = &g.players[&a.id];
        assert_eq!((s.byname, s.smell), (Some(byname::SMELLS), Some(7)));
        assert!(has(&g, a.id, byname::TOO_LONG) && has(&g, a.id, byname::SHINY));
        assert_eq!(earned(&mut a), [], "nothing is told about what is long over");
    }

    #[test]
    fn a_leash_can_cost_a_fish() {
        let (mut g, a, mut b) = two();
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: LEASH }, T0);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: LEASH, yes: true }, T0);
        b.read();
        // Without a fish on the line nobody is to blame.
        let (ours, theirs) = (a.id, b.id);
        let far = |g: &mut Game| g.players.get_mut(&ours).unwrap().motion.x = g.players[&theirs].motion.x + 130;
        far(&mut g);
        g.tick(T0 + 100);
        assert_eq!(earned(&mut b), []);
        hook(&mut g, b.id, T0 + 200);
        far(&mut g);
        g.tick(T0 + 200);
        assert_eq!(earned(&mut b), [
            (b.id, byname::BLAMES_LEASH, "Biscuit".to_string()),
            (a.id, byname::SORRY_FISH, "Mochi".to_string()),
        ]);
    }

    #[test]
    fn two_can_earn_it_together() {
        let (mut g, a, mut b) = two();
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: DANCE }, T0);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: DANCE, yes: true }, T0);
        assert!(has(&g, a.id, byname::NO_MUSIC) && has(&g, b.id, byname::NO_MUSIC));
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: CAGE }, T0);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: CAGE, yes: true }, T0);
        b.read();
        hook(&mut g, b.id, T0);
        g.end_bite(b.id, Some(By::Pup), T0);
        assert!(!has(&g, b.id, byname::FROM_A_CAGE), "the pup did that alone");
        hook(&mut g, b.id, T0);
        g.end_bite(b.id, Some(By::Player { flawless: false }), T0);
        assert!(earned(&mut b).contains(&(b.id, byname::FROM_A_CAGE, "Biscuit".into())));
    }

    #[test]
    fn with_music_it_is_only_a_dance() {
        let (mut g, a, b) = two();
        let boombox = pup_shared::toys::BOOMBOX;
        g.players.get_mut(&b.id).unwrap().owned.insert((pup_shared::toys::TOY_SLOT, boombox));
        g.handle(b.id, ClientMsg::PutToy(boombox), T0);
        g.handle(b.id, ClientMsg::UseToy { owner: b.id, act: pup_shared::toys::Act::Tape(Some(1)) }, T0);
        g.handle(a.id, ClientMsg::Offer { to: b.id, deed: DANCE }, T0);
        g.handle(b.id, ClientMsg::Answer { from: a.id, deed: DANCE, yes: true }, T0);
        assert!(!has(&g, a.id, byname::NO_MUSIC));
        // Far away it is not heard.
        g.toys.values_mut().for_each(|out| out.toy.x += HEARD as u16 * 2);
        let place = g.players[&a.id].place;
        g.danced(a.id, b.id, place, T0);
        assert!(has(&g, a.id, byname::NO_MUSIC));
    }

    #[test]
    fn woof_needs_somebody_who_hears_it() {
        let mut g = game();
        let a = join(&mut g, "", "Rex", T0);
        g.handle(a.id, ClientMsg::Chat("Woof!".into()), T0);
        assert!(!has(&g, a.id, byname::WOOF));
        join(&mut g, "", "Mochi", T0);
        g.handle(a.id, ClientMsg::Chat("a woof".into()), T0);
        assert!(!has(&g, a.id, byname::WOOF));
        g.handle(a.id, ClientMsg::Chat("Woof!".into()), T0);
        assert!(has(&g, a.id, byname::WOOF));
    }

    #[test]
    fn the_same_fish_twice_and_a_perfect_one() {
        let (mut g, a, _) = two();
        g.landed(a.id, 5, Some(false), T0);
        g.landed(a.id, 6, Some(false), T0);
        g.landed(a.id, 6, None, T0);
        g.landed(a.id, 5, Some(false), T0);
        assert!(!has(&g, a.id, byname::SAME_AGAIN) && !has(&g, a.id, byname::ON_PURPOSE));
        g.landed(a.id, 5, Some(true), T0);
        assert!(has(&g, a.id, byname::SAME_AGAIN) && has(&g, a.id, byname::ON_PURPOSE));
    }

    #[test]
    fn three_misses_let_the_fish_win() {
        let (mut g, mut a, _) = two();
        // A made-up time is no honest miss.
        hook(&mut g, a.id, T0);
        g.handle(a.id, ClientMsg::Tap { t_ms: 1_900 }, T0);
        assert_eq!(earned(&mut a), []);
        hook(&mut g, a.id, T0);
        let mut mine = Reel::new(1, 0);
        let mut now = T0;
        while !has(&g, a.id, byname::LET_IT_WIN) {
            let swing = mine.swing();
            let t = (0..swing.period_ms).max_by_key(|&t| swing.marker(t).abs_diff(swing.centre)).unwrap();
            mine.tap(t);
            now += t as u64;
            g.handle(a.id, ClientMsg::Tap { t_ms: t as u16 }, now);
            assert!(now < T0 + 60_000, "the fish never got away");
        }
    }

    #[test]
    fn five_minutes_can_be_long() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let code = code_of(&mut a);
        g.left_alone(a.id, T0);
        g.is_back(a.id, T0 + LONG_MS - 1);
        g.is_back(a.id, T0 + 2 * LONG_MS);
        assert!(!has(&g, a.id, byname::FIVE_MINUTES));
        // The connection breaks in between.
        g.left_alone(a.id, T0);
        g.leave(a.id, T0 + LONG_MS / 2);
        let a = join(&mut g, &code, "", T0 + LONG_MS / 2 + 1_000);
        g.left_alone(a.id, T0 + LONG_MS / 2 + TICK_MS);
        let at = g.players[&a.id].motion;
        g.handle(a.id, ClientMsg::Move(Motion { x: at.x + 5, ..at }), T0 + LONG_MS);
        assert!(has(&g, a.id, byname::FIVE_MINUTES));
    }

    #[test]
    fn only_the_player_is_back_and_not_the_browser() {
        let mut g = game();
        let a = join(&mut g, "", "Rex", T0);
        let step = |g: &mut Game, now| {
            let at = g.players[&a.id].motion;
            g.handle(a.id, ClientMsg::Move(Motion { x: at.x + 5, ..at }), now);
        };
        g.left_alone(a.id, T0);
        g.led_away(a.id, true);
        step(&mut g, T0 + LONG_MS);
        assert!(!has(&g, a.id, byname::FIVE_MINUTES), "the browser walked back to the water");
        // Whoever pulls the line in by hand is there.
        g.led_away(a.id, false);
        hook(&mut g, a.id, T0);
        g.handle(a.id, ClientMsg::PullIn, T0 + 60_000);
        g.players.get_mut(&a.id).unwrap().notes = Notes { alone_since: Some(T0), ..Notes::default() };
        hook(&mut g, a.id, T0);
        g.handle(a.id, ClientMsg::PullIn, T0 + 60_000);
        step(&mut g, T0 + LONG_MS);
        assert!(!has(&g, a.id, byname::FIVE_MINUTES), "it was there after a minute");
    }

    #[test]
    fn counting_brings_bynames_and_is_kept() {
        let mut g = game();
        let (mut a, mut b) = (join(&mut g, "", "Biscuit", T0), join(&mut g, "", "Mochi", T0));
        let code = code_of(&mut a);
        b.read();
        for n in 0..10 {
            g.count(a.id, byname::TOGETHER, None, T0 + n);
        }
        let row = byname::milestones(&[], &[10, 0, 0, 0]).iter().find(|m| m.1 == 10).unwrap().0;
        assert_eq!(earned(&mut b), [(a.id, row, String::new())]);
        // A shorter song changes nothing.
        g.count(a.id, byname::SONG, Some(7), T0);
        g.count(a.id, byname::SONG, Some(4), T0);
        a.read();
        g.leave(a.id, T0 + 20);
        let mut a = join(&mut g, &code, "", T0 + 30);
        let counts: Vec<_> = a.read().into_iter().filter_map(|m| match m {
            ServerMsg::Tally { row, count } => Some((row, count)),
            _ => None,
        }).collect();
        assert_eq!(counts, [(byname::TOGETHER, 10), (byname::SONG, 7)]);
        assert!(g.players[&a.id].bynames.contains(&row));
    }
}
