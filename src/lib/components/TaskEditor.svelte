<script lang="ts">
  import { app } from '$lib/stores/app.svelte';
  import type { Task } from '$lib/types';
  import { fromDatetimeLocal, toDatetimeLocal } from '$lib/utils/dates';

  interface Props {
    open: boolean;
    task: Task | null;
    onclose: () => void;
  }

  let { open = false, task = null, onclose }: Props = $props();

  let title = $state('');
  let notes = $state('');
  let priority = $state(0);
  let dueAt = $state('');
  let remindAt = $state('');
  let saving = $state(false);

  const PRIORITIES = [
    { value: 0, label: 'Normal' },
    { value: 1, label: 'High' },
    { value: 2, label: 'Urgent' },
  ];

  $effect(() => {
    if (open && task) {
      title = task.title;
      notes = task.notes ?? '';
      priority = task.priority;
      dueAt = toDatetimeLocal(task.due_at);
      remindAt = toDatetimeLocal(task.remind_at);
    }
  });

  async function snooze(minutes: number) {
    if (!task) return;
    saving = true;
    try {
      const updated = await app.snoozeTask(task.id, minutes);
      if (updated) {
        remindAt = toDatetimeLocal(updated.remind_at);
      }
    } finally {
      saving = false;
    }
  }

  async function snoozeTomorrow() {
    if (!task?.remind_at) return;
    const target = new Date();
    target.setDate(target.getDate() + 1);
    target.setHours(9, 0, 0, 0);
    const current = new Date(task.remind_at);
    const base = current > new Date() ? current : new Date();
    const minutes = Math.max(1, Math.ceil((target.getTime() - base.getTime()) / 60000));
    await snooze(minutes);
  }

  async function submit(e: Event) {
    e.preventDefault();
    if (!task) return;
    const trimmed = title.trim();
    if (!trimmed) return;

    saving = true;
    try {
      await app.updateTask({
        id: task.id,
        title: trimmed,
        notes: notes.trim() || undefined,
        priority,
        due_at: fromDatetimeLocal(dueAt),
        remind_at: fromDatetimeLocal(remindAt),
      });
      onclose();
    } finally {
      saving = false;
    }
  }

  function handleBackdrop(e: MouseEvent) {
    if (e.target === e.currentTarget) onclose();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') onclose();
  }
</script>

<svelte:window onkeydown={open ? handleKeydown : undefined} />

{#if open && task}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="overlay" onclick={handleBackdrop} role="presentation">
    <div class="panel" role="dialog" aria-labelledby="task-editor-title">
      <header class="panel-header">
        <h2 id="task-editor-title">Edit task</h2>
        <button type="button" class="close-btn" onclick={onclose} aria-label="Close">×</button>
      </header>

      <form onsubmit={submit}>
        <label class="field">
          <span>Title</span>
          <input type="text" bind:value={title} required />
        </label>

        <label class="field">
          <span>Notes</span>
          <textarea bind:value={notes} rows="4" placeholder="Optional notes…"></textarea>
        </label>

        <label class="field">
          <span>Priority</span>
          <select bind:value={priority}>
            {#each PRIORITIES as p}
              <option value={p.value}>{p.label}</option>
            {/each}
          </select>
        </label>

        <div class="row">
          <label class="field">
            <span>Due</span>
            <input type="datetime-local" bind:value={dueAt} />
          </label>
          <label class="field">
            <span>Remind</span>
            <input type="datetime-local" bind:value={remindAt} />
          </label>
        </div>

        {#if task.remind_at}
          <div class="snooze">
            <span class="snooze-label">Snooze</span>
            <div class="snooze-btns">
              <button type="button" class="btn-snooze" disabled={saving} onclick={() => snooze(15)}>15m</button>
              <button type="button" class="btn-snooze" disabled={saving} onclick={() => snooze(60)}>1h</button>
              <button type="button" class="btn-snooze" disabled={saving} onclick={snoozeTomorrow}>Tomorrow</button>
            </div>
          </div>
        {/if}

        <div class="actions">
          <button type="button" class="btn-ghost" onclick={onclose}>Cancel</button>
          <button type="submit" class="btn-primary" disabled={saving || !title.trim()}>
            {saving ? 'Saving…' : 'Save'}
          </button>
        </div>
      </form>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 200;
    padding: 1rem;
  }

  .panel {
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    width: 100%;
    max-width: 480px;
    max-height: 90vh;
    overflow-y: auto;
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 1rem 1.25rem 0;
  }

  h2 {
    margin: 0;
    font-size: 1.1rem;
    font-weight: 600;
  }

  .close-btn {
    font-size: 1.5rem;
    line-height: 1;
    color: var(--text-muted);
    padding: 0.25rem;
    border-radius: var(--radius-sm);
  }

  .close-btn:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  form {
    padding: 1rem 1.25rem 1.25rem;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    margin-bottom: 0.85rem;
  }

  .field span {
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .field input,
  .field textarea,
  .field select {
    width: 100%;
  }

  .field textarea {
    resize: vertical;
    min-height: 80px;
  }

  .row {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.75rem;
  }

  @media (max-width: 480px) {
    .row {
      grid-template-columns: 1fr;
    }
  }

  .snooze {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 0.85rem;
    flex-wrap: wrap;
  }

  .snooze-label {
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .snooze-btns {
    display: flex;
    gap: 0.35rem;
    flex-wrap: wrap;
  }

  .btn-snooze {
    padding: 0.3rem 0.6rem;
    border-radius: var(--radius-sm);
    font-size: 0.8rem;
    color: var(--text-muted);
    border: 1px solid var(--border);
  }

  .btn-snooze:hover:not(:disabled) {
    background: var(--bg-hover);
    color: var(--text);
  }

  .btn-snooze:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
    margin-top: 0.5rem;
  }

  .btn-ghost {
    padding: 0.45rem 0.85rem;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
  }

  .btn-ghost:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .btn-primary {
    padding: 0.45rem 1rem;
    border-radius: var(--radius-sm);
    background: var(--accent);
    color: #fff;
    font-weight: 500;
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .btn-primary:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
