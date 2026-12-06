<script lang="ts" generics="T extends string">
  let {
    value = $bindable(),
    tabs,
    onchange,
  }: { value: T; tabs: readonly { value: T; label: string; badge?: number }[]; onchange?: (v: T) => void } = $props();
</script>

<div class="tabs" role="tablist">
  {#each tabs as t (t.value)}
    <button
      type="button"
      role="tab"
      aria-selected={t.value === value}
      class:sel={t.value === value}
      onclick={() => {
        value = t.value;
        onchange?.(t.value);
      }}
    >
      {t.label}{#if t.badge}<span class="badge">{t.badge}</span>{/if}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: inline-flex;
    padding: 3px;
    gap: 2px;
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.055);
    border: 1px solid var(--color-border-subtle);
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 25px;
    padding: 0 12px;
    border: none;
    border-radius: 6px;
    background: transparent;
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      color var(--dur-fast) ease,
      background var(--dur-fast) ease,
      box-shadow var(--dur-fast) ease;
  }
  button:hover {
    color: var(--color-text-primary);
  }
  .sel {
    background: rgba(255, 255, 255, 0.14);
    color: #fff;
    box-shadow: 0 1px 4px rgba(0, 0, 0, 0.28);
  }
  .badge {
    min-width: 16px;
    padding: 0 5px;
    border-radius: 99px;
    background: var(--color-accent);
    color: #fff;
    font-size: 10px;
    font-weight: 600;
    line-height: 16px;
    font-variant-numeric: tabular-nums;
  }
</style>
