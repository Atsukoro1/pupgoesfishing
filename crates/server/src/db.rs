//! Saved games in SQLite. An account is known only by its recovery code, and
//! only a hash of the code is stored.

mod isles;

use pup_shared::proto::LogEntry;
use pup_shared::look::{Look, Slot};
use pup_shared::voice::Voice;
use rusqlite::{Connection, OptionalExtension, Result, params};
use sha2::{Digest, Sha256};
use std::path::Path;

pub struct Account {
    pub id: i64,
    pub name: String,
    pub look: Look,
    pub voice: Voice,
    pub coins: u32,
    /// Where the player was last at the lake.
    pub at: Option<(u16, u16)>,
    /// The isle where the player left the game, if it was on one.
    pub stay: Option<Stay>,
    pub owned: Vec<(u8, u8)>,
    pub log: Vec<LogEntry>,
}

/// A place on an isle that a pup may come back to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stay {
    /// The account that the isle belongs to.
    pub isle: u32,
    pub at: (u16, u16),
    /// Who came by invitation may come back until then.
    pub until: u64,
}

pub struct Db(Connection);

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS accounts (
        id         INTEGER PRIMARY KEY,
        code_hash  BLOB NOT NULL UNIQUE,
        name       TEXT NOT NULL,
        look       BLOB NOT NULL,
        coins      INTEGER NOT NULL DEFAULT 0,
        x          INTEGER,
        y          INTEGER,
        created_ms INTEGER NOT NULL,
        seen_ms    INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS owned (
        account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        slot    INTEGER NOT NULL,
        item    INTEGER NOT NULL,
        PRIMARY KEY (account, slot, item)
    ) WITHOUT ROWID;
    CREATE TABLE IF NOT EXISTS catches (
        account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        species INTEGER NOT NULL,
        count   INTEGER NOT NULL,
        best_mm INTEGER NOT NULL,
        shinies INTEGER NOT NULL,
        PRIMARY KEY (account, species)
    ) WITHOUT ROWID;
";

/// Changes to saved games since the first version, oldest first. SQLite counts
/// in `user_version` how many of them a file has seen.
const CHANGES: [&str; 2] = [
    "ALTER TABLE accounts ADD COLUMN voice BLOB",
    // `isle` and what follows it tell where on an isle a pup is.
    "CREATE TABLE isles (
        account INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
        title   TEXT NOT NULL DEFAULT '',
        open    INTEGER NOT NULL DEFAULT 0,
        link    TEXT NOT NULL UNIQUE,
        isle    BLOB NOT NULL
    );
    CREATE TABLE guests (
        isle  INTEGER NOT NULL REFERENCES isles(account) ON DELETE CASCADE,
        guest INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        trust INTEGER NOT NULL,
        PRIMARY KEY (isle, guest)
    ) WITHOUT ROWID;
    CREATE INDEX guests_by_guest ON guests (guest);
    CREATE TABLE broken_isles (
        account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        found_ms INTEGER NOT NULL,
        isle    BLOB NOT NULL
    );
    ALTER TABLE accounts ADD COLUMN isle INTEGER;
    ALTER TABLE accounts ADD COLUMN isle_x INTEGER;
    ALTER TABLE accounts ADD COLUMN isle_y INTEGER;
    ALTER TABLE accounts ADD COLUMN isle_until INTEGER NOT NULL DEFAULT 0;",
];

/// What was free before everything got a price. Pups keep what they wear.
const ONCE_FREE: [(Slot, u8); 6] = [
    (Slot::Hat, 1),
    (Slot::Hat, 2),
    (Slot::Face, 1),
    (Slot::Neck, 1),
    (Slot::Neck, 2),
    (Slot::Body, 1),
];

/// 32 symbols without the easily confused I, L, O and U.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Symbols that nobody can guess, with five random bits in each.
fn random_symbols<const N: usize>() -> [char; N] {
    let mut random = [0u8; N];
    getrandom::fill(&mut random).expect("the operating system has no randomness");
    random.map(|byte| ALPHABET[(byte % 32) as usize] as char)
}

