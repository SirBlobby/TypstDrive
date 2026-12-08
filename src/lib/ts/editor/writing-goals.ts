import { writable } from 'svelte/store';

const STORAGE_KEY = 'writing-goals';
export const MAX_GOAL_WORDS = 1_000_000;

function loadGoals(): Record<string, number> {
    if (typeof localStorage === 'undefined') return {};
    try {
        const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? '{}');
        return saved && typeof saved === 'object' ? saved : {};
    } catch {
        return {};
    }
}

export const focusModeStore = writable(false);
export const writingGoalsStore = writable<Record<string, number>>(loadGoals());

if (typeof localStorage !== 'undefined') {
    writingGoalsStore.subscribe((goals) => {
        try {
            localStorage.setItem(STORAGE_KEY, JSON.stringify(goals));
        } catch {}
    });
}

export function setWritingGoal(itemKey: string, words: number | null) {
    writingGoalsStore.update((goals) => {
        const next = { ...goals };
        if (words && words > 0) next[itemKey] = Math.min(MAX_GOAL_WORDS, Math.round(words));
        else delete next[itemKey];
        return next;
    });
}

export function goalProgress(words: number, goal: number): number {
    return goal > 0 ? Math.min(1, words / goal) : 0;
}
