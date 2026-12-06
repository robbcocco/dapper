<script lang="ts">
  import Button from '../../widgets/Button.svelte';
  import CoverArt from '../../widgets/CoverArt.svelte';
  import ErrorRetry from '../../widgets/ErrorRetry.svelte';
  import Icon from '../../widgets/Icon.svelte';
  import IconButton from '../../widgets/IconButton.svelte';
  import Spinner from '../../widgets/Spinner.svelte';
  import VirtualList from '../../widgets/VirtualList.svelte';
  import SongRow from '../../widgets/library/SongRow.svelte';
  import SongSyncDot from '../../widgets/library/SongSyncDot.svelte';
  import SelectionActionBar from '../../widgets/library/SelectionActionBar.svelte';
  import { playSongs, transferAlbum } from '../../widgets/library/actions';
  import { showAddToPlaylistDialog, showAlbumInfoDialog } from '../../widgets/library/dialogs';
  import { Resource } from '../../widgets/library/resource.svelte';
  import { SongPresence } from '../../widgets/library/status.svelte';
  import * as api from '../../lib/api';
  import type { Album } from '../../lib/types';
  import { devices } from '../../lib/stores/devices.svelte';
  import { closeAlbum, libraryNav } from '../../lib/stores/library-nav.svelte';
  import { selectedSection, SidebarSection } from '../../lib/stores/navigation.svelte';
  import { selection, selectAllShortcut } from '../../lib/stores/selection.svelte';
  import { session } from '../../lib/stores/session.svelte';

  /** Album detail view with ambient cover glow, breadcrumb bar, and audio specs. */
  let { albumId }: { albumId: string } = $props();

  const album = new Resource<Album>((id) => api.albumGet(id), () => albumId);
  const songs = $derived(album.value?.songs ?? []);
  const scope = $derived(`album:${albumId}`);
  const ids = $derived(songs.map((s) => s.id));
  const presence = new SongPresence(() => ids);

  // Reset selection when navigating between albums.
  $effect(() => selection.setScope(scope));
  $effect(() => selectAllShortcut(scope, () => ids));

  const transferText = $derived(
    devices.list.length === 0 ? 'No device connected' : devices.selected === null ? 'Select a device' : 'Transfer',
  );

  const ambientUrl = $derived(
    album.value?.coverArtId && session.serverId ? api.coverUrl(session.serverId, album.value.coverArtId, 160) : null,
  );

  const audioSpec = $derived.by(() => {
    const first = songs[0];
    if (!first?.suffix) return null;
    const ext = first.suffix.toUpperCase();
    const lossless = ['FLAC', 'ALAC', 'WAV', 'AIFF', 'WV', 'APE', 'DSF', 'DFF'].includes(ext);
    const label = first.bitRate ? `${ext} · ${first.bitRate} kbps` : ext;
    return { label, lossless };
  });

  function goToArtist(artistId: string | null): void {
    libraryNav.albumId = null;
    if (artistId !== null) libraryNav.artistId = artistId;
    selectedSection.value = SidebarSection.artists;
  }

  function fmtAlbumDuration(secs: number): string | null {
    if (secs <= 0) return null;
    const h = Math.floor(secs / 3600);
    const m = Math.round((secs % 3600) / 60);
    return h > 0 ? `${h}h ${m}m` : `${m} min`;
  }

  function metaLine(a: Album): string {
    return [
      a.year != null ? String(a.year) : null,
      a.genre,
      `${a.songCount} ${a.songCount === 1 ? 'song' : 'songs'}`,
      fmtAlbumDuration(a.duration),
    ]
      .filter(Boolean)
      .join(' · ');
  }
</script>

