//! The atmosphere over the finished picture: beams of light and richer colours
//! on the warm side, mist and pale colours on the cold one, a halo around
//! bright things and darker edges of the screen. It all happens in one pass
//! over the pixels, with everything that can be known before in tables.

use crate::backdrop::{Backdrop, Textures, tex, tones};
use crate::canvas::{Canvas, OPAQUE, bayer};
use crate::ground::Ground;
use crate::light::around;
use crate::pairs::{self, Bgr, both, brightness, times, within};
use crate::scene::{Hour, View};
use crate::theme::{OWN, SIDES, THIRD, feel, side};
use wide::bytemuck::cast;
use wide::{i16x8, i32x4};

/// Strength of the layers. Stronger ones hide the art below.
const GRADE: f32 = 0.65;
const GLOW: f32 = 0.5;
const AIR: f32 = 0.75;
const RIM: f32 = 0.4;

/// Steps of the mist. Beams have nine, from 0 to 8.
const MISTS: usize = 19;
/// Steps of the edges from clear to dark.
const RIMS: f32 = 14.0;
/// Pixels of the picture for one of the glow, both ways.
const CELL: i32 = 4;
/// How far the glow is spread, in its own pixels.
const SPREAD: usize = 5;

type Rgb = [f32; 3];

const fn rgb(c: u32) -> Rgb {
    [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32]
}

fn blend(a: Rgb, b: Rgb, t: f32) -> Rgb {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t)
}

