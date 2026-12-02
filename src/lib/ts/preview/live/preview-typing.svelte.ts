import { EditorView } from '@codemirror/view';
import type { LivePreview } from './live-preview.svelte';

export type SourcePopup = { reason: 'code' | 'error'; message: string };

export const CODE_TEXT_MESSAGE = 'This text comes from code, so it cannot be typed over in the preview. Edit it here.';

export type TypingEditor = { view: EditorView; path: string | undefined };

export class PreviewTyping {
	popup = $state.raw<SourcePopup | null>(null);

	constructor(
		private live: () => LivePreview | null,
		private editor: () => TypingEditor | null
	) {}

	get caret() {
		return this.live()?.caret ?? null;
	}

	followCursor(edited: boolean) {
		const editor = this.editor();
		if (editor?.view.hasFocus) this.live()?.followCursor(editor.path, editor.view.state.selection.main.head, edited);
		else this.live()?.stopFollowingCursor();
	}

	reset() {
		this.live()?.stopFollowingCursor();
		this.popup = null;
	}

	openPopup(popup: SourcePopup) {
		this.popup = popup;
	}

	closePopup() {
		this.popup = null;
		this.editor()?.view.focus();
	}
}

export function caretFollower(onChange: (edited: boolean) => void) {
	return EditorView.updateListener.of((update) => {
		if (update.selectionSet || update.docChanged || update.focusChanged) onChange(update.docChanged);
	});
}

export const hiddenSourceClass = 'fixed left-0 top-0 -z-10 flex h-40 w-[40rem] flex-col overflow-hidden opacity-0 pointer-events-none';

export const sourcePopupClass =
	'fixed bottom-6 left-1/2 z-[60] flex h-72 w-[min(48rem,calc(100%-2rem))] -translate-x-1/2 flex-col overflow-hidden rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] shadow-2xl';
