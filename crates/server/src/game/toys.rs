//! Toys that are out in the world: taking them out, playing with them, and the
//! balls that roll about.

use super::Game;
use pup_shared::map::Map;
use pup_shared::proto::{Dir, Motion, Pose, ServerMsg};
use pup_shared::room::of_place;
use pup_shared::toys::{Act, EMPTY, JUKEBOX, Outcome, Placed, State, TOY_SLOT};

/// No two toys lie closer together than this.
const APART: i32 = 30;
const KICK: f32 = 15.0;
/// How much of its speed a ball keeps from one tick to the next.
const ROLL: f32 = 0.86;
/// A pup this close to a ball kicks it by walking.
const TOUCHING: f32 = 11.0;

/// A toy, and how fast it rolls in pixels per tick.
pub struct Out {
    pub toy: Placed,
    /// The place where it is, as in `Session`.
    pub place: u32,
    pub(super) speed: (f32, f32),
    /// The exact place of a ball, which moves by parts of a pixel, and of
    /// whatever somebody carries.
    pub(super) at: (f32, f32),
    pub(super) game: super::play::Timing,
}

impl Out {
    fn kick(&mut self, from: Motion, strength: f32) {
        let (dx, dy) = (self.at.0 - from.x as f32, self.at.1 - from.y as f32);
        let far = (dx * dx + dy * dy).sqrt();
        let (ux, uy) = if far < 1.0 { ahead(from.dir) } else { (dx / far, dy / far) };
        self.speed = (ux * strength, uy * strength);
    }

    /// Rolls on and bounces off whatever a pup could not walk through.
    pub(super) fn roll(&mut self, map: &Map) {
        let steps = (self.speed.0.abs().max(self.speed.1.abs()) / 3.0).ceil().max(1.0);
        for _ in 0..steps as i32 {
            let (dx, dy) = (self.speed.0 / steps, self.speed.1 / steps);
            let free = |x: f32, y: f32| map.walkable(x.round() as i32, y.round() as i32);
            if free(self.at.0 + dx, self.at.1) {
                self.at.0 += dx;
            } else {
                self.speed.0 *= -0.7;
            }
            if free(self.at.0, self.at.1 + dy) {
                self.at.1 += dy;
            } else {
                self.speed.1 *= -0.7;
            }
        }
        self.speed = (self.speed.0 * ROLL, self.speed.1 * ROLL);
        if self.speed.0.hypot(self.speed.1) < 0.4 {
            self.speed = (0.0, 0.0);
        }
        (self.toy.x, self.toy.y) = (self.at.0.round() as u16, self.at.1.round() as u16);
    }
}

pub(super) fn ahead(dir: Dir) -> (f32, f32) {
    match dir {
        Dir::Up => (0.0, -1.0),
        Dir::Down => (0.0, 1.0),
        Dir::Left => (-1.0, 0.0),
        Dir::Right => (1.0, 0.0),
    }
}

/// A free spot for a toy near a pup, best next to it.
fn spot(map: &Map, others: &[&Placed], owner: u32, me: Motion, state: State) -> Option<Placed> {
    // Above or below a pup one of the two would hide the other.
    let first = match me.dir {
        Dir::Left => (-24.0, 1.0),
        Dir::Right => (24.0, 1.0),
        Dir::Up => (24.0, -6.0),
        Dir::Down => (24.0, 7.0),
    };
    let around = (0..24).map(|n| {
        let angle = n as f32 * std::f32::consts::FRAC_PI_4;
        let far = 22.0 + (n / 8 * 10) as f32;
        (angle.cos() * far, angle.sin() * far * 0.8)
    });
    let table = matches!(state, State::Table(_));
    let mut toy = Placed { owner, x: 0, y: 0, state };
    std::iter::once(first).chain(around).find_map(|(dx, dy)| {
        let (x, y) = (me.x as i32 + dx as i32, me.y as i32 + dy as i32);
        let clear = |(x, y)| map.walkable(x, y);
        let crowded = others.iter().any(|o| {
            o.owner != owner && (o.x as i32 - x).abs() < APART && (o.y as i32 - y).abs() < APART * 2 / 3
        });
        if crowded || !clear((x, y)) {
            return None;
        }
        (toy.x, toy.y) = (x as u16, y as u16);
        // With some room around each seat, so that a pup gets there.
        let roomy = |(x, y): (i32, i32)| [(0, 0), (-5, 0), (5, 0), (0, -5), (0, 5)].iter().all(|d| clear((x + d.0, y + d.1)));
        let seats = !table || (roomy(toy.seat(0)) && roomy(toy.seat(1)));
        seats.then(|| toy.clone())
    })
}

