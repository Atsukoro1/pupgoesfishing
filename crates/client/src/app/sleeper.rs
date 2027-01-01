//! Scratching the big sleeper by the lake: the way to its ears, and what the
//! server says it does, put into pictures and sounds.

use super::{Actor, App, EMPTY_PAW, facing};
use crate::art_pup::{Act, Arm, Frame};
use crate::art_sleeper::Pose as Shape;
use crate::deeds::Part;
use crate::scene::sleeper::{NapView, jump_at};
use pup_shared::map::Prop;
use pup_shared::proto::{ClientMsg, Dir, Pose};
use pup_shared::sleeper::{AGAIN_MS, BEAT_MS, Does, EARS, LANDS_MS, LOOKS_MS, Nap, spot};

/// The pup goes on for this long after a click or a tap.
const TAP_MS: f64 = 3500.0;
/// One stroke of a paw.
const STROKE_MS: f64 = 260.0;
/// From here the key is enough, in pixels.
const KEY_REACH: f32 = 72.0;
/// What a thump sets going is over after this time.
const SETTLES_MS: f64 = 3200.0;
/// So often its voice is heard.
const RUMBLES_MS: f64 = BEAT_MS as f64 * 4.0;

/// The player's own paw at an ear.
struct Scratch {
    ear: usize,
    until: f64,
    told: f64,
}

/// What the sleeper feels and does.
#[derive(Default)]
pub(super) struct Sleeper {
    /// The pup at each ear, and since when.
    paws: [(u32, f64); 2],
    nap: Nap,
    /// When it began with what it does, by the page's time.
    since: f64,
    /// Thumps that still have something in motion: when the paw came down, and
    /// a number that is the same for everybody.
    thumps: Vec<(f64, i32)>,
    /// How many of them have landed since `since`, and how often it rumbled.
    landed: i64,
    rumbled: i64,
    /// Strokes that were heard already.
    strokes: i64,
    glad: Option<f64>,
    mine: Option<Scratch>,
    /// The key, button or finger that scratches is held.
    pub held: bool,
}

/// Where the eye looks while it is open, and how far it is open.
fn eye(age: f64) -> (u8, u8) {
    const PLAY: [(f64, u8, u8); 16] = [
        (320.0, 1, 1), (620.0, 2, 1), (1000.0, 3, 1),
        // At the one beside its head, and at the one on its shoulder.
        (3000.0, 3, 0), (3120.0, 2, 0), (3240.0, 1, 1), (3360.0, 2, 1), (3700.0, 3, 1),
        (5600.0, 3, 2),
        // It means well: a slow blink.
        (5780.0, 2, 2), (6100.0, 1, 1), (6280.0, 2, 1), (7000.0, 3, 1),
        (7350.0, 2, 1), (7750.0, 1, 1), (LOOKS_MS as f64, 0, 1),
    ];
    PLAY.iter().find(|p| age < p.0).map_or((0, 1), |p| (p.1, p.2))
}

impl App {
    /// The server says what the sleeper does now.
    pub(super) fn on_nap(&mut self, nap: Nap) {
        let (now, me) = (self.now, self.me);
        // By the page's time from here on, so that a clock that is wrong does
        // no harm for long.
        let age = self.server_ms().saturating_sub(nap.since).min(20_000) as f64;
        let s = &mut self.sleeper;
        for (ear, &id) in nap.paws.iter().enumerate() {
            let mine = s.mine.as_ref().is_some_and(|m| m.ear == ear);
            // News about the own paw come a little late, when it begins and
            // when it is gone.
            let id = if Some(id) == me && !mine { EMPTY_PAW } else { id };
            if id == EMPTY_PAW && mine || id == s.paws[ear].0 {
                continue;
            }
            if mine && Some(id) != me {
                s.mine = None;
            }
            s.paws[ear] = (id, now);
        }
        let before = std::mem::replace(&mut s.nap, nap);
        if (before.does, before.since) == (nap.does, nap.since) {
            return;
        }
        s.since = now - age;
        s.landed = s.beats(now);
        s.rumbled = -1;
        if nap.does == Does::Glad {
            s.glad = Some(s.since);
        }
        let news = match nap.does {
            _ if age > 1500.0 => return,
            Does::Looks => "eye",
            Does::Glad => "glad",
            Does::Sighs => "sigh",
            _ => return,
        };
        self.hear_sleeper(news, None);
    }

