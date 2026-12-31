//! Clouds that close over a place when the pup leaves it, and open again over
//! the next one.

use super::Scene;
use crate::backdrop::tex;
use crate::canvas::{Canvas, OPAQUE, bayer};
use crate::light::sky;

impl Scene {
    /// Keeps the last picture, for `draw_closing`.
    pub fn close(&mut self) {
        self.left_behind = Some(self.frame.clone());
    }

    /// The picture of the place that is left, with clouds over it: from 0.0,
    /// where it can be seen, to 1.0.
    pub fn draw_closing(&mut self, closed: f32, clock: u32, minute: f32) {
        self.walkers.clear();
        if let Some(old) = self.left_behind.as_ref().filter(|old| (old.w, old.h) == (self.frame.w, self.frame.h)) {
            self.frame.px.copy_from_slice(&old.px);
        }
        self.draw_curtain(closed, clock, minute);
    }

    /// Clouds come in from all sides. The middle, where the pup is, is the
    /// last to go and the first to be seen again.
    pub fn draw_curtain(&mut self, closed: f32, clock: u32, minute: f32) {
        if closed <= 0.0 {
            self.left_behind = None;
            return;
        }
        let tones = sky(minute);
        let Canvas { w, h, px } = &mut self.frame;
        let (w, h) = (*w, *h);
        let edge = 1.32 - closed.min(1.0) * 1.7;
        let t = clock as i32;
        for (y, row) in (0..h).zip(px.chunks_exact_mut(w as usize)) {
            let down = (y * 2 - h) as f32 / h as f32;
            for (x, p) in (0..w).zip(row) {
                let across = (x * 2 - w) as f32 / w as f32;
                let puff = tex(&self.noise.clouds, x + t / 60, y * 5 / 4) as f32 / 255.0 - 0.5;
                let into = ((across * across + down * down) * 0.5).sqrt() + puff * 0.6 - edge;
                if into <= 0.0 {
                    continue;
                }
                // A bright brim, and soft folds behind it.
                let fold = tex(&self.noise.clouds, x / 2 - t / 90, y - t / 200) as f32 / 255.0;
                let level = if into < 0.05 { 4.4 } else { 1.4 + fold * 3.4 - (into - 0.05).min(0.5) };
                let level = level + (bayer(x, y) - 8) as f32 / 22.0;
                *p = OPAQUE | tones[(level.max(0.0) as usize).min(4)];
            }
        }
    }
}
