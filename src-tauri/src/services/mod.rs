use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;

use crate::models::{Project, Task};

const DEFAULT_PROJECT_COLOR: &str = "#6366f1";

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    Database(#[from] rusqlite::Error),
    #[error("{0}")]
    Other(String),
}

impl From<ServiceError> for String {
    fn from(err: ServiceError) -> String {
        err.to_string()
    }
}

fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

fn row_to_project(row: &rusqlite::Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
        sort_order: row.get(3)?,
        archived: row.get::<_, i32>(4)? != 0,
        created_at: row.get(5)?,
        description: row.get(6)?,
    })
}

/// Normalizes a description value: blank strings are stored as NULL.
fn normalize_description(value: Option<String>) -> Option<String> {
    value.and_then(|s| {
        let trimmed = s.trim().to_string();
        if trimmed.is_empty() { None } else { Some(trimmed) }
    })
}

fn row_to_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get(0)?,
        project_id: row.get(1)?,
        title: row.get(2)?,
        notes: row.get(3)?,
        status: row.get(4)?,
        priority: row.get(5)?,
        due_at: row.get(6)?,
        remind_at: row.get(7)?,
        sort_order: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
        completed_at: row.get(11)?,
    })
}

const PROJECT_SELECT: &str =
    "SELECT id, name, color, sort_order, archived, created_at, description FROM projects";

const TASK_SELECT: &str = "SELECT id, project_id, title, notes, status, priority, due_at, remind_at, sort_order, created_at, updated_at, completed_at FROM tasks";

pub struct ProjectsService;

impl ProjectsService {
    pub fn list(conn: &Connection, include_archived: bool) -> Result<Vec<Project>, ServiceError> {
        let sql = if include_archived {
            format!("{PROJECT_SELECT} ORDER BY sort_order ASC, id ASC")
        } else {
            format!("{PROJECT_SELECT} WHERE archived = 0 ORDER BY sort_order ASC, id ASC")
        };

        let mut stmt = conn.prepare(&sql)?;
        let projects = stmt
            .query_map([], row_to_project)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(projects)
    }

    pub fn get_by_id(conn: &Connection, id: i64) -> Result<Project, ServiceError> {
        conn.query_row(
            &format!("{PROJECT_SELECT} WHERE id = ?1"),
            params![id],
            row_to_project,
        )
        .optional()?
        .ok_or(ServiceError::NotFound)
    }

    pub fn create(
        conn: &Connection,
        name: String,
        color: Option<String>,
        description: Option<String>,
    ) -> Result<Project, ServiceError> {
        let color = color.unwrap_or_else(|| DEFAULT_PROJECT_COLOR.to_string());
        let description = normalize_description(description);
        let sort_order: i32 = conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM projects",
            [],
            |row| row.get(0),
        )?;
        let created_at = now_iso();

        conn.execute(
            "INSERT INTO projects (name, color, sort_order, archived, created_at, description) VALUES (?1, ?2, ?3, 0, ?4, ?5)",
            params![name, color, sort_order, created_at, description],
        )?;

        let id = conn.last_insert_rowid();
        Self::get_by_id(conn, id)
    }

    pub fn update(
        conn: &Connection,
        id: i64,
        name: Option<String>,
        color: Option<String>,
        archived: Option<bool>,
        sort_order: Option<i32>,
        description: Option<String>,
    ) -> Result<Project, ServiceError> {
        let current = Self::get_by_id(conn, id)?;

        let name = name.unwrap_or(current.name);
        let color = color.unwrap_or(current.color);
        let archived = archived.unwrap_or(current.archived);
        let sort_order = sort_order.unwrap_or(current.sort_order);
        // Some(value) replaces the description (blank clears it); None keeps the current one.
        let description = match description {
            Some(value) => normalize_description(Some(value)),
            None => current.description,
        };
        let archived_int = if archived { 1 } else { 0 };

        let updated = conn.execute(
            "UPDATE projects SET name = ?1, color = ?2, archived = ?3, sort_order = ?4, description = ?5 WHERE id = ?6",
            params![name, color, archived_int, sort_order, description, id],
        )?;

        if updated == 0 {
            return Err(ServiceError::NotFound);
        }

        Self::get_by_id(conn, id)
    }

    pub fn delete(conn: &Connection, id: i64) -> Result<(), ServiceError> {
        let deleted = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
        if deleted == 0 {
            return Err(ServiceError::NotFound);
        }
        Ok(())
    }
}

