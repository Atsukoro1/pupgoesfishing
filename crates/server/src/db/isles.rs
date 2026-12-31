//! Isles, and who has a key to them.

use super::{Db, plain_code, random_symbols};
use pup_shared::isle::{ISLE_SLOT, Isle, LAND_SLOT};
use pup_shared::proto::Trust;
use rusqlite::{OptionalExtension, Result, params};

pub struct SavedIsle {
    /// The name of its owner.
    pub name: String,
    /// Empty if the owner has not chosen one.
    pub title: String,
    pub open: bool,
    /// The code in the invitation link.
    pub link: String,
    /// `Isle::to_bytes`, or nothing if nobody has changed the isle yet.
    pub bytes: Vec<u8>,
    /// What the owner bought for it: slots and rows.
    pub owned: Vec<(u8, u8)>,
    pub guests: Vec<(u32, Trust)>,
}

impl SavedIsle {
    /// `None` if it cannot be read.
    pub fn isle(&self, owner: u32) -> Option<Isle> {
        if self.bytes.is_empty() { Some(Isle::new(owner)) } else { Isle::from_bytes(&self.bytes) }
    }
}

/// A key to an isle, seen from the one who has it or from the one who gave it.
pub struct Key {
    /// The account of the other one.
    pub who: u32,
    pub name: String,
    pub title: String,
    pub open: bool,
    pub trust: Trust,
}

const LINK_SYMBOLS: usize = 10;
/// A pup may collect many keys, but its list of isles is short.
const MOST_KEYS: u32 = 200;

fn new_link() -> String {
    random_symbols::<LINK_SYMBOLS>().iter().collect()
}

fn trust(code: u8) -> Trust {
    match code {
        1 => Trust::Visit,
        2 => Trust::Build,
        3 => Trust::Away,
        _ => Trust::None,
    }
}

impl Db {
    pub fn load_isle(&self, account: u32) -> Result<Option<SavedIsle>> {
        let found = self
            .0
            .prepare_cached(
                "SELECT a.name, i.title, i.open, i.link, i.isle
                 FROM isles i JOIN accounts a ON a.id = i.account WHERE i.account = ?1",
            )?
            .query_row([account], |r| {
                Ok(SavedIsle {
                    name: r.get(0)?,
                    title: r.get(1)?,
                    open: r.get(2)?,
                    link: r.get(3)?,
                    // Whatever is stored there, it is a broken isle at worst.
                    bytes: r.get_ref(4)?.as_bytes().unwrap_or_default().to_vec(),
                    owned: Vec::new(),
                    guests: Vec::new(),
                })
            })
            .optional()?;
        let Some(mut isle) = found else { return Ok(None) };
        isle.owned = self
            .0
            .prepare_cached("SELECT slot, item FROM owned WHERE account = ?1 AND slot IN (?2, ?3)")?
            .query_map(params![account, ISLE_SLOT, LAND_SLOT], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_>>()?;
        isle.guests = self
            .0
            .prepare_cached("SELECT guest, trust FROM guests WHERE isle = ?1")?
            .query_map([account], |r| Ok((r.get(0)?, trust(r.get(1)?))))?
            .collect::<Result<_>>()?;
        Ok(Some(isle))
    }

    /// An isle that is as it was at the beginning takes hardly any room.
    pub fn create_isle(&self, account: u32) -> Result<()> {
        self.0
            .execute("INSERT INTO isles (account, link, isle) VALUES (?1, ?2, x'')", params![account, new_link()])
            .map(drop)
    }

    pub fn save_isle(&self, account: u32, isle: &[u8]) -> Result<()> {
        self.0
            .prepare_cached("UPDATE isles SET isle = ?2 WHERE account = ?1")?
            .execute(params![account, isle])
            .map(drop)
    }

    /// Puts a new isle in the place of one that cannot be read, and keeps the
    /// old bytes for somebody who can.
    pub fn replace_broken_isle(&self, account: u32, isle: &[u8], now: u64) -> Result<()> {
        let tx = self.0.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO broken_isles (account, found_ms, isle) SELECT account, ?2, isle FROM isles WHERE account = ?1",
            params![account, now as i64],
        )?;
        tx.execute("UPDATE isles SET isle = ?2 WHERE account = ?1", params![account, isle])?;
        tx.commit()
    }

    pub fn save_sign(&self, account: u32, title: &str, open: bool) -> Result<()> {
        self.0
            .execute("UPDATE isles SET title = ?2, open = ?3 WHERE account = ?1", params![account, title, open])
            .map(drop)
    }

    /// Makes the old link useless and returns a new one.
    pub fn change_link(&self, account: u32) -> Result<String> {
        let link = new_link();
        self.0.execute("UPDATE isles SET link = ?2 WHERE account = ?1", params![account, link])?;
        Ok(link)
    }

    /// The account whose isle a link leads to.
    pub fn isle_of_link(&self, link: &str) -> Result<Option<u32>> {
        self.0
            .prepare_cached("SELECT account FROM isles WHERE link = ?1")?
            .query_row([plain_code(link)], |r| r.get(0))
            .optional()
    }

