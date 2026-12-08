import { fileType, itemName, type DriveCategory } from './filters';
import { periodStart, shiftDay } from './search-dates';
import { searchFilters, type SearchFilterDefinition, type SearchFilterKey } from './search-filters';
import { starKey } from './stars';
import { itemKey, type Tag } from './tags';

function hasTag(tagsForItem: Map<string, Tag[]>, category: DriveCategory, id: string, name: string) {
    const wanted = name.trim().toLowerCase();
    return (tagsForItem.get(itemKey(category, id)) ?? []).some((tag) => tag.name.toLowerCase() === wanted);
}

export const MINIMUM_CONTENT_QUERY_LENGTH = 2;

export interface SearchToken {
    key: SearchFilterKey;
    value: string;
}

export interface DriveSearch {
    text: string;
    tokens: SearchToken[];
}

export interface ContentSearchResult {
    id: string;
    title: string;
    folder_id: string | null;
    updated_at: string;
    language: string | null;
    shared: boolean;
    match_count: number;
    snippet: string;
}

const DOCUMENT_EXTENSIONS: Record<string, string> = { typ: 'typst', tex: 'latex' };
const SIZE_UNITS: Record<string, number> = { b: 1, kb: 1024, mb: 1024 ** 2, gb: 1024 ** 3 };
const DATE_PATTERN = /^\d{4}-\d{2}-\d{2}$/;
const TOKEN_PATTERN = /^([a-z]+):(.*)$/i;

export function emptySearch(): DriveSearch {
    return { text: '', tokens: [] };
}

export function findFilter(key: string) {
    return searchFilters.find((filter) => filter.key === key.toLowerCase());
}

export function parseTokenDraft(text: string): { filter: SearchFilterDefinition; value: string } | null {
    const match = text.trimStart().match(TOKEN_PATTERN);
    if (!match) return null;
    const filter = findFilter(match[1]);
    if (!filter) return null;
    return { filter, value: filter.allowsSpaces ? match[2].trim() : match[2].trim().toLowerCase() };
}

export function isValidTokenValue(filter: SearchFilterDefinition, value: string) {
    if (filter.values) return filter.values.some((option) => option.value === value);
    if (filter.isDate) return DATE_PATTERN.test(value) && !Number.isNaN(Date.parse(value));
    if (filter.pattern) return filter.pattern.test(value);
    return value.length >= MINIMUM_CONTENT_QUERY_LENGTH;
}

export function withToken(search: DriveSearch, token: SearchToken): DriveSearch {
    const otherTokens = search.tokens.filter((existing) => existing.key !== token.key);
    return { text: '', tokens: [...otherTokens, token] };
}

export function withoutToken(search: DriveSearch, index: number): DriveSearch {
    return { ...search, tokens: search.tokens.filter((_, tokenIndex) => tokenIndex !== index) };
}

export function hasSearch(search: DriveSearch) {
    return search.text.trim().length > 0 || search.tokens.length > 0;
}

export function tokenValue(search: DriveSearch, key: SearchFilterKey) {
    return search.tokens.find((token) => token.key === key)?.value ?? null;
}

export function nameText(search: DriveSearch) {
    return parseTokenDraft(search.text) ? '' : search.text.trim().toLowerCase();
}

function itemDay(item: any) {
    return String(item.updated_at ?? item.created_at ?? '').slice(0, 10);
}

function sizeInBytes(value: string) {
    return Math.round(parseFloat(value) * (SIZE_UNITS[value.replace(/[\d.]/g, '')] ?? 1));
}

function plainExtension(value: string) {
    return value.replace(/^\./, '');
}

function matchesExtension(extension: string, item: any, category: DriveCategory) {
    if (category === 'document') return DOCUMENT_EXTENSIONS[extension] === (item.language ?? 'typst');
    return category === 'file' && itemName(item).toLowerCase().endsWith(`.${extension}`);
}

function matchesSize(item: any, isWanted: (bytes: number) => boolean) {
    return typeof item.size_bytes === 'number' && isWanted(item.size_bytes);
}

function matchesType(type: string, item: any, category: DriveCategory) {
    if (type === 'folder' || type === 'project' || type === 'document') return category === type;
    if (type === 'typst') return category === 'document' && item.language !== 'latex';
    if (type === 'latex') return category === 'document' && item.language === 'latex';
    if (type === 'file') return category === 'file';
    return category === 'file' && fileType(item) === type;
}

