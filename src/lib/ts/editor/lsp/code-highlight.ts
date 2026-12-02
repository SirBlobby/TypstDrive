import { highlightingFor } from '@codemirror/language';
import type { EditorView } from '@codemirror/view';
import { highlightCode, tags, type Tag } from '@lezer/highlight';
import { typst_lezer } from 'codemirror-lang-typst/lezer';

interface ModeWrapper {
	before: string;
	after: string;
}

const markupMode: ModeWrapper = { before: '', after: '' };
const codeMode: ModeWrapper = { before: '#{', after: '}' };
const mathMode: ModeWrapper = { before: '$', after: '$' };

const modesByLanguage = new Map<string, ModeWrapper>([
	['typ', markupMode],
	['typst', markupMode],
	['example', markupMode],
	['typc', codeMode],
	['typm', mathMode]
]);

const typstParser = typst_lezer().language.parser;

function languageOf(codeElement: HTMLElement): string {
	return /(?:^|\s)language-(\S+)/.exec(codeElement.className)?.[1] ?? '';
}

function highlightedTypst(code: string, mode: ModeWrapper, view: EditorView): DocumentFragment {
	const fragment = document.createDocumentFragment();
	const wrappedCode = mode.before + code + mode.after;
	const codeStart = mode.before.length;
	const highlighter = {
		style: (nodeTags: readonly Tag[]) => (nodeTags.includes(tags.invalid) ? null : highlightingFor(view.state, nodeTags))
	};

	function addText(text: string, classes: string) {
		if (!classes) {
			fragment.append(text);
			return;
		}
		const span = document.createElement('span');
		span.className = classes;
		span.textContent = text;
		fragment.append(span);
	}

	highlightCode(
		wrappedCode,
		typstParser.parse(wrappedCode),
		highlighter,
		addText,
		() => fragment.append('\n'),
		codeStart,
		codeStart + code.length
	);
	return fragment;
}

export function highlightCodeBlocks(container: HTMLElement, view: EditorView) {
	for (const codeElement of container.querySelectorAll<HTMLElement>('pre > code')) {
		const mode = modesByLanguage.get(languageOf(codeElement));
		const alreadyHighlighted = codeElement.childElementCount > 0;
		if (!mode || alreadyHighlighted) continue;
		codeElement.replaceChildren(highlightedTypst(codeElement.textContent ?? '', mode, view));
	}
}
