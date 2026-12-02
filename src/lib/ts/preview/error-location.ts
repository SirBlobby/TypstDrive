import type { Diagnostic } from './typst-api';

export type ErrorLocation = { line: number; before: string; marked: string; after: string };

const CONTEXT_LENGTH = 60;

export function locateError(source: string, error: Diagnostic): ErrorLocation | null {
	if (error.from == null || error.from > source.length) return null;
	const start = error.from;
	const lineStart = start === 0 ? 0 : source.lastIndexOf('\n', start - 1) + 1;
	const nextBreak = source.indexOf('\n', start);
	const lineEnd = nextBreak === -1 ? source.length : nextBreak;
	const end = Math.min(Math.max(error.to ?? start, start), lineEnd);
	return {
		line: source.slice(0, lineStart).split('\n').length,
		before: source.slice(Math.max(lineStart, start - CONTEXT_LENGTH), start).trimStart(),
		marked: source.slice(start, end),
		after: source.slice(end, Math.min(lineEnd, end + CONTEXT_LENGTH))
	};
}
