<script lang="ts">
  import * as api from '../../lib/api';
  import type { Playlist } from '../../lib/types';
  import { devices } from '../../lib/stores/devices.svelte';
  import { playlists } from '../../lib/stores/playlists.svelte';
  import { selectionNav } from '../../lib/stores/selection-nav.svelte';
  import { selectAllShortcut, selection } from '../../lib/stores/selection.svelte';
  import Button from '../../widgets/Button.svelte';
  import CoverArt from '../../widgets/CoverArt.svelte';
  import ErrorRetry from '../../widgets/ErrorRetry.svelte';
  import Icon from '../../widgets/Icon.svelte';
  import IconButton from '../../widgets/IconButton.svelte';
  import Spinner from '../../widgets/Spinner.svelte';
  import SyncDot from '../../widgets/SyncDot.svelte';
  import VirtualList from '../../widgets/VirtualList.svelte';
  import { session } from '../../lib/stores/session.svelte';
  import { toSafeFilename } from '../../widgets/device/preview';
  import SongRow from '../../widgets/library/SongRow.svelte';
  import SongSyncDot from '../../widgets/library/SongSyncDot.svelte';
  import SelectionActionBar from '../../widgets/library/SelectionActionBar.svelte';
  import { attempt, playSongs } from '../../widgets/library/actions';
  import { pickDevicePath, showAddToPlaylistDialog } from '../../widgets/library/dialogs';
  import { libraryStatus, SongPresence } from '../../widgets/library/status.svelte';

  let { playlistId }: { playlistId: string } = $props();

  let playlist = $state<Playlist | null>(null);
  let error = $state<unknown>(null);
  let reload = $state(0);
  let removing = $state(false);

  async function removeAt(playlistId: string, index: number): Promise<void> {
    if (removing || !playlist) return;
    removing = true;
    const prev = playlist;
    const removed = prev.songs[index];
    playlist = {
      ...prev,
      songs: prev.songs.filter((_, j) => j !== index),
      songCount: Math.max(0, prev.songCount - 1),
      duration: Math.max(0, prev.duration - (removed?.duration ?? 0)),
    };
    try {
      await playlists.removeSong(playlistId, index);
    } catch {
      playlist = prev;
    } finally {
      removing = false;
    }
  }

  // Refetch on open, retry, and every playlist mutation / library change.
  $effect(() => {
    void playlists.revision;
    void reload;
    let stale = false;
    error = null;
    api
      .playlistGet(playlistId)
      .then((p) => {
        if (!stale) playlist = p;
      })
      .catch((e: unknown) => {
        if (!stale) error = e;
      });
    return () => (stale = true);
  });

  const songs = $derived(playlist?.songs ?? []);
  const ids = $derived(songs.map((s) => s.id));
  const scopeKey = $derived(`playlist:${playlistId}`);

  $effect(() => selection.setScope(scopeKey));
  $effect(() => selectAllShortcut(scopeKey, () => ids));

  const presence = new SongPresence(() => ids);

  // playlistExistsOnDevice: <device>/<playlistFolder>/<name.toSafeFilename()>.m3u on the selected device.
  let onDevice = $state(false);
  $effect(() => {
    const path = devices.selected?.path ?? null;
    const name = playlist?.name ?? null;
    void libraryStatus.manifestRev;
    if (path === null || name === null) {
      onDevice = false;
      return;
    }
    let stale = false;
    const file = `${toSafeFilename(name)}.m3u`;
    api
      .deviceSettingsGet(path)
      .then((s) => api.deviceBrowse(path, s.playlistFolder))
      .then((entries) => {
        if (!stale) onDevice = entries.some((e) => !e.isDir && e.name === file);
      })
      .catch(() => {
        // A missing playlist folder means nothing has been synced yet.
        if (!stale) onDevice = false;
      });
    return () => (stale = true);
  });

  function fmtDuration(s: number): string {
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    return h > 0 ? `${h}h ${m}m` : `${m}m`;
  }

  async function sync(p: Playlist): Promise<void> {
    const path = await pickDevicePath(devices.list);
    if (path === null) return;
    void attempt(api.transferEnqueuePlaylist(path, p.id), 'Could not queue playlist');
  }

  const ambientUrl = $derived(
    playlist?.coverArtId && session.serverId ? api.coverUrl(session.serverId, playlist.coverArtId, 160) : null,
  );