impl Game {
    pub(super) fn show_toy(&mut self, owner: u32) {
        if let Some(out) = self.toys.get(&owner) {
            let (place, msg) = (out.place, ServerMsg::Toy(out.toy.clone()));
            self.tell(place, &msg);
        }
    }

    pub(super) fn on_put_toy(&mut self, id: u32, kind: u8, now: u64) {
        // The floor of a shop is for paws.
        let Some(s) = self.players.get(&id).filter(|s| of_place(s.place).is_none()) else { return };
        let Some(mut state) = State::new(kind) else { return };
        // A stick is taken out with the mouth.
        if let State::Stick { by, .. } = &mut state {
            *by = id;
        }
        if !s.owned.contains(&(TOY_SLOT, kind)) {
            return;
        }
        let place = s.place;
        if self.boat_of(id).is_some() {
            return self.notice(id, "There is no room for it in a boat.");
        }
        match spot(self.places.map(place), &self.toys_in(place), id, s.motion, state) {
            Some(toy) => {
                let at = (toy.x as f32, toy.y as f32);
                self.toys.insert(id, Out { toy, place, speed: (0.0, 0.0), at, game: Default::default() });
                self.show_toy(id);
                if kind == JUKEBOX {
                    self.open_room(id, now);
                } else {
                    self.close_room(id);
                }
            }
            None => self.notice(id, "There is no room for it here. Try a more open place."),
        }
    }

    pub(super) fn pack_toy(&mut self, owner: u32) {
        if let Some(out) = self.toys.remove(&owner) {
            self.tell(out.place, &ServerMsg::ToyGone(owner));
        }
    }

    pub(super) fn on_use_toy(&mut self, id: u32, owner: u32, act: Act, now: u64) {
        let Some(s) = self.players.get(&id) else { return };
        let me = s.motion;
        if self.boat_of(id).is_some() {
            return;
        }
        // Toys in other places are out of reach, whatever the browser says.
        let Some(out) = self.toys.get(&owner).filter(|out| out.place == s.place) else { return };
        let near = out.toy.near((me.x as i32, me.y as i32)) || out.toy.state.holder() == Some(id);
        if !near && act != Act::Rise {
            return self.notice(id, "Go a little closer first.");
        }
        if let Act::Sit(_) = act {
            self.rise(id);
        }
        let Some(out) = self.toys.get_mut(&owner) else { return };
        let changed = match (&mut out.toy.state, act) {
            (State::Dice { faces, rolls, by }, Act::Touch) => {
                *faces = [0; 2].map(|_| self.rng.range(1, 6) as u8);
                *rolls = rolls.wrapping_add(1);
                *by = id;
                true
            }
            (State::Ball, Act::Touch) => {
                out.kick(me, KICK * 1.5);
                false
            }
            (State::Boombox { tape }, Act::Tape(next)) => std::mem::replace(tape, next) != next,
            (State::Table(t), Act::Sit(seat)) if t.seats[seat as usize] == EMPTY => {
                t.seats[seat as usize] = id;
                true
            }
            (State::Table(t), Act::Play(a, b, c)) => t.play(id, (a, b, c)),
            (State::Table(t), Act::Restart) => {
                let seat = t.seat_of(id);
                let alone = seat.is_some_and(|s| t.seats[1 - s as usize] == EMPTY);
                let may = seat.is_some() && (alone || t.outcome.is_some());
                if may {
                    t.restart();
                }
                may
            }
            (State::Table(t), Act::GiveUp) => {
                let seat = t.seat_of(id).filter(|_| t.outcome.is_none() && t.board.started());
                t.outcome = seat.map(|s| Outcome::Won(1 - s)).or(t.outcome);
                seat.is_some()
            }
            (State::Table(_), Act::Rise) => return self.rise(id),
            (State::Bubbles { on }, Act::Touch) => {
                *on = !*on;
                true
            }
            (State::Jukebox { .. }, Act::Touch) => return self.take_headphones(id, owner),
            (State::Stick { .. }, Act::Touch) => out.touch_stick(id, me, now),
            (State::Firefly { .. }, Act::Touch) => out.open_jar(&mut self.rng, now),
            (State::Song(_), Act::Touch) => out.sing(None, id, &mut self.rng, now),
            (State::Song(_), Act::Play(note, ..)) => out.sing(Some(note), id, &mut self.rng, now),
            _ => false,
        };
        let sung = match &out.toy.state {
            State::Song(song) if changed => song.sung(),
            _ => None,
        };
        if changed {
            self.show_toy(owner);
        }
        if sung.is_some() {
            self.count(id, pup_shared::byname::SONG, sung, now);
        }
    }

