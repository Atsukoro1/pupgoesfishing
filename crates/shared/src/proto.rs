//! Messages between the browser and the server: one message per WebSocket
//! binary frame, a tag byte followed by little-endian fields.

use crate::chess::{CHESS_BYTES, Chess};
use crate::look::{LOOK_BYTES, Look};
use crate::together::DEEDS;
use crate::toys::{self, Act, Board, FOUR_H, FOUR_W, Four, Outcome, Placed, State, TAPES, Table};
use crate::voice::{VOICE_BYTES, Voice};

/// Raise this whenever a message changes. Old clients are asked to reload.
pub const VERSION: u8 = 4;
pub const MAX_NAME_CHARS: usize = 16;
pub const MAX_CHAT_CHARS: usize = 160;
/// Largest frame the server accepts from a browser.
pub const MAX_CLIENT_FRAME: usize = 1024;
/// Walking speed in pixels per second.
pub const WALK_SPEED: u32 = 72;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pose {
    #[default]
    Stand,
    Walk,
    Sit,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Dir {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Motion {
    pub x: u16,
    pub y: u16,
    pub dir: Dir,
    pub pose: Pose,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub id: u32,
    /// Stays the same on every visit, so that a muted pup stays muted.
    pub who: u32,
    pub name: String,
    pub look: Look,
    pub voice: Voice,
    pub motion: Motion,
    pub bobber: Option<(u16, u16)>,
}

/// One row of a player's fish collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogEntry {
    pub species: u16,
    pub count: u32,
    pub best_mm: u16,
    pub shinies: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientMsg {
    /// `code` is the recovery code, empty for a new player.
    Hello { version: u8, code: String, name: String },
    Move(Motion),
    Cast { x: u16, y: u16 },
    /// Take the line out of the water.
    PullIn,
    /// Answer a bite and start the reeling minigame.
    StartReel,
    /// Tap in the minigame, `t_ms` after the current swing appeared.
    Tap { t_ms: u16 },
    Chat(String),
    Emote(u8),
    Buy { slot: u8, row: u8 },
    SetLook(Look),
    Rename(String),
    SetVoice(Voice),
    /// Takes a toy out, instead of the one that may be out already.
    PutToy(u8),
    /// Packs the own toy up.
    PackToy,
    /// Uses the toy of a player.
    UseToy { owner: u32, act: Act },
    /// Asks a pup for something from `together::DEEDS`.
    Offer { to: u32, deed: u8 },
    /// Accepts or turns down what a pup asked for.
    Answer { from: u32, deed: u8, yes: bool },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerMsg {
    Welcome {
        id: u32,
        /// Sent once, when the account is created. Empty for returning players.
        code: String,
        server_ms: u64,
        raining: bool,
        coins: u32,
        owned: Vec<(u8, u8)>,
        log: Vec<LogEntry>,
    },
    /// The server closes the connection after this.
    Refused(String),
    /// A player appeared, or their name or look changed.
    Player(Player),
    Left(u32),
    Moved(Vec<(u32, Motion)>),
    /// The server did not accept a move; go back to this position.
    MoveBack(Motion),
    Bobber { id: u32, at: Option<(u16, u16)> },
    Bite { seed: u32 },
    /// The bite or reel ended without a fish for this player. From now on the
    /// pup fishes `alone`: slowly, but it lands what bites by itself.
    BiteOver { alone: bool },
    Caught { id: u32, species: u16, size_mm: u16, shiny: bool },
    Coins(u32),
    Owned { slot: u8, row: u8 },
    Chat { id: u32, text: String },
    Emote { id: u32, emote: u8 },
    Weather { raining: bool },
    /// A short message for this player only.
    Notice(String),
    /// A toy was taken out, or something about it changed.
    Toy(Placed),
    ToyGone(u32),
    /// A pup asks another one for something. Only these two know.
    Offer { from: u32, to: u32, deed: u8 },
    /// The offer was turned down, forgotten or accepted.
    OfferOver { from: u32, to: u32 },
    /// Two pups do something together: `a` asked, and stands there now.
    Together { a: u32, b: u32, deed: u8, at: Motion },
}

/// Removes control characters and extra spaces and limits the length.
pub fn clean_text(text: &str, max_chars: usize) -> String {
    let visible: String =
        text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let joined = visible.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.chars().take(max_chars).collect::<String>().trim_end().to_string()
}

#[derive(Default)]
struct Out(Vec<u8>);

impl Out {
    fn tag(tag: u8) -> Self {
        Out(vec![tag])
    }
    fn u8(mut self, v: u8) -> Self {
        self.0.push(v);
        self
    }
    fn u16(mut self, v: u16) -> Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn u32(mut self, v: u32) -> Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn u64(mut self, v: u64) -> Self {
        self.0.extend(v.to_le_bytes());
        self
    }
    fn str(self, v: &str) -> Self {
        let mut out = self.u16(v.len() as u16);
        out.0.extend(v.as_bytes());
        out
    }
    fn motion(self, m: &Motion) -> Self {
        self.u16(m.x).u16(m.y).u8(m.dir as u8).u8(m.pose as u8)
    }
    fn look(mut self, look: &Look) -> Self {
        self.0.extend(look.to_bytes());
        self
    }
    fn voice(mut self, voice: &Voice) -> Self {
        self.0.extend(voice.to_bytes());
        self
    }
    /// A small number that may be missing.
    fn maybe(self, v: Option<u8>) -> Self {
        self.u8(v.unwrap_or(u8::MAX))
    }
    fn act(self, act: Act) -> Self {
        let [tag, a, b, c] = match act {
            Act::Touch => [0; 4],
            Act::Tape(tape) => [1, tape.unwrap_or(u8::MAX), 0, 0],
            Act::Sit(seat) => [2, seat, 0, 0],
            Act::Rise => [3, 0, 0, 0],
            Act::Play(a, b, c) => [4, a, b, c],
            Act::Restart => [5, 0, 0, 0],
            Act::GiveUp => [6, 0, 0, 0],
        };
        self.u8(tag).u8(a).u8(b).u8(c)
    }
    fn toy(self, toy: &Placed) -> Self {
        let out = self.u32(toy.owner).u16(toy.x).u16(toy.y).u8(toy.state.kind());
        match &toy.state {
            State::Dice { faces, rolls, by } => {
                out.u8(faces[0]).u8(faces[1]).u8(*rolls).u32(*by)
            }
            State::Ball => out,
            State::Boombox { tape } => out.maybe(*tape),
            State::Table(t) => {
                let outcome = match t.outcome {
                    None => 0,
                    Some(Outcome::Won(seat)) => 1 + seat,
                    Some(Outcome::Draw) => 3,
                };
                let mut out = out.u32(t.seats[0]).u32(t.seats[1]).u8(outcome);
                match &t.board {
                    Board::Chess(game) => out.0.extend(game.to_bytes()),
                    Board::Four(game) => {
                        out.0.extend(game.cells);
                        out = out.u8(game.turn).maybe(game.last);
                    }
                }
                out
            }
        }
    }
    fn spot(self, at: Option<(u16, u16)>) -> Self {
        let (x, y) = at.unwrap_or((u16::MAX, u16::MAX));
        self.u16(x).u16(y)
    }
    fn list<T>(self, items: &[T], mut each: impl FnMut(Self, &T) -> Self) -> Self {
        let mut out = self.u16(items.len() as u16);
        for item in items {
            out = each(out, item);
        }
        out
    }
}

struct In<'a>(&'a [u8]);

impl In<'_> {
    fn bytes<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }
    fn u8(&mut self) -> Option<u8> {
        self.bytes::<1>().map(|b| b[0])
    }
    fn u16(&mut self) -> Option<u16> {
        self.bytes().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        self.bytes().map(u32::from_le_bytes)
    }
    fn u64(&mut self) -> Option<u64> {
        self.bytes().map(u64::from_le_bytes)
    }
    fn bool(&mut self) -> Option<bool> {
        self.u8().map(|b| b != 0)
    }
    fn str(&mut self) -> Option<String> {
        let len = self.u16()? as usize;
        let (head, rest) = self.0.split_at_checked(len)?;
        self.0 = rest;
        String::from_utf8(head.to_vec()).ok()
    }
    fn motion(&mut self) -> Option<Motion> {
        Some(Motion {
            x: self.u16()?,
            y: self.u16()?,
            dir: match self.u8()? {
                0 => Dir::Down,
                1 => Dir::Up,
                2 => Dir::Left,
                3 => Dir::Right,
                _ => return None,
            },
            pose: match self.u8()? {
                0 => Pose::Stand,
                1 => Pose::Walk,
                2 => Pose::Sit,
                _ => return None,
            },
        })
    }
    fn look(&mut self) -> Option<Look> {
        Look::from_bytes(&self.bytes::<LOOK_BYTES>()?)
    }
    fn voice(&mut self) -> Option<Voice> {
        Voice::from_bytes(&self.bytes::<VOICE_BYTES>()?)
    }
    fn deed(&mut self) -> Option<u8> {
        self.u8().filter(|d| (*d as usize) < DEEDS.len())
    }
    /// A number below `limit` that may be missing.
    fn maybe(&mut self, limit: usize) -> Option<Option<u8>> {
        match self.u8()? {
            u8::MAX => Some(None),
            v => ((v as usize) < limit).then_some(Some(v)),
        }
    }
    fn act(&mut self) -> Option<Act> {
        let [tag, a, b, c] = self.bytes()?;
        Some(match tag {
            0 => Act::Touch,
            1 => Act::Tape(In(&[a]).maybe(TAPES.len())?),
            2 if a < 2 => Act::Sit(a),
            3 => Act::Rise,
            4 => Act::Play(a, b, c),
            5 => Act::Restart,
            6 => Act::GiveUp,
            _ => return None,
        })
    }
    fn toy(&mut self) -> Option<Placed> {
        let (owner, x, y) = (self.u32()?, self.u16()?, self.u16()?);
        let state = match self.u8()? {
            toys::DICE => {
                let faces = self.bytes()?;
                let real = faces.iter().all(|f| (1..=6).contains(f));
                State::Dice { faces, rolls: self.u8()?, by: self.u32().filter(|_| real)? }
            }
            toys::BALL => State::Ball,
            toys::BOOMBOX => State::Boombox { tape: self.maybe(TAPES.len())? },
            kind @ (toys::FOUR | toys::CHESS) => {
                let seats = [self.u32()?, self.u32()?];
                let outcome = match self.u8()? {
                    0 => None,
                    won @ (1 | 2) => Some(Outcome::Won(won - 1)),
                    3 => Some(Outcome::Draw),
                    _ => return None,
                };
                let board = if kind == toys::CHESS {
                    Board::Chess(Box::new(Chess::from_bytes(&self.bytes::<CHESS_BYTES>()?)?))
                } else {
                    let cells: [u8; FOUR_W * FOUR_H] = self.bytes()?;
                    let turn = self.u8()?;
                    let last = self.maybe(cells.len())?;
                    if turn > 1 || cells.iter().any(|c| *c > 2) {
                        return None;
                    }
                    Board::Four(Four { cells, turn, last })
                };
                State::Table(Table { board, seats, outcome })
            }
            _ => return None,
        };
        Some(Placed { owner, x, y, state })
    }
    fn spot(&mut self) -> Option<Option<(u16, u16)>> {
        let at = (self.u16()?, self.u16()?);
        Some((at != (u16::MAX, u16::MAX)).then_some(at))
    }
    fn list<T>(&mut self, mut each: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
        let len = self.u16()?;
        (0..len).map(|_| each(self)).collect()
    }
    /// Rejects frames with bytes left over.
    fn end<T>(self, msg: T) -> Option<T> {
        self.0.is_empty().then_some(msg)
    }
}

