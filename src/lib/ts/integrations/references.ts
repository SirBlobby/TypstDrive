export const PERSONAL_LIBRARY = 'me';

export type Csl = Record<string, unknown>;

export interface ReferenceLibrary {
	id: string;
	name: string;
	is_team: boolean;
	can_edit: boolean;
}

export interface ReferenceItem {
	id: string;
	citation_key: string;
	csl: Csl;
	source: 'manual' | 'lookup' | 'zotero' | 'file';
	zotero_library: string | null;
	zotero_key: string | null;
	collections: string[];
	updated_at: string | null;
}

export interface ReferenceCollection {
	id: string;
	name: string;
}

export interface LibraryView {
	account_id: string;
	can_edit: boolean;
	items: ReferenceItem[];
	collections: ReferenceCollection[];
}

export interface ZoteroReference {
	library: string;
	key: string;
	version: number;
}

export interface Incoming {
	csl: Csl;
	zotero: ZoteroReference | null;
}

export interface FieldChange {
	field: string;
	label: string;
	library: string;
	incoming: string;
}

export interface DiffEntry {
	status: 'new' | 'changed' | 'unchanged';
	title: string;
	citation_key: string;
	item_id: string | null;
	changes: FieldChange[];
	incoming: Incoming;
}

export interface RemovedEntry {
	item_id: string;
	title: string;
	citation_key: string;
}

export interface ImportDiff {
	entries: DiffEntry[];
	removed: RemovedEntry[];
}

export type ImportSource =
	| { source: 'file'; file_name: string; text: string }
	| { source: 'zotero'; library_id: string; collection_key: string | null }
	| { source: 'bibliography'; kind: 'document' | 'project'; item_id: string; file_name: string };

export interface ImportChoices {
	add: Incoming[];
	update: { item_id: string; incoming: Incoming }[];
	remove: string[];
	collection_id: string | null;
}

async function readJson<Result>(response: Response): Promise<Result> {
	if (!response.ok) throw new Error((await response.text().catch(() => '')) || 'Request failed');
	return response.json();
}

async function expectSuccess(response: Response) {
	if (!response.ok) throw new Error((await response.text().catch(() => '')) || 'Request failed');
}

function libraryUrl(library: string) {
	return `/api/references/${encodeURIComponent(library)}`;
}

function sendJson(method: string, body: unknown): RequestInit {
	return { method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) };
}

export async function fetchLibraries() {
	return readJson<ReferenceLibrary[]>(await fetch('/api/references'));
}

export async function fetchLibrary(library: string) {
	return readJson<LibraryView>(await fetch(libraryUrl(library)));
}

export async function addReference(library: string, csl: Csl, collectionId: string | null) {
	return readJson<{ id: string }>(await fetch(`${libraryUrl(library)}/items`, sendJson('POST', { csl, collection_id: collectionId })));
}

export async function lookUpReference(library: string, identifier: string, collectionId: string | null) {
	return readJson<{ id: string }>(await fetch(`${libraryUrl(library)}/lookup`, sendJson('POST', { identifier, collection_id: collectionId })));
}

export async function updateReference(library: string, itemId: string, csl: Csl) {
	await expectSuccess(await fetch(`${libraryUrl(library)}/items/${encodeURIComponent(itemId)}`, sendJson('PUT', { csl })));
}

export async function removeReferences(library: string, ids: string[]) {
	await expectSuccess(await fetch(`${libraryUrl(library)}/items/remove`, sendJson('POST', { ids })));
}

export async function createCollection(library: string, name: string) {
	return readJson<ReferenceCollection>(await fetch(`${libraryUrl(library)}/collections`, sendJson('POST', { name })));
}

export async function renameCollection(library: string, collectionId: string, name: string) {
	await expectSuccess(await fetch(`${libraryUrl(library)}/collections/${encodeURIComponent(collectionId)}`, sendJson('PATCH', { name })));
}

export async function deleteCollection(library: string, collectionId: string) {
	await expectSuccess(await fetch(`${libraryUrl(library)}/collections/${encodeURIComponent(collectionId)}`, { method: 'DELETE' }));
}

export async function setCollectionMembership(library: string, collectionId: string, ids: string[], add: boolean) {
	await expectSuccess(await fetch(`${libraryUrl(library)}/collections/${encodeURIComponent(collectionId)}/items`, sendJson('POST', { ids, add })));
}

export async function previewImport(library: string, source: ImportSource) {
	return readJson<ImportDiff>(await fetch(`${libraryUrl(library)}/import/preview`, sendJson('POST', source)));
}

export async function applyImport(library: string, choices: ImportChoices) {
	return readJson<{ added: number; updated: number; removed: number }>(await fetch(`${libraryUrl(library)}/import/apply`, sendJson('POST', choices)));
}

export function exportUrl(library: string, format: 'bibtex' | 'hayagriva', collectionId: string | null) {
	const parameters = new URLSearchParams({ format });
	if (collectionId) parameters.set('collection', collectionId);
	return `${libraryUrl(library)}/export?${parameters}`;
}

function text(csl: Csl, field: string) {
	const value = csl[field];
	return typeof value === 'string' || typeof value === 'number' ? String(value) : '';
}

export function referenceTitle(item: ReferenceItem) {
	return text(item.csl, 'title') || 'Untitled';
}

export function referenceYear(csl: Csl) {
	const issued = csl.issued as { 'date-parts'?: unknown[][] } | undefined;
	const year = issued?.['date-parts']?.[0]?.[0];
	return year === undefined ? '' : String(year);
}

export function referenceAuthors(csl: Csl) {
	const people = (csl.author ?? csl.editor) as { family?: string; given?: string; literal?: string }[] | undefined;
	if (!Array.isArray(people) || people.length === 0) return '';
	const names = people.map((person) => person.literal ?? person.family ?? '').filter(Boolean);
	if (names.length > 3) return `${names[0]} et al.`;
	return names.join(', ');
}

export function referenceVenue(csl: Csl) {
	return text(csl, 'container-title') || text(csl, 'publisher');
}

export function matchesQuery(item: ReferenceItem, query: string) {
	const needle = query.trim().toLowerCase();
	if (!needle) return true;
	const haystack = [item.citation_key, referenceTitle(item), referenceAuthors(item.csl), referenceVenue(item.csl), referenceYear(item.csl), text(item.csl, 'DOI')]
		.join(' ')
		.toLowerCase();
	return needle.split(/\s+/).every((word) => haystack.includes(word));
}
