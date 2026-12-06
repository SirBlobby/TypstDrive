import * as Y from 'yjs';
import type { TextMatch } from '../editor/find-in-files';

export interface ReplaceTarget {
    from: Y.RelativePosition;
    to: Y.RelativePosition;
    expected: string;
}

/** Pins matches to the shared text so they survive edits made before the replacement runs. */
export function captureTargets(text: Y.Text, matches: TextMatch[]): ReplaceTarget[] {
    return matches.map((match) => ({
        from: Y.createRelativePositionFromTypeIndex(text, match.from),
        to: Y.createRelativePositionFromTypeIndex(text, match.to, -1),
        expected: match.text
    }));
}

/**
 * Replaces every target where the query still matches with the text that was found, in one
 * transaction without an origin so the editor's undo manager reverts it in a single step.
 * `replaceAt` matches the query at an offset of the current text and returns the replacement.
 */
export function applyReplacements(
    text: Y.Text,
    targets: ReplaceTarget[],
    replaceAt: (current: string, from: number) => { matched: string; replacement: string } | null
): { replaced: number; skipped: number } {
    const doc = text.doc;
    if (!doc) return { replaced: 0, skipped: targets.length };
    const current = text.toString();
    const edits: { from: number; to: number; insert: string }[] = [];
    for (const target of targets) {
        const from = Y.createAbsolutePositionFromRelativePosition(target.from, doc);
        const to = Y.createAbsolutePositionFromRelativePosition(target.to, doc);
        if (!from || !to || from.type !== text || to.type !== text) continue;
        const found = replaceAt(current, from.index);
        if (!found || found.matched !== target.expected || from.index + found.matched.length !== to.index) continue;
        edits.push({ from: from.index, to: to.index, insert: found.replacement });
    }
    edits.sort((a, b) => b.from - a.from);
    const applied = edits.filter((edit, i) => i === 0 || edit.to <= edits[i - 1].from);
    if (applied.length) {
        doc.transact(() => {
            for (const edit of applied) {
                text.delete(edit.from, edit.to - edit.from);
                if (edit.insert) text.insert(edit.from, edit.insert);
            }
        });
    }
    return { replaced: applied.length, skipped: targets.length - applied.length };
}
