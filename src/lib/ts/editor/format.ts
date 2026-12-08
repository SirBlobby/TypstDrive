import { Facet } from '@codemirror/state';
import type { EditorView } from '@codemirror/view';
import { get } from 'svelte/store';
import { formatTypst, type FormatScope } from '../preview/typst-api';
import { editorSettingsStore } from './settings';
import { hasUnsavedEdits } from '../collab/sync-status';

const SYNC_WAIT_MS = 2000;

export const formatScopeFacet = Facet.define<FormatScope, FormatScope | null>({ combine: (scopes) => scopes[0] ?? null });

function changedSpan(before: string, after: string) {
    let start = 0;
    while (start < before.length && start < after.length && before[start] === after[start]) start++;
    let end = 0;
    while (end < before.length - start && end < after.length - start && before[before.length - 1 - end] === after[after.length - 1 - end]) end++;
    return { from: start, to: before.length - end, insert: after.slice(start, after.length - end) };
}

export async function formatDocument(view: EditorView, quiet = false) {
    const scope = view.state.facet(formatScopeFacet);
    if (!scope || view.state.readOnly) return;
    const before = view.state.doc.toString();
    let after: string;
    try {
        after = await formatTypst(before, scope);
    } catch (error) {
        if (!quiet) alert((error as Error).message);
        return;
    }
    if (view.state.doc.toString() !== before || after === before) return;
    view.dispatch({ changes: changedSpan(before, after), userEvent: 'format' });
}

function waitForSync(): Promise<void> {
    return new Promise((resolve) => {
        let unsubscribe = () => {};
        const timer = setTimeout(() => {
            unsubscribe();
            resolve();
        }, SYNC_WAIT_MS);
        unsubscribe = hasUnsavedEdits.subscribe((unsaved) => {
            if (unsaved) return;
            clearTimeout(timer);
            queueMicrotask(() => unsubscribe());
            resolve();
        });
    });
}

export async function formatBeforeSave(view: EditorView | null) {
    if (!view || !get(editorSettingsStore).formatOnSave) return;
    const before = view.state.doc.toString();
    await formatDocument(view, true);
    if (view.state.doc.toString() !== before) await waitForSync();
}
