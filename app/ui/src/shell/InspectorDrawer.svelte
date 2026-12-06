<script lang="ts" module>
  import type { Lyrics } from '../lib/types';

  const cache = new Map<string, Lyrics | null>();
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import CoverArt from '../widgets/CoverArt.svelte';
  import ErrorRetry from '../widgets/ErrorRetry.svelte';
  import Icon from '../widgets/Icon.svelte';
  import Spinner from '../widgets/Spinner.svelte';
  import Tabs from '../widgets/Tabs.svelte';
  import VirtualList from '../widgets/VirtualList.svelte';
  import { lyricsGet } from '../lib/api';
  import { inspector, type InspectorTab } from '../lib/stores/inspector.svelte';
  import { player } from '../lib/stores/player.svelte';
  import { session } from '../lib/stores/session.svelte';
  import { fmtDuration } from '../widgets/library/actions';

  const TABS: readonly { value: InspectorTab; label: string }[] = [
    { value: 'lyrics', label: 'Lyrics' },
    { value: 'queue', label: 'Up Next' },
  ];

  const song = $derived(inspector.lyricsSong ?? player.state.currentSong);

  type Load = { kind: 'idle' } | { kind: 'loading' } | { kind: 'error'; error: unknown } | { kind: 'data'; lyrics: Lyrics | null };
  let load = $state<Load>({ kind: 'idle' });
  let attempt = $state(0);

  const key = $derived(song ? `${session.serverId ?? ''}\u0000${song.id}` : '');

  $effect(() => {
    void attempt;
    const s = song;
    const k = key;
    if (inspector.tab !== 'lyrics' || !s) {
      load = { kind: 'idle' };
      return;
    }
    if (cache.has(k)) {
      load = { kind: 'data', lyrics: cache.get(k) ?? null };
      return;
    }
    let live = true;
    load = { kind: 'loading' };
    lyricsGet(s.id).then(
      (lyrics) => {
        cache.set(k, lyrics);
        if (live) load = { kind: 'data', lyrics };
      },
      (error: unknown) => {
        if (live) load = { kind: 'error', error };
      },
    );
    return () => {
      live = false;
    };
  });

  const lyrics = $derived(load.kind === 'data' ? load.lyrics : null);
  const isCurrent = $derived(song !== null && player.state.currentSong?.id === song.id);

  const activeLine = $derived.by(() => {
    if (!lyrics?.synced || !isCurrent) return -1;
    const pos = player.position.positionMs;
    let idx = -1;
    for (let i = 0; i < lyrics.lines.length; i++) {
      const s = lyrics.lines[i]!.startMs;
      if (s === null) continue;
      if (s <= pos) idx = i;
      else break;
    }
    return idx;
  });

  let scroller = $state<HTMLDivElement>();

  $effect(() => {
    const i = activeLine;
    const el = scroller;
    if (i < 0 || !el) return;
    void tick().then(() => {
      const line = el.children[i];
      if (!(line instanceof HTMLElement)) return;
      el.scrollTo({ top: line.offsetTop - el.clientHeight / 3, behavior: 'smooth' });
    });
  });

  const queue = $derived(player.queue);
  const currentIdx = $derived(player.state.currentIndex);
  const upNextOffset = $derived(currentIdx >= 0 ? currentIdx + 1 : 0);
  const upNextCount = $derived(Math.max(0, queue.length - upNextOffset));
</script>

