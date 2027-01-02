//! Messages between the browser and the server: one message per WebSocket
//! binary frame, a tag byte followed by little-endian fields.

use crate::boat::{Boat, HEADINGS};
use crate::byname::{Earned, Profile, SHOWN, Shown};
use crate::drift::Run;
use crate::chess::{CHESS_BYTES, Chess};
use crate::hold::is_hold;
use crate::jukebox::{self, Juke, MAX_SONGS, Room};
use crate::isle::{Edit, MAX_MANY, MAX_TILES, Thing};
use crate::look::{LOOK_BYTES, Look};
use crate::sleeper::{Does, Nap};
use crate::together::DEEDS;
use crate::toys::{self, Act, Board, FOUR_H, FOUR_W, Fly, Four, Outcome, Placed, SONG_LONGEST, SONG_NOTES, Song, State, TAPES, Table};
use crate::voice::{VOICE_BYTES, Voice};

/// Raise this whenever a message changes. Old clients are asked to reload.
pub const VERSION: u8 = 18;
pub const MAX_NAME_CHARS: usize = 16;
pub const MAX_CHAT_CHARS: usize = 160;
/// Whoever was not heard writing for so long has stopped.
pub const WRITING_MS: u64 = 6_000;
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
    pub profile: Profile,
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

/// A fish that swims around the lake with the float of a pup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stray {
    /// Whose float it is.
    pub who: u32,
    pub name: String,
    /// The colour of the float.
    pub color: u32,
    pub rarity: u8,
    pub shadow: u8,
    pub run: Run,
    /// The pup whose line it took. It stays where it is until that is over.
    pub held: Option<u32>,
}

/// Where a pup wants to go.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Goal {
    Lake,
    /// The isle of the pup with this `who`, also the player's own. Or the shop
    /// behind the door where the pup stands, see `room::place_of`.
    Isle(u32),
    /// The isle that an invitation link leads to.
    Link(String),
}

/// What a guest of an isle may do.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Trust {
    /// Not a guest, or no longer.
    #[default]
    None,
    /// May come at any time.
    Visit,
    /// May come and build.
    Build,
    /// Was sent away, and may not even come through an open door or with the
    /// link.
    Away,
}

impl Trust {
    pub fn has_key(self) -> bool {
        matches!(self, Trust::Visit | Trust::Build)
    }
}

/// Somebody the owner of an isle knows or may invite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Friend {
    pub who: u32,
    pub name: String,
    pub trust: Trust,
    /// Where the pup is now: 0 at the lake, else the `who` of the isle's
    /// owner. `None` while it is not in the game.
    pub at: Option<u32>,
}

