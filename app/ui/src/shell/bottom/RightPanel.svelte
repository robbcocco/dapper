<script lang="ts">
  import Icon from '../../widgets/Icon.svelte';
  import IconButton from '../../widgets/IconButton.svelte';
  import Slider from '../../widgets/Slider.svelte';
  import TransferButton from '../TransferButton.svelte';
  import { inspector } from '../../lib/stores/inspector.svelte';
  import { player } from '../../lib/stores/player.svelte';

  const volume = $derived(player.state.volume);
  const queueOpen = $derived(inspector.tab === 'queue');
  let lastVolume = 0.7;

  function toggleMute(): void {
    if (volume > 0) {
      lastVolume = volume;
      player.setVolume(0);
    } else {
      player.setVolume(lastVolume > 0.05 ? lastVolume : 0.7);
    }
  }
</script>

<div class="right">
  <IconButton
    icon="queue_music"
    size={15}
    label="Up Next queue"
    active={queueOpen}
    color={queueOpen ? undefined : 'var(--color-text-secondary)'}
    onclick={() => inspector.toggle('queue')}
  />
  <button
    type="button"
    class="vol-btn"
    title={volume === 0 ? 'Unmute' : 'Mute'}
    aria-label={volume === 0 ? 'Unmute' : 'Mute'}
    onclick={toggleMute}
  >
    <Icon name={volume === 0 ? 'volume_off' : 'volume'} size={15} />
  </button>
  <div class="volume">
    <Slider value={volume} label="Volume" onChange={player.setVolume} />
  </div>
  <TransferButton />
</div>

<style>
  .right {
    height: 100%;
    padding: 0 8px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
  }
  .vol-btn {
    flex: none;
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    padding: 0;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      color var(--dur-fast) ease;
  }
  .vol-btn:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--color-text-primary);
  }
  .volume {
    width: clamp(64px, 38%, 110px);
    flex: none;
    display: flex;
    align-items: center;
    padding: 0 4px 0 0;
  }
  .volume :global(input[type='range'])::-webkit-slider-runnable-track {
    background: linear-gradient(
      to right,
      rgba(255, 255, 255, 0.78) var(--pct),
      rgba(255, 255, 255, 0.14) var(--pct)
    );
  }
</style>