{#if inspector.tab !== null}
  <div
    class="inspector"
    role="dialog"
    aria-label={inspector.tab === 'lyrics' ? 'Lyrics' : 'Up Next'}
  >
    <header class="head" data-tauri-drag-region>
      <Tabs
        value={inspector.tab}
        tabs={TABS}
        onchange={(v) => inspector.open(v)}
      />
      <button type="button" class="close-btn" aria-label="Close" onclick={() => inspector.close()}>
        <span class="sr-close">Close</span>
        <Icon name="close" size={14} />
      </button>
    </header>

    {#if inspector.tab === 'lyrics'}
      <div class="lyrics">
        {#if song}
          <div class="track-head">
            <CoverArt coverArtId={song.coverArtId} size={88} radius={6} display="40px" />
            <div class="track-meta">
              <div class="t-title">{song.title}</div>
              {#if song.artist}<div class="t-artist">{song.artist}</div>{/if}
            </div>
          </div>
          <div class="content">
            {#if load.kind === 'loading'}
              <div class="center"><Spinner /></div>
            {:else if load.kind === 'error'}
              <div class="center">
                <ErrorRetry error={load.error} onRetry={() => (cache.delete(key), attempt++)} compact />
              </div>
            {:else if lyrics === null || lyrics.lines.length === 0}
              <div class="center empty">No lyrics available for this track.</div>
            {:else if lyrics.synced}
              <div class="hint">Click any line to seek</div>
              <div class="scroll synced" bind:this={scroller}>
                {#each lyrics.lines as line, i (i)}
                  <button
                    type="button"
                    class="line"
                    class:past={activeLine >= 0 && i < activeLine}
                    class:active={i === activeLine}
                    disabled={!isCurrent || line.startMs === null}
                    onclick={() => isCurrent && line.startMs !== null && player.seek(line.startMs)}
                  >
                    {line.text === '' ? '\u00a0' : line.text}
                  </button>
                {/each}
              </div>
            {:else}
              <div class="scroll plain">{lyrics.lines.map((l) => l.text).join('\n')}</div>
            {/if}
          </div>
        {:else}
          <div class="center empty">Play a song to see lyrics.</div>
        {/if}
      </div>
    {:else}
      <div class="queue-pane">
        {#if player.state.currentSong}
          {@const cur = player.state.currentSong}
          <div class="q-sec">Now Playing</div>
          <div class="q-row now">
            <CoverArt coverArtId={cur.coverArtId} size={72} radius={5} display="36px" />
            <div class="q-meta">
              <div class="q-title">{cur.title}</div>
              {#if cur.artist}<div class="q-sub">{cur.artist}</div>{/if}
            </div>
            {#if cur.duration != null}<span class="q-dur">{fmtDuration(cur.duration)}</span>{/if}
          </div>
        {/if}

        <div class="q-sec">
          Up Next {#if upNextCount > 0}<span class="q-count">· {upNextCount}</span>{/if}
        </div>
        {#if upNextCount === 0}
          <div class="empty-q">Queue is empty</div>
        {:else}
          <div class="q-list-wrap">
            <VirtualList count={upNextCount} rowHeight={48}>
              {#snippet row(offset)}
                {@const idx = upNextOffset + offset}
                {@const item = queue[idx]}
                {#if item}
                  <button type="button" class="q-row" onclick={() => player.jump(idx)}>
                    <CoverArt coverArtId={item.coverArtId} size={72} radius={5} display="34px" />
                    <div class="q-meta">
                      <div class="q-title">{item.title}</div>
                      {#if item.artist}<div class="q-sub">{item.artist}</div>{/if}
                    </div>
                    {#if item.duration != null}<span class="q-dur">{fmtDuration(item.duration)}</span>{/if}
                  </button>
                {/if}
              {/snippet}
            </VirtualList>
          </div>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .inspector {
    width: var(--inspector-width);
    flex: none;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: rgba(20, 20, 24, 0.94);
    border-left: 1px solid var(--color-border-subtle);
    animation: slide-in 0.2s var(--ease-out);
  }
  @keyframes slide-in {
    from {
      opacity: 0;
      transform: translateX(18px);
    }
  }
  .head {
    height: 52px;
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px 0 14px;
    border-bottom: 1px solid var(--color-border-subtle);
  }
  .close-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 26px;
    padding: 0 7px;
    border: none;
    border-radius: 7px;
    background: transparent;
    color: var(--color-text-secondary);
    font: inherit;
    font-size: 11px;
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      color var(--dur-fast) ease;
  }
  .close-btn:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--color-text-primary);
  }
  .sr-close {
    font-size: 11px;
    font-weight: 500;
  }
  .lyrics {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .track-head {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 16px 12px;
    border-bottom: 1px solid var(--color-border-subtle);
    flex: none;
  }
  .track-meta {
    flex: 1;
    min-width: 0;
  }
  .t-title,
  .t-artist {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .t-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--color-text-primary);
  }
  .t-artist {
    margin-top: 2px;
    font-size: 11.5px;
    color: var(--color-text-secondary);
  }
  .content {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
  }
  .hint {
    padding: 10px 16px 0;
    font-size: 10.5px;
    color: var(--color-text-tertiary);
    flex: none;
  }
  .center {
    flex: 1;
    display: grid;
    place-items: center;
    padding: 20px;
    text-align: center;
  }
  .empty {
    font-size: 12.5px;
    color: var(--color-text-secondary);
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 12px 12px var(--scroll-bottom-inset);
    user-select: text;
    -webkit-user-select: text;
  }
  .plain {
    padding-left: 16px;
    padding-right: 16px;
    white-space: pre-wrap;
    font-size: 13px;
    line-height: 1.65;
    color: var(--color-text-primary);
  }
  .synced {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .line {
    display: block;
    width: 100%;
    padding: 6px 8px;
    border: none;
    border-radius: 7px;
    background: transparent;
    font: inherit;
    font-size: 13.5px;
    line-height: 1.45;
    text-align: left;
    color: var(--color-text-tertiary);
    cursor: pointer;
    transition:
      color var(--dur-med) ease,
      background var(--dur-fast) ease,
      font-size var(--dur-med) ease;
  }
  .line:not(:disabled):hover {
    color: var(--color-text-primary);
    background: rgba(255, 255, 255, 0.05);
  }
  .line:disabled {
    cursor: default;
  }
  .line.past {
    color: var(--color-text-secondary);
  }
  .line.active {
    font-size: 15px;
    font-weight: 700;
    letter-spacing: -0.15px;
    color: #fff;
    background: rgba(10, 132, 255, 0.12);
  }
  .queue-pane {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: column;
    padding: 12px 10px 0;
  }
  .q-sec {
    flex: none;
    padding: 8px 8px 6px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.6px;
    text-transform: uppercase;
    color: var(--color-text-tertiary);
  }
  .q-count {
    font-weight: 500;
  }
  .q-list-wrap {
    flex: 1;
    min-height: 0;
  }
  .q-row {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 6px 8px;
    border: none;
    border-radius: 8px;
    background: transparent;
    font: inherit;
    text-align: left;
    color: inherit;
    cursor: pointer;
    transition: background var(--dur-fast) ease;
  }
  button.q-row:hover {
    background: var(--color-surface-hover);
  }
  .q-row.now {
    background: var(--color-selection-background);
    cursor: default;
    margin-bottom: 6px;
  }
  .q-meta {
    flex: 1;
    min-width: 0;
  }
  .q-title,
  .q-sub {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .q-title {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--color-text-primary);
  }
  .q-row.now .q-title {
    color: var(--color-accent);
    font-weight: 600;
  }
  .q-sub {
    margin-top: 1px;
    font-size: 11px;
    color: var(--color-text-secondary);
  }
  .q-dur {
    font-size: 11px;
    color: var(--color-text-tertiary);
    font-variant-numeric: tabular-nums;
  }
  .empty-q {
    padding: 24px 8px;
    text-align: center;
    font-size: 12px;
    color: var(--color-text-secondary);
  }
</style>
