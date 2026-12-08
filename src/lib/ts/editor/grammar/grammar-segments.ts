import { skippedPatterns } from '../spellcheck';
import type { GrammarSegment } from './grammar-api';

export const MAX_CHECKED_CHARACTERS = 40_000;

function markupRanges(text: string) {
    const ranges: { from: number; to: number }[] = [];
    for (const pattern of skippedPatterns) {
        pattern.lastIndex = 0;
        for (const match of text.matchAll(pattern)) {
            if (match[0].length > 0) ranges.push({ from: match.index ?? 0, to: (match.index ?? 0) + match[0].length });
        }
    }
    return ranges.sort((first, second) => first.from - second.from);
}

export function buildSegments(text: string): GrammarSegment[] {
    const segments: GrammarSegment[] = [];
    let position = 0;
    for (const range of markupRanges(text)) {
        if (range.to <= position) continue;
        const from = Math.max(range.from, position);
        if (from > position) segments.push({ text: text.slice(position, from) });
        segments.push({ markup: text.slice(from, range.to) });
        position = range.to;
    }
    if (position < text.length) segments.push({ text: text.slice(position) });
    return segments;
}
