import { writable } from 'svelte/store';
import type { PersonSummary } from '../sharing/people';
import type { ReviewTarget } from './target';

export type MessagePart = { kind: 'text'; text: string } | { kind: 'mention'; name: string; userId: string };

const MENTION = /@\[([^\]\n]+)\]\(([^)\s]{1,64})\)/g;

export const mentionablePeopleStore = writable<PersonSummary[]>([]);

let loadedFor = '';

export async function loadMentionablePeople(target: ReviewTarget | null) {
    const source = !target ? null : target.scope === 'document' ? `document/${target.scopeId}` : target.fileId ? `file/${target.fileId}` : null;
    if (!source || source === loadedFor) return;
    loadedFor = source;
    try {
        const res = await fetch(`/api/mentionable/${source}`);
        mentionablePeopleStore.set(res.ok ? await res.json() : []);
    } catch {
        mentionablePeopleStore.set([]);
    }
}

export function messageParts(content: string): MessagePart[] {
    const parts: MessagePart[] = [];
    let position = 0;
    for (const match of content.matchAll(MENTION)) {
        const start = match.index ?? 0;
        if (start > position) parts.push({ kind: 'text', text: content.slice(position, start) });
        parts.push({ kind: 'mention', name: match[1], userId: match[2] });
        position = start + match[0].length;
    }
    if (position < content.length) parts.push({ kind: 'text', text: content.slice(position) });
    return parts;
}

export function toEditableText(content: string): { text: string; chosen: Map<string, string> } {
    const chosen = new Map<string, string>();
    const text = content.replace(MENTION, (_, name: string, userId: string) => {
        chosen.set(name, userId);
        return `@${name}`;
    });
    return { text, chosen };
}

export function toStoredText(text: string, chosen: Map<string, string>): string {
    let stored = text;
    const names = [...chosen.keys()].sort((first, second) => second.length - first.length);
    for (const name of names) {
        stored = stored.split(`@${name}`).join(`@[${name}](${chosen.get(name)})`);
    }
    return stored;
}

export function mentionQuery(text: string, caret: number): { start: number; query: string } | null {
    const before = text.slice(0, caret);
    const match = /(?:^|\s)@([^\s@]{0,30})$/.exec(before);
    if (!match) return null;
    return { start: caret - match[1].length - 1, query: match[1].toLowerCase() };
}
