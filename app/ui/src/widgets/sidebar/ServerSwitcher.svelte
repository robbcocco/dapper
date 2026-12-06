<script lang="ts">
  import * as api from '../../lib/api';
  import type { NavidromeServer } from '../../lib/types';
  import { showContextMenu } from '../../lib/menu';
  import { selectedSection } from '../../lib/stores/navigation.svelte';
  import { toast } from '../../lib/stores/toast.svelte';
  import ExtraIcon from '../playlists/ExtraIcon.svelte';

  let servers = $state<NavidromeServer[]>([]);
  let selectedId = $state<string | null>(null);
  const active = $derived(servers.find((s) => s.id === selectedId) ?? null);

  async function load(): Promise<void> {
    try {
      const s = await api.serversList();
      servers = s.servers;
      selectedId = s.selectedId;
    } catch (e) {
      console.warn('sidebar: servers_list failed', e);
    }
  }

  $effect(() => {
    const un = api.onServerChanged((e) => {
      selectedId = e.selectedId;
      void load();
    });
    return () => void un.then((f) => f());
  });

  // Servers are added / renamed on the Settings page; refresh whenever the section changes.
  $effect(() => {
    void selectedSection.value;
    void load();
  });

  async function openMenu(e: MouseEvent): Promise<void> {
    const id = await showContextMenu(
      servers.map((s) => ({ id: s.id, label: s.name, checked: s.id === active?.id })),
      { x: e.clientX, y: e.clientY },
    );
    if (id === null || id === active?.id) return;
    try {
      await api.serverSelect(id);
    } catch (err) {
      toast(`Could not switch server: ${err instanceof Error ? err.message : String(err)}`, { kind: 'error' });
    }
  }
</script>

{#if servers.length > 0}
  <button class="switcher" onclick={openMenu}>
    <span class="dot" class:online={active !== null}></span>
    <span class="name" class:none={active === null}>{active?.name ?? 'No Server'}</span>
    <ExtraIcon name="unfold_more" size={13} />
  </button>
{/if}

<style>
  .switcher {
    display: flex;
    align-items: center;
    gap: 8px;
    width: calc(100% - 24px);
    height: 34px;
    margin: 2px 12px 4px;
    padding: 0 10px;
    border: 1px solid var(--color-border-subtle);
    border-radius: 9px;
    background: rgba(255, 255, 255, 0.045);
    color: var(--color-text-secondary);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast) ease,
      border-color var(--dur-fast) ease;
  }
  .switcher:hover {
    background: rgba(255, 255, 255, 0.085);
    border-color: var(--color-glass-border);
  }
  .dot {
    width: 7px;
    height: 7px;
    flex: none;
    border-radius: 50%;
    background: var(--color-text-tertiary);
  }
  .dot.online {
    background: var(--color-success);
    box-shadow: 0 0 8px rgba(48, 209, 88, 0.5);
  }
  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    font-weight: 600;
    color: var(--color-text-primary);
  }
  .name.none {
    color: var(--color-text-secondary);
    font-weight: 400;
  }
</style>
