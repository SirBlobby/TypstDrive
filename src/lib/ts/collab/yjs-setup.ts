import * as Y from 'yjs';
import { WebsocketProvider } from 'y-websocket';
import { localAwarenessUser } from './awareness-user';
import { trackSync } from './sync-status';
import { clearPresence, publishPresence, type PresenceSource } from './presence';
import { watchLiveReview } from '../review/live';

export let doc: Y.Doc | null = null;
export let text: Y.Text | null = null;
export let provider: WebsocketProvider | null = null;
export let undoManager: Y.UndoManager | null = null;
let stopWatchingReview: (() => void) | null = null;
let stopTrackingSync: (() => void) | null = null;

export function initYjs(docId: string) {
	if (typeof window === 'undefined') return;
	
	
	stopWatchingReview?.();
	stopWatchingReview = null;
	stopTrackingSync?.();
	stopTrackingSync = null;
	if (provider) {
		provider.disconnect();
		provider = null;
	}

	doc = new Y.Doc();
	text = doc.getText('typst');
	undoManager = new Y.UndoManager(text);

	const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
	const host = window.location.host;

	provider = new WebsocketProvider(
		`${protocol}//${host}/yjs`,
		docId,
		doc
	);

	provider.awareness.setLocalStateField('user', localAwarenessUser());

	stopTrackingSync = trackSync(docId, docId, doc, provider);

	provider.awareness.on('change', () => publishPresence(presenceSources()));
	stopWatchingReview = watchLiveReview(provider.awareness);
}

export function presenceSources(): PresenceSource[] {
	return provider && doc ? [{ fileId: null, doc, awareness: provider.awareness }] : [];
}

export function cleanupYjs() {
	stopWatchingReview?.();
	stopWatchingReview = null;
	stopTrackingSync?.();
	stopTrackingSync = null;
	if (provider) {
		provider.disconnect();
		provider = null;
	}
	if (undoManager) {
		undoManager.destroy();
		undoManager = null;
	}
	doc = null;
	text = null;
	clearPresence();
}

