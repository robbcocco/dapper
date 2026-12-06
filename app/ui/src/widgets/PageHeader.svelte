<script lang="ts">
  import type { Snippet } from 'svelte';

  /** Unified translucent page header bar with macOS window drag region. */
  let {
    title,
    count,
    actions,
  }: {
    title: string;
    count?: string;
    actions?: Snippet;
  } = $props();
</script>

<header class="page-header head" data-tauri-drag-region>
  <div class="left" data-tauri-drag-region>
    <h1 class="title">{title}</h1>
    {#if count}<span class="count">{count}</span>{/if}
  </div>
  {#if actions}
    <div class="right">{@render actions()}</div>
  {/if}
</header>

<style>
  .page-header {
    height: 52px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 0 24px;
    border-bottom: 1px solid var(--color-border-subtle);
    background: rgba(20, 20, 22, 0.72);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    z-index: 10;
  }
  .left {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .title {
    margin: 0;
    font-size: 17px;
    font-weight: 700;
    letter-spacing: -0.3px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .count {
    flex: none;
    font-size: 11.5px;
    color: var(--color-text-secondary);
    background: rgba(255, 255, 255, 0.06);
    padding: 2px 8px;
    border-radius: 99px;
    font-variant-numeric: tabular-nums;
  }
  .right {
    display: flex;
    align-items: center;
    gap: 10px;
    flex: none;
  }
</style>