/// A new code with 120 random bits, like `7K2M-…` in six groups of four.
fn new_code() -> String {
    let groups: Vec<String> = random_symbols::<24>().chunks(4).map(|group| group.iter().collect()).collect();
    groups.join("-")
}

/// Accepts a retyped code: any case, any separators, O for 0 and I or L for 1.
fn plain_code(code: &str) -> String {
    code.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| match c.to_ascii_uppercase() {
            'O' => '0',
            'I' | 'L' => '1',
            c => c,
        })
        .collect()
}

fn hash_code(code: &str) -> [u8; 32] {
    Sha256::digest(plain_code(code).as_bytes()).into()
}

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        Self::prepare(Connection::open(path)?)
    }

    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self::prepare(Connection::open_in_memory().unwrap()).unwrap()
    }

    fn prepare(db: Connection) -> Result<Self> {
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.pragma_update(None, "foreign_keys", "ON")?;
        db.execute_batch(SCHEMA)?;
        let db = Db(db);
        db.update()?;
        Ok(db)
    }

    /// Brings a file from an older version up to date.
    fn update(&self) -> Result<()> {
        let seen: u32 = self.0.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        let seen = seen as usize;
        if seen >= CHANGES.len() {
            return Ok(());
        }
        let tx = self.0.unchecked_transaction()?;
        for change in &CHANGES[seen..] {
            tx.execute_batch(change)?;
        }
        if seen == 0 {
            let looks: Vec<(i64, Vec<u8>)> = tx
                .prepare("SELECT id, look FROM accounts")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<Result<_>>()?;
            for (id, look) in looks {
                let Some(look) = Look::from_bytes(&look) else { continue };
                for (slot, row) in ONCE_FREE {
                    if look.wear[slot as usize] == row {
                        tx.execute(
                            "INSERT OR IGNORE INTO owned (account, slot, item) VALUES (?1, ?2, ?3)",
                            params![id, slot as u8, row],
                        )?;
                    }
                }
            }
        }
        tx.pragma_update(None, "user_version", CHANGES.len() as i64)?;
        tx.commit()
    }

    /// Creates an account and returns it with its recovery code.
    pub fn create(&self, name: &str, now: u64) -> Result<(Account, String)> {
        let code = new_code();
        let look = Look::default();
        self.0.execute(
            "INSERT INTO accounts (code_hash, name, look, created_ms, seen_ms)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![hash_code(&code), name, look.to_bytes(), now as i64],
        )?;
        let id = self.0.last_insert_rowid();
        let account = Account {
            id,
            name: name.to_string(),
            look,
            voice: Voice::of(id as u64),
            coins: 0,
            at: None,
            stay: None,
            owned: Vec::new(),
            log: Vec::new(),
        };
        Ok((account, code))
    }

    pub fn load(&self, code: &str) -> Result<Option<Account>> {
        let found = self
            .0
            .query_row(
                "SELECT id, name, look, coins, x, y, voice, isle, isle_x, isle_y, isle_until
                 FROM accounts WHERE code_hash = ?1",
                [hash_code(code)],
                |r| {
                    let at = r.get::<_, Option<u16>>(4)?.zip(r.get::<_, Option<u16>>(5)?);
                    let voice: Option<Vec<u8>> = r.get(6)?;
                    let isle = r.get::<_, Option<u32>>(7)?;
                    let there = r.get::<_, Option<u16>>(8)?.zip(r.get::<_, Option<u16>>(9)?);
                    let until = r.get::<_, i64>(10)? as u64;
                    let id: i64 = r.get(0)?;
                    Ok(Account {
                        id,
                        name: r.get(1)?,
                        look: Look::from_bytes(&r.get::<_, Vec<u8>>(2)?).unwrap_or_default(),
                        voice: voice
                            .and_then(|v| Voice::from_bytes(&v))
                            .unwrap_or_else(|| Voice::of(id as u64)),
                        coins: r.get(3)?,
                        at,
                        stay: isle.zip(there).map(|(isle, at)| Stay { isle, at, until }),
                        owned: Vec::new(),
                        log: Vec::new(),
                    })
                },
            )
            .optional()?;
        let Some(mut account) = found else { return Ok(None) };
        account.owned = self
            .0
            .prepare_cached("SELECT slot, item FROM owned WHERE account = ?1")?
            .query_map([account.id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_>>()?;
        account.log = self
            .0
            .prepare_cached(
                "SELECT species, count, best_mm, shinies FROM catches WHERE account = ?1",
            )?
            .query_map([account.id], |r| {
                Ok(LogEntry {
                    species: r.get(0)?,
                    count: r.get(1)?,
                    best_mm: r.get(2)?,
                    shinies: r.get(3)?,
                })
            })?
            .collect::<Result<_>>()?;
        Ok(Some(account))
    }

    /// Stores a catch together with the coins it brought.
    pub fn save_catch(&mut self, account: i64, e: &LogEntry, coins: u32) -> Result<()> {
        let tx = self.0.transaction()?;
        tx.prepare_cached(
            "INSERT OR REPLACE INTO catches (account, species, count, best_mm, shinies)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?
        .execute(params![account, e.species, e.count, e.best_mm, e.shinies])?;
        tx.prepare_cached("UPDATE accounts SET coins = ?2 WHERE id = ?1")?
            .execute(params![account, coins])?;
        tx.commit()
    }

    /// Stores a purchase together with the coins left.
    pub fn save_purchase(&mut self, account: i64, slot: u8, row: u8, coins: u32) -> Result<()> {
        let tx = self.0.transaction()?;
        tx.execute(
            "INSERT OR IGNORE INTO owned (account, slot, item) VALUES (?1, ?2, ?3)",
            params![account, slot, row],
        )?;
        tx.execute("UPDATE accounts SET coins = ?2 WHERE id = ?1", params![account, coins])?;
        tx.commit()
    }

    pub fn save_profile(&self, account: i64, name: &str, look: &Look, voice: Voice) -> Result<()> {
        self.0
            .execute(
                "UPDATE accounts SET name = ?2, look = ?3, voice = ?4 WHERE id = ?1",
                params![account, name, look.to_bytes(), voice.to_bytes()],
            )
            .map(drop)
    }

    /// Stores where a pup is at the lake, or was last, and on which isle it is
    /// instead.
    pub fn save_place(&self, account: i64, at: Option<(u16, u16)>, stay: Option<Stay>, now: u64) -> Result<()> {
        self.0
            .prepare_cached(
                "UPDATE accounts SET x = ?2, y = ?3, isle = ?4, isle_x = ?5, isle_y = ?6, isle_until = ?7,
                 seen_ms = ?8 WHERE id = ?1",
            )?
            .execute(params![
                account,
                at.map(|at| at.0),
                at.map(|at| at.1),
                stay.map(|s| s.isle),
                stay.map(|s| s.at.0),
                stay.map(|s| s.at.1),
                stay.map_or(0, |s| s.until as i64),
                now as i64
            ])
            .map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_is_restored_with_the_code() {
        let mut db = Db::in_memory();
        let (a, code) = db.create("Žofka", 1).unwrap();
        let entry = LogEntry { species: 7, count: 3, best_mm: 210, shinies: 1 };
        db.save_catch(a.id, &entry, 55).unwrap();
        db.save_purchase(a.id, 2, 3, 5).unwrap();
        let look = pup_shared::look::presets()[4].1;
        let voice = Voice { kind: 2, pitch: 90, speed: 5, melody: 100 };
        db.save_profile(a.id, "Rex", &look, voice).unwrap();
        let stay = Stay { isle: 9, at: (650, 480), until: 77 };
        db.save_place(a.id, Some((700, 900)), Some(stay), 2).unwrap();

        // Retyped in lower case without the dashes.
        let typed = code.to_lowercase().replace('-', " ");
        let b = db.load(&typed).unwrap().expect("account not found");
        assert_eq!((b.id, b.name.as_str(), b.coins), (a.id, "Rex", 5));
        assert_eq!((b.look, b.voice), (look, voice));
        assert_eq!((b.at, b.stay), (Some((700, 900)), Some(stay)));
        assert_eq!(b.owned, vec![(2, 3)]);
        assert_eq!(b.log, vec![entry]);
    }

    #[test]
    fn pups_from_the_first_version_keep_everything() {
        let old = Connection::open_in_memory().unwrap();
        old.execute_batch(SCHEMA).unwrap();
        let mut look = pup_shared::look::presets()[2].1;
        look.put_on(Slot::Hat, 1);
        look.put_on(Slot::Neck, 4);
        old.execute(
            "INSERT INTO accounts (id, code_hash, name, look, coins, created_ms, seen_ms)
             VALUES (5, ?1, 'Rex', ?2, 77, 1, 1)",
            params![hash_code("ABCD"), look.to_bytes()],
        )
        .unwrap();
        old.execute("INSERT INTO owned VALUES (5, 2, 4)", []).unwrap();

        let db = Db::prepare(old).unwrap();
        db.update().unwrap(); // a second start changes nothing
        let mut rex = db.load("abcd").unwrap().unwrap();
        rex.owned.sort();
        assert_eq!((rex.look, rex.coins, rex.voice), (look, 77, Voice::of(5)));
        assert_eq!(rex.owned, [(0, 1), (2, 4)], "the straw hat was free and is kept");
    }

    #[test]
    fn pups_from_before_the_isles_keep_everything() {
        let old = Connection::open_in_memory().unwrap();
        old.execute_batch(SCHEMA).unwrap();
        old.execute_batch(CHANGES[0]).unwrap();
        old.pragma_update(None, "user_version", 1).unwrap();
        let mut look = pup_shared::look::presets()[7].1;
        look.put_on(Slot::Hat, 1);
        let voice = Voice { kind: 1, pitch: 20, speed: 30, melody: 40 };
        old.execute(
            "INSERT INTO accounts (id, code_hash, name, look, coins, x, y, voice, created_ms, seen_ms)
             VALUES (5, ?1, 'Žofka', ?2, 4321, 700, 900, ?3, 1, 2)",
            params![hash_code("ABCD"), look.to_bytes(), voice.to_bytes()],
        )
        .unwrap();
        old.execute_batch("INSERT INTO owned VALUES (5, 5, 3); INSERT INTO catches VALUES (5, 41, 9, 320, 1)").unwrap();

        let mut db = Db::prepare(old).unwrap();
        db.update().unwrap(); // a second start changes nothing
        let pup = db.load("abcd").unwrap().unwrap();
        assert_eq!((pup.name.as_str(), pup.look, pup.voice, pup.coins), ("Žofka", look, voice, 4321));
        assert_eq!((pup.at, pup.stay), (Some((700, 900)), None));
        // The hat that once was free is only a gift to pups of the first version.
        assert_eq!(pup.owned, [(5, 3)]);
        assert_eq!(pup.log, [LogEntry { species: 41, count: 9, best_mm: 320, shinies: 1 }]);
        db.create_isle(5).unwrap();
        db.save_isle(5, b"an isle").unwrap();
        db.save_purchase(5, 6, 6, 4000).unwrap();
        assert_eq!(db.load_isle(5).unwrap().unwrap().bytes, b"an isle");
    }

    #[test]
    fn unknown_codes_find_nothing() {
        let db = Db::in_memory();
        db.create("Rex", 1).unwrap();
        assert!(db.load("").unwrap().is_none());
        assert!(db.load("0000-0000-0000-0000-0000-0000").unwrap().is_none());
    }

    #[test]
    fn codes_are_long_and_distinct() {
        let (a, b) = (new_code(), new_code());
        assert_eq!(a.len(), 29);
        assert_ne!(a, b);
    }
}
