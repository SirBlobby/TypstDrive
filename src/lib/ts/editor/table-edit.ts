import type { ChangeSpec, EditorState } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';
import { argumentsOf, calleeName, findCall, namedArgument, nodeText, removeArguments, type SyntaxNode } from './typst-calls';

export type TableAction = 'add-row' | 'delete-row' | 'add-column' | 'delete-column';

export interface TableSection {
    wrapper: SyntaxNode | null;
    rows: SyntaxNode[][];
}

export interface EditableTable {
    columnCount: number;
    columns: SyntaxNode;
    sections: TableSection[];
}

const SIMPLE_CELLS = new Set(['ContentBlock', 'Str', 'Int', 'Float', 'Numeric', 'Equation', 'Raw', 'FuncCall', 'None']);
const NEW_CELL = '[Cell]';

function argumentsFromArray(array: SyntaxNode): SyntaxNode[] {
    const items: SyntaxNode[] = [];
    for (let child = array.firstChild; child; child = child.nextSibling) {
        if (!['Space', 'Comma', 'LeftParen', 'RightParen', 'LineComment', 'BlockComment'].includes(child.name)) items.push(child);
    }
    return items;
}

function splitRows(cells: SyntaxNode[], columnCount: number): SyntaxNode[][] | null {
    if (cells.length % columnCount !== 0) return null;
    const rows: SyntaxNode[][] = [];
    for (let index = 0; index < cells.length; index += columnCount) rows.push(cells.slice(index, index + columnCount));
    return rows;
}

function isSimpleCell(state: EditorState, node: SyntaxNode) {
    if (node.parent?.name === 'Args' && node.prevSibling?.name === 'RightParen') return false;
    if (!SIMPLE_CELLS.has(node.name)) return false;
    return node.name !== 'FuncCall' || !calleeName(state, node).startsWith('table.');
}

export function readTable(state: EditorState, call: SyntaxNode): EditableTable | null {
    const columns = namedArgument(state, call, 'columns')?.value;
    if (!columns || (columns.name !== 'Int' && columns.name !== 'Array')) return null;
    const columnCount = columns.name === 'Int' ? parseInt(nodeText(state, columns), 10) : argumentsFromArray(columns).length;
    if (!columnCount || columnCount < 1) return null;

    const sections: TableSection[] = [];
    let bodyCells: SyntaxNode[] = [];
    const finishBody = () => {
        const rows = splitRows(bodyCells, columnCount);
        if (rows && rows.length > 0) sections.push({ wrapper: null, rows });
        bodyCells = [];
        return rows !== null;
    };
    for (const argument of argumentsOf(call)) {
        if (argument.name === 'Named') continue;
        const name = argument.name === 'FuncCall' ? calleeName(state, argument) : '';
        if (name === 'table.header' || name === 'table.footer') {
            const cells = argumentsOf(argument).filter((cell) => cell.name !== 'Named');
            const rows = cells.every((cell) => isSimpleCell(state, cell)) ? splitRows(cells, columnCount) : null;
            if (!finishBody() || !rows) return null;
            sections.push({ wrapper: argument, rows });
        } else if (isSimpleCell(state, argument)) {
            bodyCells.push(argument);
        } else {
            return null;
        }
    }
    return finishBody() && sections.length > 0 ? { columnCount, columns, sections } : null;
}

function locateCell(table: EditableTable, position: number) {
    for (const section of table.sections) {
        for (const [rowIndex, row] of section.rows.entries()) {
            const column = row.findIndex((cell) => position >= cell.from && position <= cell.to);
            if (column >= 0) return { section, rowIndex, column };
        }
    }
    return null;
}

function newColumns(state: EditorState, table: EditableTable, column: number, isAdding: boolean): ChangeSpec {
    const { columns, columnCount } = table;
    if (columns.name === 'Int') return { from: columns.from, to: columns.to, insert: String(columnCount + (isAdding ? 1 : -1)) };
    const items = argumentsFromArray(columns).map((item) => nodeText(state, item));
    if (isAdding) items.splice(column + 1, 0, 'auto');
    else items.splice(column, 1);
    return { from: columns.from, to: columns.to, insert: `(${items.join(', ')}${items.length === 1 ? ',' : ''})` };
}

function tableChanges(state: EditorState, action: TableAction): ChangeSpec[] | null {
    const position = state.selection.main.head;
    const call = findCall(state, position, 'table');
    const table = call ? readTable(state, call) : null;
    const cell = table ? locateCell(table, position) : null;
    if (!table || !cell) return null;
    const rows = table.sections.flatMap((section) => section.rows);
    const currentRow = cell.section.rows[cell.rowIndex];

    if (action === 'add-row') {
        const previous = cell.section.wrapper ?? currentRow[currentRow.length - 1];
        return [{ from: previous.to, insert: `,\n  ${Array(table.columnCount).fill(NEW_CELL).join(', ')}` }];
    }
    if (action === 'delete-row') {
        if (rows.length === 1) return null;
        if (cell.section.wrapper && cell.section.rows.length === 1) return [removeArguments(state, cell.section.wrapper, cell.section.wrapper)];
        return [removeArguments(state, currentRow[0], currentRow[currentRow.length - 1])];
    }
    if (action === 'add-column') {
        return [newColumns(state, table, cell.column, true), ...rows.map((row) => ({ from: row[cell.column].to, insert: `, ${NEW_CELL}` }))];
    }
    if (table.columnCount === 1) return null;
    return [newColumns(state, table, cell.column, false), ...rows.map((row) => removeArguments(state, row[cell.column], row[cell.column]))];
}

export function availableTableActions(state: EditorState): TableAction[] {
    const actions: TableAction[] = ['add-row', 'delete-row', 'add-column', 'delete-column'];
    return actions.filter((action) => tableChanges(state, action) !== null);
}

export function editTable(view: EditorView, action: TableAction) {
    const changes = tableChanges(view.state, action);
    if (changes) view.dispatch({ changes, userEvent: 'input' });
    view.focus();
}
