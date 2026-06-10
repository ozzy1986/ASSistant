<script lang="ts">
  import { app } from '$lib/stores/app.svelte';
  import type { Project } from '$lib/types';

  interface Props {
    open: boolean;
    project?: Project | null;
    onclose: () => void;
  }

  let { open = false, project = null, onclose }: Props = $props();

  const DEFAULT_COLOR = '#6366f1';
  const PRESET_COLORS = [
    '#6366f1',
    '#8b5cf6',
    '#ec4899',
    '#ef4444',
    '#f97316',
    '#eab308',
    '#22c55e',
    '#06b6d4',
    '#3b82f6',
  ];

  let name = $state('');
  let color = $state(DEFAULT_COLOR);
  let saving = $state(false);

  const isEdit = $derived(project !== null && project !== undefined);
  const title = $derived(isEdit ? 'Rename project' : 'New project');

  $effect(() => {
    if (open) {
      name = project?.name ?? '';
      color = project?.color ?? DEFAULT_COLOR;
    }
  });

  async function submit(e: Event) {
    e.preventDefault();
    const trimmed = name.trim();
    if (!trimmed) return;

    saving = true;
    try {
      if (isEdit && project) {
        await app.updateProject({ id: project.id, name: trimmed, color });
      } else {
        await app.createProject({ name: trimmed, color });
      }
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

{#if open}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="overlay" onclick={handleBackdrop} role="presentation">
    <div class="dialog" role="dialog" aria-labelledby="project-form-title">
      <h2 id="project-form-title">{title}</h2>
      <form onsubmit={submit}>
        <label class="field">
          <span>Name</span>
          <input
            type="text"
            bind:value={name}
            placeholder="Project name"
            autofocus
            required
          />
        </label>

        <fieldset class="colors">
          <legend>Color</legend>
          <div class="color-grid">
            {#each PRESET_COLORS as c}
              <button
                type="button"
                class="color-swatch"
                class:selected={color === c}
                style:background={c}
                aria-label="Color {c}"
                onclick={() => (color = c)}
              ></button>
            {/each}
          </div>
        </fieldset>

        <div class="actions">
          <button type="button" class="btn-ghost" onclick={onclose}>Cancel</button>
          <button type="submit" class="btn-primary" disabled={saving || !name.trim()}>
            {saving ? 'Saving…' : isEdit ? 'Save' : 'Create'}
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

  .dialog {
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 1.25rem;
    width: 100%;
    max-width: 360px;
  }

  h2 {
    margin: 0 0 1rem;
    font-size: 1.1rem;
    font-weight: 600;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
    margin-bottom: 1rem;
  }

  .field span {
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .field input {
    width: 100%;
  }

  fieldset.colors {
    border: none;
    margin: 0 0 1.25rem;
    padding: 0;
  }

  legend {
    font-size: 0.8rem;
    color: var(--text-muted);
    margin-bottom: 0.5rem;
  }

  .color-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .color-swatch {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 2px solid transparent;
    padding: 0;
  }

  .color-swatch.selected {
    border-color: var(--text);
    box-shadow: 0 0 0 2px var(--bg-elevated);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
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
