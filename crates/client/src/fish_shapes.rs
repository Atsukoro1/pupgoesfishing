//! The models of the fish. Most are built by `form` from the outline of a body
//! with the fins, tail and face of their family; the few that are not built like
//! that (rays, seahorses, anglerfish) are put together by hand. `art_fish.rs`
//! paints the parts with the pattern and the colours of a species.

use crate::art_fish::{H, W};
use pup_shared::fish::Shape;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Empty,
    /// Skin with the pattern on it.
    Body,
    /// Soft parts in the colour of the belly, without the pattern.
    Flesh,
    /// The accent colour.
    Mark,
    /// Fins, with rays.
    Fin,
    /// A fin that lies on the body.
    Side,
    /// A crease in the skin.
    Line,
    White,
    Ink,
}
use Part::*;

pub struct Model {
    pub parts: Vec<Part>,
    /// Middle of the eye.
    eye: (i32, i32),
    /// Stands upright: its back is on the right and its belly on the left.
    pub upright: bool,
    /// Seen from above, so there is no pale belly.
    pub flat: bool,
    /// Share of the length at the front that stays free of the pattern.
    pub head: f32,
}

impl Model {
    fn new(eye: (i32, i32)) -> Self {
        Model { parts: vec![Empty; (W * H) as usize], eye, upright: false, flat: false, head: 0.0 }
    }

    pub fn at(&self, x: i32, y: i32) -> Part {
        if (0..W).contains(&x) && (0..H).contains(&y) { self.parts[(y * W + x) as usize] } else { Empty }
    }

    fn set(&mut self, x: i32, y: i32, part: Part) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            self.parts[(y * W + x) as usize] = part;
        }
    }

    fn fill(&mut self, part: Part, inside: impl Fn(f32, f32) -> bool) -> &mut Self {
        for y in 0..H {
            for x in 0..W {
                if inside(x as f32, y as f32) {
                    self.set(x, y, part);
                }
            }
        }
        self
    }

    fn oval(&mut self, part: Part, cx: f32, cy: f32, rx: f32, ry: f32) -> &mut Self {
        self.fill(part, |x, y| ((x - cx) / rx).powi(2) + ((y - cy) / ry).powi(2) <= 1.0)
    }

    /// A shape with straight edges, given by its corners.
    fn poly(&mut self, part: Part, corners: &[(f32, f32)]) -> &mut Self {
        self.fill(part, |x, y| {
            let mut inside = false;
            for (n, a) in corners.iter().enumerate() {
                let b = corners[(n + 1) % corners.len()];
                if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            inside
        })
    }

    /// A bent tube through points with a radius.
    fn tube(&mut self, part: Part, points: &[(f32, f32, f32)]) -> &mut Self {
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let steps = ((b.0 - a.0).hypot(b.1 - a.1) * 3.0) as i32 + 1;
            for n in 0..=steps {
                let t = n as f32 / steps as f32;
                let (x, y, r) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, a.2 + (b.2 - a.2) * t);
                if r < 0.8 {
                    self.set(x.round() as i32, y.round() as i32, part);
                } else {
                    self.oval(part, x, y, r, r);
                }
            }
        }
        self
    }

    /// Thin lines, one pixel wide.
    fn lines(&mut self, part: Part, lines: &[&[(i32, i32)]]) -> &mut Self {
        for line in lines {
            let points: Vec<_> = line.iter().map(|&(x, y)| (x as f32, y as f32, 0.5)).collect();
            self.tube(part, &points);
        }
        self
    }

    fn dots(&mut self, part: Part, dots: &[(i32, i32)]) -> &mut Self {
        for &(x, y) in dots {
            self.set(x, y, part);
        }
        self
    }

    /// The same eye all bigger fish have. It looks to the left.
    fn eye(&mut self) -> &mut Self {
        let (x, y) = self.eye;
        for dy in -1..=1 {
            for dx in -1..=1 {
                self.set(x + dx, y + dy, if dx < 1 && dy < 1 { Ink } else { White });
            }
        }
        self.set(x - 1, y - 1, White);
        self
    }

}

/// Half the height of a body at nine points from nose to tail, 1 at its highest.
type Curve = [f32; 9];
const FISH: Curve = [0.15, 0.60, 0.86, 0.98, 1.0, 0.88, 0.66, 0.42, 0.28];
const DEEP: Curve = [0.12, 0.50, 0.82, 0.98, 1.0, 0.86, 0.58, 0.34, 0.22];
const DISC: Curve = [0.14, 0.60, 0.88, 1.0, 1.0, 0.94, 0.74, 0.42, 0.20];
const TUBE: Curve = [0.30, 0.72, 0.92, 1.0, 1.0, 0.95, 0.85, 0.70, 0.50];
const HEAD: Curve = [0.42, 0.85, 1.0, 0.98, 0.86, 0.70, 0.54, 0.40, 0.30];
const FAST: Curve = [0.10, 0.56, 0.84, 1.0, 1.0, 0.86, 0.58, 0.28, 0.14];
const EEL: Curve = [0.40, 0.90, 1.0, 1.0, 1.0, 0.95, 0.85, 0.65, 0.30];
const PIKE: Curve = [0.22, 0.42, 0.70, 0.92, 1.0, 1.0, 0.92, 0.60, 0.42];
const NEEDLE: Curve = [0.14, 0.18, 0.26, 0.80, 1.0, 1.0, 0.95, 0.70, 0.40];
const TAPER: Curve = [0.45, 0.95, 1.0, 0.88, 0.68, 0.48, 0.30, 0.18, 0.10];
const BLUNT: Curve = [0.62, 0.95, 1.0, 0.98, 0.90, 0.75, 0.55, 0.38, 0.25];
const SNOUT: Curve = [0.10, 0.14, 0.58, 0.92, 1.0, 0.95, 0.74, 0.40, 0.20];
const BOX: Curve = [0.35, 0.80, 0.98, 1.0, 1.0, 0.98, 0.70, 0.25, 0.20];

#[derive(Clone, Copy, PartialEq)]
enum Tail {
    None,
    Fork,
    Fan,
    Square,
    /// Thin and wide, of those who never stop swimming.
    Moon,
    Shark,
    Veil,
}

#[derive(Clone, Copy, PartialEq)]
enum Ray {
    /// Rises at once and falls slowly.
    Soft,
    /// The same with spines that stick out.
    Spiny,
    Round,
    /// As high all along.
    Even,
    /// Bent back, of fast swimmers.
    Sickle,
    /// Higher and higher to the back, with a long tip.
    Trail,
    /// Single spines without skin between them.
    Quills,
}
use Ray::*;

#[derive(Clone, Copy, PartialEq)]
enum Nose {
    Plain,
    /// A wide mouth, this long.
    Wide(i32),
    Barbels,
    Chin,
    Teeth,
    Beak,
    /// A bill or a saw in front of the nose, this long.
    Bill(i32),
    /// The lower jaw sticks out.
    Jaw(i32),
}

struct Form {
    len: i32,
    up: (Curve, f32),
    down: (Curve, f32),
    /// Length and reach to each side.
    tail: (Tail, i32, f32),
    /// From, to (both along the body), height and kind.
    back: &'static [(f32, f32, f32, Ray)],
    under: &'static [(f32, f32, f32, Ray)],
    /// Fin on the side: where, and how long.
    side: (f32, i32),
    /// Where the eye is, how far up, and its size from 1 to 3.
    eye: (f32, f32, u8),
    nose: Nose,
    wave: f32,
}

fn at(points: &Curve, along: f32) -> f32 {
    let p = along.clamp(0.0, 1.0) * 8.0;
    let i = (p as usize).min(7);
    points[i] + (points[i + 1] - points[i]) * (p - i as f32)
}

