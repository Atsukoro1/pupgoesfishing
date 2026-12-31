//! Low walls that stand in the grass: fences, ropes, hedges and dry stones.
//! They are at most 24 pixels high above their foot, so that they hide nobody.

use super::*;
use pup_shared::map::hash;

/// The row where the piece of a tile meets that of the tile behind it. It
/// lies halfway between the two feet, 16 rows before the one to the front.
const JOINT: i32 = 4;
/// The row of the tile in which thin fences stand.
const LINE: i32 = 12;

const CREAM: Tones = [0xA97F9C, 0xD9B4BC, 0xF3DBD0, 0xFFF1E0, 0xFFFDF4];
const ROPE: Tones = [0x9C5A50, 0xCE8A5E, 0xEDB878, 0xFFDFA4, 0xFFF4D0];
const LEAF: Tones = [0x22566C, 0x338585, 0x58AE94, 0x93D3AA, 0xD8F2C6];
const STONE: Tones = [0x4F3B68, 0x85699A, 0xA98DB6, 0xCDB3CC, 0xF0DDE2];

/// Slightly crooked pickets: where they begin, how high they are, and how far
/// their upper half leans.
const PICKETS: [(i32, i32, i32); 4] = [(0, 14, 0), (4, 15, 0), (8, 13, 0), (12, 15, 0)];

pub(super) fn fence(arms: Arms) -> Sprite {
    let mut p = Piece::new(arms);
    let post = !arms.is_straight() || arms.is_gate();
    let rail = |p: &mut Piece, from: i32, to: i32| {
        for z in [4, 10] {
            p.rect(from, LINE - z, to - from, 1, CREAM[2]);
            p.rect(from, LINE - z + 1, to - from, 1, CREAM[0]);
        }
    };
    // From the side a fence shows only the tips of its pickets, one before the other.
    let line = |p: &mut Piece, from: i32, to: i32| {
        for y in (from..to).filter(|y| y.rem_euclid(4) == 0) {
            let high = 13;
            picket(p, 6, y, high, 0);
            for x in [6, 8] {
                p.set(x, y - high + 1, 0x8E6480);
            }
            p.set(7, y - high + 1, CREAM[4]);
        }
    };
    if arms.up && !arms.is_gate() {
        line(&mut p, JOINT, LINE);
    }
    let (left, right) = (if arms.left { -OVER } else { 7 }, if arms.right { TILE + OVER } else { 9 });
    if arms.is_across() && !arms.is_gate() {
        rail(&mut p, left, right);
        for n in -1..=5 {
            let (x, high, lean) = PICKETS[(n as usize).wrapping_add(4) % 4];
            let x = x + (n as i32).div_euclid(4) * TILE;
            if x >= left && x + 3 <= right {
                picket(&mut p, x, LINE, high, lean);
            }
        }
    }
    if arms.is_gate() {
        gate_of_pickets(&mut p);
    } else if post {
        post_with_cap(&mut p, 6, LINE + 1);
    }
    if arms.down && !arms.is_gate() {
        line(&mut p, LINE + 1, JOINT + TILE);
    }
    p.finish(JOINT - 12, 5..10, true)
}

/// A picket with a round tip, 3 pixels wide. Its upper half may lean a little.
fn picket(p: &mut Piece, x: i32, y: i32, high: i32, lean: i32) {
    for z in 0..high {
        let x = x + if z > 7 { lean } else { 0 };
        for (n, tone) in [4, 3, 1].into_iter().enumerate() {
            if z < high - 1 || n == 1 {
                p.set(x + n as i32, y - z, CREAM[if z < 2 { tone - 1 } else { tone }]);
            }
        }
    }
}

/// A post with a round knob, 4 pixels wide.
fn post_with_cap(p: &mut Piece, x: i32, y: i32) {
    for z in 0..15 {
        for (n, tone) in [4, 3, 3, 1].into_iter().enumerate() {
            p.set(x + n as i32, y - z, CREAM[if z < 2 || z == 14 { tone - 1 } else { tone }]);
        }
    }
    p.rect(x - 1, y - 15, 6, 1, CREAM[4]);
    p.rect(x + 4, y - 15, 1, 1, CREAM[2]);
    p.rect(x, y - 17, 4, 2, 0xFFC2AC);
    p.rect(x + 1, y - 18, 2, 1, 0xFFE4D2);
    p.rect(x, y - 17, 1, 1, 0xFFE4D2);
    p.rect(x + 3, y - 16, 1, 1, 0xE48284);
}

