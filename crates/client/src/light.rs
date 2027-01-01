//! What the hour does to the colours: daylight, the sky around the island and
//! the water that mirrors it.

use crate::canvas::mix;
use crate::theme::{OWN, THIRD};

/// Colour of the daylight, 256 for full brightness.
pub fn daylight(minute: f32) -> [f32; 3] {
    const KEYS: [(f32, [f32; 3]); 11] = [
        (0.0, [84.0, 92.0, 164.0]),
        (4.5, [90.0, 96.0, 166.0]),
        (5.8, [196.0, 150.0, 178.0]),
        (7.0, [250.0, 212.0, 192.0]),
        (9.0, [256.0, 248.0, 238.0]),
        (15.0, [256.0, 254.0, 246.0]),
        (17.2, [262.0, 226.0, 186.0]),
        (18.6, [252.0, 180.0, 160.0]),
        (19.8, [168.0, 122.0, 178.0]),
        (21.2, [92.0, 98.0, 168.0]),
        (24.0, [84.0, 92.0, 164.0]),
    ];
    let (a, b, t) = between(&KEYS, minute);
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t)
}

fn between<T>(keys: &[(f32, T)], minute: f32) -> (&T, &T, f32) {
    let hour = (minute / 60.0).rem_euclid(24.0);
    let i = keys.iter().rposition(|k| k.0 <= hour).unwrap_or(0).min(keys.len() - 2);
    let ((h0, a), (h1, b)) = (&keys[i], &keys[i + 1]);
    (a, b, (hour - h0) / (h1 - h0))
}

/// Rises to 1.0 at `peak` and falls to 0.0 `width` hours away from it.
pub fn around(minute: f32, peak: f32, width: f32) -> f32 {
    (1.0 - (minute / 60.0 - peak).abs() / width).max(0.0)
}

/// Colours of the clouds and depths below the island, from dark to light.
pub fn sky(minute: f32) -> [u32; 5] {
    const NIGHT: [u32; 5] = [0x0E0B28, 0x181440, 0x281E60, 0x422E82, 0x6A46A4];
    const DAWN: [u32; 5] = [0x7A6CB8, 0xAE8CCB, 0xE0A9CB, 0xF9C6C4, 0xFFE6D0];
    const DAY: [u32; 5] = [0x7E94D8, 0x9FB0E6, 0xC3C6F0, 0xE6DAF3, 0xFFF3EE];
    const DUSK: [u32; 5] = [0x5B3F8E, 0x94529C, 0xD56C92, 0xF7987F, 0xFFD39A];
    const KEYS: [(f32, [u32; 5]); 8] = [
        (0.0, NIGHT), (4.6, NIGHT), (6.4, DAWN), (9.0, DAY),
        (16.0, DAY), (18.6, DUSK), (20.8, NIGHT), (24.0, NIGHT),
    ];
    let (a, b, t) = between(&KEYS, minute);
    std::array::from_fn(|n| mix(a[n], b[n], (t * 256.0) as i32))
}

/// Steps between the cold and the warm water, and one for the third island.
pub const WATER_STEPS: usize = 10;
const MIXED: usize = WATER_STEPS - 1;

/// Which of them water of a climate has, see `theme`.
pub fn water_step(warm: i32, dither: i32) -> usize {
    if warm == OWN as i32 {
        return MIXED;
    }
    let step = (warm * (MIXED as i32 - 1) + dither * 12 + 128) / 255;
    step.clamp(0, MIXED as i32 - 1) as usize
}

/// Water from the shore to the depths, for every step from cold to warm.
pub fn water(minute: f32, rain: f32) -> [[u32; 6]; WATER_STEPS] {
    const COLD: [u32; 6] = [0xC2E0F2, 0x8AB4DC, 0x5C86C4, 0x4562A8, 0x36468C, 0x2B3170];
    const WARM: [u32; 6] = [0xD0F4DC, 0x99E4D2, 0x6CCBCE, 0x66A9D2, 0x788CD0, 0x8674C8];
    // Under a sunset. Bluer than on the screen, where the evening light is added.
    const COLD_DUSK: [u32; 6] = [0xD9DCF8, 0xAAA8EC, 0x807FDA, 0x605EC0, 0x4A459C, 0x38327C];
    const WARM_DUSK: [u32; 6] = [0xF6F6E2, 0xF3DCE4, 0xE0BCEE, 0xB8A2F2, 0x8E8CE8, 0x7074D4];
    let dusk = around(minute, 18.7, 2.0).max(around(minute, 6.2, 1.7) * 0.7) * (1.0 - rain);
    let dusk = ((dusk * 1.6).min(1.0) * 256.0) as i32;
    std::array::from_fn(|step| {
        std::array::from_fn(|n| {
            if step == MIXED {
                return mix(THIRD.water[n], THIRD.water_dusk[n], dusk);
            }
            let warm = step as i32 * 256 / (MIXED as i32 - 1);
            mix(mix(COLD[n], COLD_DUSK[n], dusk), mix(WARM[n], WARM_DUSK[n], dusk), warm)
        })
    })
}

/// What a colour looks like in a light, 256 for full brightness.
pub fn lit_by(color: u32, light: [i32; 3]) -> u32 {
    let channel = |shift: u32, c: usize| {
        (((color >> shift & 255) as i32 * light[c].min(330) / 256).min(255) as u32) << shift
    };
    channel(16, 0) | channel(8, 1) | channel(0, 2)
}
