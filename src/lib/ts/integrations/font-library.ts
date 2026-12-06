export const SERVER_LIBRARY = 'server';
export const PERSONAL_LIBRARY = 'me';

export interface FontFile {
	id: string;
	file_name: string;
	weight: number;
	style: string;
	size_bytes: number;
	missing: boolean;
}

export interface FontFamily {
	id: string;
	family: string;
	source: 'upload' | 'google';
	files: FontFile[];
}

export interface FontLibrary {
	can_edit: boolean;
	families: FontFamily[];
}

export interface SkippedFile {
	name: string;
	reason: string;
}

export interface AddedFonts {
	families: string[];
	skipped: SkippedFile[];
}

export interface GoogleFamily {
	family: string;
	category: string;
	styles: string[];
}

export interface FontGroup {
	label: string;
	families: string[];
}

export interface FontPolicy {
	google_enabled: boolean;
}

const WEIGHT_NAMES: Record<number, string> = {
	100: 'Thin',
	200: 'Extra Light',
	300: 'Light',
	400: 'Regular',
	500: 'Medium',
	600: 'Semibold',
	700: 'Bold',
	800: 'Extra Bold',
	900: 'Black'
};

async function readJson<Result>(response: Response): Promise<Result> {
	if (!response.ok) throw new Error((await response.text().catch(() => '')) || 'Request failed');
	return response.json();
}

async function expectSuccess(response: Response) {
	if (!response.ok) throw new Error((await response.text().catch(() => '')) || 'Request failed');
}

function libraryUrl(library: string) {
	return `/api/fonts/libraries/${encodeURIComponent(library)}`;
}

export function styleLabel(file: Pick<FontFile, 'weight' | 'style'>) {
	const weight = WEIGHT_NAMES[file.weight] ?? String(file.weight);
	if (file.style === 'normal') return weight;
	return file.weight === 400 ? 'Italic' : `${weight} Italic`;
}

export function fontFileUrl(fileId: string) {
	return `/api/fonts/files/${encodeURIComponent(fileId)}`;
}

export async function fetchFontLibrary(library: string) {
	return readJson<FontLibrary>(await fetch(libraryUrl(library)));
}

export async function uploadFonts(library: string, files: File[]) {
	const body = new FormData();
	for (const file of files) body.append('files', file, file.name);
	return readJson<AddedFonts>(await fetch(`${libraryUrl(library)}/upload`, { method: 'POST', body }));
}

export async function importGoogleFamily(library: string, family: string) {
	return readJson<AddedFonts>(
		await fetch(`${libraryUrl(library)}/google`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ family })
		})
	);
}

export async function removeFontFamily(library: string, familyId: string) {
	await expectSuccess(await fetch(`${libraryUrl(library)}/families/${encodeURIComponent(familyId)}`, { method: 'DELETE' }));
}

export async function removeFontFile(library: string, fileId: string) {
	await expectSuccess(await fetch(`${libraryUrl(library)}/files/${encodeURIComponent(fileId)}`, { method: 'DELETE' }));
}

export async function searchGoogleFonts(query: string) {
	return readJson<GoogleFamily[]>(await fetch(`/api/fonts/google?query=${encodeURIComponent(query)}`));
}

export async function fetchAvailableFonts(target: { documentId?: string; projectId?: string }): Promise<FontGroup[]> {
	const parameters = new URLSearchParams();
	if (target.documentId) parameters.set('document_id', target.documentId);
	if (target.projectId) parameters.set('project_id', target.projectId);
	const response = await fetch(`/api/fonts/available?${parameters}`);
	if (!response.ok) return [];
	return response.json();
}

export async function fetchFontPolicy() {
	return readJson<FontPolicy>(await fetch('/api/fonts/policy'));
}

export async function fetchFontAdminPolicy() {
	return readJson<FontPolicy>(await fetch('/api/admin/font-policy'));
}

export async function saveFontAdminPolicy(policy: FontPolicy) {
	return readJson<FontPolicy>(
		await fetch('/api/admin/font-policy', { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(policy) })
	);
}

const loadedPreviews = new Map<string, Promise<string | null>>();

export function previewFamilyName(fileId: string) {
	return `font-preview-${fileId}`;
}

export function loadFontPreview(fileId: string): Promise<string | null> {
	let pending = loadedPreviews.get(fileId);
	if (!pending) {
		const name = previewFamilyName(fileId);
		pending = new FontFace(name, `url(${fontFileUrl(fileId)})`)
			.load()
			.then((face) => {
				document.fonts.add(face);
				return name;
			})
			.catch(() => null);
		loadedPreviews.set(fileId, pending);
	}
	return pending;
}
