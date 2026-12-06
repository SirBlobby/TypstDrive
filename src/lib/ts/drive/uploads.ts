import type { DocumentLanguage } from '../editor/document-language';

const DRAWING_EXTENSION = /\.excalidraw$/i;

async function createDocument(title: string, folderId: string | null, content: string, language: DocumentLanguage | 'drawing') {
    return fetch('/api/docs', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ title, folder_id: folderId || undefined, content, language })
    });
}

export type DriveUploadResult = { fontFamilies: string[]; failed: string[] };

export async function uploadToDrive(files: FileList, folderId: string | null, latexEnabled: boolean): Promise<DriveUploadResult> {
    const fontFamilies: string[] = [];
    const failed: string[] = [];
    for (const file of files) {
        const drawingMatch = file.name.match(DRAWING_EXTENSION);
        if (drawingMatch) {
            const created = await createDocument(file.name.slice(0, -drawingMatch[0].length), folderId, await file.text(), 'drawing');
            if (!created.ok) failed.push(`${file.name}: ${await created.text()}`);
            continue;
        }
        const sourceMatch = file.name.match(latexEnabled ? /\.(typ|tex)$/i : /\.(typ)$/i);
        if (sourceMatch) {
            const title = file.name.slice(0, -sourceMatch[0].length);
            const language = sourceMatch[1].toLowerCase() === 'tex' ? 'latex' : 'typst';
            await createDocument(title, folderId, await file.text(), language);
            continue;
        }
        const form = new FormData();
        form.append('file', file);
        const response = await fetch(`/api/files${folderId ? `?folder_id=${folderId}` : ''}`, { method: 'POST', body: form });
        if (!response.ok) {
            failed.push(`${file.name}: ${await response.text()}`);
            continue;
        }
        const uploaded: { font_families?: string[] } = await response.json().catch(() => ({}));
        fontFamilies.push(...(uploaded.font_families ?? []).filter((family) => !fontFamilies.includes(family)));
    }
    return { fontFamilies, failed };
}

export async function importWithPandoc(file: File, folderId: string | null): Promise<string> {
    const form = new FormData();
    form.append('file', file);
    const converted = await fetch('/api/import/pandoc', { method: 'POST', body: form });
    if (!converted.ok) throw new Error(`Failed to import document: ${await converted.text()}`);
    const created = await createDocument(file.name.replace(/\.[^/.]+$/, ''), folderId, await converted.text(), 'typst');
    if (!created.ok) throw new Error('Failed to create imported document.');
    return (await created.json()).id;
}
