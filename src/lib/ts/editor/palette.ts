import { writable } from 'svelte/store';

export type PaletteMode = 'files' | 'commands';

export const paletteOpenStore = writable(false);
export const paletteModeStore = writable<PaletteMode>('files');

export function openFilePalette() {
	paletteModeStore.set('files');
	paletteOpenStore.set(true);
}

export function openCommandPalette() {
	paletteModeStore.set('commands');
	paletteOpenStore.set(true);
}

export function closePalette() {
	paletteOpenStore.set(false);
}
