import type { EditorView } from '@codemirror/view';
import { buildTable, insertAtCursor, insertBlock } from '../insert';
import { buildLatexTable } from '../latex-actions';
import { isInsideMath, type QuickAddLanguage } from './math-templates';

export type Size = { rows: number; columns: number };

type Built = { block: string; math?: string };
type Builder = (size: Size) => Built;

export interface SizedBlock {
    id: string;
    word: string;
    label: string;
    icon: string;
    keywords: string[];
    twoDimensional: boolean;
    defaultSize: Size;
    maxRows: number;
    maxColumns: number;
    inMathPanel: boolean;
    typst?: Builder;
    latex?: Builder;
}

const range = (count: number) => Array.from({ length: count }, (_, index) => index + 1);

function entry(row: number, column: number, language: QuickAddLanguage) {
    const index = row < 10 && column < 10 ? `${row}${column}` : `${row},${column}`;
    return language === 'typst' ? `a_(${index})` : `a_{${index}}`;
}

function typstMatrix(size: Size, delimiter = '') {
    const rows = range(size.rows).map((row) => range(size.columns).map((column) => entry(row, column, 'typst')).join(', '));
    const math = `mat(${delimiter}\n  ${rows.join(';\n  ')}\n)`;
    return { math, block: `$ ${math} $` };
}

function latexMatrix(size: Size, environment: string) {
    const rows = range(size.rows).map((row) => range(size.columns).map((column) => entry(row, column, 'latex')).join(' & '));
    const math = `\\begin{${environment}}\n  ${rows.join(' \\\\\n  ')}\n\\end{${environment}}`;
    return { math, block: `\\[\n${math}\n\\]` };
}

export const sizedBlocks: SizedBlock[] = [
    {
        id: 'table', word: 'table', label: 'Table', icon: 'mdi:table', keywords: ['grid', 'tabular'], twoDimensional: true,
        defaultSize: { rows: 3, columns: 3 }, maxRows: 100, maxColumns: 20, inMathPanel: false,
        typst: (size) => ({ block: buildTable(size.rows, size.columns, true) }),
        latex: (size) => ({ block: buildLatexTable(size.rows, size.columns, true) })
    },
    {
        id: 'matrix', word: 'matrix', label: 'Matrix', icon: 'mdi:matrix', keywords: ['mat', 'pmatrix'], twoDimensional: true,
        defaultSize: { rows: 2, columns: 2 }, maxRows: 12, maxColumns: 12, inMathPanel: true,
        typst: (size) => typstMatrix(size),
        latex: (size) => latexMatrix(size, 'pmatrix')
    },
    {
        id: 'determinant', word: 'determinant', label: 'Determinant', icon: 'mdi:alpha-d-box-outline', keywords: ['det', 'vmatrix'], twoDimensional: true,
        defaultSize: { rows: 2, columns: 2 }, maxRows: 12, maxColumns: 12, inMathPanel: true,
        typst: (size) => typstMatrix(size, 'delim: "|",'),
        latex: (size) => latexMatrix(size, 'vmatrix')
    },
    {
        id: 'vector', word: 'vector', label: 'Column vector', icon: 'mdi:vector-line', keywords: ['vec', 'column'], twoDimensional: false,
        defaultSize: { rows: 3, columns: 1 }, maxRows: 12, maxColumns: 1, inMathPanel: true,
        typst: (size) => {
            const math = `vec(${range(size.rows).map((row) => `x_${row}`).join(', ')})`;
            return { math, block: `$ ${math} $` };
        },
        latex: (size) => latexMatrix({ rows: size.rows, columns: 1 }, 'pmatrix')
    },
    {
        id: 'cases', word: 'cases', label: 'Cases', icon: 'mdi:code-braces', keywords: ['piecewise', 'conditions'], twoDimensional: false,
        defaultSize: { rows: 2, columns: 1 }, maxRows: 10, maxColumns: 1, inMathPanel: true,
        typst: (size) => {
            const math = `f(x) = cases(\n  ${range(size.rows).map((row) => `y_${row} & "if" x in A_${row}`).join(',\n  ')}\n)`;
            return { math, block: `$ ${math} $` };
        },
        latex: (size) => {
            const math = `f(x) = \\begin{cases}\n  ${range(size.rows).map((row) => `y_${row} & \\text{if } x \\in A_${row}`).join(' \\\\\n  ')}\n\\end{cases}`;
            return { math, block: `\\[\n${math}\n\\]` };
        }
    },
    {
        id: 'aligned', word: 'aligned', label: 'Aligned equations', icon: 'mdi:format-align-center', keywords: ['align', 'equations', 'steps'], twoDimensional: false,
        defaultSize: { rows: 2, columns: 1 }, maxRows: 20, maxColumns: 1, inMathPanel: true,
        typst: (size) => {
            const math = range(size.rows).map((row) => `a_${row} &= b_${row}`).join(' \\\n  ');
            return { math, block: `$\n  ${math}\n$` };
        },
        latex: (size) => {
            const lines = range(size.rows).map((row) => `a_${row} &= b_${row}`).join(' \\\\\n  ');
            return { math: `\\begin{aligned}\n  ${lines}\n\\end{aligned}`, block: `\\begin{align}\n  ${lines}\n\\end{align}` };
        }
    },
    {
        id: 'list', word: 'list', label: 'Bullet list', icon: 'mdi:format-list-bulleted', keywords: ['bullets', 'itemize'], twoDimensional: false,
        defaultSize: { rows: 3, columns: 1 }, maxRows: 50, maxColumns: 1, inMathPanel: false,
        typst: (size) => ({ block: range(size.rows).map((row) => `- Item ${row}`).join('\n') }),
        latex: (size) => ({ block: `\\begin{itemize}\n${range(size.rows).map((row) => `  \\item Item ${row}`).join('\n')}\n\\end{itemize}` })
    },
    {
        id: 'numbered', word: 'numbered', label: 'Numbered list', icon: 'mdi:format-list-numbered', keywords: ['enumerate', 'steps'], twoDimensional: false,
        defaultSize: { rows: 3, columns: 1 }, maxRows: 50, maxColumns: 1, inMathPanel: false,
        typst: (size) => ({ block: range(size.rows).map((row) => `+ Step ${row}`).join('\n') }),
        latex: (size) => ({ block: `\\begin{enumerate}\n${range(size.rows).map((row) => `  \\item Step ${row}`).join('\n')}\n\\end{enumerate}` })
    },
    {
        id: 'columns', word: 'columns', label: 'Columns', icon: 'mdi:view-column-outline', keywords: ['layout', 'multicol'], twoDimensional: false,
        defaultSize: { rows: 2, columns: 1 }, maxRows: 6, maxColumns: 1, inMathPanel: false,
        typst: (size) => ({ block: `#columns(${size.rows})[\n${range(size.rows).map((column) => `  Column ${column}`).join('\n  #colbreak()\n')}\n]` })
    }
];

