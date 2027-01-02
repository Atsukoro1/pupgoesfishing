//! Saved games in SQLite. An account is known only by its recovery code, and
//! only a hash of the code is stored.

mod isles;

use crate::game::Stray;
use pup_shared::byname::{Earned, TALLIES};
use pup_shared::drift::Run;
use pup_shared::proto::LogEntry;
use pup_shared::look::{Look, Slot};
use pup_shared::rules::Catch;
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
    pub bynames: Vec<Earned>,
    /// How often it did what leads to some of them.
    pub tallies: [u32; TALLIES],
    /// The byname it wears, `None` if it never had any.
    pub byname: Option<u8>,
    /// The species that was caught last.
    pub smell: Option<u16>,
    pub says: String,
    /// The fish chosen for others to see.
    pub shows: Vec<u16>,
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

/// Somebody has landed the fish with the float of a pup.
const LANDED: &str = "UPDATE strays SET by_who = ?2, by_name = ?3 WHERE account = ?1";

/// A fish with the float of a pup that another one has landed.
#[derive(Clone, Debug, PartialEq)]
pub struct Landed {
    pub catch: Catch,
    pub by: u32,
    pub name: String,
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
const CHANGES: [&str; 6] = [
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
    // `row` is a row of `byname::BYNAMES`, and `shows` a list of species with two
    // bytes each.
    "CREATE TABLE bynames (
        account   INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        row       INTEGER NOT NULL,
        earned_ms INTEGER NOT NULL,
        friend    INTEGER REFERENCES accounts(id) ON DELETE SET NULL,
        PRIMARY KEY (account, row)
    ) WITHOUT ROWID;
    ALTER TABLE accounts ADD COLUMN byname INTEGER;
    ALTER TABLE accounts ADD COLUMN smell INTEGER;
    ALTER TABLE accounts ADD COLUMN says TEXT NOT NULL DEFAULT '';
    ALTER TABLE accounts ADD COLUMN shows BLOB NOT NULL DEFAULT x'';",
    // A fish that got away with the float of a pup. `by_name` is set once another
    // pup has landed it, until the player hears of it.
    "CREATE TABLE strays (
        account  INTEGER PRIMARY KEY REFERENCES accounts(id) ON DELETE CASCADE,
        species  INTEGER NOT NULL,
        size_mm  INTEGER NOT NULL,
        shiny    INTEGER NOT NULL,
        seed     INTEGER NOT NULL,
        color    INTEGER NOT NULL,
        tired    INTEGER NOT NULL,
        x        INTEGER NOT NULL,
        y        INTEGER NOT NULL,
        since_ms INTEGER NOT NULL,
        dash     INTEGER NOT NULL,
        by_who   INTEGER,
        by_name  TEXT
    );",
    // The lake became three islands, where every old place is somewhere else, or
    // in the sky. Pups arrive once more like new ones, and floats that got away
    // swim on from off the end of the dock. Places on isles stay what they are.
    "UPDATE accounts SET x = NULL, y = NULL;
    UPDATE strays SET x = 752, y = 1210;",
    // `row` is one of the tallies of `byname`.
    "CREATE TABLE tallies (
        account INTEGER NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
        row     INTEGER NOT NULL,
        count   INTEGER NOT NULL,
        PRIMARY KEY (account, row)
    ) WITHOUT ROWID;",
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
            bynames: Vec::new(),
            tallies: [0; TALLIES],
            byname: None,
            smell: None,
            says: String::new(),
            shows: Vec::new(),
        };
        Ok((account, code))
    }

    pub fn load(&self, code: &str) -> Result<Option<Account>> {
        let found = self
            .0
            .query_row(
                "SELECT id, name, look, coins, x, y, voice, isle, isle_x, isle_y, isle_until, byname, smell, says, shows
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
                        bynames: Vec::new(),
                        tallies: [0; TALLIES],
                        byname: r.get(11)?,
                        smell: r.get(12)?,
                        says: r.get(13)?,
                        shows: r.get::<_, Vec<u8>>(14)?.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect(),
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
        account.bynames = self
            .0
            .prepare_cached(
                "SELECT row, earned_ms, friends.name FROM bynames
                 LEFT JOIN accounts AS friends ON friends.id = friend WHERE account = ?1",
            )?
            .query_map([account.id], |r| {
                Ok(Earned {
                    row: r.get(0)?,
                    ms: r.get::<_, i64>(1)? as u64,
                    friend: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                })
            })?
            .collect::<Result<_>>()?;
        let mut tallies = self.0.prepare_cached("SELECT row, count FROM tallies WHERE account = ?1")?;
        for tally in tallies.query_map([account.id], |r| Ok((r.get::<_, u8>(0)?, r.get(1)?)))? {
            let (row, count) = tally?;
            if let Some(mine) = account.tallies.get_mut(row as usize) {
                *mine = count;
            }
        }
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
        tx.prepare_cached("UPDATE accounts SET coins = ?2, smell = ?3 WHERE id = ?1")?
            .execute(params![account, coins, e.species])?;
        tx.commit()
    }

    /// Every fish that swims around with a float.
    pub fn load_strays(&self) -> Result<Vec<Stray>> {
        self.0
            .prepare(
                "SELECT account, name, color, species, size_mm, shiny, seed, tired, strays.x, strays.y, since_ms, dash, seen_ms
                 FROM strays JOIN accounts ON accounts.id = account WHERE by_name IS NULL",
            )?
            .query_map([], |r| {
                Ok(Stray {
                    who: r.get(0)?,
                    name: r.get(1)?,
                    color: r.get(2)?,
                    catch: Catch { species: r.get(3)?, size_mm: r.get(4)?, shiny: r.get(5)? },
                    seed: r.get(6)?,
                    tired: r.get(7)?,
                    run: Run { at: (r.get(8)?, r.get(9)?), since: r.get::<_, i64>(10)? as u64, dash: r.get(11)? },
                    seen_ms: r.get::<_, i64>(12)? as u64,
                })
            })?
            .collect()
    }

    pub fn save_stray(&self, s: &Stray) -> Result<()> {
        let (catch, run) = (s.catch, s.run);
        self.0
            .prepare_cached(
                "INSERT OR REPLACE INTO strays (account, species, size_mm, shiny, seed, color, tired, x, y, since_ms, dash)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            )?
            .execute(params![
                s.who, catch.species, catch.size_mm, catch.shiny, s.seed, s.color, s.tired, run.at.0, run.at.1, run.since as i64, run.dash
            ])
            .map(drop)
    }

    pub fn drop_stray(&self, who: u32) -> Result<()> {
        self.0.execute("DELETE FROM strays WHERE account = ?1", [who]).map(drop)
    }

    /// Another pup has landed the fish while its own one is not in the game. The
    /// book has it at once, and the player hears of it later.
    pub fn bring_home(&mut self, who: u32, landed: &Landed) -> Result<()> {
        let tx = self.0.transaction()?;
        let c = landed.catch;
        tx.execute(
            "INSERT INTO catches (account, species, count, best_mm, shinies) VALUES (?1, ?2, 1, ?3, ?4)
             ON CONFLICT (account, species) DO UPDATE SET
             count = count + 1, best_mm = max(best_mm, excluded.best_mm), shinies = shinies + excluded.shinies",
            params![who, c.species, c.size_mm, c.shiny],
        )?;
        tx.execute("UPDATE accounts SET smell = ?2 WHERE id = ?1", params![who, c.species])?;
        tx.execute(LANDED, params![who, landed.by, landed.name])?;
        tx.commit()
    }

    /// The same for a pup that is in the game, and has the page already.
    pub fn landed_stray(&self, who: u32, landed: &Landed) -> Result<()> {
        self.0.execute(LANDED, params![who, landed.by, landed.name]).map(drop)
    }

    /// What was landed for a pup, as long as the player has not heard of it.
    pub fn landed(&self, account: i64) -> Result<Option<Landed>> {
        self.0
            .prepare_cached("SELECT species, size_mm, shiny, by_who, by_name FROM strays WHERE account = ?1 AND by_name IS NOT NULL")?
            .query_row([account], |r| {
                let catch = Catch { species: r.get(0)?, size_mm: r.get(1)?, shiny: r.get(2)? };
                Ok(Landed { catch, by: r.get(3)?, name: r.get(4)? })
            })
            .optional()
    }

    pub fn forget_landed(&self, account: i64) -> Result<()> {
        self.0.execute("DELETE FROM strays WHERE account = ?1 AND by_name IS NOT NULL", [account]).map(drop)
    }

    /// The pup is in the game now.
    pub fn seen(&self, account: i64, now: u64) -> Result<()> {
        self.0.execute("UPDATE accounts SET seen_ms = ?2 WHERE id = ?1", params![account, now as i64]).map(drop)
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

    /// Where a pup was when it left the lake.
    #[cfg(test)]
    pub fn place_of(&self, account: i64) -> Option<(u16, u16)> {
        let at = |r: &rusqlite::Row| Ok(Some((r.get::<_, Option<u16>>(0)?, r.get::<_, Option<u16>>(1)?)));
        let (x, y) = self.0.query_row("SELECT x, y FROM accounts WHERE id = ?1", [account], at).unwrap()?;
        x.zip(y)
    }

    pub fn save_tally(&self, account: i64, row: u8, count: u32) -> Result<()> {
        self.0
            .prepare_cached("INSERT OR REPLACE INTO tallies (account, row, count) VALUES (?1, ?2, ?3)")?
            .execute(params![account, row, count])
            .map(drop)
    }

    /// A byname that was earned, and who else was part of it.
    pub fn save_byname(&self, account: i64, row: u8, ms: u64, friend: Option<i64>) -> Result<()> {
        self.0
            .prepare_cached("INSERT OR IGNORE INTO bynames (account, row, earned_ms, friend) VALUES (?1, ?2, ?3, ?4)")?
            .execute(params![account, row, ms as i64, friend])
            .map(drop)
    }

    /// What a player decided to show of the pup.
    pub fn save_self(&self, account: i64, byname: Option<u8>, says: &str, shows: &[u16]) -> Result<()> {
        let shows: Vec<u8> = shows.iter().flat_map(|id| id.to_le_bytes()).collect();
        self.0
            .prepare_cached("UPDATE accounts SET byname = ?2, says = ?3, shows = ?4 WHERE id = ?1")?
            .execute(params![account, byname, says, shows])
            .map(drop)
    }

    #[cfg(test)]
    pub fn forget_smell(&self, account: i64) {
        self.0.execute("UPDATE accounts SET smell = NULL WHERE id = ?1", [account]).unwrap();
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
        assert_eq!((pup.at, pup.stay), (None, None));
        // The hat that once was free is only a gift to pups of the first version.
        assert_eq!(pup.owned, [(5, 3)]);
        assert_eq!(pup.log, [LogEntry { species: 41, count: 9, best_mm: 320, shinies: 1 }]);
        db.create_isle(5).unwrap();
        db.save_isle(5, b"an isle").unwrap();
        db.save_purchase(5, 6, 6, 4000).unwrap();
        assert_eq!(db.load_isle(5).unwrap().unwrap().bytes, b"an isle");
    }

    #[test]
    fn pups_from_before_the_bynames_keep_everything() {
        let old = Connection::open_in_memory().unwrap();
        old.execute_batch(SCHEMA).unwrap();
        CHANGES[..2].iter().for_each(|change| old.execute_batch(change).unwrap());
        old.pragma_update(None, "user_version", 2).unwrap();
        old.execute(
            "INSERT INTO accounts (id, code_hash, name, look, coins, created_ms, seen_ms) VALUES (5, ?1, 'Rex', ?2, 9, 1, 2)",
            params![hash_code("ABCD"), Look::default().to_bytes()],
        )
        .unwrap();
        old.execute_batch("INSERT INTO catches VALUES (5, 41, 9, 320, 1)").unwrap();

        let db = Db::prepare(old).unwrap();
        db.update().unwrap(); // a second start changes nothing
        let pup = db.load("abcd").unwrap().unwrap();
        assert_eq!((pup.coins, pup.log.len()), (9, 1));
        assert_eq!((pup.byname, pup.smell, pup.says.as_str()), (None, None, ""));
        assert!(pup.bynames.is_empty() && pup.shows.is_empty());
        db.save_self(5, Some(3), "haf", &[41, 999]).unwrap();
        db.save_byname(5, 3, 77, Some(5)).unwrap();
        db.save_byname(5, 3, 99, None).unwrap();
        let pup = db.load("abcd").unwrap().unwrap();
        assert_eq!((pup.byname, pup.says.as_str(), &pup.shows[..]), (Some(3), "haf", &[41, 999][..]));
        assert_eq!(pup.bynames, [Earned { row: 3, ms: 77, friend: "Rex".into() }]);
    }

    #[test]
    fn pups_from_before_the_floats_can_lose_one() {
        let old = Connection::open_in_memory().unwrap();
        old.execute_batch(SCHEMA).unwrap();
        CHANGES[..3].iter().for_each(|change| old.execute_batch(change).unwrap());
        old.pragma_update(None, "user_version", 3).unwrap();
        old.execute(
            "INSERT INTO accounts (id, code_hash, name, look, coins, created_ms, seen_ms) VALUES (5, ?1, 'Rex', ?2, 9, 1, 2)",
            params![hash_code("ABCD"), Look::default().to_bytes()],
        )
        .unwrap();

        let mut db = Db::prepare(old).unwrap();
        db.update().unwrap();
        let catch = Catch { species: 64, size_mm: 900, shiny: true };
        let run = Run { at: (768, 634), since: 1 << 41, dash: true };
        let stray = Stray { who: 5, name: "Rex".into(), color: 0xEC7867, catch, seed: u32::MAX, tired: 2, run, seen_ms: 2 };
        db.save_stray(&stray).unwrap();
        assert_eq!(db.load_strays().unwrap(), [stray]);
        assert_eq!(db.landed(5).unwrap(), None);
        db.forget_landed(5).unwrap(); // leaves one alone that still swims
        let landed = Landed { catch, by: 9, name: "Mochi".into() };
        db.bring_home(5, &landed).unwrap();
        assert_eq!(db.load_strays().unwrap(), []);
        let pup = db.load("abcd").unwrap().unwrap();
        assert_eq!((pup.coins, pup.smell, &pup.log[..]), (9, Some(64), &[LogEntry { species: 64, count: 1, best_mm: 900, shinies: 1 }][..]));
        assert_eq!(db.landed(5).unwrap(), Some(landed));
        db.forget_landed(5).unwrap();
        assert_eq!(db.landed(5).unwrap(), None);
    }

    #[test]
    fn pups_from_before_the_islands_keep_everything_but_their_place() {
        let old = Connection::open_in_memory().unwrap();
        old.execute_batch(SCHEMA).unwrap();
        CHANGES[..4].iter().for_each(|change| old.execute_batch(change).unwrap());
        old.pragma_update(None, "user_version", 4).unwrap();
        for id in [5, 6] {
            old.execute(
                "INSERT INTO accounts (id, code_hash, name, look, coins, x, y, created_ms, seen_ms) VALUES (?1, ?2, 'Rex', ?3, 9, 700, 90, 1, 2)",
                params![id, hash_code(&format!("ABCD{id}")), Look::default().to_bytes()],
            )
            .unwrap();
        }
        old.execute_batch(
            "INSERT INTO owned VALUES (5, 5, 3);
             INSERT INTO catches VALUES (5, 41, 9, 320, 1);
             INSERT INTO isles (account, title, link, isle) VALUES (5, 'Home', 'link', x'0102');
             UPDATE accounts SET isle = 5, isle_x = 333, isle_y = 444, isle_until = 77 WHERE id = 6;
             INSERT INTO strays (account, species, size_mm, shiny, seed, color, tired, x, y, since_ms, dash)
             VALUES (5, 64, 900, 1, 3, 255, 2, 20, 30, 1000, 0);",
        )
        .unwrap();

        let db = Db::prepare(old).unwrap();
        let [rex, guest] = ["ABCD5", "ABCD6"].map(|code| db.load(code).unwrap().unwrap());
        assert_eq!((rex.at, rex.coins, &rex.owned[..], rex.log.len()), (None, 9, &[(5, 3)][..], 1));
        assert_eq!((guest.at, guest.stay), (None, Some(Stay { isle: 5, at: (333, 444), until: 77 })));
        assert_eq!(db.load_isle(5).unwrap().unwrap().bytes, [1, 2]);
        // The fish is in the water, now and later.
        let map = pup_shared::map::Map::lake();
        let [stray] = &db.load_strays().unwrap()[..] else { panic!("the float is gone") };
        assert_eq!((stray.catch, stray.tired), (Catch { species: 64, size_mm: 900, shiny: true }, 2));
        let drift = pup_shared::drift::Way::new(stray.run, stray.who);
        for s in 0..600 {
            let spot = drift.at(1000 + s * 997);
            // It swims under docks as well.
            let tile = map.tile_at(spot.x as i32, spot.y as i32);
            assert!(tile.is_water() || tile == pup_shared::map::Tile::Dock, "on land at {} {}", spot.x, spot.y);
        }
        // Only once: from now on places are kept.
        db.save_place(5, Some((800, 1300)), None, 9).unwrap();
        db.update().unwrap();
        assert_eq!(db.load("ABCD5").unwrap().unwrap().at, Some((800, 1300)));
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
