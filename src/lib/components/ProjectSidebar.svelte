<script lang="ts">
  import { onMount } from 'svelte';
  import { app } from '$lib/stores/app.svelte';
  import * as api from '$lib/api';
  import { waitForBackend } from '$lib/backend';
  import type { Project } from '$lib/types';
  import ProjectForm from './ProjectForm.svelte';
  import ConfirmDialog from './ConfirmDialog.svelte';

  interface Props {
    open?: boolean;
    onclose?: () => void;
  }

  let { open = false, onclose }: Props = $props();

  let formOpen = $state(false);
  let editingProject = $state<Project | null>(null);
  let menuProjectId = $state<number | null>(null);
  let autostartEnabled = $state(false);
  let autostartLoading = $state(false);
  let confirmOpen = $state(false);
  let confirmMessage = $state('');
  let pendingDelete = $state<Project | null>(null);

  onMount(() => {
    void waitForBackend()
      .then(() => api.isAutostartEnabled())
      .then((enabled) => {
        autostartEnabled = enabled;
      })
      .catch(() => {});
  });

  async function handleAutostartChange(e: Event) {
    const enabled = (e.currentTarget as HTMLInputElement).checked;
    autostartLoading = true;
    try {
      await api.setAutostart(enabled);
      autostartEnabled = enabled;
    } catch {
      (e.currentTarget as HTMLInputElement).checked = autostartEnabled;
    } finally {
      autostartLoading = false;
    }
  }

  function openCreate() {
    editingProject = null;
    formOpen = true;
  }

  function openRename(project: Project) {
    editingProject = project;
    formOpen = true;
    menuProjectId = null;
  }

  function closeForm() {
    formOpen = false;
    editingProject = null;
  }

  async function handleArchive(project: Project) {
    menuProjectId = null;
    if (project.archived) {
      await app.unarchiveProject(project.id);
    } else {
      await app.archiveProject(project.id);
    }
  }

  function handleDelete(project: Project) {
    menuProjectId = null;
    pendingDelete = project;
    confirmMessage = `Delete project "${project.name}" and all its tasks?`;
    confirmOpen = true;
  }

  async function confirmDelete() {
    if (pendingDelete) {
      await app.deleteProject(pendingDelete.id);
    }
    confirmOpen = false;
    pendingDelete = null;
  }

  function cancelDelete() {
    confirmOpen = false;
    pendingDelete = null;
  }

  function selectProject(id: number) {
    app.selectProject(id);
    onclose?.();
  }

  function toggleMenu(id: number, e: MouseEvent) {
    e.stopPropagation();
    menuProjectId = menuProjectId === id ? null : id;
  }

  function closeMenu() {
    menuProjectId = null;
  }
</script>

<svelte:window onclick={closeMenu} />

