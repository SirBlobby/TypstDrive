import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { currentRowKey, outlineRows, visibleRows } from './outline-tree';

const entries = [
	{ depth: 1, title: 'Intro', offset: 0 },
	{ depth: 1, title: 'Background', offset: 100 },
	{ depth: 2, title: 'Typst', offset: 150 },
	{ depth: 2, title: 'LaTeX', offset: 200 },
	{ depth: 1, title: 'Results', offset: 300 }
];

describe('outline tree', () => {
	test('marks parents and levels', () => {
		const rows = outlineRows(entries);
		assert.deepEqual(rows.map((row) => [row.level, row.hasChildren]), [[0, false], [0, true], [1, false], [1, false], [0, false]]);
	});

	test('folding hides the children of a section', () => {
		const rows = outlineRows(entries);
		const shown = visibleRows(rows, new Set([rows[1].key]), '');
		assert.deepEqual(shown.map((row) => row.entry.title), ['Intro', 'Background', 'Results']);
	});

	test('a filter shows matching headings only', () => {
		const rows = outlineRows(entries);
		assert.deepEqual(visibleRows(rows, new Set(), 'tex').map((row) => row.entry.title), ['LaTeX']);
	});

	test('the current section follows the cursor, or its folded parent', () => {
		const rows = outlineRows(entries);
		assert.equal(currentRowKey(rows, rows, 210), rows[3].key);
		const folded = visibleRows(rows, new Set([rows[1].key]), '');
		assert.equal(currentRowKey(rows, folded, 210), rows[1].key);
		assert.equal(currentRowKey(rows, rows, null), null);
	});
});