fn part(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Which beam and which mist there is at a point of the world, as one number.
/// `warm` is 0 on the cold side and 255 on the warm one.
pub fn air_at(noise: &Textures, clock: i32, x: i32, y: i32, warm: i32) -> u8 {
    let dither = bayer(x, y) - 8;
    // Across and along the beams, which fall from the upper left.
    let (across, along) = (x * 4 - y * 3, x * 3 + y * 4);
    let wide = tex(&noise.clouds, across / 7 + clock / 900, along / 60 + 11);
    let fine = tex(&noise.waves, across / 6 - clock / 700, along / 90 + 60);
    let ray = ((wide * 2 + fine) / 3 + dither / 2 - 122).clamp(0, 48) / 6;
    let misty = if warm == OWN as i32 { THIRD.air < 0.66 } else { warm < 170 };
    let mist = if misty {
        let drift = tex(&noise.clouds, (x + clock / 90) / 3, y * 2 - x / 9)
            + tex(&noise.clouds, (x - clock / 160) / 2 + 50, y + 31);
        ((drift / 2 + dither / 2 - 104).max(0) / 8).min(MISTS as i32 - 1)
    } else {
        0
    };
    (ray * MISTS as i32 + mist) as u8
}

/// What happens to a colour: it is multiplied with the first and gets the
/// second on top.
type Change = [Bgr; 2];

/// Everything that depends on the hour and the weather, for every side.
struct Tables {
    /// By the number of `air_at`. Three times: with the light of the day, with
    /// the shadow of a cloud, and for what shines by itself.
    air: Box<[Change; SIDES * 256 * 3]>,
    /// By the brightness of the colour, in 64 steps.
    tint: Box<[Change; SIDES * 64]>,
    /// By how near the edge of the screen is, in 16 steps.
    edge: Box<[Change; SIDES * 16]>,
}

/// A table with `STEPS` entries for every side.
fn table<const N: usize, const STEPS: usize>(entry: impl Fn(usize, usize) -> (Rgb, Rgb)) -> Box<[Change; N]> {
    let mut out = Box::new([[[0; 4]; 2]; N]);
    for (n, out) in out.iter_mut().enumerate() {
        let (times, plus) = entry(n / STEPS % SIDES, n % STEPS);
        *out = [times.map(|t| t * 256.0), plus].map(|[r, g, b]| [b.round() as i16, g.round() as i16, r.round() as i16, 0]);
    }
    out
}

impl Tables {
    fn new(view: &View, hour: &Hour) -> Self {
        let mut air = table::<_, 256>(|side, n| air(feel(side), n, view, hour.dark));
        if !hour.has_lamps() {
            for (part, light) in air.chunks_exact_mut(256).zip(tones(hour)) {
                for [times, _] in part {
                    *times = std::array::from_fn(|n| ((times[n] as i32 * light[n] as i32) >> 8) as i16);
                }
            }
        }
        Tables {
            air,
            tint: table::<_, 64>(|side, n| tint(side, (n as f32 + 0.4) / 64.0, hour.dark)),
            edge: table::<_, 16>(|side, n| {
                let share = n as f32 / RIMS * RIM * (0.62 - hour.dark * 0.12);
                ([1.0 - share; 3], blend(rgb(0x0C1C40), rgb(0x3A1C4C), feel(side)).map(|c| c * share))
            }),
        }
    }
}

fn air(side: f32, n: usize, view: &View, dark: f32) -> (Rgb, Rgb) {
    // The sun stands low in the morning and in the evening.
    let low_sun = around(view.minute, 7.5, 3.5).max(around(view.minute, 17.8, 3.0));
    let sun = (0.55 + low_sun * 0.45) * (1.0 - dark) * (1.0 - view.rain * 0.9);
    let moon = dark * 0.42 * (1.0 - view.rain * 0.7);
    let beam = blend(blend(rgb(0xFFF0B8), rgb(0xFFC27A), low_sun), rgb(0x9DB2FF), dark);
    let beams = (sun + moon) * AIR;
    let bank = blend(rgb(0xD9ECFF), rgb(0x4E66B4), dark);
    let banks = (0.62 + dark * 0.1 + view.rain * 0.2) * AIR * (1.0 - side * 1.5).max(0.0);
    let ray = (n / MISTS) as f32 / 8.0 * beams * part(0.15, 1.0, side);
    let mist = ((n % MISTS) as f32 / 10.0 * banks).min(0.62);
    // Sunlight makes colours stronger, haze would only make them pale. Beside
    // the beams it is a little darker.
    let lit: Rgb = std::array::from_fn(|c| 1.0 - 0.13 * beams * side + beam[c] / 255.0 * ray * 0.72);
    (lit.map(|l| (1.0 - mist) * l), std::array::from_fn(|c| bank[c] * mist * lit[c] + beam[c] * ray * 0.1))
}

fn tint(step: usize, light: f32, dark: f32) -> (Rgb, Rgb) {
    let (side, own) = (feel(step), step == SIDES - 1);
    // The dark half and the bright half are pulled to different colours.
    let low = blend(rgb(0x0B2A4A), blend(rgb(0x5A2B6E), rgb(0x2C1C58), dark), side);
    let low = if own { blend(rgb(THIRD.low), low, dark) } else { low };
    let high = blend(rgb(0xDDF6FF), blend(rgb(0xFFE3A0), rgb(0xFFC98A), dark), side);
    let high = if own { blend(rgb(THIRD.high), high, dark) } else { high };
    let shadows = (1.0 - light * 2.0).max(0.0) * part(0.42, 0.3, side);
    let lights = (light * 2.0 - 0.9).clamp(0.0, 1.0) * part(0.34, 0.36, side);
    let share = (shadows + lights) * GRADE;
    let over = if shadows > lights { low } else { high };
    // Paler in the cold, richer in the warmth.
    let keep = (1.0 - share) * (1.0 + (side * 0.46 - 0.24) * GRADE);
    let grey = (1.0 - share - keep) * light * 255.0;
    ([keep; 3], over.map(|c| c * share + grey))
}

pub struct Mood {
    tables: Option<Tables>,
    /// Minute and rain the tables were made for.
    made_for: (f32, f32),
    /// How near the edge every pixel of the screen is.
    rim: Vec<u8>,
    glow: Vec<Cell>,
    /// The first cell of the glow, and when it was collected.
    gathered: ((i32, i32), u32),
    spare: Vec<Cell>,
    /// One row: the light, the air and the glow of every pixel.
    side: Vec<u8>,
    air: Vec<u8>,
    halo: Vec<Bgr>,
}

/// Blue, green and red of the glow, 16 times finer than a colour is.
type Cell = Bgr;

impl Mood {
    pub fn new(w: i32, h: i32) -> Self {
        let rim = |x: i32, y: i32| {
            let (dx, dy) = ((x * 2 - w) as f32 / w as f32, (y * 2 - h) as f32 / h as f32);
            let far = ((dx * dx + dy * dy - 0.55) / 1.45).max(0.0);
            (far * RIMS + (bayer(x, y) - 8) as f32 / 16.0) as u8
        };
        // Room for the second pixel after an odd row.
        let row = w as usize + 1;
        Mood {
            tables: None,
            made_for: (0.0, 0.0),
            rim: (0..=w * h).map(|i| rim(i % w, i / w)).collect(),
            glow: Vec::new(),
            gathered: ((i32::MIN, 0), 0),
            spare: Vec::new(),
            side: vec![0; row],
            air: vec![0; row],
            halo: Vec::new(),
        }
    }

    /// Puts the picture into its light and the atmosphere over it. `lights`
    /// is the light on every pixel, used when lamps shine.
    #[allow(clippy::too_many_arguments)]
    pub fn lay(
        &mut self, frame: &mut Canvas, cam: (i32, i32), view: &View, hour: &Hour, ground: &Ground, under: &Backdrop,
        lights: &[Bgr],
    ) {
        // While rain comes and goes, the tables follow it in steps: they are
        // too dear to be made for every picture.
        let now = (view.minute, (view.rain * 16.0).round() / 16.0);
        let kept = self.tables.take().filter(|_| self.made_for == now);
        let another_hour = kept.is_none();
        let tables = kept.unwrap_or_else(|| Tables::new(view, hour));
        self.made_for = now;

        // Cells of the glow lie still in the world, or it would flicker when
        // the camera moves. One more on each side for the pixels in between.
        let first = ((cam.0 * 2 - 3).div_euclid(CELL * 2), (cam.1 * 2 - 3).div_euclid(CELL * 2));
        let (cw, ch) = ((frame.w / CELL + 3) as usize, (frame.h / CELL + 3) as usize);
        // Twenty times a second is enough for a glow.
        let age = view.clock.wrapping_sub(self.gathered.1);
        if self.gathered.0 != first || age >= 48 || another_hour {
            self.gathered = (first, view.clock);
            self.gather(frame, cam, first, (cw, ch), hour, ground, lights);
            for _ in 0..2 {
                soften(&self.glow, &mut self.spare, cw, ch);
                soften(&self.spare, &mut self.glow, ch, cw);
            }
        }

        let w = frame.w as usize;
        for (sy, row) in frame.px.chunks_exact_mut(w).enumerate() {
            let y = sy as i32 + cam.1;
            let mut x = 0;
            for (tone, air) in under.tone(y).into_iter().zip(under.air(y)) {
                self.side[x..][..tone.len()].copy_from_slice(tone);
                self.air[x..][..air.len()].copy_from_slice(air);
                x += tone.len();
            }
            self.spread(first, cw, y);
            let skip = (cam.0 - first.0 * CELL - 2) as usize;
            let with = two(&self.side).zip(two(&self.air)).zip(two(&self.halo[skip..])).zip(two(&self.rim[sy * w..]));
            let change = |p: [u32; 2], c: i16x8, (((side, air), halo), rim): (((&[u8; 2], &[u8; 2]), &[Bgr; 2]), &[u8; 2])| {
                let entry = |n: usize| {
                    let light = if p[n] >= OPAQUE { side[n] as usize } else { side[n] as usize % SIDES + SIDES * 2 };
                    &tables.air[((light << 8) | air[n] as usize) % (SIDES * 256 * 3)]
                };
                let c = laid(c, entry(0), entry(1));
                let [s, t] = side.map(|s| s as usize % SIDES);
                let [a, b] = brightness(c);
                let entry = |s: usize, light: usize| &tables.tint[(s << 6) | (light >> 2 & 63)];
                let c = laid(c, entry(s, a), entry(t, b));
                let c = c + times(i16x8::splat(255) - c, both(halo[0], halo[1]));
                if *rim == [0, 0] {
                    return c;
                }
                let entry = |s: usize, rim: u8| &tables.edge[(s << 4) | (rim as usize & 15)];
                laid(c, entry(s, rim[0]), entry(t, rim[1]))
            };
            if hour.has_lamps() {
                pairs::change(row, with.zip(two(&lights[sy * w..])), |p, c, (with, light)| {
                    let [a, b] = [0, 1].map(|n| if p[n] >= OPAQUE { light[n] } else { pairs::ONE });
                    let light = both(a, b).max(i16x8::ZERO).min(i16x8::splat(330));
                    change(p, within(times(c, light)), with)
                });
            } else {
                pairs::change(row, with, change);
            }
        }
        self.tables = Some(tables);
    }

    /// Collects what is bright into cells.
    #[allow(clippy::too_many_arguments)]
    fn gather(
        &mut self, frame: &Canvas, cam: (i32, i32), first: (i32, i32), (cw, ch): (usize, usize), hour: &Hour,
        ground: &Ground, lights: &[Bgr],
    ) {
        // By day only the brightest things glow, at night every lamp does.
        let from = (158.0 - hour.dark * 70.0) as i32;
        let strength = GLOW * (1.9 - hour.dark * 0.6) * 16.0 / 4.0 / (256 - from) as f32 * 4096.0;
        let tints: [[i32; 3]; SIDES] = std::array::from_fn(|s| {
            blend([1.25, 0.98, 0.7], [0.58, 0.92, 1.3], feel(s)).map(|c| (c * strength) as i32)
        });
        let day = tones(hour);
        self.glow.clear();
        for cy in 0..ch as i32 {
            let rows = [0, 2].map(|d| ((first.1 + cy) * CELL + d - cam.1).clamp(0, frame.h - 1));
            let warm = &ground.warm[((rows[0] + cam.1) * ground.w) as usize..][..ground.w as usize];
            let rows = rows.map(|y| (y * frame.w) as usize);
            for cx in 0..cw as i32 {
                let left = (first.0 + cx) * CELL - cam.0;
                let side = side(warm[(left + cam.0).clamp(0, ground.w - 1) as usize] as i32, 0);
                let mut sum = [0; 3];
                for row in rows {
                    for x in [left, left + 2] {
                        let i = row + x.clamp(0, frame.w - 1) as usize;
                        let p = frame.px[i];
                        // The picture is not in its light yet.
                        let light = if p < OPAQUE {
                            pairs::ONE
                        } else if hour.has_lamps() {
                            lights[i]
                        } else {
                            day[side]
                        };
                        let lit = |n: usize| ((p >> (n * 8) & 255) as i32 * light[n].clamp(0, 330) as i32) >> 8;
                        let [b, g, r] = [lit(0), lit(1), lit(2)];
                        let over = ((r * 77 + g * 150 + b * 29) >> 8) - from;
                        if over > 0 {
                            sum = [sum[0] + b * over, sum[1] + g * over, sum[2] + r * over];
                        }
                    }
                }
                let [b, g, r] = std::array::from_fn(|n| (sum[n] * tints[side][n]) >> 12);
                self.glow.push([b, g, r, 0].map(|c: i32| c.min(i16::MAX as i32) as i16));
            }
        }
    }

    /// Works out the glow of every pixel of a row, beginning in the middle of
    /// the first cell.
    fn spread(&mut self, first: (i32, i32), cw: usize, y: i32) {
        let down = y * 2 - 3 - first.1 * CELL * 2;
        let above = &self.glow[(down / 8) as usize * cw..][..cw * 2];
        let (above, below) = above.split_at(cw);
        let down = i16x8::splat(((down % 8) << 12) as i16);
        let at = |cx: usize| {
            let (a, b) = (both(above[cx], above[cx]), both(below[cx], below[cx]));
            a + (b - a).mul_scale_round(down)
        };
        // In steps with a dither, as if somebody had painted the halo.
        let dither = [2, 3, 0, 1].map(|x| [bayer(x, y) as i16 >> 2; 4]);
        let ways = [1, 3, 5, 7].map(|eighths| [eighths << 12; 4]);
        self.halo.clear();
        let mut left = at(0);
        for cx in 1..cw {
            let right = at(cx);
            let (from, more) = (left, right - left);
            for n in [0, 2] {
                let glow = from + more.mul_scale_round(both(ways[n], ways[n + 1]));
                let glow = (glow >> 4_i32) + both(dither[n], dither[n + 1]);
                let glow = (glow & i16x8::splat(!3)).min(i16x8::splat(150));
                let [a, b]: [Bgr; 2] = cast(glow);
                self.halo.extend([a, b]);
            }
            left = right;
        }
    }
}

/// Two at a time, one too many rather than one too few.
fn two<T>(of: &[T]) -> impl Iterator<Item = &[T; 2]> {
    of.as_chunks::<2>().0.iter()
}

fn laid(c: i16x8, a: &Change, b: &Change) -> i16x8 {
    within(times(c, both(a[0], b[0])) + both(a[1], b[1]))
}

/// Averages along the rows and turns the picture on its side, so that a second
/// time does the columns and turns it back.
fn soften(from: &[Cell], to: &mut Vec<Cell>, w: usize, h: usize) {
    const SHARE: i32 = 65536 / (2 * SPREAD as i32 + 1);
    to.resize(w * h, [0; 4]);
    for (y, row) in from.chunks_exact(w).enumerate() {
        let cell = |x: usize| i32x4::from(row[x.min(w - 1)].map(i32::from));
        let mut sum = cell(0) * i32x4::splat(SPREAD as i32 + 1);
        (1..=SPREAD).for_each(|x| sum += cell(x));
        for x in 0..w {
            let mean: [i32; 4] = cast((sum * i32x4::splat(SHARE)) >> 16_i32);
            to[x * h + y] = mean.map(|c| c as i16);
            sum += cell(x + SPREAD + 1) - cell(x.saturating_sub(SPREAD));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Scene;

    fn view(corner: (i32, i32), minute: f32) -> View {
        View { corner, clock: 41_300, now_ms: 1_795_400_300_000, minute, rain: 0.0, me: None, mark: None, deeds: Vec::new(), holds: Vec::new(), strays: Vec::new(), answers: Vec::new(), doors: Vec::new(), bell: None, trader: None }
    }

    #[test]
    fn it_lies_still_when_the_camera_moves() {
        let (w, h) = (241, 163);
        for minute in [420.0, 1320.0] {
            let picture = |corner| {
                let mut scene = Scene::new(w, h);
                scene.render(&view(corner, minute), &[], &[]);
                (corner, scene.frame.px)
            };
            let (from, before) = picture((564, 1356));
            for step in [(1, 0), (0, 1), (3, 2)] {
                let (cam, after) = picture((564 + step.0, 1356 + step.1));
                let (dx, dy) = (cam.0 - from.0, cam.1 - from.1);
                assert_eq!((dx, dy), step);
                // Not at the edges, which are darker and see other lamps. The
                // sky, which moves more slowly, has to be far away as well.
                for (x, y) in (60..80).flat_map(|y| (90..150).map(move |x| (x, y))) {
                    let same = before[((y + dy) * w + x + dx) as usize] == after[(y * w + x) as usize];
                    assert!(same, "{x} {y} changed after a step of {step:?} at {minute}");
                }
            }
        }
    }

    #[test]
    fn every_size_of_screen_is_drawn() {
        for (w, h) in [(1, 1), (7, 5), (64, 33), (147, 317)] {
            for minute in [700.0, 1380.0] {
                let mut scene = Scene::new(w, h);
                scene.render(&view((564, 1356), minute), &[], &[]);
                assert!(scene.frame.px.iter().all(|p| p >> 24 == 255));
            }
        }
    }
}