{#if album.value}
  {@const a = album.value}
  <div class="detail">
    <VirtualList count={songs.length} rowHeight={42}>
      {#snippet header()}
        <header class="hero-wrap">
          {#if ambientUrl}
            <div class="ambient" style:background-image="url('{ambientUrl}')"></div>
          {/if}
          <div class="crumb" data-tauri-drag-region>
            <button type="button" class="back-pill" aria-label="Back" onclick={closeAlbum}>
              <Icon name="chevron_left" size={14} />
              <span>Back</span>
            </button>
            {#if a.artist}
              <span class="slash">/</span>
              <span class="crumb-artist">{a.artist}</span>
            {/if}
          </div>
          <div class="head">
            <div class="cover-shadow">
              <CoverArt coverArtId={a.coverArtId} size={340} radius={12} display="168px" />
            </div>
            <div class="meta">
              {#if audioSpec}
                <div class="eyebrow">
                  <span class="badge" class:lossless={audioSpec.lossless}>{audioSpec.label}</span>
                </div>
              {/if}
              <h1>{a.name}</h1>
              {#if a.artist}
                <button type="button" class="artist" onclick={() => goToArtist(a.artistId)}>{a.artist}</button>
              {/if}
              <div class="sub">{metaLine(a)}</div>
              <div class="actions">
                {#if songs.length > 0}
                  <Button variant="primary" icon="play" onclick={() => playSongs(songs, 0)}>Play</Button>
                {/if}
                <Button
                  icon="download"
                  disabled={songs.length === 0 || devices.selected === null}
                  onclick={() => devices.selected && transferAlbum(devices.selected.path, a.id)}>{transferText}</Button
                >
                <IconButton
                  icon="playlist_add"
                  size={18}
                  label="Add album to playlist"
                  disabled={songs.length === 0}
                  onclick={() => showAddToPlaylistDialog(ids)}
                />
                <IconButton icon="info" size={18} label="Get Info" onclick={() => showAlbumInfoDialog(a)} />
              </div>
            </div>
          </div>
        </header>
        <div class="list-gap"></div>
      {/snippet}
      {#snippet row(i: number)}
        {@const s = songs[i]!}
        <SongRow song={s} scopeKey={scope} allSongs={songs} onTap={() => playSongs(songs, i)}>
          {#snippet trailing()}<SongSyncDot songId={s.id} onDevice={presence.has(s.id)} />{/snippet}
        </SongRow>
      {/snippet}
    </VirtualList>
    <div class="bar"><SelectionActionBar scopeKey={scope} allSongs={songs} /></div>
  </div>
{:else if album.error}
  <ErrorRetry error={album.error} onRetry={() => album.retry()} />
{:else}
  <div class="center"><Spinner /></div>
{/if}

<style>
  .detail {
    position: relative;
    height: 100%;
  }
  .hero-wrap {
    position: relative;
    padding: 16px 28px 24px;
    border-bottom: 1px solid var(--color-border-subtle);
    overflow: hidden;
  }
  .ambient {
    position: absolute;
    inset: -40px -20px -20px;
    background-size: cover;
    background-position: center;
    filter: blur(56px) saturate(1.5);
    opacity: 0.22;
    transform: scale(1.15);
    pointer-events: none;
  }
  .crumb {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
    margin-bottom: 18px;
    font-size: 12px;
    color: var(--color-text-secondary);
  }
  .back-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 10px 0 6px;
    border-radius: 7px;
    border: 1px solid var(--color-border-subtle);
    background: rgba(255, 255, 255, 0.06);
    color: var(--color-text-primary);
    font: inherit;
    font-size: 12px;
    font-weight: 500;
    cursor: pointer;
    transition: background var(--dur-fast) ease;
  }
  .back-pill:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .slash {
    color: var(--color-text-tertiary);
  }
  .crumb-artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .head {
    position: relative;
    display: flex;
    align-items: flex-end;
    gap: 24px;
  }
  .cover-shadow {
    flex: none;
    border-radius: 12px;
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.52);
  }
  .meta {
    flex: 1;
    min-width: 0;
    padding-bottom: 2px;
  }
  .eyebrow {
    margin-bottom: 6px;
  }
  .badge {
    display: inline-block;
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.35px;
    padding: 2px 7px;
    border-radius: 5px;
    background: rgba(255, 255, 255, 0.09);
    border: 1px solid rgba(255, 255, 255, 0.1);
    color: var(--color-text-primary);
  }
  .badge.lossless {
    background: rgba(255, 214, 10, 0.12);
    border-color: rgba(255, 214, 10, 0.28);
    color: var(--color-rating);
  }
  h1 {
    margin: 0;
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.5px;
    line-height: 1.15;
  }
  .artist {
    margin-top: 4px;
    padding: 0;
    border: none;
    background: none;
    font: inherit;
    font-size: 15px;
    font-weight: 500;
    color: var(--color-accent);
    cursor: pointer;
  }
  .artist:hover {
    text-decoration: underline;
  }
  .sub {
    margin-top: 5px;
    font-size: 12.5px;
    color: var(--color-text-secondary);
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 16px;
  }
  .list-gap {
    height: 10px;
  }
  /* Floats above the shell's bottom player bar, which overlays page content. */
  .bar {
    position: absolute;
    left: 0;
    right: 0;
    bottom: var(--scroll-bottom-inset);
    pointer-events: none;
  }
  .center {
    height: 100%;
    display: grid;
    place-items: center;
  }
</style>
