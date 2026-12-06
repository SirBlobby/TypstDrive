import type { OutlineEntry } from './outline';

export interface OutlineRow {
	key: string;
	entry: OutlineEntry;
	level: number;
	hasChildren: boolean;
}

export function outlineRows(entries: OutlineEntry[]): OutlineRow[] {
	const topDepth = Math.min(...entries.map((entry) => entry.depth));
	const seen = new Map<string, number>();
	return entries.map((entry, index) => {
		const base = `${entry.depth}:${entry.title}`;
		const occurrence = seen.get(base) ?? 0;
		seen.set(base, occurrence + 1);
		const next = entries[index + 1];
		return { key: `${base}:${occurrence}`, entry, level: entry.depth - topDepth, hasChildren: !!next && next.depth > entry.depth };
	});
}

export function visibleRows(rows: OutlineRow[], collapsed: Set<string>, filter: string): OutlineRow[] {
	const query = filter.trim().toLowerCase();
	if (query) return rows.filter((row) => row.entry.title.toLowerCase().includes(query));
	const visible: OutlineRow[] = [];
	let hiddenBelowDepth: number | null = null;
	for (const row of rows) {
		if (hiddenBelowDepth !== null && row.entry.depth > hiddenBelowDepth) continue;
		hiddenBelowDepth = null;
		visible.push(row);
		if (collapsed.has(row.key)) hiddenBelowDepth = row.entry.depth;
	}
	return visible;
}

export function currentRowKey(rows: OutlineRow[], visible: OutlineRow[], offset: number | null): string | null {
	if (offset === null) return null;
	let current = -1;
	for (let index = 0; index < rows.length && rows[index].entry.offset <= offset; index++) current = index;
	if (current === -1) return null;
	const visibleKeys = new Set(visible.map((row) => row.key));
	let depth = rows[current].entry.depth + 1;
	for (let index = current; index >= 0; index--) {
		const row = rows[index];
		if (row.entry.depth >= depth) continue;
		if (visibleKeys.has(row.key)) return row.key;
		depth = row.entry.depth;
	}
	return null;
}

export function parentKeys(rows: OutlineRow[]): string[] {
	return rows.filter((row) => row.hasChildren).map((row) => row.key);
}