impl ClientMsg {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Hello { version, code, name } => {
                Out::tag(0).u8(*version).str(code).str(name)
            }
            Self::Move(m) => Out::tag(1).motion(m),
            Self::Cast { x, y } => Out::tag(2).u16(*x).u16(*y),
            Self::PullIn => Out::tag(3),
            Self::StartReel => Out::tag(4),
            Self::Tap { t_ms } => Out::tag(5).u16(*t_ms),
            Self::Chat(text) => Out::tag(6).str(text),
            Self::Emote(n) => Out::tag(7).u8(*n),
            Self::Buy { slot, row } => Out::tag(8).u8(*slot).u8(*row),
            Self::SetLook(look) => Out::tag(9).look(look),
            Self::Rename(name) => Out::tag(10).str(name),
            Self::SetVoice(voice) => Out::tag(11).voice(voice),
            Self::PutToy(kind) => Out::tag(12).u8(*kind),
            Self::PackToy => Out::tag(13),
            Self::UseToy { owner, act } => Out::tag(14).u32(*owner).act(*act),
            Self::Offer { to, deed } => Out::tag(15).u32(*to).u8(*deed),
            Self::Answer { from, deed, yes } => Out::tag(16).u32(*from).u8(*deed).u8(*yes as u8),
        }
        .0
    }

    pub fn decode(frame: &[u8]) -> Option<Self> {
        let mut r = In(frame);
        let msg = match r.u8()? {
            // The version comes first so that it can be read from any version.
            0 => Self::Hello { version: r.u8()?, code: r.str()?, name: r.str()? },
            1 => Self::Move(r.motion()?),
            2 => Self::Cast { x: r.u16()?, y: r.u16()? },
            3 => Self::PullIn,
            4 => Self::StartReel,
            5 => Self::Tap { t_ms: r.u16()? },
            6 => Self::Chat(r.str()?),
            7 => Self::Emote(r.u8()?),
            8 => Self::Buy { slot: r.u8()?, row: r.u8()? },
            9 => Self::SetLook(r.look()?),
            10 => Self::Rename(r.str()?),
            11 => Self::SetVoice(r.voice()?),
            12 => Self::PutToy(r.u8()?),
            13 => Self::PackToy,
            14 => Self::UseToy { owner: r.u32()?, act: r.act()? },
            15 => Self::Offer { to: r.u32()?, deed: r.deed()? },
            16 => Self::Answer { from: r.u32()?, deed: r.u8()?, yes: r.bool()? },
            _ => return None,
        };
        r.end(msg)
    }
}

