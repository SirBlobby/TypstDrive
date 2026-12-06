import type * as Y from 'yjs';

export interface RuleArgument {
    name: string;
    start: number;
    valueStart: number;
    valueEnd: number;
}

export interface SetRule {
    start: number;
    open: number;
    close: number;
    arguments: RuleArgument[];
}

export interface TextEdit {
    start: number;
    end: number;
    insert: string;
}

const CLOSING: Record<string, string> = { '(': ')', '[': ']', '{': '}' };
const ARGUMENT_NAME = /^\s*([A-Za-z_][\w-]*)\s*:\s*/;

function afterString(source: string, quote: number): number {
    for (let index = quote + 1; index < source.length; index++) {
        if (source[index] === '\\') index++;
        else if (source[index] === '"') return index + 1;
    }
    return source.length;
}

function afterComment(source: string, index: number): number | null {
    if (source.startsWith('//', index)) {
        const lineEnd = source.indexOf('\n', index);
        return lineEnd === -1 ? source.length : lineEnd;
    }
    if (source.startsWith('/*', index)) {
        const end = source.indexOf('*/', index + 2);
        return end === -1 ? source.length : end + 2;
    }
    return null;
}

function splitArguments(source: string, open: number): { close: number; segments: [number, number][] } | null {
    const expected: string[] = [];
    const segments: [number, number][] = [];
    let segmentStart = open + 1;
    let index = open + 1;
    while (index < source.length) {
        const character = source[index];
        const commentEnd = afterComment(source, index);
        if (commentEnd !== null) {
            index = commentEnd;
            continue;
        }
        if (character === '"') {
            index = afterString(source, index);
            continue;
        }
        if (CLOSING[character]) {
            expected.push(CLOSING[character]);
        } else if (expected.length && character === expected[expected.length - 1]) {
            expected.pop();
        } else if (!expected.length && character === ')') {
            segments.push([segmentStart, index]);
            return { close: index, segments };
        } else if (!expected.length && character === ',') {
            segments.push([segmentStart, index]);
            segmentStart = index + 1;
        }
        index++;
    }
    return null;
}

function parseArgument(source: string, start: number, end: number): RuleArgument | null {
    const match = source.slice(start, end).match(ARGUMENT_NAME);
    if (!match) return null;
    let valueEnd = end;
    while (valueEnd > start && /\s/.test(source[valueEnd - 1])) valueEnd--;
    return { name: match[1], start, valueStart: start + match[0].length, valueEnd };
}

export function findSetRule(source: string, rule: string): SetRule | null {
    const pattern = new RegExp(`^#set\\s+${rule}\\s*\\(`, 'gm');
    for (const match of source.matchAll(pattern)) {
        const start = match.index ?? 0;
        const open = start + match[0].length - 1;
        const parsed = splitArguments(source, open);
        if (!parsed) continue;
        const parts = parsed.segments
            .map(([start, end]) => parseArgument(source, start, end))
            .filter((argument): argument is RuleArgument => argument !== null);
        return { start, open, close: parsed.close, arguments: parts };
    }
    return null;
}

export function ruleSettings(source: string, rule: string): Record<string, string> {
    const found = findSetRule(source, rule);
    const settings: Record<string, string> = {};
    for (const argument of found?.arguments ?? []) {
        const value = source.slice(argument.valueStart, argument.valueEnd);
        settings[argument.name] = /^"[^"]*"$/.test(value) ? value.slice(1, -1) : value;
    }
    return settings;
}

function lastContentEnd(source: string, from: number, to: number): number {
    let end = to;
    while (end > from && /\s/.test(source[end - 1])) end--;
    return end;
}

function indentationOf(source: string, position: number): string {
    const lineStart = source.lastIndexOf('\n', position - 1) + 1;
    return source.slice(lineStart, position).match(/^[ \t]*/)?.[0] ?? '';
}

export function setArgumentEdit(source: string, rule: string, name: string, value: string): TextEdit {
    const found = findSetRule(source, rule);
    if (!found) return { start: 0, end: 0, insert: `#set ${rule}(${name}: ${value})\n` };

    const existing = found.arguments.find((argument) => argument.name === name);
    if (existing) return { start: existing.valueStart, end: existing.valueEnd, insert: value };

    const contentEnd = lastContentEnd(source, found.open + 1, found.close);
    if (contentEnd === found.open + 1) return { start: found.open + 1, end: found.close, insert: `${name}: ${value}` };

    const endsWithComma = source[contentEnd - 1] === ',';
    const lastArgument = found.arguments[found.arguments.length - 1];
    if (source.slice(found.open, found.close).includes('\n') && lastArgument) {
        const indentation = indentationOf(source, lastArgument.start + (source.slice(lastArgument.start).match(/^\s*/)?.[0].length ?? 0));
        const insert = `${endsWithComma ? '' : ','}\n${indentation}${name}: ${value}${endsWithComma ? ',' : ''}`;
        return { start: contentEnd, end: contentEnd, insert };
    }
    return { start: contentEnd, end: contentEnd, insert: `${endsWithComma ? ' ' : ', '}${name}: ${value}` };
}

export function replaceArgumentsEdit(source: string, rule: string, args: string): TextEdit {
    const found = findSetRule(source, rule);
    if (!found) return { start: 0, end: 0, insert: `#set ${rule}(${args})\n` };
    return { start: found.open + 1, end: found.close, insert: args };
}

export function applyEdit(text: Y.Text, edit: TextEdit) {
    const apply = () => {
        if (edit.end > edit.start) text.delete(edit.start, edit.end - edit.start);
        if (edit.insert) text.insert(edit.start, edit.insert);
    };
    if (text.doc) text.doc.transact(apply);
    else apply();
}

export function setRuleArgument(text: Y.Text, rule: string, name: string, value: string) {
    applyEdit(text, setArgumentEdit(text.toString(), rule, name, value));
}
