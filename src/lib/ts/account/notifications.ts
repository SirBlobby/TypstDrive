import { writable } from 'svelte/store';

export interface NotificationItem {
    id: string;
    kind: 'mention' | 'assigned' | 'reply' | 'comment' | 'shared';
    summary: string;
    preview: string | null;
    path: string;
    actor_avatar: string | null;
    created_at: string;
    read: boolean;
}

export type EmailTiming = 'instant' | 'daily' | 'off';

export interface NotificationSettings {
    email_mentions: EmailTiming;
    email_assignments: EmailTiming;
    email_replies: EmailTiming;
    email_comments: EmailTiming;
    email_shares: EmailTiming;
}

const POLL_INTERVAL_MS = 60_000;

export const notificationsStore = writable<NotificationItem[]>([]);
export const unreadNotificationsStore = writable(0);

let watchers = 0;
let timer: ReturnType<typeof setInterval> | undefined;

export async function refreshUnread() {
    try {
        const res = await fetch('/api/notifications/unread');
        if (res.ok) unreadNotificationsStore.set(await res.json());
    } catch {}
}

export async function loadNotifications() {
    try {
        const res = await fetch('/api/notifications');
        if (!res.ok) return;
        const list: { items: NotificationItem[]; unread: number } = await res.json();
        notificationsStore.set(list.items);
        unreadNotificationsStore.set(list.unread);
    } catch {}
}

export async function markNotificationsRead(ids?: string[]) {
    await fetch('/api/notifications/read', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ ids: ids ?? null })
    }).catch(() => {});
    notificationsStore.update((items) => items.map((item) => (!ids || ids.includes(item.id) ? { ...item, read: true } : item)));
    unreadNotificationsStore.update((count) => (ids ? Math.max(0, count - ids.length) : 0));
}

function refreshWhenVisible() {
    if (document.visibilityState === 'visible') refreshUnread();
}

export function watchNotifications(): () => void {
    watchers += 1;
    if (watchers === 1) {
        refreshUnread();
        timer = setInterval(refreshWhenVisible, POLL_INTERVAL_MS);
        document.addEventListener('visibilitychange', refreshWhenVisible);
    }
    return () => {
        watchers -= 1;
        if (watchers > 0) return;
        clearInterval(timer);
        document.removeEventListener('visibilitychange', refreshWhenVisible);
    };
}

export async function fetchNotificationSettings(): Promise<NotificationSettings | null> {
    const res = await fetch('/api/notifications/settings').catch(() => null);
    return res?.ok ? res.json() : null;
}

export async function saveNotificationSettings(settings: NotificationSettings) {
    const res = await fetch('/api/notifications/settings', {
        method: 'PUT',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(settings)
    });
    if (!res.ok) throw new Error((await res.text()) || 'Could not save your notification settings');
}

export async function isMuted(kind: 'document' | 'project', id: string): Promise<boolean> {
    const res = await fetch(`/api/notifications/muted/${kind}/${encodeURIComponent(id)}`).catch(() => null);
    return res?.ok ? res.json() : false;
}

export async function setMuted(kind: 'document' | 'project', id: string, muted: boolean) {
    const res = await fetch(`/api/notifications/muted/${kind}/${encodeURIComponent(id)}`, { method: muted ? 'PUT' : 'DELETE' });
    if (!res.ok) throw new Error((await res.text()) || 'Could not change this');
}