<aside class="sidebar" class:open>
  <header class="sidebar-header">
    <img class="logo" src="/logo.png" alt="ASSistant" />
    {#if onclose}
      <button type="button" class="close-sidebar" onclick={onclose} aria-label="Close sidebar">
        ×
      </button>
    {/if}
  </header>

  <div class="sidebar-toolbar">
    <button type="button" class="btn-new" onclick={openCreate}>+ New project</button>
    <label class="archived-toggle">
      <input
        type="checkbox"
        checked={app.showArchivedProjects}
        onchange={(e) => app.toggleArchivedProjects(e.currentTarget.checked)}
      />
      <span>Archived</span>
    </label>
  </div>

  <nav class="project-list" aria-label="Projects">
    {#if app.loading && app.projects.length === 0}
      <p class="sidebar-empty">Loading…</p>
    {:else if app.projects.length === 0}
      <p class="sidebar-empty">No projects yet</p>
    {:else}
      {#each app.projects as project (project.id)}
        <div class="project-row" class:archived={project.archived}>
          <button
            type="button"
            class="project-btn"
            class:active={app.selectedProjectId === project.id}
            title={project.description ?? ''}
            onclick={() => selectProject(project.id)}
          >
            <span class="color-dot" style:background={project.color}></span>
            <span class="project-name">{project.name}</span>
            {#if project.archived}
              <span class="archived-badge">archived</span>
            {/if}
          </button>

          <div class="menu-wrap">
            <button
              type="button"
              class="menu-btn"
              aria-label="Project options"
              onclick={(e) => toggleMenu(project.id, e)}
            >
              ⋯
            </button>
            {#if menuProjectId === project.id}
              <div class="menu" role="menu">
                <button type="button" role="menuitem" onclick={() => openRename(project)}>
                  Rename
                </button>
                <button type="button" role="menuitem" onclick={() => handleArchive(project)}>
                  {project.archived ? 'Unarchive' : 'Archive'}
                </button>
                <button type="button" role="menuitem" class="danger" onclick={() => handleDelete(project)}>
                  Delete
                </button>
              </div>
            {/if}
          </div>
        </div>
      {/each}
    {/if}
  </nav>

  <footer class="sidebar-footer">
    <label class="autostart-toggle">
      <input
        type="checkbox"
        checked={autostartEnabled}
        disabled={autostartLoading}
        onchange={handleAutostartChange}
      />
      <span>Launch at startup</span>
    </label>
  </footer>
</aside>

<ProjectForm open={formOpen} project={editingProject} onclose={closeForm} />

<ConfirmDialog
  open={confirmOpen}
  message={confirmMessage}
  onconfirm={confirmDelete}
  oncancel={cancelDelete}
/>

<style>
  .sidebar {
    width: var(--sidebar-width);
    height: 100%;
    background: var(--bg-elevated);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 1rem;
    height: var(--header-height);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .logo {
    height: 36px;
    width: auto;
    object-fit: contain;
    border-radius: 4px;
  }

  .close-sidebar {
    display: none;
    font-size: 1.4rem;
    line-height: 1;
    color: var(--text-muted);
    padding: 0.2rem 0.4rem;
    border-radius: var(--radius-sm);
  }

  .close-sidebar:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .sidebar-toolbar {
    padding: 0.75rem 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    flex-shrink: 0;
  }

  .btn-new {
    width: 100%;
    padding: 0.5rem 0.75rem;
    border-radius: var(--radius-sm);
    background: var(--accent-muted);
    color: var(--accent-hover);
    font-weight: 500;
    text-align: left;
  }

  .btn-new:hover {
    background: var(--accent);
    color: #fff;
  }

  .archived-toggle {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.8rem;
    color: var(--text-muted);
    cursor: pointer;
  }

  .archived-toggle input {
    accent-color: var(--accent);
    width: auto;
    padding: 0;
    border: none;
    box-shadow: none;
  }

  .project-list {
    flex: 1;
    overflow-y: auto;
    padding: 0.25rem 0.5rem 0.5rem;
    min-height: 0;
  }

  .sidebar-footer {
    padding: 0.75rem 1rem;
    border-top: 1px solid var(--border);
    flex-shrink: 0;
  }

  .autostart-toggle {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.8rem;
    color: var(--text-muted);
    cursor: pointer;
  }

  .autostart-toggle input {
    accent-color: var(--accent);
    width: auto;
    padding: 0;
    border: none;
    box-shadow: none;
  }

  .autostart-toggle input:disabled {
    cursor: not-allowed;
    opacity: 0.6;
  }

  .sidebar-empty {
    padding: 1rem;
    text-align: center;
    color: var(--text-muted);
    font-size: 0.85rem;
  }

  .project-row {
    display: flex;
    align-items: center;
    gap: 0.15rem;
    border-radius: var(--radius-sm);
  }

  .project-row:hover {
    background: var(--bg-hover);
  }

  .project-row.archived .project-name {
    opacity: 0.6;
  }

  .project-btn {
    flex: 1;
    display: flex;
    align-items: center;
    gap: 0.55rem;
    padding: 0.5rem 0.5rem 0.5rem 0.65rem;
    border-radius: var(--radius-sm);
    text-align: left;
    min-width: 0;
  }

  .project-btn.active {
    background: var(--accent-muted);
  }

  .color-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .project-name {
    flex: 1;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: 0.9rem;
  }

  .archived-badge {
    font-size: 0.65rem;
    color: var(--text-faint);
    text-transform: uppercase;
    letter-spacing: 0.04em;
    flex-shrink: 0;
  }

  .menu-wrap {
    position: relative;
    flex-shrink: 0;
  }

  .menu-btn {
    padding: 0.3rem 0.45rem;
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    font-size: 0.9rem;
    line-height: 1;
  }

  .menu-btn:hover {
    background: var(--bg);
    color: var(--text);
  }

  .menu {
    position: absolute;
    right: 0;
    top: 100%;
    z-index: 50;
    background: var(--bg-elevated);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.25rem;
    min-width: 120px;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.4);
  }

  .menu button {
    display: block;
    width: 100%;
    text-align: left;
    padding: 0.4rem 0.65rem;
    border-radius: 4px;
    font-size: 0.85rem;
    color: var(--text);
  }

  .menu button:hover {
    background: var(--bg-hover);
  }

  .menu button.danger {
    color: var(--danger);
  }

  .menu button.danger:hover {
    background: rgba(239, 68, 68, 0.1);
  }

  @media (max-width: 768px) {
    .close-sidebar {
      display: block;
    }

    .sidebar {
      position: fixed;
      left: 0;
      top: 0;
      z-index: 100;
      transform: translateX(-100%);
    }

    .sidebar.open {
      transform: translateX(0);
    }
  }
</style>
