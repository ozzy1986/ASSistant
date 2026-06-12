<script lang="ts">
  import { onMount } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import ProjectSidebar from '$lib/components/ProjectSidebar.svelte';
  import TaskList from '$lib/components/TaskList.svelte';
  import { app } from '$lib/stores/app.svelte';

  let sidebarOpen = $state(false);

  onMount(() => {
    app.init();

    let unlisten: (() => void) | undefined;
    listen<{ task_id: number; project_id: number }>('reminder-clicked', (event) => {
      app.focusTaskFromReminder(event.payload.task_id, event.payload.project_id);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      unlisten?.();
    };
  });
</script>

<div class="app">
  {#if sidebarOpen}
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div
      class="backdrop"
      onclick={() => (sidebarOpen = false)}
      role="presentation"
    ></div>
  {/if}

  <ProjectSidebar open={sidebarOpen} onclose={() => (sidebarOpen = false)} />

  <main class="main">
    <header class="mobile-header">
      <button
        type="button"
        class="menu-toggle"
        onclick={() => (sidebarOpen = true)}
        aria-label="Open projects"
      >
        <svg viewBox="0 0 16 16" width="18" height="18" aria-hidden="true">
          <path fill="currentColor" d="M1 3h14v1.5H1V3zm0 4.25h14v1.5H1V7.25zm0 4.25h14V13H1v-1.5z"/>
        </svg>
      </button>
      <img class="mobile-logo" src="/logo.png" alt="" aria-hidden="true" />
      <span class="mobile-title">
        {app.selectedProject?.name ?? 'ASSistant'}
      </span>
    </header>

    {#if app.error}
      <div class="error-banner" role="alert">
        <span>{app.error}</span>
        <button type="button" onclick={() => app.clearError()} aria-label="Dismiss error">×</button>
      </div>
    {/if}

    <TaskList />
  </main>
</div>

<style>
  .app {
    display: flex;
    height: 100vh;
    overflow: hidden;
  }

  .main {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
    background: var(--bg);
  }

  .mobile-header {
    display: none;
    align-items: center;
    gap: 0.5rem;
    padding: 0 1rem;
    height: var(--header-height);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .mobile-logo {
    height: 28px;
    width: auto;
    object-fit: contain;
    border-radius: 3px;
    flex-shrink: 0;
  }

  .mobile-title {
    flex: 1;
    min-width: 0;
    font-weight: 600;
    font-size: 0.95rem;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .menu-toggle {
    padding: 0.4rem;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
  }

  .menu-toggle:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .backdrop {
    display: none;
  }

  .error-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.75rem;
    padding: 0.5rem 1rem;
    background: rgba(239, 68, 68, 0.15);
    border-bottom: 1px solid rgba(239, 68, 68, 0.3);
    color: var(--danger-hover);
    font-size: 0.85rem;
    flex-shrink: 0;
  }

  .error-banner button {
    font-size: 1.2rem;
    line-height: 1;
    color: inherit;
    padding: 0.15rem 0.35rem;
    border-radius: 4px;
  }

  .error-banner button:hover {
    background: rgba(239, 68, 68, 0.2);
  }

  @media (max-width: 768px) {
    .mobile-header {
      display: flex;
    }

    .backdrop {
      display: block;
      position: fixed;
      inset: 0;
      background: rgba(0, 0, 0, 0.5);
      z-index: 90;
    }
  }
</style>
