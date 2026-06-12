use chrono::Utc;
use rusqlite::Connection;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub const DB_FILENAME: &str = "assistant.db";

pub struct DbState(pub Mutex<Connection>);

pub fn db_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join(DB_FILENAME))
}

pub fn init_db(app: &AppHandle) -> Result<DbState, String> {
    let path = db_path(app)?;
    let conn = Connection::open(&path).map_err(|e| e.to_string())?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| e.to_string())?;
    run_migrations(&conn)?;
    seed_default_project(&conn)?;
    Ok(DbState(Mutex::new(conn)))
}

fn run_migrations(conn: &Connection) -> Result<(), String> {
    let applied: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'projects'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    if applied == 0 {
        let sql = include_str!("migrations/001_init.sql");
        conn.execute_batch(sql).map_err(|e| e.to_string())?;
    }

    let has_description: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('projects') WHERE name = 'description'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    if has_description == 0 {
        let sql = include_str!("migrations/002_project_description.sql");
        conn.execute_batch(sql).map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn seed_default_project(conn: &Connection) -> Result<(), String> {
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    if count == 0 {
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT INTO projects (name, color, sort_order, archived, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params!["Inbox", "#6366f1", 0, 0, now],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(())
}