/// An isle that the player may visit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Host {
    pub who: u32,
    pub name: String,
    pub title: String,
    /// How many pups are there now.
    pub pups: u8,
    /// Open to everybody, or only to guests such as this player.
    pub open: bool,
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
    Travel(Goal),
    /// Changes the isle where the player is.
    Build(Edit),
    /// Names the own isle and opens or closes it for everybody.
    SetIsle { title: String, open: bool },
    /// Asks a pup that is in the game to come to the own isle.
    Invite { who: u32 },
    /// Changes what somebody may do on the own isle.
    SetTrust { who: u32, trust: Trust },
    /// Makes the old invitation link useless and asks for a new one.
    NewLink,
    /// Asks for `ServerMsg::Isles`.
    AskIsles,
    /// Lets a pup off the leash or out of the cage: the one who holds it, or
    /// the pup itself.
    Free(u32),
    /// Puts a row of `byname::BYNAMES` under the name, or `byname::NONE`.
    Wear(u8),
    /// What the pup says when somebody clicks it.
    Says(String),
    /// The player was told of a fish that came home, see `ServerMsg::Home`.
    Heard,
    /// The species to show to others, or none for the rarest.
    Show(Vec<u16>),
    /// Rings the bell of the tower before which the pup stands.
    Ring,
    /// Rents a boat at the mooring where the pup stands.
    Rent,
    /// The pup that rows takes its boat there; `rows` while the oars move.
    Row { x: u16, y: u16, heading: u8, rows: bool },
    /// Gets out of the boat, onto the quay at the nearest mooring.
    Ashore,
    /// Scratches an ear of the sleeper for a moment, see `sleeper::SCRATCH_MS`.
    Scratch { ear: u8 },
    /// Somebody writes a message, or stopped without sending it. Repeated while
    /// it goes on, see `WRITING_MS`. What is written stays in the browser.
    Writes(bool),
    Juke(Juke),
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
        bynames: Vec<Earned>,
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
    /// Something is on the line of the player. `shadow` is half the length of its
    /// shadow, see `Catch::shadow`. `stray` tells whose float it has, and how
    /// often it got away.
    Bite { seed: u32, rarity: u8, shadow: u8, stray: Option<(u32, u8)> },
    /// The bite or reel ended without a fish for this player. From now on the
    /// pup fishes `alone`: slowly, but it lands what bites by itself.
    BiteOver { alone: bool },
    Caught { id: u32, species: u16, size_mm: u16, shiny: bool },
    Coins(u32),
    Owned { slot: u8, row: u8 },
    Chat { id: u32, text: String },
    /// Another pup writes a message, or stopped.
    Writes { id: u32, on: bool },
    Emote { id: u32, emote: u8 },
    Weather { raining: bool },
    /// A short message for this player only.
    Notice(String),
    /// The same, but about something that the pup `who` did. Nobody hears it
    /// from a pup they have muted.
    NoticeOf { who: u32, text: String },
    /// A toy was taken out, or something about it changed.
    Toy(Placed),
    ToyGone(u32),
    /// A pup asks another one for something. Only these two know.
    Offer { from: u32, to: u32, deed: u8 },
    /// The offer was turned down, forgotten or accepted.
    OfferOver { from: u32, to: u32 },
    /// Two pups do something together: `a` asked, and stands there now.
    Together { a: u32, b: u32, deed: u8, at: Motion },
    /// The player arrives somewhere. Everybody and everything that was around
    /// is gone; who and what is here follows.
    Place {
        /// The `who` of the isle's owner, 0 at the lake.
        owner: u32,
        name: String,
        title: String,
        /// Whether the player may build here.
        build: bool,
        /// `Isle::to_bytes`, empty at the lake.
        isle: Vec<u8>,
    },
    /// The isle was changed, by the pup with this id or by the server (0).
    Built { by: u32, edit: Edit },
    /// What was sent last with `ClientMsg::Build` was not possible.
    NotBuilt(String),
    /// The rows of `isle::ITEMS` that the owner of this isle has bought, which
    /// everybody who builds here can use.
    Stock(Vec<u8>),
    /// Whether the player may build here was changed.
    MayBuild(bool),
    /// A pup asks the player to come to its isle.
    Invited { who: u32, name: String, title: String },
    /// The own isle, and where the player may go.
    Isles { title: String, open: bool, link: String, friends: Vec<Friend>, hosts: Vec<Host> },
    /// The pup `id` is on the leash or in the cage of `by`. `new` if it
    /// happens right now.
    Held { id: u32, by: u32, kind: u8, new: bool },
    /// It is free again. `slipped` if it freed itself.
    Freed { id: u32, slipped: bool },
    /// The leash pulls this player here.
    Pulled(Motion),
    /// A pup earned a byname just now.
    Earned { id: u32, what: Earned },
    /// How often a pup did something that leads to a byname, a row of the tallies.
    Tally { row: u8, count: u32 },
    /// A pup put the headphones of somebody's jukebox on, or took them off: `to`
    /// is the account of the owner or 0.
    Listens { id: u32, to: u32 },
    /// What goes on in the headphones of the player, `None` without any.
    Room(Option<Room>),
    /// What a pup shows of itself changed. A new smell follows from `Caught`.
    Profile { id: u32, profile: Profile },
    /// What is on a line now, as rarity and shadow, or that it got away. To its
    /// own player it means that something rarer took the line. Others hear only
    /// of what is at least rare.
    Hooked { id: u32, fish: Option<(u8, u8)> },
    /// The floats that fish drag around the lake, all of them.
    Strays(Vec<Stray>),
    /// Somebody landed the fish that had the player's float, `who` is called `by`.
    /// `entry` is what the book says now.
    Home { who: u32, by: String, size_mm: u16, shiny: bool, entry: LogEntry },
    /// Somebody has rung the bell of the harbour.
    Bell,
    /// Boats that came or went on, each with everybody in it.
    Boats(Vec<Boat>),
    /// A pup got out of a boat and stands there now. Its own boat is gone.
    Ashore { id: u32, at: Motion },
    /// The player's boat cannot be where the browser says.
    RowBack(Boat),
    /// The big sleeper does something else now, or other paws scratch it.
    Sleeper(Nap),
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
    /// Bytes whose number both sides know.
    fn raw(mut self, v: &[u8]) -> Self {
        self.0.extend(v);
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
    fn stray(self, s: &Stray) -> Self {
        let Run { at, since, dash } = s.run;
        let out = self.u32(s.who).str(&s.name).u32(s.color).u8(s.rarity).u8(s.shadow);
        // No pup has the number 0.
        out.u16(at.0).u16(at.1).u64(since).u8(dash as u8).u32(s.held.unwrap_or(0))
    }
    fn boat(self, b: &Boat) -> Self {
        // No pup has the number 0.
        self.u32(b.rower).u32(b.guest.unwrap_or(0)).u16(b.x).u16(b.y).u8(b.heading).u8(b.rows as u8)
    }
    fn earned(self, it: &Earned) -> Self {
        self.u8(it.row).u64(it.ms).str(&it.friend)
    }
    fn profile(self, p: &Profile) -> Self {
        self.u8(p.byname)
            .u16(p.smell.unwrap_or(u16::MAX))
            .str(&p.says)
            .list(&p.shows, |o, s| o.u16(s.species).u16(s.best_mm).u8(s.shiny as u8))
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
    fn bytes(self, v: &[u8]) -> Self {
        let mut out = self.u32(v.len() as u32);
        out.0.extend(v);
        out
    }
    fn tiles(self, tiles: &[(u8, u8, u8)]) -> Self {
        self.list(tiles, |o, t| o.u8(t.0).u8(t.1).u8(t.2))
    }
    fn thing(mut self, thing: &Thing) -> Self {
        thing.write(&mut self.0);
        self
    }
    fn edit(self, edit: &Edit) -> Self {
        match edit {
            Edit::Ground(tiles) => self.u8(0).tiles(tiles),
            Edit::Walls(tiles) => self.u8(1).tiles(tiles),
            Edit::Put(thing) => self.u8(2).thing(thing),
            Edit::Change(thing) => self.u8(3).thing(thing),
            Edit::Take(id) => self.u8(4).u16(*id),
            Edit::Door(x, y) => self.u8(5).u16(*x).u16(*y),
            Edit::Climate(n) => self.u8(6).u8(*n),
            Edit::Grow(n) => self.u8(7).u8(*n),
            Edit::Many(edits) => self.u8(8).list(edits, |out, edit| out.edit(edit)),
        }
    }
    fn toy(self, toy: &Placed) -> Self {
        let out = self.u32(toy.owner).u16(toy.x).u16(toy.y).u8(toy.state.kind());
        match &toy.state {
            State::Dice { faces, rolls, by } => {
                out.u8(faces[0]).u8(faces[1]).u8(*rolls).u32(*by)
            }
            State::Ball => out,
            State::Boombox { tape } => out.maybe(*tape),
            State::Stick { by, thrower } => out.u32(*by).u32(*thrower),
            State::Bubbles { on } | State::Jukebox { on } => out.u8(*on as u8),
            State::Song(s) => {
                let out = out.u8(s.done).u8(s.over as u8).u8(s.best).u8(s.last).u32(s.by).u8(s.presses);
                out.list(&s.notes, |o, n| o.u8(*n))
            }
            State::Firefly { fly, won, late } => {
                let out = out.u32(*won).u8(*late);
                match fly {
                    Fly::Jar => out.u8(0),
                    Fly::Free(x, y) => out.u8(1).u16(*x).u16(*y),
                    Fly::On(id) => out.u8(2).u32(*id),
                }
            }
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
    fn stray(&mut self) -> Option<Stray> {
        Some(Stray {
            who: self.u32()?,
            name: self.str()?,
            color: self.u32()?,
            rarity: self.u8()?,
            shadow: self.u8()?,
            run: Run { at: (self.u16()?, self.u16()?), since: self.u64()?, dash: self.bool()? },
            held: self.u32().map(|id| (id != 0).then_some(id))?,
        })
    }
    fn boat(&mut self) -> Option<Boat> {
        Some(Boat {
            rower: self.u32()?,
            guest: self.u32().map(|id| (id != 0).then_some(id))?,
            x: self.u16()?,
            y: self.u16()?,
            heading: self.heading()?,
            rows: self.bool()?,
        })
    }
    fn heading(&mut self) -> Option<u8> {
        self.u8().filter(|n| *n < HEADINGS)
    }
    fn earned(&mut self) -> Option<Earned> {
        Some(Earned { row: self.u8()?, ms: self.u64()?, friend: self.str()? })
    }
    fn profile(&mut self) -> Option<Profile> {
        Some(Profile {
            byname: self.u8()?,
            smell: self.u16().map(|n| (n != u16::MAX).then_some(n))?,
            says: self.str()?,
            shows: self.list(|r| Some(Shown { species: r.u16()?, best_mm: r.u16()?, shiny: r.bool()? }))?,
        })
    }
    fn deed(&mut self) -> Option<u8> {
        self.u8().filter(|d| (*d as usize) < DEEDS.len())
    }
    fn hold(&mut self) -> Option<u8> {
        self.u8().filter(|d| is_hold(*d))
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
    fn blob(&mut self) -> Option<Vec<u8>> {
        let len = self.u32()? as usize;
        let (head, rest) = self.0.split_at_checked(len)?;
        self.0 = rest;
        Some(head.to_vec())
    }
    fn trust(&mut self) -> Option<Trust> {
        match self.u8()? {
            0 => Some(Trust::None),
            1 => Some(Trust::Visit),
            2 => Some(Trust::Build),
            3 => Some(Trust::Away),
            _ => None,
        }
    }
    fn tiles(&mut self) -> Option<Vec<(u8, u8, u8)>> {
        self.list(|r| Some((r.u8()?, r.u8()?, r.u8()?))).filter(|t| t.len() <= MAX_TILES)
    }
    fn thing(&mut self) -> Option<Thing> {
        Thing::read(&self.bytes::<{ Thing::BYTES }>()?)
    }
    fn edit(&mut self) -> Option<Edit> {
        match self.u8()? {
            8 => {
                let single = |r: &mut Self| {
                    let kind = r.u8()?;
                    r.single_edit(kind)
                };
                self.list(single).filter(|edits| edits.len() <= MAX_MANY).map(Edit::Many)
            }
            kind => self.single_edit(kind),
        }
    }
    fn single_edit(&mut self, kind: u8) -> Option<Edit> {
        Some(match kind {
            0 => Edit::Ground(self.tiles()?),
            1 => Edit::Walls(self.tiles()?),
            2 => Edit::Put(self.thing()?),
            3 => Edit::Change(self.thing()?),
            4 => Edit::Take(self.u16()?),
            5 => Edit::Door(self.u16()?, self.u16()?),
            6 => Edit::Climate(self.u8()?),
            7 => Edit::Grow(self.u8()?),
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
            toys::STICK => State::Stick { by: self.u32()?, thrower: self.u32()? },
            toys::BUBBLES => State::Bubbles { on: self.bool()? },
            toys::JUKEBOX => State::Jukebox { on: self.bool()? },
            toys::SONG => {
                let (done, over, best) = (self.u8()?, self.bool()?, self.u8()?);
                let (last, by, presses) = (self.u8()?, self.u32()?, self.u8()?);
                let notes = self.list(|r| r.u8().filter(|n| (*n as usize) < SONG_NOTES))?;
                if notes.len() > SONG_LONGEST || done as usize > notes.len() || last as usize >= SONG_NOTES {
                    return None;
                }
                State::Song(Song { notes, done, over, best, last, by, presses })
            }
            toys::FIREFLY => {
                let (won, late) = (self.u32()?, self.u8().filter(|late| *late < 4)?);
                let fly = match self.u8()? {
                    0 => Fly::Jar,
                    1 => Fly::Free(self.u16()?, self.u16()?),
                    2 => Fly::On(self.u32()?),
                    _ => return None,
                };
                State::Firefly { fly, won, late }
            }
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
            Self::Travel(Goal::Lake) => Out::tag(17).u8(0),
            Self::Travel(Goal::Isle(who)) => Out::tag(17).u8(1).u32(*who),
            Self::Travel(Goal::Link(link)) => Out::tag(17).u8(2).str(link),
            Self::Build(edit) => Out::tag(18).edit(edit),
            Self::SetIsle { title, open } => Out::tag(19).str(title).u8(*open as u8),
            Self::Invite { who } => Out::tag(20).u32(*who),
            Self::SetTrust { who, trust } => Out::tag(21).u32(*who).u8(*trust as u8),
            Self::NewLink => Out::tag(22),
            Self::AskIsles => Out::tag(23),
            Self::Free(id) => Out::tag(24).u32(*id),
            Self::Wear(row) => Out::tag(25).u8(*row),
            Self::Says(text) => Out::tag(26).str(text),
            Self::Show(fish) => Out::tag(27).list(fish, |o, id| o.u16(*id)),
            Self::Heard => Out::tag(28),
            Self::Ring => Out::tag(29),
            Self::Rent => Out::tag(30),
            Self::Row { x, y, heading, rows } => Out::tag(31).u16(*x).u16(*y).u8(*heading).u8(*rows as u8),
            Self::Ashore => Out::tag(32),
            Self::Scratch { ear } => Out::tag(40).u8(*ear),
            Self::Writes(on) => Out::tag(41).u8(*on as u8),
            Self::Juke(juke) => match juke {
                Juke::Add(video) => Out::tag(42).u8(0).raw(video),
                Juke::Drop(n) => Out::tag(42).u8(1).u16(*n),
                Juke::Long(n, secs) => Out::tag(42).u8(2).u16(*n).u16(*secs),
                Juke::Fails(n) => Out::tag(42).u8(3).u16(*n),
                Juke::TakeOff => Out::tag(42).u8(4),
                Juke::Out(id) => Out::tag(42).u8(5).u32(*id),
            },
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
            17 => Self::Travel(match r.u8()? {
                0 => Goal::Lake,
                1 => Goal::Isle(r.u32()?),
                2 => Goal::Link(r.str()?),
                _ => return None,
            }),
            18 => Self::Build(r.edit()?),
            19 => Self::SetIsle { title: r.str()?, open: r.bool()? },
            20 => Self::Invite { who: r.u32()? },
            21 => Self::SetTrust { who: r.u32()?, trust: r.trust()? },
            22 => Self::NewLink,
            23 => Self::AskIsles,
            24 => Self::Free(r.u32()?),
            25 => Self::Wear(r.u8()?),
            26 => Self::Says(r.str()?),
            27 => Self::Show(r.list(|r| r.u16()).filter(|fish| fish.len() <= SHOWN)?),
            28 => Self::Heard,
            29 => Self::Ring,
            30 => Self::Rent,
            31 => Self::Row { x: r.u16()?, y: r.u16()?, heading: r.heading()?, rows: r.bool()? },
            32 => Self::Ashore,
            40 => Self::Scratch { ear: r.u8().filter(|ear| *ear < 2)? },
            41 => Self::Writes(r.bool()?),
            42 => Self::Juke(match r.u8()? {
                0 => Juke::Add(r.bytes().filter(jukebox::is_video)?),
                1 => Juke::Drop(r.u16()?),
                2 => Juke::Long(r.u16()?, r.u16()?),
                3 => Juke::Fails(r.u16()?),
                4 => Juke::TakeOff,
                5 => Juke::Out(r.u32()?),
                _ => return None,
            }),
            _ => return None,
        };
        r.end(msg)
    }
}

impl ServerMsg {
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Welcome { id, code, server_ms, raining, coins, owned, log, bynames } => Out::tag(0)
                .u32(*id)
                .str(code)
                .u64(*server_ms)
                .u8(*raining as u8)
                .u32(*coins)
                .list(owned, |o, (slot, row)| o.u8(*slot).u8(*row))
                .list(log, |o, e| {
                    o.u16(e.species).u32(e.count).u16(e.best_mm).u16(e.shinies)
                })
                .list(bynames, |o, it| o.earned(it)),
            Self::Refused(why) => Out::tag(1).str(why),
            Self::Player(p) => Out::tag(2)
                .u32(p.id)
                .u32(p.who)
                .str(&p.name)
                .look(&p.look)
                .voice(&p.voice)
                .profile(&p.profile)
                .motion(&p.motion)
                .spot(p.bobber),
            Self::Left(id) => Out::tag(3).u32(*id),
            Self::Moved(list) => Out::tag(4).list(list, |o, (id, m)| o.u32(*id).motion(m)),
            Self::MoveBack(m) => Out::tag(5).motion(m),
            Self::Bobber { id, at } => Out::tag(6).u32(*id).spot(*at),
            Self::Bite { seed, rarity, shadow, stray } => {
                // No account has the number 0.
                let (who, tired) = stray.unwrap_or_default();
                Out::tag(7).u32(*seed).u8(*rarity).u8(*shadow).u32(who).u8(tired)
            }
            Self::BiteOver { alone } => Out::tag(8).u8(*alone as u8),
            Self::Caught { id, species, size_mm, shiny } => {
                Out::tag(9).u32(*id).u16(*species).u16(*size_mm).u8(*shiny as u8)
            }
            Self::Coins(n) => Out::tag(10).u32(*n),
            Self::Owned { slot, row } => Out::tag(11).u8(*slot).u8(*row),
            Self::Chat { id, text } => Out::tag(12).u32(*id).str(text),
            Self::Writes { id, on } => Out::tag(51).u32(*id).u8(*on as u8),
            Self::Emote { id, emote } => Out::tag(13).u32(*id).u8(*emote),
            Self::Weather { raining } => Out::tag(14).u8(*raining as u8),
            Self::Notice(text) => Out::tag(15).str(text),
            Self::NoticeOf { who, text } => Out::tag(31).u32(*who).str(text),
            Self::Toy(toy) => Out::tag(16).toy(toy),
            Self::ToyGone(owner) => Out::tag(17).u32(*owner),
            Self::Offer { from, to, deed } => Out::tag(18).u32(*from).u32(*to).u8(*deed),
            Self::OfferOver { from, to } => Out::tag(19).u32(*from).u32(*to),
            Self::Together { a, b, deed, at } => Out::tag(20).u32(*a).u32(*b).u8(*deed).motion(at),
            Self::Place { owner, name, title, build, isle } => {
                Out::tag(21).u32(*owner).str(name).str(title).u8(*build as u8).bytes(isle)
            }
            Self::Built { by, edit } => Out::tag(22).u32(*by).edit(edit),
            Self::NotBuilt(why) => Out::tag(23).str(why),
            Self::Stock(rows) => Out::tag(30).bytes(rows),
            Self::MayBuild(may) => Out::tag(24).u8(*may as u8),
            Self::Invited { who, name, title } => Out::tag(25).u32(*who).str(name).str(title),
            Self::Isles { title, open, link, friends, hosts } => Out::tag(26)
                .str(title)
                .u8(*open as u8)
                .str(link)
                .list(friends, |o, f| {
                    o.u32(f.who).str(&f.name).u8(f.trust as u8).u8(f.at.is_some() as u8).u32(f.at.unwrap_or(0))
                })
                .list(hosts, |o, h| o.u32(h.who).str(&h.name).str(&h.title).u8(h.pups).u8(h.open as u8)),
            Self::Held { id, by, kind, new } => Out::tag(27).u32(*id).u32(*by).u8(*kind).u8(*new as u8),
            Self::Freed { id, slipped } => Out::tag(28).u32(*id).u8(*slipped as u8),
            Self::Pulled(m) => Out::tag(29).motion(m),
            Self::Earned { id, what } => Out::tag(32).u32(*id).earned(what),
            Self::Listens { id, to } => Out::tag(53).u32(*id).u32(*to),
            Self::Room(None) => Out::tag(54).u8(0),
            Self::Room(Some(room)) => Out::tag(54)
                .u8(1)
                .u32(room.owner)
                .str(&room.name)
                .u64(room.since)
                .list(&room.songs, |o, s| o.u16(s.n).raw(&s.video).u32(s.who).str(&s.by))
                .list(&room.pups, |o, (id, name)| o.u32(*id).str(name)),
            Self::Tally { row, count } => Out::tag(52).u8(*row).u32(*count),
            Self::Profile { id, profile } => Out::tag(33).u32(*id).profile(profile),
            Self::Hooked { id, fish } => {
                let (rarity, shadow) = fish.unwrap_or((u8::MAX, 0));
                Out::tag(34).u32(*id).u8(rarity).u8(shadow)
            }
            Self::Strays(strays) => Out::tag(35).list(strays, |o, s| o.stray(s)),
            Self::Boats(boats) => Out::tag(38).list(boats, |o, b| o.boat(b)),
            Self::Ashore { id, at } => Out::tag(39).u32(*id).motion(at),
            Self::RowBack(boat) => Out::tag(40).boat(boat),
            Self::Home { who, by, size_mm, shiny, entry: e } => Out::tag(36)
                .u32(*who)
                .str(by)
                .u16(*size_mm)
                .u8(*shiny as u8)
                .u16(e.species)
                .u32(e.count)
                .u16(e.best_mm)
                .u16(e.shinies),
            Self::Bell => Out::tag(37),
            Self::Sleeper(nap) => Out::tag(50).u32(nap.paws[0]).u32(nap.paws[1]).u8(nap.does as u8).u64(nap.since),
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
                bynames: r.list(|r| r.earned())?,
            },
            1 => Self::Refused(r.str()?),
            2 => Self::Player(Player {
                id: r.u32()?,
                who: r.u32()?,
                name: r.str()?,
                look: r.look()?,
                voice: r.voice()?,
                profile: r.profile()?,
                motion: r.motion()?,
                bobber: r.spot()?,
            }),
            3 => Self::Left(r.u32()?),
            4 => Self::Moved(r.list(|r| Some((r.u32()?, r.motion()?)))?),
            5 => Self::MoveBack(r.motion()?),
            6 => Self::Bobber { id: r.u32()?, at: r.spot()? },
            7 => {
                let (seed, rarity, shadow) = (r.u32()?, r.u8()?, r.u8()?);
                let stray = (r.u32()?, r.u8()?);
                Self::Bite { seed, rarity, shadow, stray: (stray.0 != 0).then_some(stray) }
            }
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
            51 => Self::Writes { id: r.u32()?, on: r.bool()? },
            13 => Self::Emote { id: r.u32()?, emote: r.u8()? },
            14 => Self::Weather { raining: r.bool()? },
            15 => Self::Notice(r.str()?),
            31 => Self::NoticeOf { who: r.u32()?, text: r.str()? },
            16 => Self::Toy(r.toy()?),
            17 => Self::ToyGone(r.u32()?),
            18 => Self::Offer { from: r.u32()?, to: r.u32()?, deed: r.deed()? },
            19 => Self::OfferOver { from: r.u32()?, to: r.u32()? },
            20 => Self::Together { a: r.u32()?, b: r.u32()?, deed: r.deed()?, at: r.motion()? },
            21 => Self::Place { owner: r.u32()?, name: r.str()?, title: r.str()?, build: r.bool()?, isle: r.blob()? },
            22 => Self::Built { by: r.u32()?, edit: r.edit()? },
            23 => Self::NotBuilt(r.str()?),
            24 => Self::MayBuild(r.bool()?),
            30 => Self::Stock(r.blob()?),
            25 => Self::Invited { who: r.u32()?, name: r.str()?, title: r.str()? },
            26 => Self::Isles {
                title: r.str()?,
                open: r.bool()?,
                link: r.str()?,
                friends: r.list(|r| {
                    let (who, name, trust) = (r.u32()?, r.str()?, r.trust()?);
                    let (here, at) = (r.bool()?, r.u32()?);
                    Some(Friend { who, name, trust, at: here.then_some(at) })
                })?,
                hosts: r.list(|r| {
                    Some(Host { who: r.u32()?, name: r.str()?, title: r.str()?, pups: r.u8()?, open: r.bool()? })
                })?,
            },
            27 => Self::Held { id: r.u32()?, by: r.u32()?, kind: r.hold()?, new: r.bool()? },
            28 => Self::Freed { id: r.u32()?, slipped: r.bool()? },
            29 => Self::Pulled(r.motion()?),
            32 => Self::Earned { id: r.u32()?, what: r.earned()? },
            53 => Self::Listens { id: r.u32()?, to: r.u32()? },
            54 => Self::Room(if r.bool()? {
                Some(Room {
                    owner: r.u32()?,
                    name: r.str()?,
                    since: r.u64()?,
                    songs: r.list(|r| {
                        Some(jukebox::Song { n: r.u16()?, video: r.bytes().filter(jukebox::is_video)?, who: r.u32()?, by: r.str()? })
                    })
                    .filter(|songs| songs.len() <= MAX_SONGS)?,
                    pups: r.list(|r| Some((r.u32()?, r.str()?)))?,
                })
            } else {
                None
            }),
            52 => Self::Tally { row: r.u8()?, count: r.u32()? },
            33 => Self::Profile { id: r.u32()?, profile: r.profile()? },
            34 => {
                let (id, rarity, shadow) = (r.u32()?, r.u8()?, r.u8()?);
                Self::Hooked { id, fish: (rarity != u8::MAX).then_some((rarity, shadow)) }
            }
            35 => Self::Strays(r.list(In::stray)?),
            38 => Self::Boats(r.list(In::boat)?),
            39 => Self::Ashore { id: r.u32()?, at: r.motion()? },
            40 => Self::RowBack(r.boat()?),
            36 => Self::Home {
                who: r.u32()?,
                by: r.str()?,
                size_mm: r.u16()?,
                shiny: r.bool()?,
                entry: LogEntry { species: r.u16()?, count: r.u32()?, best_mm: r.u16()?, shinies: r.u16()? },
            },
            37 => Self::Bell,
            50 => Self::Sleeper(Nap {
                paws: [r.u32()?, r.u32()?],
                does: *Does::ALL.get(r.u8()? as usize)?,
                since: r.u64()?,
            }),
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
            ClientMsg::Free(70_000),
            ClientMsg::Wear(3),
            ClientMsg::Says("zeptej se na žraloka".into()),
            ClientMsg::Show(vec![700, 3, 999]),
            ClientMsg::Heard,
            ClientMsg::Ring,
            ClientMsg::Writes(true),
            ClientMsg::Juke(Juke::Add(*b"dQw4w9WgXcQ")),
            ClientMsg::Juke(Juke::Drop(700)),
            ClientMsg::Juke(Juke::Long(7, 213)),
            ClientMsg::Juke(Juke::Fails(7)),
            ClientMsg::Juke(Juke::TakeOff),
            ClientMsg::Juke(Juke::Out(70_000)),
            ClientMsg::Rent,
            ClientMsg::Row { x: 1900, y: 1400, heading: 7, rows: true },
            ClientMsg::Ashore,
            ClientMsg::Show(vec![]),
            ClientMsg::Scratch { ear: 1 },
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
            ClientMsg::Travel(Goal::Lake),
            ClientMsg::Travel(Goal::Isle(70_000)),
            ClientMsg::Travel(Goal::Link("ABCDEFGH23".into())),
            ClientMsg::SetIsle { title: "Žofčin ostrov".into(), open: true },
            ClientMsg::Invite { who: 70_000 },
            ClientMsg::SetTrust { who: 70_000, trust: Trust::Build },
            ClientMsg::NewLink,
            ClientMsg::AskIsles,
        ]
        .into_iter()
        .chain(edits().into_iter().map(ClientMsg::Build))
        .collect()
    }

    fn edits() -> Vec<Edit> {
        let item = crate::isle::ITEMS.iter().position(|i| i.name == "Bed").unwrap() as u8;
        let thing = Thing { id: 300, item, look: 1, flip: true, x: 700, y: 500, fish: 12 };
        vec![
            Edit::Ground(vec![(40, 30, 4), (41, 30, 23)]),
            Edit::Ground((0..MAX_TILES).map(|n| (n as u8, 30, 4)).collect()),
            Edit::Walls(vec![(40, 30, 255)]),
            Edit::Put(thing),
            Edit::Change(thing),
            Edit::Take(300),
            Edit::Door(700, 500),
            Edit::Climate(2),
            Edit::Grow(1),
            Edit::Many(vec![Edit::Put(thing); MAX_MANY]),
            Edit::Many(vec![Edit::Take(300), Edit::Change(thing)]),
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
        .chain([
            State::Stick { by: 5, thrower: 6 },
            State::Song(Song { notes: vec![0, 3, 1], done: 2, over: true, best: 9, last: 3, by: 6, presses: 255 }),
            State::Firefly { fly: Fly::Free(700, 801), won: 0, late: 3 },
            State::Firefly { fly: Fly::On(6), won: 5, late: 1 },
        ].map(|state| ServerMsg::Toy(Placed { owner: 5, x: 700, y: 800, state })))
    }

    fn server_messages() -> Vec<ServerMsg> {
        let entry = LogEntry { species: 99, count: 100_000, best_mm: 900, shinies: 2 };
        let earned = Earned { row: 10, ms: u64::MAX / 3, friend: "Žofka".into() };
        let shown = Shown { species: 700, best_mm: 4100, shiny: true };
        let profile = Profile { byname: 10, smell: Some(99), says: "haf".into(), shows: vec![shown; SHOWN] };
        vec![
            ServerMsg::Welcome {
                id: 5,
                code: "XYZ".into(),
                server_ms: u64::MAX / 3,
                raining: true,
                coins: 77,
                owned: vec![(1, 2), (3, 4)],
                log: vec![entry],
                bynames: vec![earned.clone()],
            },
            ServerMsg::Earned { id: 9, what: earned },
            ServerMsg::Profile { id: 9, profile: Profile::default() },
            ServerMsg::Refused("reload".into()),
            ServerMsg::Player(Player {
                id: 9,
                who: 70_001,
                name: "Rex".into(),
                look: crate::look::presets()[3].1,
                voice: Voice::of(9),
                profile,
                motion: M,
                bobber: Some((10, 20)),
            }),
            ServerMsg::Left(9),
            ServerMsg::Moved(vec![(1, M), (2, Motion::default())]),
            ServerMsg::MoveBack(M),
            ServerMsg::Bobber { id: 9, at: None },
            ServerMsg::Bite { seed: 0xDEAD_BEEF, rarity: 3, shadow: 17, stray: None },
            ServerMsg::Bite { seed: 1, rarity: 4, shadow: 20, stray: Some((7, 2)) },
            ServerMsg::Strays(vec![Stray {
                who: 7,
                name: "Žofka".into(),
                color: 0xEC7867,
                rarity: 4,
                shadow: 20,
                run: Run { at: (800, 634), since: 1 << 41, dash: true },
                held: Some(9),
            }]),
            ServerMsg::Home {
                who: 9,
                by: "Rex".into(),
                size_mm: 900,
                shiny: true,
                entry: LogEntry { species: 700, count: 2, best_mm: 1200, shinies: 1 },
            },
            ServerMsg::Bell,
            ServerMsg::Boats(vec![
                Boat { rower: 9, guest: None, x: 1900, y: 1400, heading: 7, rows: true },
                Boat { rower: 7, guest: Some(8), x: 1, y: 2, heading: 0, rows: false },
            ]),
            ServerMsg::Ashore { id: 9, at: M },
            ServerMsg::RowBack(Boat { rower: 9, guest: Some(7), x: 1900, y: 1400, heading: 3, rows: false }),
            ServerMsg::Hooked { id: 9, fish: Some((4, 22)) },
            ServerMsg::Hooked { id: 9, fish: None },
            ServerMsg::Sleeper(Nap { paws: [9, 0], does: Does::Sighs, since: 1 << 41 }),
            ServerMsg::BiteOver { alone: true },
            ServerMsg::Caught { id: 9, species: 42, size_mm: 512, shiny: true },
            ServerMsg::Coins(12),
            ServerMsg::Owned { slot: 1, row: 1 },
            ServerMsg::Chat { id: 9, text: "haf".into() },
            ServerMsg::Writes { id: 9, on: true },
            ServerMsg::Tally { row: 3, count: 70_000 },
            ServerMsg::Listens { id: 9, to: 70_000 },
            ServerMsg::Room(None),
            ServerMsg::Room(Some(Room {
                owner: 70_000,
                name: "Žofka".into(),
                songs: vec![jukebox::Song { n: 3, video: *b"dQw4w9Wg_-Q", who: 5, by: "Rex".into() }],
                since: u64::MAX / 3,
                pups: vec![(9, "Rex".into())],
            })),
            ServerMsg::Emote { id: 9, emote: 1 },
            ServerMsg::Offer { from: 9, to: 70_000, deed: 5 },
            ServerMsg::OfferOver { from: 9, to: 7 },
            ServerMsg::Together { a: 9, b: 7, deed: 0, at: M },
            ServerMsg::Held { id: 9, by: 7, kind: crate::together::CAGE, new: true },
            ServerMsg::Freed { id: 9, slipped: true },
            ServerMsg::Pulled(M),
            ServerMsg::Weather { raining: false },
            ServerMsg::Notice("hi".into()),
            ServerMsg::NoticeOf { who: 70_000, text: "hi".into() },
            ServerMsg::ToyGone(5),
            ServerMsg::Place {
                owner: 70_000,
                name: "Rex".into(),
                title: "Rex' isle".into(),
                build: true,
                isle: crate::isle::Isle::new(3).to_bytes(),
            },
            ServerMsg::NotBuilt("no".into()),
            ServerMsg::MayBuild(true),
            ServerMsg::Stock(vec![]),
            ServerMsg::Stock(vec![0, 77]),
            ServerMsg::Invited { who: 70_000, name: "Rex".into(), title: "Home".into() },
            ServerMsg::Isles {
                title: "Home".into(),
                open: true,
                link: "ABCDEFGH23".into(),
                friends: vec![
                    Friend { who: 7, name: "Ada".into(), trust: Trust::Build, at: Some(0) },
                    Friend { who: 8, name: "Bob".into(), trust: Trust::None, at: None },
                    Friend { who: 9, name: "Max".into(), trust: Trust::Away, at: None },
                ],
                hosts: vec![Host { who: 9, name: "Eva".into(), title: "Hill".into(), pups: 3, open: false }],
            },
        ]
        .into_iter()
        .chain(edits().into_iter().map(|edit| ServerMsg::Built { by: 5, edit }))
        .chain(toys())
        .collect()
    }

    #[test]
    fn messages_survive_a_round_trip() {
        for m in client_messages() {
            assert_eq!(ClientMsg::decode(&m.encode()).as_ref(), Some(&m));
            assert!(m.encode().len() <= MAX_CLIENT_FRAME, "{m:?} is too long");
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
