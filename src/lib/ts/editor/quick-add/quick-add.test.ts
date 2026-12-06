import { test } from 'node:test';
import assert from 'node:assert/strict';
import { EditorState } from '@codemirror/state';
import { isInsideMath } from './math-templates';
import { sizedBlocks, sizedMatches, startsSizedQuery } from './sized-blocks';

function stateAt(text: string) {
    const cursor = text.indexOf('|');
    return EditorState.create({ doc: text.replace('|', ''), selection: { anchor: cursor } });
}

test('a typed size picks the matching block', () => {
    const [table] = sizedMatches('typst', 'table 4x5');
    assert.equal(table.block.id, 'table');
    assert.deepEqual(table.size, { rows: 4, columns: 5 });
    assert.deepEqual(sizedMatches('typst', 'matrix3')[0].size, { rows: 3, columns: 3 });
});

test('a bare size offers only two dimensional blocks', () => {
    const ids = sizedMatches('latex', '3x4').map(({ block }) => block.id);
    assert.deepEqual(ids, ['table', 'matrix', 'determinant']);
});

test('sizes are kept within limits', () => {
    const [matrix] = sizedMatches('typst', 'matrix 99x99');
    assert.deepEqual(matrix.size, { rows: 12, columns: 12 });
});

test('blocks without a builder for the language are left out', () => {
    assert.equal(sizedMatches('latex', 'columns 3').length, 0);
    assert.equal(sizedMatches('typst', 'columns 3')[0].block.id, 'columns');
});

test('a space only keeps the command list open for sized words', () => {
    assert.ok(startsSizedQuery('table '));
    assert.ok(startsSizedQuery('matrix 3x'));
    assert.ok(!startsSizedQuery('bold '));
    assert.ok(!startsSizedQuery('table hello'));
});

test('math is detected from the dollar signs before the cursor', () => {
    assert.ok(isInsideMath(stateAt('Text $x + |'), 'typst'));
    assert.ok(!isInsideMath(stateAt('Text $x$ and |'), 'typst'));
    assert.ok(!isInsideMath(stateAt('Costs \\$5 |'), 'typst'));
    assert.ok(isInsideMath(stateAt('\\begin{align}\n a |'), 'latex'));
    assert.ok(!isInsideMath(stateAt('\\begin{align} a \\end{align} |'), 'latex'));
});

test('built matrices have the asked number of rows and columns', () => {
    const matrix = sizedBlocks.find((block) => block.id === 'matrix')!;
    const typst = matrix.typst!({ rows: 2, columns: 3 }).math!;
    assert.equal(typst.split(';').length, 2);
    assert.equal(typst.split(';')[0].split(',').length, 3);
    const latex = matrix.latex!({ rows: 3, columns: 2 }).math!;
    assert.equal(latex.split('\\\\').length, 3);
});
