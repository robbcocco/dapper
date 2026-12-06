<script lang="ts">
  import type { Snippet } from 'svelte';

  /** Floating glass action pill shown while rows are selected. */
  let { count, onClear, children }: { count: number; onClear: () => void; children?: Snippet } = $props();
</script>

{#if count > 0}
  <div class="wrap">
    <div class="bar">
      <span class="count">{count} selected</span>
      <span class="sep"></span>
      {@render children?.()}
      <button type="button" class="clear" onclick={onClear}>Clear</button>
    </div>
  </div>
{/if}

<style>
  .wrap {
    display: flex;
    justify-content: center;
    padding: 0 16px 8px;
    pointer-events: none;
  }
  .bar {
    pointer-events: auto;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px 6px 14px;
    border-radius: 12px;
    background: rgba(32, 32, 38, 0.92);
    backdrop-filter: blur(22px);
    -webkit-backdrop-filter: blur(22px);
    border: 1px solid var(--color-glass-border);
    box-shadow:
      0 12px 32px rgba(0, 0, 0, 0.52),
      inset 0 1px 0 var(--color-specular-top);
    font-size: 12px;
    animation: pop-bar 0.18s var(--ease-out);
  }
  @keyframes pop-bar {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.97);
    }
  }
  .count {
    font-weight: 600;
    color: var(--color-text-primary);
    font-variant-numeric: tabular-nums;
  }
  .sep {
    width: 1px;
    height: 16px;
    background: var(--color-glass-border);
  }
  .clear {
    height: 26px;
    padding: 0 8px;
    border: none;
    border-radius: 6px;
    background: none;
    font: inherit;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      color var(--dur-fast) ease;
  }
  .clear:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--color-text-primary);
  }
</style>
