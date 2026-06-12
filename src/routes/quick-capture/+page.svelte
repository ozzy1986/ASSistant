<script lang="ts">
  import { onMount } from 'svelte';
  import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
  import { listen } from '@tauri-apps/api/event';
  import * as api from '$lib/api';
  import { waitForBackend } from '$lib/backend';
  import type { Project } from '$lib/types';

  let title = $state('');
  let projects = $state<Project[]>([]);
  let projectId = $state<number | null>(null);
  let submitting = $state(false);
  let inputEl = $state<HTMLInputElement | null>(null);

  function focusInput() {
    inputEl?.focus();
    inputEl?.select();
  }

  async function hideWindow() {
    title = '';
    await getCurrentWebviewWindow().hide();
  }

  async function submit() {
    const trimmed = title.trim();
    if (!trimmed || projectId === null || submitting) return;

    submitting = true;
    try {
      await api.createTask({ project_id: projectId, title: trimmed });
      await hideWindow();
    } catch (e) {
      console.error('Quick capture failed:', e);
    } finally {
      submitting = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault();
      void submit();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      void hideWindow();
    }
  }

  onMount(() => {
    focusInput();

    void waitForBackend()
      .then(() => api.listProjects(false))
      .then((result) => {
      projects = result.filter((p) => !p.archived);
      if (projects.length > 0) {
        projectId = projects[0].id;
      }
    })
      .catch((e) => console.error('Quick capture init failed:', e));

    const unlistenFocus = listen('focus-input', () => {
      focusInput();
    });

    const unlistenWindowFocus = getCurrentWebviewWindow().listen('tauri://focus', () => {
      focusInput();
    });

    return () => {
      void unlistenFocus.then((fn) => fn());
      void unlistenWindowFocus.then((fn) => fn());
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="quick-capture">
  <header class="header">
    <div class="title-row">
      <img class="logo" src="/logo.png" alt="" aria-hidden="true" />
      <span class="title">Quick Add</span>
    </div>
    <span class="hint">Enter to save · Esc to close</span>
  </header>

  <div class="form">
    <input
      bind:this={inputEl}
      type="text"
      placeholder="What needs to be done?"
      bind:value={title}
      disabled={submitting || projectId === null}
      autocomplete="off"
      spellcheck="false"
    />

    <select bind:value={projectId} disabled={submitting || projects.length === 0}>
      {#if projects.length === 0}
        <option value={null}>No projects</option>
      {:else}
        {#each projects as project (project.id)}
          <option value={project.id}>{project.name}</option>
        {/each}
      {/if}
    </select>
  </div>
</div>

<style>
  .quick-capture {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--bg);
    padding: 0.85rem 1rem 1rem;
    gap: 0.75rem;
  }

  .header {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.75rem;
  }

  .title-row {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }

  .logo {
    height: 22px;
    width: auto;
    object-fit: contain;
    border-radius: 3px;
  }

  .title {
    font-weight: 600;
    font-size: 0.9rem;
    color: var(--accent-hover);
  }

  .hint {
    font-size: 0.7rem;
    color: var(--text-faint);
    white-space: nowrap;
  }

  .form {
    display: flex;
    gap: 0.5rem;
    align-items: stretch;
  }

  .form input {
    flex: 1;
    min-width: 0;
    background: var(--bg-elevated);
  }

  .form select {
    width: 130px;
    flex-shrink: 0;
    background: var(--bg-elevated);
    cursor: pointer;
  }

  .form input:disabled,
  .form select:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
</style>