/// The family of a fish in numbers.
#[rustfmt::skip]
fn form(shape: Shape) -> Option<Form> {
    use Nose::*;
    use Tail::{Fan, Fork, Moon, Shark as Heel, Square, Veil};
    const BARE: &[(f32, f32, f32, Ray)] = &[];
    let f = |len, up, down, tail, back, under, side, eye, nose| Some(Form { len, up, down, tail, back, under, side, eye, nose, wave: 0.0 });
    let bent = |wave, form: Option<Form>| form.map(|f| Form { wave, ..f });
    match shape {
        // Small and silver ones
        Shape::Minnow => f(22, (FISH, 3.4), (FISH, 3.4), (Fork, 7, 5.0), &[(0.42, 0.62, 3.0, Soft)], &[(0.40, 0.50, 2.0, Soft), (0.64, 0.80, 2.4, Soft)], (0.28, 4), (0.12, 0.1, 2), Plain),
        Shape::Roach => f(29, (FISH, 5.6), (FISH, 5.2), (Fork, 9, 7.5), &[(0.40, 0.58, 4.4, Soft)], &[(0.40, 0.50, 3.0, Soft), (0.66, 0.82, 3.2, Soft)], (0.25, 5), (0.12, 0.1, 2), Plain),
        Shape::Bream => f(28, (DEEP, 9.2), (DEEP, 7.6), (Fork, 9, 8.5), &[(0.44, 0.58, 4.2, Soft)], &[(0.38, 0.48, 2.8, Soft), (0.56, 0.90, 3.4, Soft)], (0.26, 5), (0.11, 0.1, 2), Plain),
        Shape::Carp => f(30, (DEEP, 7.8), (FISH, 6.4), (Fork, 9, 8.0), &[(0.34, 0.78, 4.0, Soft)], &[(0.38, 0.50, 3.0, Soft), (0.72, 0.84, 3.0, Soft)], (0.25, 6), (0.12, 0.12, 2), Barbels),
        Shape::Barb => f(25, (DEEP, 7.6), (DEEP, 6.8), (Fork, 8, 7.0), &[(0.40, 0.60, 5.0, Soft)], &[(0.40, 0.50, 3.4, Soft), (0.66, 0.82, 3.0, Soft)], (0.27, 4), (0.13, 0.1, 2), Plain),
        Shape::Tetra => f(23, (DEEP, 7.0), (DEEP, 6.2), (Fork, 8, 6.5), &[(0.40, 0.56, 5.4, Soft), (0.84, 0.90, 1.6, Round)], &[(0.52, 0.94, 4.4, Soft)], (0.28, 4), (0.15, 0.1, 3), Plain),
        Shape::Herring => f(31, (FISH, 3.9), (FISH, 4.6), (Fork, 9, 7.0), &[(0.44, 0.58, 3.0, Soft)], &[(0.50, 0.56, 1.8, Soft), (0.72, 0.88, 1.6, Soft)], (0.22, 4), (0.10, 0.0, 2), Jaw(0)),
        Shape::Halfbeak => f(29, (FISH, 3.2), (FISH, 3.4), (Fork, 8, 6.0), &[(0.72, 0.90, 2.6, Soft)], &[(0.74, 0.90, 2.4, Soft)], (0.22, 5), (0.09, 0.1, 2), Jaw(7)),
        Shape::Stickleback => f(25, (FISH, 4.0), (FISH, 4.0), (Fan, 6, 3.8), &[(0.28, 0.52, 3.0, Quills), (0.56, 0.84, 2.8, Soft)], &[(0.38, 0.42, 3.0, Quills), (0.62, 0.84, 2.6, Soft)], (0.30, 4), (0.13, 0.1, 2), Plain),
        Shape::Killifish => f(23, (TUBE, 4.0), (TUBE, 4.0), (Fan, 8, 5.4), &[(0.58, 0.86, 4.2, Round)], &[(0.38, 0.46, 2.0, Soft), (0.56, 0.84, 4.0, Round)], (0.30, 4), (0.13, 0.2, 2), Plain),
        Shape::Guppy => f(18, (TUBE, 3.2), (HEAD, 3.8), (Veil, 15, 8.5), &[(0.50, 0.72, 5.0, Trail)], &[(0.52, 0.62, 2.6, Soft)], (0.34, 3), (0.14, 0.1, 2), Plain),
        Shape::Glassfish => f(29, (FISH, 3.8), (FISH, 5.0), (Fork, 9, 6.5), &[(0.30, 0.38, 3.0, Soft)], &[(0.34, 0.96, 3.0, Even)], (0.22, 4), (0.08, 0.1, 2), Chin),
        Shape::Hatchet => f(19, (HEAD, 3.6), (DEEP, 11.0), (Fork, 8, 5.5), &[(0.50, 0.70, 3.0, Soft)], &[(0.72, 0.96, 2.4, Soft)], (0.36, 7), (0.18, 0.0, 3), Plain),
        Shape::Lanternfish => f(26, (BLUNT, 4.6), (BLUNT, 4.4), (Fork, 8, 6.0), &[(0.40, 0.60, 4.0, Soft), (0.80, 0.84, 1.8, Round)], &[(0.56, 0.80, 3.0, Soft)], (0.28, 5), (0.13, 0.1, 3), Wide(5)),

        // Hunters of lakes and rivers
        Shape::Perch => f(31, (DEEP, 5.8), (FISH, 4.8), (Fork, 8, 6.4), &[(0.26, 0.54, 5.0, Spiny), (0.58, 0.80, 3.8, Soft)], &[(0.32, 0.42, 3.4, Soft), (0.64, 0.78, 3.0, Soft)], (0.25, 5), (0.12, 0.2, 2), Wide(4)),
        Shape::Bass => f(31, (FISH, 6.0), (FISH, 5.8), (Square, 8, 6.4), &[(0.32, 0.54, 3.4, Spiny), (0.56, 0.80, 4.2, Round)], &[(0.34, 0.44, 3.4, Soft), (0.64, 0.80, 3.6, Round)], (0.27, 6), (0.13, 0.25, 2), Wide(5)),
        Shape::Snook => f(34, (PIKE, 5.4), (FISH, 4.6), (Fork, 9, 7.0), &[(0.38, 0.50, 4.6, Spiny), (0.58, 0.78, 3.8, Soft)], &[(0.32, 0.42, 3.2, Soft), (0.66, 0.78, 3.2, Soft)], (0.26, 5), (0.13, 0.2, 2), Jaw(1)),
        Shape::Sunfish => f(24, (DISC, 9.0), (DISC, 8.6), (Square, 7, 6.0), &[(0.34, 0.60, 3.4, Spiny), (0.62, 0.88, 4.4, Round)], &[(0.34, 0.46, 3.4, Soft), (0.60, 0.88, 4.0, Round)], (0.30, 6), (0.13, 0.15, 2), Plain),
        Shape::Pike => f(38, (PIKE, 4.4), (PIKE, 4.4), (Fork, 8, 6.6), &[(0.74, 0.92, 4.2, Round)], &[(0.46, 0.54, 2.6, Soft), (0.74, 0.90, 4.0, Round)], (0.28, 5), (0.17, 0.35, 2), Wide(7)),
        Shape::Gar => f(40, (NEEDLE, 4.2), (NEEDLE, 4.0), (Fan, 7, 4.8), &[(0.84, 0.97, 4.0, Round)], &[(0.52, 0.60, 2.4, Soft), (0.80, 0.94, 3.8, Round)], (0.38, 4), (0.27, 0.2, 2), Teeth),
        Shape::Snakehead => f(37, (TUBE, 4.4), (TUBE, 4.2), (Fan, 7, 4.8), &[(0.30, 0.95, 3.2, Even)], &[(0.34, 0.42, 2.6, Soft), (0.50, 0.94, 2.6, Even)], (0.26, 5), (0.11, 0.35, 2), Wide(5)),
        Shape::Trout => f(34, (FISH, 5.0), (FISH, 5.0), (Square, 8, 6.4), &[(0.42, 0.58, 4.0, Soft), (0.80, 0.86, 2.0, Round)], &[(0.50, 0.58, 2.6, Soft), (0.72, 0.84, 3.0, Soft)], (0.23, 5), (0.11, 0.1, 2), Wide(4)),
        Shape::Grayling => f(31, (FISH, 5.0), (FISH, 4.8), (Fork, 9, 7.0), &[(0.30, 0.66, 8.0, Round), (0.82, 0.87, 1.8, Round)], &[(0.46, 0.54, 3.0, Soft), (0.72, 0.84, 2.8, Soft)], (0.23, 5), (0.11, 0.1, 2), Plain),
        Shape::Dorado => f(31, (DEEP, 7.0), (FISH, 6.2), (Fork, 10, 9.0), &[(0.46, 0.62, 5.0, Soft), (0.84, 0.88, 1.8, Round)], &[(0.46, 0.56, 3.2, Soft), (0.66, 0.84, 3.8, Soft)], (0.27, 5), (0.15, 0.2, 2), Teeth),
        Shape::Arowana => f(38, (TUBE, 3.6), (TUBE, 6.0), (Fan, 6, 4.0), &[(0.66, 0.97, 3.4, Round)], &[(0.54, 0.97, 4.4, Round), (0.38, 0.44, 4.0, Trail)], (0.24, 8), (0.09, 0.1, 2), Barbels),
        Shape::Arapaima => f(40, (PIKE, 4.8), (TUBE, 4.8), (Fan, 5, 3.6), &[(0.70, 0.97, 3.4, Round)], &[(0.52, 0.58, 2.4, Soft), (0.72, 0.97, 3.4, Round)], (0.24, 5), (0.11, 0.2, 2), Wide(4)),
        Shape::Piranha => f(26, (DISC, 8.4), (BLUNT, 8.6), (Fork, 8, 7.0), &[(0.46, 0.66, 4.2, Soft), (0.84, 0.90, 1.8, Round)], &[(0.60, 0.92, 4.0, Soft)], (0.30, 5), (0.17, 0.2, 2), Teeth),
        Shape::Archerfish => f(28, (SNOUT, 6.0), (DEEP, 7.4), (Square, 7, 6.0), &[(0.58, 0.84, 5.0, Spiny)], &[(0.62, 0.88, 4.2, Soft)], (0.30, 5), (0.15, 0.1, 3), Jaw(1)),
        Shape::Tigerperch => f(30, (DEEP, 8.4), (DEEP, 7.0), (Fan, 7, 6.0), &[(0.34, 0.64, 4.0, Spiny), (0.66, 0.88, 4.6, Round)], &[(0.38, 0.48, 3.8, Soft), (0.66, 0.86, 4.2, Round)], (0.28, 5), (0.15, 0.1, 2), Jaw(1)),
        Shape::Leaffish => f(29, (DEEP, 8.2), (DEEP, 8.0), (Fan, 5, 4.4), &[(0.28, 0.92, 4.4, Spiny)], &[(0.40, 0.92, 4.2, Spiny)], (0.32, 4), (0.15, 0.1, 2), Jaw(2)),

        // Cichlids, labyrinth fish and other beauties of the aquarium
        Shape::Cichlid => f(29, (DEEP, 7.4), (FISH, 6.4), (Fan, 8, 6.2), &[(0.28, 0.88, 4.2, Trail)], &[(0.36, 0.46, 4.0, Trail), (0.64, 0.88, 4.0, Trail)], (0.28, 6), (0.14, 0.15, 2), Plain),
        Shape::Disc => f(28, (DISC, 11.0), (DISC, 10.6), (Square, 7, 6.0), &[(0.28, 0.96, 2.6, Even)], &[(0.34, 0.42, 2.4, Soft), (0.48, 0.96, 2.4, Even)], (0.30, 5), (0.14, 0.1, 2), Plain),
        Shape::Angelfish => f(20, (DISC, 7.6), (DISC, 7.6), (Veil, 9, 5.5), &[(0.38, 0.92, 7.0, Trail)], &[(0.30, 0.38, 6.0, Trail), (0.48, 0.92, 7.0, Trail)], (0.34, 4), (0.17, 0.1, 2), Plain),
        Shape::Gourami => f(27, (DEEP, 7.2), (DEEP, 7.4), (Fork, 8, 6.0), &[(0.48, 0.80, 4.6, Trail)], &[(0.24, 0.96, 4.2, Even)], (0.27, 4), (0.12, 0.0, 2), Chin),
        Shape::Betta => f(18, (TUBE, 3.6), (TUBE, 3.6), (Veil, 17, 10.5), &[(0.50, 0.90, 8.5, Trail)], &[(0.26, 0.34, 7.0, Trail), (0.42, 0.98, 9.0, Round)], (0.32, 4), (0.14, 0.15, 2), Plain),
        Shape::Goldfish => f(21, (DISC, 7.6), (DISC, 8.2), (Veil, 15, 9.5), &[(0.34, 0.80, 5.0, Soft)], &[(0.40, 0.50, 4.0, Trail), (0.72, 0.84, 4.4, Trail)], (0.32, 5), (0.15, 0.15, 2), Plain),
        Shape::Sailfin => f(29, (DEEP, 6.8), (HEAD, 5.0), (Fork, 8, 6.4), &[(0.26, 0.72, 8.5, Round)], &[(0.36, 0.46, 3.4, Soft), (0.66, 0.84, 3.6, Trail)], (0.27, 5), (0.13, 0.1, 2), Plain),
        Shape::Elephantnose => f(31, (FISH, 4.8), (FISH, 5.0), (Fork, 7, 5.4), &[(0.62, 0.90, 3.8, Soft)], &[(0.60, 0.90, 3.8, Soft)], (0.26, 5), (0.13, 0.1, 1), Jaw(5)),

        // On the bottom
        Shape::Catfish => f(35, (HEAD, 5.6), (HEAD, 5.4), (Fork, 8, 6.4), &[(0.30, 0.44, 5.6, Soft), (0.72, 0.80, 2.0, Round)], &[(0.46, 0.54, 2.8, Soft), (0.62, 0.84, 3.0, Round)], (0.24, 6), (0.13, 0.2, 1), Barbels),
        Shape::Corydoras => f(26, (HEAD, 6.6), (HEAD, 4.6), (Fork, 8, 6.4), &[(0.30, 0.48, 5.4, Soft), (0.80, 0.86, 2.2, Soft)], &[(0.40, 0.50, 3.0, Soft), (0.72, 0.82, 2.6, Soft)], (0.26, 5), (0.17, 0.35, 2), Barbels),
        Shape::Pleco => f(34, (HEAD, 5.6), (HEAD, 2.8), (Fork, 9, 7.5), &[(0.28, 0.54, 7.5, Round), (0.80, 0.86, 2.2, Soft)], &[(0.40, 0.50, 4.0, Soft), (0.72, 0.78, 2.4, Soft)], (0.22, 8), (0.16, 0.5, 2), Chin),
        Shape::Loach => bent(0.5, f(36, (EEL, 3.8), (EEL, 3.6), (Square, 6, 4.6), &[(0.46, 0.60, 3.4, Soft)], &[(0.48, 0.54, 2.0, Soft), (0.76, 0.84, 2.4, Soft)], (0.20, 5), (0.09, 0.2, 1), Barbels)),
        Shape::Goby => f(31, (HEAD, 4.4), (HEAD, 3.8), (Fan, 7, 4.8), &[(0.28, 0.44, 4.4, Round), (0.50, 0.88, 4.0, Soft)], &[(0.26, 0.36, 3.0, Soft), (0.54, 0.86, 3.0, Soft)], (0.26, 7), (0.12, 0.5, 2), Wide(3)),
        Shape::Blenny => f(35, (TAPER, 6.0), (HEAD, 4.4), (Fan, 6, 3.6), &[(0.20, 0.96, 3.6, Spiny)], &[(0.24, 0.28, 3.4, Quills), (0.44, 0.96, 2.4, Even)], (0.24, 7), (0.10, 0.45, 2), Plain),
        Shape::Mudskipper => f(33, (HEAD, 4.0), (HEAD, 4.4), (Fan, 7, 4.2), &[(0.28, 0.46, 6.0, Round), (0.54, 0.86, 3.6, Even)], &[(0.58, 0.84, 2.0, Even)], (0.24, 9), (0.11, 1.15, 2), Wide(4)),
        Shape::Sculpin => f(31, (HEAD, 5.6), (HEAD, 4.8), (Fan, 7, 4.6), &[(0.30, 0.48, 3.6, Spiny), (0.50, 0.90, 4.2, Round)], &[(0.54, 0.90, 3.6, Round)], (0.24, 11), (0.13, 0.5, 2), Wide(6)),
        Shape::Toadfish => f(33, (TAPER, 7.6), (TAPER, 7.0), (Fan, 7, 4.4), &[(0.44, 0.96, 3.4, Even)], &[(0.50, 0.96, 3.0, Even)], (0.28, 9), (0.13, 0.5, 2), Teeth),
        Shape::Lumpfish => f(26, (BLUNT, 9.4), (BLUNT, 7.8), (Fan, 7, 5.0), &[(0.20, 0.50, 2.4, Spiny), (0.66, 0.90, 4.6, Round)], &[(0.66, 0.90, 4.2, Round)], (0.30, 8), (0.13, 0.15, 2), Plain),
        Shape::Scorpionfish => f(31, (DEEP, 7.0), (FISH, 6.4), (Fan, 7, 5.6), &[(0.24, 0.60, 5.0, Spiny), (0.62, 0.84, 4.6, Round)], &[(0.34, 0.46, 4.0, Soft), (0.66, 0.82, 4.2, Round)], (0.26, 8), (0.14, 0.25, 3), Wide(6)),
        Shape::Gurnard => f(34, (TAPER, 5.4), (TAPER, 4.2), (Fork, 7, 5.0), &[(0.26, 0.42, 4.8, Spiny), (0.48, 0.92, 3.4, Even)], &[(0.16, 0.28, 5.0, Quills), (0.50, 0.92, 2.8, Even)], (0.24, 13), (0.12, 0.5, 2), Jaw(0)),
        Shape::Flatfish => f(33, (DISC, 9.0), (DISC, 9.0), (Fan, 7, 5.0), &[(0.08, 0.94, 3.0, Even)], &[(0.16, 0.94, 3.0, Even)], (0.32, 6), (0.12, 0.25, 2), Plain),
        Shape::Grouper => f(33, (DEEP, 8.0), (FISH, 7.2), (Fan, 7, 6.4), &[(0.28, 0.60, 3.8, Spiny), (0.60, 0.86, 4.6, Round)], &[(0.36, 0.46, 3.8, Soft), (0.66, 0.84, 4.2, Round)], (0.28, 7), (0.14, 0.25, 2), Wide(7)),
        Shape::Wolffish => f(38, (TAPER, 6.6), (TAPER, 5.6), (Fan, 5, 2.8), &[(0.16, 0.97, 3.6, Even)], &[(0.42, 0.97, 2.6, Even)], (0.20, 9), (0.09, 0.4, 2), Teeth),
        Shape::Blobfish => bent(0.3, f(35, (TAPER, 9.0), (TAPER, 9.4), (Fan, 5, 2.6), &[(0.42, 0.97, 2.8, Even)], &[(0.46, 0.97, 2.6, Even)], (0.28, 8), (0.12, 0.35, 2), Wide(6))),
        Shape::Sturgeon => f(38, (SNOUT, 5.0), (SNOUT, 3.8), (Heel, 10, 9.0), &[(0.74, 0.88, 3.8, Soft)], &[(0.62, 0.70, 2.4, Soft), (0.80, 0.88, 2.4, Soft)], (0.28, 6), (0.18, 0.3, 1), Barbels),
        Shape::Paddlefish => f(28, (FISH, 5.6), (FISH, 5.6), (Heel, 9, 8.4), &[(0.66, 0.84, 4.0, Soft)], &[(0.56, 0.64, 2.6, Soft), (0.72, 0.86, 3.4, Soft)], (0.34, 5), (0.07, 0.1, 1), Bill(11)),

        // Long ones
        Shape::Eel => bent(1.0, f(44, (EEL, 2.9), (EEL, 2.8), (Tail::None, 0, 0.0), &[(0.28, 1.0, 2.0, Even)], &[(0.42, 1.0, 1.8, Even)], (0.15, 4), (0.06, 0.2, 1), Wide(3))),
        Shape::Moray => bent(1.1, f(43, (EEL, 4.6), (EEL, 4.0), (Tail::None, 0, 0.0), &[(0.12, 1.0, 2.6, Even)], &[(0.50, 1.0, 1.6, Even)], (0.0, 0), (0.07, 0.3, 2), Teeth)),
        Shape::Ribbon => bent(0.8, f(46, (EEL, 2.4), (EEL, 2.4), (Tail::None, 0, 0.0), &[(0.03, 0.10, 6.0, Quills), (0.05, 1.0, 2.0, Even)], &[(0.14, 0.16, 6.0, Quills)], (0.10, 2), (0.05, 0.1, 2), Plain)),
        Shape::Bichir => bent(0.4, f(40, (TUBE, 3.8), (TUBE, 3.6), (Fan, 6, 4.0), &[(0.26, 0.94, 3.6, Quills), (0.26, 0.94, 1.6, Even)], &[(0.70, 0.78, 3.0, Soft)], (0.17, 6), (0.08, 0.4, 1), Wide(4))),
        Shape::Lungfish => bent(0.5, f(43, (EEL, 4.4), (EEL, 4.2), (Tail::None, 0, 0.0), &[(0.46, 1.0, 2.6, Even)], &[(0.17, 0.19, 7.0, Quills), (0.60, 0.62, 6.0, Quills), (0.66, 1.0, 2.0, Even)], (0.0, 0), (0.08, 0.3, 1), Wide(4))),
        Shape::Knifefish => f(44, (TAPER, 5.6), (TAPER, 5.0), (Tail::None, 0, 0.0), &[(0.40, 0.44, 2.6, Quills)], &[(0.18, 0.98, 4.0, Even)], (0.18, 4), (0.08, 0.1, 1), Plain),
        Shape::Grenadier => f(45, (TAPER, 6.4), (TAPER, 5.4), (Tail::None, 0, 0.0), &[(0.20, 0.28, 5.4, Soft), (0.38, 0.98, 1.6, Even)], &[(0.28, 0.98, 2.6, Even)], (0.19, 5), (0.08, 0.2, 3), Chin),
        Shape::Chimaera => f(44, (TAPER, 6.2), (TAPER, 5.8), (Tail::None, 0, 0.0), &[(0.22, 0.34, 6.4, Soft), (0.40, 0.88, 2.4, Even)], &[(0.46, 0.54, 3.0, Soft)], (0.20, 13), (0.08, 0.2, 3), Plain),
        Shape::Pipefish => f(45, (NEEDLE, 1.9), (NEEDLE, 1.9), (Fan, 3, 2.0), &[(0.48, 0.64, 2.2, Even)], BARE, (0.30, 2), (0.20, 0.0, 1), Plain),
        Shape::Needlefish => f(41, (NEEDLE, 3.0), (NEEDLE, 3.0), (Fork, 7, 5.6), &[(0.80, 0.94, 3.2, Soft)], &[(0.78, 0.94, 3.4, Soft)], (0.34, 4), (0.25, 0.1, 2), Teeth),
        Shape::Barracuda => f(39, (PIKE, 3.9), (PIKE, 3.8), (Fork, 9, 7.0), &[(0.42, 0.52, 3.6, Spiny), (0.72, 0.82, 3.4, Soft)], &[(0.38, 0.46, 2.4, Soft), (0.72, 0.82, 3.2, Soft)], (0.28, 5), (0.15, 0.25, 2), Teeth),
        Shape::Viperfish => bent(0.5, f(40, (TAPER, 4.0), (TAPER, 4.2), (Fork, 6, 4.2), &[(0.18, 0.20, 8.0, Quills), (0.86, 0.96, 2.6, Soft)], &[(0.84, 0.96, 2.6, Soft)], (0.20, 3), (0.07, 0.25, 2), Teeth)),
        Shape::Lancetfish => f(39, (PIKE, 3.8), (PIKE, 3.6), (Fork, 8, 6.4), &[(0.18, 0.84, 7.0, Round)], &[(0.44, 0.50, 2.4, Soft), (0.78, 0.88, 2.8, Soft)], (0.22, 5), (0.11, 0.2, 2), Teeth),

        // Of the cold and the deep
        Shape::Cod => f(36, (HEAD, 5.6), (HEAD, 5.6), (Square, 7, 5.6), &[(0.26, 0.42, 4.4, Soft), (0.45, 0.66, 3.6, Soft), (0.70, 0.90, 3.2, Soft)], &[(0.24, 0.32, 2.8, Soft), (0.44, 0.64, 3.2, Soft), (0.68, 0.88, 2.8, Soft)], (0.26, 6), (0.13, 0.2, 2), Chin),
        Shape::Roughy => f(28, (DEEP, 8.6), (DEEP, 7.8), (Fork, 9, 7.6), &[(0.38, 0.70, 3.8, Spiny)], &[(0.38, 0.48, 3.0, Spiny), (0.64, 0.84, 3.0, Soft)], (0.30, 6), (0.16, 0.1, 3), Wide(6)),
        Shape::Fangtooth => f(28, (BLUNT, 9.6), (BLUNT, 8.2), (Fork, 7, 5.0), &[(0.44, 0.74, 3.6, Soft)], &[(0.72, 0.88, 2.6, Soft)], (0.40, 5), (0.20, 0.5, 1), Teeth),
        Shape::Barreleye => f(30, (BLUNT, 7.4), (BLUNT, 6.2), (Fork, 8, 6.6), &[(0.60, 0.80, 4.0, Soft)], &[(0.40, 0.56, 4.4, Trail), (0.72, 0.88, 3.0, Soft)], (0.32, 7), (0.20, 0.45, 3), Jaw(1)),
        Shape::Tripod => f(34, (TUBE, 3.0), (TUBE, 3.0), (Fork, 7, 5.0), &[(0.44, 0.58, 4.4, Soft)], &[(0.36, 0.38, 10.5, Quills), (0.94, 0.96, 10.5, Quills), (0.62, 0.72, 2.4, Soft)], (0.24, 4), (0.08, 0.1, 1), Wide(5)),
        Shape::Lobefin => f(35, (TUBE, 6.6), (TUBE, 6.4), (Fan, 8, 6.4), &[(0.30, 0.44, 5.0, Spiny), (0.62, 0.74, 5.0, Round)], &[(0.42, 0.54, 5.4, Round), (0.68, 0.80, 5.4, Round)], (0.27, 9), (0.13, 0.25, 2), Wide(5)),
        Shape::Dory => f(28, (DISC, 9.8), (DISC, 9.6), (Fan, 7, 4.4), &[(0.28, 0.56, 4.4, Quills), (0.28, 0.56, 2.8, Even), (0.62, 0.92, 2.6, Even)], &[(0.36, 0.48, 3.0, Spiny), (0.62, 0.92, 2.4, Even)], (0.34, 4), (0.20, 0.35, 2), Jaw(2)),
        Shape::Opah => f(31, (DISC, 10.8), (DISC, 10.4), (Moon, 8, 9.0), &[(0.30, 0.46, 3.4, Sickle), (0.50, 0.92, 1.4, Even)], &[(0.40, 0.52, 3.4, Sickle), (0.60, 0.92, 1.4, Even)], (0.32, 8), (0.16, 0.15, 3), Plain),

        // Of the reef
        Shape::Damsel => f(25, (DEEP, 7.8), (DEEP, 7.4), (Fork, 9, 7.4), &[(0.30, 0.86, 3.6, Round)], &[(0.38, 0.48, 4.0, Trail), (0.62, 0.86, 3.8, Round)], (0.30, 5), (0.15, 0.15, 2), Plain),
        Shape::Clownfish => f(27, (DEEP, 6.6), (FISH, 6.2), (Fan, 8, 5.6), &[(0.28, 0.56, 3.0, Even), (0.58, 0.88, 4.2, Round)], &[(0.34, 0.46, 4.0, Round), (0.64, 0.86, 3.8, Round)], (0.30, 7), (0.14, 0.15, 2), Plain),
        Shape::Basslet => f(27, (FISH, 5.0), (FISH, 5.0), (Fork, 11, 8.0), &[(0.26, 0.86, 4.0, Trail)], &[(0.34, 0.44, 4.4, Trail), (0.62, 0.86, 3.8, Trail)], (0.28, 5), (0.14, 0.1, 2), Plain),
        Shape::Butterflyfish => f(28, (SNOUT, 10.4), (SNOUT, 9.8), (Square, 6, 5.0), &[(0.34, 0.96, 3.0, Spiny)], &[(0.40, 0.48, 3.0, Soft), (0.62, 0.96, 3.0, Round)], (0.38, 5), (0.23, 0.15, 2), Plain),
        Shape::Bannerfish => f(26, (SNOUT, 9.4), (SNOUT, 9.6), (Square, 6, 5.0), &[(0.36, 0.48, 9.0, Trail), (0.46, 0.96, 3.0, Even)], &[(0.40, 0.48, 3.0, Soft), (0.62, 0.96, 3.4, Round)], (0.40, 5), (0.24, 0.15, 2), Plain),
        Shape::ReefAngel => f(28, (DISC, 9.6), (DISC, 9.4), (Fan, 7, 5.4), &[(0.26, 0.94, 4.4, Trail)], &[(0.34, 0.42, 4.0, Trail), (0.56, 0.94, 4.4, Trail)], (0.30, 6), (0.16, 0.15, 2), Plain),
        Shape::Tang => f(30, (DISC, 9.0), (DISC, 8.8), (Moon, 8, 8.4), &[(0.24, 0.92, 3.2, Even)], &[(0.34, 0.42, 2.8, Soft), (0.44, 0.92, 3.0, Even)], (0.28, 6), (0.15, 0.35, 2), Plain),
        Shape::Foxface => f(30, (SNOUT, 8.8), (SNOUT, 8.0), (Square, 7, 6.0), &[(0.30, 0.92, 4.4, Spiny)], &[(0.38, 0.46, 2.8, Spiny), (0.58, 0.92, 3.6, Spiny)], (0.36, 5), (0.20, 0.2, 2), Plain),
        Shape::Triggerfish => f(31, (SNOUT, 8.6), (SNOUT, 8.8), (Square, 8, 7.0), &[(0.34, 0.42, 5.0, Quills), (0.60, 0.88, 5.0, Soft)], &[(0.46, 0.50, 2.4, Quills), (0.62, 0.88, 4.8, Soft)], (0.38, 4), (0.29, 0.5, 2), Beak),
        Shape::Filefish => f(32, (SNOUT, 8.0), (SNOUT, 8.4), (Fan, 8, 6.0), &[(0.29, 0.31, 7.0, Quills), (0.56, 0.90, 3.0, Even)], &[(0.58, 0.90, 3.0, Even)], (0.38, 4), (0.27, 0.5, 2), Beak),
        Shape::Boxfish => f(31, (BOX, 8.4), (BOX, 7.8), (Fan, 8, 5.0), &[(0.68, 0.84, 4.4, Round)], &[(0.70, 0.84, 4.0, Round)], (0.34, 5), (0.16, 0.4, 2), Beak),
        Shape::Wrasse => f(34, (TUBE, 5.2), (TUBE, 5.0), (Fan, 7, 5.4), &[(0.26, 0.92, 2.8, Even)], &[(0.32, 0.40, 2.6, Soft), (0.54, 0.92, 2.6, Even)], (0.25, 6), (0.12, 0.2, 2), Plain),
        Shape::Birdwrasse => f(31, (TUBE, 5.2), (TUBE, 5.0), (Square, 7, 5.6), &[(0.26, 0.92, 2.8, Even)], &[(0.32, 0.40, 2.6, Soft), (0.54, 0.92, 2.6, Even)], (0.27, 6), (0.11, 0.2, 2), Bill(6)),
        Shape::Napoleon => f(33, (BLUNT, 10.4), (DEEP, 8.4), (Fan, 7, 6.0), &[(0.34, 0.92, 2.6, Trail)], &[(0.36, 0.46, 3.6, Soft), (0.58, 0.92, 2.8, Trail)], (0.28, 7), (0.16, 0.05, 2), Jaw(0)),
        Shape::Parrotfish => f(32, (BLUNT, 7.0), (BLUNT, 6.6), (Moon, 7, 7.0), &[(0.26, 0.92, 2.8, Even)], &[(0.32, 0.42, 3.0, Soft), (0.54, 0.92, 2.8, Even)], (0.26, 7), (0.14, 0.25, 2), Beak),
        Shape::Squirrelfish => f(28, (DEEP, 6.8), (FISH, 6.2), (Fork, 10, 8.0), &[(0.28, 0.58, 4.4, Spiny), (0.62, 0.78, 6.0, Soft)], &[(0.36, 0.46, 3.4, Soft), (0.62, 0.78, 4.4, Soft)], (0.30, 5), (0.15, 0.1, 3), Plain),
        Shape::Snapper => f(31, (DEEP, 7.2), (FISH, 5.6), (Fork, 9, 7.4), &[(0.28, 0.84, 3.6, Spiny)], &[(0.36, 0.46, 3.4, Soft), (0.66, 0.82, 3.2, Soft)], (0.27, 7), (0.16, 0.3, 2), Wide(5)),
        Shape::Seabream => f(29, (DISC, 8.4), (FISH, 6.8), (Fork, 9, 7.8), &[(0.28, 0.88, 3.2, Spiny)], &[(0.38, 0.48, 3.4, Soft), (0.66, 0.86, 2.8, Soft)], (0.28, 9), (0.15, 0.3, 3), Plain),
        Shape::Goatfish => f(32, (DEEP, 5.4), (HEAD, 4.0), (Fork, 9, 7.0), &[(0.28, 0.44, 4.8, Spiny), (0.60, 0.76, 3.6, Soft)], &[(0.32, 0.42, 3.0, Soft), (0.64, 0.78, 2.8, Soft)], (0.26, 6), (0.14, 0.3, 2), Chin),
        Shape::Drum => f(33, (DEEP, 6.8), (FISH, 4.8), (Square, 7, 5.8), &[(0.28, 0.44, 4.8, Spiny), (0.46, 0.90, 3.4, Soft)], &[(0.32, 0.42, 3.4, Soft), (0.66, 0.76, 3.2, Soft)], (0.26, 7), (0.13, 0.2, 2), Chin),
        Shape::Mullet => f(34, (TUBE, 4.8), (TUBE, 5.0), (Fork, 9, 7.0), &[(0.38, 0.48, 4.0, Spiny), (0.72, 0.82, 3.6, Soft)], &[(0.38, 0.46, 2.8, Soft), (0.70, 0.82, 3.4, Soft)], (0.22, 5), (0.10, 0.1, 2), Plain),
        Shape::Bonefish => f(35, (SNOUT, 5.0), (FISH, 4.8), (Fork, 9, 7.8), &[(0.44, 0.58, 4.4, Soft)], &[(0.50, 0.58, 2.6, Soft), (0.80, 0.88, 2.2, Soft)], (0.26, 5), (0.15, 0.1, 2), Plain),
        Shape::Milkfish => f(33, (FISH, 5.8), (FISH, 6.2), (Fork, 11, 10.0), &[(0.48, 0.60, 5.4, Trail)], &[(0.48, 0.56, 2.8, Soft), (0.72, 0.86, 3.2, Soft)], (0.24, 6), (0.11, 0.1, 3), Jaw(1)),
        Shape::Firefish => f(28, (TUBE, 3.0), (TUBE, 3.0), (Fan, 8, 5.0), &[(0.25, 0.28, 11.0, Quills), (0.42, 0.94, 3.6, Even)], &[(0.50, 0.94, 3.4, Even)], (0.26, 4), (0.13, 0.2, 2), Plain),
        Shape::Dragonet => f(27, (HEAD, 5.4), (HEAD, 4.0), (Fan, 9, 6.0), &[(0.28, 0.44, 7.0, Trail), (0.50, 0.90, 5.0, Round)], &[(0.26, 0.44, 5.4, Round), (0.56, 0.88, 4.0, Round)], (0.30, 8), (0.16, 0.7, 2), Plain),
        Shape::Lionfish => f(27, (DEEP, 6.0), (FISH, 5.6), (Fan, 8, 6.0), &[(0.18, 0.66, 8.5, Quills), (0.68, 0.90, 5.0, Round)], &[(0.20, 0.60, 8.0, Quills), (0.68, 0.88, 4.6, Round)], (0.28, 15), (0.16, 0.25, 2), Wide(5)),

        // Of the open sea
        Shape::Tuna => f(33, (FAST, 6.8), (FAST, 6.6), (Moon, 7, 10.0), &[(0.32, 0.46, 3.6, Sickle), (0.54, 0.62, 5.0, Sickle), (0.68, 0.96, 1.4, Quills)], &[(0.34, 0.42, 2.8, Soft), (0.58, 0.66, 5.0, Sickle), (0.70, 0.96, 1.4, Quills)], (0.27, 8), (0.13, 0.05, 2), Plain),
        Shape::Mackerel => f(37, (FAST, 4.6), (FAST, 4.4), (Moon, 7, 7.6), &[(0.28, 0.44, 4.0, Spiny), (0.56, 0.66, 3.0, Sickle), (0.70, 0.96, 1.4, Quills)], &[(0.30, 0.36, 2.2, Soft), (0.58, 0.68, 3.0, Sickle), (0.70, 0.96, 1.4, Quills)], (0.23, 4), (0.12, 0.05, 2), Wide(4)),
        Shape::Jack => f(31, (DEEP, 7.4), (FAST, 6.2), (Moon, 9, 9.0), &[(0.30, 0.40, 2.8, Spiny), (0.46, 0.94, 4.4, Sickle)], &[(0.36, 0.44, 2.6, Soft), (0.52, 0.94, 4.0, Sickle)], (0.27, 9), (0.14, 0.1, 2), Plain),
        Shape::Lookdown => f(27, (BLUNT, 10.4), (BLUNT, 9.0), (Moon, 8, 8.0), &[(0.40, 0.90, 7.0, Sickle)], &[(0.44, 0.90, 7.0, Sickle)], (0.32, 7), (0.18, 0.15, 2), Jaw(0)),
        Shape::Pomfret => f(27, (DISC, 9.4), (DISC, 9.0), (Moon, 9, 9.6), &[(0.38, 0.92, 5.0, Sickle)], &[(0.42, 0.92, 5.0, Sickle)], (0.30, 8), (0.15, 0.15, 2), Plain),
        Shape::Roosterfish => f(32, (DEEP, 6.8), (FAST, 6.0), (Moon, 8, 9.0), &[(0.30, 0.56, 9.5, Quills), (0.58, 0.94, 3.0, Sickle)], &[(0.36, 0.44, 2.6, Soft), (0.56, 0.94, 3.0, Sickle)], (0.27, 7), (0.14, 0.15, 2), Plain),
        Shape::Cobia => f(37, (HEAD, 4.6), (HEAD, 4.8), (Moon, 8, 7.6), &[(0.30, 0.46, 1.6, Quills), (0.48, 0.92, 4.6, Sickle)], &[(0.60, 0.92, 4.0, Sickle)], (0.24, 9), (0.11, 0.1, 2), Wide(4)),
        Shape::Dolphinfish => f(37, (TAPER, 8.0), (TAPER, 6.0), (Fork, 9, 9.0), &[(0.08, 0.97, 3.4, Even)], &[(0.26, 0.34, 3.6, Soft), (0.44, 0.97, 2.0, Even)], (0.22, 7), (0.10, 0.0, 2), Wide(3)),
        Shape::Remora => f(38, (TUBE, 3.6), (TUBE, 3.8), (Square, 7, 5.0), &[(0.02, 0.28, 1.6, Spiny), (0.60, 0.92, 3.4, Soft)], &[(0.28, 0.36, 2.4, Soft), (0.60, 0.92, 3.4, Soft)], (0.26, 6), (0.12, 0.0, 1), Jaw(1)),
        Shape::Flyingfish => f(33, (FISH, 3.8), (FISH, 4.0), (Fork, 9, 7.6), &[(0.72, 0.88, 3.0, Soft)], &[(0.60, 0.70, 5.0, Trail)], (0.24, 20), (0.11, 0.1, 3), Plain),
        Shape::Swordfish => f(30, (FAST, 5.8), (FAST, 5.4), (Moon, 7, 11.0), &[(0.18, 0.46, 8.0, Sickle), (0.90, 0.95, 1.4, Soft)], &[(0.26, 0.28, 6.0, Quills), (0.64, 0.78, 4.0, Sickle)], (0.24, 9), (0.09, 0.1, 2), Bill(11)),
        Shape::Sailfish => f(30, (FAST, 4.6), (FAST, 4.6), (Moon, 7, 10.0), &[(0.14, 0.84, 9.5, Round), (0.90, 0.95, 1.4, Soft)], &[(0.26, 0.28, 8.0, Quills), (0.66, 0.78, 3.6, Sickle)], (0.24, 7), (0.09, 0.1, 2), Bill(11)),
        Shape::Shark => f(38, (FAST, 5.4), (FAST, 4.8), (Heel, 9, 10.0), &[(0.36, 0.52, 6.8, Sickle), (0.80, 0.86, 1.8, Sickle)], &[(0.64, 0.72, 2.4, Sickle), (0.82, 0.88, 1.6, Sickle)], (0.28, 13), (0.12, 0.2, 1), Wide(6)),
        Shape::WhaleShark => f(39, (TUBE, 6.4), (TUBE, 5.8), (Heel, 9, 11.0), &[(0.54, 0.68, 5.4, Sickle), (0.84, 0.90, 2.0, Sickle)], &[(0.64, 0.74, 2.6, Sickle)], (0.26, 15), (0.09, 0.0, 1), Wide(3)),
        Shape::Thresher => f(28, (FAST, 5.4), (FAST, 5.0), (Heel, 19, 12.5), &[(0.36, 0.54, 6.0, Sickle)], &[(0.66, 0.78, 2.6, Sickle)], (0.28, 12), (0.13, 0.2, 2), Plain),
        Shape::Hammerhead => f(36, (FAST, 5.0), (FAST, 4.6), (Heel, 9, 10.0), &[(0.32, 0.48, 8.4, Sickle), (0.80, 0.86, 1.8, Sickle)], &[(0.64, 0.72, 2.4, Sickle), (0.82, 0.88, 1.8, Sickle)], (0.28, 11), (0.12, 0.2, 0), Plain),
        Shape::Goblin => f(36, (TUBE, 4.4), (TUBE, 4.4), (Heel, 10, 7.0), &[(0.42, 0.52, 3.4, Round), (0.68, 0.76, 3.0, Round)], &[(0.56, 0.66, 3.4, Round), (0.74, 0.86, 3.0, Round)], (0.30, 7), (0.13, 0.2, 1), Teeth),
        _ => None,
    }
}

