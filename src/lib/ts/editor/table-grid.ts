import type { EditorState } from '@codemirror/state';
import { findCall, argumentsOf, nodeText, type SyntaxNode } from './typst-calls';
import { readTable } from './table-edit';

export type TableSyntax = 'typst' | 'latex';

export interface TableGrid {
    syntax: TableSyntax;
    headerRows: number;
    rows: string[][];
}

export interface FoundTable {
    grid: TableGrid;
    from: number;
    to: number;
    keptArguments: string[];
    columnSpec: string | null;
}

const MARKUP_CELLS = new Set(['Equation', 'Raw']);
const TABULAR = /\\begin\{tabular\}\{((?:[^{}]|\{[^{}]*\})*)\}([\s\S]*?)\\end\{tabular\}/g;

export function emptyGrid(syntax: TableSyntax, rowCount = 3, columnCount = 3): TableGrid {
    return {
        syntax,
        headerRows: 1,
        rows: Array.from({ length: rowCount }, () => Array.from({ length: columnCount }, () => ''))
    };
}

function cellValue(state: EditorState, cell: SyntaxNode): string {
    const text = nodeText(state, cell);
    if (cell.name === 'ContentBlock') return text.slice(1, -1).trim();
    if (cell.name === 'None') return '';
    if (MARKUP_CELLS.has(cell.name)) return text;
    return `#${text}`;
}

function findTypstTable(state: EditorState, position: number): FoundTable | null {
    const call = findCall(state, position, 'table');
    const table = call ? readTable(state, call) : null;
    if (!call || !table) return null;
    if (table.sections.some((section) => section.wrapper && nodeText(state, section.wrapper).startsWith('table.footer'))) return null;
    const header = table.sections.find((section) => section.wrapper);
    const rows = table.sections.flatMap((section) => section.rows.map((row) => row.map((cell) => cellValue(state, cell))));
    const keptArguments = argumentsOf(call)
        .filter((argument) => argument.name === 'Named' && argument.firstChild && nodeText(state, argument.firstChild) !== 'columns')
        .map((argument) => nodeText(state, argument));
    const columnSpec = table.columns.name === 'Array' ? nodeText(state, table.columns) : null;
    return {
        grid: { syntax: 'typst', headerRows: header ? header.rows.length : 0, rows },
        from: call.from,
        to: call.to,
        keptArguments,
        columnSpec
    };
}

function splitUnescaped(text: string, separator: string): string[] {
    const parts: string[] = [];
    let current = '';
    let depth = 0;
    for (let index = 0; index < text.length; index++) {
        const character = text[index];
        if (character === '\\') {
            current += character + (text[index + 1] ?? '');
            index++;
            continue;
        }
        if (character === '{') depth++;
        if (character === '}') depth--;
        if (depth === 0 && text.startsWith(separator, index)) {
            parts.push(current);
            current = '';
            index += separator.length - 1;
            continue;
        }
        current += character;
    }
    parts.push(current);
    return parts;
}

function stripRules(row: string): { text: string; hadRule: boolean } {
    const cleaned = row.replace(/\\(hline|toprule|midrule|bottomrule)\b/g, '');
    return { text: cleaned.trim(), hadRule: cleaned.length !== row.length };
}

function parseTabularBody(body: string): { rows: string[][]; headerRows: number } | null {
    const rawRows = splitUnescaped(body, '\\\\');
    const rows: string[][] = [];
    let headerRows = 0;
    for (const rawRow of rawRows) {
        const { text, hadRule } = stripRules(rawRow);
        if (hadRule && rows.length === 1 && headerRows === 0) headerRows = 1;
        if (!text) continue;
        if (/\\(multicolumn|multirow)\b/.test(text)) return null;
        rows.push(splitUnescaped(text, '&').map((cell) => cell.trim()));
    }
    if (rows.length === 0) return null;
    const columnCount = Math.max(...rows.map((row) => row.length));
    return { rows: rows.map((row) => [...row, ...Array(columnCount - row.length).fill('')]), headerRows };
}

function findLatexTable(state: EditorState, position: number): FoundTable | null {
    const text = state.doc.toString();
    for (const match of text.matchAll(TABULAR)) {
        const from = match.index ?? 0;
        const to = from + match[0].length;
        if (position < from || position > to) continue;
        const parsed = parseTabularBody(match[2]);
        if (!parsed) return null;
        return { grid: { syntax: 'latex', ...parsed }, from, to, keptArguments: [], columnSpec: match[1] };
    }
    return null;
}

export function findTableAt(state: EditorState, position: number, syntax: TableSyntax): FoundTable | null {
    return syntax === 'latex' ? findLatexTable(state, position) : findTypstTable(state, position);
}

function columnCountOf(grid: TableGrid) {
    return Math.max(1, ...grid.rows.map((row) => row.length));
}

function specColumnCount(spec: string): number {
    return (spec.replace(/\{[^{}]*\}/g, '').match(/[lcrpmbXS]/g) ?? []).length;
}

function typstCell(value: string) {
    return `[${value.trim()}]`;
}

function buildTypst(grid: TableGrid, found: FoundTable | null): string {
    const columnCount = columnCountOf(grid);
    const keptSpec = found?.columnSpec && found.columnSpec.split(',').filter((part) => part.trim().replace(/[()]/g, '')).length === columnCount;
    const lines = ['table(', `  columns: ${keptSpec ? found!.columnSpec : columnCount},`];
    for (const argument of found?.keptArguments ?? []) lines.push(`  ${argument},`);
    const headerRows = grid.rows.slice(0, grid.headerRows);
    if (headerRows.length > 0) {
        lines.push(`  table.header(${headerRows.flat().map(typstCell).join(', ')}),`);
    }
    for (const row of grid.rows.slice(grid.headerRows)) lines.push(`  ${row.map(typstCell).join(', ')},`);
    lines.push(')');
    return lines.join('\n');
}

function buildLatex(grid: TableGrid, found: FoundTable | null): string {
    const columnCount = columnCountOf(grid);
    const spec = found?.columnSpec && specColumnCount(found.columnSpec) === columnCount ? found.columnSpec : 'l'.repeat(columnCount);
    const lines = [`\\begin{tabular}{${spec}}`, '  \\hline'];
    grid.rows.forEach((row, index) => {
        lines.push(`  ${row.map((cell) => cell.trim()).join(' & ')} \\\\`);
        if (index === grid.headerRows - 1) lines.push('  \\hline');
    });
    lines.push('  \\hline', '\\end{tabular}');
    return lines.join('\n');
}

export function buildTableCode(grid: TableGrid, found: FoundTable | null): string {
    return grid.syntax === 'latex' ? buildLatex(grid, found) : buildTypst(grid, found);
}
