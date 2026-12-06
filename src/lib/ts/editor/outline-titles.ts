function collapseSpaces(text: string) {
	return text.replace(/\s+/g, ' ').trim();
}

export function cleanTypstTitle(raw: string): string {
	return collapseSpaces(
		raw
			.replace(/\s*<[\w:.\-]+>\s*$/, '')
			.replace(/#label\([^)]*\)/g, '')
			.replace(/#[\w.]+\[([^\]]*)\]/g, '$1')
			.replace(/#[\w.]+\([^)]*\)/g, '')
			.replace(/\\(.)/g, '$1')
			.replace(/[*_`]/g, '')
			.replace(/\$([^$]*)\$/g, '$1')
	);
}

export function cleanMarkdownTitle(raw: string): string {
	return collapseSpaces(
		raw
			.replace(/\s*\{#[\w\-]+\}\s*$/, '')
			.replace(/\s+#+\s*$/, '')
			.replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
			.replace(/`([^`]*)`/g, '$1')
			.replace(/(\*\*|__|\*|_)(.+?)\1/g, '$2')
	);
}

export function cleanLatexTitle(raw: string): string {
	let text = raw.replace(/\\label\{[^}]*\}/g, '');
	let previous = '';
	while (previous !== text) {
		previous = text;
		text = text.replace(/\\[a-zA-Z]+\*?(?:\[[^\]]*\])?\{([^{}]*)\}/g, '$1');
	}
	return collapseSpaces(
		text
			.replace(/\\\\/g, ' ')
			.replace(/~/g, ' ')
			.replace(/\\([&%$#_{}])/g, '$1')
			.replace(/\\[a-zA-Z]+\*?/g, '')
			.replace(/[{}]/g, '')
	);
}

export function balancedGroup(text: string, open: number): string | null {
	if (text[open] !== '{') return null;
	let depth = 0;
	for (let index = open; index < text.length; index++) {
		const character = text[index];
		if (character === '\\') {
			index++;
			continue;
		}
		if (character === '{') depth++;
		else if (character === '}' && --depth === 0) return text.slice(open + 1, index);
	}
	return null;
}