/// Builds a fish from its numbers, looking to the left.
fn build(shape: Shape, f: &Form) -> Model {
    let before = match f.nose {
        Nose::Bill(n) | Nose::Jaw(n) => n,
        Nose::Barbels => 3,
        _ => 0,
    };
    let x0 = before + (W - f.len - f.tail.1 - before) / 2;
    // Room for the fins above and below decides where the middle is.
    let tallest = |fins: &[(f32, f32, f32, Ray)], body: (Curve, f32)| {
        let fin = |&(from, to, h, _): &(f32, f32, f32, Ray)| h + at(&body.0, (from + to) / 2.0) * body.1;
        fins.iter().map(fin).fold(body.1, f32::max).max(f.tail.2)
    };
    let (over, below) = (tallest(f.back, f.up), tallest(f.under, f.down));
    let cy = ((H - 1) as f32 / 2.0 + (over - below) / 2.0).clamp(8.0, 21.0);
    let mid = |along: f32| cy + (along * 8.0 + 0.6).sin() * 3.0 * f.wave * (along * 2.5).min(1.0);
    let top = |along: f32| mid(along) - (at(&f.up.0, along) * f.up.1).max(0.5);
    let bottom = |along: f32| mid(along) + (at(&f.down.0, along) * f.down.1).max(0.5);
    let along_of = |x: i32| (x - x0) as f32 / (f.len - 1) as f32;
    let eye = (x0 + (f.len as f32 * f.eye.0).round() as i32, (mid(f.eye.0) - at(&f.up.0, f.eye.0) * f.up.1 * (0.15 + f.eye.1)).round() as i32);
    let mut m = Model::new(eye);
    m.head = (f.eye.0 + 0.10).min(0.30);

    tail(&mut m, f, x0 + f.len, mid(1.0));
    for (fins, sign) in [(f.back, -1.0f32), (f.under, 1.0)] {
        for &(from, to, high, ray) in fins {
            fin(&mut m, (from, to, high, ray), sign, x0, f.len, &|a| if sign < 0.0 { top(a) } else { bottom(a) });
        }
    }
    if let Nose::Bill(n) = f.nose {
        let (x, y) = (x0 as f32, cy + 0.4);
        let thick: f32 = if shape == Shape::Paddlefish { 1.7 } else if shape == Shape::Birdwrasse { 1.1 } else { 0.5 };
        m.tube(Body, &[(x + 4.0, y, thick.max(1.2)), (x, y, thick), (x - n as f32, y, thick * 0.9)]);
    }
    for x in x0..x0 + f.len {
        let a = along_of(x);
        for y in top(a).round() as i32..=bottom(a).round() as i32 {
            m.set(x, y, Body);
        }
    }

    face(&mut m, f, shape, x0, mid(0.0), eye);
    if f.side.1 > 0 {
        // The fin on the side points back and down.
        let (x, long) = (x0 + (f.len as f32 * f.side.0) as i32, f.side.1);
        let y = mid(f.side.0) + at(&f.down.0, f.side.0) * f.down.1 * if long > 10 { 0.45 } else { 0.25 };
        let (wide, fall) = if shape == Shape::Flyingfish { (0.30, -0.42) } else if long > 10 { (0.26, 0.55) } else { (0.42, 0.28) };
        for dx in 0..long {
            let t = dx as f32 / long as f32;
            let half = (1.0 - (t * 1.5 - 0.6).powi(2)).max(0.2).sqrt() * long as f32 * wide * 0.8;
            let middle = y + dx as f32 * fall;
            for py in (middle - half).round() as i32..=(middle + half).round() as i32 {
                let part = if matches!(m.at(x + dx, py), Body | Side | Line) { Side } else { Fin };
                m.set(x + dx, py, part);
            }
        }
    }
    m.flat = shape == Shape::Flatfish;
    m
}

