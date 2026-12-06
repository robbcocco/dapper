<script lang="ts">
  import Icon from './Icon.svelte';

  /** 0–5 stars; clicking the current rating clears it to 0 (iTunes behaviour). */
  let {
    rating,
    onRate,
    size = 14,
    compact = false,
  }: { rating: number; onRate?: (rating: number) => void; size?: number; compact?: boolean } = $props();

  let hovered = $state<number | null>(null);
  const shown = $derived(hovered ?? rating);
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="rs" role="group" aria-label="Rating {rating} of 5" onmouseleave={() => (hovered = null)}>
  {#each [1, 2, 3, 4, 5] as star (star)}
    <button
      type="button"
      style:padding="0 {compact ? 1 : 2}px"
      aria-label="{star} star{star > 1 ? 's' : ''}"
      disabled={!onRate}
      onmouseenter={() => onRate && (hovered = star)}
      onclick={(e) => {
        e.stopPropagation();
        onRate?.(star === rating ? 0 : star);
      }}
    >
      <Icon
        name={star <= shown ? 'star' : 'star_border'}
        {size}
        color={star <= shown ? 'var(--color-rating)' : 'var(--color-text-tertiary)'}
      />
    </button>
  {/each}
</span>

<style>
  .rs {
    display: inline-flex;
    align-items: center;
  }
  button {
    border: none;
    background: none;
    display: grid;
    cursor: pointer;
    transition: transform var(--dur-fast) var(--ease-out);
  }
  button:not(:disabled):hover {
    transform: scale(1.18);
  }
  button:disabled {
    cursor: default;
  }
</style>
