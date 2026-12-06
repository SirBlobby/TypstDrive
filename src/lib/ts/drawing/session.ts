import * as Y from 'yjs';
import { WebsocketProvider } from 'y-websocket';
import { localAwarenessUser } from '../collab/awareness-user';
import { clearPresence, publishPresence } from '../collab/presence';
import { trackSync } from '../collab/sync-status';
import { changedSince, merge, type SceneElement } from './elements';

export const ELEMENTS_MAP = 'elements';
export const FILES_MAP = 'files';
export const META_MAP = 'meta';

const LOCAL_ORIGIN = Symbol('local drawing change');
const MAX_FILE_BYTES = 5 * 1024 * 1024;
const POINTER_INTERVAL_MS = 50;

export interface DrawingFile {
	id: string;
	mimeType: string;
	dataURL: string;
	created: number;
}

export interface Collaborator {
	pointer?: { x: number; y: number; tool: 'pointer' | 'laser' };
	button?: 'up' | 'down';
	selectedElementIds?: Record<string, true>;
	username?: string;
	avatarUrl?: string;
	color?: { background: string; stroke: string };
}

export interface SceneTarget {
	sceneElements(): readonly SceneElement[];
	replaceElements(elements: SceneElement[]): void;
	addFiles(files: DrawingFile[]): void;
	showCollaborators(collaborators: Map<string, Collaborator>): void;
}

type Listener = () => void;

function parse<Value>(text: unknown): Value | null {
	if (typeof text !== 'string') return null;
	try {
		return JSON.parse(text) as Value;
	} catch {
		return null;
	}
}

export class DrawingSession {
	readonly doc = new Y.Doc();
	readonly provider: WebsocketProvider;
	readonly elements: Y.Map<string>;
	readonly files: Y.Map<string>;
	readonly meta: Y.Map<unknown>;
	private target: SceneTarget | null = null;
	private readonly known = new Map<string, number>();
	private readonly stopTracking: () => void;
	private lastPointer = 0;
	private readonly changeListeners = new Set<Listener>();

	constructor(documentId: string) {
		this.elements = this.doc.getMap<string>(ELEMENTS_MAP);
		this.files = this.doc.getMap<string>(FILES_MAP);
		this.meta = this.doc.getMap<unknown>(META_MAP);
		const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
		this.provider = new WebsocketProvider(`${protocol}//${window.location.host}/yjs`, documentId, this.doc);
		this.provider.awareness.setLocalStateField('user', localAwarenessUser());
		this.stopTracking = trackSync(documentId, documentId, this.doc, this.provider);
		this.elements.observe(this.handleRemoteElements);
		this.files.observe(this.handleRemoteFiles);
		this.provider.awareness.on('change', this.handleAwareness);
	}

	get synced() {
		return this.provider.synced;
	}

	onSynced(callback: () => void) {
		if (this.provider.synced) return callback();
		const handle = (synced: boolean) => {
			if (!synced) return;
			this.provider.off('sync', handle);
			callback();
		};
		this.provider.on('sync', handle);
	}

	onLocalChange(listener: Listener) {
		this.changeListeners.add(listener);
		return () => this.changeListeners.delete(listener);
	}

	storedElements(): SceneElement[] {
		return [...this.elements.values()].map((text) => parse<SceneElement>(text)).filter((element): element is SceneElement => !!element);
	}

	storedFiles(): DrawingFile[] {
		return [...this.files.values()].map((text) => parse<DrawingFile>(text)).filter((file): file is DrawingFile => !!file);
	}

	attach(target: SceneTarget) {
		this.target = target;
		const elements = this.storedElements();
		for (const element of elements) this.known.set(element.id, element.version);
		target.addFiles(this.storedFiles());
		target.replaceElements(merge(target.sceneElements(), elements));
		this.handleAwareness();
	}

	sceneChanged(elements: readonly SceneElement[], files: Record<string, DrawingFile>) {
		const changed = changedSince(elements, this.known);
		const newFiles = Object.values(files).filter((file) => !this.files.has(file.id) && file.dataURL.length <= MAX_FILE_BYTES);
		if (!changed.length && !newFiles.length) return;
		this.doc.transact(() => {
			for (const element of changed) {
				this.known.set(element.id, element.version);
				this.elements.set(element.id, JSON.stringify(element));
			}
			for (const file of newFiles) this.files.set(file.id, JSON.stringify(file));
		}, LOCAL_ORIGIN);
		for (const listener of this.changeListeners) listener();
	}

	pointerMoved(pointer: { x: number; y: number }, button: 'up' | 'down', selectedElementIds: Record<string, true>) {
		const now = Date.now();
		if (now - this.lastPointer < POINTER_INTERVAL_MS) return;
		this.lastPointer = now;
		this.provider.awareness.setLocalStateField('drawing', { pointer, button, selectedElementIds });
	}

	private readonly handleRemoteElements = (event: Y.YMapEvent<string>, transaction: Y.Transaction) => {
		if (transaction.origin === LOCAL_ORIGIN || !this.target) return;
		const incoming: SceneElement[] = [];
		for (const key of event.keysChanged) {
			const element = parse<SceneElement>(this.elements.get(key));
			if (!element) continue;
			incoming.push(element);
			this.known.set(element.id, Math.max(this.known.get(element.id) ?? -1, element.version));
		}
		if (incoming.length) this.target.replaceElements(merge(this.target.sceneElements(), incoming));
	};

	private readonly handleRemoteFiles = (event: Y.YMapEvent<string>, transaction: Y.Transaction) => {
		if (transaction.origin === LOCAL_ORIGIN || !this.target) return;
		const added = [...event.keysChanged].map((key) => parse<DrawingFile>(this.files.get(key))).filter((file): file is DrawingFile => !!file);
		if (added.length) this.target.addFiles(added);
	};

	private readonly handleAwareness = () => {
		const awareness = this.provider.awareness;
		publishPresence([{ fileId: null, doc: this.doc, awareness }]);
		if (!this.target) return;
		const collaborators = new Map<string, Collaborator>();
		for (const [clientId, state] of awareness.getStates()) {
			if (clientId === this.doc.clientID) continue;
			const user = state.user as { name?: string; color?: string; colorLight?: string; avatar?: string | null } | undefined;
			const drawing = state.drawing as { pointer?: { x: number; y: number }; button?: 'up' | 'down'; selectedElementIds?: Record<string, true> } | undefined;
			collaborators.set(String(clientId), {
				pointer: drawing?.pointer ? { ...drawing.pointer, tool: 'pointer' } : undefined,
				button: drawing?.button,
				selectedElementIds: drawing?.selectedElementIds,
				username: user?.name,
				avatarUrl: user?.avatar ?? undefined,
				color: user?.color ? { background: user.colorLight ?? user.color, stroke: user.color } : undefined
			});
		}
		this.target.showCollaborators(collaborators);
	};

	destroy() {
		this.elements.unobserve(this.handleRemoteElements);
		this.files.unobserve(this.handleRemoteFiles);
		this.provider.awareness.off('change', this.handleAwareness);
		this.stopTracking();
		this.provider.disconnect();
		this.provider.destroy();
		this.doc.destroy();
		clearPresence();
		this.target = null;
	}
}
