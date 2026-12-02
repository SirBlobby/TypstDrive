export interface OutlineEntry {
	depth: number;
	title: string;
	offset: number;
}

export function parseOutline(text: string, filePath: string): OutlineEntry[] {
	const lower = filePath.toLowerCase();
	if (lower.endsWith('.typ')) return parseTypst(text);
	if (lower.endsWith('.tex')) return parseLatex(text);
	if (lower.endsWith('.md') || lower.endsWith('.markdown')) return parseMarkdown(text);
	return [];
}

function parseTypst(text: string): OutlineEntry[] {
	const entries: OutlineEntry[] = [];
	let offset = 0;
	for (const line of text.split('\n')) {
		const m = line.match(/^(=+)\s+(.+)/);
		if (m) entries.push({ depth: m[1].length, title: m[2].trim(), offset });
		offset += line.length + 1;
	}
	return entries;
}

function parseLatex(text: string): OutlineEntry[] {
	const entries: OutlineEntry[] = [];
	let offset = 0;
	for (const line of text.split('\n')) {
		const m = line.match(/\\((?:sub)*(?:sub)?section)\*?\{([^}]+)\}/);
		if (m) {
			const depth = m[1] === 'section' ? 1 : m[1] === 'subsection' ? 2 : 3;
			entries.push({ depth, title: m[2].trim(), offset });
		}
		offset += line.length + 1;
	}
	return entries;
}

function parseMarkdown(text: string): OutlineEntry[] {
	const entries: OutlineEntry[] = [];
	let offset = 0;
	for (const line of text.split('\n')) {
		const m = line.match(/^(#{1,6})\s+(.+)/);
		if (m) entries.push({ depth: m[1].length, title: m[2].trim(), offset });
		offset += line.length + 1;
	}
	return entries;
}
