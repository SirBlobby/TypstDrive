import { derived, get, writable } from 'svelte/store';
import type { BeforeNavigate } from '$app/navigation';
import type * as Y from 'yjs';
import type { WebsocketProvider } from 'y-websocket';
import { userStore } from '../account/auth';
import { RESTORED_ORIGIN, UnsavedEditsBackup } from './unsaved-edits';

type FileSync = { status: string; unsaved: boolean };

const SESSION_CHECK_AFTER_ATTEMPTS = 5;
const SEND_CHECK_INTERVAL_MS = 250;
const STATUS_RANK: Record<string, number> = { disconnected: 0, connecting: 1, connected: 2 };

const fileStates = writable(new Map<string, FileSync>());
let checkingSession = false;

export const signedOutStore = writable(false);

export const connectionStatus = derived(fileStates, (states) => {
	if (states.size === 0) return 'connecting';
	let worst = 'connected';
	for (const { status } of states.values()) {
		if ((STATUS_RANK[status] ?? 0) < STATUS_RANK[worst]) worst = status;
	}
	return worst;
});

export const hasUnsavedEdits = derived(fileStates, (states) => [...states.values()].some((state) => state.unsaved));

function updateFile(key: string, change: Partial<FileSync>) {
	fileStates.update((states) => {
		const current = states.get(key);
		if (!current) return states;
		return new Map(states).set(key, { ...current, ...change });
	});
}

async function checkSession() {
	if (checkingSession || !get(userStore)) return;
	checkingSession = true;
	const response = await fetch('/api/auth/me').catch(() => null);
	if (response) signedOutStore.set(response.status === 401);
	checkingSession = false;
}

export function trackSync(key: string, room: string, doc: Y.Doc, provider: WebsocketProvider): () => void {
	fileStates.update((states) => new Map(states).set(key, { status: 'connecting', unsaved: false }));
	let sendCheck: ReturnType<typeof setInterval> | undefined;
	const backup = new UnsavedEditsBackup(get(userStore)?.id ?? 'guest', room, doc);

	const isSynced = () => provider.wsconnected && provider.synced;

	const stopSendCheck = () => {
		clearInterval(sendCheck);
		sendCheck = undefined;
	};

	const handleUpdate = (_update: Uint8Array, origin: unknown) => {
		if (origin === provider || (isSynced() && origin !== RESTORED_ORIGIN)) return;
		updateFile(key, { unsaved: true });
		backup.markUnsaved();
	};

	const handleStatus = ({ status }: { status: string }) => {
		updateFile(key, { status });
		if (status === 'connected') return;
		stopSendCheck();
		if (provider.wsUnsuccessfulReconnects >= SESSION_CHECK_AFTER_ATTEMPTS) checkSession();
	};

	const startSendCheck = () => {
		stopSendCheck();
		sendCheck = setInterval(() => {
			if (!isSynced()) return stopSendCheck();
			if ((provider.ws?.bufferedAmount ?? 0) > 0) return;
			stopSendCheck();
			updateFile(key, { unsaved: false });
			backup.markSynced();
		}, SEND_CHECK_INTERVAL_MS);
	};

	const handleSync = (synced: boolean) => {
		if (!synced) return;
		signedOutStore.set(false);
		startSendCheck();
	};

	doc.on('update', handleUpdate);
	provider.on('status', handleStatus);
	provider.on('sync', handleSync);
	backup.restore().then((restored) => {
		if (restored && isSynced()) startSendCheck();
	});

	return () => {
		stopSendCheck();
		backup.stop();
		doc.off('update', handleUpdate);
		provider.off('status', handleStatus);
		provider.off('sync', handleSync);
		fileStates.update((states) => {
			const next = new Map(states);
			next.delete(key);
			return next;
		});
	};
}

export function confirmLeavingWithUnsavedEdits(navigation: BeforeNavigate) {
	if (!get(hasUnsavedEdits)) return;
	if (navigation.type === 'leave') {
		navigation.cancel();
		return;
	}
	if (!confirm('Some changes are not saved yet because the connection was lost. Leave anyway?')) navigation.cancel();
}
