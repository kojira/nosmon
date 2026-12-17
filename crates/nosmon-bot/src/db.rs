//! SQLite storage: the append-only change log plus small lookup tables.
//! Room speech keeps only (room, pubkey, time, topic points): no text, no vectors.

use std::path::Path;

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OptionalExtension};

use crate::entry::Entry;

pub struct Db {
    pub(crate) conn: Connection,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS log (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    at INTEGER NOT NULL,
    entry TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS speech (
    room TEXT NOT NULL,
    pubkey TEXT NOT NULL,
    at INTEGER NOT NULL,
    points TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX IF NOT EXISTS speech_room_at ON speech(room, at);
CREATE INDEX IF NOT EXISTS speech_pubkey ON speech(pubkey, room, at);
CREATE TABLE IF NOT EXISTS seen (
    id TEXT PRIMARY KEY,
    at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS accounts (
    pubkey TEXT PRIMARY KEY,
    first_seen INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS rooms (
    id TEXT PRIMARY KEY,
    creator TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS room_names (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS meta (
    key TEXT PRIMARY KEY,
    value INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS ingested (
    room TEXT PRIMARY KEY
);
CREATE TABLE IF NOT EXISTS room_relays (
    room TEXT NOT NULL,
    url TEXT NOT NULL,
    PRIMARY KEY (room, url)
);
";

impl Db {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("cannot create {}", dir.display()))?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("cannot open database {}", path.display()))?;
        Self::init(conn)
    }

    pub fn in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self> {
        conn.execute_batch("PRAGMA journal_mode=WAL;")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Db { conn })
    }

    /// Appends one change. Entries are never updated or deleted.
    pub fn append(&self, at: u64, entry: &Entry) -> Result<()> {
        let json = serde_json::to_string(entry)?;
        self.conn.execute(
            "INSERT INTO log (at, entry) VALUES (?1, ?2)",
            params![at as i64, json],
        )?;
        Ok(())
    }

    /// The whole log in order, for rebuilding the world.
    pub fn entries(&self) -> Result<Vec<Entry>> {
        let mut stmt = self.conn.prepare("SELECT entry FROM log ORDER BY seq")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(serde_json::from_str(&row?).context("corrupt log entry")?);
        }
        Ok(out)
    }

    /// Records a chat message: who, when, and the topic points it added.
    /// Returns the row id (points may be filled in later).
    pub fn record_speech(&self, room: &str, pubkey: &str, at: u64, points: &str) -> Result<i64> {
        self.conn.execute(
            "INSERT INTO speech (room, pubkey, at, points) VALUES (?1, ?2, ?3, ?4)",
            params![room, pubkey, at as i64, points],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn set_speech_points(&self, row: i64, points: &str) -> Result<()> {
        self.conn.execute(
            "UPDATE speech SET points = ?2 WHERE rowid = ?1",
            params![row, points],
        )?;
        Ok(())
    }

    /// Messages by `pubkey` in `room` with `since <= at < until`.
    pub fn speech_between(&self, room: &str, pubkey: &str, since: u64, until: u64) -> Result<u32> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM speech WHERE room = ?1 AND pubkey = ?2 AND at >= ?3 AND at < ?4",
            params![room, pubkey, since as i64, until as i64],
            |r| r.get(0),
        )?)
    }

    /// Messages by `pubkey` in `room` since `since`.
    pub fn speech_count(&self, room: &str, pubkey: &str, since: u64) -> Result<u32> {
        Ok(self.conn.query_row(
            "SELECT COUNT(*) FROM speech WHERE room = ?1 AND pubkey = ?2 AND at >= ?3",
            params![room, pubkey, since as i64],
            |r| r.get(0),
        )?)
    }

    /// True when `pubkey` ever spoke in any room the bot watches.
    pub fn has_spoken(&self, pubkey: &str) -> Result<bool> {
        Ok(self
            .conn
            .query_row(
                "SELECT 1 FROM speech WHERE pubkey = ?1 LIMIT 1",
                params![pubkey],
                |_| Ok(()),
            )
            .optional()?
            .is_some())
    }

    /// (pubkey, at) of speech in `room` since `since`, oldest first.
    pub fn recent_speech(&self, room: &str, since: u64) -> Result<Vec<(String, u64)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT pubkey, at FROM speech WHERE room = ?1 AND at >= ?2 ORDER BY at")?;
        let rows = stmt.query_map(params![room, since as i64], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? as u64))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn last_speech_at(&self, room: &str) -> Result<Option<u64>> {
        let v: Option<i64> = self.conn.query_row(
            "SELECT MAX(at) FROM speech WHERE room = ?1",
            params![room],
            |r| r.get(0),
        )?;
        Ok(v.map(|v| v as u64))
    }

    /// Marks an event id as processed; false when it was already seen.
    pub fn mark_seen(&self, id: &str, at: u64) -> Result<bool> {
        let n = self.conn.execute(
            "INSERT OR IGNORE INTO seen (id, at) VALUES (?1, ?2)",
            params![id, at as i64],
        )?;
        Ok(n == 1)
    }

    pub fn first_seen(&self, pubkey: &str) -> Result<Option<u64>> {
        let v: Option<i64> = self
            .conn
            .query_row(
                "SELECT first_seen FROM accounts WHERE pubkey = ?1",
                params![pubkey],
                |r| r.get(0),
            )
            .optional()?;
        Ok(v.map(|v| v as u64))
    }

    /// Keeps the earliest known time for an account.
    pub fn note_account(&self, pubkey: &str, at: u64) -> Result<()> {
        self.conn.execute(
            "INSERT INTO accounts (pubkey, first_seen) VALUES (?1, ?2)
             ON CONFLICT(pubkey) DO UPDATE SET first_seen = MIN(first_seen, excluded.first_seen)",
            params![pubkey, at as i64],
        )?;
        Ok(())
    }

    pub fn set_room_creator(&self, room: &str, creator: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO rooms (id, creator) VALUES (?1, ?2)",
            params![room, creator],
        )?;
        Ok(())
    }