    /// A sound from the sleeper, or from somewhere else that it has to do with.
    fn hear_sleeper(&mut self, what: &str, at: Option<(i32, i32)>) {
        let Some((x, y)) = at.or(self.scene.place.sleeper) else { return };
        self.event("sleeper", &format!("\"what\":\"{what}\",\"x\":{x},\"y\":{y}"));
    }

    // --- the own paw ---------------------------------------------------------

    fn is_free(&self, ear: usize) -> bool {
        [Some(EMPTY_PAW), self.me].contains(&Some(self.sleeper.paws[ear].0))
    }

    /// The ear that nobody else has a paw at, and that is closest to `x`.
    fn free_ear(&self, x: i32) -> Option<usize> {
        let at = self.scene.place.sleeper?;
        // The head lies between the two.
        let middle = at.0 + (EARS[0].0 + EARS[1].0) / 2;
        let ears = if x < middle { [0, 1] } else { [1, 0] };
        ears.into_iter().find(|ear| self.is_free(*ear))
    }

    /// The ear that a click at a point of the world scratches, if any.
    pub(super) fn ear_at(&self, point: (i32, i32)) -> Option<usize> {
        let at = self.scene.place.sleeper?;
        let me = self.mine()?;
        let seen = self.scene.place.at(&self.scene.sprites, point).find(|it| it.kind() != Some(Prop::Tuft))?;
        if seen.kind() != Some(Prop::Sleeper) {
            return None;
        }
        // Whoever walks behind it sees through it, and points at the ground
        // there. The head can still be meant.
        let (dx, dy) = (me.x as i32 - at.0, me.y as i32 - at.1);
        let behind = dx.abs() < 84 && (-104..-4).contains(&dy) && self.perch_of(me).is_none();
        let head = (-74..-10).contains(&(point.0 - at.0)) && point.1 > at.1 - 72;
        if behind && !head {
            return None;
        }
        self.free_ear(point.0)
    }

    /// Whether no ear is in reach without a walk.
    pub(super) fn sleeper_far(&self) -> bool {
        self.mine().is_none_or(|a| self.perch_of(a).is_none())
    }

    /// A click on the sleeper while the paw is at its ear just goes on.
    pub(super) fn scratches_on(&mut self, point: (i32, i32)) -> bool {
        let Some(mine) = self.sleeper.mine.as_ref().map(|m| m.ear) else { return false };
        let Some(ear) = self.ear_at(point).filter(|_| self.pup_at(point).is_none()) else { return false };
        // Unless it is right on the other ear.
        if ear != mine && self.scene.place.sleeper.is_some_and(|at| point.0 < at.0 - 10 && point.1 < at.1 - 42) {
            return false;
        }
        let until = self.now + TAP_MS;
        self.sleeper.mine.iter_mut().for_each(|m| m.until = until);
        true
    }

    pub fn press(&mut self, down: bool) {
        self.sleeper.held = down;
    }

    /// The key scratches if an ear is closer than any other pup.
    pub fn scratch(&mut self) -> bool {
        if let Some(m) = &mut self.sleeper.mine {
            m.until = self.now + TAP_MS;
            return true;
        }
        let (Some(at), Some(me)) = (self.scene.place.sleeper, self.mine().filter(|_| !self.in_boat())) else { return false };
        let from = (me.x as i32, me.y as i32);
        let far = |(x, y): (i32, i32)| self.far_from(x as f32, y as f32);
        let near = (0..2).filter(|ear| self.is_free(*ear) && far(spot(at, *ear)) < KEY_REACH);
        let Some(ear) = near.min_by_key(|ear| far(spot(at, *ear)) as i32) else { return false };
        // The friend who scratches already is why one comes.
        let other = self.neighbour().filter(|id| self.sleeper.paws.iter().all(|p| p.0 != *id));
        let other = other.and_then(|id| self.actors.get(&id)).map_or(f32::MAX, |a| self.far_from(a.x, a.y));
        if other < far(spot(at, ear)) || self.playing() || self.building.is_on() || self.passage.is_some() {
            return false;
        }
        self.stop_plans();
        self.go_to_ear(from, ear);
        true
    }