fn tail(m: &mut Model, f: &Form, x: i32, cy: f32) {
    let (kind, len, reach) = f.tail;
    let root = (at(&f.up.0, 1.0) * f.up.1).max(0.8);
    let mut column = |dx: i32, from: f32, to: f32| {
        for y in (cy + from).round() as i32..=(cy + to).round() as i32 {
            m.set(x + dx, y, Fin);
        }
    };
    for dx in -1..len {
        let t = dx.max(0) as f32 / (len - 1).max(1) as f32;
        match kind {
            Tail::None => {}
            Tail::Fork => {
                let (out, notch) = (root + t * (reach - root), (t - 0.35).max(0.0) * reach * 1.05);
                column(dx, -out, -notch);
                column(dx, notch, out);
            }
            Tail::Fan => {
                let out = root + (t * 1.6).min(1.0).sqrt() * (reach - root) - (t - 0.7).max(0.0) * reach * 1.3;
                column(dx, -out, out);
            }
            Tail::Square => {
                let (out, notch) = (root + t * (reach - root), (t - 0.8).max(0.0) * reach * 1.8);
                column(dx, -out, -notch);
                column(dx, notch, out);
            }
            Tail::Moon => {
                let out = root + t.powf(0.8) * (reach - root);
                let notch = (out - 2.6 + t).max(0.0) * (t * 2.2).min(1.0);
                column(dx, -out, -notch);
                column(dx, notch, out);
            }
            Tail::Shark => {
                column(dx, -root - t * (reach - root), -t * (reach - 2.4) + root * (1.0 - t));
                if t < 0.62 {
                    column(dx, 0.0, root + t * reach * 0.8 - (t - 0.36).max(0.0) * reach * 2.4);
                }
            }
            Tail::Veil => {
                let wave = (t * 5.0).sin() * 1.0;
                let (out, notch) = (root + t.sqrt() * (reach - root), (t - 0.55).max(0.0) * reach * 1.1);
                column(dx, -out + wave, -notch + wave);
                column(dx, notch + wave, out + wave);
            }
        }
    }
}

