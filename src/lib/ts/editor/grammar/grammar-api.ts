import { readable } from 'svelte/store';

export interface GrammarSegment {
    text?: string;
    markup?: string;
}

export interface GrammarMatch {
    offset: number;
    length: number;
    message: string;
    short_message: string;
    replacements: string[];
    rule_id: string;
    category: string;
}

let statusRequest: Promise<boolean> | null = null;

export function grammarAvailable(): Promise<boolean> {
    statusRequest ??= fetch('/api/grammar')
        .then((response) => (response.ok ? response.json() : { available: false }))
        .then((status: { available: boolean }) => status.available === true)
        .catch(() => false);
    return statusRequest;
}

export const grammarAvailableStore = readable(false, (set) => {
    if (typeof fetch !== 'undefined') grammarAvailable().then(set);
});

export async function checkGrammar(segments: GrammarSegment[], language: string, signal: AbortSignal): Promise<GrammarMatch[]> {
    const response = await fetch('/api/grammar', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ segments, language }),
        signal
    });
    if (!response.ok) throw new Error((await response.text()) || 'Grammar check failed');
    return response.json();
}
