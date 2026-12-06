import type * as Y from 'yjs';

export const PNG_ENABLED_KEY = 'pngEnabled';
const OLD_COPY_KEYS = ['svgFileId', 'pngFileId'];

export function imageFileName(title: string, extension: 'svg' | 'png') {
	const base = title.trim().replace(/[\\/:*?"<>|]+/g, '-').replace(/\s+/g, '-') || 'drawing';
	return `${base}.${extension}`;
}

export async function saveDrawingImages(documentId: string, svg: string, png: Blob | null) {
	const form = new FormData();
	form.append('svg', new Blob([svg], { type: 'image/svg+xml' }), 'drawing.svg');
	if (png) form.append('png', png, 'drawing.png');
	await fetch(`/api/docs/${documentId}/drawing-export`, { method: 'PUT', body: form });
}

export async function removeOldDriveCopies(meta: Y.Map<unknown>) {
	for (const key of OLD_COPY_KEYS) {
		const fileId = meta.get(key);
		if (typeof fileId !== 'string') continue;
		const response = await fetch(`/api/files/${fileId}`, { method: 'DELETE' }).catch(() => null);
		if (response && (response.ok || response.status === 404)) meta.delete(key);
	}
}
