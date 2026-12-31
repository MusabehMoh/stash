//! Clip history. Callers record what was copied and ask for it back; duplicates,
//! the size limits and the 1,000-clip limit are handled here.

use crate::classify::classify;
use rusqlite::{params, Connection, ErrorCode, OpenFlags, OptionalExtension};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

pub type Result<T> = rusqlite::Result<T>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Text,
    Link,
    Code,
    Color,
    Image,
}

impl Kind {
    fn as_str(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Link => "link",
            Kind::Code => "code",
            Kind::Color => "color",
            Kind::Image => "image",
        }
    }

    fn parse(s: &str) -> Kind {
        match s {
            "link" => Kind::Link,
            "code" => Kind::Code,
            "color" => Kind::Color,
            "image" => Kind::Image,
            _ => Kind::Text,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content {
    Text(String),
    Image { png: Vec<u8>, width: u32, height: u32 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clip {
    pub id: i64,
    pub kind: Kind,
    /// The start of the text, or a short description of an image.
    pub preview: String,
    pub pinned: bool,
    /// Unix time in milliseconds.
    pub used_at: i64,
}

const KEEP_UNPINNED: i64 = 1000;
const MAX_TEXT_BYTES: usize = 1024 * 1024;
const MAX_PNG_BYTES: usize = 20 * 1024 * 1024;
const PREVIEW_CHARS: usize = 300;

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS clips (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    hash    BLOB    NOT NULL UNIQUE,
    kind    TEXT    NOT NULL,
    preview TEXT    NOT NULL,
    search  TEXT    NOT NULL,
    text    TEXT,
    png     BLOB,
    width   INTEGER,
    height  INTEGER,
    pinned  INTEGER NOT NULL DEFAULT 0,
    removed INTEGER NOT NULL DEFAULT 0,
    used_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS clips_by_use ON clips (removed, pinned, used_at);
";

pub struct Store {
    db: Connection,
    damaged_file: Option<PathBuf>,
}

/// What is stored about a clip besides its content.
struct Row {
    hash: Vec<u8>,
    kind: Kind,
    preview: String,
    search: String,
}

impl From<&Content> for Row {
    fn from(content: &Content) -> Row {
        let mut hasher = Sha256::new();
        let (kind, preview, search) = match content {
            Content::Text(text) => {
                hasher.update(b"text");
                hasher.update(text);
                let preview = text.trim().chars().take(PREVIEW_CHARS).collect();
                (classify(text), preview, text.to_lowercase())
            }
            Content::Image { png, width, height } => {
                hasher.update(b"image");
                hasher.update(png);
                let preview = format!("Image {width} × {height}");
                let search = preview.to_lowercase();
                (Kind::Image, preview, search)
            }
        };
        Row { hash: hasher.finalize().to_vec(), kind, preview, search }
    }
}

impl Store {
    /// Opens the history. If the file is damaged, keeps it under another name and
    /// starts a new one; `damaged_file` then says where the old one is.
    pub fn open(path: &Path) -> Result<Store> {
        match connect(path) {
            Err(error) if is_damage(&error) => {
                let kept = set_aside(path).map_err(|_| error)?;
                Ok(Store { db: connect(path)?, damaged_file: Some(kept) })
            }
            db => Ok(Store { db: db?, damaged_file: None }),
        }
    }

    /// Like `open`, but a history that does not exist yet starts as a copy of `old`, if there
    /// is one. Another program may have `old` open, and `old` itself is not changed. If it is
    /// damaged, the history starts empty and `damaged_file` says where `old` is. After any
    /// other error there is no history yet, so the next call tries again.
    pub fn open_or_bring_over(path: &Path, old: &Path) -> Result<Store> {
        if path.exists() || !old.exists() {
            return Store::open(path);
        }
        match copy_history(old, path) {
            Err(error) if is_damage(&error) => {
                Ok(Store { damaged_file: Some(old.to_owned()), ..Store::open(path)? })
            }
            copied => copied.and_then(|()| Store::open(path)),
        }
    }

    pub fn damaged_file(&self) -> Option<&Path> {
        self.damaged_file.as_deref()
    }

    /// Saves a clip and returns its id, or `None` if it is blank or too large to keep.
    pub fn record(&self, content: &Content, now_ms: i64) -> Result<Option<i64>> {
        let keep = match content {
            Content::Text(text) => !text.trim().is_empty() && text.len() <= MAX_TEXT_BYTES,
            Content::Image { png, .. } => png.len() <= MAX_PNG_BYTES,
        };
        if !keep {
            return Ok(None);
        }
        let row = Row::from(content);
        let (text, png, width, height) = match content {
            Content::Text(text) => (Some(text), None, None, None),
            Content::Image { png, width, height } => (None, Some(png), Some(width), Some(height)),
        };
        let id = self.db.query_row(
            "INSERT INTO clips (hash, kind, preview, search, used_at, text, png, width, height)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT (hash) DO UPDATE SET
                 used_at = excluded.used_at,
                 pinned = CASE WHEN removed THEN 0 ELSE pinned END,
                 removed = 0
             RETURNING id",
            params![
                row.hash,
                row.kind.as_str(),
                row.preview,
                row.search,
                now_ms,
                text,
                png,
                width,
                height
            ],
            |r| r.get(0),
        )?;
        self.expire()?;
        Ok(Some(id))
    }

    /// Clips containing `query` in any letter case: pinned first, then most recent.
    pub fn list(&self, query: &str) -> Result<Vec<Clip>> {
        let mut statement = self.db.prepare_cached(
            "SELECT id, kind, preview, pinned, used_at FROM clips
             WHERE removed = 0 AND (?1 = '' OR instr(search, ?1) > 0)
             ORDER BY pinned DESC, used_at DESC, id DESC",
        )?;
        let clips = statement.query_map([query.to_lowercase()], |r| {
            Ok(Clip {
                id: r.get(0)?,
                kind: Kind::parse(&r.get::<_, String>(1)?),
                preview: r.get(2)?,
                pinned: r.get(3)?,
                used_at: r.get(4)?,
            })
        })?;
        clips.collect()
    }

    pub fn content(&self, id: i64) -> Result<Option<Content>> {
        self.db
            .query_row(
                "SELECT text, png, width, height FROM clips WHERE id = ?1",
                [id],
                |r| match r.get(0)? {
                    Some(text) => Ok(Content::Text(text)),
                    None => {
                        Ok(Content::Image { png: r.get(1)?, width: r.get(2)?, height: r.get(3)? })
                    }
                },
            )
            .optional()
    }

    /// Marks a clip as just used, which moves it to the top.
    pub fn touch(&self, id: i64, now_ms: i64) -> Result<()> {
        self.db.execute("UPDATE clips SET used_at = ?2 WHERE id = ?1", params![id, now_ms])?;
        Ok(())
    }

    /// Unpinning counts as using the clip. An old one would otherwise be the first
    /// to go when the history is full.
    pub fn set_pinned(&self, id: i64, pinned: bool, now_ms: i64) -> Result<()> {
        self.db.execute(
            "UPDATE clips SET pinned = ?2, used_at = CASE WHEN ?2 THEN used_at ELSE ?3 END
             WHERE id = ?1",
            params![id, pinned, now_ms],
        )?;
        self.expire()
    }

    /// Hides a clip. It can come back with `restore` until `forget_removed`.
    pub fn remove(&self, id: i64) -> Result<()> {
        self.db.execute("UPDATE clips SET removed = 1 WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn restore(&self, id: i64) -> Result<()> {
        self.db.execute("UPDATE clips SET removed = 0 WHERE id = ?1", [id])?;
        Ok(())
    }

    /// Deletes removed clips for good.
    pub fn forget_removed(&self) -> Result<()> {
        self.db.execute("DELETE FROM clips WHERE removed = 1", [])?;
        self.flush()
    }

    /// Deletes every unpinned clip for good and returns how many there were.
    pub fn clear(&self) -> Result<usize> {
        self.forget_removed()?;
        let cleared = self.db.execute("DELETE FROM clips WHERE pinned = 0", [])?;
        self.flush()?;
        Ok(cleared)
    }

    /// Empties the write-ahead log, which would otherwise still hold deleted clips.
    fn flush(&self) -> Result<()> {
        self.db.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
    }

    /// Drops the oldest unpinned clips over the limit.
    fn expire(&self) -> Result<()> {
        self.db.execute(
            "DELETE FROM clips WHERE id IN (
                 SELECT id FROM clips WHERE pinned = 0 AND removed = 0
                 ORDER BY used_at DESC, id DESC LIMIT -1 OFFSET ?1)",
            [KEEP_UNPINNED],
        )?;
        Ok(())
    }
}

fn connect(path: &Path) -> Result<Connection> {
    let db = Connection::open(path)?;
    // Overwrite deleted clips on disk: they may have been secrets.
    db.pragma_update(None, "secure_delete", "ON")?;
    db.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
    db.pragma_update(None, "synchronous", "NORMAL")?;
    db.execute_batch(SCHEMA)?;
    Ok(db)
}

/// Copies a history, with what is still in its log. `to` only appears once it is complete.
fn copy_history(from: &Path, to: &Path) -> Result<()> {
    let part = to.with_extension("part.db");
    let _ = std::fs::remove_file(&part);
    let copied = Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|db| db.execute("VACUUM INTO ?1", [part.to_string_lossy()]))
        .and_then(|_| {
            std::fs::rename(&part, to)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(error.into()))
        });
    if copied.is_err() {
        // It may hold clips, and take the last space on the disk.
        let _ = std::fs::remove_file(&part);
    }
    copied
}

fn is_damage(error: &rusqlite::Error) -> bool {
    matches!(error.sqlite_error_code(), Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt))
}

/// Renames the history file and its log to the first free "copyloot.damaged-1.db" name.
fn set_aside(path: &Path) -> std::io::Result<PathBuf> {
    let kept = (1..)
        .map(|n| path.with_extension(format!("damaged-{n}.db")))
        .find(|name| !name.exists())
        .expect("there is always another number");
    std::fs::rename(path, &kept)?;
    for log in ["db-wal", "db-shm"] {
        let from = path.with_extension(log);
        if from.exists() {
            std::fs::rename(from, kept.with_extension(log))?;
        }
    }
    Ok(kept)
}
