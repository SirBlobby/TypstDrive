import { balancedGroup, cleanLatexTitle, cleanMarkdownTitle, cleanTypstTitle } from './outline-titles';

export interface OutlineEntry {
	depth: number;
	title: string;
	offset: number;
}

interface Heading {
	depth: number;
	title: string;
}

type LineReader = (line: string) => Heading | null;

const LATEX_LEVELS = ['chapter', 'section', 'subsection', 'subsubsection'];
const LATEX_HEADING = /\\(chapter|section|subsection|subsubsection)\*?(?:\[[^\]]*\])?(?=\{)/;
const LATEX_CODE_START = /\\begin\{(verbatim|lstlisting|minted)\*?\}/;
const LATEX_CODE_END = /\\end\{(verbatim|lstlisting|minted)\*?\}/;

const OUTLINE_EXTENSIONS = ['.typ', '.tex', '.md', '.markdown'];

export function hasOutline(filePath: string): boolean {
	const lower = filePath.toLowerCase();
	return OUTLINE_EXTENSIONS.some((extension) => lower.endsWith(extension));
}

export function parseOutline(text: string, filePath: string): OutlineEntry[] {
	const lower = filePath.toLowerCase();
	if (lower.endsWith('.typ')) return collectHeadings(text, typstReader());
	if (lower.endsWith('.tex')) return collectHeadings(text, latexReader());
	if (lower.endsWith('.md') || lower.endsWith('.markdown')) return collectHeadings(text, markdownReader());
	return [];
}

function collectHeadings(text: string, readLine: LineReader): OutlineEntry[] {
	const entries: OutlineEntry[] = [];
	let offset = 0;
	for (const line of text.split('\n')) {
		const heading = readLine(line);
		if (heading) entries.push({ ...heading, offset });
		offset += line.length + 1;
	}
	return entries;
}

function markedHeading(line: string, pattern: RegExp, clean: (raw: string) => string): Heading | null {
	const match = line.match(pattern);
	if (!match) return null;
	const title = clean(match[2]);
	return title ? { depth: match[1].length, title } : null;
}

function typstReader(): LineReader {
	let openFenceLength = 0;
	return (line) => {
		const startedInCode = openFenceLength > 0;
		for (const [fence] of line.matchAll(/`{3,}/g)) {
			if (openFenceLength === 0) openFenceLength = fence.length;
			else if (fence.length >= openFenceLength) openFenceLength = 0;
		}
		return startedInCode ? null : markedHeading(line, /^(=+)\s+(.+)/, cleanTypstTitle);
	};
}

function markdownReader(): LineReader {
	let openFence = '';
	return (line) => {
		const fence = line.match(/^ {0,3}(`{3,}|~{3,})(.*)$/);
		if (openFence) {
			if (fence && fence[1].startsWith(openFence) && !fence[2].trim()) openFence = '';
			return null;
		}
		if (fence) {
			openFence = fence[1];
			return null;
		}
		return markedHeading(line, /^(#{1,6})\s+(.+)/, cleanMarkdownTitle);
	};
}

function latexReader(): LineReader {
	let insideCode = false;
	return (line) => {
		if (insideCode) {
			insideCode = !LATEX_CODE_END.test(line);
			return null;
		}
		if (line.trimStart().startsWith('%')) return null;
		if (LATEX_CODE_START.test(line)) {
			insideCode = !LATEX_CODE_END.test(line);
			return null;
		}
		const match = line.match(LATEX_HEADING);
		if (!match || match.index === undefined) return null;
		const group = balancedGroup(line, match.index + match[0].length);
		const title = group === null ? '' : cleanLatexTitle(group);
		return title ? { depth: LATEX_LEVELS.indexOf(match[1]) + 1, title } : null;
	};
}
