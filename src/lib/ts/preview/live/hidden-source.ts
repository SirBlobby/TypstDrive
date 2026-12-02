import type { EditorView } from '@codemirror/view';

const HIDDEN_SOURCE_MARKER = 'hidden-source';

export const hiddenSourceClass = `${HIDDEN_SOURCE_MARKER} fixed left-0 top-0 -z-10 flex h-40 w-[40rem] flex-col overflow-hidden opacity-0 pointer-events-none`;

export const sourcePopupClass =
	'fixed bottom-6 left-1/2 z-[60] flex h-72 w-[min(48rem,calc(100%-2rem))] -translate-x-1/2 flex-col overflow-hidden rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] shadow-2xl';

export function isSourceHidden(view: EditorView) {
	return view.dom.closest(`.${HIDDEN_SOURCE_MARKER}`) !== null;
}

export function menuAnchor(view: EditorView, offset: number): { left: number; top: number; bottom: number } | null {
	if (isSourceHidden(view)) {
		const caret = document.querySelector('.typing-caret') ?? document.querySelector('.typing-selection');
		if (caret) return caret.getBoundingClientRect();
	}
	return view.coordsAtPos(Math.min(offset, view.state.doc.length));
}
