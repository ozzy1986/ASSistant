import { invoke } from '@tauri-apps/api/core';
import {
  COMMANDS,
  type CreateProjectInput,
  type CreateTaskInput,
  type Project,
  type Task,
  type TaskStatus,
  type UpdateProjectInput,
  type UpdateTaskInput,
} from './types';

export function listProjects(include_archived = false): Promise<Project[]> {
  return invoke(COMMANDS.listProjects, { include_archived });
}

export function createProject(input: CreateProjectInput): Promise<Project> {
  return invoke(COMMANDS.createProject, {
    name: input.name,
    color: input.color ?? null,
    description: input.description ?? null,
  });
}

export function updateProject(input: UpdateProjectInput): Promise<Project> {
  return invoke(COMMANDS.updateProject, {
    id: input.id,
    name: input.name ?? null,
    color: input.color ?? null,
    archived: input.archived ?? null,
    sort_order: input.sort_order ?? null,
    description: input.description ?? null,
  });
}

export function deleteProject(id: number): Promise<void> {
  return invoke(COMMANDS.deleteProject, { id });
}

export function listTasks(
  project_id: number,
  status?: TaskStatus,
): Promise<Task[]> {
  return invoke(COMMANDS.listTasks, {
    project_id,
    status: status ?? null,
  });
}

export function createTask(input: CreateTaskInput): Promise<Task> {
  return invoke(COMMANDS.createTask, {
    project_id: input.project_id,
    title: input.title,
    notes: input.notes ?? null,
    priority: input.priority ?? null,
    due_at: input.due_at ?? null,
    remind_at: input.remind_at ?? null,
  });
}

export function updateTask(input: UpdateTaskInput): Promise<Task> {
  return invoke(COMMANDS.updateTask, {
    id: input.id,
    title: input.title ?? null,
    notes: input.notes ?? null,
    status: input.status ?? null,
    priority: input.priority ?? null,
    due_at: input.due_at === undefined ? null : input.due_at,
    remind_at: input.remind_at === undefined ? null : input.remind_at,
    sort_order: input.sort_order ?? null,
    project_id: input.project_id ?? null,
  });
}

export function completeTask(id: number): Promise<Task> {
  return invoke(COMMANDS.completeTask, { id });
}

export function reopenTask(id: number): Promise<Task> {
  return invoke(COMMANDS.reopenTask, { id });
}

export function deleteTask(id: number): Promise<void> {
  return invoke(COMMANDS.deleteTask, { id });
}

export function moveTask(id: number, project_id: number): Promise<Task> {
  return invoke(COMMANDS.moveTask, { id, project_id });
}

export function snoozeTask(id: number, minutes: number): Promise<Task> {
  return invoke(COMMANDS.snoozeTask, { id, minutes });
}

export function setAutostart(enabled: boolean): Promise<void> {
  return invoke(COMMANDS.setAutostart, { enabled });
}

export function isAutostartEnabled(): Promise<boolean> {
  return invoke(COMMANDS.isAutostartEnabled);
}