    pub(super) fn go_to_ear(&mut self, from: (i32, i32), ear: usize) {
        let Some(at) = self.scene.place.sleeper else { return };
        let to = spot(at, ear);
        if (from.0 - to.0).abs() + (from.1 - to.1).abs() < 3 {
            return self.begin_scratch(ear);
        }
        if self.walk_right_to(from, to) {
            self.scratch_after = Some(ear);
            self.mark = Some((to, self.now));
            self.straighten(from);
        }
    }

    /// The pup has arrived at an ear.
    pub(super) fn begin_scratch(&mut self, ear: usize) {
        let (now, Some(id)) = (self.now, self.me) else { return };
        let (Some(at), Some(a)) = (self.scene.place.sleeper, self.actors.get_mut(&id)) else { return };
        let to = spot(at, ear);
        if (a.x - to.0 as f32).abs() + (a.y - to.1 as f32).abs() > 5.0 {
            return;
        }
        if ![EMPTY_PAW, id].contains(&self.sleeper.paws[ear].0) {
            // Somebody was faster, but there are two ears.
            let from = (a.x as i32, a.y as i32);
            return match self.free_ear(to.0) {
                Some(other) => self.go_to_ear(from, other),
                None => {}
            };
        }
        a.player.motion.pose = Pose::Stand;
        a.player.motion.dir = facing(-(EARS[ear].0 + 40) as f32, 0.0);
        self.send_motion();
        self.sleeper.mine = Some(Scratch { ear, until: now + TAP_MS, told: f64::MIN });
        self.sleeper.paws[ear] = (id, now);
    }

    pub(super) fn end_scratch(&mut self) {
        if let Some(m) = self.sleeper.mine.take() {
            self.sleeper.paws[m.ear] = (EMPTY_PAW, self.now);
        }
    }

    /// The camera looks at the whole head while two pups scratch it, or a narrow
    /// screen would not show them both. Whoever is alone sees the leg as well.
    pub(super) fn head_from(&self, a: &Actor) -> Option<(f32, f32)> {
        let at = self.scene.place.sleeper.filter(|_| self.sleeper.mine.is_some())?;
        let alone = self.sleeper.paws.iter().any(|p| p.0 == EMPTY_PAW);
        let middle = if alone { -20 } else { (EARS[0].0 + EARS[1].0) / 2 };
        Some(((at.0 + middle) as f32 - a.x, 0.0))
    }

    /// The paw goes on for as long as it is held down, and for a while after a
    /// tap. The server hears of it again and again.
    pub(super) fn go_on_with_scratch(&mut self) {
        let now = self.now;
        let stands = self.mine().is_some_and(|a| a.player.motion.pose == Pose::Stand);
        let Some(m) = &mut self.sleeper.mine else { return };
        if self.sleeper.held {
            m.until = m.until.max(now + 1.0);
        }
        if now >= m.until || !stands {
            return self.end_scratch();
        }
        if now - m.told >= AGAIN_MS as f64 {
            m.told = now;
            let ear = m.ear as u8;
            self.tell_server(ClientMsg::Scratch { ear });
        }
    }

    // --- every frame ---------------------------------------------------------

