import { describe, test } from 'node:test';
import assert from 'node:assert/strict';
import { parseOutline } from './outline';

function titles(text: string, path: string) {
	return parseOutline(text, path).map((entry) => [entry.depth, entry.title]);
}

describe('outline titles', () => {
	test('Typst headings drop labels and markup', () => {
		assert.deepEqual(titles('= System Overview <sec:overview>\n== *Bold* and _italic_ `code`\n== #emph[Emphasis] here', 'main.typ'), [
			[1, 'System Overview'],
			[2, 'Bold and italic code'],
			[2, 'Emphasis here']
		]);
	});

	test('LaTeX headings read nested braces and drop labels', () => {
		assert.deepEqual(titles('\\section{The \\emph{Big} Idea}\\label{sec:idea}\n\\subsection*{A \\& B}', 'main.tex'), [
			[2, 'The Big Idea'],
			[3, 'A & B']
		]);
	});

	test('Markdown headings drop ids, links and emphasis', () => {
		assert.deepEqual(titles('# Intro {#intro}\n## See [the docs](https://example.com) **now**', 'notes.md'), [
			[1, 'Intro'],
			[2, 'See the docs now']
		]);
	});

	test('headings in code blocks are skipped', () => {
		assert.deepEqual(titles('= Real\n```\n= Not a heading\n```', 'main.typ'), [[1, 'Real']]);
	});
});
