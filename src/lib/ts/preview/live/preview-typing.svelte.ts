import { get, writable } from 'svelte/store';
import { closeSearchPanel, searchPanelOpen } from '@codemirror/search';
import { EditorView } from '@codemirror/view';
import { slashSessionStore } from '../../editor/slash/slash-session';
import type { ClickTarget, PagePoint } from '../typst-api';
import type { LivePreview } from './live-preview.svelte';
import type { VerticalDirection } from './typing-keys';

export type SourcePopup = { reason: 'code' | 'error'; message: string };

export const editorRevisionStore = writable(0);

export type PageGesture = { extend: boolean; clicks: number };

export const CODE_TEXT_MESSAGE = 'This text comes from code, so it cannot be typed over in the preview. Edit it here.';
const SEARCH_MESSAGE = 'Find in the source';

export type TypingEditor = { view: EditorView; path: string | undefined };

type SourceTarget = Extract<ClickTarget, { kind: 'source' }>;

export class PreviewTyping {
	popup = $state.raw<SourcePopup | null>(null);
	imageSelected = $state(false);

	private moving = false;
	private verticalGoal: { head: number; x: number } | null = null;
	private dragging = false;
	private nextDrag: [PagePoint, PagePoint] | null = null;

	constructor(
		private live: () => LivePreview | null,
		private editor: () => TypingEditor | null
	) {}

	get caret() {
		return this.live()?.caret ?? null;
	}

	get selection() {
		return this.live()?.selection ?? [];
	}

	followCursor(edited: boolean) {
		editorRevisionStore.update((revision) => revision + 1);
		const editor = this.editor();
		const slash = get(slashSessionStore);
		if (!editor || (!editor.view.hasFocus && !slash)) {
			this.live()?.stopFollowingCursor();
			return;
		}
		if (!this.popup && searchPanelOpen(editor.view.state)) this.openPopup({ reason: 'code', message: SEARCH_MESSAGE });
		const { anchor, head } = editor.view.state.selection.main;
		if (slash?.trigger === 'typed') this.live()?.followCursor(editor.path, slash.from, edited);
		else this.live()?.followCursor(editor.path, head, edited, anchor);
	}

	reset() {
		this.live()?.stopFollowingCursor();
		this.imageSelected = false;
		this.popup = null;
	}

	openPopup(popup: SourcePopup) {
		this.popup = popup;
	}

	closePopup() {
		const view = this.editor()?.view;
		if (view) closeSearchPanel(view);
		this.popup = null;
		view?.focus();
	}

	focusEnd() {
		const view = this.editor()?.view;
		if (!view) return;
		view.dispatch({ selection: { anchor: view.state.doc.length } });
		view.focus();
	}

	applyGesture(target: SourceTarget, gesture: PageGesture): boolean {
		const editor = this.editor();
		if (!editor || !this.isOpen(target, editor)) return false;
		const { view } = editor;
		const offset = Math.min(target.offset, view.state.doc.length);
		if (gesture.extend) {
			view.dispatch({ selection: { anchor: view.state.selection.main.anchor, head: offset } });
		} else if (gesture.clicks >= 2 && target.editable) {
			const line = view.state.doc.lineAt(offset);
			const word = view.state.wordAt(offset);
			const range = gesture.clicks === 2 && word ? word : line;
			view.dispatch({ selection: { anchor: range.from, head: range.to } });
		} else {
			return false;
		}
		view.focus();
		return true;
	}

	async selectBetween(start: PagePoint, end: PagePoint) {
		this.nextDrag = [start, end];
		if (this.dragging) return;
		this.dragging = true;
		while (this.nextDrag) {
			const [from, to] = this.nextDrag;
			this.nextDrag = null;
			await this.selectPoints(from, to);
		}
		this.dragging = false;
	}

	moveVertically(view: EditorView, direction: VerticalDirection, extend: boolean): boolean {
		const live = this.live();
		const caret = this.caret;
		if (!live || !caret || this.popup) return false;
		if (!this.moving) void this.moveToLine(live, view, { ...caret, y: caret.y + caret.height / 2 }, direction, extend);
		return true;
	}

	private async moveToLine(live: LivePreview, view: EditorView, from: PagePoint, direction: VerticalDirection, extend: boolean) {
		this.moving = true;
		const before = view.state.selection.main;
		const x = this.verticalGoal?.head === before.head ? this.verticalGoal.x : from.x;
		const target = await live.click({ page: from.page, x, y: from.y }, direction);
		this.moving = false;
		const editor = this.editor();
		if (target?.kind !== 'source' || editor?.view !== view || !this.isOpen(target, editor)) return;
		if (!view.state.selection.main.eq(before)) return;
		const head = Math.min(target.offset, view.state.doc.length);
		this.verticalGoal = { head, x };
		view.dispatch({ selection: { anchor: extend ? before.anchor : head, head } });
	}

	private async selectPoints(start: PagePoint, end: PagePoint) {
		const live = this.live();
		if (!live) return;
		const [from, to] = await Promise.all([live.click(start, 'nearest'), live.click(end, 'nearest')]);
		const editor = this.editor();
		if (!editor || from?.kind !== 'source' || to?.kind !== 'source') return;
		if (!this.isOpen(from, editor) || !this.isOpen(to, editor)) return;
		const { view } = editor;
		const length = view.state.doc.length;
		view.dispatch({ selection: { anchor: Math.min(from.offset, length), head: Math.min(to.offset, length) } });
		view.focus();
	}

	private isOpen(target: SourceTarget, editor: TypingEditor) {
		return (editor.path ?? this.live()?.entrypoint) === target.path;
	}
}

export function caretFollower(onChange: (edited: boolean) => void) {
	return EditorView.updateListener.of((update) => {
		if (update.selectionSet || update.docChanged || update.focusChanged) onChange(update.docChanged);
	});
}
