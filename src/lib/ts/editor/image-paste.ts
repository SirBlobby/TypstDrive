import type { EditorView } from '@codemirror/view';
import type { ImageCodeFormat, ImageLibrary } from './image-library';

const UPLOADING_TEXT = 'Uploading image...';

function imageFiles(files: FileList | null | undefined): File[] {
    return [...(files ?? [])].filter((file) => file.type.startsWith('image/'));
}

function extensionFor(file: File): string {
    const fromName = /\.([a-z0-9]+)$/i.exec(file.name)?.[1];
    if (fromName) return fromName.toLowerCase();
    return file.type.split('/')[1]?.replace('jpeg', 'jpg').replace('svg+xml', 'svg') || 'png';
}

function pastedName(file: File, index: number): string {
    const stamp = new Date().toISOString().slice(0, 19).replace('T', '-').replaceAll(':', '');
    const suffix = index > 0 ? `-${index + 1}` : '';
    return `pasted-${stamp}${suffix}.${extensionFor(file)}`;
}

function isGenericName(file: File): boolean {
    return !file.name || /^image\.(png|jpe?g|gif|webp)$/i.test(file.name);
}

function placeholderRange(view: EditorView, marker: string, near: number): { from: number; to: number } | null {
    const text = view.state.doc.toString();
    const before = text.lastIndexOf(marker, near + marker.length);
    const index = before >= 0 ? before : text.indexOf(marker);
    return index >= 0 ? { from: index, to: index + marker.length } : null;
}

async function uploadAndInsert(view: EditorView, files: File[], position: number, library: ImageLibrary, format: ImageCodeFormat) {
    const marker = files.length > 1 ? `${UPLOADING_TEXT} (${files.length})` : UPLOADING_TEXT;
    view.dispatch({ changes: { from: position, insert: marker }, userEvent: 'input.paste' });
    const lines: string[] = [];
    for (const [index, file] of files.entries()) {
        const named = isGenericName(file) ? new File([file], pastedName(file, index), { type: file.type }) : file;
        try {
            lines.push(format.build(await library.upload(named), format.defaultWidth));
        } catch (error) {
            lines.push(`// ${named.name}: ${(error as Error).message || 'upload failed'}`);
        }
    }
    const range = placeholderRange(view, marker, position);
    if (!range) return;
    view.dispatch({ changes: { ...range, insert: lines.join('\n') }, userEvent: 'input.paste' });
}

export function attachImagePaste(view: EditorView, library: ImageLibrary, format: ImageCodeFormat): () => void {
    const handlePaste = (event: ClipboardEvent) => {
        const files = imageFiles(event.clipboardData?.files);
        if (files.length === 0 || view.state.readOnly) return;
        event.preventDefault();
        const selection = view.state.selection.main;
        if (!selection.empty) view.dispatch({ changes: { from: selection.from, to: selection.to }, selection: { anchor: selection.from } });
        uploadAndInsert(view, files, view.state.selection.main.head, library, format);
    };

    const handleDrop = (event: DragEvent) => {
        const files = imageFiles(event.dataTransfer?.files);
        if (files.length === 0 || view.state.readOnly) return;
        event.preventDefault();
        const position = view.posAtCoords({ x: event.clientX, y: event.clientY }) ?? view.state.selection.main.head;
        uploadAndInsert(view, files, position, library, format);
    };

    view.dom.addEventListener('paste', handlePaste, true);
    view.dom.addEventListener('drop', handleDrop, true);
    return () => {
        view.dom.removeEventListener('paste', handlePaste, true);
        view.dom.removeEventListener('drop', handleDrop, true);
    };
}
