/**
 * API contract between Rust backend and Svelte frontend.
 * Both subagents MUST follow this exactly.
 */

export type TaskStatus = 'open' | 'done' | 'archived';

export interface Project {
  id: number;
  name: string;
  description: string | null;
  color: string;
  sort_order: number;
  archived: boolean;
  created_at: string;
}

export interface Task {
  id: number;
  project_id: number;
  title: string;
  notes: string | null;
  status: TaskStatus;
  priority: number;
  due_at: string | null;
  remind_at: string | null;
  sort_order: number;
  created_at: string;
  updated_at: string;
  completed_at: string | null;
}

export interface CreateProjectInput {
  name: string;
  color?: string;
  description?: string;
}

export interface UpdateProjectInput {
  id: number;
  name?: string;
  color?: string;
  archived?: boolean;
  sort_order?: number;
  /** Blank string clears the description; undefined keeps it. */
  description?: string;
}

export interface CreateTaskInput {
  project_id: number;
  title: string;
  notes?: string;
  priority?: number;
  due_at?: string;
  remind_at?: string;
}

export interface UpdateTaskInput {
  id: number;
  title?: string;
  notes?: string;
  status?: TaskStatus;
  priority?: number;
  due_at?: string | null;
  remind_at?: string | null;
  sort_order?: number;
  project_id?: number;
}

/** Tauri command names — must match Rust #[tauri::command] fn names */
export const COMMANDS = {
  listProjects: 'list_projects',
  createProject: 'create_project',
  updateProject: 'update_project',
  deleteProject: 'delete_project',
  listTasks: 'list_tasks',
  createTask: 'create_task',
  updateTask: 'update_task',
  completeTask: 'complete_task',
  reopenTask: 'reopen_task',
  deleteTask: 'delete_task',
  moveTask: 'move_task',
  snoozeTask: 'snooze_task',
  setAutostart: 'set_autostart',
  isAutostartEnabled: 'is_autostart_enabled',
} as const;
