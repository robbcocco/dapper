import type { UnlistenFn } from '@tauri-apps/api/event';
import * as api from '../api';
import { toAppError } from '../ipc';
import type { PlayerPosition, PlayerState, Song } from '../types';
import { toast } from './toast.svelte';

const idle: PlayerState = {
  currentSong: null,
  queueLen: 0,
  currentIndex: -1,
  isPlaying: false,
  isBuffering: false,
  durationMs: 0,
  volume: 1,
  isShuffled: false,
  repeatMode: 'none',
  errorMessage: null,
};

const VOLUME_THROTTLE_MS = 50;
const VOLUME_ECHO_GRACE_MS = 250;

/**
 * Mirror of the backend player (playback_notifier.dart). `state` follows `player-state`,
 * `queue` follows `player-queue` (only emitted when the queue changes), and `position`
 * follows the ~4 Hz `player-position` ticks separately. Uses `$state.raw` so large queues
 * are never deep-proxied.
 */
class PlayerStore {
  state = $state.raw<PlayerState>(idle);
  queue = $state.raw<Song[]>([]);
  position = $state.raw<PlayerPosition>({ positionMs: 0, durationMs: 0 });

  #volumeTimer: ReturnType<typeof setTimeout> | undefined;
  #pendingVolume: number | null = null;
  #lastVolumeSentAt = 0;
  #volumeLockUntil = 0;

  hasPrevious = $derived(this.state.currentIndex > 0 || this.state.repeatMode === 'all');
  hasNext = $derived(
    this.state.currentIndex < this.state.queueLen - 1 || this.state.repeatMode === 'all',
  );
  /** Ticks carry the decoder's duration; fall back to the state's until the first tick. */
  durationMs = $derived(this.position.durationMs > 0 ? this.position.durationMs : this.state.durationMs);

  toggle = (): void => run(api.playerToggle());
  next = (): void => run(api.playerNext());
  previous = (): void => run(api.playerPrevious());
  jump = (index: number): void => run(api.playerJump(index));
  toggleShuffle = (): void => run(api.playerToggleShuffle());
  cycleRepeat = (): void => run(api.playerCycleRepeat());

  seek = (positionMs: number): void => {
    this.position = { ...this.position, positionMs };
    run(api.playerSeek(Math.round(positionMs)));
  };

  /**
   * Applied locally first so the slider tracks the drag smoothly, with throttled IPC
   * (~20 Hz) and brief echo suppression so stale backend volume events don't snap the thumb back.
   */
  setVolume = (volume: number): void => {
    this.state = { ...this.state, volume };
    const now = Date.now();
    this.#volumeLockUntil = now + VOLUME_ECHO_GRACE_MS;
    this.#pendingVolume = volume;
    const elapsed = now - this.#lastVolumeSentAt;
    if (elapsed >= VOLUME_THROTTLE_MS) {
      this.#flushVolume();
    } else if (this.#volumeTimer === undefined) {
      this.#volumeTimer = setTimeout(() => {
        this.#volumeTimer = undefined;
        this.#flushVolume();
      }, VOLUME_THROTTLE_MS - elapsed);
    }
  };

  #flushVolume(): void {
    if (this.#pendingVolume === null) return;
    const v = this.#pendingVolume;
    this.#pendingVolume = null;
    this.#lastVolumeSentAt = Date.now();
    run(api.playerSetVolume(v));
  }

  /** Applies an incoming backend state snapshot, preserving local slider volume while dragging. */
  applyBackendState(s: PlayerState): void {
    const songChanged = s.currentSong?.id !== this.state.currentSong?.id;
    const volume = Date.now() < this.#volumeLockUntil ? this.state.volume : s.volume;
    this.state = volume === s.volume ? s : { ...s, volume };
    if (songChanged) this.position = { positionMs: 0, durationMs: s.durationMs };
  }
}

function run(p: Promise<void>): void {
  p.catch((e: unknown) => toast(toAppError(e).message, { kind: 'error' }));
}

export const player = new PlayerStore();

/** Subscribes to the player events; returns the unsubscriber. Called once by the shell. */
export function startPlayerSync(): () => void {
  let disposed = false;
  let statePushed = false;
  let queuePushed = false;
  let positionPushed = false;
  const subs: Promise<UnlistenFn>[] = [
    api.onPlayerState((s) => {
      statePushed = true;
      player.applyBackendState(s);
    }),
    api.onPlayerQueue((q) => {
      queuePushed = true;
      player.queue = q;
    }),
    api.onPlayerPosition((p) => {
      positionPushed = true;
      player.position = p;
    }),
  ];
  api
    .playerState()
    .then(({ state, queue, position }) => {
      // Events that raced the initial fetch are newer; keep them.
      if (disposed) return;
      if (!statePushed) player.state = state;
      if (!queuePushed) player.queue = queue;
      if (!positionPushed && !statePushed) player.position = position;
    })
    .catch((e: unknown) => console.warn('player: initial state failed', e));
  return () => {
    disposed = true;
    subs.forEach((s) => void s.then((un) => un()));
  };
}
