//! Things to take out anywhere: a boombox, a ball and games for two. A pup has
//! at most one of its toys out at a time, and everybody may use it.

use crate::chess::{Chess, End};

/// Toys are owned like clothes, in a slot of their own after `look::SLOTS`.
pub const TOY_SLOT: u8 = 5;
/// How near a pup must be to use a toy, in pixels.
pub const NEAR: i32 = 46;
/// Players of a game sit this far to the left and right of it.
pub const SEAT: (i32, i32) = (21, 1);
/// Nobody.
pub const EMPTY: u32 = 0;

pub const DICE: u8 = 0;
pub const BALL: u8 = 1;
pub const FOUR: u8 = 2;
pub const BOOMBOX: u8 = 3;
pub const CHESS: u8 = 4;

pub struct Toy {
    pub name: &'static str,
    pub price: u32,
    pub about: &'static str,
}

pub static TOYS: [Toy; 5] = [
    Toy { name: "Dice", price: 80, about: "Roll two dice. Everybody near sees what falls." },
    Toy { name: "Ball", price: 150, about: "Run into it or click it, and off it goes." },
    Toy { name: "Four in a row", price: 250, about: "A quick game for two pups." },
    Toy { name: "Boombox", price: 450, about: "Four tapes. Everybody near hears the music." },
    Toy { name: "Chess board", price: 600, about: "The real game with all its rules, for two pups." },
];

/// What the boombox plays. The music is written in `web/tapes.js`.
pub const TAPES: [&str; 4] = ["Puddle jumper", "Night drive", "Porch waltz", "Rainy window"];

pub const FOUR_W: usize = 7;
pub const FOUR_H: usize = 6;

/// Four in a row. Seats are 0 and 1, empty places are 2.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Four {
    /// Rows from the top.
    pub cells: [u8; FOUR_W * FOUR_H],
    pub turn: u8,
    pub last: Option<u8>,
}

impl Default for Four {
    fn default() -> Self {
        Four { cells: [2; FOUR_W * FOUR_H], turn: 0, last: None }
    }
}

impl Four {
    /// The place where a piece dropped into a column comes to rest.
    pub fn rest(&self, column: u8) -> Option<u8> {
        let column = column as usize;
        let free = |row: &usize| column < FOUR_W && self.cells[row * FOUR_W + column] == 2;
        (0..FOUR_H).rev().find(free).map(|row| (row * FOUR_W + column) as u8)
    }

    pub fn play(&mut self, column: u8) -> bool {
        let Some(at) = self.rest(column).filter(|_| self.end().is_none()) else { return false };
        self.cells[at as usize] = self.turn;
        self.turn = 1 - self.turn;
        self.last = Some(at);
        true
    }

