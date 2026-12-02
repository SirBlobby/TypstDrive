import type { EditorState } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';
import { calleeName, findCall, namedArgument, nodeText, setNamedArgument, type SyntaxNode } from './typst-calls';

export interface ImageDetails {
    width: string;
    alt: string;
    canDelete: boolean;
}

const LENGTH = /^(auto|\d+(\.\d+)?(%|pt|mm|cm|in|em))$/;

export function startsImageCall(text: string, offset: number) {
    return /^#?image\s*\(/.test(text.slice(offset, offset + 40));
}

export function isImageWidth(width: string) {
    return LENGTH.test(width);
}

function currentImage(state: EditorState) {
    return findCall(state, state.selection.main.head, 'image');
}

function deletionRange(state: EditorState, image: SyntaxNode): { from: number; to: number } | null {
    const container = image.parent?.name === 'Args' ? image.parent.parent : null;
    const target = container && calleeName(state, container) === 'figure' ? container : image;
    if (state.doc.sliceString(Math.max(0, target.from - 1), target.from) !== '#') return null;
    return { from: target.from - 1, to: target.to };
}

export function imageDetails(state: EditorState): ImageDetails | null {
    const image = currentImage(state);
    if (!image) return null;
    const width = namedArgument(state, image, 'width');
    const alt = namedArgument(state, image, 'alt');
    return {
        width: width ? nodeText(state, width.value) : 'auto',
        alt: alt?.value.name === 'Str' ? nodeText(state, alt.value).slice(1, -1).replace(/\\(["\\])/g, '$1') : '',
        canDelete: deletionRange(state, image) !== null
    };
}

function setImageArgument(view: EditorView, name: string, value: string | null) {
    const image = currentImage(view.state);
    const change = image ? setNamedArgument(view.state, image, name, value) : null;
    if (change) view.dispatch({ changes: change, userEvent: 'input' });
}

export function setImageWidth(view: EditorView, width: string) {
    if (isImageWidth(width)) setImageArgument(view, 'width', width === 'auto' ? null : width);
}

export function setImageAlt(view: EditorView, alt: string) {
    const escaped = alt.replace(/[\\"]/g, '\\$&').replace(/\s+/g, ' ').trim();
    setImageArgument(view, 'alt', escaped ? `"${escaped}"` : null);
}

export function deleteImage(view: EditorView) {
    const image = currentImage(view.state);
    const range = image ? deletionRange(view.state, image) : null;
    if (range) view.dispatch({ changes: range, userEvent: 'delete' });
    view.focus();
}
