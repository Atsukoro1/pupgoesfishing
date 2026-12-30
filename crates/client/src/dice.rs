//! The creator's dice: a random pup whose colours go together.

use pup_shared::look::{Look, PARTS, part, tint};
use pup_shared::rng::Rng;

/// Fur, light and dark fur of real dogs.
const NATURAL: [[u32; 3]; 10] = [
    [0xD98A45, 0xF7E3C3, 0x8A4A26],
    [0xE9D3A6, 0xFFF6E2, 0xA9825A],
    [0x7B4B32, 0xD9B08A, 0x43271E],
    [0x8A8F98, 0xEEF0F2, 0x4A4E5A],
    [0x34343F, 0xF3EFE8, 0x1F1F29],
    [0xF1EEEA, 0xFFFFFF, 0x5A4A48],
    [0xC27B3A, 0xF9E6C6, 0x6E3A1C],
    [0xA8552F, 0xFBEFDD, 0x6B2F1C],
    [0x6F7888, 0xF1F4F6, 0x3A4052],
    [0x5B4A44, 0xE0C9B4, 0x33282A],
];

/// Hue in degrees, saturation and lightness from 0.0 to 1.0.
fn hsl(hue: f32, saturation: f32, lightness: f32) -> u32 {
    let hue = hue.rem_euclid(360.0) / 30.0;
    let reach = saturation * lightness.min(1.0 - lightness);
    let channel = |n: f32| {
        let k = (n + hue) % 12.0;
        let v = lightness - reach * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0);
        (v * 255.0).round() as u32
    };
    channel(0.0) << 16 | channel(8.0) << 8 | channel(4.0)
}

/// Changes the body of `look` and keeps the clothes and the mark.
pub fn roll(look: &mut Look, rng: &mut Rng) {
    let unit = |rng: &mut Rng| rng.below(1000) as f32 / 1000.0;
    let natural = rng.one_in(2);
    let hue = unit(rng) * 360.0;
    let [fur, light, dark] = if natural {
        NATURAL[rng.below(NATURAL.len() as u32) as usize]
    } else {
        [
            hsl(hue, 0.35 + unit(rng) * 0.35, 0.58 + unit(rng) * 0.22),
            hsl(hue + 25.0, 0.6, 0.93),
            hsl(hue - 25.0, 0.38, 0.32),
        ]
    };
    // A contrasting colour, and a neighbour of it.
    let turn = [150.0, 180.0, 210.0, 60.0][rng.below(4) as usize];
    let accent = hsl(hue + turn, 0.6, 0.64);
    let accent_near = hsl(hue + turn + 40.0, 0.7, 0.78);
    let eyes = hsl(unit(rng) * 360.0, 0.62, 0.52);
    let pink = 0xE9919C;

    let mut pick = |options: &[u32]| options[rng.below(options.len() as u32) as usize];
    let c = &mut look.colors;
    c[tint::FUR] = fur;
    c[tint::EAR] = pick(&[fur, fur, dark]);
    c[tint::EAR_INNER] = if natural { pink } else { pick(&[pink, light, accent_near]) };
    c[tint::MUZZLE] = light;
    c[tint::NOSE] = pick(&[0x2A2232, 0x2A2232, 0x5A3A3A]);
    c[tint::EYE_LEFT] = eyes;
    c[tint::EYE_RIGHT] = pick(&[eyes, eyes, eyes, eyes, accent]);
    c[tint::HAIR] = if natural { pick(&[dark, light, accent]) } else { pick(&[accent, dark]) };
    c[tint::HAIR_TIP] = pick(&[accent_near, light, c[tint::HAIR]]);
    c[tint::TAIL] = pick(&[fur, fur, c[tint::HAIR]]);
    c[tint::TAIL_TIP] = pick(&[light, c[tint::TAIL], c[tint::HAIR_TIP]]);
    c[tint::FACE] = pick(&[light, light, dark]);
    c[tint::CHEST] = light;
    c[tint::BODY] = pick(&[dark, light, c[tint::EAR]]);
    c[tint::PAWS] = pick(&[light, light, dark]);
    c[tint::CHEEKS] = pink;

    for (n, p) in PARTS.iter().enumerate() {
        // Hair and markings are often left out, so that not every pup is busy.
        let plain = match n {
            part::BUILD => rng.below(10) < 6,
            part::HAIR => rng.below(10) < if natural { 7 } else { 3 },
            part::FACE => rng.below(10) < 3,
            part::BODY => rng.below(10) < 5,
            _ => false,
        };
        look.parts[n] = if plain { 0 } else { rng.below(p.styles.len() as u32) as u8 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hues_are_right() {
        assert_eq!(hsl(0.0, 1.0, 0.5), 0xFF0000);
        assert_eq!(hsl(120.0, 1.0, 0.5), 0x00FF00);
        assert_eq!(hsl(240.0, 1.0, 0.5), 0x0000FF);
        assert_eq!(hsl(77.0, 0.0, 1.0), 0xFFFFFF);
    }

    #[test]
    fn rolled_pups_are_valid_and_keep_their_clothes() {
        let mut rng = Rng::new(3);
        let mut look = Look::default();
        look.put_on(pup_shared::look::Slot::Hat, 1);
        for _ in 0..500 {
            roll(&mut look, &mut rng);
            assert_eq!(Look::from_bytes(&look.to_bytes()), Some(look));
            assert_eq!(look.wear[0], 1);
        }
    }
}
