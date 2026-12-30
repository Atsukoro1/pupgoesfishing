//! Chess with all its rules. The server decides with it what is allowed, and
//! the browser shows with it where a piece can go.
//!
//! Squares count from the top left corner as White sees the board, so Black
//! starts on 0 to 15 and White on 48 to 63.

pub const PAWN: u8 = 1;
pub const KNIGHT: u8 = 2;
pub const BISHOP: u8 = 3;
pub const ROOK: u8 = 4;
pub const QUEEN: u8 = 5;
pub const KING: u8 = 6;
/// Added to a piece of Black.
pub const BLACK: u8 = 8;
pub const CHESS_BYTES: usize = 64 + 6;
const NONE: u8 = 255;
/// Moves of both sides without a capture or a pawn move until it is a draw.
const QUIET_LIMIT: u8 = 100;

const STRAIGHT: [(i8, i8); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];
const DIAGONAL: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const JUMPS: [(i8, i8); 8] =
    [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum End {
    /// The side to move has lost.
    Mate,
    Stalemate,
    /// Too few pieces, too many repeats or too long without progress.
    Draw,
}

#[derive(Clone, Debug)]
pub struct Chess {
    /// 0 for an empty square.
    pub board: [u8; 64],
    /// 0 is White, 1 is Black.
    pub turn: u8,
    /// Who may still castle: 1 and 2 are White's king and queen side, 4 and 8
    /// Black's.
    castling: u8,
    /// The square a pawn has just jumped over.
    passed: u8,
    quiet: u8,
    pub last: Option<(u8, u8)>,
    /// Positions so far, to find repeats. Only the server keeps them.
    seen: Vec<([u8; 64], u8, u8, u8)>,
}

fn side(piece: u8) -> u8 {
    piece >> 3
}

/// The square some steps away, `None` off the board.
fn step(from: u8, (dx, dy): (i8, i8)) -> Option<u8> {
    let (x, y) = (from as i8 % 8 + dx, from as i8 / 8 + dy);
    ((0..8).contains(&x) && (0..8).contains(&y)).then_some((y * 8 + x) as u8)
}

/// Two games are the same when the same can happen next on both boards.
impl PartialEq for Chess {
    fn eq(&self, other: &Self) -> bool {
        self.to_bytes() == other.to_bytes()
    }
}

impl Eq for Chess {}

impl Default for Chess {
    fn default() -> Self {
        const HOME: [u8; 8] = [ROOK, KNIGHT, BISHOP, QUEEN, KING, BISHOP, KNIGHT, ROOK];
        let board = std::array::from_fn(|n| match n / 8 {
            0 => HOME[n % 8] | BLACK,
            1 => PAWN | BLACK,
            6 => PAWN,
            7 => HOME[n % 8],
            _ => 0,
        });
        Chess { board, turn: 0, castling: 15, passed: NONE, quiet: 0, last: None, seen: Vec::new() }
    }
}

impl Chess {
    pub fn started(&self) -> bool {
        self.last.is_some()
    }

    fn attacked(&self, at: u8, by: u8) -> bool {
        let is = |square: Option<u8>, kinds: &[u8]| {
            square.is_some_and(|s| {
                let p = self.board[s as usize];
                p != 0 && side(p) == by && kinds.contains(&(p & 7))
            })
        };
        let slides = |ways: &[(i8, i8)], kinds: &[u8]| {
            ways.iter().any(|&way| {
                let mut square = step(at, way);
                while let Some(s) = square
                    && self.board[s as usize] == 0
                {
                    square = step(s, way);
                }
                is(square, kinds)
            })
        };
        // White pawns move up, so they attack from below.
        let below = if by == 0 { 1 } else { -1 };
        is(step(at, (1, below)), &[PAWN])
            || is(step(at, (-1, below)), &[PAWN])
            || JUMPS.iter().any(|&j| is(step(at, j), &[KNIGHT]))
            || STRAIGHT.iter().chain(&DIAGONAL).any(|&w| is(step(at, w), &[KING]))
            || slides(&STRAIGHT, &[ROOK, QUEEN])
            || slides(&DIAGONAL, &[BISHOP, QUEEN])
    }

    fn king_attacked(&self, of: u8) -> bool {
        let king = KING | of << 3;
        let at = self.board.iter().position(|&p| p == king);
        at.is_some_and(|at| self.attacked(at as u8, 1 - of))
    }

    /// Whether the side to move is in check.
    pub fn check(&self) -> bool {
        self.king_attacked(self.turn)
    }

    /// Where the piece could go if its own king did not matter.
    fn reach(&self, from: u8) -> Vec<u8> {
        let piece = self.board[from as usize];
        let mine = side(piece);
        let mut to = Vec::new();
        let foe = |s: u8| self.board[s as usize] != 0 && side(self.board[s as usize]) != mine;
        let open = |s: u8| self.board[s as usize] == 0;
        let slide = |ways: &[(i8, i8)], to: &mut Vec<u8>| {
            for &way in ways {
                let mut square = step(from, way);
                while let Some(s) = square {
                    if open(s) || foe(s) {
                        to.push(s);
                    }
                    square = if open(s) { step(s, way) } else { None };
                }
            }
        };
        match piece & 7 {
            PAWN => {
                let (ahead, home) = if mine == 0 { (-1, 6) } else { (1, 1) };
                if let Some(one) = step(from, (0, ahead)).filter(|&s| open(s)) {
                    to.push(one);
                    let two = step(one, (0, ahead)).filter(|&s| from / 8 == home && open(s));
                    to.extend(two);
                }
                let sides = [step(from, (-1, ahead)), step(from, (1, ahead))];
                to.extend(sides.into_iter().flatten().filter(|&s| foe(s) || s == self.passed));
            }
            KNIGHT => {
                let all = JUMPS.iter().filter_map(|&j| step(from, j));
                to.extend(all.filter(|&s| open(s) || foe(s)));
            }
            BISHOP => slide(&DIAGONAL, &mut to),
            ROOK => slide(&STRAIGHT, &mut to),
            QUEEN => {
                slide(&STRAIGHT, &mut to);
                slide(&DIAGONAL, &mut to);
            }
            KING => {
                let all = STRAIGHT.iter().chain(&DIAGONAL).filter_map(|&w| step(from, w));
                to.extend(all.filter(|&s| open(s) || foe(s)));
                let rights = self.castling >> (mine * 2);
                let safe = |s: u8| !self.attacked(s, 1 - mine);
                if rights & 1 != 0 && open(from + 1) && open(from + 2) && safe(from) && safe(from + 1) {
                    to.push(from + 2);
                }
                let free = |n: u8| open(from - n);
                if rights & 2 != 0 && (1..=3).all(free) && safe(from) && safe(from - 1) {
                    to.push(from - 2);
                }
            }
            _ => {}
        }
        to
    }

    /// Moves without asking whether that is allowed.
    fn moved(&self, from: u8, to: u8, promote: u8) -> Chess {
        let mut next = Chess { seen: Vec::new(), ..self.clone() };
        let piece = self.board[from as usize];
        let kind = piece & 7;
        let taken = self.board[to as usize] != 0;
        next.board[from as usize] = 0;
        next.board[to as usize] = piece;
        next.passed = NONE;
        if kind == PAWN {
            if to == self.passed {
                // The pawn that jumped stands behind the square it passed.
                next.board[(from / 8 * 8 + to % 8) as usize] = 0;
            }
            if from.abs_diff(to) == 16 {
                next.passed = (from + to) / 2;
            }
            if to < 8 || to >= 56 {
                let kind = if (KNIGHT..=QUEEN).contains(&promote) { promote } else { QUEEN };
                next.board[to as usize] = kind | piece & BLACK;
            }
        }
        if kind == KING && from.abs_diff(to) == 2 {
            let (rook, beside) = if to > from { (from + 3, from + 1) } else { (from - 4, from - 1) };
            next.board[beside as usize] = next.board[rook as usize];
            next.board[rook as usize] = 0;
        }
        for (square, right) in [(63, 1), (56, 2), (60, 3), (7, 4), (0, 8), (4, 12)] {
            if from == square || to == square {
                next.castling &= !right;
            }
        }
        next.quiet = if taken || kind == PAWN { 0 } else { self.quiet.saturating_add(1) };
        next.turn = 1 - self.turn;
        next.last = Some((from, to));
        next
    }

    /// Every square the piece at `from` may move to.
    pub fn moves(&self, from: u8) -> Vec<u8> {
        let piece = self.board.get(from as usize).copied().unwrap_or(0);
        if piece == 0 || side(piece) != self.turn {
            return Vec::new();
        }
        let mut to = self.reach(from);
        to.retain(|&t| !self.moved(from, t, QUEEN).king_attacked(self.turn));
        to
    }

    /// Makes a move if it is allowed. `promote` is what a pawn becomes on the
    /// last row; anything unknown is a queen.
    pub fn play(&mut self, from: u8, to: u8, promote: u8) -> bool {
        if self.end().is_some() || !self.moves(from).contains(&to) {
            return false;
        }
        let next = self.moved(from, to, promote);
        let mut seen = std::mem::take(&mut self.seen);
        // Nothing from before a capture or a pawn move can come back.
        if next.quiet == 0 {
            seen.clear();
        }
        seen.push((next.board, next.turn, next.castling, next.passed));
        *self = Chess { seen, ..next };
        true
    }

    pub fn end(&self) -> Option<End> {
        if (0..64).all(|from| self.moves(from).is_empty()) {
            return Some(if self.check() { End::Mate } else { End::Stalemate });
        }
        let repeats = self.seen.last().map_or(0, |now| self.seen.iter().filter(|s| *s == now).count());
        // A king alone, or with one bishop or knight, cannot win.
        let mut others = self.board.iter().map(|p| p & 7).filter(|k| *k != 0 && *k != KING);
        let weak = match (others.next(), others.next()) {
            (None, _) => true,
            (Some(k), None) => k == KNIGHT || k == BISHOP,
            _ => false,
        };
        (weak || repeats >= 3 || self.quiet >= QUIET_LIMIT).then_some(End::Draw)
    }

    pub fn to_bytes(&self) -> [u8; CHESS_BYTES] {
        let (from, to) = self.last.unwrap_or((NONE, NONE));
        let mut out = [0; CHESS_BYTES];
        out[..64].copy_from_slice(&self.board);
        out[64..].copy_from_slice(&[self.turn, self.castling, self.passed, self.quiet, from, to]);
        out
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let (board, rest) = bytes.split_first_chunk::<64>()?;
        let &[turn, castling, passed, quiet, from, to] = rest else { return None };
        let square = |s: u8| s < 64 || s == NONE;
        let known = board.iter().all(|p| *p == 0 || (*p < 16 && (PAWN..=KING).contains(&(p & 7))))
            && turn < 2
            && castling < 16
            && [passed, from, to].into_iter().all(square)
            // The rules look next to the king when castling.
            && (castling & 3 == 0 || board[60] == KING)
            && (castling & 12 == 0 || board[4] == KING | BLACK);
        known.then_some(Chess {
            board: *board,
            turn,
            castling,
            passed,
            quiet,
            last: (from != NONE && to != NONE).then_some((from, to)),
            seen: Vec::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "e2" as a number.
    fn at(name: &str) -> u8 {
        let b = name.as_bytes();
        (8 - (b[1] - b'0')) * 8 + b[0] - b'a'
    }

    fn play(game: &mut Chess, moves: &str) {
        for m in moves.split_whitespace() {
            assert!(game.play(at(&m[..2]), at(&m[2..4]), QUEEN), "{m} was refused");
        }
    }

    /// Reads the first four fields of a position in the usual notation.
    fn position(fen: &str) -> Chess {
        let fields: Vec<_> = fen.split(' ').collect();
        let mut game = Chess { board: [0; 64], castling: 0, ..Chess::default() };
        let mut n = 0;
        for c in fields[0].chars() {
            if let Some(gap) = c.to_digit(10) {
                n += gap as usize;
            } else if c != '/' {
                let kind = " pnbrqk".find(c.to_ascii_lowercase()).unwrap() as u8;
                game.board[n] = kind | if c.is_lowercase() { BLACK } else { 0 };
                n += 1;
            }
        }
        game.turn = (fields[1] == "b") as u8;
        for c in fields[2].chars() {
            game.castling |= match c { 'K' => 1, 'Q' => 2, 'k' => 4, 'q' => 8, _ => 0 };
        }
        if fields[3] != "-" {
            game.passed = at(fields[3]);
        }
        game
    }

    /// Counts all games of a length. The right numbers are well known.
    fn count(game: &Chess, depth: u32) -> u64 {
        let mut sum = 0;
        for from in 0..64 {
            for to in game.moves(from) {
                let last_row = game.board[from as usize] & 7 == PAWN && (to < 8 || to >= 56);
                for promote in if last_row { KNIGHT..=QUEEN } else { QUEEN..=QUEEN } {
                    sum += if depth == 1 { 1 } else { count(&game.moved(from, to, promote), depth - 1) };
                }
            }
        }
        sum
    }

    #[test]
    fn the_number_of_possible_games_is_right() {
        assert_eq!(count(&Chess::default(), 3), 8_902);
        // Castling, promotion and pawns taken in passing, all at once.
        let busy = position("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -");
        assert_eq!((count(&busy, 1), count(&busy, 2), count(&busy, 3)), (48, 2_039, 97_862));
        let pins = position("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -");
        assert_eq!((count(&pins, 1), count(&pins, 2), count(&pins, 3)), (14, 191, 2_812));
        let pawns = position("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -");
        assert_eq!((count(&pawns, 1), count(&pawns, 2), count(&pawns, 3)), (44, 1_486, 62_379));
    }

    #[test]
    fn games_end_the_right_way() {
        let mut fool = Chess::default();
        play(&mut fool, "f2f3 e7e5 g2g4 d8h4");
        assert_eq!((fool.end(), fool.turn), (Some(End::Mate), 0));
        assert!(!fool.play(at("e2"), at("e4"), QUEEN), "nobody moves after the end");

        assert_eq!(position("7k/5Q2/6K1/8/8/8/8/8 b - -").end(), Some(End::Stalemate));
        assert_eq!(position("7k/8/6K1/8/8/8/8/6N1 w - -").end(), Some(End::Draw));
        assert_eq!(position("7k/8/6K1/8/8/8/8/6R1 w - -").end(), None);

        let mut dance = Chess::default();
        play(&mut dance, "g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1 f6g8 g1f3");
        assert_eq!(dance.end(), Some(End::Draw), "the third time in the same position");
    }

    #[test]
    fn a_game_survives_a_round_trip() {
        let mut game = Chess::default();
        play(&mut game, "e2e4 a7a6 e4e5 d7d5");
        let copy = Chess::from_bytes(&game.to_bytes()).unwrap();
        assert_eq!(copy.moves(at("e5")), [at("e6"), at("d6")], "takes in passing");
        assert_eq!(copy.to_bytes(), game.to_bytes());

        let mut bad = game.to_bytes();
        bad[4] = 0; // a king that is gone cannot castle
        assert!(Chess::from_bytes(&bad).is_none());
        assert!(Chess::from_bytes(&bad[1..]).is_none());
    }
}
