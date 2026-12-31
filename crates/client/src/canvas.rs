//! A pixel buffer and the few drawing operations the art needs.
//! Pixels are 0xAARRGGBB; colours passed in are 0xRRGGBB and always opaque.

pub const OPAQUE: u32 = 0xFF00_0000;
/// Alpha of pixels that shine by themselves, so the dark does not touch them.
pub const LIT: u32 = 0xFE00_0000;
/// Outlines and shadows lean towards this instead of black.
pub const INK: u32 = 0x1E1A2E;

/// Blends from `a` to `b`; `t` goes from 0 to 256.
pub fn mix(a: u32, b: u32, t: i32) -> u32 {
    let t = t.clamp(0, 256) as u32;
    // Red and blue at once: they are far enough apart not to meet.
    let red_blue = (a & 0xFF00FF) * (256 - t) + (b & 0xFF00FF) * t + 0x80_0080;
    let green = (a & 0xFF00) * (256 - t) + (b & 0xFF00) * t + 0x8000;
    red_blue >> 8 & 0xFF00FF | green >> 8 & 0xFF00
}

/// Darker below 100 percent, lighter above it.
pub fn shade(color: u32, percent: i32) -> u32 {
    if percent <= 100 {
        mix(INK, color, percent * 256 / 100)
    } else {
        mix(color, 0xFFF8E7, (percent - 100) * 256 / 100)
    }
}

/// Ordered dithering pattern, 0 to 15.
pub fn bayer(x: i32, y: i32) -> i32 {
    const M: [i32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    M[((y & 3) * 4 + (x & 3)) as usize]
}

#[derive(Clone, Default)]
pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Self {
        Canvas { w, h, px: vec![0; (w * h) as usize] }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| (y * self.w + x) as usize)
    }

    /// The pixel with alpha, 0 outside the canvas.
    pub fn get(&self, x: i32, y: i32) -> u32 {
        self.index(x, y).map_or(0, |i| self.px[i])
    }

    pub fn solid(&self, x: i32, y: i32) -> bool {
        self.get(x, y) >= LIT
    }

    pub fn set(&mut self, x: i32, y: i32, color: u32) {
        if let Some(i) = self.index(x, y) {
            self.px[i] = OPAQUE | color;
        }
    }

    /// Like `set`, for a pixel that shines by itself.
    pub fn glow(&mut self, x: i32, y: i32, color: u32) {
        if let Some(i) = self.index(x, y) {
            self.px[i] = LIT | color & 0xFF_FFFF;
        }
    }

    /// Mixes a colour in; what shines goes on shining.
    pub fn blend(&mut self, x: i32, y: i32, color: u32, t: i32) {
        if let Some(i) = self.index(x, y) {
            let flag = if self.px[i] >> 24 == LIT >> 24 { LIT } else { OPAQUE };
            self.px[i] = flag | mix(self.px[i], color, t) & 0xFF_FFFF;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for py in y..y + h {
            for px in x..x + w {
                self.set(px, py, color);
            }
        }
    }

    pub fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, color: u32) {
        for y in (cy - ry).floor() as i32..=(cy + ry).ceil() as i32 {
            for x in (cx - rx).floor() as i32..=(cx + rx).ceil() as i32 {
                let (dx, dy) = ((x as f32 - cx) / rx, (y as f32 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    self.set(x, y, color);
                }
            }
        }
    }

    pub fn line(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), color: u32) {
        let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=steps {
            let at = |a: i32, b: i32| a + ((b - a) * i * 2 + steps * (b - a).signum()) / (steps * 2);
            self.set(at(x0, x1), at(y0, y1), color);
        }
    }

    /// Draws rows of letters. `color` picks a colour per letter, `None` skips.
    pub fn stamp(
        &mut self,
        x: i32,
        y: i32,
        rows: &[&str],
        mirror: bool,
        color: impl Fn(char, i32, i32) -> Option<u32>,
    ) {
        for (dy, row) in rows.iter().enumerate() {
            let width = row.len() as i32;
            for (dx, letter) in row.chars().enumerate() {
                let (dx, dy) = (dx as i32, dy as i32);
                if letter != '.'
                    && let Some(c) = color(letter, dx, dy)
                {
                    let across = if mirror { width - 1 - dx } else { dx };
                    self.set(x + across, y + dy, c);
                }
            }
        }
    }

    /// Adds a one pixel outline in a dark tint of the colour it touches.
    pub fn outline(&mut self) {
        let before = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                if before.solid(x, y) {
                    continue;
                }
                let next = [(x, y + 1), (x, y - 1), (x + 1, y), (x - 1, y)]
                    .into_iter()
                    .find(|&(nx, ny)| before.solid(nx, ny));
                if let Some((nx, ny)) = next {
                    self.set(x, y, shade(before.get(nx, ny), 34));
                }
            }
        }
    }

    /// Copies the solid pixels of `src`.
    pub fn draw(&mut self, src: &Canvas, x: i32, y: i32, mirror: bool) {
        for sy in 0..src.h {
            for sx in 0..src.w {
                let from = if mirror { src.w - 1 - sx } else { sx };
                let p = src.get(from, sy);
                if p >= LIT
                    && let Some(i) = self.index(x + sx, y + sy)
                {
                    self.px[i] = p;
                }
            }
        }
    }
}
