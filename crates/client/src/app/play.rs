//! Toys that are played with by running about: what the mushrooms sing and when,
//! the bubbles in the air, and who carries the stick or the firefly.

use super::{App, EYES, NEAR, Toy};
use crate::art_toys::{self, Moment};
use crate::scene::{BubbleView, SparkView, ToyView};
use pup_shared::map::hash;
use pup_shared::proto::Dir;
use pup_shared::toys::{Act, FIREFLY, Fly, SONG, SONG_REST_MS, STICK, State, beat_ms};
use std::collections::HashMap;

/// How long a mushroom glows after its note.
const LIT_MS: f64 = 260.0;
const BUBBLES: u64 = 14;
/// A bubble lives for so long, and bursts for so long.
const BUBBLE_MS: u64 = 6_300;
const BURST_MS: f64 = 200.0;

/// What is seen and heard of a toy between two pieces of news.
#[derive(Default)]
pub(super) struct Show {
    /// When the mushrooms began to sing, and how many notes they have sung.
    from: f64,
    sung: usize,
    lit: Option<(u8, f64)>,
    /// Where the firefly is drawn.
    spark: (f32, f32),
    /// Bubbles that have burst: the how manieth life of each, and when.
    burst: HashMap<u64, (u64, f64)>,
}

/// The mushroom at a point that is given from where the toy stands.
fn mushroom(dx: i32, dy: i32) -> u8 {
    (dx >= 0) as u8 + 2 * (dy > -15) as u8
}

/// The stem of a bubble on the ground, how high it is, and its size.
fn bubble(n: u64, life: u64, age: f32, toy: &Toy) -> BubbleView {
    let r = hash(n as i32, life as i32 & 0xFFFF, 131);
    let (turn, far) = ((r & 1023) as f32 / 1023.0 * std::f32::consts::TAU, 26.0 + (r >> 10 & 63) as f32);
    let out = 1.0 - (1.0 - age).powi(2);
    let sway = (age * 11.0 + n as f32).sin() * 3.0;
    BubbleView {
        x: (toy.x + turn.cos() * far * out + sway) as i32,
        y: (toy.y + turn.sin() * far * 0.7 * out) as i32,
        up: (20.0 - (age * 9.0 + n as f32).sin() * 5.0 + age * 12.0) as i32,
        size: ((age * 30.0).min(1.0) * (3.0 + (r >> 16 & 3) as f32)) as i32,
        tint: r >> 20 & 3,
        burst: 0.0,
    }
}

impl App {
    /// The toy whose stick is in the own mouth.
    fn own_stick(&self) -> Option<u32> {
        let me = self.me?;
        self.toys.values().find(|t| t.placed.state.holder() == Some(me)).map(|t| t.placed.owner)
    }

    /// Throws the stick to where the pup looks. Returns whether there was one.
    pub(super) fn throw_stick(&mut self) -> bool {
        let Some(owner) = self.own_stick().filter(|_| !self.in_boat()) else { return false };
        self.send_motion();
        self.act_on_toy(owner, Act::Touch);
        true
    }

    /// A click on the own pup throws the stick it has in its mouth.
    pub(super) fn throws_at(&mut self, to: (i32, i32)) -> bool {
        let on_me = self.mine().is_some_and(|a| (to.0 - a.x as i32).abs() < 13 && (-34..5).contains(&(to.1 - a.y as i32)));
        on_me && self.throw_stick()
    }

    /// Whether the firefly sits on the own head, which makes it heavy.
    pub(super) fn shines(&self) -> bool {
        let on_me = |t: &Toy| matches!(t.placed.state, State::Firefly { fly: Fly::On(id), .. } if Some(id) == self.me);
        self.toys.values().any(on_me)
    }