    /// Takes a player away from every board.
    pub(super) fn rise(&mut self, id: u32) {
        let mut left = Vec::new();
        for (owner, out) in &mut self.toys {
            let State::Table(t) = &mut out.toy.state else { continue };
            let Some(seat) = t.seat_of(id) else { continue };
            t.seats[seat as usize] = EMPTY;
            // Whoever comes next finds the board set up.
            if t.seats == [EMPTY; 2] {
                t.restart();
            }
            left.push(*owner);
        }
        left.into_iter().for_each(|owner| self.show_toy(owner));
    }

    /// Leaving the board means leaving the game.
    pub(super) fn walked(&mut self, id: u32, to: Motion) {
        let at = (to.x as i32, to.y as i32);
        let away = self.toys.values().any(|out| {
            matches!(&out.toy.state, State::Table(t) if t.seat_of(id).is_some()) && !out.toy.near(at)
        });
        if away {
            self.rise(id);
        }
    }

    pub(super) fn tick_toys(&mut self) {
        let mut moved = Vec::new();
        for (owner, out) in &mut self.toys {
            if out.toy.state != State::Ball {
                continue;
            }
            let here = self.players.values().filter(|s| s.place == out.place);
            let kicker = here.map(|s| s.motion).find(|m| {
                m.pose == Pose::Walk
                    && (out.at.0 - m.x as f32).hypot(out.at.1 - m.y as f32) < TOUCHING
            });
            if let Some(m) = kicker {
                out.kick(m, KICK);
            }
            if out.speed != (0.0, 0.0) {
                out.roll(self.places.map(out.place));
                moved.push(*owner);
            }
        }
        moved.into_iter().for_each(|owner| self.show_toy(owner));
    }

    pub(super) fn toys_in(&self, place: u32) -> Vec<&Placed> {
        self.toys.values().filter(|out| out.place == place).map(|out| &out.toy).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{T0, game, join, last_toy};
    use super::*;
    use pup_shared::proto::ClientMsg;
    use pup_shared::toys::{BALL, BOOMBOX, CHESS, DICE, TAPES, TOYS};

    fn give(g: &mut Game, id: u32) {
        let owned = &mut g.players.get_mut(&id).unwrap().owned;
        owned.extend((0..TOYS.len() as u8).map(|kind| (TOY_SLOT, kind)));
    }

    fn stand(g: &mut Game, id: u32, (x, y): (i32, i32)) {
        g.players.get_mut(&id).unwrap().motion = Motion { x: x as u16, y: y as u16, ..Motion::default() };
    }

    #[test]
    fn toys_must_be_bought_and_one_is_out_at_a_time() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        c.read();
        g.handle(c.id, ClientMsg::PutToy(DICE), T0);
        assert!(g.toys.is_empty(), "not bought yet");

        g.players.get_mut(&c.id).unwrap().coins = 100;
        g.handle(c.id, ClientMsg::Buy { slot: TOY_SLOT, row: DICE }, T0);
        assert_eq!(g.players[&c.id].coins, 100 - TOYS[DICE as usize].price);
        g.handle(c.id, ClientMsg::PutToy(DICE), T0);
        assert_eq!(g.toys.len(), 1);

        give(&mut g, c.id);
        g.handle(c.id, ClientMsg::PutToy(BOOMBOX), T0);
        assert_eq!(g.toys.len(), 1);
        assert_eq!(last_toy(&mut c).state.kind(), BOOMBOX);
        // Somebody who comes later sees it too, and it goes with its owner.
        let mut late = join(&mut g, "", "Bára", T0);
        assert_eq!(last_toy(&mut late).owner, c.id);
        g.leave(c.id, T0);
        assert!(late.read().contains(&ServerMsg::ToyGone(c.id)));
        assert!(g.toys.is_empty());
    }

    #[test]
    fn everybody_near_can_change_the_tape_and_roll() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let b = join(&mut g, "", "Bára", T0);
        give(&mut g, a.id);
        let spawn = g.places.lake.spawn;
        stand(&mut g, a.id, spawn);
        g.handle(a.id, ClientMsg::PutToy(BOOMBOX), T0);
        let toy = last_toy(&mut a);
        stand(&mut g, b.id, (toy.x as i32, toy.y as i32 + 10));
        let off = Act::Tape(None);
        g.handle(b.id, ClientMsg::UseToy { owner: a.id, act: off }, T0);
        assert_eq!(last_toy(&mut a).state, State::Boombox { tape: None });
        let tape = Some(TAPES.len() as u8 - 1);
        g.handle(b.id, ClientMsg::UseToy { owner: a.id, act: Act::Tape(tape) }, T0);
        assert_eq!(last_toy(&mut a).state, State::Boombox { tape });

