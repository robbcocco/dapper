<script lang="ts">
  import * as api from '../lib/api';
  import type { LidarrInstance } from '../lib/types';
  import { SidebarSection, selectedSection } from '../lib/stores/navigation.svelte';
  import { search } from '../lib/stores/search.svelte';
  import { resetAlbumsNav, resetGenresNav } from '../lib/stores/library-nav.svelte';
  import { selectionNav } from '../lib/stores/selection-nav.svelte';
  import { playlists } from '../lib/stores/playlists.svelte';
  import { devices, selectDevice } from '../lib/stores/devices.svelte';
  import Icon from '../widgets/Icon.svelte';
  import type { IconName } from '../widgets/icons';
  import ProgressBar from '../widgets/ProgressBar.svelte';
  import SidebarSearch from '../widgets/sidebar/SidebarSearch.svelte';
  import ServerSwitcher from '../widgets/sidebar/ServerSwitcher.svelte';
  import SyncStatus from '../widgets/sidebar/SyncStatus.svelte';
  import ExtraIcon from '../widgets/playlists/ExtraIcon.svelte';
  import { prompt } from '../widgets/dialogs';
  import { ejectDevice } from '../widgets/device/eject';
  import { formatCapacity } from '../widgets/device/format';

  function go(section: SidebarSection): void {
    search.query = '';
    selectedSection.value = section;
  }

  const library: { icon: IconName; label: string; section: SidebarSection; onclick?: () => void }[] = [
    { icon: 'album', label: 'Recently Added', section: SidebarSection.recentlyAdded },
    { icon: 'person', label: 'Artists', section: SidebarSection.artists },
    {
      icon: 'library_music',
      label: 'Albums',
      section: SidebarSection.albums,
      onclick: () => {
        selectedSection.value = SidebarSection.albums;
        resetAlbumsNav();
      },
    },
    { icon: 'music_note', label: 'Songs', section: SidebarSection.songs },
    {
      icon: 'category',
      label: 'Genres',
      section: SidebarSection.genres,
      // Clearing the drill-down lands on the genre list, not a stale album from another section.
      onclick: () => {
        go(SidebarSection.genres);
        resetGenresNav();
      },
    },
  ];

  let lidarr = $state<LidarrInstance | null>(null);

  async function loadLidarr(): Promise<void> {
    try {
      const s = await api.lidarrInstances();
      lidarr = s.instances.find((i) => i.id === s.selectedId) ?? null;
    } catch (e) {
      console.warn('sidebar: lidarr_instances failed', e);
    }
  }

  $effect(() => {
    void loadLidarr();
    const un = api.onLidarrChanged(() => void loadLidarr());
    return () => void un.then((f) => f());
  });

  async function createPlaylist(): Promise<void> {
    const name = await prompt({ title: 'New Playlist', placeholder: 'Playlist name', confirmLabel: 'Create' });
    if (name !== null) void playlists.create(name);
  }

  function openPlaylist(id: string): void {
    search.query = '';
    selectionNav.selectedPlaylistId = id;
    selectedSection.value = SidebarSection.playlists;
  }

  function openDevice(path: string): void {
    search.query = '';
    selectDevice(path);
    selectedSection.value = SidebarSection.device;
  }
</script>

