<script lang="ts">
  import IconButton from '../../widgets/IconButton.svelte';
  import Icon from '../../widgets/Icon.svelte';
  import Slider from '../../widgets/Slider.svelte';
  import Spinner from '../../widgets/Spinner.svelte';
  import { player } from '../../lib/stores/player.svelte';

  const hasSong = $derived(player.state.currentSong !== null);
  const repeat = $derived(player.state.repeatMode);

  /** Seek fraction while the thumb is held; ticks don't yank it back mid-drag. */
  let drag = $state<number | null>(null);
  const total = $derived(player.durationMs);
  const progress = $derived(
    drag ?? (total <= 0 ? 0 : Math.min(Math.max(player.position.positionMs / total, 0), 1)),
  );
  const shownMs = $derived(drag === null ? player.position.positionMs : drag * total);

  function fmt(ms: number): string {
    const secs = Math.floor(Math.max(ms, 0) / 1000);
    return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, '0')}`;
  }
</script>

<div class="controls">
  <div class="transport">
    <IconButton
      icon="shuffle"
      size={15}
      label="Shuffle"
      active={player.state.isShuffled}
      color={player.state.isShuffled ? undefined : 'var(--color-text-secondary)'}
      onclick={player.toggleShuffle}
    />
    <IconButton
      icon="skip_previous"
      size={17}
      label="Previous"
      color="var(--color-text-primary)"
      disabled={!player.hasPrevious}
      onclick={player.previous}
    />
    <button
      type="button"
      class="play"
      class:enabled={hasSong}
      disabled={!hasSong}
      title={player.state.isPlaying ? 'Pause' : 'Play'}
      aria-label={player.state.isPlaying ? 'Pause' : 'Play'}
      onclick={player.toggle}
    >
      {#if player.state.isBuffering}
        <Spinner size={16} stroke={2.2} />
      {:else}
        <Icon name={player.state.isPlaying ? 'pause' : 'play'} size={16} color="currentColor" />
      {/if}
    </button>
    <IconButton
      icon="skip_next"
      size={17}
      label="Next"
      color="var(--color-text-primary)"
      disabled={!player.hasNext}
      onclick={player.next}
    />
    <IconButton
      icon={repeat === 'one' ? 'repeat_one' : 'repeat'}
      size={15}
      label={repeat === 'none' ? 'Repeat off' : repeat === 'all' ? 'Repeat all' : 'Repeat one'}
      active={repeat !== 'none'}
      color={repeat === 'none' ? 'var(--color-text-secondary)' : undefined}
      onclick={player.cycleRepeat}
    />
  </div>
  <div class="seek">
    <span class="time">{hasSong ? fmt(shownMs) : '0:00'}</span>
    <div class="track">
      <Slider
        value={progress}
        label="Seek"
        disabled={!hasSong}
        onChange={(v) => (drag = v)}
        onChangeEnd={(v) => {
          drag = null;
          player.seek(total * v);
        }}
      />
    </div>
    <span class="time right">{hasSong ? fmt(total) : '0:00'}</span>
  </div>
</div>

<style>
  .controls {
    height: 100%;
    padding: 0 8px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 3px;
  }
  .transport {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
  }
  .play {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    padding: 0;
    border: none;
    background: rgba(255, 255, 255, 0.12);
    color: var(--color-text-tertiary);
    cursor: default;
    transition:
      transform var(--dur-fast) var(--ease-out),
      background var(--dur-fast) ease,
      box-shadow var(--dur-fast) ease;
  }
  .play.enabled {
    background: #fff;
    color: #111114;
    cursor: pointer;
    box-shadow: 0 3px 12px rgba(0, 0, 0, 0.38);
  }
  .play.enabled:hover {
    transform: scale(1.06);
  }
  .play.enabled:active {
    transform: scale(0.95);
  }
  .play :global(.sp) {
    color: #111114;
  }
  .play:focus-visible {
    outline: 2px solid var(--color-accent);
    outline-offset: 2px;
  }
  .seek {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .time {
    flex: none;
    width: 30px;
    font-size: 10px;
    color: var(--color-text-secondary);
    font-variant-numeric: tabular-nums;
  }
  .time.right {
    text-align: right;
  }
  .track {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    height: 16px;
  }
  .track :global(input[type='range'])::-webkit-slider-runnable-track {
    background: linear-gradient(
      to right,
      var(--color-accent) var(--pct),
      rgba(255, 255, 255, 0.14) var(--pct)
    );
  }
</style>