</script>

{#if playlist}
  {@const p = playlist}
  <div class="detail">
    <VirtualList count={songs.length} rowHeight={48}>
      {#snippet header()}
        <div class="hero-wrap">
          {#if ambientUrl}
            <div class="ambient" style:background-image="url('{ambientUrl}')"></div>
          {/if}
          <div class="crumb" data-tauri-drag-region>
            <button
              type="button"
              class="back-pill"
              aria-label="Back"
              onclick={() => (selectionNav.selectedPlaylistId = null)}
            >
              <Icon name="chevron_left" size={14} />
              <span>Playlists</span>
            </button>
          </div>
          <div class="header">
            <div class="cover-shadow">
              <CoverArt coverArtId={p.coverArtId} size={320} display="152px" radius={12} />
            </div>
            <div class="info">
              <h1>{p.name}</h1>
              <div class="meta">{p.songCount} songs · {fmtDuration(p.duration)}</div>
              {#if onDevice}
                <div class="on-device"><SyncDot state="full" /> Playlist on device</div>
              {/if}
              <div class="actions">
                {#if songs.length > 0}
                  <Button variant="primary" icon="play" onclick={() => playSongs(songs, 0)}>Play</Button>
                {/if}
                <Button
                  icon={onDevice ? 'sync' : 'download'}
                  disabled={songs.length === 0 || devices.list.length === 0}
                  onclick={() => void sync(p)}
                >
                  {devices.list.length === 0 ? 'No device connected' : onDevice ? 'Re-sync' : 'Sync Playlist'}
                </Button>
                <IconButton
                  label="Add songs to playlist"
                  icon="playlist_add"
                  size={18}
                  color="var(--color-text-secondary)"
                  onclick={() => showAddToPlaylistDialog(ids)}
                />
              </div>
            </div>
          </div>
        </div>
        <div class="list-gap"></div>
      {/snippet}
      {#snippet row(i)}
        {@const song = songs[i]!}
        <SongRow
          {song}
          index={i}
          showArtist
          {scopeKey}
          allSongs={songs}
          onTap={() => playSongs(songs, i)}
          onRemove={removing ? undefined : () => void removeAt(p.id, i)}
        >
          {#snippet trailing()}
            <SongSyncDot songId={song.id} onDevice={presence.has(song.id)} />
          {/snippet}
        </SongRow>
      {/snippet}
    </VirtualList>
    <div class="bar"><SelectionActionBar {scopeKey} allSongs={songs} /></div>
  </div>
{:else if error !== null}
  <ErrorRetry {error} onRetry={() => reload++} />
{:else}
  <div class="center"><Spinner size={28} /></div>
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
    margin-bottom: 16px;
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
  .header {
    position: relative;
    display: flex;
    align-items: flex-end;
    gap: 24px;
  }
  .cover-shadow {
    flex: none;
    border-radius: 12px;
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.5);
  }
  .info {
    flex: 1;
    min-width: 0;
    padding-bottom: 2px;
  }
  h1 {
    margin: 0;
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.5px;
    color: var(--color-text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .meta {
    margin-top: 5px;
    font-size: 12.5px;
    color: var(--color-text-secondary);
  }
  .on-device {
    display: flex;
    align-items: center;
    gap: 5px;
    margin-top: 6px;
    font-size: 11.5px;
    font-weight: 500;
    color: var(--color-success);
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 14px;
  }
  .list-gap {
    height: 10px;
  }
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
