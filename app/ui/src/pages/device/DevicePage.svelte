<script lang="ts">
  // device_page.dart
  import * as api from '../../lib/api';
  import { devices } from '../../lib/stores/devices.svelte';
  import type { DeviceSettings } from '../../lib/types';
  import Button from '../../widgets/Button.svelte';
  import EmptyState from '../../widgets/EmptyState.svelte';
  import Icon from '../../widgets/Icon.svelte';
  import IconButton from '../../widgets/IconButton.svelte';
  import Spinner from '../../widgets/Spinner.svelte';
  import Tabs from '../../widgets/Tabs.svelte';
  import { ejectDevice } from '../../widgets/device/eject';
  import { formatCapacity } from '../../widgets/device/format';
  import { transfers } from '../../widgets/device/transfers.svelte';
  import DeviceSettingsDialog from './DeviceSettingsDialog.svelte';
  import FileBrowser from './FileBrowser.svelte';
  import LibrarySyncDialog from './LibrarySyncDialog.svelte';
  import QueueList from './QueueList.svelte';
  import ScanDialog from './ScanDialog.svelte';
  import ScrobbleBanner from './ScrobbleBanner.svelte';

  type Tab = 'device' | 'queue';
  type OpenDialog = { kind: 'sync' | 'scan' | 'settings'; path: string } | null;

  let tab = $state<Tab>('device');
  let dialog = $state<OpenDialog>(null);
  let settings = $state<DeviceSettings | null>(null);
  let settingsReady = $state(false);

  const selected = $derived(devices.selected);
  const selectedPath = $derived(selected?.path ?? null);

  // Per-device settings drive the music root (file browser + capacity line).
  $effect(() => {
    const path = selectedPath;
    settings = null;
    settingsReady = false;
    if (path === null) return;
    let stale = false;
    api
      .deviceSettingsGet(path)
      .then((s) => {
        if (!stale) settings = s;
      })
      .catch(() => {
        // Without settings the browser falls back to the device root.
      })
      .finally(() => {
        if (!stale) settingsReady = true;
      });
    return () => {
      stale = true;
    };
  });

  const usedBytes = $derived(selected ? Math.max(0, selected.totalBytes - selected.availableBytes) : 0);
  const usedPct = $derived(
    selected && selected.totalBytes > 0 ? Math.min(100, (usedBytes / selected.totalBytes) * 100) : 0,
  );
  const tabs = $derived([
    { value: 'device' as const, label: 'On Device' },
    { value: 'queue' as const, label: 'Transfer Queue', badge: transfers.activeCount },
  ]);
</script>

