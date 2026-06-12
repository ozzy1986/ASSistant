use tauri::{AppHandle, State};
use tauri_plugin_autostart::ManagerExt;

use crate::db::DbState;
use crate::models::{Project, Task};
use crate::reminders;
use crate::services::{ProjectsService, TasksService};

#[tauri::command(rename_all = "snake_case")]
pub fn list_projects(
    state: State<'_, DbState>,
    include_archived: bool,
) -> Result<Vec<Project>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    ProjectsService::list(&conn, include_archived).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn create_project(
    state: State<'_, DbState>,
    name: String,
    color: Option<String>,
    description: Option<String>,
) -> Result<Project, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    ProjectsService::create(&conn, name, color, description).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn update_project(
    state: State<'_, DbState>,
    id: i64,
    name: Option<String>,
    color: Option<String>,
    archived: Option<bool>,
    sort_order: Option<i32>,
    description: Option<String>,
) -> Result<Project, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    ProjectsService::update(&conn, id, name, color, archived, sort_order, description)
        .map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_project(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    ProjectsService::delete(&conn, id).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_tasks(
    state: State<'_, DbState>,
    project_id: i64,
    status: Option<String>,
) -> Result<Vec<Task>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    TasksService::list(&conn, project_id, status).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn create_task(
    state: State<'_, DbState>,
    project_id: i64,
    title: String,
    notes: Option<String>,
    priority: Option<i32>,
    due_at: Option<String>,
    remind_at: Option<String>,
) -> Result<Task, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    TasksService::create(&conn, project_id, title, notes, priority, due_at, remind_at)
        .map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn update_task(
    app: AppHandle,
    state: State<'_, DbState>,
    id: i64,
    title: Option<String>,
    notes: Option<Option<String>>,
    status: Option<String>,
    priority: Option<i32>,
    due_at: Option<Option<String>>,
    remind_at: Option<Option<String>>,
    sort_order: Option<i32>,
    project_id: Option<i64>,
) -> Result<Task, String> {
    let remind_at_changed = remind_at.is_some();
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let task = TasksService::update(
        &conn,
        id,
        title,
        notes,
        status,
        priority,
        due_at,
        remind_at,
        sort_order,
        project_id,
    )
    .map_err(|e| e.to_string())?;
    if remind_at_changed {
        reminders::clear_sent_for_task(&app, id);
    }
    Ok(task)
}

#[tauri::command(rename_all = "snake_case")]
pub fn complete_task(state: State<'_, DbState>, id: i64) -> Result<Task, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    TasksService::complete(&conn, id).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn reopen_task(state: State<'_, DbState>, id: i64) -> Result<Task, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    TasksService::reopen(&conn, id).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_task(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    TasksService::delete(&conn, id).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn move_task(
    state: State<'_, DbState>,
    id: i64,
    project_id: i64,
) -> Result<Task, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    TasksService::move_to_project(&conn, id, project_id).map_err(Into::into)
}

#[tauri::command(rename_all = "snake_case")]
pub fn snooze_task(
    app: AppHandle,
    state: State<'_, DbState>,
    id: i64,
    minutes: i32,
) -> Result<Task, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let task = TasksService::snooze(&conn, id, minutes).map_err(|e| e.to_string())?;
    reminders::clear_sent_for_task(&app, id);
    Ok(task)
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let autostart = app.autolaunch();
    if enabled {
        autostart.enable().map_err(|e| e.to_string())?;
    } else {
        autostart.disable().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
pub fn is_autostart_enabled(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}
