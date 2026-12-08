import { derived, get, writable } from 'svelte/store';
import type { DriveCategory } from './filters';

export interface Tag {
    id: string;
    name: string;
    color: string;
}

interface TaggedItem {
    tag_id: string;
    item_kind: DriveCategory;
    item_id: string;
}

export interface TagTarget {
    kind: DriveCategory;
    id: string;
    name: string;
}

export const tagColors = ['#64748b', '#ef4444', '#f97316', '#eab308', '#22c55e', '#14b8a6', '#3b82f6', '#8b5cf6', '#ec4899'];

export const tagsStore = writable<Tag[]>([]);
export const itemTagsStore = writable<Map<string, Set<string>>>(new Map());
export const tagPickerStore = writable<TagTarget | null>(null);

export function itemKey(kind: DriveCategory, id: string) {
    return `${kind}:${id}`;
}

export const tagsByItem = derived([tagsStore, itemTagsStore], ([tags, assignments]) => {
    const byId = new Map(tags.map((tag) => [tag.id, tag]));
    const result = new Map<string, Tag[]>();
    for (const [key, tagIds] of assignments) {
        const itemTags = [...tagIds].map((id) => byId.get(id)).filter((tag): tag is Tag => !!tag);
        if (itemTags.length > 0) result.set(key, itemTags.sort((first, second) => first.name.localeCompare(second.name)));
    }
    return result;
});

async function request<T>(url: string, method = 'GET', body?: unknown): Promise<T> {
    const res = await fetch(url, {
        method,
        headers: body === undefined ? undefined : { 'Content-Type': 'application/json' },
        body: body === undefined ? undefined : JSON.stringify(body)
    });
    if (!res.ok) throw new Error((await res.text().catch(() => '')) || 'Request failed');
    return res.status === 204 ? (undefined as T) : res.json();
}

export async function loadTags() {
    try {
        const overview = await request<{ tags: Tag[]; items: TaggedItem[] }>('/api/tags');
        const assignments = new Map<string, Set<string>>();
        for (const item of overview.items) {
            const key = itemKey(item.item_kind, item.item_id);
            if (!assignments.has(key)) assignments.set(key, new Set());
            assignments.get(key)!.add(item.tag_id);
        }
        tagsStore.set(overview.tags);
        itemTagsStore.set(assignments);
    } catch {}
}

export async function createTag(name: string, color: string): Promise<Tag> {
    const tag = await request<Tag>('/api/tags', 'POST', { name, color });
    tagsStore.update((tags) => [...tags, tag].sort((first, second) => first.name.localeCompare(second.name)));
    return tag;
}

export async function updateTag(id: string, changes: { name?: string; color?: string }) {
    const tag = await request<Tag>(`/api/tags/${encodeURIComponent(id)}`, 'PATCH', changes);
    tagsStore.update((tags) => tags.map((existing) => (existing.id === id ? tag : existing)));
}

export async function deleteTag(id: string) {
    await request<void>(`/api/tags/${encodeURIComponent(id)}`, 'DELETE');
    tagsStore.update((tags) => tags.filter((tag) => tag.id !== id));
    itemTagsStore.update((assignments) => {
        for (const tagIds of assignments.values()) tagIds.delete(id);
        return new Map(assignments);
    });
}

export async function setItemTag(tagId: string, target: TagTarget, tagged: boolean) {
    const url = `/api/tags/${encodeURIComponent(tagId)}/items/${target.kind}/${encodeURIComponent(target.id)}`;
    await request<void>(url, tagged ? 'PUT' : 'DELETE');
    itemTagsStore.update((assignments) => {
        const key = itemKey(target.kind, target.id);
        const tagIds = new Set(assignments.get(key) ?? []);
        if (tagged) tagIds.add(tagId);
        else tagIds.delete(tagId);
        assignments.set(key, tagIds);
        return new Map(assignments);
    });
}

export function itemTagNames(kind: DriveCategory, id: string): string[] {
    return (get(tagsByItem).get(itemKey(kind, id)) ?? []).map((tag) => tag.name.toLowerCase());
}