/// A fin on the edge of the body. `sign` is -1 on the back and 1 below.
fn fin(m: &mut Model, (from, to, high, ray): (f32, f32, f32, Ray), sign: f32, x0: i32, len: i32, edge: &dyn Fn(f32) -> f32) {
    let place = |a: f32| x0 as f32 + a * (len - 1) as f32;
    let (left, right) = (place(from).round(), place(to).round().max(place(from).round() + 1.0));
    let wide = right - left;
    match ray {
        Sickle => {
            let base = |t: f32| (left + wide * t, edge(from + (to - from) * t) - sign);
            let (a, b, low) = (base(0.0), base(1.0), base(0.45));
            let lean = wide.min(high * 1.1);
            let tip = (a.0 + lean, a.1 + sign * (high + 1.0));
            m.poly(Fin, &[a, tip, (tip.0 + 1.5, tip.1), (low.0 + 1.0, low.1 + sign * 2.4), (b.0, b.1 + sign * 1.6), (b.0, b.1 - sign)]);
            m.lines(Fin, &[&[(a.0 as i32, a.1 as i32), (tip.0 as i32, tip.1 as i32)]]);
        }
        Quills => {
            let many = (wide / 3.0).floor().max(1.0) as i32;
            for n in 0..many {
                let t = n as f32 / many as f32;
                let (x, y) = (left + wide * t, edge(from + (to - from) * t));
                let h = high * (1.0 - t * 0.35);
                m.lines(Fin, &[&[(x as i32, (y - sign) as i32), ((x + h * 0.45).round() as i32, (y + sign * h).round() as i32)]]);
            }
        }
        _ => {
            let extra = if ray == Trail { high as i32 / 2 } else { 0 };
            for dx in 0..=wide as i32 + extra {
                let t = dx as f32 / wide;
                let h = high
                    * match ray {
                        Soft => (t * 4.0 + 0.3).min(1.0) * (1.0 - t * 0.6),
                        Spiny => (t * 5.0 + 0.4).min(1.0) * (1.0 - t * 0.4) * if dx % 3 == 1 { 0.66 } else { 1.0 },
                        Round => (t * std::f32::consts::PI).sin().max(0.0).powf(0.6).max(0.2),
                        Trail => 0.3 + 0.7 * t.min(1.0),
                        _ => (t * 5.0 + 0.4).min(1.0) * ((1.0 - t) * 6.0 + 0.4).min(1.0) * if dx % 4 == 3 { 0.75 } else { 1.0 },
                    };
                let y = edge((from + (to - from) * t).min(1.0));
                // Behind its root the tip hangs free.
                let start = if t > 1.0 { h * (0.45 + (t - 1.0) * wide / extra.max(1) as f32 * 0.5) } else { -1.0 };
                let (a, b) = (y + sign * start, y + sign * h);
                for y in a.min(b).round() as i32..=a.max(b).round() as i32 {
                    m.set(left as i32 + dx, y, Fin);
                }
            }
        }
    }
}