fn gate_of_pickets(p: &mut Piece) {
    if p.arms.is_across() {
        // The leaf stands open to the back, beside the left post.
        for (n, x) in [(0, 5), (1, 4), (2, 3)] {
            picket(p, x, LINE - 5 + n * 2, 11 + n % 2, 0);
        }
        post_with_cap(p, 0, LINE + 1);
        post_with_cap(p, 12, LINE + 1);
        return;
    }
    open_leaf(p);
    for y in gate_posts(p.arms) {
        post_with_cap(p, 6, y);
    }
}

/// The rows of the two posts of a gate in a wall to the back.
fn gate_posts(arms: Arms) -> [i32; 2] {
    [JOINT + 2, if arms.down { JOINT + TILE - 1 } else { LINE + 1 }]
}

/// The leaf of a gate in a wall to the back stands open to the right.
fn open_leaf(p: &mut Piece) {
    for (z, tone) in [(3, 2), (2, 0), (9, 2), (8, 0)] {
        p.rect(9, JOINT + 2 - z, 11, 1, CREAM[tone]);
    }
    for (x, high) in [(10, 11), (13, 12), (16, 11)] {
        picket(p, x, JOINT + 2, high, 0);
    }
}

/// Posts of dark wood with a slack rope between them.
pub(super) fn rope(arms: Arms) -> Sprite {
    let mut p = Piece::new(arms);
    // How far the rope hangs down `n` pixels from its post, halfway at 8.
    let slack = |n: i32| [0, 2, 3, 4, 5, 5, 6, 6, 6, 6, 5, 5, 4, 3][n as usize % 14];
    // It is two pixels thick: `dx` and `dy` lead to its darker side.
    let strand = |p: &mut Piece, (x, y): (i32, i32), n: i32, (dx, dy): (i32, i32)| {
        let light = (n.rem_euclid(4) == 0) as usize;
        p.set(x, y, ROPE[3 + light]);
        p.set(x + dx, y + dy, ROPE[1 + light]);
    };
    let post = |p: &mut Piece, x: i32, y: i32| {
        for z in 0..13 {
            for (n, tone) in [3, 3, 2, 1].into_iter().enumerate() {
                let ring = z % 5 == 2;
                p.set(x + n as i32, y - z, PLUM[if ring { tone - 1 } else { tone }]);
            }
        }
        p.rect(x, y - 13, 4, 1, PLUM[4]);
        p.rect(x + 1, y - 14, 2, 1, PLUM[4]);
        p.rect(x + 1, y - 13, 2, 1, PLUM[3]);
        // The rope is wound around it.
        for (dy, tone) in [(-10, 3), (-9, 1)] {
            p.rect(x, y + dy, 3, 1, ROPE[tone]);
            p.rect(x + 3, y + dy, 1, 1, ROPE[tone - 1]);
        }
    };
    if arms.is_gate() {
        if arms.is_across() {
            for (x, side, arm) in [(0, -1, arms.left), (12, 1, arms.right)] {
                post(&mut p, x, LINE);
                light(&mut p, x, LINE - 15);
                if arm {
                    // It is tied to the post, and goes on beside the gate.
                    for n in 0..OVER {
                        strand(&mut p, (if side < 0 { -1 - n } else { TILE + n }, LINE - 9 + slack(n)), n, (0, 1));
                    }
                }
            }
        } else {
            for y in gate_posts(arms) {
                post(&mut p, 6, y);
                light(&mut p, 6, y - 15);
            }
        }
        return p.finish(-20, 5..10, true);
    }
    post(&mut p, 6, LINE);
    if arms.up || arms.down {
        // It passes on the right of the posts, and bends outwards between them.
        let (from, to) = (if arms.up { JOINT - LINE } else { 0 }, if arms.down { 8 } else { 2 });
        for n in from..to {
            strand(&mut p, (9 + (n != 0) as i32 + !(-3..4).contains(&n) as i32, LINE - 9 + n), n, (1, 0));
        }
    }
    for n in 0..8 + OVER {
        if arms.left {
            strand(&mut p, (5 - n, LINE - 9 + slack(n)), n, (0, 1));
        }
        if arms.right {
            strand(&mut p, (10 + n, LINE - 9 + slack(n)), n, (0, 1));
        }
    }
    p.finish(JOINT - 9, 9..14, true)
}

