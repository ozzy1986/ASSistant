<script lang="ts">
  import { app } from '$lib/stores/app.svelte';

  let title = $state('');
  let submitting = $state(false);

  async function submit(e: Event) {
    e.preventDefault();
    const trimmed = title.trim();
    if (!trimmed || app.selectedProjectId === null) return;

    submitting = true;
    try {
      await app.createTask({
        project_id: app.selectedProjectId,
        title: trimmed,
      });
      title = '';
    } finally {
      submitting = false;
    }
  }
</script>

<form class="task-form" onsubmit={submit}>
  <input
    type="text"
    bind:value={title}
    placeholder="Add a task…"
    disabled={app.selectedProjectId === null || submitting}
    aria-label="New task title"
  />
  <button
    type="submit"
    class="add-btn"
    disabled={!title.trim() || app.selectedProjectId === null || submitting}
    aria-label="Add task"
  >
    +
  </button>
</form>

<style>
  .task-form {
    display: flex;
    gap: 0.5rem;
    padding: 0.75rem 1rem;
    border-top: 1px solid var(--border);
    background: var(--bg-elevated);
  }

  .task-form input {
    flex: 1;
    border: 1px dashed var(--border);
    background: transparent;
  }

  .task-form input:focus {
    border-style: solid;
  }

  .add-btn {
    width: 36px;
    height: 36px;
    border-radius: var(--radius-sm);
    background: var(--accent);
    color: #fff;
    font-size: 1.25rem;
    line-height: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .add-btn:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .add-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }
</style>
