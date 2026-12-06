import * as Y from 'yjs';

const DATABASE_NAME = 'typserif-unsaved-edits';
const STORE_NAME = 'edits';
const DATABASE_VERSION = 1;
const MAX_AGE_MS = 30 * 24 * 60 * 60 * 1000;
const MAX_RECORD_BYTES = 5 * 1024 * 1024;
const SAVE_DELAY_MS = 2000;
const TAB_ID = typeof crypto !== 'undefined' && 'randomUUID' in crypto ? crypto.randomUUID() : String(Math.random()).slice(2);

export const RESTORED_ORIGIN = Symbol('restored unsaved edits');

interface StoredEdits {
	key: string;
	update: Uint8Array;
	savedAt: number;
}

let database: Promise<IDBDatabase | null> | null = null;

function request<Result>(call: IDBRequest<Result>): Promise<Result> {
	return new Promise((resolve, reject) => {
		call.onsuccess = () => resolve(call.result);
		call.onerror = () => reject(call.error);
	});
}

function removeOldRecords(opened: IDBDatabase) {
	const oldest = Date.now() - MAX_AGE_MS;
	const cursor = opened.transaction(STORE_NAME, 'readwrite').objectStore(STORE_NAME).openCursor();
	cursor.onsuccess = () => {
		const current = cursor.result;
		if (!current) return;
		if ((current.value as StoredEdits).savedAt < oldest) current.delete();
		current.continue();
	};
}

function openDatabase(): Promise<IDBDatabase | null> {
	if (database) return database;
	database = new Promise((resolve) => {
		if (typeof indexedDB === 'undefined') return resolve(null);
		try {
			const opening = indexedDB.open(DATABASE_NAME, DATABASE_VERSION);
			opening.onupgradeneeded = () => opening.result.createObjectStore(STORE_NAME, { keyPath: 'key' });
			opening.onsuccess = () => {
				removeOldRecords(opening.result);
				resolve(opening.result);
			};
			opening.onerror = () => resolve(null);
		} catch {
			resolve(null);
		}
	});
	return database;
}

async function store(mode: IDBTransactionMode): Promise<IDBObjectStore | null> {
	const opened = await openDatabase();
	return opened ? opened.transaction(STORE_NAME, mode).objectStore(STORE_NAME) : null;
}

function prefixRange(prefix: string) {
	return IDBKeyRange.bound(prefix, `${prefix}￿`);
}

async function readRecords(prefix: string): Promise<StoredEdits[]> {
	const edits = await store('readonly');
	if (!edits) return [];
	return request(edits.getAll(prefixRange(prefix))).catch(() => []) as Promise<StoredEdits[]>;
}

async function writeRecord(record: StoredEdits) {
	const edits = await store('readwrite');
	if (edits) await request(edits.put(record)).catch(() => undefined);
}

async function deleteRecords(keys: string[]) {
	if (!keys.length) return;
	const edits = await store('readwrite');
	if (!edits) return;
	await Promise.all(keys.map((key) => request(edits.delete(key)).catch(() => undefined)));
}

export class UnsavedEditsBackup {
	private readonly prefix: string;
	private readonly ownKey: string;
	private restoredKeys: string[] = [];
	private dirty = false;
	private syncedVector: Uint8Array | null = null;
	private saveTimer: ReturnType<typeof setTimeout> | undefined;
	private readonly saveOnHide = () => this.saveNow();

	constructor(
		account: string,
		room: string,
		private readonly doc: Y.Doc
	) {
		this.prefix = `${account}:${room}:`;
		this.ownKey = `${this.prefix}${TAB_ID}`;
		if (typeof window !== 'undefined') window.addEventListener('pagehide', this.saveOnHide);
	}

	async restore(): Promise<boolean> {
		const records = await readRecords(this.prefix);
		for (const record of records) {
			Y.applyUpdate(this.doc, record.update, RESTORED_ORIGIN);
		}
		this.restoredKeys = records.map((record) => record.key).filter((key) => key !== this.ownKey);
		return records.length > 0;
	}

	scheduleSave() {
		if (this.saveTimer) return;
		this.saveTimer = setTimeout(() => this.saveNow(), SAVE_DELAY_MS);
	}

	saveNow() {
		clearTimeout(this.saveTimer);
		this.saveTimer = undefined;
		if (!this.dirty) return;
		const update = this.syncedVector ? Y.encodeStateAsUpdate(this.doc, this.syncedVector) : Y.encodeStateAsUpdate(this.doc);
		if (update.byteLength > MAX_RECORD_BYTES) return;
		writeRecord({ key: this.ownKey, update, savedAt: Date.now() });
	}

	markUnsaved() {
		this.dirty = true;
		this.scheduleSave();
	}

	markSynced() {
		clearTimeout(this.saveTimer);
		this.saveTimer = undefined;
		this.dirty = false;
		this.syncedVector = Y.encodeStateVector(this.doc);
		deleteRecords([this.ownKey, ...this.restoredKeys]);
		this.restoredKeys = [];
	}

	stop() {
		if (this.dirty) this.saveNow();
		if (typeof window !== 'undefined') window.removeEventListener('pagehide', this.saveOnHide);
	}
}
