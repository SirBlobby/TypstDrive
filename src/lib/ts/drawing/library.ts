const SAVE_DELAY_MS = 1000;

export interface DrawingLibrary {
    account_id: string;
    team_name: string | null;
    items: unknown[];
    can_edit: boolean;
}

export async function loadDrawingLibrary(documentId: string): Promise<DrawingLibrary | null> {
    try {
        const res = await fetch(`/api/drawings/library?document_id=${encodeURIComponent(documentId)}`);
        return res.ok ? await res.json() : null;
    } catch {
        return null;
    }
}

export function librarySaver(library: DrawingLibrary) {
    let timer: ReturnType<typeof setTimeout> | undefined;
    let lastSaved = JSON.stringify(library.items);
    return (items: readonly unknown[]) => {
        if (!library.can_edit) return;
        const serialized = JSON.stringify(items);
        if (serialized === lastSaved) return;
        clearTimeout(timer);
        timer = setTimeout(() => {
            lastSaved = serialized;
            fetch('/api/drawings/library', {
                method: 'PUT',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ account_id: library.account_id, items })
            }).catch(() => {});
        }, SAVE_DELAY_MS);
    };
}
