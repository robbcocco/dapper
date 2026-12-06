<script lang="ts">
  import CoverArt from '../../widgets/CoverArt.svelte';
  import Icon from '../../widgets/Icon.svelte';
  import { inspector } from '../../lib/stores/inspector.svelte';
  import { goToAlbum, goToArtist } from '../../lib/stores/library-nav.svelte';
  import { player } from '../../lib/stores/player.svelte';
  import { starred } from '../../lib/stores/starred.svelte';

  const song = $derived(player.state.currentSong);
  const isStarred = $derived(song !== null && starred.has(song.id));
  const lyricsOpen = $derived(inspector.tab === 'lyrics');
  const codec = $derived(song?.suffix ? song.suffix.toUpperCase() : null);

  function openSongAlbum(): void {
    if (song?.albumId) goToAlbum(song.albumId);
  }
  function openSongArtist(): void {
    if (song?.artistId) goToArtist(song.artistId);
  }
</script>

<div class="now-playing">
  <button
    type="button"
    class="cover-btn"
    disabled={!song?.albumId}
    title={song?.album ? `Go to ${song.album}` : undefined}
    onclick={openSongAlbum}
  >
    <CoverArt coverArtId={song?.coverArtId} size={96} radius={8} display="46px" />
  </button>
  <div class="text">
    {#if song?.albumId}
      <button type="button" class="title playing link" onclick={openSongAlbum}>{song.title}</button>
    {:else}
      <span class="title" class:playing={song !== null}>{song?.title ?? 'Not Playing'}</span>
    {/if}
    {#if song?.artist || codec}
      <div class="sub-line">
        {#if song?.artist}
          {#if song.artistId}
            <button type="button" class="artist link" onclick={openSongArtist}>{song.artist}</button>
          {:else}
            <span class="artist">{song.artist}</span>
          {/if}
        {/if}
        {#if codec}
          <span class="codec">{codec}</span>
        {/if}
      </div>
    {/if}
  </div>
  {#if song}
    <div class="glyphs">
      <button
        type="button"
        class="glyph"
        class:starred={isStarred}
        title={isStarred ? 'Remove from favorites' : 'Add to favorites'}
        aria-label={isStarred ? 'Unstar' : 'Star'}
        onclick={() => void starred.toggle(song.id)}
      >
        <Icon name={isStarred ? 'heart' : 'heart_border'} size={15} />
      </button>
      <button
        type="button"
        class="glyph lyrics"
        class:active={lyricsOpen}
        title="Lyrics"
        aria-label="Lyrics"
        onclick={() => inspector.toggle('lyrics')}
      >
        <Icon name="lyrics" size={15} />
      </button>
    </div>
  {/if}
</div>

<style>
  .now-playing {
    height: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 0 8px;
    min-width: 0;
  }
  .cover-btn {
    padding: 0;
    border: none;
    background: none;
    border-radius: 8px;
    flex: none;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.36);
    cursor: pointer;
    transition: transform var(--dur-fast) var(--ease-out);
  }
  .cover-btn:not(:disabled):hover {
    transform: scale(1.04);
  }
  .cover-btn:disabled {
    cursor: default;
  }
  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 2px;
  }
  .title,
  .artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .title {
    font-size: 12.5px;
    color: var(--color-text-secondary);
    text-align: left;
  }
  .title.playing {
    font-weight: 600;
    color: var(--color-text-primary);
  }
  .sub-line {
    display: flex;
    align-items: center;
    gap: 5px;
    min-width: 0;
  }
  .artist {
    font-size: 11px;
    color: var(--color-text-secondary);
    text-align: left;
  }
  .link {
    border: none;
    background: none;
    padding: 0;
    font-family: inherit;
    max-width: 100%;
    cursor: pointer;
  }
  .link:hover {
    text-decoration: underline;
    color: var(--color-text-primary);
  }
  .codec {
    flex: none;
    font-size: 9px;
    font-weight: 600;
    letter-spacing: 0.35px;
    padding: 1px 4px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.08);
    color: var(--color-text-secondary);
  }
  .glyphs {
    flex: none;
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .glyph {
    flex: none;
    width: 28px;
    height: 28px;
    background: none;
    border: none;
    border-radius: 7px;
    padding: 0;
    display: grid;
    place-items: center;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      color var(--dur-fast) ease,
      transform var(--dur-fast) var(--ease-out);
  }
  .glyph:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--color-text-primary);
  }
  .glyph:active {
    transform: scale(0.9);
  }
  .glyph.starred,
  .glyph.starred:hover {
    color: var(--color-favorite);
  }
  .glyph.active {
    color: var(--color-accent);
    background: var(--color-selection-background);
  }
</style>
