use rusqlite::{params, Connection, Result as SqliteResult};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub source_text: String,
    pub target_text: String,
    pub source_lang: String,
    pub target_lang: String,
    pub mode: String,
    pub image_b64: Option<String>,
    pub created_at: String,
}

pub struct HistoryStore {
    conn: Connection,
}

impl HistoryStore {
    pub fn new(db_path: &str) -> SqliteResult<Self> {
        let conn = Connection::open(db_path)?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS history (
                id          INTEGER PRIMARY KEY AUTOINCREMENT,
                source_text TEXT NOT NULL,
                target_text TEXT NOT NULL,
                source_lang TEXT NOT NULL,
                target_lang TEXT NOT NULL,
                mode        TEXT NOT NULL,
                image_b64   TEXT,
                created_at  TEXT NOT NULL DEFAULT (datetime('now'))
            )",
            [],
        )?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_history_created_at ON history(created_at DESC)",
            [],
        )?;

        Ok(Self { conn })
    }

    pub fn save(
        &self,
        source_text: &str,
        target_text: &str,
        source_lang: &str,
        target_lang: &str,
        mode: &str,
        image_b64: Option<&str>,
    ) -> SqliteResult<i64> {
        self.conn.execute(
            "INSERT INTO history (source_text, target_text, source_lang, target_lang, mode, image_b64)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![source_text, target_text, source_lang, target_lang, mode, image_b64],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list(&self, limit: u32, offset: u32) -> SqliteResult<Vec<HistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source_text, target_text, source_lang, target_lang, mode, image_b64, created_at
             FROM history
             ORDER BY created_at DESC
             LIMIT ?1 OFFSET ?2"
        )?;

        let entries = stmt.query_map(params![limit, offset], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                source_text: row.get(1)?,
                target_text: row.get(2)?,
                source_lang: row.get(3)?,
                target_lang: row.get(4)?,
                mode: row.get(5)?,
                image_b64: row.get(6)?,
                created_at: row.get(7)?,
            })
        })?
        .filter_map(|r| r.ok())
        .collect();

        Ok(entries)
    }

    pub fn count(&self) -> SqliteResult<u32> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM history", [], |row| row.get(0))?)
    }

    pub fn prune(&self, keep: u32) -> SqliteResult<usize> {
        let count: u32 = self.count()?;
        if count <= keep {
            return Ok(0);
        }
        let to_delete = count - keep;
        let deleted = self.conn.execute(
            "DELETE FROM history WHERE id IN (
                SELECT id FROM history ORDER BY created_at ASC LIMIT ?1
            )",
            params![to_delete],
        )?;
        Ok(deleted)
    }
}
