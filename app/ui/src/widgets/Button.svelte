<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import Icon from './Icon.svelte';
  import type { IconName } from './icons';

  let {
    variant = 'secondary',
    icon,
    small = false,
    children,
    ...rest
  }: HTMLButtonAttributes & {
    variant?: 'primary' | 'secondary' | 'destructive' | 'text';
    icon?: IconName;
    small?: boolean;
    children?: Snippet;
  } = $props();
</script>

<button type="button" class="btn {variant}" class:small {...rest}>
  {#if icon}<Icon name={icon} size={small ? 13 : 15} />{/if}
  {@render children?.()}
</button>

<style>
  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    height: 32px;
    padding: 0 14px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.08);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--color-text-primary);
    background: rgba(255, 255, 255, 0.09);
    white-space: nowrap;
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      border-color var(--dur-fast) ease,
      transform var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-fast) ease;
  }
  .small {
    height: 28px;
    padding: 0 12px;
    font-size: 12px;
  }
  .btn:not(:disabled):hover {
    background: rgba(255, 255, 255, 0.14);
    border-color: rgba(255, 255, 255, 0.14);
  }
  .btn:not(:disabled):active {
    transform: scale(0.97);
  }
  .btn:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .btn:focus-visible {
    outline: 2px solid var(--color-accent);
    outline-offset: 1px;
  }
  .primary {
    background: var(--color-accent);
    border-color: transparent;
    color: #fff;
    box-shadow:
      0 2px 10px rgba(10, 132, 255, 0.28),
      inset 0 1px 0 rgba(255, 255, 255, 0.22);
  }
  .primary:not(:disabled):hover {
    background: var(--color-accent-hover);
    border-color: transparent;
    box-shadow:
      0 4px 14px rgba(10, 132, 255, 0.36),
      inset 0 1px 0 rgba(255, 255, 255, 0.25);
  }
  .destructive {
    background: var(--color-danger);
    border-color: transparent;
    color: #fff;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18);
  }
  .destructive:not(:disabled):hover {
    background: #ff5b52;
    border-color: transparent;
  }
  .text {
    background: transparent;
    border-color: transparent;
    color: var(--color-accent);
    padding: 0 8px;
    font-weight: 500;
  }
  .text:not(:disabled):hover {
    background: rgba(255, 255, 255, 0.07);
    border-color: transparent;
  }
</style>