fn face(m: &mut Model, f: &Form, shape: Shape, x0: i32, cy: f32, (ex, ey): (i32, i32)) {
    let mouth = cy.round() as i32 + 1;
    // The cover of the gills, or the slits of a shark.
    let gill = x0 + (f.len as f32 * (f.eye.0 + 0.11)) as i32 + 1;
    let reach = (at(&f.down.0, f.eye.0 + 0.1) * f.down.1 * 0.55) as i32;
    if f.tail.0 == Tail::Shark && f.side.1 > 6 {
        for n in 0..3 {
            m.lines(Line, &[&[(gill + n * 2, mouth - 2), (gill + n * 2, mouth + 1)]]);
        }
    } else if f.eye.2 > 1 {
        for dy in -reach..=reach {
            let x = gill - (dy.abs() == reach) as i32;
            if m.at(x, mouth - 1 + dy) == Body {
                m.set(x, mouth - 1 + dy, Line);
            }
        }
    }
    let mut stroke = |part: Part, dots: &[(i32, i32)]| {
        for &(dx, dy) in dots {
            m.set(x0 + dx, mouth + dy, part);
        }
    };
    match f.nose {
        Nose::Plain | Nose::Bill(_) => stroke(Line, &[(0, 0), (1, 0)]),
        Nose::Wide(n) => {
            for dx in 0..n {
                stroke(Line, &[(dx, (dx * 2 / n.max(1)).min(1))]);
            }
        }
        Nose::Barbels => {
            stroke(Line, &[(0, 0), (1, 0), (2, 1)]);
            stroke(Mark, &[(-1, 1), (-2, 2), (-3, 2), (1, 2), (0, 3), (0, 4), (-1, 5)]);
            if matches!(shape, Shape::Catfish) {
                stroke(Mark, &[(-1, -1), (-2, -2), (-3, -2), (4, 4), (4, 5), (3, 6)]);
            }
        }
        Nose::Chin => {
            stroke(Line, &[(0, 0), (1, 0), (2, 1)]);
            stroke(Mark, &[(3, 3), (3, 4), (2, 5), (2, 6)]);
        }
        Nose::Teeth => {
            let n = if matches!(shape, Shape::Gar | Shape::Needlefish) { 9 } else { 7 };
            for dx in 0..n {
                stroke(Ink, &[(dx, 0)]);
                if dx % 2 == 0 {
                    stroke(White, &[(dx, if dx % 4 == 0 { 1 } else { -1 })]);
                }
            }
            if shape == Shape::Viperfish || shape == Shape::Fangtooth {
                stroke(White, &[(0, 2), (0, 1), (2, -2), (4, 1), (4, 2)]);
            }
        }
        Nose::Beak => stroke(White, &[(0, -1), (1, -1), (0, 0), (1, 1), (0, 1)]),
        Nose::Jaw(n) => {
            if shape == Shape::Elephantnose {
                stroke(Body, &[(0, 1), (-1, 1), (-1, 2), (-2, 2), (-2, 3), (-3, 3), (-3, 4), (-4, 4), (-4, 5)]);
            } else {
                for dx in -n..3 {
                    stroke(if shape == Shape::Halfbeak && dx < -n + 2 { Mark } else { Body }, &[(dx, 1)]);
                }
            }
            stroke(Line, &[(0, 0), (1, 0), (2, 0)]);
        }
    }
    match (shape, f.eye.2) {
        (Shape::Hammerhead, _) => {
            // Its head is a bar across; one end with an eye looks at us.
            let x = x0 as f32 + 1.0;
            m.tube(Body, &[(x, cy - 6.0, 1.6), (x + 1.0, cy, 2.2), (x, cy + 6.0, 1.6)]);
            m.dots(White, &[(x0, cy as i32 - 7), (x0, cy as i32 + 7)]).dots(Ink, &[(x0, cy as i32 - 6), (x0, cy as i32 + 6)]);
        }
        (Shape::Goblin, _) => {
            m.poly(Body, &[(x0 as f32 + 7.0, cy - 4.5), (x0 as f32 - 6.0, cy - 3.0), (x0 as f32 - 6.0, cy - 2.0), (x0 as f32 + 5.0, cy)]);
            m.dots(Ink, &[(ex, ey)]).dots(White, &[(ex - 1, ey)]);
        }
        (Shape::Flatfish, _) => {
            for dy in [-2, 3] {
                m.dots(White, &[(ex, ey + dy), (ex + 1, ey + dy), (ex + 1, ey + dy + 1)]).dots(Ink, &[(ex, ey + dy + 1)]);
            }
        }
        (Shape::Barreleye, _) => {
            // A clear dome with eyes that look up.
            m.oval(Flesh, ex as f32 + 0.5, ey as f32, 4.0, 3.2);
            m.dots(Mark, &[(ex - 1, ey), (ex, ey), (ex + 1, ey), (ex - 1, ey + 1), (ex, ey + 1), (ex + 1, ey + 1)]).dots(Ink, &[(ex - 1, ey - 1), (ex, ey - 1), (ex + 1, ey - 1)]);
        }
        (Shape::Mudskipper, _) => {
            m.oval(Body, ex as f32, ey as f32, 2.4, 2.2);
            m.eye();
        }
        (_, 1) => {
            m.dots(Ink, &[(ex, ey)]).dots(White, &[(ex + 1, ey)]);
        }
        (_, 2) => {
            m.eye();
        }
        _ => {
            m.oval(White, ex as f32, ey as f32, 2.2, 2.2);
            m.dots(Ink, &[(ex - 1, ey), (ex, ey), (ex - 1, ey + 1), (ex, ey + 1), (ex, ey - 1), (ex + 1, ey)]);
        }
    }
    if shape == Shape::Sturgeon || shape == Shape::Seabream && f.eye.2 == 1 {
        // Bony plates.
        for dx in (10..f.len - 4).step_by(4) {
            let a = dx as f32 / (f.len - 1) as f32;
            let y = (cy - at(&f.up.0, a) * f.up.1).round() as i32;
            m.dots(Flesh, &[(x0 + dx, y - 1), (x0 + dx - 1, y), (x0 + dx, y), (x0 + dx + 1, y), (x0 + dx, cy as i32)]);
        }
    }
}