    /// Hears what happens around the sleeper, and keeps what is in motion.
    pub(super) fn watch_sleeper(&mut self) {
        let now = self.now;
        let s = &mut self.sleeper;
        s.thumps.retain(|(at, _)| now - at < SETTLES_MS);
        s.glad = s.glad.filter(|at| now - at < 6000.0);
        let mut heard = Vec::new();
        let beats = s.beats(now);
        if beats > s.landed {
            s.landed = beats;
            let at = s.since + ((beats - 1) * BEAT_MS as i64 + LANDS_MS as i64) as f64;
            let n = (s.nap.since / 100 % 9973) as i32 + beats as i32;
            s.thumps.push((at, n));
            heard.push(("thump", None));
            heard.extend(jump_at(&self.scene.place.waters, n).map(|at| ("jump", Some(at))));
        }
        let rumbles = ((now - s.since) / RUMBLES_MS) as i64;
        if matches!(s.nap.does, Does::Thumps | Does::Looks) && rumbles > s.rumbled && now - s.since < LOOKS_MS as f64 * 2.0 {
            s.rumbled = rumbles;
            heard.push(("rumble", None));
        }
        let strokes = (now / (STROKE_MS * 2.0)) as i64;
        if strokes != s.strokes {
            s.strokes = strokes;
            if s.nap.does != Does::Looks && s.paws.iter().any(|p| p.0 != EMPTY_PAW) {
                heard.push(("scratch", None));
            }
        }
        heard.into_iter().for_each(|(what, at)| self.hear_sleeper(what, at));
    }

    pub(super) fn nap_view(&self) -> NapView {
        let (s, now) = (&self.sleeper, self.now);
        let age = now - s.since;
        let does = s.nap.does;
        let ears = s.paws.map(|(id, since)| {
            let age = (now - since).max(0.0);
            match (id, does) {
                (EMPTY_PAW, _) => 0,
                (_, Does::Looks) => 1,
                (_, Does::Thumps) => 1 + (age / STROKE_MS) as u8 % 2,
                // It only twitches, as at a fly.
                _ => [3, 1, 3, 1].get((age % 1800.0 / 110.0) as usize).copied().unwrap_or(0),
            }
        });
        let beat = age % BEAT_MS as f64;
        let paw = match beat {
            _ if does != Does::Thumps => 0,
            _ if beat < 120.0 || beat >= LANDS_MS as f64 => 0,
            _ if beat < 220.0 => 1,
            _ if beat < 380.0 => 2,
            _ => 1,
        };
        let (lid, gaze) = if does == Does::Looks { eye(age) } else { (0, 1) };
        NapView {
            shape: Shape { ears, paw, lid, gaze: if lid == 0 { 0 } else { gaze } },
            thumps: s.thumps.iter().map(|(at, n)| ((now - at) as i32, *n)).collect(),
            glad: s.glad.map(|at| (now - at) as i32),
            awake: does == Does::Looks,
        }
    }

    /// A pup that scratches, and the row it stands on for that: in front of the
    /// sleeper, or its paw could not be seen.
    pub(super) fn scratch_part(&self, id: u32) -> Option<(Part, i32)> {
        let s = &self.sleeper;
        let ear = s.paws.iter().position(|p| p.0 == id)?;
        let a = self.actors.get(&id)?;
        let front = self.perch_of(a)?;
        let age = (self.now - s.paws[ear].1).max(0.0);
        let up = (age / STROKE_MS) as i32 % 2 == 0;
        let looked_at = s.nap.does == Does::Looks;
        let act = Act {
            arm: Arm::Scratch(up && !looked_at),
            eyes_shut: !looked_at && (age / 1900.0) as i32 % 2 == 1,
            blush: looked_at || s.nap.does == Does::Thumps,
            ..Act::default()
        };
        // It takes a hop to get up there.
        let (lasts, high) = if ear == 1 { (280.0, 9.0) } else { (200.0, 3.0) };
        let t = (age / lasts).min(1.0);
        Some((
            Part {
                dir: if ear == 0 { Dir::Right } else { Dir::Left },
                frame: Frame::Act(act),
                shift: 0,
                lift: (4.0 * high * t * (1.0 - t)) as i32,
                wag: self.now as u64 / 170 % 2 == 0,
            },
            front,
        ))
    }

    /// The row of a pup that stands at an ear: it is seen in front of the
    /// sleeper, whether it scratches or not, with room for bars in between.
    pub(super) fn perch_of(&self, a: &Actor) -> Option<i32> {
        let at = self.scene.place.sleeper?;
        let m = a.player.motion;
        let near = |ear: &usize| {
            let (x, y) = spot(at, *ear);
            (a.x - x as f32).abs() + (a.y - y as f32).abs() < 3.0 && (a.x - m.x as f32).abs() + (a.y - m.y as f32).abs() < 1.5
        };
        (0..2).find(near).filter(|_| m.pose != Pose::Walk).map(|_| at.1 + 2)
    }
}

