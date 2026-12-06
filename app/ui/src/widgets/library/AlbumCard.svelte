<script lang="ts">
  import CoverArt from '../CoverArt.svelte';
  import Icon from '../Icon.svelte';
  import SyncDot, { type SyncState } from '../SyncDot.svelte';
  import { showContextMenu } from '../../lib/menu';
  import type { Album } from '../../lib/types';
  import { devices } from '../../lib/stores/devices.svelte';
  import { openAlbum } from '../../lib/stores/library-nav.svelte';
  import { fetchAlbum, playAlbum, transferAlbum, transferLabel } from './actions';
  import { showAddToPlaylistDialog, showAlbumInfoDialog } from './dialogs';
  import { libraryStatus } from './status.svelte';

  /**
   * Album card with hover lift, quick-play/quick-transfer overlay, sync pill, and context menu.
   * `plain` drops the dot, overlay actions, and menu (genres grid).
   */
  let { album, width, plain = false }: { album: Album | null; width: number; plain?: boolean } = $props();

  const dot = $derived.by((): { state: SyncState; pulse: boolean; label: string } | null => {
    if (plain || !album) return null;
    const q = libraryStatus.albumQueue(album.id);
    if (q.active || q.queued) return { state: 'queued', pulse: q.active, label: q.active ? 'Syncing' : 'Queued' };
    const s = devices.selected ? libraryStatus.albumSync[album.id] : undefined;
    if (s === 'full') return { state: 'full', pulse: false, label: 'On DAP' };
    if (s === 'partial') return { state: 'partial', pulse: false, label: 'Partial' };
    return null;
  });

  async function oncontextmenu(e: MouseEvent): Promise<void> {
    e.preventDefault();
    if (plain || !album) return;
    const a = album;
    const devs = devices.list;
    const result = await showContextMenu(
      [
        { id: 'open', label: 'Open Album' },
        { id: 'play', label: 'Play Album' },
        ...devs.map((d) => ({ id: `transfer:${d.path}`, label: transferLabel(devs, d, 'Album') })),
        { id: 'playlist', label: 'Add to Playlist' },
        { id: 'info', label: 'Get Info' },
      ],
      { x: e.clientX, y: e.clientY },
    );
    if (result === null) return;
    if (result === 'open') openAlbum(a.id);
    else if (result === 'play') playAlbum(a.id);
    else if (result.startsWith('transfer:')) transferAlbum(result.slice('transfer:'.length), a.id);
    else if (result === 'playlist') {
      const full = await fetchAlbum(a.id);
      if (full) showAddToPlaylistDialog(full.songs.map((s) => s.id));
    } else if (result === 'info') {
      const full = await fetchAlbum(a.id);
      if (full) showAlbumInfoDialog(full);
    }
  }
</script>