const SIZE_QUERY = /^([a-z]*)\s?(\d{1,3})(?:\s?[x×*]\s?(\d{1,3}))?$/i;
const PARTIAL_SIZE_QUERY = /^([a-z]+) (\d{0,3}(?:\s?[x×*]\s?\d{0,3})?)$/i;

export function blocksFor(language: QuickAddLanguage) {
    return sizedBlocks.filter((block) => block[language]);
}

function matchesWord(block: SizedBlock, word: string) {
    const needle = word.toLowerCase();
    return [block.word, ...block.keywords].some((candidate) => candidate.startsWith(needle));
}

export function startsSizedQuery(query: string) {
    const match = query.match(PARTIAL_SIZE_QUERY);
    return !!match && sizedBlocks.some((block) => matchesWord(block, match[1]));
}

export function clampSize(block: SizedBlock, size: Size): Size {
    return {
        rows: Math.min(Math.max(1, size.rows), block.maxRows),
        columns: block.twoDimensional ? Math.min(Math.max(1, size.columns), block.maxColumns) : 1
    };
}

export function sizedMatches(language: QuickAddLanguage, query: string): { block: SizedBlock; size: Size }[] {
    const match = query.trim().match(SIZE_QUERY);
    if (!match) return [];
    const [, word, first, second] = match;
    const rows = Number(first);
    return blocksFor(language)
        .filter((block) => (word ? matchesWord(block, word) : second ? block.twoDimensional : true))
        .filter((block) => !second || block.twoDimensional)
        .map((block) => {
            const columns = second ? Number(second) : block.id === 'table' ? block.defaultSize.columns : rows;
            return { block, size: clampSize(block, { rows, columns }) };
        });
}

export function describeSize(block: SizedBlock, size: Size) {
    if (block.twoDimensional) return `${size.rows} × ${size.columns}`;
    const unit = block.id === 'columns' ? 'columns' : block.id === 'aligned' ? 'lines' : block.id === 'vector' ? 'entries' : block.id === 'cases' ? 'cases' : 'items';
    return `${size.rows} ${unit}`;
}

export function insertSizedBlock(view: EditorView, block: SizedBlock, size: Size, language: QuickAddLanguage) {
    const build = block[language];
    if (!build) return;
    const built = build(clampSize(block, size));
    if (built.math && isInsideMath(view.state, language)) insertAtCursor(view, built.math);
    else insertBlock(view, built.block);
}