    /// A click on one of the mushrooms while they listen. The own note is heard
    /// at once.
    pub(super) fn sings_at(&mut self, owner: u32, to: (i32, i32)) -> bool {
        let (now, me) = (self.now, self.position());
        let Some(toy) = self.toys.get_mut(&owner) else { return false };
        let State::Song(song) = &toy.placed.state else { return false };
        let near = (toy.x - me.0).hypot(toy.y - me.1) <= NEAR as f32;
        if !song.is_on() || !near {
            return false;
        }
        if toy.show.sung < song.notes.len() || now < toy.show.from + sung_by(song.notes.len()) {
            return true;
        }
        let note = mushroom(to.0 - toy.x as i32, to.1 - toy.y as i32);
        toy.show.lit = Some((note, now));
        self.sound(NOTES[note as usize]);
        self.act_on_toy(owner, Act::Play(note, 0, 0));
        true
    }

    /// What is heard when a toy changes, and what begins with it.
    pub(super) fn toy_news(&mut self, owner: u32, before: &State) -> Option<&'static str> {
        let (now, me) = (self.now, self.me);
        let carrier = before.holder().and_then(|id| self.actors.get(&id)).map(|a| (a.x, a.y));
        let toy = self.toys.get_mut(&owner)?;
        match (before, &toy.placed.state) {
            (State::Stick { by: a, .. }, State::Stick { by: b, .. }) if a != b => {
                if toy.placed.state.holder().is_some() {
                    return Some("take");
                }
                // It leaves the mouth, wherever it was before.
                (toy.x, toy.y) = carrier.unwrap_or((toy.x, toy.y));
                toy.speed = 130.0;
                Some("throw")
            }
            (State::Bubbles { on: a }, State::Bubbles { on: b }) if a != b => Some("take"),
            (State::Firefly { fly: a, .. }, State::Firefly { fly: b, won, .. }) => match (a, b) {
                (Fly::Jar, Fly::Free(..)) => {
                    toy.show.spark = (toy.x, toy.y);
                    Some("jar")
                }
                (Fly::Jar, Fly::Jar) | (Fly::Free(..), Fly::Free(..)) => None,
                (_, Fly::Jar) => Some(if *won == 0 { "slips" } else { "sleeps" }),
                (_, Fly::Free(..)) => Some("slips"),
                (_, Fly::On(b)) => (*a != Fly::On(*b)).then_some("spark"),
            },
            (State::Song(a), State::Song(b)) => {
                if b.is_on() && (!a.is_on() || a.notes.len() != b.notes.len()) {
                    (toy.show.from, toy.show.sung) = (now, 0);
                }
                let pressed = a.presses != b.presses;
                if pressed && Some(b.by) != me {
                    toy.show.lit = Some((b.last, now));
                }
                match (b.over && !a.over, pressed && Some(b.by) != me) {
                    (true, _) if pressed && b.done as usize == b.notes.len() => Some("sleeps"),
                    (true, _) => Some("sour"),
                    (_, true) => Some(NOTES[b.last as usize]),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Every frame: the song goes on, the firefly flutters and bubbles burst.
    pub(super) fn go_on_with_toys(&mut self, dt: f32) {
        let (now, clock, me) = (self.now, self.server_ms(), self.position());
        let mut sounds = Vec::new();
        let actors = &self.actors;
        for toy in self.toys.values_mut() {
            let heard = (toy.x - me.0).hypot(toy.y - me.1) < 240.0;
            match &toy.placed.state {
                State::Song(song) if song.is_on() && song.done == 0 && toy.show.sung < song.notes.len() => {
                    let at = toy.show.from + SONG_REST_MS as f64 + toy.show.sung as f64 * beat_ms(song.notes.len()) as f64;
                    if now >= at {
                        let note = song.notes[toy.show.sung];
                        toy.show.sung += 1;
                        toy.show.lit = Some((note, now));
                        sounds.extend(heard.then_some(NOTES[note as usize]));
                    }
                }
                State::Firefly { fly, .. } => {
                    let goal = match fly {
                        Fly::Jar => (toy.x, toy.y),
                        Fly::Free(x, y) => (*x as f32, *y as f32),
                        Fly::On(id) => actors.get(id).map_or(toy.show.spark, |a| (a.x, a.y)),
                    };
                    let ease = 1.0 - (-dt * 11.0).exp();
                    toy.show.spark.0 += (goal.0 - toy.show.spark.0) * ease;
                    toy.show.spark.1 += (goal.1 - toy.show.spark.1) * ease;
                }
                State::Bubbles { on: true } if heard => {
                    for n in 0..BUBBLES {
                        let (life, age) = life_of(n, clock);
                        let b = bubble(n, life, age, toy);
                        let hit = |a: &super::Actor| (a.x - b.x as f32).abs() < 11.0 && (a.y - b.y as f32).abs() < 10.0;
                        let gone = toy.show.burst.get(&n).is_some_and(|it| it.0 == life);
                        if age > 0.06 && !gone && actors.values().any(hit) {
                            toy.show.burst.insert(n, (life, now));
                            sounds.push("bubble");
                        }
                    }
                }
                _ => {}
            }
        }
        sounds.into_iter().for_each(|name| self.sound(name));
    }

    pub(super) fn toy_view(&self, toy: &Toy) -> ToyView {
        let (now, state) = (self.now, &toy.placed.state);
        let lit = toy.show.lit.filter(|l| now - l.1 < LIT_MS).map(|l| l.0);
        let moment = Moment {
            clock: now as u64 as u32 & 0x3FFF_FFFF,
            age: ((now - toy.since) / 1000.0) as f32,
            turned: toy.turned,
            lit,
        };
        let mut view = ToyView {
            x: toy.x.round() as i32,
            y: toy.y.round() as i32,
            art: art_toys::draw(state, moment),
            // A fast ball hops.
            lift: ((toy.turned * 1.7).sin().abs() * (toy.speed / 14.0).min(9.0)) as i32,
            shadow: match state {
                State::Ball => 7,
                State::Dice { .. } | State::Stick { .. } | State::Firefly { .. } => 12,
                _ => 15,
            },
            music: matches!(state, State::Boombox { tape: Some(_) } | State::Jukebox { on: true }),
            spark: None,
            bubbles: Vec::new(),
            glows: match state {
                State::Jukebox { on: true } => Some(art_toys::ARCH),
                _ => lit.map(|n| art_toys::MUSHROOMS[n as usize]),
            },
        };
        match state {
            State::Stick { .. } => {
                view.lift = (toy.speed / 11.0).min(16.0) as i32;
                if let Some(a) = state.holder().and_then(|id| self.actors.get(&id)) {
                    let dir = if Some(a.player.id) == self.me { a.player.motion.dir } else { a.dir };
                    let (aside, behind) = match dir {
                        Dir::Left => (-7, 1),
                        Dir::Right => (7, 1),
                        Dir::Up => (0, -1),
                        Dir::Down => (0, 1),
                    };
                    let sits = (a.player.motion.pose == pup_shared::proto::Pose::Sit) as i32;
                    view.art = art_toys::stick(matches!(dir, Dir::Left | Dir::Right) as i32 as f32 * 0.35);
                    (view.x, view.y) = (a.x as i32 + aside, a.y as i32 + behind);
                    (view.lift, view.shadow) = (EYES as i32 - 5 - behind - sits, 0);
                }
            }
            State::Firefly { fly, late, .. } if *fly != Fly::Jar => {
                let t = now as f32 / 1000.0;
                let (x, y) = toy.show.spark;
                let (sway, up) = if matches!(fly, Fly::On(_)) { (10.0, 36.0) } else { (5.0, 17.0) };
                // It blinks faster and faster as it gets tired.
                let beat = [0.0, 3.0, 6.0, 11.0][*late as usize];
                view.spark = Some(SparkView {
                    x: (x + (t * 3.1).cos() * sway) as i32,
                    y: y as i32,
                    up: (up + (t * 5.3).sin() * 3.0) as i32,
                    bright: if beat == 0.0 { 1.0 } else { 0.66 + 0.34 * (t * beat).cos() },
                });
            }
            State::Bubbles { on: true } => {
                let clock = self.server_ms();
                view.bubbles = (0..BUBBLES)
                    .filter_map(|n| {
                        let (life, age) = life_of(n, clock);
                        let mut b = bubble(n, life, age, toy);
                        if let Some((_, since)) = toy.show.burst.get(&n).filter(|it| it.0 == life) {
                            b.burst = ((now - since) / BURST_MS) as f32;
                        } else if age > 0.97 {
                            b.burst = (age - 0.97) / 0.03;
                        }
                        (b.burst < 1.0).then_some(b)
                    })
                    .collect();
            }
            _ => {}
        }
        view
    }
}

/// The names of the four notes in `web/sound.js`.
const NOTES: [&str; 4] = ["note0", "note1", "note2", "note3"];

/// After so many milliseconds the last note has been sung.
fn sung_by(notes: usize) -> f64 {
    pup_shared::toys::sings_ms(notes) as f64
}

/// The how manieth life of a bubble this is, and how much of it is over.
fn life_of(n: u64, clock: u64) -> (u64, f32) {
    let t = clock + n * BUBBLE_MS / BUBBLES;
    (t / BUBBLE_MS, (t % BUBBLE_MS) as f32 / BUBBLE_MS as f32)
}

/// Toys that are all about running are not asked what a click on them means.
pub(super) fn is_out_of_reach(toy: &Toy) -> bool {
    toy.placed.state.holder().is_some()
}

/// News about these may come from far away from where they were.
pub(super) fn jumps(kind: u8) -> bool {
    matches!(kind, STICK | FIREFLY | SONG)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{drain, joined};
    use super::*;
    use pup_shared::proto::{ClientMsg, ServerMsg};
    use pup_shared::toys::{Placed, Song};

    fn show(app: &mut App, state: State, at: f64) {
        let m = app.mine().unwrap().player.motion;
        app.on_server(&ServerMsg::Toy(Placed { owner: 8, x: m.x, y: m.y + 20, state }).encode(), at);
    }

    #[test]
    fn space_throws_the_stick_instead_of_a_line() {
        let mut app = joined();
        app.frame(16.0);
        show(&mut app, State::Stick { by: 7, thrower: 0 }, 20.0);
        app.frame(32.0);
        drain(&mut app);
        app.act();
        let sent = drain(&mut app).0;
        assert!(sent.contains(&ClientMsg::UseToy { owner: 8, act: Act::Touch }), "{sent:?}");
        assert!(!sent.iter().any(|m| matches!(m, ClientMsg::Cast { .. })));
        show(&mut app, State::Stick { by: 8, thrower: 7 }, 40.0);
        assert!(!app.throw_stick(), "it is in another mouth");
    }

    #[test]
    fn the_mushrooms_sing_before_they_listen() {
        let mut app = joined();
        app.frame(16.0);
        let notes = vec![2, 0, 3];
        show(&mut app, State::Song(Song::default()), 20.0);
        show(&mut app, State::Song(Song { notes: notes.clone(), ..Song::default() }), 20.0);
        let (x, y) = { let t = &app.toys[&8]; (t.x as i32, t.y as i32) };
        let mut heard = Vec::new();
        drain(&mut app);
        let mut now = 20.0;
        while now < 20.0 + sung_by(3) {
            now += 16.0;
            app.frame(now);
            assert!(app.sings_at(8, (x - 9, y - 20)), "a click does not do anything else");
            let (sent, events) = drain(&mut app);
            assert!(now >= 20.0 + sung_by(3) || !sent.iter().any(|m| matches!(m, ClientMsg::UseToy { .. })), "too early at {now}");
            heard.extend((0..4).filter(|n| events.iter().any(|e| e.contains(&format!("note{n}")))));
        }
        assert_eq!(heard[..3], [2, 0, 3]);
        app.sings_at(8, (x + 9, y - 3));
        assert!(drain(&mut app).0.contains(&ClientMsg::UseToy { owner: 8, act: Act::Play(3, 0, 0) }));
    }

    #[test]
    fn bubbles_burst_on_pups() {
        let mut app = joined();
        app.frame(16.0);
        show(&mut app, State::Bubbles { on: true }, 20.0);
        for n in 2..800 {
            app.frame(n as f64 * 16.0);
        }
        let toy = &app.toys[&8];
        assert!(!toy.show.burst.is_empty());
        let view = app.toy_view(toy);
        assert!(view.bubbles.len() > 5 && view.bubbles.iter().all(|b| b.size < 8));
    }
}
