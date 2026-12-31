//! Fish that are not shaped like fish. Each one is modelled from a few simple
//! forms into a small picture of parts; `art_fish.rs` then paints the parts
//! with the pattern and the colours of a species.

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
    /// A crease in the skin.
    Line,
    White,
    Ink,
    /// Small eyes and smiles: dark on bright skin and bright on dark skin.
    Face,
}
use Part::*;

/// Where a species wears its extra. The rest is measured on the picture.
#[derive(Clone, Copy)]
pub struct Spots {
    /// Middle of the first eye.
    pub eye: (i32, i32),
    /// Tip of the nose.
    pub mouth: (i32, i32),
    /// Columns of a hat, a scarf, and the top of the back.
    pub hat: i32,
    pub neck: i32,
    pub back: i32,
    /// How far the second eye is from the first, if both are seen.
    pub apart: i32,
}

pub struct Model {
    pub parts: Vec<Part>,
    pub spots: Spots,
    /// Stands upright: its back is on the right and its belly on the left.
    pub upright: bool,
    /// No pale belly.
    pub flat: bool,
    /// Share of the length at the front that stays free of the pattern.
    pub head: f32,
    /// Left, top, width and height of a face that patterns leave alone.
    pub calm: Option<(i32, i32, i32, i32)>,
}

