import { writable } from 'svelte/store';

export const paletteOpenStore = writable(false);

export function openFilePalette() {
    paletteOpenStore.set(true);
}

export function closePalette() {
    paletteOpenStore.set(false);
}
