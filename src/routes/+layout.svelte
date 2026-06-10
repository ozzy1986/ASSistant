<script lang="ts">
  let { children } = $props();
</script>

{@render children()}

<style>
  :global(:root) {
    --accent: #6366f1;
    --accent-hover: #818cf8;
    --accent-muted: rgba(99, 102, 241, 0.15);
    --bg: #0f1117;
    --bg-elevated: #161b26;
    --bg-hover: #1c2333;
    --border: #2a3142;
    --text: #e8eaed;
    --text-muted: #8b93a7;
    --text-faint: #5c6370;
    --danger: #ef4444;
    --danger-hover: #f87171;
    --success: #22c55e;
    --radius: 8px;
    --radius-sm: 6px;
    --sidebar-width: 260px;
    --header-height: 52px;
    font-family: system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    font-size: 14px;
    line-height: 1.5;
    color: var(--text);
    background: var(--bg);
    -webkit-font-smoothing: antialiased;
  }

  :global(*, *::before, *::after) {
    box-sizing: border-box;
  }

  :global(body) {
    margin: 0;
    min-height: 100vh;
    overflow: hidden;
  }

  :global(button) {
    font-family: inherit;
    font-size: inherit;
    cursor: pointer;
    border: none;
    background: none;
    color: inherit;
  }

  :global(input, textarea, select) {
    font-family: inherit;
    font-size: inherit;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: var(--radius-sm);
    padding: 0.5rem 0.75rem;
    outline: none;
  }

  :global(input:focus, textarea:focus, select:focus) {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent-muted);
  }

  :global(::placeholder) {
    color: var(--text-faint);
  }
</style>
