//! What is behind the start screen: two views of the lake in the evening, and
//! the player's own pup, who is already fishing.

use super::{App, glide};
use crate::art_pup::{self, Frame};
use crate::canvas::Canvas;
use crate::scene::{LineView, PupView};
use pup_shared::look::{Look, Slot};
use pup_shared::map::{Map, NATURE, PIER_Y, TILE};
use pup_shared::proto::Dir;
use pup_shared::rules::{minute_of_day, moon_age};
use pup_shared::whale;
use std::collections::HashMap;

/// Minute of the day on the start screen.
const EVENING: f32 = 19.6 * 60.0;
/// How long the light takes from there to the real time of day.
const DUSK_SECS: f32 = 3.0;
const DAY: f32 = 24.0 * 60.0;
/// How quickly the camera goes from one view to the other. It is as calm for a
/// moment after the game has begun.
const GLIDE_PER_SEC: f32 = 2.4;
/// From the pup on the pier to its float.
const LINE: (i32, i32) = (54, 14);

pub struct Lobby {
    /// The camera looks here while nobody plays.
    look_at: Option<(f32, f32)>,
    /// The pup at the end of the pier under the willow.
    look: Look,
    pier: (i32, i32),
    art: HashMap<(Frame, bool), Canvas>,
    /// 1 on the start screen, and 0 when the light is that of the day.
    dusk: f32,
}

impl Default for Lobby {
    fn default() -> Self {
        Lobby { look_at: None, look: Look::default(), pier: (0, 0), art: HashMap::new(), dusk: 0.0 }
    }
}

/// Where the pup sits on the pier, and where the one on the dock stands.
fn spots(map: &Map) -> [(i32, i32); 2] {
    let row = PIER_Y * TILE;
    let pier = (0..500).rev().find(|&x| map.walkable(x, row + 14)).unwrap_or(396);
    let middle = map.spawn.0;
    let dock = ((NATURE.1 + 30) * TILE..map.spawn.1).step_by(4).find(|&y| map.walkable(middle, y)).unwrap_or(map.spawn.1);
    [(pier - 8, row + 12), (middle, dock + 20)]
}

impl App {
    /// Shows the pier (0) or the dock (1). The middle of the screen is `off`
    /// away from the pup there.
    pub fn show_lobby(&mut self, spot: usize, off: (f32, f32)) {
        if self.visit.take().is_some() | self.inside.take().is_some() {
            self.scene.show_lake();
        }
        let spots = spots(&self.scene.place.map);
        self.lobby.pier = spots[0];
        let (x, y) = spots[spot.min(1)];
        let at = (x as f32 + off.0, y as f32 + off.1);
        if self.lobby.look_at.replace(at).is_none() {
            self.look_at(at.0, at.1);
        }
        self.lobby.dusk = 1.0;
    }

    /// The pup on the pier looks like this one.
    pub fn dress_lobby(&mut self, look: Look) {
        if self.lobby.look != look {
            self.lobby.look = look;
            self.lobby.art.clear();
        }
    }

    pub(super) fn leave_lobby(&mut self) {
        self.lobby.look_at = None;
    }

    /// Whether the camera looked at the start screen just now.
    pub(super) fn from_lobby(&self) -> bool {
        self.lobby.dusk > 0.0
    }

    /// Moves the camera if nobody plays yet.
    pub(super) fn watch_lobby(&mut self, dt: f32) -> bool {
        let Some(at) = self.lobby.look_at else {
            self.lobby.dusk = (self.lobby.dusk - dt / DUSK_SECS).max(0.0);
            return false;
        };
        self.camera.0 = glide(self.camera.0, at.0, at.0, dt * GLIDE_PER_SEC);
        self.camera.1 = glide(self.camera.1, at.1, at.1, dt * GLIDE_PER_SEC);
        self.followed = self.camera;
        self.ahead = (0.0, 0.0);
        true
    }

    /// How far the camera still has to go to the view it was told to show.
    pub fn lobby_ahead(&self) -> (f32, f32) {
        let Some(at) = self.lobby.look_at else {
            return (0.0, 0.0);
        };
        let (to, from) = (self.scene.corner(at), self.corner());
        (to.0 - from.0, to.1 - from.1)
    }

