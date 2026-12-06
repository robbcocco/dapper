<script lang="ts" generics="T extends string | number">
  let {
    value = $bindable(),
    options,
    label,
    disabled = false,
    onchange,
  }: {
    value: T;
    options: readonly { value: T; label: string }[];
    label?: string;
    disabled?: boolean;
    onchange?: (v: T) => void;
  } = $props();

  function pick(e: Event): void {
    const i = (e.currentTarget as HTMLSelectElement).selectedIndex;
    const opt = options[i];
    if (!opt) return;
    value = opt.value;
    onchange?.(opt.value);
  }
</script>

<label class="sel">
  {#if label}<span class="label">{label}</span>{/if}
  <select {disabled} onchange={pick}>
    {#each options as o (o.value)}
      <option value={String(o.value)} selected={o.value === value}>{o.label}</option>
    {/each}
  </select>
</label>

<style>
  .sel {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }
  .label {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--color-text-secondary);
  }
  select {
    height: 28px;
    padding: 0 26px 0 10px;
    border-radius: 7px;
    border: 1px solid var(--color-border-subtle);
    background: rgba(255, 255, 255, 0.06)
      url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='%238e8e93' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpath d='m6 9 6 6 6-6'/%3E%3C/svg%3E")
      no-repeat right 7px center / 13px;
    appearance: none;
    font: inherit;
    font-size: 12px;
    color: var(--color-text-primary);
    outline: none;
    cursor: pointer;
    transition:
      background-color var(--dur-fast) ease,
      border-color var(--dur-fast) ease;
  }
  select:hover:not(:disabled) {
    background-color: rgba(255, 255, 255, 0.1);
    border-color: var(--color-glass-border);
  }
  select:focus-visible {
    border-color: var(--color-accent);
    box-shadow: 0 0 0 3px rgba(10, 132, 255, 0.2);
  }
  select:disabled {
    opacity: 0.4;
    cursor: default;
  }
</style>
