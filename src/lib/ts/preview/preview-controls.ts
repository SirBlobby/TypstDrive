import { writable } from 'svelte/store';
import { documentZoomStore } from '../store';

export type FitMode = 'fit-width' | 'fit-page';
export type PreviewRequest = { kind: FitMode } | { kind: 'page'; page: number };

export const MIN_ZOOM = 10;
export const MAX_ZOOM = 500;
export const ZOOM_STEP = 10;
export const zoomPresets = [50, 75, 100, 125, 150, 200];

export const previewPagesStore = writable({ current: 0, total: 0 });
export const previewRequestStore = writable<(PreviewRequest & { sequence: number }) | null>(null);

let requestCount = 0;

export function requestPreview(request: PreviewRequest) {
    requestCount += 1;
    previewRequestStore.set({ ...request, sequence: requestCount });
}

export function clampZoom(zoom: number): number {
    return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, Math.round(zoom)));
}

export function setZoom(zoom: number) {
    documentZoomStore.set(clampZoom(zoom));
}

export function stepZoom(direction: 1 | -1) {
    documentZoomStore.update((zoom) => clampZoom((Math.round(zoom / ZOOM_STEP) + direction) * ZOOM_STEP));
}
