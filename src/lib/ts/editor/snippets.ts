import { get, writable } from 'svelte/store';
import { snippet, type Completion, type CompletionContext, type CompletionResult } from '@codemirror/autocomplete';
import type { EditorView } from '@codemirror/view';
import type { EditorFileKind } from './file-kind';

export type SnippetLanguage = 'any' | 'typst' | 'latex';

export interface Snippet {
    id: string;
    account_id: string;
    owner_name: string | null;
    name: string;
    shortcut: string;
    body: string;
    language: SnippetLanguage;
    can_edit: boolean;
}

export interface SnippetDraft {
    account_id: string;
    name: string;
    shortcut: string;
    body: string;
    language: SnippetLanguage;
}

const MINIMUM_TYPED = 2;

export const snippetsStore = writable<Snippet[]>([]);
let loaded: Promise<void> | null = null;

export function loadSnippets(force = false): Promise<void> {
    if (loaded && !force) return loaded;
    loaded = fetch('/api/snippets')
        .then((res) => (res.ok ? res.json() : []))
        .then((snippets: Snippet[]) => snippetsStore.set(snippets))
        .catch(() => {});
    return loaded;
}

async function send(url: string, method: string, body?: SnippetDraft) {
    const res = await fetch(url, {
        method,
        headers: body ? { 'Content-Type': 'application/json' } : undefined,
        body: body ? JSON.stringify(body) : undefined
    });
    if (!res.ok) throw new Error((await res.text()) || 'The snippet could not be saved');
    await loadSnippets(true);
}

export const createSnippet = (draft: SnippetDraft) => send('/api/snippets', 'POST', draft);
export const updateSnippet = (id: string, draft: SnippetDraft) => send(`/api/snippets/${encodeURIComponent(id)}`, 'PUT', draft);
export const deleteSnippet = (id: string) => send(`/api/snippets/${encodeURIComponent(id)}`, 'DELETE');

export function snippetsFor(fileKind: EditorFileKind): Snippet[] {
    return get(snippetsStore).filter((entry) => entry.language === 'any' || entry.language === fileKind);
}

export function toTemplate(body: string) {
    return body.replace(/[{}]/g, (brace) => `\\${brace}`).replace(/\$(\d)/g, (_, field) => `\${${field}}`);
}

export function insertSnippet(view: EditorView, body: string) {
    const selection = view.state.selection.main;
    snippet(toTemplate(body))(view, null, selection.from, selection.to);
    view.focus();
}

function asCompletion(entry: Snippet): Completion {
    return {
        label: entry.shortcut,
        detail: entry.name,
        info: entry.owner_name ? `Snippet from ${entry.owner_name}` : 'Your snippet',
        type: 'text',
        boost: 5,
        apply: snippet(toTemplate(entry.body))
    };
}

export function snippetCompletions(fileKind: EditorFileKind) {
    return (context: CompletionContext): CompletionResult | null => {
        const word = context.matchBefore(/[\w-]+/);
        if (!word || (word.to - word.from < MINIMUM_TYPED && !context.explicit)) return null;
        const typed = word.text.toLowerCase();
        const options = snippetsFor(fileKind).filter((entry) => entry.shortcut.startsWith(typed)).map(asCompletion);
        return options.length > 0 ? { from: word.from, options, validFor: /^[\w-]*$/ } : null;
    };
}
