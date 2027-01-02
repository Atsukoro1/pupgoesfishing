//! Listening together: a pup puts a jukebox down and hands out headphones.
//! Whoever wears them hears the same song at the same moment, wherever the pup
//! walks, and may add songs. The server only knows the number that YouTube gave
//! a song, and keeps the time. The song itself goes from YouTube to the browser.

/// What YouTube calls a video.
pub type Video = [u8; 11];

/// So many songs may wait, and so many of one pup.
pub const MAX_SONGS: usize = 40;
pub const MAX_SONGS_EACH: usize = 10;
/// No song goes on for longer, whatever a browser says.
pub const LONGEST_MS: u64 = 60 * 60_000;

pub fn is_video(video: &Video) -> bool {
    video.iter().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Song {
    /// Counts up, so that the same video can wait twice.
    pub n: u16,
    pub video: Video,
    /// The account of the pup that added it, and its name.
    pub who: u32,
    pub by: String,
}

/// Everything that whoever wears the headphones knows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Room {
    /// The pup whose jukebox it is, and its name.
    pub owner: u32,
    pub name: String,
    /// The first one plays since `since`, in the time of the server.
    pub songs: Vec<Song>,
    pub since: u64,
    /// Who listens: pups and their names.
    pub pups: Vec<(u32, String)>,
}

/// What a pup with headphones does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Juke {
    Add(Video),
    /// Takes a song out. If it is the one that plays, the next one begins.
    Drop(u16),
    /// The browser knows now how many seconds a song takes.
    Long(u16, u16),
    /// The browser cannot play it.
    Fails(u16),
    TakeOff,
    /// The owner takes the headphones from a pup.
    Out(u32),
}