{#snippet tile(icon: IconName, label: string, section: SidebarSection, onclick?: () => void)}
  {@const sel = selectedSection.value === section}
  <button class="tile" class:sel onclick={onclick ?? (() => go(section))}>
    <span class="ic" class:accent={sel}><Icon name={icon} size={16} /></span>
    <span class="label">{label}</span>
  </button>
{/snippet}

{#snippet header(label: string)}
  <div class="header">{label}</div>
{/snippet}

<nav class="sidebar">
  <div class="drag" data-tauri-drag-region></div>
  <SidebarSearch />
  <ServerSwitcher />
  <SyncStatus />
  <div class="scroll">
    {@render header('LIBRARY')}
    {#each library as l (l.section)}{@render tile(l.icon, l.label, l.section, l.onclick)}{/each}

    <div class="gap"></div>
    <div class="header row">
      <span class="grow">PLAYLISTS</span>
      <button class="hdr-btn" title="Import from Spotify or Tidal" aria-label="Import from Spotify" onclick={() => go(SidebarSection.spotifyImport)}>
        <Icon name="cloud_download" size={14} />
      </button>
      <button class="hdr-btn" title="New Playlist" aria-label="New Playlist" onclick={createPlaylist}>
        <Icon name="add" size={14} />
      </button>
    </div>
    {#if playlists.items}
      {#each playlists.items as p (p.id)}
        {@const sel = selectedSection.value === SidebarSection.playlists && selectionNav.selectedPlaylistId === p.id}
        <button class="tile playlist" class:sel onclick={() => openPlaylist(p.id)}>
          <span class="ic" class:accent={sel}><Icon name="queue_music" size={14} /></span>
          <span class="label small">{p.name}</span>
        </button>
      {/each}
    {:else if playlists.loading}
      <div class="loading"><ProgressBar /></div>
    {/if}

    <div class="gap"></div>
    {#if lidarr}
      {@render header('LIDARR')}
      {@render tile('queue_music', lidarr.name, SidebarSection.lidarr)}
      <div class="gap"></div>
    {/if}

    {@render header('DEVICE')}
    {#if devices.list.length === 0}
      <div class="tile none">
        <span class="ic"><ExtraIcon name="usb_off" size={15} /></span>
        <span class="label">No device connected</span>
      </div>
    {:else}
      {#each devices.list as d (d.path)}
        {@const sel = selectedSection.value === SidebarSection.device && devices.selected?.path === d.path}
        {@const usedBytes = Math.max(0, d.totalBytes - d.availableBytes)}
        {@const pct = d.totalBytes > 0 ? Math.min(100, Math.round((usedBytes / d.totalBytes) * 100)) : 0}
        <div class="tile device" class:sel>
          <div class="device-top">
            <button class="device-main" onclick={() => openDevice(d.path)}>
              <span class="ic" class:accent={sel || true}><Icon name="usb" size={15} /></span>
              <span class="label dev-label">{d.label}</span>
            </button>
            <button class="eject" title="Eject" aria-label="Eject {d.label}" onclick={() => void ejectDevice(d.path)}>
              <Icon name="eject" size={13} />
            </button>
          </div>
          {#if d.totalBytes > 0}
            <div class="dev-bar" aria-hidden="true">
              <div class="dev-fill" style:width="{pct}%"></div>
            </div>
            <div class="dev-meta">
              <span>{formatCapacity(usedBytes)} used</span>
              <span>{formatCapacity(d.availableBytes)} free</span>
            </div>
          {/if}
        </div>
      {/each}
    {/if}
  </div>

  <div class="footer">
    {@render tile('settings', 'Settings', SidebarSection.settings)}
  </div>
</nav>

<style>
  .sidebar {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: var(--color-sidebar-overlay);
  }
  .drag {
    height: 44px;
    flex: none;
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 0 2px 8px;
  }
  .header {
    padding: 10px 16px 5px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.65px;
    color: var(--color-text-tertiary);
  }
  .header.row {
    display: flex;
    align-items: center;
    gap: 4px;
    padding-right: 12px;
  }
  .grow {
    flex: 1;
  }
  .hdr-btn {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 5px;
    background: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      color var(--dur-fast) ease;
  }
  .hdr-btn:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--color-text-primary);
  }
  .gap {
    height: 12px;
  }
  .loading {
    padding: 12px 16px;
  }
  .tile {
    display: flex;
    align-items: center;
    gap: 9px;
    width: calc(100% - 20px);
    height: 31px;
    margin: 1px 10px;
    padding: 0 10px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--color-text-secondary);
    font: inherit;
    font-size: 13px;
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      color var(--dur-fast) ease;
  }
  button.tile:hover {
    background: var(--color-surface-hover);
    color: var(--color-text-primary);
  }
  .tile.sel,
  .tile.sel:hover {
    background: var(--color-selection-background);
    color: #fff;
    font-weight: 500;
  }
  .tile.playlist {
    height: 29px;
  }
  .tile.playlist.sel {
    font-weight: 500;
  }
  .ic {
    display: grid;
    place-items: center;
    color: var(--color-text-secondary);
    transition: color var(--dur-fast) ease;
  }
  button.tile:hover .ic {
    color: var(--color-text-primary);
  }
  .ic.accent,
  button.tile.sel .ic {
    color: var(--color-accent);
  }
  .label {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .label.small {
    font-size: 12.5px;
  }
  .none {
    opacity: 0.48;
    cursor: default;
  }
  .tile.device {
    height: auto;
    flex-direction: column;
    align-items: stretch;
    gap: 0;
    padding: 8px 10px;
    margin-top: 3px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid var(--color-border-subtle);
    cursor: default;
  }
  .tile.device:hover {
    background: rgba(255, 255, 255, 0.075);
    border-color: var(--color-glass-border);
  }
  .tile.device.sel,
  .tile.device.sel:hover {
    background: var(--color-selection-background);
    border-color: var(--color-accent-border);
  }
  .device-top {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .device-main {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 0;
    height: 24px;
    padding: 0;
    border: none;
    background: none;
    color: var(--color-text-primary);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .dev-label {
    font-size: 12.5px;
    font-weight: 600;
  }
  .dev-bar {
    height: 4px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.1);
    margin: 7px 0 4px;
    overflow: hidden;
  }
  .dev-fill {
    height: 100%;
    border-radius: 2px;
    background: linear-gradient(90deg, var(--color-accent), #5ac8fa);
    transition: width 0.3s ease;
  }
  .dev-meta {
    display: flex;
    justify-content: space-between;
    font-size: 10px;
    color: var(--color-text-secondary);
    font-variant-numeric: tabular-nums;
  }
  .eject {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 5px;
    background: none;
    color: var(--color-text-secondary);
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      color var(--dur-fast) ease;
  }
  .eject:hover {
    background: rgba(255, 255, 255, 0.12);
    color: var(--color-text-primary);
  }
  .footer {
    flex: none;
    padding: 8px 2px 10px;
    border-top: 1px solid var(--color-border-subtle);
  }
</style>
