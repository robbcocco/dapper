<script lang="ts">
  import { toasts, dismissToast } from '../lib/stores/toast.svelte';
  import Icon from './Icon.svelte';
</script>

<!-- Mount once in the shell; floats centered above the bottom bar. -->
{#if toasts.current}
  {@const t = toasts.current}
  {#key t.id}
    <div class="toast {t.kind}" role="status" aria-live="polite">
      {#if t.kind === 'error'}
        <span class="ic err"><Icon name="error" size={15} /></span>
      {:else if t.kind === 'success'}
        <span class="ic ok"><Icon name="check_circle" size={15} /></span>
      {/if}
      <span class="msg">{t.message}</span>
      {#if t.action}
        <button
          type="button"
          class="act"
          onclick={() => {
            t.action?.run();
            dismissToast();
          }}>{t.action.label}</button
        >
      {/if}
      <button type="button" class="close" aria-label="Dismiss" onclick={dismissToast}>
        <Icon name="close" size={13} />
      </button>
    </div>
  {/key}
{/if}

<style>
  .toast {
    position: fixed;
    left: calc(50% + var(--sidebar-width) / 2);
    bottom: calc(var(--bottom-bar-height) + var(--shell-margin) + 12px);
    transform: translateX(-50%);
    z-index: 1100;
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: min(520px, calc(100vw - var(--sidebar-width) - 48px));
    padding: 10px 12px 10px 14px;
    border-radius: 12px;
    background: rgba(34, 34, 40, 0.92);
    backdrop-filter: blur(22px);
    -webkit-backdrop-filter: blur(22px);
    border: 1px solid var(--color-glass-border);
    box-shadow:
      0 12px 32px rgba(0, 0, 0, 0.5),
      inset 0 1px 0 var(--color-specular-top);
    font-size: 12.5px;
    animation: in 0.2s var(--ease-out);
  }
  .error {
    background: rgba(68, 24, 24, 0.94);
    border-color: rgba(255, 69, 58, 0.35);
  }
  .success {
    background: rgba(24, 56, 32, 0.94);
    border-color: rgba(48, 209, 88, 0.35);
  }
  .ic {
    display: grid;
    place-items: center;
    flex: none;
  }
  .ic.err {
    color: var(--color-danger);
  }
  .ic.ok {
    color: var(--color-success);
  }
  .msg {
    flex: 1;
    line-height: 1.35;
  }
  .act {
    border: none;
    background: none;
    color: var(--color-accent);
    font: inherit;
    font-weight: 600;
    padding: 2px 6px;
    border-radius: 6px;
    cursor: pointer;
  }
  .act:hover {
    background: rgba(255, 255, 255, 0.08);
  }
  .close {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--color-text-secondary);
    cursor: pointer;
  }
  .close:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--color-text-primary);
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translate(-50%, 10px) scale(0.97);
    }
  }
</style>
