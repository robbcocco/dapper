<script lang="ts">
  import { untrack } from 'svelte';
  import TextField from '../TextField.svelte';
  import { selectedSection } from '../../lib/stores/navigation.svelte';
  import { search } from '../../lib/stores/search.svelte';

  const isMac = typeof navigator !== 'undefined' && navigator.platform.toUpperCase().includes('MAC');

  // Debounce the shared query so each keystroke doesn't run a search; only the
  // last keystroke in a ~300 ms window actually searches.
  let text = $state(untrack(() => search.query));
  let timer: ReturnType<typeof setTimeout> | undefined;

  function oninput(e: Event & { currentTarget: HTMLInputElement }): void {
    clearTimeout(timer);
    const v = e.currentTarget.value;
    timer = setTimeout(() => (search.query = v), 300);
  }

  function onclear(): void {
    clearTimeout(timer);
    search.query = '';
  }

  // Mirror external clears (Esc, sidebar navigation) into the field.
  let prev = untrack(() => search.query);
  $effect(() => {
    const q = search.query;
    if (q === prev) return;
    prev = q;
    if (q === '') {
      untrack(() => {
        if (text !== '') {
          clearTimeout(timer);
          text = '';
        }
      });
    }
  });

  let inputEl = $state<HTMLInputElement>();
  $effect(() => {
    search.input = inputEl ?? null;
    return () => (search.input = null);
  });

  // Cancel any pending debounce when navigating to another sidebar section.
  let prevSection = untrack(() => selectedSection.value);
  $effect(() => {
    const sec = selectedSection.value;
    if (sec === prevSection) return;
    prevSection = sec;
    clearTimeout(timer);
    if (search.query === '' && text !== '') text = '';
  });

  $effect(() => () => clearTimeout(timer));
</script>

<div class="search">
  <TextField search bind:value={text} bind:input={inputEl} placeholder="Search library…" {oninput} {onclear} />
  {#if !text}
    <kbd class="kbd">{isMac ? '⌘F' : 'Ctrl+F'}</kbd>
  {/if}
</div>

<style>
  .search {
    position: relative;
    padding: 0 12px 8px;
    font-size: 12px;
  }
  .kbd {
    position: absolute;
    right: 20px;
    top: 50%;
    transform: translateY(calc(-50% - 4px));
    padding: 1px 5px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.06);
    border: 1px solid rgba(255, 255, 255, 0.08);
    font-family: inherit;
    font-size: 10px;
    color: var(--color-text-tertiary);
    pointer-events: none;
  }
</style>
