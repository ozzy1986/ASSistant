import * as api from '../api';
import { waitForBackend } from '../backend';
import type {
  CreateProjectInput,
  CreateTaskInput,
  Project,
  Task,
  TaskStatus,
  UpdateProjectInput,
  UpdateTaskInput,
} from '../types';

class AppStore {
  projects = $state<Project[]>([]);
  tasks = $state<Task[]>([]);
  selectedProjectId = $state<number | null>(null);
  loading = $state(false);
  error = $state<string | null>(null);
  showArchivedProjects = $state(false);
  taskFilter = $state<TaskStatus | 'all'>('open');
  highlightedTaskId = $state<number | null>(null);

  selectedProject = $derived(
    this.projects.find((p) => p.id === this.selectedProjectId) ?? null,
  );

  activeProjects = $derived(
    this.projects.filter((p) => !p.archived),
  );

  visibleTasks = $derived(
    this.taskFilter === 'all'
      ? this.tasks
      : this.tasks.filter((t) => t.status === this.taskFilter),
  );

  openTaskCount = $derived(
    this.tasks.filter((t) => t.status === 'open').length,
  );

  private async run<T>(fn: () => Promise<T>): Promise<T | undefined> {
    this.loading = true;
    this.error = null;
    try {
      return await fn();
    } catch (e) {
      this.error = e instanceof Error ? e.message : String(e);
      return undefined;
    } finally {
      this.loading = false;
    }
  }

  async init() {
    await waitForBackend();
    await this.loadProjects();
    if (this.activeProjects.length > 0 && this.selectedProjectId === null) {
      await this.selectProject(this.activeProjects[0].id);
    }
  }

  async loadProjects() {
    const result = await this.run(() =>
      api.listProjects(this.showArchivedProjects),
    );
    if (result) {
      this.projects = result;
      if (
        this.selectedProjectId !== null &&
        !result.some((p) => p.id === this.selectedProjectId)
      ) {
        this.selectedProjectId = this.activeProjects[0]?.id ?? null;
      }
    }
  }

  async selectProject(id: number) {
    this.selectedProjectId = id;
    this.taskFilter = 'open';
    await this.loadTasks();
  }

  async loadTasks(status?: TaskStatus) {
    if (this.selectedProjectId === null) {
      this.tasks = [];
      return;
    }
    const filter = status ?? (this.taskFilter === 'all' ? undefined : this.taskFilter);
    const result = await this.run(() =>
      api.listTasks(this.selectedProjectId!, filter),
    );
    if (result) {
      this.tasks = result;
    }
  }

  async setTaskFilter(filter: TaskStatus | 'all') {
    this.taskFilter = filter;
    await this.loadTasks();
  }

  async toggleArchivedProjects(show: boolean) {
    this.showArchivedProjects = show;
    await this.loadProjects();
  }

  async createProject(input: CreateProjectInput) {
    const result = await this.run(() => api.createProject(input));
    if (result) {
      await this.loadProjects();
      await this.selectProject(result.id);
      return result;
    }
  }

  async updateProject(input: UpdateProjectInput) {
    const result = await this.run(() => api.updateProject(input));
    if (result) {
      await this.loadProjects();
      return result;
    }
  }

  async archiveProject(id: number) {
    return this.updateProject({ id, archived: true });
  }

  async unarchiveProject(id: number) {
    return this.updateProject({ id, archived: false });
  }

  async deleteProject(id: number) {
    const ok = await this.run(() => api.deleteProject(id));
    if (ok !== undefined) {
      if (this.selectedProjectId === id) {
        this.selectedProjectId = null;
        this.tasks = [];
      }
      await this.loadProjects();
      if (this.selectedProjectId === null && this.activeProjects.length > 0) {
        await this.selectProject(this.activeProjects[0].id);
      }
    }
  }

  async createTask(input: CreateTaskInput) {
    const result = await this.run(() => api.createTask(input));
    if (result) {
      await this.loadTasks();
      return result;
    }
  }

  async updateTask(input: UpdateTaskInput) {
    const result = await this.run(() => api.updateTask(input));
    if (result) {
      await this.loadTasks();
      return result;
    }
  }

  async toggleTaskComplete(task: Task) {
    if (task.status === 'done') {
      await this.run(() => api.reopenTask(task.id));
    } else {
      await this.run(() => api.completeTask(task.id));
    }
    await this.loadTasks();
  }

  async deleteTask(id: number) {
    const ok = await this.run(() => api.deleteTask(id));
    if (ok !== undefined) {
      await this.loadTasks();
    }
  }

  async moveTask(id: number, project_id: number) {
    const result = await this.run(() => api.moveTask(id, project_id));
    if (result) {
      await this.loadTasks();
      return result;
    }
  }

  async snoozeTask(id: number, minutes: number) {
    const result = await this.run(() => api.snoozeTask(id, minutes));
    if (result) {
      await this.loadTasks();
      return result;
    }
  }

  async focusTaskFromReminder(taskId: number, projectId: number) {
    if (this.selectedProjectId !== projectId) {
      await this.selectProject(projectId);
    } else {
      await this.loadTasks();
    }
    this.highlightedTaskId = taskId;
    setTimeout(() => {
      if (this.highlightedTaskId === taskId) {
        this.highlightedTaskId = null;
      }
    }, 4000);
  }

  clearError() {
    this.error = null;
  }
}

export const app = new AppStore();
