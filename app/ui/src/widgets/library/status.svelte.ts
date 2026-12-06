import { untrack } from 'svelte';
import type { UnlistenFn } from '@tauri-apps/api/event';
import * as api from '../../lib/api';
import type { AlbumSyncStatus, ArtistSyncStatus, QueueItemStatus } from '../../lib/types';
import { devices } from '../../lib/stores/devices.svelte';
import { session } from '../../lib/stores/session.svelte';

const idle: QueueItemStatus = { active: false, queued: false };
const SYNC_DEBOUNCE_MS = 1200;

/**
 * Shared library-row status: transfer-queue membership (queueAlbumStatusProvider /
 * queueSongStatusProvider), selected-device album/artist sync maps (albumFolderSyncProvider /
 * artistSyncProvider), and revision counters pages read to refetch on `library-changed` /
 * `manifest-revision`. Sync maps are only computed while a view watches them.
 */
class LibraryStatus {
  queueAlbums = $state.raw<Record<string, QueueItemStatus>>({});
  queueSongs = $state.raw<Record<string, QueueItemStatus>>({});
  albumSync = $state.raw<Record<string, AlbumSyncStatus>>({});
  artistSync = $state.raw<Record<string, ArtistSyncStatus>>({});
  /** Bumped on every `library-changed`; read inside load effects to refetch. */
  libraryRev = $state(0);
  /** Latest `manifest-revision`. */
  manifestRev = $state(0);
  albumSyncWatchers = $state(0);
  artistSyncWatchers = $state(0);

  albumQueue(id: string): QueueItemStatus {
    return this.queueAlbums[id] ?? idle;
  }
  songQueue(id: string): QueueItemStatus {
    return this.queueSongs[id] ?? idle;
  }

  /**
   * Call from a component `$effect`; returns the release function. Untracked: the
   * counter read inside `++` would otherwise make the caller's effect loop on itself.
   */
  watchAlbumSync(): () => void {
    untrack(() => this.albumSyncWatchers++);
    return () => untrack(() => this.albumSyncWatchers--);
  }
  watchArtistSync(): () => void {
    untrack(() => this.artistSyncWatchers++);
    return () => untrack(() => this.artistSyncWatchers--);
  }
}

export const libraryStatus = new LibraryStatus();

/**
 * Coalesces sync-status walks: at most one IPC call in flight, with a dirty flag
 * so bursts of manifest revisions during bulk transfers don't pile up device walks.
 */
function createSyncLoader<T>(
  fetch: (path: string) => Promise<T>,
  apply: (value: T) => void,
  label: string,
) {
  let inflight = false;
  let dirty = false;
  let activePath: string | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;

  function runNow(path: string): void {
    if (inflight) {
      dirty = true;
      return;
    }
    inflight = true;
    dirty = false;
    fetch(path)
      .then((res) => {
        if (activePath === path) apply(res);
      })
      .catch((e: unknown) => console.warn(`library status: ${label} failed`, e))
      .finally(() => {
        inflight = false;
        if (dirty && activePath !== null) {
          dirty = false;
          schedule(activePath, SYNC_DEBOUNCE_MS);
        }
      });
  }

  function schedule(path: string, delayMs: number): void {
    activePath = path;
    clearTimeout(timer);
    if (delayMs === 0) {
      runNow(path);
    } else {
      timer = setTimeout(() => {
        timer = undefined;
        if (activePath === path) runNow(path);
      }, delayMs);
    }
  }

  function clear(): void {
    activePath = null;
    dirty = false;
    clearTimeout(timer);
    timer = undefined;
  }

  return { schedule, clear };
}

function loadQueue(): void {
  Promise.all([api.queueAlbumStatus(), api.queueSongStatus()])
    .then(([albums, songs]) => {
      libraryStatus.queueAlbums = albums;
      libraryStatus.queueSongs = songs;
    })
    .catch((e: unknown) => console.warn('library status: queue status failed', e));
}

$effect.root(() => {
  const subs: Promise<UnlistenFn>[] = [
    api.onQueueStatus((s) => {
      libraryStatus.queueAlbums = s.albums;
      libraryStatus.queueSongs = s.songs;
    }),
    api.onManifestRevision((rev) => {
      libraryStatus.manifestRev = rev;
    }),
    api.onLibraryChanged(() => {
      libraryStatus.libraryRev++;
    }),
  ];
  $effect(() => {
    void session.serverId;
    loadQueue();
  });

  const albumLoader = createSyncLoader(
    (path) => api.deviceAlbumSync(path),
    (m) => (libraryStatus.albumSync = m),
    'album sync',
  );
  let lastAlbumPath: string | null = null;
  $effect(() => {
    const path = devices.selected?.path ?? null;
    void libraryStatus.manifestRev;
    void libraryStatus.libraryRev;
    if (path === null || libraryStatus.albumSyncWatchers === 0) {
      albumLoader.clear();
      if (path === null) libraryStatus.albumSync = {};
      lastAlbumPath = null;
      return;
    }
    const immediate = path !== lastAlbumPath;
    lastAlbumPath = path;
    albumLoader.schedule(path, immediate ? 0 : SYNC_DEBOUNCE_MS);
  });

  const artistLoader = createSyncLoader(
    (path) => api.deviceArtistSync(path),
    (m) => (libraryStatus.artistSync = m),
    'artist sync',
  );
  let lastArtistPath: string | null = null;
  $effect(() => {
    const path = devices.selected?.path ?? null;
    void libraryStatus.manifestRev;
    void libraryStatus.libraryRev;
    if (path === null || libraryStatus.artistSyncWatchers === 0) {
      artistLoader.clear();
      if (path === null) libraryStatus.artistSync = {};
      lastArtistPath = null;
      return;
    }
    const immediate = path !== lastArtistPath;
    lastArtistPath = path;
    artistLoader.schedule(path, immediate ? 0 : SYNC_DEBOUNCE_MS);
  });

  return () => {
    albumLoader.clear();
    artistLoader.clear();
    subs.forEach((s) => void s.then((un) => un()));
  };
});

/**
 * Per-view on-device presence for a set of songs (songExistsOnDevice). Construct during
 * component init; refetches when the ids, the selected device or a manifest changes.
 */
export class SongPresence {
  #present = $state.raw<Record<string, boolean>>({});

  constructor(ids: () => readonly string[]) {
    $effect(() => {
      const list = [...ids()];
      const path = devices.selected?.path ?? null;
      void libraryStatus.manifestRev;
      if (path === null || list.length === 0) {
        this.#present = {};
        return;
      }
      let stale = false;
      // Coalesce the bursts of range changes a scrolling list produces.
      const timer = setTimeout(() => {
        api
          .deviceSongPresence(path, list)
          .then((m) => {
            if (!stale) this.#present = m;
          })
          .catch((e: unknown) => console.warn('library status: song presence failed', e));
      }, 120);
      return () => {
        stale = true;
        clearTimeout(timer);
      };
    });
  }

  has(id: string): boolean {
    return this.#present[id] === true;
  }
}
