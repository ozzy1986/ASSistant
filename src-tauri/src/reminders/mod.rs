use std::collections::HashSet;
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use rusqlite::params;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_notification::NotificationExt;

use crate::db::DbState;

const CHECK_INTERVAL_SECS: u64 = 60;
const CLICK_WINDOW: Duration = Duration::from_secs(120);

#[derive(Default)]
pub struct ReminderState {
    sent: Mutex<HashSet<String>>,
    pending_click: Mutex<Option<PendingClick>>,
}

struct PendingClick {
    task_id: i64,
    project_id: i64,
    shown_at: Instant,
}

#[derive(Debug, Clone)]
struct DueReminder {
    id: i64,
    project_id: i64,
    title: String,
    remind_at: String,
}

#[derive(Clone, Serialize)]
struct ReminderClickedPayload {
    task_id: i64,
    project_id: i64,
}

fn sent_key(id: i64, remind_at: &str) -> String {
    format!("{id}:{remind_at}")
}

fn horizon_iso() -> String {
    (Utc::now() + chrono::Duration::hours(24)).to_rfc3339()
}

fn parse_iso(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
}

fn query_due_reminders(conn: &rusqlite::Connection) -> Result<Vec<DueReminder>, String> {
    let horizon = horizon_iso();
    let mut stmt = conn
        .prepare(
            "SELECT id, project_id, title, remind_at FROM tasks
             WHERE remind_at IS NOT NULL
               AND status = 'open'
               AND remind_at <= ?1
             ORDER BY remind_at ASC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map(params![horizon], |row| {
            Ok(DueReminder {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                remind_at: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(rows)
}

fn send_notification<R: Runtime>(app: &AppHandle<R>, reminder: &DueReminder) -> Result<(), String> {
    let body = reminder
        .title
        .chars()
        .take(200)
        .collect::<String>();

    app.notification()
        .builder()
        .title("Task reminder")
        .body(body)
        .auto_cancel()
        .show()
        .map_err(|e| e.to_string())?;

    if let Some(state) = app.try_state::<ReminderState>() {
        if let Ok(mut pending) = state.pending_click.lock() {
            *pending = Some(PendingClick {
                task_id: reminder.id,
                project_id: reminder.project_id,
                shown_at: Instant::now(),
            });
        }
    }

    Ok(())
}

fn check_reminders<R: Runtime>(app: &AppHandle<R>) -> Result<(), String> {
    let db = app.state::<DbState>();
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let reminders = query_due_reminders(&conn)?;
    drop(conn);

    let now = Utc::now();
    let state = app.state::<ReminderState>();
    let mut sent = state.sent.lock().map_err(|e| e.to_string())?;

    for reminder in reminders {
        let Some(remind_at) = parse_iso(&reminder.remind_at) else {
            continue;
        };

        if remind_at > now {
            continue;
        }

        let key = sent_key(reminder.id, &reminder.remind_at);
        if sent.contains(&key) {
            continue;
        }

        if send_notification(app, &reminder).is_ok() {
            sent.insert(key);
        }
    }

    Ok(())
}

pub fn handle_window_focus<R: Runtime>(app: &AppHandle<R>) {
    let state = match app.try_state::<ReminderState>() {
        Some(state) => state,
        None => return,
    };

    let pending = match state.pending_click.lock() {
        Ok(mut guard) => guard.take(),
        Err(_) => return,
    };

    let Some(pending) = pending else {
        return;
    };

    if pending.shown_at.elapsed() > CLICK_WINDOW {
        return;
    }

    let _ = app.emit(
        "reminder-clicked",
        ReminderClickedPayload {
            task_id: pending.task_id,
            project_id: pending.project_id,
        },
    );

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn setup_focus_handler<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let app_handle = app.clone();
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Focused(true) = event {
            handle_window_focus(&app_handle);
        }
    });
}

pub fn start_scheduler<R: Runtime>(app: AppHandle<R>) {
    if let Err(e) = check_reminders(&app) {
        eprintln!("initial reminder check failed: {e}");
    }

    thread::spawn(move || loop {
        thread::sleep(Duration::from_secs(CHECK_INTERVAL_SECS));
        if let Err(e) = check_reminders(&app) {
            eprintln!("reminder check failed: {e}");
        }
    });
}

pub fn clear_sent_for_task<R: Runtime>(app: &AppHandle<R>, task_id: i64) {
    let Some(state) = app.try_state::<ReminderState>() else {
        return;
    };

    let prefix = format!("{task_id}:");
    if let Ok(mut sent) = state.sent.lock() {
        sent.retain(|key| !key.starts_with(&prefix));
    };
}

pub fn init<R: Runtime>(app: &AppHandle<R>) {
    app.manage(ReminderState::default());
    setup_focus_handler(app);
    start_scheduler(app.clone());
}
