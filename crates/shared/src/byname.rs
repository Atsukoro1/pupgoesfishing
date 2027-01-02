//! Titles that stand under the name of a pup, each one earned by something that
//! happened to it. In the code they are called bynames, because isles have
//! titles too. Here is also what a pup shows of itself when it is clicked.

use crate::fish::{self, Rarity, species_of};
use crate::proto::LogEntry;

pub struct Byname {
    pub text: &'static str,
    /// What is said about it before it is earned. Empty if it is a surprise.
    pub hint: &'static str,
}

const fn b(text: &'static str, hint: &'static str) -> Byname {
    Byname { text, hint }
}

/// This one is alive: it goes on with the last fish, see `text`.
pub const SMELLS: u8 = 0;
pub const LET_IT_WIN: u8 = 1;
pub const SAME_AGAIN: u8 = 2;
pub const ON_PURPOSE: u8 = 3;
pub const WOOF: u8 = 4;
pub const PUFFER: u8 = 5;
pub const TOO_LONG: u8 = 6;
pub const SHINY: u8 = 7;
pub const BLOBFISH: u8 = 8;
pub const FIVE_MINUTES: u8 = 9;
pub const BLAMES_LEASH: u8 = 10;
pub const SORRY_FISH: u8 = 11;
pub const FROM_A_CAGE: u8 = 12;
pub const NO_MUSIC: u8 = 13;
pub const KNOWS_ALL: u8 = 14;

/// Saved games know them by their row, so rows may only be added at the end.
pub const BYNAMES: [Byname; 34] = [
    b("Smells of", ""),
    b("Lets the Fish Win", "Some days are like that."),
    b("Same Again, Please", "Twice the same, by hand."),
    b("Did That on Purpose", "Right in the middle, every time."),
    b("Said Woof, Meant It", "What would a dog say?"),
    b("Said Sorry to a Puffer", "Round and offended."),
    b("Where Do I Put This?", "Longer than the dock is wide."),
    b("Ooh, Shiny", ""),
    b("Finds Blobfish Pretty", "Look again. Deeper."),
    b("Back in Five Minutes", "Your pup can wait. For hours."),
    b("Blames the Leash", "It was nearly out!"),
    b("Sorry About the Fish", "Look behind you when you lead."),
    b("Fishes From a Cage", "Bars do not stop a line."),
    b("Danced Without Music", "Who needs a boombox?"),
    b("Knows Them by Name", ""),
    // Those of `MILESTONES`, in the same order.
    b("Regular at the Lake", "Fish caught"),
    b("Older Than the Dock", "Fish caught"),
    b("Part of the Lake Now", "Fish caught"),
    b("Started a Collection", "Kinds of fish"),
    b("Hundred Fish, No Cat", "Kinds of fish"),
    b("Has a Lucky Paw", "Rare fish"),
    b("Rare Is the New Usual", "Rare fish"),
    b("Knows Where They Hide", "Epic fish"),
    b("Talks to Big Fish", "Epic fish"),
    b("Nobody Believed Me", "Legendary fish"),
    b("Legends Know My Name", "Legendary fish"),
    b("Basically a Myth", "Legendary fish"),
    b("Pockets Full of Stars", "Shiny fish"),
    b("Hugs First, Fish Later", "Things done together"),
    b("Everybody's Best Pup", "Things done together"),
    b("Such a Good Pup", "Sticks brought back"),
    b("Would Fetch Again", "Sticks brought back"),
    b("Glows in the Dark", "Fireflies kept"),
    b("Sings With Mushrooms", "Notes of a song"),
];

/// What is counted until it is enough for a byname.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Count {
    Fish,
    Kinds,
    /// Fish that are at least this rare.
    From(Rarity),
    Shinies,
    /// What is not in the book, a row of the tallies.
    Tally(u8),
}

/// What is counted besides the fish. Saved games know these rows too.
pub const TALLIES: usize = 4;
pub const TOGETHER: u8 = 0;
pub const BROUGHT: u8 = 1;
pub const FIREFLIES: u8 = 2;
/// The longest song, so this one is a best and not a sum.
pub const SONG: u8 = 3;

