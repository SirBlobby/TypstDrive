const STORAGE_KEY = 'last-exports';
const MAX_REMEMBERED = 200;

function readAll(): Record<string, string> {
    if (typeof localStorage === 'undefined') return {};
    try {
        const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}');
        return saved && typeof saved === 'object' ? saved : {};
    } catch {
        return {};
    }
}

export function lastExportFormat(itemKey: string): string | null {
    return readAll()[itemKey] ?? null;
}

export function rememberExportFormat(itemKey: string, format: string) {
    const saved = readAll();
    delete saved[itemKey];
    saved[itemKey] = format;
    const keys = Object.keys(saved);
    for (const oldKey of keys.slice(0, Math.max(0, keys.length - MAX_REMEMBERED))) delete saved[oldKey];
    try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(saved));
    } catch {}
}
