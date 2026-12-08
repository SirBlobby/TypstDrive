import { writable } from 'svelte/store';

export interface Toast {
    id: number;
    message: string;
    actionLabel?: string;
    action?: () => void | Promise<void>;
}

const DEFAULT_DURATION_MS = 8000;

let nextId = 1;
const timers = new Map<number, ReturnType<typeof setTimeout>>();

export const toastsStore = writable<Toast[]>([]);

export function dismissToast(id: number) {
    clearTimeout(timers.get(id));
    timers.delete(id);
    toastsStore.update((toasts) => toasts.filter((toast) => toast.id !== id));
}

export function showToast(toast: Omit<Toast, 'id'>, durationMs = DEFAULT_DURATION_MS): number {
    const id = nextId++;
    toastsStore.update((toasts) => [...toasts.slice(-2), { ...toast, id }]);
    timers.set(id, setTimeout(() => dismissToast(id), durationMs));
    return id;
}

export async function runToastAction(toast: Toast) {
    dismissToast(toast.id);
    try {
        await toast.action?.();
    } catch (error) {
        showToast({ message: (error as Error).message || 'That could not be undone.' });
    }
}