const FIRST_MILESTONE: u8 = 15;
/// What to count and how many of it bring the byname.
pub const MILESTONES: [(Count, u32); 19] = [
    (Count::Fish, 50),
    (Count::Fish, 500),
    (Count::Fish, 2500),
    (Count::Kinds, 25),
    (Count::Kinds, 100),
    (Count::From(Rarity::Rare), 10),
    (Count::From(Rarity::Rare), 100),
    (Count::From(Rarity::Epic), 5),
    (Count::From(Rarity::Epic), 40),
    (Count::From(Rarity::Legendary), 1),
    (Count::From(Rarity::Legendary), 5),
    (Count::From(Rarity::Legendary), 20),
    (Count::Shinies, 5),
    (Count::Tally(TOGETHER), 10),
    (Count::Tally(TOGETHER), 100),
    (Count::Tally(BROUGHT), 10),
    (Count::Tally(BROUGHT), 100),
    (Count::Tally(FIREFLIES), 5),
    (Count::Tally(SONG), 12),
];

/// The byname of every milestone, how far a pup is and how far it has to go.
pub fn milestones<'a>(
    log: impl IntoIterator<Item = &'a LogEntry>,
    tallies: &[u32; TALLIES],
) -> [(u8, u32, u32); MILESTONES.len()] {
    let mut have = [0u32; MILESTONES.len()];
    for (n, (what, _)) in MILESTONES.iter().enumerate() {
        if let Count::Tally(row) = what {
            have[n] = tallies[*row as usize];
        }
    }
    for e in log {
        let Some(fish) = fish::get(e.species) else { continue };
        for (n, (what, _)) in MILESTONES.iter().enumerate() {
            have[n] = have[n].saturating_add(match what {
                Count::Fish => e.count,
                Count::Kinds => 1,
                Count::From(rarity) if fish.rarity as u8 >= *rarity as u8 => e.count,
                Count::Shinies => e.shinies as u32,
                _ => 0,
            });
        }
    }
    std::array::from_fn(|n| (FIRST_MILESTONE + n as u8, have[n], MILESTONES[n].1))
}

/// Of everything that is counted the next milestone, the closest one first.
pub fn next_milestones<'a>(
    log: impl IntoIterator<Item = &'a LogEntry>,
    tallies: &[u32; TALLIES],
) -> Vec<(u8, u32, u32)> {
    let mut next: Vec<(u8, u32, u32)> = Vec::new();
    let kind = |row: u8| MILESTONES[(row - FIRST_MILESTONE) as usize].0;
    for m in milestones(log, tallies) {
        if m.1 < m.2 && next.last().is_none_or(|last| kind(last.0) != kind(m.0)) {
            next.push(m);
        }
    }
    next.sort_by_key(|m| std::cmp::Reverse(m.1 as u64 * 1000 / m.2 as u64));
    next
}

/// Whether a byname is earned by counting, and its hint says what is counted.
pub fn is_milestone(row: usize) -> bool {
    row >= FIRST_MILESTONE as usize
}

/// No byname: the player wants none.
pub const NONE: u8 = u8::MAX;
/// Longer ones would not fit under a pup on a phone. Only the longest words of
/// fish may be longer.
pub const MAX_BYNAME_CHARS: usize = 22;
/// How long the line may be that a pup says when it is clicked.
pub const MAX_SAYS_CHARS: usize = 32;
/// So many fish does a pup show.
pub const SHOWN: usize = 3;
/// A fish of this length is too long for the dock.
const LONG_MM: u16 = 4000;

/// A fish that a pup shows, as good as it ever had it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub species: u16,
    pub best_mm: u16,
    pub shiny: bool,
}

/// What others see of a pup besides its looks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    /// A row of `BYNAMES` or `NONE`.
    pub byname: u8,
    /// The species that was caught last, if there was one.
    pub smell: Option<u16>,
    pub says: String,
    pub shows: Vec<Shown>,
}

impl Default for Profile {
    fn default() -> Self {
        Profile { byname: NONE, smell: None, says: String::new(), shows: Vec::new() }
    }
}

/// A byname that a pup has earned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Earned {
    pub row: u8,
    pub ms: u64,
    /// Who else was part of it, or nobody.
    pub friend: String,
}

