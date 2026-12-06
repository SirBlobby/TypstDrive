const STORAGE_PREFIX = 'typstdrive:recent-files:';
const MAX_RECENT = 20;
const memory = new Map<string, string[]>();

export function pushRecent(list: string[], id: string, max = MAX_RECENT): string[] {
    return [id, ...list.filter((entry) => entry !== id)].slice(0, max);
}

function storage(): Storage | null {
    try {
        return typeof sessionStorage === 'undefined' ? null : sessionStorage;
    } catch {
        return null;
    }
}

export function recentFiles(projectId: string): string[] {
    const store = storage();
    if (store) {
        try {
            const parsed = JSON.parse(store.getItem(STORAGE_PREFIX + projectId) ?? '[]');
            if (Array.isArray(parsed)) return parsed.filter((entry): entry is string => typeof entry === 'string');
        } catch {
            return memory.get(projectId) ?? [];
        }
    }
    return memory.get(projectId) ?? [];
}

export function noteFileOpened(projectId: string, fileId: string): void {
    const next = pushRecent(recentFiles(projectId), fileId);
    memory.set(projectId, next);
    try {
        storage()?.setItem(STORAGE_PREFIX + projectId, JSON.stringify(next));
    } catch {
        return;
    }
}
