//! What pups put on their own isles: furniture, garden things and wonders.

mod garden;
mod garden_houses;
mod garden_plants;
mod garden_seats;
mod garden_things;
mod garden_wonders;
mod home;
mod home_fish;
mod home_lights;
mod home_rooms;
mod home_rugs;
mod home_seats;

use crate::art_props::Sprite;
use crate::canvas::Canvas;
use pup_shared::isle::{ITEMS, Make};
use pup_shared::map::Prop;

/// A light that a thing gives off.
pub struct Glow {
    /// Pixels to the right of its foot and above it.
    pub at: (i32, i32),
    pub radius: i32,
    /// Added to the light of the hour; 256 is full daylight.
    pub color: [i32; 3],
}

/// What moves on a thing is drawn anew in every frame.
pub struct Moving<'a> {
    /// The foot of the thing on the frame, and whether it is turned round.
    pub foot: (i32, i32),
    pub flip: bool,
    /// Runs on in milliseconds.
    pub clock: u32,
    /// The fish that it shows.
    pub fish: Option<&'a Canvas>,
}

/// How many different pictures there are of a kind.
pub fn looks(kind: Prop) -> usize {
    ITEMS.iter().find(|i| i.make == Make::Thing(kind)).map_or(1, |i| i.looks as usize)
}

fn is_home(kind: Prop) -> bool {
    matches!(
        kind,
        Prop::Stool | Prop::Table | Prop::Rug | Prop::Armchair | Prop::Bed | Prop::Shelf | Prop::Stove | Prop::Bath
            | Prop::Clock | Prop::Piano | Prop::Tank | Prop::Trophy | Prop::Lamp | Prop::Candles | Prop::Garland
            | Prop::Fireplace
    )
}

/// The picture of a thing, without what moves on it.
pub fn draw(kind: Prop, look: usize) -> Sprite {
    if is_home(kind) { home::draw(kind, look) } else { garden::draw(kind, look) }
}

pub fn glow(kind: Prop, look: usize) -> Option<Glow> {
    if is_home(kind) { home::glow(kind, look) } else { garden::glow(kind, look) }
}

/// Draws flames, water, a turning wheel or a fish over the picture of a thing.
pub fn draw_moving(frame: &mut Canvas, kind: Prop, look: usize, it: &Moving) {
    if is_home(kind) { home::draw_moving(frame, kind, look, it) } else { garden::draw_moving(frame, kind, look, it) }
}