{#if album}
  <div class="wrap" style:width="{width}px">
    <button
      type="button"
      class="card"
      style:width="{width}px"
      onclick={() => openAlbum(album.id)}
      oncontextmenu={(e) => void oncontextmenu(e)}
    >
      <span class="cover">
        <CoverArt coverArtId={album.coverArtId} size={300} radius={10} display="{width}px" />
        {#if dot}
          <span class="dot" title={dot.label}>
            <SyncDot state={dot.state} pulse={dot.pulse} size={7} />
            <span class="dot-label">{dot.label}</span>
          </span>
        {/if}
      </span>
      <span class="name">{album.name}</span>
      {#if album.artist || album.year != null}
        <span class="sub">
          <span class="artist">{album.artist ?? ''}</span>
          {#if album.year != null}<span class="year">{album.year}</span>{/if}
        </span>
      {/if}
    </button>

    {#if !plain}
      <div class="overlay" style:height="{width}px">
        <button
          type="button"
          class="ov-play"
          title="Play album"
          aria-label="Play {album.name}"
          onclick={(e) => {
            e.stopPropagation();
            playAlbum(album.id);
          }}
        >
          <Icon name="play" size={14} color="#fff" />
        </button>
        {#if devices.selected}
          {@const dev = devices.selected}
          <button
            type="button"
            class="ov-xfer"
            title="Transfer to {dev.label}"
            aria-label="Transfer {album.name} to {dev.label}"
            onclick={(e) => {
              e.stopPropagation();
              transferAlbum(dev.path, album.id);
            }}
          >
            <Icon name="download" size={13} color="#fff" />
          </button>
        {/if}
      </div>
    {/if}
  </div>
{:else}
  <div class="card" style:width="{width}px">
    <span class="skeleton" style:height="{width}px"></span>
    <span class="skel-line"></span>
    <span class="skel-line short"></span>
  </div>
{/if}

<style>
  .wrap {
    position: relative;
  }
  .card {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    padding: 0;
    border: none;
    background: none;
    font: inherit;
    text-align: left;
    color: inherit;
    cursor: pointer;
  }
  .cover {
    position: relative;
    display: block;
    border-radius: 10px;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.32);
    transition:
      transform var(--dur-med) var(--ease-out),
      box-shadow var(--dur-med) ease;
  }
  .wrap:hover .cover {
    transform: translateY(-3px);
    box-shadow: 0 14px 28px rgba(0, 0, 0, 0.48);
  }
  .dot {
    position: absolute;
    right: 7px;
    top: 7px;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 6px;
    border-radius: 99px;
    background: rgba(16, 16, 20, 0.76);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
    border: 1px solid rgba(255, 255, 255, 0.12);
    pointer-events: none;
  }
  .dot-label {
    font-size: 9.5px;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.9);
    letter-spacing: 0.15px;
  }
  .overlay {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    border-radius: 10px;
    background: linear-gradient(to top, rgba(0, 0, 0, 0.62) 0%, rgba(0, 0, 0, 0.1) 46%, transparent 100%);
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    padding: 10px;
    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-med) ease,
      transform var(--dur-med) var(--ease-out);
  }
  .wrap:hover .overlay,
  .wrap:focus-within .overlay {
    opacity: 1;
    transform: translateY(-3px);
  }
  .ov-play,
  .ov-xfer {
    pointer-events: auto;
    border-radius: 50%;
    display: grid;
    place-items: center;
    cursor: pointer;
    transform: translateY(4px) scale(0.94);
    transition:
      transform var(--dur-med) var(--ease-out),
      background var(--dur-fast) ease;
  }
  .wrap:hover .ov-play,
  .wrap:hover .ov-xfer,
  .wrap:focus-within .ov-play,
  .wrap:focus-within .ov-xfer {
    transform: translateY(0) scale(1);
  }
  .ov-play {
    width: 34px;
    height: 34px;
    border: none;
    background: rgba(10, 132, 255, 0.94);
    box-shadow: 0 4px 14px rgba(10, 132, 255, 0.45);
  }
  .ov-play:hover {
    background: var(--color-accent-hover);
    transform: scale(1.07);
  }
  .ov-xfer {
    width: 28px;
    height: 28px;
    border: 1px solid rgba(255, 255, 255, 0.18);
    background: rgba(20, 20, 24, 0.76);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
  }
  .ov-xfer:hover {
    background: rgba(255, 255, 255, 0.22);
    transform: scale(1.07);
  }
  .name,
  .artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .name {
    margin-top: 8px;
    font-size: 12.5px;
    font-weight: 600;
    color: var(--color-text-primary);
  }
  .sub {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    margin-top: 2px;
  }
  .artist {
    font-size: 11.5px;
    color: var(--color-text-secondary);
  }
  .year {
    flex: none;
    font-size: 11px;
    color: var(--color-text-tertiary);
    font-variant-numeric: tabular-nums;
  }
  .skeleton {
    border-radius: 10px;
    background: linear-gradient(90deg, rgba(255, 255, 255, 0.04) 25%, rgba(255, 255, 255, 0.08) 50%, rgba(255, 255, 255, 0.04) 75%);
    background-size: 200% 100%;
    animation: dapper-shimmer 1.6s ease-in-out infinite;
  }
  .skel-line {
    height: 10px;
    margin-top: 9px;
    width: 75%;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.05);
  }
  .skel-line.short {
    margin-top: 5px;
    width: 48%;
  }
</style>