function matchesState(state: string, item: any, category: DriveCategory, starredKeys: Set<string>) {
    if (state === 'starred') {
        if (category !== 'document' && category !== 'project') return false;
        return starredKeys.has(starKey(category, item.id));
    }
    if (state === 'public') return Boolean(item.public_role);
    const isShared = Boolean(item.effective_role) && item.effective_role !== 'owner';
    return state === 'shared' ? isShared : !isShared;
}

export function matchesItem(search: DriveSearch, item: any, category: DriveCategory, starredKeys: Set<string>, tagsForItem: Map<string, Tag[]> = new Map()) {
    const text = nameText(search);
    if (text && !(item.title ?? item.name ?? '').toLowerCase().includes(text)) return false;

    for (const token of search.tokens) {
        if (token.key === 'type' && !matchesType(token.value, item, category)) return false;
        if (token.key === 'is' && !matchesState(token.value, item, category, starredKeys)) return false;
        if (token.key === 'ext' && !matchesExtension(plainExtension(token.value), item, category)) return false;
        if (token.key === 'tag' && !hasTag(tagsForItem, category, item.id, token.value)) return false;
        if (token.key === 'role' && item.effective_role !== token.value) return false;
        if (token.key === 'larger' && !matchesSize(item, (bytes) => bytes > sizeInBytes(token.value))) return false;
        if (token.key === 'smaller' && !matchesSize(item, (bytes) => bytes < sizeInBytes(token.value))) return false;
        if (token.key === 'modified' && itemDay(item) < periodStart(token.value)) return false;
        if (token.key === 'on' && itemDay(item) !== token.value) return false;
        if (token.key === 'before' && !(itemDay(item) < token.value)) return false;
        if (token.key === 'after' && !(itemDay(item) > token.value)) return false;
    }
    return true;
}

function contentLanguages(search: DriveSearch): string[] {
    const type = tokenValue(search, 'type');
    const extension = tokenValue(search, 'ext');
    return Object.entries(DOCUMENT_EXTENSIONS)
        .filter(([documentExtension]) => extension === null || plainExtension(extension) === documentExtension)
        .map(([, language]) => language)
        .filter((language) => type === null || type === 'document' || type === language);
}

export function contentTypeAllowed(search: DriveSearch) {
    return contentLanguages(search).length > 0;
}

function contentDateRange(search: DriveSearch) {
    const on = tokenValue(search, 'on');
    const period = tokenValue(search, 'modified');
    const starts = [tokenValue(search, 'after'), on && shiftDay(on, -1), period && shiftDay(periodStart(period), -1)];
    const ends = [tokenValue(search, 'before'), on && shiftDay(on, 1)];
    return {
        after: starts.filter((day): day is string => !!day).sort().at(-1),
        before: ends.filter((day): day is string => !!day).sort().at(0)
    };
}

export function contentSearchParams(search: DriveSearch, text: string) {
    const params = new URLSearchParams({ q: text });
    const languages = contentLanguages(search);
    const state = tokenValue(search, 'is');
    const role = tokenValue(search, 'role');
    const larger = tokenValue(search, 'larger');
    const smaller = tokenValue(search, 'smaller');
    const { before, after } = contentDateRange(search);
    if (languages.length === 1) params.set('language', languages[0]);
    if (state === 'shared' || state === 'owned') params.set('shared', String(state === 'shared'));
    if (state === 'public') params.set('public', 'true');
    if (role) params.set('role', role);
    if (larger) params.set('larger', String(sizeInBytes(larger)));
    if (smaller) params.set('smaller', String(sizeInBytes(smaller)));
    if (before) params.set('before', before);
    if (after) params.set('after', after);
    return params;
}

export async function searchDocumentText(params: URLSearchParams, signal: AbortSignal): Promise<ContentSearchResult[]> {
    const response = await fetch(`/api/docs/search?${params}`, { signal });
    if (!response.ok) throw new Error(await response.text());
    return response.json();
}

export function highlightParts(snippet: string, text: string): { text: string; matched: boolean }[] {
    if (!text) return [{ text: snippet, matched: false }];
    const lowerSnippet = snippet.toLowerCase();
    const lowerText = text.toLowerCase();
    const parts: { text: string; matched: boolean }[] = [];
    let position = 0;
    let matchIndex = lowerSnippet.indexOf(lowerText);
    while (matchIndex !== -1) {
        if (matchIndex > position) parts.push({ text: snippet.slice(position, matchIndex), matched: false });
        parts.push({ text: snippet.slice(matchIndex, matchIndex + text.length), matched: true });
        position = matchIndex + text.length;
        matchIndex = lowerSnippet.indexOf(lowerText, position);
    }
    if (position < snippet.length) parts.push({ text: snippet.slice(position), matched: false });
    return parts;
}
