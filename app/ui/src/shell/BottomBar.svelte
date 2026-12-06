<script lang="ts">
  import NowPlaying from './bottom/NowPlaying.svelte';
  import PlayerControls from './bottom/PlayerControls.svelte';
  import RightPanel from './bottom/RightPanel.svelte';
</script>

<div class="bar">
  <div class="pane left"><NowPlaying /></div>
  <div class="pane center"><PlayerControls /></div>
  <div class="pane right"><RightPanel /></div>
</div>

<style>
  .bar {
    height: 100%;
    display: grid;
    grid-template-columns: minmax(0, 1.15fr) minmax(0, 1.55fr) minmax(0, 1fr);
    align-items: center;
    padding: 0 6px;
    gap: 8px;
  }
  .pane {
    min-width: 0;
    height: 100%;
  }
</style>
