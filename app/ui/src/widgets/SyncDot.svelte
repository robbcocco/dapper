<script lang="ts" module>
  /** Colours used with SyncDot across album/song views. */
  export const syncColors = {
    queued: 'var(--color-accent)',
    full: 'var(--color-success)',
    partial: 'var(--color-warning)',
    absent: 'transparent',
  } as const;
  export type SyncState = keyof typeof syncColors;
</script>

<script lang="ts">
  /** Pass `state` (queued/full/partial/absent) or an explicit `color`; `pulse` for in-progress. */
  let { state, color, size = 7, pulse = false }: { state?: SyncState; color?: string; size?: number; pulse?: boolean } = $props();
</script>

{#if state !== 'absent'}
  <span class="dot" class:pulse style:width="{size}px" style:height="{size}px" style:background={color ?? syncColors[state ?? 'full']}></span>
{/if}

<style>
  .dot {
    display: inline-block;
    flex: none;
    border-radius: 50%;
  }
  .pulse {
    animation: pulse 0.9s ease-in-out infinite alternate;
  }
  @keyframes pulse {
    from {
      opacity: 0.35;
    }
    to {
      opacity: 1;
    }
  }
</style>
