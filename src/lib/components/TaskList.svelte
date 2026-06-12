<script lang="ts">
  import { app } from '$lib/stores/app.svelte';
  import type { Task } from '$lib/types';
  import { formatDate, formatDateTime } from '$lib/utils/dates';
  import TaskEditor from './TaskEditor.svelte';
  import TaskForm from './TaskForm.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';

  let editingTask = $state<Task | null>(null);
  let editorOpen = $state(false);
  let confirmOpen = $state(false);
  let confirmMessage = $state('');
  let pendingDelete = $state<Task | null>(null);

  const PRIORITY_LABELS: Record<number, string> = {
    0: '',
    1: 'High',
    2: 'Urgent',
  };

  function openEditor(task: Task) {
    editingTask = task;
    editorOpen = true;
  }

  function closeEditor() {
    editorOpen = false;
    editingTask = null;
  }

  function handleDelete(task: Task) {
    pendingDelete = task;
    confirmMessage = `Delete "${task.title}"?`;
    confirmOpen = true;
  }

  async function confirmDelete() {
    if (pendingDelete) {
      await app.deleteTask(pendingDelete.id);
    }
    confirmOpen = false;
    pendingDelete = null;
  }

  function cancelDelete() {
    confirmOpen = false;
    pendingDelete = null;
  }

  let descriptionDraft = $state('');
  let descriptionSaving = $state(false);
  let descriptionDirty = $state(false);

  $effect(() => {
    const project = app.selectedProject;
    if (project) {
      descriptionDraft = project.description ?? '';
      descriptionDirty = false;
    }
  });

  async function saveDescription() {
    const project = app.selectedProject;
    if (!project || !descriptionDirty) return;

    const trimmed = descriptionDraft.trim();
    if (trimmed === (project.description ?? '')) {
      descriptionDirty = false;
      return;
    }

    descriptionSaving = true;
    try {
      await app.updateProject({ id: project.id, description: trimmed });
      descriptionDirty = false;
    } finally {
      descriptionSaving = false;
    }
  }

  function onDescriptionInput() {
    descriptionDirty = true;
  }
</script>

