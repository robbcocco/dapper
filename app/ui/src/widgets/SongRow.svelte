<script lang="ts" module>
  export function formatDuration(s: number): string {
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
  }
</script>

<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { Song } from '../lib/types';
  import { player } from '../lib/stores/player.svelte';
  import Icon from './Icon.svelte';

  /** Presentational song row with hover play glyph, animated equalizer, and unified favorite heart. */
  let {
    song,
    index,
    showArtist = false,
    selected = false,
    playing = false,
    starred = false,
    onclick,
    ondblclick,
    oncontextmenu,
    onToggleStar,
    trailing,
  }: {
    song: Song | null;
    index?: number;
    showArtist?: boolean;
    selected?: boolean;
    playing?: boolean;
    starred?: boolean;
    onclick?: (e: MouseEvent) => void;
    ondblclick?: (e: MouseEvent) => void;
    oncontextmenu?: (e: MouseEvent) => void;
    onToggleStar?: () => void;
    trailing?: Snippet;
  } = $props();

  const activelyPlaying = $derived(playing && player.state.isPlaying);
  const fmtBadge = $derived.by(() => {
    if (!song?.suffix) return null;
    const ext = song.suffix.toUpperCase();
    return song.bitRate ? `${ext} ${song.bitRate}k` : ext;
  });
</script>

<div
  class="row"
  class:selected
  class:playing
  style:height="{showArtist ? 48 : 42}px"
  role="row"
  tabindex="0"
  aria-selected={selected}
  {onclick}
  {ondblclick}
  onkeydown={(e) => {
    if (e.target !== e.currentTarget) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      e.currentTarget.click();
    }
  }}
  oncontextmenu={(e) => {
    if (!oncontextmenu) return;
    e.preventDefault();
    oncontextmenu(e);
  }}
>
  <span class="num">
    {#if playing}
      <span class="eq" class:paused={!activelyPlaying} aria-hidden="true">
        <span></span><span></span><span></span>
      </span>
    {:else}
      <span class="num-val">{index != null ? index + 1 : (song?.track ?? '·')}</span>
      <span class="play-hover" aria-hidden="true"><Icon name="play" size={11} color="var(--color-text-primary)" /></span>
    {/if}
  </span>
  <span class="main">
    {#if song}
      <span class="title">{song.title}</span>
      {#if showArtist && song.artist}<span class="artist">{song.artist}</span>{/if}
    {:else}
      <span class="skeleton"></span>
    {/if}
  </span>
  {#if song}
    {#if fmtBadge}<span class="fmt">{fmtBadge}</span>{/if}
    <button
      type="button"
      class="star"
      class:liked={starred}
      aria-label={starred ? 'Unstar' : 'Star'}
      onclick={(e) => {
        e.stopPropagation();
        onToggleStar?.();
      }}
    >
      <Icon name={starred ? 'heart' : 'heart_border'} size={14} color={starred ? 'var(--color-favorite)' : 'currentColor'} />
    </button>
    {@render trailing?.()}
    {#if song.duration != null}<span class="dur">{formatDuration(song.duration)}</span>{/if}
  {/if}
</div>

<style>
  .row {
    display: flex;
    align-items: center;
    margin: 0 12px;
    padding: 0 12px;
    border-radius: 8px;
    outline: none;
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
    width: 28px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 12px;
    color: var(--color-text-secondary);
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
    height: 12px;
  }
  .eq span {
    width: 2.5px;
    background: var(--color-accent);
    border-radius: 1.5px;
    animation: eq-bar 0.85s ease-in-out infinite alternate;
  }
  .eq span:nth-child(1) {
    height: 5px;
    animation-delay: 0s;
  }
  .eq span:nth-child(2) {
    height: 11px;
    animation-delay: 0.25s;
  }
  .eq span:nth-child(3) {
    height: 7px;
    animation-delay: 0.45s;
  }
  .eq.paused span {
    animation: none;
    height: 4px;
  }
  @keyframes eq-bar {
    0% {
      height: 3px;
    }
    100% {
      height: 12px;
    }
  }
  .main {
    flex: 1;
    min-width: 0;
    margin-left: 12px;
    display: flex;
    flex-direction: column;
    justify-content: center;
  }
  .title,
  .artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title {
    font-size: 13px;
    font-weight: 500;
  }
  .playing .title {
    color: var(--color-accent);
    font-weight: 600;
  }
  .artist {
    font-size: 11.5px;
    color: var(--color-text-secondary);
  }
  .fmt {
    flex: none;
    font-size: 10px;
    color: var(--color-text-tertiary);
    padding: 1px 6px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.04);
    margin-right: 8px;
    font-variant-numeric: tabular-nums;
  }
  .skeleton {
    width: 40%;
    height: 10px;
    border-radius: 4px;
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.04) 25%, rgba(255, 255, 255, 0.09) 50%, rgba(255, 255, 255, 0.04) 75%);
    background-size: 200% 100%;
    animation: dapper-shimmer 1.6s ease-in-out infinite;
  }
  .star {
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 6px;
    background: none;
    padding: 0;
    display: grid;
    place-items: center;
    color: var(--color-text-tertiary);
    opacity: 0;
    cursor: pointer;
    transition:
      opacity var(--dur-fast) ease,
      color var(--dur-fast) ease,
      transform var(--dur-fast) var(--ease-out);
  }
  .row:hover .star,
  .star.liked,
  .star:focus-visible {
    opacity: 1;
  }
  .star:hover {
    color: var(--color-favorite);
    transform: scale(1.14);
  }
  .dur {
    width: 42px;
    text-align: right;
    font-size: 12px;
    color: var(--color-text-secondary);
    font-variant-numeric: tabular-nums;
  }
</style>
