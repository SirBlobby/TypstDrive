export type RecentKind = 'document' | 'project';

export interface RecentItem {
    kind: RecentKind;
    id: string;
    name: string;
    language: string | null;
    opened_at: string;
}

export function recordOpened(kind: RecentKind, id: string) {
    if (!id) return;
    fetch(`/api/recent/${kind}/${encodeURIComponent(id)}`, { method: 'PUT' }).catch(() => {});
}

export async function fetchRecent(limit = 6): Promise<RecentItem[]> {
    try {
        const res = await fetch(`/api/recent?limit=${limit}`);
        return res.ok ? await res.json() : [];
    } catch {
        return [];
    }
}

export function recentUrl(item: RecentItem) {
    if (item.kind === 'project') return `/project/${item.id}`;
    return item.language === 'drawing' ? `/drawing/${item.id}` : `/doc/${item.id}`;
}

export function recentIcon(item: RecentItem) {
    if (item.kind === 'project') return 'mdi:folder-file-outline';
    if (item.language === 'drawing') return 'mdi:draw';
    if (item.language === 'latex') return 'mdi:sigma';
    return 'mdi:file-document-outline';
}

export function openedAgo(openedAt: string) {
    const opened = new Date(openedAt.includes('T') || openedAt.endsWith('Z') ? openedAt : `${openedAt.replace(' ', 'T')}Z`).getTime();
    const minutes = Math.max(0, Math.round((Date.now() - opened) / 60000));
    if (minutes < 1) return 'Just now';
    if (minutes < 60) return `${minutes} min ago`;
    const hours = Math.round(minutes / 60);
    if (hours < 24) return `${hours} h ago`;
    const days = Math.round(hours / 24);
    return days === 1 ? 'Yesterday' : `${days} days ago`;
}
