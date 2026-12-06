<script lang="ts">
  import Sidebar from './Sidebar.svelte';
  import MainPanel from './MainPanel.svelte';
  import BottomBar from './BottomBar.svelte';
  import InspectorDrawer from './InspectorDrawer.svelte';
  import SetupPage from '../pages/setup/SetupPage.svelte';
  import Toaster from '../widgets/Toaster.svelte';
  import * as api from '../lib/api';
  import { handleShortcut, shortcuts } from '../lib/stores/shortcuts.svelte';
  import { inspector } from '../lib/stores/inspector.svelte';
  import { session } from '../lib/stores/session.svelte';
  import { selectedSection, SidebarSection } from '../lib/stores/navigation.svelte';
  import { player, startPlayerSync } from '../lib/stores/player.svelte';
  import { startDevicesSync } from '../lib/stores/devices.svelte';
  import { starred } from '../lib/stores/starred.svelte';
  import { toast } from '../lib/stores/toast.svelte';

  shortcuts.playPause = player.toggle;
  shortcuts.next = player.next;
  shortcuts.previous = player.previous;

  /** serverCredentialsProvider loading state: nothing renders until the first answer. */
  let serversLoaded = $state(false);

  $effect(() => {
    let pushed = false;
    const subs = [
      api.onServerChanged(({ selectedId }) => {
        pushed = true;
        session.serverId = selectedId;
        serversLoaded = true;
      }),
      // Background failures (e.g. playlist edits) surface as a snackbar.
      api.onActionError(({ message }) => toast(message, { kind: 'error' })),
    ];
    api
      .serversList()
      .then(({ selectedId, sessionError }) => {
        // A server-changed event that raced this fetch is newer; keep it.
        if (!pushed) session.serverId = selectedId;
        if (sessionError) toast(sessionError, { kind: 'error' });
      })
      .catch((e: unknown) => console.warn('servers_list failed', e))
      .finally(() => (serversLoaded = true));
    const stopPlayer = startPlayerSync();
    const stopDevices = startDevicesSync();
    return () => {
      subs.forEach((s) => void s.then((un) => un()));
      stopPlayer();
      stopDevices();
    };
  });

  // Section switches remount their page (which refetches); the Songs tab also picks up
  // stars changed on other clients (app_shell.dart _MainPanel listener).
  let prevSection = selectedSection.value;
  $effect(() => {
    const section = selectedSection.value;
    if (section === prevSection) return;
    prevSection = section;
    if (section === SidebarSection.songs) void starred.reload();
  });
</script>

<svelte:window onkeydown={handleShortcut} />

{#if !serversLoaded}
  <div class="blank"></div>
{:else if session.serverId === null}
  <div class="setup"><SetupPage /></div>
{:else}
  <div class="shell">
    <aside class="sidebar-pane"><Sidebar /></aside>
    <div class="workspace">
      <main class="main"><MainPanel /></main>
      <InspectorDrawer />
    </div>
    <div class="bottom-area" class:with-inspector={inspector.isOpen}>
      <div class="card bottom-bar"><BottomBar /></div>
    </div>
  </div>
{/if}

<Toaster />

<style>
  .blank,
  .setup {
    height: 100%;
    background: var(--color-background);
  }
  .shell {
    position: relative;
    height: 100%;
    display: flex;
  }
  .sidebar-pane {
    width: var(--sidebar-width);
    flex: none;
    height: 100%;
    border-right: 1px solid var(--color-border-subtle);
    overflow: hidden;
  }
  .workspace {
    flex: 1;
    min-width: 0;
    height: 100%;
    display: flex;
    background: var(--color-background);
    overflow: hidden;
  }
  /* Content runs under the floating bar; pages pad with --scroll-bottom-inset. */
  .main {
    flex: 1;
    min-width: 0;
    height: 100%;
    position: relative;
    background: var(--color-background);
    overflow: hidden;
  }
  .card {
    border: 1px solid var(--color-glass-border);
    box-shadow: var(--card-shadow);
    overflow: hidden;
  }
  .bottom-area {
    position: absolute;
    left: var(--sidebar-width);
    right: 0;
    bottom: var(--shell-margin);
    height: var(--bottom-bar-height);
    padding: 0 18px;
    display: flex;
    justify-content: center;
    pointer-events: none;
    z-index: 40;
    transition: right 0.2s var(--ease-out);
  }
  .bottom-area.with-inspector {
    right: var(--inspector-width);
  }
  .bottom-bar {
    width: min(880px, 100%);
    flex: none;
    border-radius: var(--bar-radius);
    background: var(--color-bottom-bar);
    backdrop-filter: blur(28px) saturate(1.8);
    -webkit-backdrop-filter: blur(28px) saturate(1.8);
    pointer-events: auto;
  }
</style>
