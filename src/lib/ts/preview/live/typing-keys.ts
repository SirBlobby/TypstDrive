import { syntaxTree } from '@codemirror/language';
import { Prec, type EditorState, type Extension, type TransactionSpec } from '@codemirror/state';
import { keymap, type EditorView } from '@codemirror/view';
import { isSourceHidden } from './hidden-source';

export type VerticalDirection = 'above' | 'below';

const CODE_NODES = new Set(['Raw', 'Equation', 'CodeBlock', 'Args', 'Code', 'Params', 'Array', 'Dict', 'Parenthesized']);
const LIST_LINE = /^(\s*)([-+]|\d+\.)(\s+)(.*)$/;

function isInMarkup(state: EditorState, position: number) {
	for (let node = syntaxTree(state).resolveInner(position, -1); ; ) {
		if (node.name === 'Markup' || node.name === 'ContentBlock') return true;
		if (CODE_NODES.has(node.name)) return false;
		if (!node.parent) return true;
		node = node.parent;
	}
}

function insertText(view: EditorView, from: number, to: number, insert: string) {
	const change: TransactionSpec = { changes: { from, to, insert }, selection: { anchor: from + insert.length }, userEvent: 'input' };
	view.dispatch(change);
	return true;
}

function startParagraph(view: EditorView) {
	const { from, to } = view.state.selection.main;
	if (!isSourceHidden(view) || !isInMarkup(view.state, from)) return false;
	const line = view.state.doc.lineAt(from);
	const listItem = LIST_LINE.exec(line.text);
	if (listItem) {
		const [, indent, marker, gap, content] = listItem;
		const contentStart = line.from + indent.length + marker.length + gap.length;
		if (!content.trim()) return insertText(view, line.from, line.to, '\n');
		if (from >= contentStart) {
			const nextMarker = /^\d/.test(marker) ? `${parseInt(marker, 10) + 1}.` : marker;
			return insertText(view, from, to, `\n${indent}${nextMarker} `);
		}
	}
	return insertText(view, from, to, line.text.trim() ? '\n\n' : '\n');
}

function breakLine(view: EditorView) {
	const { from, to } = view.state.selection.main;
	if (!isSourceHidden(view) || !isInMarkup(view.state, from)) return false;
	return insertText(view, from, to, ' \\\n');
}

export function previewTypingKeys(moveVertically: (view: EditorView, direction: VerticalDirection, extend: boolean) => boolean): Extension {
	const move = (direction: VerticalDirection, extend: boolean) => (view: EditorView) =>
		isSourceHidden(view) && moveVertically(view, direction, extend);
	return Prec.high(
		keymap.of([
			{ key: 'Enter', run: startParagraph, shift: breakLine },
			{ key: 'ArrowUp', run: move('above', false), shift: move('above', true) },
			{ key: 'ArrowDown', run: move('below', false), shift: move('below', true) }
		])
	);
}
