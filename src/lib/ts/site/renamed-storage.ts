export function moveStoredItem(oldKey: string, newKey: string) {
    if (typeof localStorage === 'undefined') return;
    try {
        const oldValue = localStorage.getItem(oldKey);
        if (oldValue === null) return;
        if (localStorage.getItem(newKey) === null) localStorage.setItem(newKey, oldValue);
        localStorage.removeItem(oldKey);
    } catch {}
}
