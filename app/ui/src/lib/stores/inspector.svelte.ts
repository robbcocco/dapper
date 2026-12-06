import type { Song } from '../types';

export type InspectorTab = 'lyrics' | 'queue';

class InspectorStore {
  tab = $state<InspectorTab | null>(null);
  /** Explicit song for lyrics when opened from a track; falls back to player.state.currentSong. */
  lyricsSong = $state<Song | null>(null);

  get isOpen(): boolean {
    return this.tab !== null;
  }

  open(tab: InspectorTab, song?: Song): void {
    if (tab === 'lyrics' && song) this.lyricsSong = song;
    else if (tab === 'lyrics') this.lyricsSong = null;
    this.tab = tab;
  }

  toggle(tab: InspectorTab, song?: Song): void {
    if (this.tab === tab && (!song || this.lyricsSong?.id === song.id)) {
      this.close();
      return;
    }
    this.open(tab, song);
  }

  close(): void {
    this.tab = null;
    this.lyricsSong = null;
  }
}

export const inspector = new InspectorStore();