pub struct TasksService;

impl TasksService {
    pub fn list(
        conn: &Connection,
        project_id: i64,
        status: Option<String>,
    ) -> Result<Vec<Task>, ServiceError> {
        let mut sql = format!("{TASK_SELECT} WHERE project_id = ?1");
        if status.is_some() {
            sql.push_str(" AND status = ?2");
        }
        sql.push_str(" ORDER BY sort_order ASC, id ASC");

        let mut stmt = conn.prepare(&sql)?;
        let tasks = if let Some(ref status_filter) = status {
            stmt.query_map(params![project_id, status_filter], row_to_task)?
        } else {
            stmt.query_map(params![project_id], row_to_task)?
        }
        .collect::<Result<Vec<_>, _>>()?;

        Ok(tasks)
    }

    pub fn get_by_id(conn: &Connection, id: i64) -> Result<Task, ServiceError> {
        conn.query_row(
            &format!("{TASK_SELECT} WHERE id = ?1"),
            params![id],
            row_to_task,
        )
        .optional()?
        .ok_or(ServiceError::NotFound)
    }

    fn ensure_project_exists(conn: &Connection, project_id: i64) -> Result<(), ServiceError> {
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM projects WHERE id = ?1",
            params![project_id],
            |row| row.get(0),
        )?;
        if exists == 0 {
            return Err(ServiceError::NotFound);
        }
        Ok(())
    }

    pub fn create(
        conn: &Connection,
        project_id: i64,
        title: String,
        notes: Option<String>,
        priority: Option<i32>,
        due_at: Option<String>,
        remind_at: Option<String>,
    ) -> Result<Task, ServiceError> {
        Self::ensure_project_exists(conn, project_id)?;

        let priority = priority.unwrap_or(0);
        let sort_order: i32 = conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM tasks WHERE project_id = ?1",
            params![project_id],
            |row| row.get(0),
        )?;
        let now = now_iso();

        conn.execute(
            "INSERT INTO tasks (project_id, title, notes, status, priority, due_at, remind_at, sort_order, created_at, updated_at, completed_at)
             VALUES (?1, ?2, ?3, 'open', ?4, ?5, ?6, ?7, ?8, ?9, NULL)",
            params![
                project_id,
                title,
                notes,
                priority,
                due_at,
                remind_at,
                sort_order,
                now,
                now
            ],
        )?;

        let id = conn.last_insert_rowid();
        Self::get_by_id(conn, id)
    }

    pub fn update(
        conn: &Connection,
        id: i64,
        title: Option<String>,
        notes: Option<Option<String>>,
        status: Option<String>,
        priority: Option<i32>,
        due_at: Option<Option<String>>,
        remind_at: Option<Option<String>>,
        sort_order: Option<i32>,
        project_id: Option<i64>,
    ) -> Result<Task, ServiceError> {
        let current = Self::get_by_id(conn, id)?;

        let title = title.unwrap_or(current.title);
        let notes = match notes {
            Some(value) => value,
            None => current.notes,
        };
        let status = status.unwrap_or(current.status);
        let priority = priority.unwrap_or(current.priority);
        let due_at = match due_at {
            Some(value) => value,
            None => current.due_at,
        };
        let remind_at = match remind_at {
            Some(value) => value,
            None => current.remind_at,
        };
        let sort_order = sort_order.unwrap_or(current.sort_order);
        let project_id = project_id.unwrap_or(current.project_id);

        if project_id != current.project_id {
            Self::ensure_project_exists(conn, project_id)?;
        }

        let completed_at = match status.as_str() {
            "done" => current
                .completed_at
                .clone()
                .or_else(|| Some(now_iso())),
            "open" => None,
            _ => current.completed_at.clone(),
        };
        let updated_at = now_iso();

        let updated = conn.execute(
            "UPDATE tasks SET project_id = ?1, title = ?2, notes = ?3, status = ?4, priority = ?5, due_at = ?6, remind_at = ?7, sort_order = ?8, updated_at = ?9, completed_at = ?10 WHERE id = ?11",
            params![
                project_id,
                title,
                notes,
                status,
                priority,
                due_at,
                remind_at,
                sort_order,
                updated_at,
                completed_at,
                id
            ],
        )?;

        if updated == 0 {
            return Err(ServiceError::NotFound);
        }

        Self::get_by_id(conn, id)
    }

    pub fn complete(conn: &Connection, id: i64) -> Result<Task, ServiceError> {
        let now = now_iso();
        let updated = conn.execute(
            "UPDATE tasks SET status = 'done', completed_at = ?1, updated_at = ?2 WHERE id = ?3",
            params![now, now, id],
        )?;

        if updated == 0 {
            return Err(ServiceError::NotFound);
        }

        Self::get_by_id(conn, id)
    }

    pub fn reopen(conn: &Connection, id: i64) -> Result<Task, ServiceError> {
        let now = now_iso();
        let updated = conn.execute(
            "UPDATE tasks SET status = 'open', completed_at = NULL, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;

        if updated == 0 {
            return Err(ServiceError::NotFound);
        }

        Self::get_by_id(conn, id)
    }

    pub fn delete(conn: &Connection, id: i64) -> Result<(), ServiceError> {
        let deleted = conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
        if deleted == 0 {
            return Err(ServiceError::NotFound);
        }
        Ok(())
    }

    pub fn move_to_project(
        conn: &Connection,
        id: i64,
        project_id: i64,
    ) -> Result<Task, ServiceError> {
        Self::ensure_project_exists(conn, project_id)?;
        let now = now_iso();
        let updated = conn.execute(
            "UPDATE tasks SET project_id = ?1, updated_at = ?2 WHERE id = ?3",
            params![project_id, now, id],
        )?;

        if updated == 0 {
            return Err(ServiceError::NotFound);
        }

        Self::get_by_id(conn, id)
    }

    pub fn snooze(conn: &Connection, id: i64, minutes: i32) -> Result<Task, ServiceError> {
        if minutes <= 0 {
            return Err(ServiceError::Other(
                "snooze minutes must be positive".into(),
            ));
        }

        let current = Self::get_by_id(conn, id)?;
        let remind_at = current
            .remind_at
            .as_deref()
            .ok_or(ServiceError::Other("task has no reminder".into()))?;

        let remind_dt = parse_iso(remind_at)
            .ok_or_else(|| ServiceError::Other("invalid remind_at".into()))?;
        let now = Utc::now();
        let base = if remind_dt > now { remind_dt } else { now };
        let new_remind_at = (base + chrono::Duration::minutes(minutes as i64)).to_rfc3339();

        Self::update(
            conn,
            id,
            None,
            None,
            None,
            None,
            None,
            Some(Some(new_remind_at)),
            None,
            None,
        )
    }
}

