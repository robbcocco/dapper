<script lang="ts">
  import Icon from '../../widgets/Icon.svelte';
  import RatingStars from '../../widgets/RatingStars.svelte';
  import SyncDot from '../../widgets/SyncDot.svelte';
  import { fmtDuration } from '../../widgets/library/actions';
  import { ratings } from '../../widgets/library/ratings.svelte';
  import { libraryStatus } from '../../widgets/library/status.svelte';
  import type { Song } from '../../lib/types';
  import { player } from '../../lib/stores/player.svelte';
  import { starred } from '../../lib/stores/starred.svelte';

  /** Songs table row with hover play, equalizer, rating preview, and unified heart favorite. */
  let {
    song,
    index,
    selected,
    onDevice,
    onclick,
    oncontextmenu,
  }: {
    song: Song | null;
    index: number;
    selected: boolean;
    onDevice: boolean;
    onclick: (e: MouseEvent) => void;
    oncontextmenu: (e: MouseEvent) => void;
  } = $props();

  const playing = $derived(song !== null && player.state.currentSong?.id === song.id);
  const activelyPlaying = $derived(playing && player.state.isPlaying);
  const q = $derived(song ? libraryStatus.songQueue(song.id) : null);
  const isStarred = $derived(song !== null && starred.has(song.id));
</script>

<div
  class="row"
  class:selected
  class:playing
  role="row"
  tabindex="0"
  aria-selected={selected}
  {onclick}
  onkeydown={(e) => {
    if (e.target !== e.currentTarget) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      e.currentTarget.click();
    }
  }}
  oncontextmenu={(e) => {
    e.preventDefault();
    if (song) oncontextmenu(e);
  }}
>
  {#if song}
    <span class="num">
      {#if playing}
        <span class="eq" class:paused={!activelyPlaying} aria-hidden="true">
          <span></span><span></span><span></span>
        </span>
      {:else}
        <span class="num-val">{song.track ?? index + 1}</span>
        <span class="play-hover" aria-hidden="true"><Icon name="play" size={11} color="var(--color-text-primary)" /></span>
      {/if}
    </span>
    <span class="cell title">{song.title}</span>
    <span class="cell sec">{song.artist ?? ''}</span>
    <span class="cell sec">{song.album ?? ''}</span>
    <span class="year">{song.year ?? ''}</span>
    <span class="time">{song.duration != null ? fmtDuration(song.duration) : ''}</span>
    <span class="sync">
      {#if q && (q.active || q.queued)}
        <SyncDot state="queued" pulse={q.active} />
      {:else if onDevice}
        <SyncDot state="full" />
      {/if}
    </span>
    <span class="rating">
      <RatingStars compact size={11} rating={ratings.get(song.id, song.userRating)} onRate={(r) => void ratings.set(song.id, r)} />
    </span>
    <button
      type="button"
      class="star"
      class:liked={isStarred}
      aria-label={isStarred ? 'Unstar' : 'Star'}
      onclick={(e) => {
        e.stopPropagation();
        void starred.toggle(song.id);
      }}
    >
      <Icon name={isStarred ? 'heart' : 'heart_border'} size={13} color={isStarred ? 'var(--color-favorite)' : 'currentColor'} />
    </button>
  {:else}
    <span class="num"></span>
    <span class="skeleton"></span>
  {/if}
</div>

<style>
  .row {
    height: 36px;
    display: flex;
    align-items: center;
    margin: 0 8px;
    padding: 0 12px;
    border-radius: 7px;
    outline: none;
    font-size: 12px;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition: background var(--dur-fast) ease;
  }
  .row:hover {
    background: var(--color-surface-hover);
  }
  .row:focus-visible {
    outline: 2px solid var(--color-accent);
    outline-offset: -2px;
  }
  .playing {
    background: rgba(10, 132, 255, 0.11);
  }
  .playing:hover {
    background: rgba(10, 132, 255, 0.15);
  }
  .selected,
  .selected:hover {
    background: var(--color-selection-background);
  }
  .num {
    width: 36px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding-right: 12px;
    font-variant-numeric: tabular-nums;
  }
  .play-hover {
    display: none;
  }
  .row:hover .num-val {
    display: none;
  }
  .row:hover .play-hover {
    display: grid;
    place-items: center;
  }
  .eq {
    display: inline-flex;
    align-items: flex-end;
    gap: 2px;
    height: 11px;
  }
  .eq span {
    width: 2px;
    background: var(--color-accent);
    border-radius: 1px;
    animation: eq-t 0.85s ease-in-out infinite alternate;
  }
  .eq span:nth-child(1) {
    height: 4px;
  }
  .eq span:nth-child(2) {
    height: 10px;
    animation-delay: 0.25s;
  }
  .eq span:nth-child(3) {
    height: 6px;
    animation-delay: 0.45s;
  }
  .eq.paused span {
    animation: none;
    height: 3px;
  }
  @keyframes eq-t {
    0% {
      height: 3px;
    }
    100% {
      height: 11px;
    }
  }
  .cell {
    min-width: 0;
    padding-right: 12px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title {
    flex: 3;
    font-size: 13px;
    font-weight: 500;
    color: var(--color-text-primary);
  }
  .playing .title {
    color: var(--color-accent);
    font-weight: 600;
  }
  .sec {
    flex: 2;
  }
  .year {
    width: 48px;
    flex: none;
    font-variant-numeric: tabular-nums;
  }
  .time {
    width: 55px;
    flex: none;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .sync {
    width: 20px;
    flex: none;
    display: flex;
    justify-content: center;
  }
  .rating {
    width: 76px;
    flex: none;
    display: flex;
    justify-content: center;
  }
  .star {
    width: 36px;
    height: 28px;
    flex: none;
    display: grid;
    place-items: center;
    border: none;
    border-radius: 6px;
    background: none;
    color: var(--color-text-tertiary);
    cursor: pointer;
    transition:
      color var(--dur-fast) ease,
      transform var(--dur-fast) var(--ease-out);
  }
  .star:hover {
    color: var(--color-favorite);
    transform: scale(1.15);
  }
  .skeleton {
    width: 30%;
    height: 10px;
    border-radius: 4px;
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.04) 25%, rgba(255, 255, 255, 0.09) 50%, rgba(255, 255, 255, 0.04) 75%);
    background-size: 200% 100%;
    animation: dapper-shimmer 1.6s ease-in-out infinite;
  }
</style>