impl Sleeper {
    /// How often the paw has come down since it began to thump.
    fn beats(&self, now: f64) -> i64 {
        if self.nap.does != Does::Thumps {
            return 0;
        }
        ((now - self.since - LANDS_MS as f64) / BEAT_MS as f64).floor() as i64 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{drain, joined};
    use super::super::*;
    use super::*;
    use pup_shared::sleeper::{GOOD_MS, in_reach};

    /// The player stands on the path beside the head of the sleeper.
    fn beside() -> (App, (i32, i32)) {
        let mut app = joined();
        let at = app.scene.place.sleeper.expect("no sleeper");
        put(&mut app, 7, (at.0 - 40, at.1 + 16));
        pass(&mut app, 1_000.0);
        drain(&mut app);
        (app, at)
    }

    fn put(app: &mut App, id: u32, (x, y): (i32, i32)) {
        let a = app.actors.get_mut(&id).unwrap();
        (a.x, a.y) = (x as f32, y as f32);
        (a.player.motion.x, a.player.motion.y) = (x as u16, y as u16);
    }

    /// Clicks a point of the world.
    fn click(app: &mut App, (x, y): (i32, i32)) {
        app.frame(app.now);
        let (left, top) = app.corner();
        app.click((x - left as i32) as f32, (y - top as i32) as f32);
    }

    /// Lets time pass, and returns the scratches that were sent.
    fn pass(app: &mut App, ms: f64) -> Vec<u8> {
        let end = app.now + ms;
        while app.now < end {
            app.frame(app.now + 20.0);
        }
        let ears = drain(app).0.into_iter().filter_map(|m| if let ClientMsg::Scratch { ear } = m { Some(ear) } else { None });
        ears.collect()
    }

    fn nap(app: &mut App, paws: [u32; 2], does: Does) {
        let since = 1_000_000 + app.now as u64;
        app.on_server(&ServerMsg::Sleeper(Nap { paws, does, since }).encode(), app.now);
    }

    fn here(app: &App) -> (i32, i32) {
        let m = app.mine().unwrap().player.motion;
        (m.x as i32, m.y as i32)
    }

    #[test]
    fn a_click_on_the_head_leads_to_an_ear() {
        for (ear, aim) in [(0, (-58, -40)), (1, (20, -40))] {
            let (mut app, at) = beside();
            click(&mut app, (at.0 + aim.0, at.1 + aim.1));
            assert_eq!(app.scratch_after, Some(ear));
            let sent = pass(&mut app, 9_000.0);
            assert!(in_reach(at, ear, here(&app)), "ear {ear}: {:?}", here(&app));
            // For as long as a tap is good for, and not without end.
            assert!((8..=10).contains(&sent.len()) && sent.iter().all(|e| *e as usize == ear), "{sent:?}");
            assert!(app.scratch_part(7).is_none());
        }
    }

    #[test]
    fn a_step_away_is_close_enough_to_begin() {
        let (mut app, at) = beside();
        for ear in 0..2 {
            let to = spot(at, ear);
            for (dx, dy) in (-12..=12).step_by(3).flat_map(|dx| (-12..=12).step_by(3).map(move |dy| (dx, dy))) {
                let from = (to.0 + dx, to.1 + dy);
                if !app.clear_way(from, from) || !app.clear_way(from, to) {
                    continue;
                }
                put(&mut app, 7, from);
                assert!(app.scratch(), "{from:?}");
                pass(&mut app, 900.0);
                assert!(app.sleeper.mine.is_some(), "ear {ear}, {dx} {dy}: {:?}", here(&app));
                app.stop_plans();
            }
        }
    }

    #[test]
    fn a_held_key_goes_on_until_it_is_let_go() {
        let (mut app, _) = beside();
        assert!(app.scratch());
        app.press(true);
        assert!(pass(&mut app, 12_000.0).len() > 20);
        let (part, front) = app.part_of(7).expect("no scratching pup");
        assert!(part.dir == Dir::Right && front > app.scene.place.sleeper.unwrap().1);
        app.press(false);
        pass(&mut app, 200.0);
        assert!(app.part_of(7).is_none());
        // Steps end it at once.
        assert!(app.scratch());
        pass(&mut app, 500.0);
        app.set_keys(2);
        assert!(app.part_of(7).is_none());
        // From far away the key is for the pups.
        let spawn = app.scene.place.map.spawn;
        put(&mut app, 7, spawn);
        assert!(!app.scratch());
    }

    #[test]
    fn an_ear_that_is_taken_is_left_to_the_other() {
        let (mut app, at) = beside();
        put(&mut app, 8, spot(at, 0));
        nap(&mut app, [8, 0], Does::Thumps);
        click(&mut app, (at.0 - 58, at.1 - 40));
        assert_eq!(app.scratch_after, Some(1));
        app.stop_plans();
        // The friend is closer than the ear, and still the key is for the ear.
        put(&mut app, 8, (at.0 - 42, at.1 + 10));
        assert!(app.scratch() && app.scratch_after == Some(1));
        app.stop_plans();
        nap(&mut app, [0, 0], Does::Sleeps);
        assert!(!app.scratch());
        nap(&mut app, [8, 9], Does::Thumps);
        // Nobody is sent away by a click: the pup just walks.
        click(&mut app, (at.0 + 20, at.1 - 40));
        assert_eq!(app.scratch_after, None);
    }

    #[test]
    fn everybody_sees_and_hears_it() {
        let (mut app, at) = beside();
        put(&mut app, 8, spot(at, 0));
        nap(&mut app, [8, 0], Does::Thumps);
        let mut heard = String::new();
        for _ in 0..200 {
            app.frame(app.now + 20.0);
            heard += &drain(&mut app).1.concat();
        }
        for what in ["scratch", "rumble", "thump", "jump"] {
            assert!(heard.contains(&format!("\"what\":\"{what}\"")), "no {what}");
        }
        assert!(app.part_of(8).is_some() && app.nap_view().thumps.len() > 4);
        nap(&mut app, [8, 0], Does::Looks);
        assert!(app.nap_view().awake);
        // It looks at both, and the eye is shut again in time.
        let mut seen = Vec::new();
        for age in (0..LOOKS_MS).step_by(50) {
            seen.push(eye(age as f64));
        }
        assert!(seen.contains(&(3, 0)) && seen.contains(&(3, 2)) && seen.last().unwrap().0 == 0);
        assert!(drain(&mut app).1.iter().any(|e| e.contains("eye")));
    }

    /// A leash and a cage are seen before the sleeper, with the pup in them.
    #[test]
    fn whoever_is_held_scratches_too() {
        let (mut app, at) = beside();
        put(&mut app, 7, spot(at, 1));
        put(&mut app, 8, (at.0 - 4, at.1 - 56));
        for kind in [LEASH, CAGE] {
            app.on_server(&ServerMsg::Held { id: 7, by: 8, kind, new: false }.encode(), app.now);
            assert!(app.scratch());
            assert!(!pass(&mut app, 1_000.0).is_empty());
            let view = app.hold_views().pop().unwrap();
            let pup = app.part_of(7).unwrap().1;
            assert!(view.front > pup && (kind == LEASH || view.back < pup && view.back > at.1), "{kind}");
            app.stop_plans();
        }
        // Out of a cage nobody gets to the other ear.
        put(&mut app, 7, (at.0 - 40, at.1 + 16));
        assert!(!app.scratch() || pass(&mut app, 6_000.0).is_empty());
    }

    #[test]
    fn nothing_is_left_of_it_elsewhere() {
        let (mut app, _) = beside();
        app.scratch();
        pass(&mut app, 4_000.0);
        nap(&mut app, [7, 0], Does::Thumps);
        app.disconnected();
        let view = app.nap_view();
        assert!(view.shape == Shape::default() && view.thumps.is_empty() && !view.awake);
        // Long after a scratch nothing moves, whatever was heard last.
        let (mut app, _) = beside();
        nap(&mut app, [0, 0], Does::Looks);
        pass(&mut app, (LOOKS_MS + GOOD_MS) as f64);
        assert_eq!(app.nap_view().shape, Shape::default());
    }
}