    /// How quickly the camera follows the pup.
    pub(super) fn camera_speed(&self) -> f32 {
        super::CAMERA_PER_SEC + (GLIDE_PER_SEC - super::CAMERA_PER_SEC) * self.lobby.dusk
    }

    /// The time that the moon and the whale go by. The moon is full on the
    /// start screen, and wanes or waxes to what it is today afterwards.
    pub(super) fn sky_ms(&self) -> u64 {
        const MONTH_MS: f64 = 29.53 * 86_400_000.0;
        let now = self.server_ms();
        if self.lobby.dusk <= 0.0 {
            return now;
        }
        let to_full = (0.5 - moon_age(now)) * self.faded();
        let at = (now as f64 + to_full as f64 * MONTH_MS) as u64;
        // No whale swims by in the last minutes before the next one.
        at - at % whale::EVERY_MS + whale::EVERY_MS / 2
    }

    /// How much of the evening is left, gently.
    fn faded(&self) -> f32 {
        let d = self.lobby.dusk;
        d * d * (3.0 - 2.0 * d)
    }

    /// The minute of the day the light belongs to.
    pub(super) fn light(&self) -> f32 {
        let now = minute_of_day(self.server_ms()) as f32;
        // The shorter way around the clock.
        let back = (EVENING - now + DAY / 2.0).rem_euclid(DAY) - DAY / 2.0;
        (now + back * self.faded()).rem_euclid(DAY)
    }
}

/// Blinks and wags its tail now and then.
fn pose(now: f64) -> (Frame, bool) {
    let clock = now as u64;
    let frame = if clock % 4300 < 130 { Frame::SitBlink } else { Frame::Sit };
    (frame, clock % 9000 < 2200 && clock / 170 % 2 == 0)
}

impl Lobby {
    /// Gets the picture of the pup on the pier ready.
    pub(super) fn paint(&mut self, now: f64) {
        let key = pose(now);
        let look = &self.look;
        self.art.entry(key).or_insert_with(|| art_pup::draw(look, Dir::Right, key.0, key.1));
    }

    /// The pup on the pier, unless somebody plays.
    pub(super) fn pup(&self, now: f64) -> Option<PupView<'_>> {
        self.look_at?;
        let (x, y) = self.pier;
        Some(PupView {
            x,
            y,
            front: y,
            lift: 0,
            asks: None,
            caged: false,
            cup: None,
            art: self.art.get(&pose(now))?,
            sitting: true,
            emote: None,
            prize: None,
            exhaling: now as u64 % 2600 < 1100,
            between: None,
            fled: None,
            line: Some(LineView {
                bobber: (x + LINE.0, y + LINE.1),
                colors: self.look.dye(Slot::Rod),
                calls: false, fish: None,
                age: 30.0,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_views_are_on_the_planks() {
        let map = Map::lake();
        for (x, y) in spots(&map) {
            assert!(map.walkable(x, y), "{x} {y}");
        }
        let (x, y) = spots(&map)[0];
        assert!(!map.walkable(x + LINE.0, y + LINE.1));
    }

    #[test]
    fn the_camera_glides_from_the_pier_to_the_dock() {
        let mut app = App::new(640, 360, 0);
        app.show_lobby(0, (92.0, 4.0));
        let pier = app.camera;
        app.show_lobby(1, (0.0, -70.0));
        assert_eq!(app.camera, pier);
        for n in 1..400 {
            app.frame(n as f64 * 16.0);
        }
        let dock = spots(&app.scene.place.map)[1];
        assert_eq!(app.camera, (dock.0 as f32, dock.1 as f32 - 70.0));
        assert_eq!(app.light(), EVENING);
    }

    #[test]
    fn the_light_takes_the_short_way_to_the_time_of_day() {
        let mut app = App::new(640, 360, 0);
        app.show_lobby(0, (0.0, 0.0));
        app.leave_lobby();
        let real = app.minute();
        let mut last = app.light();
        for n in 1..300 {
            app.frame(n as f64 * 16.0);
            let step = (app.light() - last + DAY / 2.0).rem_euclid(DAY) - DAY / 2.0;
            assert!(step.abs() < 12.0, "{step}");
            last = app.light();
        }
        assert!((last - real).abs() < 1.0);
    }
}
