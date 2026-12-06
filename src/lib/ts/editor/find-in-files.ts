export interface FindOptions {
    query: string;
    matchCase: boolean;
    wholeWord: boolean;
    regex: boolean;
}

export interface TextMatch {
    from: number;
    to: number;
    text: string;
    /** 1-based line number. */
    line: number;
    /** The whole line, without its line break. */
    lineText: string;
    /** Offset of `from` within `lineText`. */
    column: number;
}

export const MAX_MATCHES = 1000;

const WORD = '[\\p{L}\\p{N}_]';

function escapeRegex(text: string) {
    return text.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}

export function buildMatcher(options: FindOptions): { ok: true; regex: RegExp } | { ok: false; error: string } | null {
    const { query } = options;
    if (!query || (!options.regex && query.length < 2)) return null;
    // `u` only where Whole words needs `\p{…}`: without it, escapes such as `\#` stay valid.
    const flags = `gm${options.matchCase ? '' : 'i'}${options.wholeWord ? 'u' : ''}`;
    const source = options.regex ? query : escapeRegex(query);
    try {
        new RegExp(source, flags);
    } catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        const reason = message.replace(/^Invalid regular expression:\s*(?:\/.*\/[a-z]*:\s*)?/s, '');
        return { ok: false, error: reason.charAt(0).toUpperCase() + reason.slice(1) };
    }
    return { ok: true, regex: new RegExp(options.wholeWord ? `(?<!${WORD})(?:${source})(?!${WORD})` : source, flags) };
}

export function findMatches(text: string, regex: RegExp, limit = MAX_MATCHES): { matches: TextMatch[]; truncated: boolean } {
    const matches: TextMatch[] = [];
    const pattern = new RegExp(regex.source, regex.flags.includes('g') ? regex.flags : regex.flags + 'g');
    let line = 1;
    let lineStart = 0;
    let scanned = 0;
    let result: RegExpExecArray | null;
    while ((result = pattern.exec(text)) !== null) {
        const from = result.index;
        const matched = result[0];
        if (matched.length === 0) {
            pattern.lastIndex = from + (text.codePointAt(from)! > 0xffff ? 2 : 1);
            if (pattern.lastIndex > text.length) break;
            continue;
        }
        if (matches.length === limit) return { matches, truncated: true };
        for (let i = text.indexOf('\n', scanned); i !== -1 && i < from; i = text.indexOf('\n', i + 1)) {
            line++;
            lineStart = i + 1;
        }
        scanned = from;
        let lineEnd = text.indexOf('\n', lineStart);
        if (lineEnd === -1) lineEnd = text.length;
        if (lineEnd > lineStart && text[lineEnd - 1] === '\r') lineEnd--;
        matches.push({ from, to: from + matched.length, text: matched, line, lineText: text.slice(lineStart, lineEnd), column: from - lineStart });
    }
    return { matches, truncated: false };
}

/**
 * Matches the query exactly at `from` in the full text and expands the replacement there,
 * so lookarounds, `\B` and `` $` ``/`$'` see the surrounding text. `null` when the query
 * no longer matches at `from`.
 */
export function replacementAt(text: string, regex: RegExp, from: number, replace: string, regexMode: boolean): { matched: string; replacement: string } | null {
    const sticky = new RegExp(regex.source, regex.flags.replace('g', '') + 'y');
    sticky.lastIndex = from;
    const found = sticky.exec(text);
    if (!found || found[0].length === 0) return null;
    const matched = found[0];
    if (!regexMode) return { matched, replacement: replace };
    sticky.lastIndex = from;
    const replaced = text.replace(sticky, replace);
    return { matched, replacement: replaced.slice(from, replaced.length - (text.length - from - matched.length)) };
}

export interface FileMatch {
    fileId: string;
    path: string;
    /** The file's whole text the match was found in. */
    text: string;
    match: TextMatch;
}

/** Searches files in path order, stopping after `limit` matches in total. */
export function searchFiles(files: { id: string; path: string; text: string }[], regex: RegExp, limit = MAX_MATCHES): { results: FileMatch[]; truncated: boolean; fileCount: number } {
    const results: FileMatch[] = [];
    let truncated = false;
    let fileCount = 0;
    for (const file of [...files].sort((a, b) => a.path.localeCompare(b.path))) {
        const found = findMatches(file.text, regex, limit - results.length);
        if (found.matches.length) fileCount++;
        for (const match of found.matches) results.push({ fileId: file.id, path: file.path, text: file.text, match });
        if (found.truncated) {
            truncated = true;
            break;
        }
    }
    return { results, truncated, fileCount };
}