/// A small light on top of a post, 4 pixels wide.
fn light(p: &mut Piece, x: i32, y: i32) {
    for (dy, row) in ["..aa..", ".abba.", ".bccb.", ".bccb.", "..dd.."].iter().enumerate() {
        for (dx, letter) in row.chars().enumerate() {
            let color = match letter {
                'a' => 0xFFF9DC,
                'b' => 0xFFE08E,
                'c' => 0xFFFFFF,
                'd' => 0xF0913F,
                _ => continue,
            };
            p.glow(x - 1 + dx as i32, y - 4 + dy as i32, color);
        }
    }
}

/// Small clouds of leaves with blossoms.
pub(super) fn hedge(arms: Arms) -> Sprite {
    let mut p = Piece::new(arms);
    if arms.is_gate() {
        if arms.up {
            puff(&mut p, 7.5, -6.5, 6.0, 0);
        }
        leafy_arch(&mut p);
        return p.finish(-11, if arms.is_across() { 1..15 } else { 0..0 }, true);
    }
    // Two clouds to a tile, and smaller ones at their feet. In the order in
    // which they stand, from back to front: place, height and size.
    let mut clouds = vec![(7.5, 10, 9.0, 6.4)];
    let mut feet = Vec::new();
    if arms.up {
        clouds.extend([(7.5, -6, 9.0, 6.4), (7.5, 2, 8.5, 6.0)]);
    }
    if arms.down {
        clouds.push((7.5, 18, 8.5, 6.0));
    }
    if arms.left {
        clouds.extend([(-0.5, 9, 8.0, 6.0), (-8.5, 10, 9.0, 6.4)]);
        feet.push(-4.5);
    }
    if arms.right {
        clouds.extend([(15.5, 9, 8.0, 6.0), (23.5, 10, 9.0, 6.4)]);
        feet.push(19.5);
    }
    if arms.left || !arms.down {
        feet.push(3.5);
    }
    if arms.right || !arms.down {
        feet.push(11.5);
    }
    clouds.extend(feet.into_iter().map(|x| (x, 12, 4.0, 4.6)));
    clouds.sort_by_key(|c| c.1);
    for (x, y, z, r) in clouds {
        puff(&mut p, x, y as f32 - z, r, (x + 80.0) as i32 / 8 % 2 + (y + 32) / 8 % 2);
    }
    blossoms(&mut p, &[(4, -1), (10, 2)]);
    if arms.right {
        blossoms(&mut p, &[(13, 7)]);
    }
    if arms.up {
        blossoms(&mut p, &[(9, -9)]);
    }
    p.finish(-11, 0..16, true)
}

/// A round garden gate, full of blossoms.
fn leafy_arch(p: &mut Piece) {
    if p.arms.is_across() {
        // Leaves along the arch, from the feet to the top.
        const PUFFS: [(f32, f32, f32); 6] =
            [(7.0, 2.0, 3.0), (7.2, 6.5, 2.9), (7.0, 11.0, 3.1), (5.6, 15.2, 3.4), (2.6, 18.4, 3.6), (0.0, 19.2, 3.6)];
        for (dx, z, r) in PUFFS {
            for side in [-1.0, 1.0] {
                puff(p, 7.5 + dx * side, FOOT.1 as f32 - z, r, z as i32 % 2);
            }
        }
        for (x, y) in p.all() {
            let (dx, up) = (x as f32 - 7.5, (FOOT.1 - y) as f32);
            if dx.abs() < 5.2 && (up < 11.0 || dx.hypot((up - 11.0) * 0.95) < 5.2) {
                p.clear(x, y);
            }
        }
        blossoms(p, &[(2, -2), (6, -7), (11, -5), (14, 1), (1, 5), (14, 8), (3, -5)]);
        return;
    }
    // From the side: its top, and the foot to the front.
    open_leaf(p);
    const PUFFS: [(i32, f32, f32); 6] =
        [(4, 16.0, 3.4), (7, 19.0, 3.6), (11, 20.0, 3.7), (15, 18.0, 3.6), (16, 13.0, 3.4), (16, 8.0, 3.4)];
    for (y, z, r) in PUFFS {
        puff(p, 7.5, y as f32 - z, r, y % 2);
    }
    blossoms(p, &[(6, -12), (9, -11), (7, -8), (10, -6), (5, -4), (8, -3), (6, 1), (9, 4), (6, 7)]);
}

