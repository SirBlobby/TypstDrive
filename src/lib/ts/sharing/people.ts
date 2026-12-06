export interface PersonSummary {
    id: string;
    name: string;
    avatar_url: string | null;
}

export interface Person {
    id: string;
    username: string;
    email: string;
    known: boolean;
}

export async function fetchPeopleSuggestions(query: string): Promise<Person[]> {
    const response = await fetch(`/api/people/suggestions?query=${encodeURIComponent(query)}`);
    if (!response.ok) return [];
    return response.json();
}

export function initials(name: string) {
    const parts = name.trim().split(/\s+/).filter(Boolean);
    const letters = parts.length > 1 ? parts[0][0] + parts[parts.length - 1][0] : (parts[0] ?? '?').slice(0, 2);
    return letters.toUpperCase();
}
