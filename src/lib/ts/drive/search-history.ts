import { hasSearch, type DriveSearch } from './search';
import type { SearchSuggestion } from './search-suggestions';

const STORAGE_KEY = 'recent-drive-searches';
const MAX_SAVED = 8;

function readSaved(): DriveSearch[] {
    if (typeof localStorage === 'undefined') return [];
    try {
        const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '[]');
        return Array.isArray(saved) ? saved : [];
    } catch {
        return [];
    }
}

function cleaned(search: DriveSearch): DriveSearch {
    return { text: search.text.trim(), tokens: search.tokens.map((token) => ({ ...token })) };
}

export function rememberSearch(search: DriveSearch) {
    if (!hasSearch(search)) return;
    const entry = cleaned(search);
    const key = JSON.stringify(entry);
    const others = readSaved().filter((saved) => JSON.stringify(saved) !== key);
    try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify([entry, ...others].slice(0, MAX_SAVED)));
    } catch {}
}

export function forgetSearches() {
    try {
        localStorage.removeItem(STORAGE_KEY);
    } catch {}
}

export function describeSearch(search: DriveSearch) {
    return [...search.tokens.map((token) => `${token.key}: ${token.value}`), search.text].filter(Boolean).join('  ');
}

export function recentSearchSuggestions(): SearchSuggestion[] {
    return readSaved().map((search) => ({
        label: describeSearch(search),
        description: 'Recent search',
        icon: 'mdi:history',
        action: { kind: 'restore', search }
    }));
}