fn parse_iso(value: &str) -> Option<chrono::DateTime<Utc>> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_conn() -> Connection {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        conn.execute_batch(include_str!("../db/migrations/001_init.sql"))
            .expect("run migration 001");
        conn.execute_batch(include_str!("../db/migrations/002_project_description.sql"))
            .expect("run migration 002");
        conn
    }

    fn seed_project(conn: &Connection) -> Project {
        ProjectsService::create(conn, "Inbox".into(), None, None).expect("create project")
    }

    #[test]
    fn project_crud_flow() {
        let conn = test_conn();

        let created = ProjectsService::create(
            &conn,
            "Work".into(),
            Some("#ff0000".into()),
            Some("My work project".into()),
        )
        .expect("create");
        assert_eq!(created.name, "Work");
        assert_eq!(created.color, "#ff0000");
        assert_eq!(created.description.as_deref(), Some("My work project"));
        assert!(!created.archived);

        let renamed = ProjectsService::update(
            &conn,
            created.id,
            Some("Work Renamed".into()),
            None,
            None,
            None,
            None,
        )
        .expect("update");
        assert_eq!(renamed.name, "Work Renamed");
        assert_eq!(renamed.color, "#ff0000");
        assert_eq!(renamed.description.as_deref(), Some("My work project"));

        let cleared = ProjectsService::update(
            &conn,
            created.id,
            None,
            None,
            None,
            None,
            Some("  ".into()),
        )
        .expect("clear description");
        assert!(cleared.description.is_none());

        let archived =
            ProjectsService::update(&conn, created.id, None, None, Some(true), None, None)
                .expect("archive");
        assert!(archived.archived);

        let visible = ProjectsService::list(&conn, false).expect("list active");
        assert!(visible.is_empty());
        let all = ProjectsService::list(&conn, true).expect("list all");
        assert_eq!(all.len(), 1);

        ProjectsService::delete(&conn, created.id).expect("delete");
        assert!(ProjectsService::get_by_id(&conn, created.id).is_err());
    }

    #[test]
    fn default_color_applied() {
        let conn = test_conn();
        let p = ProjectsService::create(&conn, "Plain".into(), None, None).expect("create");
        assert_eq!(p.color, DEFAULT_PROJECT_COLOR);
    }

    #[test]
    fn task_create_and_list() {
        let conn = test_conn();
        let project = seed_project(&conn);

        let task = TasksService::create(
            &conn,
            project.id,
            "First task".into(),
            Some("note".into()),
            Some(1),
            None,
            None,
        )
        .expect("create task");
        assert_eq!(task.title, "First task");
        assert_eq!(task.status, "open");
        assert_eq!(task.priority, 1);
        assert_eq!(task.notes.as_deref(), Some("note"));

        let open = TasksService::list(&conn, project.id, Some("open".into())).expect("list open");
        assert_eq!(open.len(), 1);
    }

    #[test]
    fn task_complete_and_reopen() {
        let conn = test_conn();
        let project = seed_project(&conn);
        let task =
            TasksService::create(&conn, project.id, "t".into(), None, None, None, None).unwrap();

        let done = TasksService::complete(&conn, task.id).expect("complete");
        assert_eq!(done.status, "done");
        assert!(done.completed_at.is_some());

        let reopened = TasksService::reopen(&conn, task.id).expect("reopen");
        assert_eq!(reopened.status, "open");
        assert!(reopened.completed_at.is_none());
    }

    #[test]
    fn task_update_clears_nullable_fields() {
        let conn = test_conn();
        let project = seed_project(&conn);
        let task = TasksService::create(
            &conn,
            project.id,
            "t".into(),
            Some("note".into()),
            None,
            Some("2026-01-01T00:00:00Z".into()),
            None,
        )
        .unwrap();

        let cleared = TasksService::update(
            &conn,
            task.id,
            None,
            Some(None),
            None,
            None,
            Some(None),
            None,
            None,
            None,
        )
        .expect("update clear");
        assert!(cleared.notes.is_none());
        assert!(cleared.due_at.is_none());
    }

    #[test]
    fn task_move_between_projects() {
        let conn = test_conn();
        let a = ProjectsService::create(&conn, "A".into(), None, None).unwrap();
        let b = ProjectsService::create(&conn, "B".into(), None, None).unwrap();
        let task = TasksService::create(&conn, a.id, "t".into(), None, None, None, None).unwrap();

        let moved = TasksService::move_to_project(&conn, task.id, b.id).expect("move");
        assert_eq!(moved.project_id, b.id);

        assert!(TasksService::move_to_project(&conn, task.id, 9999).is_err());
    }

    #[test]
    fn task_snooze_requires_reminder() {
        let conn = test_conn();
        let project = seed_project(&conn);
        let no_reminder =
            TasksService::create(&conn, project.id, "t".into(), None, None, None, None).unwrap();
        assert!(TasksService::snooze(&conn, no_reminder.id, 15).is_err());

        let past = (Utc::now() - chrono::Duration::hours(1)).to_rfc3339();
        let with_reminder = TasksService::create(
            &conn,
            project.id,
            "t2".into(),
            None,
            None,
            None,
            Some(past),
        )
        .unwrap();
        let snoozed = TasksService::snooze(&conn, with_reminder.id, 30).expect("snooze");
        let new_remind = parse_iso(snoozed.remind_at.as_deref().unwrap()).unwrap();
        assert!(new_remind > Utc::now());
    }

    #[test]
    fn delete_project_cascades_tasks() {
        let conn = test_conn();
        let project = seed_project(&conn);
        let task =
            TasksService::create(&conn, project.id, "t".into(), None, None, None, None).unwrap();

        ProjectsService::delete(&conn, project.id).expect("delete project");
        assert!(TasksService::get_by_id(&conn, task.id).is_err());
    }

    #[test]
    fn create_task_rejects_missing_project() {
        let conn = test_conn();
        assert!(TasksService::create(&conn, 9999, "t".into(), None, None, None, None).is_err());
    }
}