<section class="task-panel">
  {#if app.selectedProject}
    <header class="task-header">
      <div class="project-info">
        <span class="color-dot" style:background={app.selectedProject.color}></span>
        <div class="project-text">
          <h1>{app.selectedProject.name}</h1>
          <label class="description-field">
            <span class="sr-only">Project description</span>
            <textarea
              class="project-description"
              bind:value={descriptionDraft}
              oninput={onDescriptionInput}
              onblur={saveDescription}
              placeholder="Add project description…"
              rows="2"
              disabled={descriptionSaving}
            ></textarea>
          </label>
        </div>
      </div>

      <div class="filters" role="tablist" aria-label="Task filter">
        {#each [
          { key: 'open' as const, label: 'Open' },
          { key: 'done' as const, label: 'Done' },
          { key: 'all' as const, label: 'All' },
        ] as filter}
          <button
            type="button"
            role="tab"
            class="filter-btn"
            class:active={app.taskFilter === filter.key}
            aria-selected={app.taskFilter === filter.key}
            onclick={() => app.setTaskFilter(filter.key)}
          >
            {filter.label}
          </button>
        {/each}
      </div>
    </header>

    <div class="task-scroll">
      {#if app.loading && app.visibleTasks.length === 0}
        <p class="empty">Loading…</p>
      {:else if app.visibleTasks.length === 0}
        <p class="empty">
          {app.taskFilter === 'open' ? 'No open tasks' : app.taskFilter === 'done' ? 'No completed tasks' : 'No tasks yet'}
        </p>
      {:else}
        <ul class="task-list">
          {#each app.visibleTasks as task (task.id)}
            <li
              class="task-item"
              class:done={task.status === 'done'}
              class:highlighted={app.highlightedTaskId === task.id}
            >
              <button
                type="button"
                class="checkbox"
                class:checked={task.status === 'done'}
                aria-label={task.status === 'done' ? 'Mark incomplete' : 'Mark complete'}
                onclick={() => app.toggleTaskComplete(task)}
              >
                {#if task.status === 'done'}
                  <svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
                    <path fill="currentColor" d="M13.5 2.5l-8 8-3.5-3.5 1-1 2.5 2.5 7-7z"/>
                  </svg>
                {/if}
              </button>

              <button type="button" class="task-body" onclick={() => openEditor(task)}>
                <span class="task-title">{task.title}</span>
                {#if task.notes}
                  <span class="task-notes">{task.notes}</span>
                {/if}
                <span class="task-meta">
                  {#if task.priority > 0}
                    <span class="priority" class:urgent={task.priority === 2}>
                      {PRIORITY_LABELS[task.priority]}
                    </span>
                  {/if}
                  {#if task.due_at}
                    <span class="due">Due {formatDate(task.due_at)}</span>
                  {/if}
                  {#if task.remind_at}
                    <span class="remind">Remind {formatDateTime(task.remind_at)}</span>
                    <span class="snooze-inline">
                      <button type="button" class="snooze-chip" onclick={(e) => { e.stopPropagation(); app.snoozeTask(task.id, 15); }}>Snooze 15m</button>
                      <button type="button" class="snooze-chip" onclick={(e) => { e.stopPropagation(); app.snoozeTask(task.id, 60); }}>1h</button>
                    </span>
                  {/if}
                </span>
              </button>

              <div class="task-actions">
                <button
                  type="button"
                  class="icon-btn"
                  aria-label="Edit task"
                  onclick={() => openEditor(task)}
                >
                  <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
                    <path fill="currentColor" d="M11.5 1.5l3 3L5 14H2v-3L11.5 1.5zm1 2.3L12.8 4 11 2.2l.5-.5z"/>
                  </svg>
                </button>
                <button
                  type="button"
                  class="icon-btn danger"
                  aria-label="Delete task"
                  onclick={() => handleDelete(task)}
                >
                  <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
                    <path fill="currentColor" d="M5 2V1h6v1h4v1H1V2h4zm1 3h1v8H6V5zm3 0h1v8H9V5zM3 5h1v9a1 1 0 001 1h7a1 1 0 001-1V5h1v9a2 2 0 01-2 2H5a2 2 0 01-2-2V5z"/>
                  </svg>
                </button>
              </div>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <TaskForm />
  {:else}
    <div class="no-project">
      <p>Select or create a project to get started</p>
    </div>
  {/if}
</section>

<TaskEditor open={editorOpen} task={editingTask} onclose={closeEditor} />

<ConfirmDialog
  open={confirmOpen}
  message={confirmMessage}
  onconfirm={confirmDelete}
  oncancel={cancelDelete}
/>

<style>
  .task-panel {
    display: flex;
    flex-direction: column;
    height: 100%;
    min-width: 0;
  }

  .task-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.85rem 1rem;
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
    min-height: var(--header-height);
  }

  .project-info {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    min-width: 0;
  }

  .project-text {
    min-width: 0;
    flex: 1;
  }

  .description-field {
    display: block;
    margin-top: 0.35rem;
  }

  .project-description {
    width: 100%;
    margin: 0;
    padding: 0.35rem 0.5rem;
    font-size: 0.78rem;
    line-height: 1.4;
    color: var(--text-muted);
    background: transparent;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    resize: vertical;
    min-height: 2.4rem;
    transition: border-color 0.15s, background 0.15s;
  }

  .project-description:hover:not(:disabled) {
    border-color: var(--border);
    background: var(--bg-hover);
  }

  .project-description:focus {
    color: var(--text);
    border-color: var(--accent);
    background: var(--bg);
  }

  .project-description:disabled {
    opacity: 0.6;
  }

  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }

  .color-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  h1 {
    margin: 0;
    font-size: 1rem;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .filters {
    display: flex;
    gap: 2px;
    background: var(--bg);
    border-radius: var(--radius-sm);
    padding: 2px;
    flex-shrink: 0;
  }

  .filter-btn {
    padding: 0.3rem 0.65rem;
    border-radius: 4px;
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .filter-btn:hover {
    color: var(--text);
  }

  .filter-btn.active {
    background: var(--bg-hover);
    color: var(--text);
  }

  .task-scroll {
    flex: 1;
    overflow-y: auto;
    min-height: 0;
  }

  .empty,
  .no-project {
    padding: 2rem 1rem;
    text-align: center;
    color: var(--text-muted);
  }

  .no-project {
    display: flex;
    align-items: center;
    justify-content: center;
    height: 100%;
  }

  .task-list {
    list-style: none;
    margin: 0;
    padding: 0.5rem 0;
  }

  .task-item {
    display: flex;
    align-items: flex-start;
    gap: 0.6rem;
    padding: 0.6rem 1rem;
    border-bottom: 1px solid transparent;
  }

  .task-item:hover {
    background: var(--bg-hover);
  }

  .task-item.highlighted {
    background: rgba(99, 102, 241, 0.12);
    outline: 1px solid var(--accent);
    outline-offset: -1px;
  }

  .task-item.done .task-title {
    text-decoration: line-through;
    color: var(--text-muted);
  }

  .checkbox {
    width: 20px;
    height: 20px;
    border: 2px solid var(--border);
    border-radius: 4px;
    flex-shrink: 0;
    margin-top: 1px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #fff;
  }

  .checkbox:hover {
    border-color: var(--accent);
  }

  .checkbox.checked {
    background: var(--accent);
    border-color: var(--accent);
  }

  .task-body {
    flex: 1;
    min-width: 0;
    text-align: left;
    padding: 0;
  }

  .task-title {
    display: block;
    font-weight: 500;
    word-break: break-word;
  }

  .task-notes {
    display: block;
    font-size: 0.8rem;
    color: var(--text-muted);
    margin-top: 0.15rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .task-meta {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    margin-top: 0.25rem;
    font-size: 0.75rem;
    color: var(--text-faint);
  }

  .priority {
    color: #f59e0b;
    font-weight: 500;
  }

  .priority.urgent {
    color: var(--danger);
  }

  .snooze-inline {
    display: inline-flex;
    gap: 0.25rem;
  }

  .snooze-chip {
    padding: 0.1rem 0.4rem;
    border-radius: 3px;
    font-size: 0.7rem;
    color: var(--text-faint);
    border: 1px solid var(--border);
  }

  .snooze-chip:hover {
    color: var(--text);
    background: var(--bg);
  }

  .task-actions {
    display: flex;
    gap: 0.15rem;
    opacity: 0;
    flex-shrink: 0;
  }

  .task-item:hover .task-actions,
  .task-item:focus-within .task-actions {
    opacity: 1;
  }

  .icon-btn {
    padding: 0.35rem;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
  }

  .icon-btn:hover {
    background: var(--bg);
    color: var(--text);
  }

  .icon-btn.danger:hover {
    color: var(--danger);
  }

  @media (max-width: 640px) {
    .task-actions {
      opacity: 1;
    }

    .task-header {
      flex-direction: column;
      align-items: flex-start;
      gap: 0.5rem;
    }
  }
</style>