/// A round cloud of leaves with a curl drawn on it, like the bushes.
fn puff(p: &mut Piece, cx: f32, cy: f32, r: f32, turn: i32) {
    let hand = if turn % 2 == 0 { 1.0 } else { -1.0 };
    for (x, y) in p.all() {
        let (dx, dy) = ((x as f32 - cx) / r, (y as f32 - cy) / r * 1.08);
        let d = dx.hypot(dy);
        if d > 1.0 {
            continue;
        }
        let rise = (1.0 - d * d).sqrt();
        let curl = (dy.atan2(dx) * hand / std::f32::consts::TAU + d * 1.7 + turn as f32 * 0.37).rem_euclid(1.0);
        let on_curl = curl < 0.18 && (0.2..0.84).contains(&d);
        let rim = d > 0.88 && dy > -0.35;
        let darker = on_curl as i32 as f32 + rim as i32 as f32 * 1.2;
        let level = (-dx * 0.45 - dy * 0.72 + rise * 0.52 + 0.62) * 2.7 - darker;
        p.set(x, y, LEAF[level.clamp(0.0, 4.0) as usize]);
    }
}

/// Small flowers with a yellow middle.
fn blossoms(p: &mut Piece, places: &[(i32, i32)]) {
    for (n, &(x, y)) in places.iter().enumerate() {
        let petal = [0xFFF4EC, 0xFFC2D6, 0xFFE0C2][n % 3];
        if !p.solid(x, y) {
            continue;
        }
        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
            if p.solid(x + dx, y + dy) {
                p.set(x + dx, y + dy, petal);
            }
        }
        p.set(x, y, 0xF7A93C);
    }
}

/// The middles of the stones in a wall, in a picture of 16 to 16 pixels that
/// goes on forever.
const HEAP: [(i32, i32); 9] = [(2, 1), (8, 2), (13, 1), (0, 6), (5, 6), (11, 6), (3, 11), (8, 10), (14, 11)];

/// Which stone lies at a point, or `None` in a gap, and how far up and to the
/// left in it the point is, from -1.0 to 1.0.
fn stone_at(x: i32, y: i32) -> (usize, f32, f32) {
    let (mut near, mut next, mut best) = (f32::MAX, f32::MAX, (0, 0.0));
    for (n, &(sx, sy)) in HEAP.iter().enumerate() {
        let wrap = |d: i32| (d + 8).rem_euclid(16) - 8;
        let (dx, dy) = (wrap(x - sx) as f32, wrap(y - sy) as f32 * 1.35);
        let d = dx.hypot(dy);
        if d < near {
            (next, near, best) = (near, d, (n, -dx - dy));
        } else if d < next {
            next = d;
        }
    }
    (best.0, next - near, best.1)
}

/// Which plate lies at a point along a wall, how far from its beginning, and
/// how long it is.
fn plate_at(along: i32) -> (i32, i32, i32) {
    match along.rem_euclid(TILE) {
        n @ 0..6 => (0, n, 6),
        n @ 6..11 => (1, n - 6, 5),
        n => (2, n - 11, 5),
    }
}

/// An arch of hewn stones over a way through. From its front it is as wide as
/// the tile; in a wall to the back one looks at its narrow side.
fn stone_arch(p: &mut Piece) {
    /// The height where the round part begins.
    const SPRING: f32 = 11.0;
    let tone = |level: usize, n: i32| varied(STONE[level], hash(n, 4, 231));
    if !p.arms.is_across() {
        open_leaf(p);
        // Its top from the back to the front, and the pillar to the front.
        for (x, y) in (JOINT - 1..JOINT + 13).flat_map(|y| (4..12).map(move |x| (x, y))) {
            let bow = y - JOINT - 5;
            let high = 20 - bow * bow / 9;
            let (joint, n) = ((y - JOINT) % 5 == 4, (y - JOINT + 5) / 5);
            for z in if y == JOINT + 12 { 0 } else { high - 5 }..=high {
                let color = match (x, z) {
                    (4, _) if z == high => STONE[4],
                    _ if z == high => tone(if joint { 1 } else { 3 }, n),
                    _ if z % 5 == 0 || x == 11 => STONE[1],
                    (4, _) => STONE[4],
                    _ => tone(if z % 5 == 4 { 3 } else { 2 }, z / 5 + 7),
                };
                p.set(x, y - z, color);
            }
        }
        return;
    }
    for (x, z) in (-1..TILE + 1).flat_map(|x| (0..24).map(move |z| (x, z))) {
        let (dx, up) = (x as f32 - 7.5, z as f32 - SPRING);
        let r = if up <= 0.0 { dx.abs() } else { dx.hypot(up) };
        if !(5.2..8.3).contains(&r) {
            continue;
        }
        // Stones lie on each other up to the round part, then around it.
        let turn = if up <= 0.0 { z as f32 / 4.2 } else { 3.0 + up.atan2(-dx) * 2.7 };
        let (n, joint) = (turn as i32 + if up <= 0.0 && x > 7 { 20 } else { 0 }, turn.fract() < 0.24);
        // The top is seen from above, a few rows behind the front.
        for back in (0..4).rev() {
            let level = match back {
                1.. => 3 + (back == 3) as usize,
                _ if joint => 0,
                _ if r > 7.4 => 3,
                _ if r < 6.2 => 1,
                _ => 2 + (x < 8) as usize / 2,
            };
            let level = if joint && back > 0 { 1 } else { level };
            p.set(x, FOOT.1 - z - back, tone(level, n));
        }
    }
}