    /// The four places that won.
    pub fn line(&self) -> Option<[u8; 4]> {
        let (w, h) = (FOUR_W as i32, FOUR_H as i32);
        for at in 0..w * h {
            let owner = self.cells[at as usize];
            for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                let (x, y) = (at % w + dx * 3, at / w + dy * 3);
                let four = [0, 1, 2, 3].map(|n| at + n * (dy * w + dx));
                if owner < 2
                    && (0..w).contains(&x)
                    && y < h
                    && four.iter().all(|&p| self.cells[p as usize] == owner)
                {
                    return Some(four.map(|p| p as u8));
                }
            }
        }
        None
    }

    fn end(&self) -> Option<Outcome> {
        if self.line().is_some() {
            Some(Outcome::Won(1 - self.turn))
        } else {
            self.cells.iter().all(|c| *c < 2).then_some(Outcome::Draw)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The seat that won.
    Won(u8),
    Draw,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Board {
    Four(Four),
    Chess(Box<Chess>),
}

impl Board {
    pub fn turn(&self) -> u8 {
        match self {
            Board::Four(g) => g.turn,
            Board::Chess(g) => g.turn,
        }
    }

    pub fn started(&self) -> bool {
        match self {
            Board::Four(g) => g.last.is_some(),
            Board::Chess(g) => g.started(),
        }
    }

    pub fn play(&mut self, a: u8, b: u8, c: u8) -> bool {
        match self {
            Board::Four(g) => g.play(a),
            Board::Chess(g) => g.play(a, b, c),
        }
    }

    pub fn end(&self) -> Option<Outcome> {
        match self {
            Board::Four(g) => g.end(),
            Board::Chess(g) => g.end().map(|end| match end {
                End::Mate => Outcome::Won(1 - g.turn),
                End::Stalemate | End::Draw => Outcome::Draw,
            }),
        }
    }

    fn fresh(&self) -> Board {
        match self {
            Board::Four(_) => Board::Four(Four::default()),
            Board::Chess(_) => Board::Chess(Box::default()),
        }
    }
}

/// A board and who sits at it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub board: Board,
    /// Player ids, `EMPTY` for a free seat.
    pub seats: [u32; 2],
    /// Set when the game is over. The server knows about draws by repetition
    /// that cannot be seen on the board.
    pub outcome: Option<Outcome>,
}

impl Table {
    pub fn new(board: Board) -> Self {
        Table { board, seats: [EMPTY; 2], outcome: None }
    }

    pub fn seat_of(&self, player: u32) -> Option<u8> {
        self.seats.iter().position(|&s| s == player && s != EMPTY).map(|s| s as u8)
    }

    /// Whether the player may move now. Whoever sits alone plays both sides.
    pub fn may_play(&self, player: u32) -> bool {
        let Some(seat) = self.seat_of(player) else { return false };
        self.outcome.is_none() && (seat == self.board.turn() || self.seats[1 - seat as usize] == EMPTY)
    }

    pub fn play(&mut self, player: u32, (a, b, c): (u8, u8, u8)) -> bool {
        let played = self.may_play(player) && self.board.play(a, b, c);
        if played {
            self.outcome = self.board.end();
        }
        played
    }

    pub fn restart(&mut self) {
        self.board = self.board.fresh();
        self.outcome = None;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// `by` rolled them, `rolls` counts so that equal rolls are noticed.
    Dice { faces: [u8; 2], rolls: u8, by: u32 },
    Ball,
    Boombox { tape: Option<u8> },
    Table(Table),
}

impl State {
    pub fn new(kind: u8) -> Option<Self> {
        Some(match kind {
            DICE => State::Dice { faces: [6, 6], rolls: 0, by: EMPTY },
            BALL => State::Ball,
            FOUR => State::Table(Table::new(Board::Four(Four::default()))),
            BOOMBOX => State::Boombox { tape: Some(0) },
            CHESS => State::Table(Table::new(Board::Chess(Box::default()))),
            _ => return None,
        })
    }

    pub fn kind(&self) -> u8 {
        match self {
            State::Dice { .. } => DICE,
            State::Ball => BALL,
            State::Boombox { .. } => BOOMBOX,
            State::Table(Table { board: Board::Four(_), .. }) => FOUR,
            State::Table(Table { board: Board::Chess(_), .. }) => CHESS,
        }
    }
}

/// A toy that is out in the world. It is known by its owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub owner: u32,
    pub x: u16,
    pub y: u16,
    pub state: State,
}

impl Placed {
    /// Where the player on a seat puts their feet.
    pub fn seat(&self, seat: u8) -> (i32, i32) {
        let dx = if seat == 0 { -SEAT.0 } else { SEAT.0 };
        (self.x as i32 + dx, self.y as i32 + SEAT.1)
    }

    pub fn near(&self, (x, y): (i32, i32)) -> bool {
        let (dx, dy) = (x - self.x as i32, y - self.y as i32);
        dx * dx + dy * dy <= NEAR * NEAR
    }
}

/// What a pup does with a toy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Rolls the dice or kicks the ball.
    Touch,
    /// Puts a tape in; `None` turns the boombox off.
    Tape(Option<u8>),
    Sit(u8),
    Rise,
    /// A column, or two squares and what a pawn becomes.
    Play(u8, u8, u8),
    /// Starts again when the game is over or nobody sits on the other side.
    Restart,
    GiveUp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_in_a_row_wins_in_every_direction() {
        for (columns, winner) in [
            (&[0, 0, 1, 1, 2, 2, 3][..], 0),
            (&[0, 1, 0, 1, 0, 1, 0], 0),
            (&[0, 1, 1, 2, 2, 3, 2, 3, 3, 6, 3], 0),
            (&[6, 3, 2, 2, 1, 1, 5, 1, 0, 0, 0, 0], 1),
        ] {
            let mut game = Four::default();
            for (n, &c) in columns.iter().enumerate() {
                assert_eq!(game.end(), None, "{columns:?} ended after {n}");
                assert!(game.play(c));
            }
            assert_eq!(game.end(), Some(Outcome::Won(winner)), "{columns:?}");
            assert!(!game.play(4), "nobody moves after the end");
        }
    }

    #[test]
    fn columns_fill_up() {
        let mut game = Four::default();
        for _ in 0..FOUR_H {
            assert!(game.play(3));
        }
        assert!(!game.play(3));
        assert!(!game.play(7));
        assert_eq!(game.rest(3), None);
    }

    #[test]
    fn only_the_player_whose_turn_it_is_moves() {
        let Some(State::Table(mut t)) = State::new(CHESS) else { panic!() };
        t.seats = [7, EMPTY];
        assert!(t.play(7, (52, 36, 0)), "e4");
        assert!(t.play(7, (12, 28, 0)), "alone, both sides");
        t.seats[1] = 8;
        assert!(!t.play(8, (11, 27, 0)));
        assert!(!t.play(9, (62, 45, 0)));
        assert!(t.play(7, (62, 45, 0)));
        assert!(!t.play(7, (57, 42, 0)));
    }
}