impl ServerMsg {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Welcome { id, code, server_ms, raining, coins, owned, log } => Out::tag(0)
                .u32(*id)
                .str(code)
                .u64(*server_ms)
                .u8(*raining as u8)
                .u32(*coins)
                .list(owned, |o, (slot, row)| o.u8(*slot).u8(*row))
                .list(log, |o, e| {
                    o.u16(e.species).u32(e.count).u16(e.best_mm).u16(e.shinies)
                }),
            Self::Refused(why) => Out::tag(1).str(why),
            Self::Player(p) => Out::tag(2)
                .u32(p.id)
                .u32(p.who)
                .str(&p.name)
                .look(&p.look)
                .voice(&p.voice)
                .motion(&p.motion)
                .spot(p.bobber),
            Self::Left(id) => Out::tag(3).u32(*id),
            Self::Moved(list) => Out::tag(4).list(list, |o, (id, m)| o.u32(*id).motion(m)),
            Self::MoveBack(m) => Out::tag(5).motion(m),
            Self::Bobber { id, at } => Out::tag(6).u32(*id).spot(*at),
            Self::Bite { seed } => Out::tag(7).u32(*seed),
            Self::BiteOver { alone } => Out::tag(8).u8(*alone as u8),
            Self::Caught { id, species, size_mm, shiny } => {
                Out::tag(9).u32(*id).u16(*species).u16(*size_mm).u8(*shiny as u8)
            }
            Self::Coins(n) => Out::tag(10).u32(*n),
            Self::Owned { slot, row } => Out::tag(11).u8(*slot).u8(*row),
            Self::Chat { id, text } => Out::tag(12).u32(*id).str(text),
            Self::Emote { id, emote } => Out::tag(13).u32(*id).u8(*emote),
            Self::Weather { raining } => Out::tag(14).u8(*raining as u8),
            Self::Notice(text) => Out::tag(15).str(text),
            Self::Toy(toy) => Out::tag(16).toy(toy),
            Self::ToyGone(owner) => Out::tag(17).u32(*owner),
            Self::Offer { from, to, deed } => Out::tag(18).u32(*from).u32(*to).u8(*deed),
            Self::OfferOver { from, to } => Out::tag(19).u32(*from).u32(*to),
            Self::Together { a, b, deed, at } => Out::tag(20).u32(*a).u32(*b).u8(*deed).motion(at),
        }
        .0
    }

    pub fn decode(frame: &[u8]) -> Option<Self> {
        let mut r = In(frame);
        let msg = match r.u8()? {
            0 => Self::Welcome {
                id: r.u32()?,
                code: r.str()?,
                server_ms: r.u64()?,
                raining: r.bool()?,
                coins: r.u32()?,
                owned: r.list(|r| Some((r.u8()?, r.u8()?)))?,
                log: r.list(|r| {
                    Some(LogEntry {
                        species: r.u16()?,
                        count: r.u32()?,
                        best_mm: r.u16()?,
                        shinies: r.u16()?,
                    })
                })?,
            },
            1 => Self::Refused(r.str()?),
            2 => Self::Player(Player {
                id: r.u32()?,
                who: r.u32()?,
                name: r.str()?,
                look: r.look()?,
                voice: r.voice()?,
                motion: r.motion()?,
                bobber: r.spot()?,
            }),
            3 => Self::Left(r.u32()?),
            4 => Self::Moved(r.list(|r| Some((r.u32()?, r.motion()?)))?),
            5 => Self::MoveBack(r.motion()?),
            6 => Self::Bobber { id: r.u32()?, at: r.spot()? },
            7 => Self::Bite { seed: r.u32()? },
            8 => Self::BiteOver { alone: r.bool()? },
            9 => Self::Caught {
                id: r.u32()?,
                species: r.u16()?,
                size_mm: r.u16()?,
                shiny: r.bool()?,
            },
            10 => Self::Coins(r.u32()?),
            11 => Self::Owned { slot: r.u8()?, row: r.u8()? },
            12 => Self::Chat { id: r.u32()?, text: r.str()? },
            13 => Self::Emote { id: r.u32()?, emote: r.u8()? },
            14 => Self::Weather { raining: r.bool()? },
            15 => Self::Notice(r.str()?),
            16 => Self::Toy(r.toy()?),
            17 => Self::ToyGone(r.u32()?),
            18 => Self::Offer { from: r.u32()?, to: r.u32()?, deed: r.deed()? },
            19 => Self::OfferOver { from: r.u32()?, to: r.u32()? },
            20 => Self::Together { a: r.u32()?, b: r.u32()?, deed: r.deed()?, at: r.motion()? },
            _ => return None,
        };
        r.end(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    const M: Motion = Motion { x: 700, y: 900, dir: Dir::Left, pose: Pose::Sit };

    fn client_messages() -> Vec<ClientMsg> {
        vec![
            ClientMsg::Hello { version: VERSION, code: "ABC".into(), name: "Žofka 🐶".into() },
            ClientMsg::Move(M),
            ClientMsg::Cast { x: 1, y: 65000 },
            ClientMsg::PullIn,
            ClientMsg::StartReel,
            ClientMsg::Tap { t_ms: 1234 },
            ClientMsg::Chat("ahoj, berou?".into()),
            ClientMsg::Emote(3),
            ClientMsg::Offer { to: 70_000, deed: 1 },
            ClientMsg::Answer { from: 9, deed: 2, yes: true },
            ClientMsg::Buy { slot: 2, row: 7 },
            ClientMsg::SetLook(crate::look::presets()[5].1),
            ClientMsg::Rename("Rex".into()),
            ClientMsg::SetVoice(Voice::of(3)),
            ClientMsg::PutToy(4),
            ClientMsg::PackToy,
            ClientMsg::UseToy { owner: 9, act: Act::Touch },
            ClientMsg::UseToy { owner: 9, act: Act::Tape(Some(3)) },
            ClientMsg::UseToy { owner: 9, act: Act::Tape(None) },
            ClientMsg::UseToy { owner: 9, act: Act::Sit(1) },
            ClientMsg::UseToy { owner: 9, act: Act::Play(52, 36, 5) },
        ]
    }

    fn toys() -> impl Iterator<Item = ServerMsg> {
        (0..toys::TOYS.len() as u8).map(|kind| {
            let mut state = State::new(kind).unwrap();
            assert_eq!(state.kind(), kind);
            if let State::Table(t) = &mut state {
                t.seats = [5, 6];
                assert!(t.board.play(3, 0, 0) || t.board.play(52, 36, 0));
                t.outcome = Some(Outcome::Won(1));
            }
            ServerMsg::Toy(Placed { owner: 5, x: 700, y: 800, state })
        })
    }

    fn server_messages() -> Vec<ServerMsg> {
        let entry = LogEntry { species: 99, count: 100_000, best_mm: 900, shinies: 2 };
        vec![
            ServerMsg::Welcome {
                id: 5,
                code: "XYZ".into(),
                server_ms: u64::MAX / 3,
                raining: true,
                coins: 77,
                owned: vec![(1, 2), (3, 4)],
                log: vec![entry],
            },
            ServerMsg::Refused("reload".into()),
            ServerMsg::Player(Player {
                id: 9,
                who: 70_001,
                name: "Rex".into(),
                look: crate::look::presets()[3].1,
                voice: Voice::of(9),
                motion: M,
                bobber: Some((10, 20)),
            }),
            ServerMsg::Left(9),
            ServerMsg::Moved(vec![(1, M), (2, Motion::default())]),
            ServerMsg::MoveBack(M),
            ServerMsg::Bobber { id: 9, at: None },
            ServerMsg::Bite { seed: 0xDEAD_BEEF },
            ServerMsg::BiteOver { alone: true },
            ServerMsg::Caught { id: 9, species: 42, size_mm: 512, shiny: true },
            ServerMsg::Coins(12),
            ServerMsg::Owned { slot: 1, row: 1 },
            ServerMsg::Chat { id: 9, text: "haf".into() },
            ServerMsg::Emote { id: 9, emote: 1 },
            ServerMsg::Offer { from: 9, to: 70_000, deed: 5 },
            ServerMsg::OfferOver { from: 9, to: 7 },
            ServerMsg::Together { a: 9, b: 7, deed: 0, at: M },
            ServerMsg::Weather { raining: false },
            ServerMsg::Notice("hi".into()),
            ServerMsg::ToyGone(5),
        ]
        .into_iter()
        .chain(toys())
        .collect()
    }

    #[test]
    fn messages_survive_a_round_trip() {
        for m in client_messages() {
            assert_eq!(ClientMsg::decode(&m.encode()).as_ref(), Some(&m));
        }
        for m in server_messages() {
            assert_eq!(ServerMsg::decode(&m.encode()).as_ref(), Some(&m));
        }
    }

    #[test]
    fn broken_frames_are_rejected_without_panicking() {
        for m in client_messages() {
            let bytes = m.encode();
            for cut in 0..bytes.len() {
                assert_eq!(ClientMsg::decode(&bytes[..cut]), None, "{m:?} cut at {cut}");
            }
            let mut longer = bytes.clone();
            longer.push(0);
            assert_eq!(ClientMsg::decode(&longer), None);
        }
        let mut rng = Rng::new(1);
        for _ in 0..80_000 {
            let len = rng.below(130);
            let junk: Vec<u8> = (0..len).map(|_| rng.below(256) as u8).collect();
            let _ = ClientMsg::decode(&junk);
            let _ = ServerMsg::decode(&junk);
        }
    }

    #[test]
    fn text_is_cleaned_but_not_filtered() {
        assert_eq!(clean_text("  ahoj\n\t svete \u{7} ", 50), "ahoj svete");
        assert_eq!(clean_text("žžžž", 2), "žž");
        assert_eq!(clean_text(" \n ", 10), "");
    }
}