/// Dry stones with flat ones on top.
pub(super) fn stone(arms: Arms) -> Sprite {
    const HIGH: i32 = 12;
    /// The rows and columns where it stands.
    const ACROSS: Range<i32> = 7..FOOT.1 + 1;
    const BACK: Range<i32> = 3..13;
    let heap = |x: i32, z: i32, level: f32| {
        let (n, gap, lit) = stone_at(x, z);
        let level = if gap < 1.3 { 0.0 } else { (level + lit * 0.16).clamp(1.0, 4.0) };
        varied(STONE[level as usize], hash(n as i32, 2, 231))
    };
    let mut p = Piece::new(arms);
    if arms.is_gate() {
        stone_arch(&mut p);
        return p.finish(JOINT - HIGH, if arms.is_across() { 1..15 } else { 0..0 }, true);
    }
    let across = arms.is_across();
    let left = if arms.left { -OVER } else { BACK.start };
    let right = if arms.right { TILE + OVER } else { BACK.end };
    let up = if arms.up { JOINT - OVER } else { ACROSS.start };
    let down = if arms.down { JOINT + TILE } else { ACROSS.end };
    let stands = |x: i32, y: i32| {
        (across && (left..right).contains(&x) && ACROSS.contains(&y)) || (BACK.contains(&x) && (up..down).contains(&y))
    };
    for (x, y) in (JOINT - OVER..JOINT + TILE).flat_map(|y| (-OVER..TILE + OVER).map(move |x| (x, y))) {
        if !stands(x, y) {
            continue;
        }
        if !stands(x, y + 1) {
            // The plates throw a shadow on the stones below them.
            (0..HIGH).for_each(|z| p.set(x, y - z, heap(x, z, if z > HIGH - 3 { 1.2 } else { 2.5 })));
        }
        // Two rows of plates run to the back, and one runs across.
        let to_back = !(across && ACROSS.contains(&y));
        let row = (x - BACK.start) / 5;
        let (n, at, long) = plate_at(if to_back { y - JOINT + row * 3 } else { x });
        // Light falls on them from the top left.
        let (from_left, from_top, to_right, to_front) = if to_back {
            let over = (x - BACK.start) % 5;
            (over, at - 1, 4 - over, long - 1 - at)
        } else {
            (at - 1, y - ACROSS.start, long - 1 - at, FOOT.1 - y)
        };
        let corner = from_left.min(to_right) + from_top.min(to_front) == 0;
        let level = if at == 0 || corner {
            1
        } else if to_front == 0 || to_right == 0 {
            2
        } else if from_left == 0 || from_top == 0 {
            4
        } else {
            3
        };
        // No plate is like the next one, and some lie deeper.
        let deeper = (n == 1 && !to_back) as i32;
        p.set(x, y - HIGH + deeper, varied(STONE[level], [3, 1, 0][(n + to_back as i32 * row) as usize % 3]));
    }
    // Moss grows in some of the joints.
    let green = |p: &mut Piece, x: i32, y: i32| {
        for (dx, dy, tone) in [(0, 0, 3), (1, 0, 2), (0, 1, 2), (1, 1, 1), (-1, 0, 2), (2, 1, 1)] {
            if stands(x + dx, y + dy) {
                p.set(x + dx, y + dy - HIGH, LEAF[tone]);
            }
        }
    };
    if across && arms.right {
        green(&mut p, 13, FOOT.1 - 1);
    }
    if arms.up {
        green(&mut p, 4, JOINT + 1);
    }
    p.finish(JOINT - HIGH, 2..14, true)
}
