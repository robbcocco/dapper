<script lang="ts">
  import * as api from '../../lib/api';
  import type { CacheCleanResult } from '../../lib/types';
  import { toast } from '../../lib/stores/toast.svelte';
  import Button from '../../widgets/Button.svelte';
  import Tabs from '../../widgets/Tabs.svelte';
  import { confirm } from '../../widgets/dialogs';
  import { errorOf } from './connection';

  const CONCURRENCY = [1, 2, 3, 4].map((n) => ({ value: String(n), label: String(n) }));

  let concurrency = $state<string | null>(null);
  let cleaning = $state(false);

  $effect(() => {
    api
      .appSettingsGet()
      .then((s) => (concurrency = String(s.transferConcurrency)))
      .catch((e: unknown) => toast(errorOf(e).message, { kind: 'error' }));
  });

  async function setConcurrency(v: string): Promise<void> {
    try {
      const s = await api.appSettingsSetTransferConcurrency(Number(v));
      concurrency = String(s.transferConcurrency);
    } catch (e) {
      toast(errorOf(e).message, { kind: 'error' });
    }
  }

  /** Format matches lib/core/format/byte_format.dart. */
  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }

  function cleanMessage(r: CacheCleanResult): string {
    if (r.skippedStaging) return 'Cleared cover art. Skipped transfer staging — a transfer is in progress.';
    if (r.filesRemoved === 0) return 'Cache cleared';
    const plural = r.filesRemoved === 1 ? '' : 's';
    return `Cleared ${r.filesRemoved} leftover file${plural} (${formatBytes(r.bytesFreed)}) and cover art`;
  }

  async function cleanCache(): Promise<void> {
    cleaning = true;
    try {
      toast(cleanMessage(await api.cacheClean()));
    } catch (e) {
      toast(errorOf(e).message, { kind: 'error' });
    } finally {
      cleaning = false;
    }
  }

  async function confirmReset(): Promise<void> {
    const ok = await confirm({
      title: 'Reset all data',
      message:
        'This will remove all servers, credentials, device settings, and cached data. ' +
        'The app will return to the setup screen.\n\nThis cannot be undone.',
      confirmLabel: 'Reset',
      destructive: true,
    });
    if (!ok) return;
    try {
      // The backend emits `server-changed {selectedId: null}`; the shell then shows setup.
      await api.appReset();
    } catch (e) {
      toast(errorOf(e).message, { kind: 'error' });
    }
  }
</script>

<div class="tab">
  <section class="group">
    <h3>Transfer</h3>
    <p class="help">
      How many songs download from the server in parallel. Downloads are staged locally, then written to the device one
      at a time for the fastest, least-fragmented transfer.
    </p>
    <div class="row">
      <span class="row-label">Parallel downloads</span>
      {#if concurrency !== null}
        <Tabs value={concurrency} tabs={CONCURRENCY} onchange={(v) => void setConcurrency(v)} />
      {/if}
    </div>
  </section>

  <section class="group">
    <h3>Cache</h3>
    <p class="help">Removes leftover temporary transfer files and cached cover art. Your servers, devices, and settings are kept.</p>
    <div><Button disabled={cleaning} onclick={() => void cleanCache()}>Clean cache</Button></div>
  </section>

  <section class="group danger">
    <h3>Reset</h3>
    <p class="help">Clears all servers, credentials, device settings, and app data. The app will return to the setup screen.</p>
    <div><button type="button" class="reset" onclick={() => void confirmReset()}>Reset all data</button></div>
  </section>
</div>

<style>
  .tab {
    max-width: 680px;
    margin: 0 auto;
    padding: 24px 24px var(--scroll-bottom-inset);
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .group {
    padding: 18px 20px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid var(--color-border-subtle);
  }
  .group.danger {
    border-color: rgba(255, 69, 58, 0.22);
    background: rgba(255, 69, 58, 0.04);
  }
  h3 {
    margin: 0 0 6px;
    font-size: 14px;
    font-weight: 600;
    letter-spacing: -0.15px;
  }
  .help {
    margin: 0 0 16px;
    font-size: 12px;
    line-height: 1.5;
    color: var(--color-text-secondary);
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    min-height: 30px;
  }
  .row-label {
    font-size: 13px;
    color: var(--color-text-primary);
  }
  .reset {
    height: 32px;
    padding: 0 14px;
    border-radius: 8px;
    border: 1px solid rgba(255, 69, 58, 0.45);
    background: rgba(255, 69, 58, 0.1);
    color: var(--color-danger);
    font: inherit;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      border-color var(--dur-fast) ease;
  }
  .reset:hover {
    background: rgba(255, 69, 58, 0.2);
    border-color: var(--color-danger);
  }
  .reset:focus-visible {
    outline: 2px solid var(--color-accent);
    outline-offset: 1px;
  }
</style>