        g.handle(a.id, ClientMsg::PutToy(DICE), T0);
        let mut sums = std::collections::HashSet::new();
        for n in 0..200 {
            g.handle(a.id, ClientMsg::UseToy { owner: a.id, act: Act::Touch }, T0 + n * 1000);
            let State::Dice { faces, by, .. } = last_toy(&mut a).state else { panic!() };
            assert_eq!(by, a.id);
            sums.insert(faces[0] + faces[1]);
        }
        assert_eq!(sums.len(), 11);
        // From far away nothing happens.
        stand(&mut g, b.id, (spawn.0, spawn.1 - 90));
        g.handle(b.id, ClientMsg::UseToy { owner: a.id, act: Act::Touch }, T0 + 300_000);
        assert!(!a.read().iter().any(|m| matches!(m, ServerMsg::Toy(_))));
    }

    #[test]
    fn two_pups_play_chess_and_a_third_cannot_interfere() {
        let mut g = game();
        let mut a = join(&mut g, "", "Rex", T0);
        let b = join(&mut g, "", "Bára", T0);
        let c = join(&mut g, "", "Max", T0);
        give(&mut g, a.id);
        g.handle(a.id, ClientMsg::PutToy(CHESS), T0);
        let toy = last_toy(&mut a);
        for p in [&a, &b, &c] {
            stand(&mut g, p.id, (toy.x as i32, toy.y as i32));
        }
        let (mut now, owner) = (T0, a.id);
        let mut act = |g: &mut Game, id: u32, act: Act| {
            now += 1000;
            g.handle(id, ClientMsg::UseToy { owner, act }, now);
        };
        act(&mut g, a.id, Act::Sit(0));
        act(&mut g, b.id, Act::Sit(0));
        act(&mut g, b.id, Act::Sit(1));
        act(&mut g, c.id, Act::Sit(1));
        let State::Table(t) = last_toy(&mut a).state else { panic!() };
        assert_eq!(t.seats, [a.id, b.id]);

        act(&mut g, c.id, Act::Play(52, 36, 0));
        act(&mut g, b.id, Act::Play(12, 28, 0));
        assert!(a.read().is_empty(), "neither a stranger nor Black begins");
        act(&mut g, a.id, Act::Play(53, 45, 0)); // the quickest way to lose
        act(&mut g, b.id, Act::Play(12, 28, 0));
        act(&mut g, a.id, Act::Restart);
        act(&mut g, a.id, Act::Play(54, 38, 0));
        act(&mut g, b.id, Act::Play(3, 39, 0));
        let State::Table(t) = last_toy(&mut a).state else { panic!() };
        assert_eq!(t.outcome, Some(Outcome::Won(1)));

        act(&mut g, b.id, Act::Restart);
        act(&mut g, a.id, Act::Play(52, 36, 0));
        act(&mut g, b.id, Act::GiveUp);
        let State::Table(t) = last_toy(&mut a).state else { panic!() };
        assert_eq!(t.outcome, Some(Outcome::Won(0)));

        // Walking off frees the seat, and an empty board is set up again.
        let far = Motion { x: toy.x, y: toy.y + 60, pose: Pose::Walk, ..Motion::default() };
        g.walked(b.id, far);
        let State::Table(t) = last_toy(&mut a).state else { panic!() };
        assert_eq!(t.seats, [a.id, EMPTY]);
        g.leave(b.id, T0 + 60_000);
        act(&mut g, a.id, Act::Rise);
        let State::Table(t) = last_toy(&mut a).state else { panic!() };
        assert!(t.seats == [EMPTY; 2] && !t.board.started());
    }

    #[test]
    fn a_ball_rolls_away_and_stays_on_land() {
        let mut g = game();
        let mut c = join(&mut g, "", "Rex", T0);
        give(&mut g, c.id);
        g.handle(c.id, ClientMsg::PutToy(BALL), T0);
        let start = last_toy(&mut c);
        g.handle(c.id, ClientMsg::UseToy { owner: c.id, act: Act::Touch }, T0);
        let mut now = T0;
        for _ in 0..400 {
            // Runs after it and kicks it again from wherever it is.
            now += 100;
            g.tick(now);
            let ball = &g.toys[&c.id].toy;
            let at = (ball.x as i32, ball.y as i32);
            assert!(g.places.lake.walkable(at.0, at.1), "{at:?}");
            if now % 700 == 0 {
                stand(&mut g, c.id, (at.0 - (now / 700 % 5) as i32 + 2, at.1 + 4));
                g.players.get_mut(&c.id).unwrap().motion.pose = Pose::Walk;
            } else {
                stand(&mut g, c.id, (400, 400));
            }
        }
        let end = last_toy(&mut c);
        assert!(start.x.abs_diff(end.x) + start.y.abs_diff(end.y) > 30);
        for _ in 0..60 {
            g.tick(now);
        }
        c.read();
        g.tick(now);
        assert!(c.read().is_empty(), "a ball that lies still is not sent");
    }
}