    /// Gives a key, or takes it away with `Trust::None` or `Trust::Away`. Then
    /// the guest cannot come back to its old place either.
    pub fn save_trust(&mut self, isle: u32, guest: u32, trust: Trust) -> Result<()> {
        if trust.has_key() {
            return self
                .0
                .execute(
                    "INSERT OR REPLACE INTO guests (isle, guest, trust) VALUES (?1, ?2, ?3)",
                    params![isle, guest, trust as u8],
                )
                .map(drop);
        }
        let tx = self.0.transaction()?;
        if trust == Trust::Away {
            tx.execute(
                "INSERT OR REPLACE INTO guests (isle, guest, trust) VALUES (?1, ?2, ?3)",
                params![isle, guest, trust as u8],
            )?;
        } else {
            tx.execute("DELETE FROM guests WHERE isle = ?1 AND guest = ?2", [isle, guest])?;
        }
        tx.execute("UPDATE accounts SET isle_until = 0 WHERE id = ?2 AND isle = ?1", [isle, guest])?;
        tx.commit()
    }

    /// Everybody who has a key to the isle of an account, and then those who
    /// were sent away.
    pub fn guests_of(&self, account: u32) -> Result<Vec<Key>> {
        self.keys(
            "SELECT g.guest, a.name, '', 0, g.trust FROM guests g JOIN accounts a ON a.id = g.guest
             WHERE g.isle = ?1 ORDER BY g.trust = 3 LIMIT ?2",
            account,
        )
    }

    /// The isles an account has a key to, first those whose owners were in the
    /// game not long ago.
    pub fn keys_of(&self, account: u32) -> Result<Vec<Key>> {
        self.keys(
            "SELECT i.account, a.name, i.title, i.open, g.trust
             FROM guests g JOIN isles i ON i.account = g.isle JOIN accounts a ON a.id = g.isle
             WHERE g.guest = ?1 AND g.trust <> 3 ORDER BY a.seen_ms DESC LIMIT ?2",
            account,
        )
    }

    fn keys(&self, query: &str, account: u32) -> Result<Vec<Key>> {
        self.0
            .prepare_cached(query)?
            .query_map([account, MOST_KEYS], |r| {
                let (who, name, title, open) = (r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?);
                Ok(Key { who, name, title, open, trust: trust(r.get(4)?) })
            })?
            .collect()
    }
}

#[cfg(test)]
impl Db {
    /// The isles that could not be read, as they were.
    pub fn broken_isles(&self, account: u32) -> Result<Vec<Vec<u8>>> {
        self.0.prepare("SELECT isle FROM broken_isles WHERE account = ?1")?.query_map([account], |r| r.get(0))?.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pups(db: &Db, count: u32) -> Vec<u32> {
        (0..count).map(|n| db.create(&format!("Pup {n}"), 1).unwrap().0.id as u32).collect()
    }

    #[test]
    fn isles_and_keys_are_kept() {
        let mut db = Db::in_memory();
        let [rex, ada, bob] = pups(&db, 3)[..] else { panic!() };
        assert!(db.load_isle(rex).unwrap().is_none());
        assert!(db.create_isle(77).is_err(), "nobody has this account");
        db.create_isle(rex).unwrap();
        assert!(db.load_isle(rex).unwrap().unwrap().bytes.is_empty());
        db.save_isle(rex, b"nicer isle").unwrap();
        db.save_sign(rex, "Kopec", true).unwrap();
        db.save_purchase(rex as i64, ISLE_SLOT, 9, 5).unwrap();
        db.save_purchase(rex as i64, 0, 3, 5).unwrap();
        db.save_trust(rex, ada, Trust::Build).unwrap();
        db.save_trust(rex, bob, Trust::Build).unwrap();
        db.save_trust(rex, bob, Trust::Visit).unwrap();

        let isle = db.load_isle(rex).unwrap().unwrap();
        assert_eq!((isle.name.as_str(), isle.title.as_str(), isle.open), ("Pup 0", "Kopec", true));
        assert_eq!((isle.bytes.as_slice(), isle.owned), (&b"nicer isle"[..], vec![(ISLE_SLOT, 9)]));
        assert_eq!(isle.guests, [(ada, Trust::Build), (bob, Trust::Visit)]);
        let key = &db.keys_of(ada).unwrap()[0];
        assert_eq!((key.who, key.title.as_str(), key.open, key.trust), (rex, "Kopec", true, Trust::Build));
        db.save_trust(rex, ada, Trust::None).unwrap();
        assert!(db.keys_of(ada).unwrap().is_empty());
        assert_eq!(db.guests_of(rex).unwrap().iter().map(|k| k.name.as_str()).collect::<Vec<_>>(), ["Pup 2"]);
        // The owner still sees whom they sent away, but nobody has that as a key.
        db.save_trust(rex, ada, Trust::Away).unwrap();
        assert!(db.keys_of(ada).unwrap().is_empty());
        let guests = db.guests_of(rex).unwrap();
        assert_eq!(guests.iter().map(|k| (k.who, k.trust)).collect::<Vec<_>>(), [(bob, Trust::Visit), (ada, Trust::Away)]);
    }

    #[test]
    fn links_can_be_retyped_and_replaced() {
        let db = Db::in_memory();
        let rex = pups(&db, 1)[0];
        db.create_isle(rex).unwrap();
        let link = db.load_isle(rex).unwrap().unwrap().link;
        assert_eq!(link.len(), LINK_SYMBOLS);
        let typed = format!(" {}-{}", link[..5].to_lowercase().replace('0', "o"), link[5..].replace('1', "l"));
        assert_eq!(db.isle_of_link(&typed).unwrap(), Some(rex));
        let next = db.change_link(rex).unwrap();
        assert_eq!(db.isle_of_link(&link).unwrap(), None);
        assert_eq!(db.isle_of_link(&next).unwrap(), Some(rex));
        assert_eq!(db.isle_of_link("").unwrap(), None);
    }
}
