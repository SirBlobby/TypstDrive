import * as Y from 'yjs';
import { buildThreads, type CommentView } from '../../review/comments';
import { resolveRange } from '../../review/anchors';
import { itemFileId, type ReviewSource } from '../../review/target';
import type { MarkPosition, MarkRequest } from '../typst-api';
import type { LivePreview } from './live-preview.svelte';

export interface MarkSource extends ReviewSource {
	path: string | undefined;
	fileId: string | null;
}

type MarkStyle = { kind: 'comment'; threadId: string; active: boolean } | { kind: 'cursor'; name: string; color: string };

export type PageMark = MarkPosition & MarkStyle;

type MarkDefinition = { request: MarkRequest; style: MarkStyle };

const DEFAULT_CURSOR_COLOR = '#30bced';

function commentDefinitions(source: MarkSource, comments: CommentView[], activeThread: string | null): MarkDefinition[] {
	const definitions: MarkDefinition[] = [];
	for (const { root } of buildThreads(comments)) {
		if (root.resolved || itemFileId(root) !== source.fileId) continue;
		const range = resolveRange(source.doc, root);
		if (!range || range.to <= range.from) continue;
		definitions.push({
			request: { id: `comment:${root.id}`, path: source.path, ...range },
			style: { kind: 'comment', threadId: root.id, active: root.id === activeThread }
		});
	}
	return definitions;
}

function cursorIndex(source: MarkSource, position: unknown): number | null {
	if (!position) return null;
	const absolute = Y.createAbsolutePositionFromRelativePosition(Y.createRelativePositionFromJSON(position), source.doc);
	return absolute && absolute.type === source.text ? absolute.index : null;
}

function cursorDefinitions(source: MarkSource): MarkDefinition[] {
	const definitions: MarkDefinition[] = [];
	if (!source.awareness) return definitions;
	for (const [clientId, state] of source.awareness.getStates()) {
		if (clientId === source.awareness.clientID || !state.user) continue;
		if (source.fileId && state.activeFile && state.activeFile !== source.fileId) continue;
		const anchor = cursorIndex(source, state.cursor?.anchor);
		const head = cursorIndex(source, state.cursor?.head);
		if (anchor === null || head === null) continue;
		definitions.push({
			request: { id: `cursor:${source.fileId ?? ''}:${clientId}`, path: source.path, from: Math.min(anchor, head), to: Math.max(anchor, head), caret: head },
			style: { kind: 'cursor', name: state.user.name ?? 'Anonymous', color: state.user.color ?? DEFAULT_CURSOR_COLOR }
		});
	}
	return definitions;
}

export class PageMarks {
	private styles = $state.raw<Map<string, MarkStyle>>(new Map());

	constructor(private live: () => LivePreview | null) {}

	get shown(): PageMark[] {
		const marks: PageMark[] = [];
		for (const position of this.live()?.markPositions ?? []) {
			const style = this.styles.get(position.id);
			if (style) marks.push({ ...position, ...style });
		}
		return marks;
	}

	update(sources: MarkSource[], comments: CommentView[], activeThread: string | null) {
		const definitions = sources.flatMap((source) => [...cursorDefinitions(source), ...commentDefinitions(source, comments, activeThread)]);
		this.styles = new Map(definitions.map(({ request, style }) => [request.id, style]));
		this.live()?.setMarks(definitions.map(({ request }) => request));
	}

	clear() {
		this.styles = new Map();
		this.live()?.setMarks([]);
	}
}
