<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';
  import Icon from './Icon.svelte';

  let {
    value = $bindable(''),
    search = false,
    label,
    error,
    input = $bindable(),
    onclear,
    ...rest
  }: Omit<HTMLInputAttributes, 'value'> & {
    value?: string;
    /** Search variant: magnifier prefix + clear button. */
    search?: boolean;
    label?: string;
    error?: string | null;
    input?: HTMLInputElement;
    onclear?: () => void;
  } = $props();

  function clear(): void {
    value = '';
    onclear?.();
    input?.focus();
  }
</script>

<label class="tf">
  {#if label}<span class="label">{label}</span>{/if}
  <span class="box" class:search class:invalid={!!error}>
    {#if search}<Icon name="search" size={14} />{/if}
    <input bind:this={input} bind:value spellcheck="false" autocomplete="off" {...rest} />
    {#if search && value}
      <button type="button" class="clear" aria-label="Clear" tabindex="-1" onclick={clear}><Icon name="cancel" size={14} /></button>
    {/if}
  </span>
  {#if error}<span class="error">{error}</span>{/if}
</label>

<style>
  .tf {
    display: flex;
    flex-direction: column;
    gap: 5px;
    min-width: 0;
  }
  .label {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--color-text-secondary);
  }
  .box {
    display: flex;
    align-items: center;
    gap: 7px;
    height: 32px;
    padding: 0 10px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.055);
    border: 1px solid var(--color-border-subtle);
    color: var(--color-text-secondary);
    transition:
      border-color var(--dur-fast) ease,
      background var(--dur-fast) ease,
      box-shadow var(--dur-fast) ease;
  }
  .box:hover {
    background: rgba(255, 255, 255, 0.08);
  }
  .box:focus-within {
    background: rgba(255, 255, 255, 0.08);
    border-color: var(--color-accent);
    box-shadow: 0 0 0 3px rgba(10, 132, 255, 0.2);
  }
  .search {
    border-radius: 8px;
    height: 30px;
  }
  .invalid {
    border-color: var(--color-danger);
    box-shadow: 0 0 0 3px rgba(255, 69, 58, 0.18);
  }
  input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font: inherit;
    color: var(--color-text-primary);
  }
  input::placeholder {
    color: var(--color-text-tertiary);
  }
  .clear {
    display: grid;
    place-items: center;
    padding: 2px;
    border: none;
    border-radius: 50%;
    background: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition: color var(--dur-fast) ease;
  }
  .clear:hover {
    color: var(--color-text-primary);
  }
  .error {
    font-size: 11px;
    color: var(--color-danger);
  }
</style>
