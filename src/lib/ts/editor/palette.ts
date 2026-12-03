import { get, writable } from 'svelte/store';
import type { PaletteTab } from './palette-items';

export const paletteOpenStore = writable(false);
export const paletteTabStore = writable<PaletteTab>('all');
/** Whether the Text tab shows its Replace row. */
export const replaceOpenStore = writable(false);
/** Which field the open dialog should focus; `seq` changes on every request. */
export const paletteFocusStore = writable<{ target: 'search' | 'replace'; seq: number }>({ target: 'search', seq: 0 });

function focus(target: 'search' | 'replace') {
    paletteFocusStore.update(({ seq }) => ({ target, seq: seq + 1 }));
}

export function openFilePalette() {
    paletteTabStore.set(get(paletteOpenStore) ? 'files' : 'all');
    paletteOpenStore.set(true);
    focus('search');
}

/** Find in Files (`replace` false) or Replace in Files (`replace` true) in the Text tab. */
export function openTextSearch(replace: boolean) {
    paletteTabStore.set('text');
    replaceOpenStore.set(replace);
    paletteOpenStore.set(true);
    focus(replace ? 'replace' : 'search');
}

export function closePalette() {
    paletteOpenStore.set(false);
}