pub fn model(shape: Shape) -> Model {
    if let Some(form) = form(shape) {
        return build(shape, &form);
    }
    let mut m;
    match shape {
        Shape::Seahorse => {
            m = Model::new((21, 7));
            m.poly(Fin, &[(29.0, 11.0), (37.0, 9.0), (38.0, 14.0), (36.0, 18.0), (29.0, 18.0)]);
            m.poly(Fin, &[(21.0, 5.0), (20.0, 0.5), (23.0, 2.5), (25.0, 0.0), (26.5, 3.5), (30.0, 3.0), (27.0, 8.0)]);
            m.tube(Body, &[(13.0, 9.0, 1.2), (18.0, 8.0, 1.6), (22.0, 6.5, 3.6), (25.0, 9.0, 3.0), (27.0, 13.0, 4.4), (26.0, 17.0, 4.6)]);
            m.tube(Body, &[(26.0, 17.0, 4.6), (28.0, 21.0, 2.8), (28.0, 24.5, 2.0), (25.0, 27.0, 1.5), (21.0, 26.5, 1.2), (19.5, 23.5, 1.0), (22.0, 22.0, 0.9)]);
            m.lines(Line, &[&[(23, 12), (28, 13)], &[(22, 15), (29, 16)], &[(23, 18), (29, 19)], &[(26, 21), (30, 22)]]);
            m.eye();
            m.upright = true;
            m.head = 0.30;
        }
        Shape::Ray => {
            m = Model::new((12, 13));
            m.lines(Fin, &[&[(32, 15), (38, 16), (43, 14), (48, 11)], &[(32, 16), (38, 17), (43, 15)]]);
            m.poly(Body, &[
                (3.0, 15.0), (7.0, 11.0), (13.0, 8.5), (19.0, 5.0), (25.0, 1.0), (28.0, 1.0), (27.5, 6.0),
                (30.0, 10.0), (35.0, 14.0), (35.0, 16.5), (30.0, 20.5), (27.5, 24.5), (28.0, 29.0), (25.0, 29.0), (19.0, 25.5),
                (13.0, 22.0), (7.0, 19.5),
            ]);
            m.poly(Fin, &[(31.0, 11.0), (37.0, 9.0), (36.0, 13.5)]);
            m.poly(Fin, &[(31.0, 19.5), (37.0, 21.5), (36.0, 17.0)]);
            for y in [12, 18] {
                m.dots(White, &[(11, y), (12, y), (12, y + 1)]).dots(Ink, &[(11, y + 1), (10, y), (10, y + 1)]);
            }
            m.lines(Line, &[&[(16, 12), (16, 13)], &[(18, 12), (18, 13)], &[(16, 17), (16, 18)], &[(18, 17), (18, 18)]]);
            m.flat = true;
            m.head = 0.24;
        }
        Shape::Puffer => {
            m = Model::new((14, 12));
            for n in 0..16 {
                let (s, c) = (n as f32 * std::f32::consts::FRAC_PI_8 + 0.2).sin_cos();
                m.tube(Fin, &[(21.0 + c * 9.0, 15.0 + s * 9.0, 1.0), (21.0 + c * 13.0, 15.0 + s * 13.0, 0.5)]);
            }
            m.poly(Fin, &[(30.0, 13.0), (38.0, 9.0), (39.0, 15.0), (38.0, 21.0), (30.0, 17.0)]);
            m.oval(Body, 21.0, 15.0, 10.4, 10.2);
            m.lines(Line, &[&[(27, 13), (23, 15), (26, 18)], &[(26, 15), (27, 16)]]);
            m.eye().dots(Ink, &[(10, 16), (10, 17), (11, 18)]);
            m.head = 0.26;
        }
        Shape::Angler => {
            m = Model::new((20, 10));
            m.poly(Fin, &[(36.0, 14.0), (45.0, 7.0), (47.0, 10.0), (45.0, 15.0), (47.0, 21.0), (45.0, 24.0), (36.0, 18.0)]);
            m.poly(Fin, &[(29.0, 9.0), (33.0, 3.5), (37.0, 6.0), (38.0, 12.0)]);
            m.oval(Body, 26.0, 16.0, 13.0, 10.0);
            m.tube(Body, &[(11.0, 21.0, 1.6), (18.0, 24.0, 2.6), (26.0, 23.0, 3.0)]);
            m.tube(Body, &[(34.0, 16.0, 4.6), (39.0, 16.0, 2.4)]);
            m.poly(Ink, &[(8.0, 13.0), (15.0, 13.0), (25.0, 15.5), (25.0, 18.0), (17.0, 21.0), (11.0, 19.5), (8.0, 17.0)]);
            m.poly(Empty, &[(5.0, 12.0), (12.0, 13.5), (15.0, 17.0), (11.5, 19.0), (5.0, 18.0)]);
            m.dots(White, &[(14, 13), (14, 14), (17, 14), (17, 15), (20, 15), (20, 16), (12, 19), (12, 18), (15, 20), (15, 19), (18, 20), (18, 19), (21, 19)]);
            m.lines(Line, &[&[(20, 7), (17, 3), (12, 2), (8, 4)]]);
            m.dots(Mark, &[(7, 4), (7, 5), (8, 5), (6, 5), (6, 6), (7, 6), (8, 6), (7, 7)]).dots(White, &[(7, 5)]);
            m.poly(Fin, &[(27.0, 17.0), (33.0, 15.0), (34.0, 21.0)]);
            m.eye();
            m.head = 0.30;
        }
        Shape::Seadragon => {
            m = Model::new((11, 9));
            m.tube(Body, &[(1.0, 11.0, 0.5), (7.0, 10.0, 0.9), (11.0, 9.0, 2.2), (15.0, 13.0, 1.6), (21.0, 16.0, 3.2), (28.0, 16.0, 3.0), (35.0, 13.0, 1.5), (42.0, 15.0, 0.9), (47.0, 20.0, 0.6)]);
            for &(x, y, tx, ty) in &[(12.0f32, 8.0f32, 14.0f32, 2.0f32), (21.0, 14.0, 20.0, 5.0), (28.0, 14.0, 30.0, 4.0), (22.0, 18.0, 18.0, 26.0), (29.0, 18.0, 29.0, 27.0), (36.0, 13.0, 39.0, 6.0), (37.0, 14.0, 38.0, 22.0)] {
                m.tube(Fin, &[(x, y, 0.5), (tx, ty, 0.5)]);
                m.oval(Mark, tx, ty, 2.6, 1.7);
                m.oval(Mark, (x + tx) / 2.0 + 1.5, (y + ty) / 2.0, 1.6, 1.0);
            }
            m.eye();
            m.head = 0.28;
        }
        Shape::EagleRay => {
            m = Model::new((10, 13));
            m.lines(Fin, &[&[(32, 15), (40, 15), (48, 12)]]);
            m.poly(Body, &[(3.0, 15.0), (6.0, 12.0), (12.0, 11.0), (18.0, 7.0), (27.0, 1.0), (30.0, 1.0), (27.0, 8.0), (29.0, 13.0), (34.0, 15.0), (29.0, 17.0), (27.0, 22.0), (30.0, 29.0), (27.0, 29.0), (18.0, 23.0), (12.0, 19.0), (6.0, 18.0)]);
            m.poly(Fin, &[(30.0, 12.0), (35.0, 10.5), (34.0, 14.0)]).poly(Fin, &[(30.0, 18.0), (35.0, 19.5), (34.0, 16.0)]);
            for y in [12, 17] {
                m.dots(White, &[(9, y), (10, y)]).dots(Ink, &[(9, y + 1), (10, y + 1)]);
            }
            m.flat = true;
            m.head = 0.22;
        }
        Shape::Manta => {
            m = Model::new((9, 11));
            m.lines(Fin, &[&[(33, 15), (41, 15), (47, 13)]]);
            m.tube(Body, &[(11.0, 10.0, 1.8), (6.0, 9.0, 1.4), (2.0, 10.5, 0.9)]).tube(Body, &[(11.0, 20.0, 1.8), (6.0, 21.0, 1.4), (2.0, 19.5, 0.9)]);
            m.poly(Body, &[(8.0, 11.0), (13.0, 8.0), (20.0, 5.0), (31.0, 0.5), (34.0, 1.0), (28.0, 8.0), (30.0, 13.0), (35.0, 15.0), (30.0, 17.0), (28.0, 22.0), (34.0, 29.0), (31.0, 29.5), (20.0, 25.0), (13.0, 22.0), (8.0, 19.0)]);
            m.poly(Flesh, &[(15.0, 9.0), (21.0, 8.0), (20.0, 13.0)]).poly(Flesh, &[(15.0, 21.0), (21.0, 22.0), (20.0, 17.0)]);
            m.tube(Ink, &[(8.0, 13.0, 0.8), (8.0, 17.0, 0.8)]);
            m.dots(White, &[(10, 9), (10, 21)]).dots(Ink, &[(9, 9), (9, 21)]);
            m.flat = true;
            m.head = 0.18;
        }
        Shape::TorpedoRay => {
            m = Model::new((10, 12));
            m.tube(Body, &[(26.0, 15.0, 4.0), (36.0, 15.0, 2.2), (42.0, 15.0, 1.2)]);
            m.poly(Fin, &[(40.0, 15.0), (47.0, 9.0), (48.0, 21.0)]).oval(Fin, 33.0, 11.5, 2.4, 1.8).oval(Fin, 38.0, 12.0, 2.0, 1.6);
            m.oval(Fin, 27.0, 8.5, 5.0, 3.4).oval(Fin, 27.0, 21.5, 5.0, 3.4);
            m.oval(Body, 15.0, 15.0, 12.0, 12.4);
            for y in [12, 17] {
                m.dots(White, &[(9, y), (10, y)]).dots(Ink, &[(9, y + 1), (10, y + 1)]);
            }
            m.flat = true;
            m.head = 0.10;
        }
        Shape::Sawfish => {
            m = Model::new((20, 13));
            m.tube(Fin, &[(1.0, 15.0, 1.1), (16.0, 15.0, 1.6)]);
            for x in (2..16).step_by(3) {
                m.dots(White, &[(x, 12), (x, 13), (x, 17), (x, 18)]);
            }
            m.poly(Fin, &[(21.0, 12.0), (27.0, 5.0), (30.0, 6.0), (29.0, 13.0)]).poly(Fin, &[(21.0, 18.0), (27.0, 25.0), (30.0, 24.0), (29.0, 17.0)]);
            m.poly(Fin, &[(33.0, 14.0), (37.0, 9.0), (37.0, 14.0)]).poly(Fin, &[(33.0, 16.0), (37.0, 21.0), (37.0, 16.0)]);
            m.poly(Fin, &[(42.0, 15.0), (48.0, 7.0), (46.0, 15.0), (48.0, 20.0)]);
            m.tube(Body, &[(16.0, 15.0, 1.6), (20.0, 15.0, 3.6), (27.0, 15.0, 4.2), (36.0, 15.0, 2.6), (44.0, 15.0, 1.1)]);
            m.dots(White, &[(19, 13), (19, 17)]).dots(Ink, &[(20, 13), (20, 17)]);
            m.flat = true;
            m.head = 0.15;
        }
        Shape::Mola => {
            m = Model::new((15, 12));
            m.poly(Fin, &[(26.0, 7.0), (30.0, 0.5), (33.0, 1.0), (34.0, 9.0)]).poly(Fin, &[(26.0, 22.0), (30.0, 29.0), (33.0, 28.5), (34.0, 20.0)]);
            m.tube(Fin, &[(35.0, 9.0, 2.0), (37.5, 12.0, 2.2), (38.0, 15.0, 2.2), (37.5, 18.0, 2.2), (35.0, 21.0, 2.0)]);
            m.oval(Body, 23.5, 15.0, 13.6, 9.6);
            m.oval(Side, 25.0, 15.0, 2.4, 3.0);
            m.dots(Line, &[(10, 15), (11, 15), (12, 16)]);
            m.eye();
            m.head = 0.30;
        }
        Shape::Frogfish => {
            m = Model::new((15, 9));
            m.poly(Fin, &[(33.0, 15.0), (43.0, 9.0), (44.0, 20.0), (33.0, 18.0)]);
            m.poly(Fin, &[(19.0, 8.0), (24.0, 1.5), (33.0, 4.0), (36.0, 13.0)]);
            m.lines(Fin, &[&[(14, 7), (11, 2), (8, 3)]]).oval(Mark, 7.0, 4.0, 1.4, 1.2);
            m.tube(Fin, &[(18.0, 22.0, 2.4), (15.0, 27.0, 1.8), (12.0, 27.5, 1.2)]).tube(Fin, &[(30.0, 20.0, 2.8), (33.0, 26.0, 2.0), (29.0, 27.5, 1.3)]);
            m.oval(Body, 23.0, 14.5, 12.6, 9.4).tube(Body, &[(12.0, 12.0, 3.4), (11.0, 15.0, 2.0)]);
            m.lines(Line, &[&[(10, 12), (10, 17), (15, 19)], &[(25, 17), (29, 18)]]);
            m.eye();
            m.head = 0.22;
        }
        Shape::Gulper => {
            m = Model::new((9, 8));
            m.tube(Body, &[(20.0, 11.0, 4.0), (27.0, 13.0, 2.6), (34.0, 17.0, 1.8), (41.0, 17.0, 1.1), (48.0, 12.0, 0.6)]);
            m.poly(Body, &[(5.0, 9.0), (10.0, 6.0), (23.0, 8.0), (25.0, 15.0), (20.0, 24.0), (13.0, 27.0), (9.0, 24.0)]);
            m.poly(Ink, &[(6.0, 11.0), (20.0, 12.0), (15.0, 21.0), (11.0, 23.0)]);
            m.dots(White, &[(7, 11), (10, 11), (13, 11), (16, 12)]);
            m.lines(Line, &[&[(21, 13), (18, 21)], &[(23, 14), (19, 23)]]);
            m.dots(White, &[(9, 8)]).dots(Ink, &[(8, 8)]).oval(Mark, 47.5, 12.0, 1.2, 1.2);
            m.head = 0.25;
        }
        _ => unreachable!("{shape:?} has neither a form nor a model"),
    }
    m
}
