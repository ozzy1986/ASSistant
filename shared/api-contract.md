# API Contract (Rust ↔ Svelte)

## IPC argument naming

All Rust commands use `#[tauri::command(rename_all = "snake_case")]`.
The frontend MUST send argument keys in `snake_case` (e.g. `project_id`, `include_archived`),
matching the Rust parameter names exactly.

## Types

### Project
- `id: i64`
- `name: String`
- `description: Option<String>` (blank string on write clears it)
- `color: String` (hex, default `#6366f1`)
- `sort_order: i32`
- `archived: bool`
- `created_at: String` (ISO 8601 UTC)

### Task
- `id: i64`
- `project_id: i64`
- `title: String`
- `notes: Option<String>`
- `status: String` — `"open"` | `"done"` | `"archived"`
- `priority: i32` (0=normal, 1=high, 2=urgent)
- `due_at: Option<String>`
- `remind_at: Option<String>`
- `sort_order: i32`
- `created_at: String`
- `updated_at: String`
- `completed_at: Option<String>`

## Commands

| Command | Args | Returns |
|---------|------|---------|
| `list_projects` | `include_archived: bool` | `Vec<Project>` |
| `create_project` | `name: String`, `color: Option<String>`, `description: Option<String>` | `Project` |
| `update_project` | `id: i64`, `name: Option<String>`, `color: Option<String>`, `archived: Option<bool>`, `sort_order: Option<i32>`, `description: Option<String>` | `Project` |
| `delete_project` | `id: i64` | `()` |
| `list_tasks` | `project_id: i64`, `status: Option<String>` | `Vec<Task>` |
| `create_task` | `project_id: i64`, `title: String`, `notes: Option<String>`, `priority: Option<i32>`, `due_at: Option<String>`, `remind_at: Option<String>` | `Task` |
| `update_task` | `id: i64`, optional fields | `Task` |
| `complete_task` | `id: i64` | `Task` |
| `reopen_task` | `id: i64` | `Task` |
| `delete_task` | `id: i64` | `()` |
| `move_task` | `id: i64`, `project_id: i64` | `Task` |
| `snooze_task` | `id: i64`, `minutes: i32` | `Task` |

## SQLite schema

```sql
CREATE TABLE projects (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  name TEXT NOT NULL,
  color TEXT NOT NULL DEFAULT '#6366f1',
  sort_order INTEGER NOT NULL DEFAULT 0,
  archived INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL
);

CREATE TABLE tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  title TEXT NOT NULL,
  notes TEXT,
  status TEXT NOT NULL DEFAULT 'open',
  priority INTEGER NOT NULL DEFAULT 0,
  due_at TEXT,
  remind_at TEXT,
  sort_order INTEGER NOT NULL DEFAULT 0,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  completed_at TEXT
);

CREATE INDEX idx_tasks_project ON tasks(project_id);
CREATE INDEX idx_tasks_status ON tasks(status);
CREATE INDEX idx_tasks_remind ON tasks(remind_at);
```

## Rust module layout

```
src-tauri/src/
  lib.rs          — plugin init + invoke_handler
  db/mod.rs       — connection + migrations
  models/mod.rs   — Project, Task structs
  services/mod.rs — business logic
  commands/mod.rs — #[tauri::command] wrappers
  reminders/mod.rs — due reminder scheduler + native notifications
  integrations/mod.rs — Integrations trait stub
  secrets/mod.rs  — keyring wrapper stub
```

## Frontend layout

```
src/
  lib/types.ts       — re-export from shared/api-contract.ts
  lib/api.ts         — invoke wrappers
  lib/stores/app.ts  — Svelte 5 runes store
  lib/components/    — ProjectSidebar, TaskList, TaskForm, etc.
  routes/+page.svelte — main app shell
```
