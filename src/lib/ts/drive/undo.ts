import { fetchTrash, restoreTrashEntry } from './trash';
import { itemEndpoint } from './bulk';
import type { DriveCategory, DriveEntry } from './filters';
import { showToast } from '../ui/toasts';

export interface UndoItem {
    category: DriveCategory;
    id: string;
}

export interface MovedItem extends UndoItem {
    fromFolderId: string | null;
}

function plural(count: number, noun: string) {
    return count === 1 ? `1 ${noun}` : `${count} ${noun}s`;
}

export async function restoreDeleted(items: UndoItem[]) {
    const listing = await fetchTrash();
    const wanted = new Set(items.map((item) => `${item.category}:${item.id}`));
    const entries = listing.items.filter((entry) => wanted.has(`${entry.kind}:${entry.item_id}`));
    if (entries.length === 0) throw new Error('The deleted items are no longer in the trash.');
    for (const entry of entries) await restoreTrashEntry(entry.id);
}

async function patchItem(item: UndoItem, body: Record<string, string>) {
    const res = await fetch(itemEndpoint(item.category, item.id), {
        method: 'PATCH',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(body)
    });
    if (!res.ok) throw new Error((await res.text()) || 'That could not be undone.');
}

export function movedItems(entries: DriveEntry[], currentFolderId: string | null): MovedItem[] {
    return entries.map((entry) => ({ category: entry.category, id: entry.item.id, fromFolderId: entry.item.folder_id ?? currentFolderId }));
}

export async function moveBack(items: MovedItem[]) {
    for (const item of items) await patchItem(item, { folder_id: item.fromFolderId ?? '' });
}

export function announceDeleted(items: UndoItem[], label: string, afterUndo: () => void) {
    showToast({
        message: `${label} moved to the trash`,
        actionLabel: 'Undo',
        action: async () => {
            await restoreDeleted(items);
            afterUndo();
        }
    });
}

export function announceMoved(items: MovedItem[], afterUndo: () => void) {
    if (items.length === 0) return;
    showToast({
        message: `Moved ${plural(items.length, 'item')}`,
        actionLabel: 'Undo',
        action: async () => {
            await moveBack(items);
            afterUndo();
        }
    });
}

export function announceRenamed(item: UndoItem, previousName: string, newName: string, afterUndo: () => void) {
    showToast({
        message: `Renamed to '${newName}'`,
        actionLabel: 'Undo',
        action: async () => {
            await patchItem(item, { title: previousName, name: previousName });
            afterUndo();
        }
    });
}

export function canUndoDelete(retentionDays: number | null) {
    return retentionDays !== 0;
}