/// Names whose last word says nothing, or nothing nice.
const SMELLS_LIKE: [(&str, &str); 22] = [
    ("Black Crappie", "Sunfish"),
    ("White Crappie", "Sunfish"),
    ("White Sucker", "River Mud"),
    ("Blue Sucker", "River Mud"),
    ("Chinese Sucker", "River Mud"),
    ("Spotted Scat", "Spots"),
    ("Siamese Algae Eater", "Algae"),
    ("Jack Dempsey", "Jack Dempsey"),
    ("Green Terror", "Green Terror"),
    ("Silver Dollar", "Silver Dollar"),
    ("Dolly Varden", "Dolly Varden"),
    ("Red Irish Lord", "Irish Lord"),
    ("Sergeant Major", "a Major"),
    ("Coral Beauty", "Coral Beauty"),
    ("Moorish Idol", "a Moorish Idol"),
    ("Masked Julie", "a Cichlid"),
    ("Electric Blue Hap", "Electricity"),
    ("Bigeye Lates", "a Big Eye"),
    ("Four-eyed Fish", "Four Eyes"),
    ("Indian Glassy Fish", "Glass"),
    ("Sea Toad", "Sea Toad"),
    ("Blue Runner", "Running"),
];

/// What a pup smells of after a fish, such as "Minnow" or "Paradise".
pub fn smell(species: u16) -> &'static str {
    let Some(fish) = fish::get(species) else { return "Water" };
    if let Some((_, word)) = SMELLS_LIKE.iter().find(|(name, _)| *name == fish.name) {
        return word;
    }
    let name = fish.name.strip_suffix(" Fish").unwrap_or(fish.name);
    name.rsplit(' ').next().unwrap_or(name)
}

/// What stands under a name, or "".
pub fn text(row: u8, last: Option<u16>) -> String {
    match BYNAMES.get(row as usize) {
        Some(it) if row == SMELLS => format!("{} {}", it.text, last.map_or("Water", smell)),
        Some(it) => it.text.into(),
        None => String::new(),
    }
}

/// The bynames that follow from what is in the book.
pub fn from_book<'a>(log: impl IntoIterator<Item = &'a LogEntry>) -> Vec<u8> {
    let (mut kinds, mut long, mut shiny, mut blob) = (0, false, false, false);
    for e in log {
        kinds += 1;
        long |= e.best_mm >= LONG_MM;
        shiny |= e.shinies > 0;
        blob |= fish::get(e.species).is_some_and(|s| s.name == "Blobfish");
    }
    let all = kinds >= species_of(0).len();
    let earned = [(SMELLS, kinds > 0), (TOO_LONG, long), (SHINY, shiny), (BLOBFISH, blob), (KNOWS_ALL, all)];
    earned.into_iter().filter(|it| it.1).map(|it| it.0).collect()
}

/// The fish that a pup shows: those it chose, or else the rarest it has.
pub fn shows<'a>(chosen: &[u16], log: impl Iterator<Item = &'a LogEntry> + Clone) -> Vec<Shown> {
    let shown = |e: &LogEntry| Shown { species: e.species, best_mm: e.best_mm, shiny: e.shinies > 0 };
    let mine: Vec<_> = chosen.iter().filter_map(|id| log.clone().find(|e| e.species == *id)).map(shown).collect();
    if !mine.is_empty() {
        return mine;
    }
    // In the order of the book when something for an isle is chosen from it.
    let rank = |e: &LogEntry| (std::cmp::Reverse(fish::get(e.species).map_or(0, |s| s.rarity as u8)), e.species);
    let mut best: Vec<&LogEntry> = Vec::with_capacity(SHOWN + 1);
    for e in log {
        let at = best.partition_point(|b| rank(b) < rank(e));
        if at < SHOWN {
            best.insert(at, e);
            best.truncate(SHOWN);
        }
    }
    best.into_iter().map(shown).collect()
}