    pub fn room_creator(&self, room: &str) -> Result<Option<String>> {
        Ok(self
            .conn
            .query_row(
                "SELECT creator FROM rooms WHERE id = ?1",
                params![room],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// Stores `value` under `key` unless already set; returns the stored value.
    pub fn meta_once(&self, key: &str, value: u64) -> Result<u64> {
        self.conn.execute(
            "INSERT OR IGNORE INTO meta (key, value) VALUES (?1, ?2)",
            params![key, value as i64],
        )?;
        let v: i64 =
            self.conn
                .query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| {
                    r.get(0)
                })?;
        Ok(v as u64)
    }

    /// True once a history import of `room` has succeeded.
    pub fn is_ingested(&self, room: &str) -> Result<bool> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM ingested WHERE room = ?1",
            params![room],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// Records a successful history import of `room`.
    pub fn mark_ingested(&self, room: &str) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO ingested (room) VALUES (?1)",
            params![room],
        )?;
        Ok(())
    }

    /// Adds a relay hint for `room`, keeping at most `per_room` per room
    /// and `total` distinct URLs overall; beyond that nothing is added.
    pub fn add_room_relay(&self, room: &str, url: &str, per_room: u32, total: u32) -> Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO room_relays (room, url)
             SELECT ?1, ?2
             WHERE (SELECT COUNT(*) FROM room_relays WHERE room = ?1) < ?3
               AND (EXISTS (SELECT 1 FROM room_relays WHERE url = ?2)
                    OR (SELECT COUNT(DISTINCT url) FROM room_relays) < ?4)",
            params![room, url, per_room, total],
        )?;
        Ok(())
    }

    pub fn room_relays(&self, room: &str) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT url FROM room_relays WHERE room = ?1 ORDER BY url")?;
        let rows = stmt.query_map(params![room], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Game time of the newest log entry (start of a restart's downtime).
    pub fn last_log_at(&self) -> Result<Option<u64>> {
        let v: Option<i64> = self
            .conn
            .query_row("SELECT MAX(at) FROM log", [], |r| r.get(0))?;
        Ok(v.map(|v| v as u64))
    }

    /// Copies the database to `path` (daily backup).
    pub fn backup_to(&self, path: &Path) -> Result<()> {
        let _ = std::fs::remove_file(path);
        self.conn
            .execute("VACUUM INTO ?1", params![path.to_string_lossy().as_ref()])?;
        Ok(())
    }
}
