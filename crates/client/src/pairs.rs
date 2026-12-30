//! Changes the colours of two pixels at a time.

use crate::canvas::OPAQUE;
use wide::bytemuck::cast;
use wide::{i16x8, u8x16};

/// Blue, green, red and nothing, in the order in which a pixel is stored.
pub type Bgr = [i16; 4];

/// Colours are multiplied with shares of 256, `ONE` changes nothing.
pub const ONE: Bgr = [256; 4];

pub fn both(a: Bgr, b: Bgr) -> i16x8 {
    cast([a, b])
}

fn unpack(p: [u32; 2]) -> i16x8 {
    i16x8::from_u8x16_low(cast([cast::<_, u64>(p), 0]))
}

/// Every channel ends up between 0 and 255.
fn pack(c: i16x8) -> [u32; 2] {
    let [both, _]: [u64; 2] = cast(u8x16::narrow_i16x8(c, c));
    cast(both | cast::<_, u64>([OPAQUE; 2]))
}

/// `c` has to be from 0 to 255.
pub fn times(c: i16x8, share: i16x8) -> i16x8 {
    (c << 7_i32).mul_scale_round(share)
}

pub fn within(c: i16x8) -> i16x8 {
    c.max(i16x8::ZERO).min(i16x8::splat(255))
}

/// How bright both colours are, from 0 to 255.
pub fn brightness(c: i16x8) -> [usize; 2] {
    let [a, b, d, e]: [i32; 4] = cast(c.dot(cast([[29i16, 150, 77, 0]; 2])));
    [(a + b) as usize >> 8, (d + e) as usize >> 8]
}

/// Changes a row of pixels. `with` has something for every two of them; at the
/// end of an odd row the second one is not there.
pub fn change<T>(
    row: &mut [u32], with: impl IntoIterator<Item = T>, change: impl Fn([u32; 2], i16x8, T) -> i16x8,
) {
    let mut with = with.into_iter();
    let (pairs, rest) = row.as_chunks_mut::<2>();
    for (p, w) in pairs.iter_mut().zip(&mut with) {
        *p = pack(change(*p, unpack(*p), w));
    }
    if let ([p], Some(w)) = (rest, with.next()) {
        [*p, _] = pack(change([*p, 0], unpack([*p, 0]), w));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_come_through_whole() {
        let row = [0xFF000000, 0xFEFFFFFF, 0xFF123456, 0xFF80FF01, 0xFEC0FFEE];
        for len in 0..=row.len() {
            let mut out = row[..len].to_vec();
            change(&mut out, [(); 3], |_, c, ()| times(c, both(ONE, ONE)));
            assert_eq!(out, row[..len].iter().map(|p| p | OPAQUE).collect::<Vec<_>>());
        }
    }

    #[test]
    fn channels_are_not_mixed_up() {
        let mut row = [0xFF204080, 0xFF204080];
        change(&mut row, [()], |_, c, ()| times(c, both([256, 128, 0, 0], [0, 512, 1024, 0])));
        assert_eq!(row, [0xFF002080, 0xFF808000]);
        assert_eq!(brightness(both([255; 4], [100, 0, 0, 0])), [255, 11]);
    }
}