/// Whether a message is the one word that every dog knows.
pub fn is_woof(text: &str) -> bool {
    text.trim_end_matches(['!', '.', ' ']).eq_ignore_ascii_case("woof")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(species: u16) -> LogEntry {
        LogEntry { species, count: 1, best_mm: 200, shinies: 0 }
    }

    fn id(name: &str) -> u16 {
        species_of(0).iter().position(|s| s.name == name).unwrap_or_else(|| panic!("no {name}")) as u16
    }

    #[test]
    fn they_fit_under_a_pup() {
        for it in &BYNAMES {
            assert!(it.text.chars().count() <= MAX_BYNAME_CHARS, "{}", it.text);
            assert!(it.text.is_ascii() && it.hint.is_ascii());
        }
        for n in 0..species_of(0).len() as u16 {
            let text = text(SMELLS, Some(n));
            assert!(text.len() <= MAX_BYNAME_CHARS + 2, "{text}");
            assert!(!smell(n).is_empty() && smell(n) != "Fish", "{text}");
        }
    }

    #[test]
    fn a_pup_smells_of_its_last_fish() {
        assert_eq!(text(SMELLS, Some(id("Paradise Fish"))), "Smells of Paradise");
        assert_eq!(text(SMELLS, Some(id("Blobfish"))), "Smells of Blobfish");
        assert_eq!(text(WOOF, Some(3)), "Said Woof, Meant It");
        assert_eq!(text(NONE, Some(3)), "");
        // Every exception is about a fish that there is.
        SMELLS_LIKE.iter().for_each(|(name, word)| assert_eq!(smell(id(name)), *word));
    }

    #[test]
    fn the_book_tells_what_was_earned() {
        assert_eq!(from_book(&[]), []);
        assert_eq!(from_book(&[entry(3)]), [SMELLS]);
        let long = LogEntry { best_mm: LONG_MM, shinies: 1, ..entry(3) };
        assert_eq!(from_book(&[long, entry(id("Blobfish"))]), [SMELLS, TOO_LONG, SHINY, BLOBFISH]);
        let all: Vec<_> = (0..species_of(0).len() as u16).map(entry).collect();
        assert!(from_book(&all).contains(&KNOWS_ALL));
        assert!(!from_book(&all[1..]).contains(&KNOWS_ALL));
    }

    #[test]
    fn milestones_are_reached_by_counting() {
        assert_eq!(FIRST_MILESTONE as usize + MILESTONES.len(), BYNAMES.len());
        let reached = |log: &[LogEntry], tallies| {
            let all = milestones(log, &tallies).into_iter();
            all.filter(|m| m.1 >= m.2).map(|m| BYNAMES[m.0 as usize].text).collect::<Vec<_>>()
        };
        let many = |name, count| LogEntry { count, ..entry(id(name)) };
        assert!(reached(&[], [0; TALLIES]).is_empty());
        assert!(reached(&[many("Neon Tetra", 49)], [9, 9, 4, 11]).is_empty());
        assert_eq!(reached(&[many("Neon Tetra", 50)], [0; TALLIES]), ["Regular at the Lake"]);
        let next = next_milestones(&[many("Neon Tetra", 60)], &[5, 0, 0, 0]);
        assert_eq!(next[0], (FIRST_MILESTONE + 13, 5, 10));
        assert!(next.contains(&(FIRST_MILESTONE + 1, 60, 500)));
        assert_eq!(next.len(), 10);
        // A legend is rare as well.
        let legend = reached(&[many("Coelacanth", 10)], [0; TALLIES]);
        assert_eq!(legend, ["Has a Lucky Paw", "Knows Where They Hide", "Nobody Believed Me", "Legends Know My Name"]);
        let played = reached(&[], [10, 100, 5, 12]);
        let want = ["Hugs First, Fish Later", "Such a Good Pup", "Would Fetch Again", "Glows in the Dark", "Sings With Mushrooms"];
        assert_eq!(played, want);
    }

    #[test]
    fn a_pup_shows_what_it_chose_or_its_rarest() {
        let legend = id("Coelacanth");
        let log = [entry(0), entry(1), entry(legend), entry(2), entry(3)];
        let ids = |chosen: &[u16]| shows(chosen, log.iter()).iter().map(|s| s.species).collect::<Vec<_>>();
        assert_eq!(ids(&[])[0], legend);
        assert_eq!(ids(&[]).len(), SHOWN);
        assert_eq!(ids(&[3, 0]), [3, 0]);
        // What is not in the book is not shown.
        assert_eq!(ids(&[500, 2]), [2]);
        assert_eq!(shows(&[], [].iter()), []);
    }

    #[test]
    fn dogs_know_the_word() {
        ["woof", "Woof!", "WOOF...", "woof !!"].iter().for_each(|w| assert!(is_woof(w), "{w}"));
        ["woof woof", "a woof", "", "!", "wooof"].iter().for_each(|w| assert!(!is_woof(w), "{w}"));
    }
}
