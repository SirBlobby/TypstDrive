import type { EditorView } from '@codemirror/view';
import { yUndoManagerKeymap } from 'y-codemirror.next';

function runBinding(view: EditorView, key: string) {
    yUndoManagerKeymap.find((binding) => binding.key === key)?.run?.(view);
}

export function undoEdit(view: EditorView) {
    runBinding(view, 'Mod-z');
}

export function redoEdit(view: EditorView) {
    runBinding(view, 'Mod-y');
}