impl Model {
    fn new(eye: (i32, i32), mouth: (i32, i32), hat: i32, neck: i32, back: i32) -> Self {
        let spots = Spots { eye, mouth, hat, neck, back, apart: 6 };
        Model { parts: vec![Empty; (W * H) as usize], spots, upright: false, flat: false, head: 0.0, calm: None }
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

    /// The tail of an ordinary fish, `len` wide and `reach` high on each side.
    fn fork(&mut self, x: i32, cy: f32, len: i32, root: f32, reach: f32) -> &mut Self {
        for dx in 0..len {
            let t = dx as f32 / (len - 1) as f32;
            let (out, notch) = (root + t * (reach - root), (t - 0.4).max(0.0) * reach * 0.9);
            for y in (cy - out).round() as i32..=(cy + out).round() as i32 {
                if (y as f32 - cy).abs() >= notch {
                    self.set(x + dx, y, Fin);
                }
            }
        }
        self
    }

    /// The same eye all bigger fish have. It looks to the left.
    fn eye(&mut self) -> &mut Self {
        let (x, y) = self.spots.eye;
        for dy in -1..=1 {
            for dx in -1..=1 {
                self.set(x + dx, y + dy, if dx < 1 && dy < 1 { Ink } else { White });
            }
        }
        self.set(x - 1, y - 1, White);
        self
    }

    /// Two small eyes that look at the player, and a smile between them.
    fn face(&mut self, apart: i32) -> &mut Self {
        let (x, y) = self.spots.eye;
        self.spots.apart = apart;
        for ex in [x, x + apart] {
            self.dots(Face, &[(ex, y), (ex, y + 1)]);
        }
        let mid = x + apart / 2;
        self.dots(Face, &[(mid, y + 3), (mid + 1, y + 3), (mid - 1, y + 2), (mid + 2, y + 2)]);
        self.calm = Some((x - 1, y - 1, apart + 3, 6));
        self
    }
}

/// `None` for the shapes that `art_fish.rs` builds from a profile.
pub fn model(shape: Shape) -> Option<Model> {
    let mut m;
    match shape {
        Shape::Seahorse => {
            m = Model::new((21, 7), (13, 10), 23, 26, 32);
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
            m = Model::new((12, 13), (4, 15), 12, 16, 26);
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
            m = Model::new((14, 12), (9, 16), 16, 20, 23);
            for n in 0..16 {
                let (s, c) = (n as f32 * 0.3927 + 0.2).sin_cos();
                m.tube(Fin, &[(21.0 + c * 9.0, 15.0 + s * 9.0, 1.0), (21.0 + c * 13.0, 15.0 + s * 13.0, 0.5)]);
            }
            m.poly(Fin, &[(30.0, 13.0), (38.0, 9.0), (39.0, 15.0), (38.0, 21.0), (30.0, 17.0)]);
            m.oval(Body, 21.0, 15.0, 10.4, 10.2);
            m.lines(Line, &[&[(27, 13), (23, 15), (26, 18)], &[(26, 15), (27, 16)]]);
            m.eye().dots(Ink, &[(10, 16), (10, 17), (11, 18)]);
            m.head = 0.26;
        }
        Shape::Sword => {
            m = Model::new((17, 14), (1, 15), 18, 21, 27);
            m.poly(Fin, &[(21.0, 11.0), (24.0, 1.5), (27.0, 2.0), (27.0, 6.0), (31.0, 11.0)]);
            m.poly(Fin, &[(22.0, 18.0), (25.0, 25.5), (28.0, 25.0), (27.0, 18.0)]);
            m.poly(Fin, &[(38.0, 14.0), (42.0, 6.0), (47.5, 2.0), (44.5, 11.0), (44.0, 15.0), (44.5, 19.0), (47.5, 28.0), (42.0, 24.0), (38.0, 17.0)]);
            m.tube(Body, &[(1.0, 15.0, 0.5), (9.0, 15.0, 0.9), (15.0, 15.0, 2.6), (22.0, 15.0, 4.6), (29.0, 15.0, 4.0), (36.0, 15.0, 2.2), (41.0, 15.0, 1.4)]);
            m.eye().lines(Line, &[&[(11, 16), (15, 17)], &[(21, 12), (21, 17)]]);
            m.head = 0.48;
        }
        Shape::Angler => {
            m = Model::new((20, 10), (10, 13), 23, 28, 30);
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
        Shape::Axolotl => {
            m = Model::new((8, 14), (4, 17), 11, 17, 25);
            m.tube(Fin, &[(28.0, 11.0, 1.0), (35.0, 10.0, 2.0), (42.0, 11.0, 2.4), (48.0, 14.0, 0.8)]);
            m.tube(Fin, &[(36.0, 17.0, 1.2), (42.0, 17.5, 1.8), (47.0, 15.0, 0.8)]);
            for (x, y) in [(20, 23), (32, 22)] {
                m.tube(Flesh, &[(x as f32 + 1.0, 18.0, 1.7), (x as f32, y as f32, 1.5), (x as f32 - 2.0, y as f32 + 1.0, 1.0)]);
            }
            m.tube(Body, &[(14.0, 15.5, 4.6), (22.0, 16.0, 4.4), (30.0, 15.5, 3.4), (38.0, 15.0, 2.0), (45.0, 15.5, 0.9)]);
            for (x, y) in [(18, 6), (21, 9), (23, 12)] {
                m.lines(Mark, &[&[(x - 3, y - 2), (x, y)], &[(x + 1, y + 2), (x + 3, y - 3)]]);
            }
            m.tube(Mark, &[(15.0, 11.0, 1.3), (17.0, 6.5, 1.0), (17.0, 2.0, 0.9)]);
            m.tube(Mark, &[(17.0, 12.5, 1.3), (21.5, 8.5, 1.0), (24.0, 4.5, 0.9)]);
            m.tube(Mark, &[(18.0, 14.5, 1.3), (23.0, 12.0, 1.0), (27.0, 9.0, 0.9)]);
            m.oval(Body, 11.0, 15.0, 8.0, 6.4);
            m.dots(Mark, &[(5, 17), (6, 17), (16, 17), (17, 17)]);
            m.face(6);
            m.head = 0.36;
        }
        Shape::Squid => {
            m = Model::new((27, 14), (2, 15), 27, 24, 15);
            for (n, (end, bend)) in [(3.0, -3.0), (9.5, 2.0), (15.0, -2.0), (20.5, 2.0), (27.0, 3.0)].into_iter().enumerate() {
                let y = 12.0 + n as f32 * 1.5;
                let long = if n % 2 == 1 { 47.0 } else { 43.0 };
                m.tube(Flesh, &[(29.0, y, 1.4), (35.0, (y + end) / 2.0 + bend, 1.1), (long - 4.0, end, 0.9), (long, end + bend * 0.7, 0.8)]);
            }
            m.poly(Fin, &[(2.0, 15.0), (12.0, 4.0), (15.0, 5.0), (15.0, 25.0), (12.0, 26.0)]);
            m.tube(Body, &[(3.0, 15.0, 0.9), (9.0, 15.0, 4.0), (16.0, 15.0, 5.6), (22.0, 15.0, 5.0)]);
            m.oval(Body, 27.0, 15.0, 4.6, 4.8);
            m.lines(Line, &[&[(23, 11), (22, 15), (23, 19)]]);
            m.eye();
        }
        Shape::Crab => {
            m = Model::new((20, 6), (22, 17), 25, 25, 25);
            for (side, x) in [(-1.0, 16.0), (1.0, 34.0)] {
                for n in 0..3 {
                    let f = n as f32;
                    m.tube(Flesh, &[
                        (x + side * f, 19.0 + f * 1.5, 1.1), (x + side * (8.0 - f * 1.5), 19.0 + f * 2.5, 0.9),
                        (x + side * (11.0 - f * 2.5), 23.0 + f * 2.2, 0.8),
                    ]);
                }
                m.tube(Flesh, &[(x, 16.0, 1.5), (x + side * 7.0, 15.0, 1.3), (x + side * 9.0, 11.0, 1.3)]);
                m.oval(Body, x + side * 9.0, 7.0, 4.8, 5.0);
                m.poly(Empty, &[(x + side * 9.0, 7.5), (x + side * 6.5, 0.0), (x + side * 10.0, 0.0)]);
            }
            m.lines(Flesh, &[&[(20, 7), (21, 12)], &[(30, 7), (29, 12)]]);
            m.oval(Body, 25.0, 17.0, 11.4, 7.0);
            m.spots.apart = 10;
            m.eye().spots.eye.0 += 10;
            m.eye().spots.eye.0 -= 10;
            m.dots(Face, &[(23, 19), (24, 20), (25, 20), (26, 20), (27, 19)]);
        }
        Shape::Turtle => {
            m = Model::new((7, 13), (2, 15), 8, 13, 28);
            m.tube(Flesh, &[(39.0, 18.0, 1.6), (45.0, 20.0, 0.8)]);
            m.tube(Flesh, &[(35.0, 19.0, 2.6), (40.0, 24.0, 2.2), (43.0, 26.0, 1.2)]);
            m.tube(Flesh, &[(8.0, 14.5, 4.4), (14.0, 17.0, 2.8), (20.0, 18.0, 3.0)]);
            m.poly(Body, &[(14.0, 19.0), (15.0, 13.0), (19.0, 7.5), (25.0, 5.0), (30.0, 5.0), (36.0, 8.0), (40.0, 13.0), (41.0, 19.0)]);
            m.tube(Mark, &[(14.0, 19.0, 1.2), (41.0, 19.0, 1.2)]);
            m.lines(Line, &[&[(21, 8), (23, 13), (21, 18)], &[(33, 8), (31, 13), (33, 18)], &[(23, 13), (31, 13)]]);
            m.tube(Flesh, &[(20.0, 20.0, 2.6), (17.0, 24.0, 2.4), (13.0, 27.0, 1.4)]);
            m.eye().dots(Line, &[(4, 17), (5, 17)]);
        }
        Shape::Jelly => {
            m = Model::new((20, 10), (24, 13), 25, 25, 25);
            for (n, x) in (13..=37).step_by(4).enumerate() {
                let (x, side) = (x as f32, if n % 2 == 0 { 1.2 } else { -1.2 });
                let end = if n % 2 == 0 { 24.0 } else { 27.5 };
                m.tube(Flesh, &[(x, 14.0, 0.5), (x + side, 18.0, 0.5), (x - side, 22.0, 0.5), (x + side * 0.6, end, 0.5)]);
            }
            for x in [21.0, 29.0] {
                m.tube(Mark, &[(x, 14.0, 1.3), (x + 1.4, 18.0, 1.2), (x - 0.8, 22.0, 0.9)]);
            }
            m.fill(Body, |x, y| ((x - 25.0) / 13.6).powi(2) + ((y - 14.0) / 12.0).powi(2) <= 1.0 && y <= 14.0);
            for x in (13..=38).step_by(5) {
                m.oval(Body, x as f32 - 0.5, 14.0, 2.1, 2.1);
            }
            m.face(9);
        }
        Shape::Shrimp => {
            m = Model::new((13, 9), (6, 11), 15, 20, 28);
            m.poly(Fin, &[(27.0, 24.0), (19.0, 21.0), (16.0, 24.0), (20.0, 25.0), (17.0, 28.5), (24.0, 28.5)]);
            m.lines(Fin, &[&[(18, 15), (16, 19)], &[(21, 16), (19, 20)], &[(24, 16), (23, 20)], &[(27, 17), (26, 20)]]);
            m.lines(Mark, &[&[(9, 9), (6, 4), (1, 2)], &[(8, 11), (4, 9), (1, 9)], &[(8, 13), (4, 15), (3, 19)]]);
            m.tube(Body, &[(7.0, 11.0, 0.9), (13.0, 10.5, 3.8), (20.0, 10.0, 5.0), (28.0, 11.0, 5.0), (33.0, 15.0, 4.4), (34.0, 20.0, 3.4), (30.0, 24.0, 2.6), (26.0, 25.0, 1.8)]);
            m.poly(Mark, &[(5.0, 8.0), (14.0, 5.0), (15.0, 7.5)]);
            m.lines(Line, &[&[(20, 5), (19, 10), (20, 14)], &[(26, 6), (25, 11), (24, 15)], &[(32, 9), (29, 12), (27, 15)], &[(37, 15), (33, 16), (30, 18)], &[(37, 22), (33, 21), (31, 20)]]);
            m.eye();
            m.head = 0.30;
        }
        Shape::Snail => {
            m = Model::new((7, 9), (4, 18), 11, 15, 29);
            m.tube(Flesh, &[(9.0, 18.0, 3.6), (12.0, 22.0, 3.2), (24.0, 24.0, 2.8), (36.0, 24.5, 2.4), (46.0, 26.0, 0.9)]);
            m.lines(Flesh, &[&[(8, 16), (7, 10)], &[(11, 16), (13, 10)]]);
            m.oval(Body, 28.0, 13.5, 11.0, 10.5);
            let turn = |t: f32| {
                let (s, c) = (t * 2.0 + 0.6).sin_cos();
                (28.0 + c * t * 1.02, 13.5 + s * t * 0.98, 0.5)
            };
            m.tube(Line, &(3..=36).map(|n| turn(n as f32 / 4.0)).collect::<Vec<_>>());
            for x in [7, 13] {
                m.dots(White, &[(x, 8), (x + 1, 8), (x + 1, 9), (x, 7)]).dots(Ink, &[(x, 9), (x - 1, 8), (x - 1, 9)]);
            }
            m.dots(Line, &[(6, 19), (7, 20), (8, 20)]);
        }
        Shape::Frog => {
            m = Model::new((14, 5), (3, 14), 16, 21, 28);
            m.tube(Flesh, &[(20.0, 19.0, 2.2), (18.0, 24.5, 1.5), (12.0, 26.0, 1.2)]);
            m.tube(Body, &[(18.0, 13.5, 6.4), (26.0, 17.0, 6.8), (35.0, 21.0, 4.6)]);
            m.tube(Body, &[(5.0, 14.5, 2.4), (12.0, 13.0, 5.6)]);
            m.oval(Body, 14.5, 6.0, 4.4, 4.2);
            m.tube(Flesh, &[(6.0, 17.0, 1.2), (13.0, 19.0, 2.4), (20.0, 20.0, 2.0)]);
            m.tube(Flesh, &[(41.0, 26.5, 1.3), (27.0, 26.5, 1.3)]);
            m.oval(Body, 35.0, 20.0, 7.4, 6.2);
            m.tube(Body, &[(29.0, 18.0, 1.2), (33.0, 24.0, 1.8), (41.0, 25.5, 1.4)]);
            m.lines(Line, &[&[(3, 15), (9, 17), (17, 16), (21, 13)], &[(29, 24), (28, 19), (31, 15), (36, 14)], &[(33, 26), (40, 24)]]);
            m.eye();
            m.head = 0.28;
        }
        Shape::Whale => {
            m = Model::new((13, 17), (3, 16), 6, 22, 26);
            m.lines(White, &[&[(13, 6), (13, 3), (10, 1), (8, 3)], &[(14, 6), (15, 2), (18, 1), (20, 4)]]);
            m.poly(Fin, &[(40.0, 12.0), (35.0, 4.0), (38.0, 2.5), (42.0, 7.0), (46.0, 2.0), (49.0, 4.0), (45.5, 13.0)]);
            m.tube(Body, &[(11.0, 16.0, 8.2), (17.0, 16.0, 9.0), (25.0, 16.5, 8.0), (32.0, 16.0, 5.4), (39.0, 13.0, 2.8), (42.0, 10.0, 1.8)]);
            m.poly(Flesh, &[(3.0, 18.5), (12.0, 20.0), (20.0, 21.0), (31.0, 20.0), (27.0, 25.5), (17.0, 26.0), (6.0, 24.0)]);
            m.lines(Line, &[&[(3, 18), (8, 19), (11, 18)], &[(8, 22), (17, 23), (25, 22)], &[(12, 24), (18, 25)]]);
            m.poly(Fin, &[(19.0, 20.0), (26.0, 20.0), (30.0, 27.0), (25.0, 27.5)]);
            m.eye();
            m.head = 0.20;
        }
        Shape::Duck => {
            m = Model::new((13, 7), (3, 11), 15, 18, 31);
            m.poly(Body, &[(34.0, 14.0), (45.0, 7.0), (45.0, 15.0), (40.0, 21.0)]);
            m.oval(Body, 27.0, 19.5, 15.0, 8.0);
            m.oval(Body, 15.0, 9.0, 7.4, 7.2);
            m.tube(Body, &[(16.0, 13.0, 4.6), (19.0, 18.0, 5.0)]);
            m.tube(Mark, &[(8.0, 10.5, 1.7), (4.0, 11.0, 1.2)]);
            m.lines(Line, &[&[(3, 11), (9, 11)], &[(24, 16), (25, 21), (30, 23), (36, 21), (39, 15)], &[(24, 16), (30, 17), (38, 15)]]);
            m.eye();
            m.head = 0.30;
        }
        Shape::Dogfish => {
            m = Model::new((11, 10), (1, 13), 12, 24, 29);
            m.fork(39, 15.0, 9, 2.0, 10.0);
            m.poly(Fin, &[(28.0, 11.0), (34.0, 5.0), (37.0, 7.0), (36.0, 13.0)]);
            m.tube(Flesh, &[(24.0, 20.0, 2.4), (22.0, 25.5, 1.8), (20.0, 26.0, 1.6)]);
            m.tube(Body, &[(18.0, 15.0, 6.0), (27.0, 16.0, 5.8), (34.0, 15.5, 3.8), (40.0, 15.0, 2.2)]);
            m.oval(Body, 14.0, 11.5, 7.6, 7.4);
            m.tube(Flesh, &[(9.0, 14.0, 3.2), (4.0, 14.0, 2.4)]);
            m.dots(Ink, &[(1, 11), (2, 11), (3, 11), (4, 11), (1, 12), (2, 12), (3, 12), (2, 13)]);
            m.lines(Line, &[&[(3, 16), (7, 17), (10, 16)]]);
            m.tube(Mark, &[(17.0, 5.5, 1.8), (20.5, 9.0, 2.6), (21.0, 15.0, 2.8), (20.0, 17.0, 2.0)]);
            m.lines(Line, &[&[(16, 7), (17, 12), (18, 18)]]);
            m.eye();
            m.head = 0.42;
        }
        Shape::Letter => {
            m = Model::new((11, 12), (5, 16), 14, 28, 24);
            m.fork(38, 15.0, 9, 3.0, 9.0);
            m.poly(Fin, &[(16.0, 23.0), (24.0, 23.0), (20.0, 28.5)]);
            m.fill(Body, |x, y| (5.0..=38.0).contains(&x) && (5.0..=24.0).contains(&y));
            m.lines(Line, &[&[(5, 5), (21, 16), (38, 5)], &[(5, 24), (16, 13)], &[(38, 24), (27, 13)]]);
            m.oval(Mark, 21.5, 16.0, 3.0, 3.0);
            m.dots(White, &[(20, 15), (21, 14)]);
            m.eye();
            m.flat = true;
        }
        Shape::Teapot => {
            m = Model::new((18, 14), (3, 9), 25, 25, 25);
            m.tube(Fin, &[(33.0, 10.0, 1.5), (40.0, 8.0, 1.5), (44.0, 12.0, 1.5), (43.0, 18.0, 1.5), (35.0, 22.0, 1.5)]);
            m.tube(Body, &[(16.0, 21.0, 3.2), (10.0, 17.0, 2.0), (7.0, 11.0, 1.5), (4.0, 8.5, 1.4)]);
            m.oval(Body, 25.0, 17.5, 12.0, 9.0);
            m.tube(Fin, &[(19.0, 27.0, 1.0), (31.0, 27.0, 1.0)]);
            m.tube(Body, &[(18.0, 9.0, 1.2), (32.0, 9.0, 1.2)]);
            m.oval(Body, 25.0, 8.0, 6.5, 3.4);
            m.oval(Mark, 25.0, 3.5, 2.2, 2.0);
            m.lines(Line, &[&[(17, 10), (33, 10)]]);
            m.eye().dots(Line, &[(15, 18), (16, 19), (17, 19)]);
        }
        Shape::Boat => {
            m = Model::new((12, 18), (3, 13), 25, 14, 25);
            m.poly(Fin, &[(39.0, 20.0), (48.0, 23.0), (46.0, 27.0), (36.0, 25.0)]);
            m.poly(Body, &[(25.0, 1.0), (38.0, 17.0), (12.0, 17.0)]);
            m.poly(Body, &[(1.0, 11.0), (14.0, 15.0), (25.0, 14.0), (36.0, 15.0), (49.0, 11.0), (40.0, 26.0), (11.0, 26.0)]);
            m.lines(Line, &[&[(25, 1), (25, 14)], &[(13, 15), (25, 14), (37, 15)], &[(25, 14), (18, 25)], &[(25, 14), (32, 25)]]);
            m.eye();
            m.flat = true;
        }
        Shape::Cloud => {
            m = Model::new((15, 14), (6, 17), 20, 25, 28);
            for (x, y, r) in [(11.0, 17.0, 6.0), (18.0, 11.5, 7.4), (28.0, 10.0, 7.8), (36.0, 16.0, 6.4), (24.0, 17.0, 8.0), (44.0, 20.0, 2.8), (47.0, 23.0, 1.2)] {
                m.oval(Body, x, y, r, r);
            }
            m.poly(Empty, &[(0.0, 24.0), (41.0, 24.0), (41.0, 30.0), (0.0, 30.0)]);
            m.lines(Line, &[&[(23, 8), (26, 6), (29, 7)], &[(33, 14), (36, 13), (38, 15)]]);
            m.dots(Mark, &[(12, 17), (13, 17), (24, 17), (25, 17)]);
            m.face(7);
        }
        Shape::Key => {
            m = Model::new((8, 11), (1, 15), 12, 23, 30);
            m.poly(Fin, &[(27.0, 13.0), (32.0, 7.0), (36.0, 8.0), (36.0, 13.0)]);
            m.oval(Body, 12.0, 15.0, 10.6, 10.6);
            m.oval(Empty, 13.5, 15.5, 4.8, 4.8);
            m.tube(Body, &[(23.0, 15.0, 2.0), (46.0, 15.0, 2.0)]);
            m.tube(Mark, &[(24.0, 11.5, 1.0), (24.0, 18.5, 1.0)]);
            m.fill(Body, |x, y| (16.0..=24.0).contains(&y) && ((36.0..=39.0).contains(&x) || (43.0..=47.0).contains(&x) && y < 22.0));
            m.eye();
        }
        Shape::Crescent => {
            m = Model::new((15, 13), (9, 17), 18, 18, 24);
            m.fork(33, 23.0, 9, 1.6, 5.4);
            m.fill(Body, |x, y| {
                (x - 24.0).powi(2) + (y - 14.5).powi(2) <= 13.4f32.powi(2) && ((x - 31.5) / 10.6).powi(2) + ((y - 11.0) / 10.8).powi(2) > 1.0
            });
            m.oval(Line, 22.0, 24.0, 1.8, 1.4);
            m.oval(Line, 17.0, 20.0, 1.4, 1.2);
            m.dots(Face, &[(13, 13), (14, 14), (15, 14), (16, 14), (17, 13)]).dots(Mark, &[(12, 16), (13, 16), (17, 16)]);
            m.calm = Some((12, 12, 7, 5));
            m.flat = true;
        }
        Shape::Umbrella => {
            m = Model::new((17, 10), (8, 14), 25, 25, 25);
            m.tube(Fin, &[(25.0, 0.5, 0.5), (25.0, 4.0, 0.9)]);
            m.tube(Mark, &[(25.0, 14.0, 0.9), (25.0, 25.0, 0.9), (23.5, 27.5, 0.9), (20.5, 27.5, 0.9), (19.5, 25.0, 0.8)]);
            m.fill(Body, |x, y| {
                let under = [11.5, 20.5, 29.5, 38.5].iter().all(|&cx| ((x - cx) / 4.0).powi(2) + ((y - 17.0) / 4.0).powi(2) > 1.0);
                ((x - 25.0) / 18.4).powi(2) + ((y - 16.0) / 13.4).powi(2) <= 1.0 && y <= 16.0 && under
            });
            m.lines(Line, &[&[(25, 3), (20, 6), (16, 14)], &[(25, 3), (30, 6), (34, 14)], &[(25, 3), (25, 14)]]);
            m.eye();
        }
        Shape::Bones => {
            m = Model::new((11, 13), (3, 16), 13, 19, 27);
            m.poly(Body, &[(3.0, 16.0), (7.0, 9.0), (13.0, 6.0), (18.0, 7.0), (19.5, 15.0), (18.0, 23.0), (13.0, 23.5), (9.0, 20.0), (4.0, 19.0)]);
            m.tube(Body, &[(19.0, 15.0, 1.0), (40.0, 15.0, 1.0)]);
            for (x, up) in [(23.0, 9.0), (27.5, 8.0), (32.0, 6.0), (36.0, 4.0)] {
                m.tube(Body, &[(x, 15.0, 0.9), (x + 1.0, 15.0 - up * 0.6, 0.9), (x + 3.0, 15.0 - up, 0.8)]);
                m.tube(Body, &[(x, 15.0, 0.9), (x + 1.0, 15.0 + up * 0.6, 0.9), (x + 3.0, 15.0 + up, 0.8)]);
            }
            m.poly(Body, &[(39.0, 15.0), (47.0, 6.5), (45.0, 15.0), (47.0, 23.5)]);
            m.oval(Ink, 11.0, 13.0, 3.0, 3.0);
            m.dots(White, &[(10, 12), (11, 12), (10, 13)]);
            m.lines(Line, &[&[(4, 17), (10, 18)], &[(6, 16), (6, 18)], &[(8, 17), (8, 19)]]);
            m.flat = true;
        }
        Shape::Sock => {
            m = Model::new((11, 17), (4, 20), 11, 18, 30);
            m.poly(Fin, &[(36.0, 21.0), (45.0, 15.0), (44.0, 21.0), (46.0, 27.0), (36.0, 24.0)]);
            m.tube(Body, &[(31.0, 6.0, 6.0), (31.0, 20.0, 6.4), (20.0, 20.5, 6.2), (11.0, 20.5, 6.4)]);
            m.oval(Mark, 34.0, 23.0, 4.0, 4.0);
            m.fill(Mark, |x, y| (y >= 14.0) && (x - 11.0).powi(2) + (y - 20.5).powi(2) <= 41.0 && x < 8.0);
            m.fill(Empty, |_, y| y < 1.0);
            m.fill(Mark, |x, y| (24.0..=38.0).contains(&x) && (1.0..=5.0).contains(&y));
            m.lines(Line, &[&[(24, 6), (38, 6)], &[(27, 2), (27, 5)], &[(31, 2), (31, 5)], &[(35, 2), (35, 5)]]);
            m.eye();
            m.flat = true;
        }
        Shape::Eye => {
            m = Model::new((20, 15), (4, 15), 20, 31, 24);
            m.fork(38, 15.0, 9, 1.6, 8.0);
            m.lines(Fin, &[&[(12, 8), (9, 3)], &[(18, 5), (17, 0)], &[(24, 5), (26, 0)], &[(30, 8), (34, 3)]]);
            let lens = |x: f32, y: f32, rx: f32, ry: f32| (y - 15.0).abs() <= ry * (1.0 - ((x - 21.0) / rx).powi(2)).max(-1.0);
            m.fill(Body, |x, y| lens(x, y, 19.0, 11.0));
            m.fill(White, |x, y| lens(x, y, 14.0, 7.2));
            m.oval(Mark, 20.0, 15.0, 5.4, 5.4);
            m.oval(Ink, 19.5, 15.0, 2.8, 2.8);
            m.dots(White, &[(18, 13), (19, 13), (18, 14)]);
        }
        Shape::Leaf => {
            m = Model::new((11, 13), (2, 16), 14, 17, 24);
            m.tube(Fin, &[(38.0, 15.0, 1.2), (43.0, 13.0, 1.0), (48.0, 8.0, 0.8)]);
            m.poly(Body, &[
                (2.0, 16.0), (9.0, 10.0), (11.0, 5.0), (16.0, 7.0), (20.0, 1.0), (25.0, 5.5), (31.0, 2.0), (32.0, 8.0), (39.0, 9.0),
                (37.5, 13.0), (41.0, 15.0), (37.5, 17.5), (39.0, 22.0), (32.0, 22.5), (31.0, 28.5), (25.0, 25.0), (20.0, 29.0), (16.0, 23.5), (11.0, 25.0),
                (9.0, 20.0),
            ]);
            m.lines(Line, &[&[(14, 16), (40, 15)], &[(20, 16), (25, 8)], &[(28, 15), (34, 10)], &[(20, 16), (25, 23)], &[(28, 15), (34, 20)]]);
            m.eye();
            m.flat = true;
        }
        Shape::Comet => {
            m = Model::new((12, 14), (3, 13), 14, 14, 15);
            m.tube(Fin, &[(16.0, 9.0, 1.4), (30.0, 6.0, 1.2), (44.0, 2.0, 0.6)]);
            m.tube(Mark, &[(18.0, 13.0, 1.8), (32.0, 12.0, 1.4), (48.0, 9.0, 0.6)]);
            m.tube(Fin, &[(18.0, 17.0, 1.6), (30.0, 18.0, 1.4), (44.0, 17.0, 0.6)]);
            m.tube(Mark, &[(16.0, 21.0, 1.2), (27.0, 24.0, 1.0), (38.0, 25.0, 0.6)]);
            let star: Vec<_> = (0..10)
                .map(|n| {
                    let (s, c) = (n as f32 * 0.6283 - 1.5708).sin_cos();
                    let r = if n % 2 == 0 { 13.4 } else { 7.0 };
                    (14.5 + c * r, 16.0 + s * r)
                })
                .collect();
            m.poly(Body, &star);
            m.face(4);
        }
        _ => return None,
    }
    Some(m)
}