{#if !devices.loaded}
  <div class="center"><Spinner size={28} /></div>
{:else if devices.list.length === 0}
  <EmptyState icon="usb" title="No device connected" message="Connect a USB drive, SD card, or DAP to browse and sync your music." />
{:else}
  <section class="page">
    <div class="hero" data-tauri-drag-region>
      <header class="header">
        <div class="dev-badge">
          <Icon name="usb" size={20} color={selected ? 'var(--color-accent)' : 'var(--color-text-secondary)'} />
        </div>
        <div class="dev-id">
          <span class="label" class:none={!selected}>{selected?.label ?? 'Select a device from the sidebar'}</span>
          {#if selected}
            <span class="path">
              {selected.path}{#if settings && settings.musicRootFolder !== ''} · Root: {settings.musicRootFolder}{/if}
            </span>
          {/if}
        </div>
        {#if selected}
          {@const path = selected.path}
          <div class="actions">
            <Button
              variant="primary"
              small
              icon="sync"
              aria-label="Sync library to device"
              onclick={() => (dialog = { kind: 'sync', path })}
            >
              Sync Library
            </Button>
            <Button
              small
              icon="search"
              aria-label="Scan device library"
              onclick={() => (dialog = { kind: 'scan', path })}
            >
              Scan
            </Button>
            <IconButton
              icon="settings"
              size={16}
              label="Device settings"
              color="var(--color-text-secondary)"
              onclick={() => (dialog = { kind: 'settings', path })}
            />
            <IconButton
              icon="eject"
              size={16}
              label="Eject device"
              color="var(--color-text-secondary)"
              onclick={() => void ejectDevice(path)}
            />
          </div>
        {/if}
      </header>

      {#if selected}
        <div class="capacity">
          <div class="cap-top">
            <strong>Storage</strong>
            <span>{formatCapacity(selected.availableBytes)} available of {formatCapacity(selected.totalBytes)}</span>
          </div>
          <div class="cap-track" role="progressbar" aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(usedPct)}>
            <div class="cap-fill" style:width="{usedPct}%"></div>
          </div>
          <div class="cap-legend">
            <span class="leg"><i class="dot used"></i>Used ({formatCapacity(usedBytes)})</span>
            <span class="leg"><i class="dot free"></i>Available ({formatCapacity(selected.availableBytes)})</span>
          </div>
        </div>
        <ScrobbleBanner devicePath={selected.path} />
      {/if}
    </div>

    <div class="tabs"><Tabs bind:value={tab} {tabs} /></div>

    <div class="content">
      {#if tab === 'device'}
        {#if selected === null}
          <div class="center muted">Select a device above</div>
        {:else if !settingsReady}
          <div class="center"><Spinner /></div>
        {:else}
          {#key selected.path}
            <FileBrowser devicePath={selected.path} musicRootFolder={settings?.musicRootFolder ?? ''} />
          {/key}
        {/if}
      {:else}
        <QueueList />
      {/if}
    </div>
  </section>
{/if}

{#if dialog?.kind === 'sync'}
  <LibrarySyncDialog devicePath={dialog.path} onClose={() => (dialog = null)} />
{:else if dialog?.kind === 'scan'}
  <ScanDialog devicePath={dialog.path} onClose={() => (dialog = null)} />
{:else if dialog?.kind === 'settings'}
  {@const path = dialog.path}
  <DeviceSettingsDialog
    devicePath={path}
    onClose={() => (dialog = null)}
    onSaved={(s) => {
      if (selectedPath === path) settings = s;
    }}
  />
{/if}

<style>
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  .center {
    height: 100%;
    display: grid;
    place-items: center;
  }
  .muted {
    color: var(--color-text-secondary);
  }
  .hero {
    padding: 18px 24px 16px;
    border-bottom: 1px solid var(--color-border-subtle);
    background: linear-gradient(180deg, rgba(10, 132, 255, 0.06) 0%, transparent 100%);
  }
  .header {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .dev-badge {
    width: 40px;
    height: 40px;
    flex: none;
    border-radius: 10px;
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.11), rgba(255, 255, 255, 0.035));
    border: 1px solid var(--color-glass-border);
    box-shadow: 0 6px 16px rgba(0, 0, 0, 0.28);
    display: grid;
    place-items: center;
  }
  .dev-id {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 16px;
    font-weight: 700;
    letter-spacing: -0.25px;
  }
  .label.none {
    font-weight: 500;
    color: var(--color-text-secondary);
  }
  .path {
    font-size: 11px;
    color: var(--color-text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: none;
  }
  .capacity {
    margin-top: 14px;
    padding: 12px 14px;
    border-radius: 11px;
    background: rgba(255, 255, 255, 0.035);
    border: 1px solid var(--color-border-subtle);
  }
  .cap-top {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    margin-bottom: 8px;
    font-size: 12px;
    color: var(--color-text-secondary);
    font-variant-numeric: tabular-nums;
  }
  .cap-top strong {
    font-size: 12.5px;
    color: var(--color-text-primary);
  }
  .cap-track {
    height: 8px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.09);
    overflow: hidden;
  }
  .cap-fill {
    height: 100%;
    border-radius: 4px;
    background: linear-gradient(90deg, var(--color-accent), #5ac8fa);
    transition: width 0.3s ease;
  }
  .cap-legend {
    display: flex;
    gap: 16px;
    margin-top: 8px;
    font-size: 11px;
    color: var(--color-text-secondary);
    font-variant-numeric: tabular-nums;
  }
  .leg {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 2px;
    display: inline-block;
  }
  .dot.used {
    background: var(--color-accent);
  }
  .dot.free {
    background: rgba(255, 255, 255, 0.16);
  }
  .tabs {
    display: flex;
    justify-content: center;
    padding: 10px 0;
    border-bottom: 1px solid var(--color-border-subtle);
  }
  .content {
    flex: 1;
    min-height: 0;
  }
</style>
