use rusqlite::{Connection, OpenFlags};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub struct ContextEntry {
  pub id: i64,
  pub r#type: String,
  pub title: String,
  pub content: String,
  pub path: Option<String>,
  pub embedding: Option<Vec<f32>>,
  pub created_at: String,
  pub updated_at: String,
}

pub struct ContextDb {
  conn: Mutex<Connection>,
}

impl ContextDb {
  pub fn new() -> rusqlite::Result<Self> {
    let app_dir = dirs::data_dir()
      .unwrap_or_else(|| PathBuf::from("."))
      .join("fox-context");
    std::fs::create_dir_all(&app_dir)?;
    let db_path = app_dir.join("context.db");

    let conn = Connection::open_with_flags(&db_path, OpenFlags::default())?;
    conn.execute(
      "CREATE TABLE IF NOT EXISTS context_entries (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        type TEXT NOT NULL DEFAULT 'file',
        title TEXT NOT NULL,
        content TEXT NOT NULL,
        path TEXT,
        embedding BLOB,
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now'))
      )",
      [],
    )?;

    conn.execute(
      "CREATE INDEX IF NOT EXISTS idx_context_type ON context_entries(type)",
      [],
    )?;
    conn.execute(
      "CREATE INDEX IF NOT EXISTS idx_context_path ON context_entries(path)",
      [],
    )?;
    conn.execute(
      "CREATE INDEX IF NOT EXISTS idx_context_created_at ON context_entries(created_at)",
      [],
    )?;

    Ok(Self { conn: Mutex::new(conn) })
  }

  pub fn add_entry(
    &self,
    r#type: &str,
    title: &str,
    content: &str,
    path: Option<&str>,
  ) -> rusqlite::Result<i64> {
    let conn = self.conn.lock().unwrap();
    conn.execute(
      "INSERT INTO context_entries (type, title, content, path) VALUES (?1, ?2, ?3, ?4)",
      rusqlite::params![r#type, title, content, path],
    )?;
    Ok(conn.last_insert_rowid())
  }

  pub fn list_entries(&self, limit: i64) -> rusqlite::Result<Vec<ContextEntry>> {
    let conn = self.conn.lock().unwrap();
    let mut stmt = conn.prepare(
      "SELECT id, type, title, content, path, embedding, created_at, updated_at
       FROM context_entries ORDER BY created_at DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(rusqlite::params![limit], |row| {
      Ok(ContextEntry {
        id: row.get(0)?,
        r#type: row.get(1)?,
        title: row.get(2)?,
        content: row.get(3)?,
        path: row.get(4)?,
        embedding: row.get::<_, Option<Vec<u8>>>(5)?.map(|b| {
          b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
        }),
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
      })
    })?;
    let mut result = Vec::new();
    for row in rows {
      result.push(row?);
    }
    Ok(result)
  }

  pub fn search_entries(&self, query: &str, limit: i64) -> rusqlite::Result<Vec<ContextEntry>> {
    // Simple full-text search fallback; semantic search via Ollama handled in commands
    let conn = self.conn.lock().unwrap();
    let mut stmt = conn.prepare(
      "SELECT id, type, title, content, path, embedding, created_at, updated_at
       FROM context_entries
       WHERE title LIKE ?1 OR content LIKE ?1 OR path LIKE ?1
       ORDER BY created_at DESC LIMIT ?2",
    )?;
    let like = format!("%{}%", query);
    let rows = stmt.query_map(rusqlite::params![like, limit], |row| {
      Ok(ContextEntry {
        id: row.get(0)?,
        r#type: row.get(1)?,
        title: row.get(2)?,
        content: row.get(3)?,
        path: row.get(4)?,
        embedding: row.get::<_, Option<Vec<u8>>>(5)?.map(|b| {
          b.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
        }),
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
      })
    })?;
    let mut result = Vec::new();
    for row in rows {
      result.push(row?);
    }
    Ok(result)
  }

  pub fn stats(&self) -> rusqlite::Result<(i64, i64)> {
    let conn = self.conn.lock().unwrap();
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM context_entries", [], |r| r.get(0))?;
    let by_type: i64 = conn.query_row(
      "SELECT COUNT(DISTINCT type) FROM context_entries",
      [],
      |r| r.get(0),
    )?;
    Ok((count, by_type))
  }
}

pub fn get_db_path(app: &AppHandle) -> PathBuf {
  app.path_resolver()
    .app_data_dir()
    .unwrap_or_else(|| PathBuf::from("."))
    .join("fox-context")
    .join("context.db")
}