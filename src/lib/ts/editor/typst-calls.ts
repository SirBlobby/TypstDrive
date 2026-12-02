import { syntaxTree } from '@codemirror/language';
import type { ChangeSpec, EditorState } from '@codemirror/state';

export type SyntaxNode = ReturnType<typeof syntaxTree>['topNode'];

const TRIVIA = new Set(['Space', 'Parbreak', 'LineComment', 'BlockComment', 'LeftParen', 'RightParen', 'Comma']);

export function childrenOf(node: SyntaxNode): SyntaxNode[] {
    const children: SyntaxNode[] = [];
    for (let child = node.firstChild; child; child = child.nextSibling) children.push(child);
    return children;
}

export function nodeText(state: EditorState, node: SyntaxNode) {
    return state.doc.sliceString(node.from, node.to);
}

export function calleeName(state: EditorState, call: SyntaxNode) {
    return call.firstChild ? nodeText(state, call.firstChild) : '';
}

export function findCall(state: EditorState, position: number, name: string): SyntaxNode | null {
    for (const side of [1, -1] as const) {
        for (let node: SyntaxNode | null = syntaxTree(state).resolveInner(position, side); node; node = node.parent) {
            if (node.name === 'FuncCall' && calleeName(state, node) === name) return node;
        }
    }
    return null;
}

export function argumentsOf(call: SyntaxNode): SyntaxNode[] {
    const list = call.getChild('Args');
    return list ? childrenOf(list).filter((child) => !TRIVIA.has(child.name)) : [];
}

export function namedArgument(state: EditorState, call: SyntaxNode, name: string): { argument: SyntaxNode; value: SyntaxNode } | null {
    for (const argument of argumentsOf(call)) {
        if (argument.name !== 'Named' || !argument.firstChild || !argument.lastChild) continue;
        if (nodeText(state, argument.firstChild) === name) return { argument, value: argument.lastChild };
    }
    return null;
}

export function removeArguments(state: EditorState, first: SyntaxNode, last: SyntaxNode): ChangeSpec {
    let next = last.nextSibling;
    while (next && next.name !== 'Comma' && next.name !== 'RightParen') next = next.nextSibling;
    if (next?.name === 'Comma') {
        const following = state.doc.sliceString(next.to, state.doc.lineAt(next.to).to);
        const spaces = following.length - following.trimStart().length;
        return { from: first.from, to: next.to + (spaces < following.length ? spaces : 0) };
    }
    let previous = first.prevSibling;
    while (previous && previous.name !== 'Comma' && previous.name !== 'LeftParen') previous = previous.prevSibling;
    return { from: previous?.name === 'Comma' ? previous.from : first.from, to: last.to };
}

export function setNamedArgument(state: EditorState, call: SyntaxNode, name: string, value: string | null): ChangeSpec | null {
    const existing = namedArgument(state, call, name);
    if (value === null) return existing ? removeArguments(state, existing.argument, existing.argument) : null;
    if (existing) return { from: existing.value.from, to: existing.value.to, insert: value };
    const last = argumentsOf(call).at(-1);
    return last ? { from: last.to, insert: `, ${name}: ${value}` } : null;
}
