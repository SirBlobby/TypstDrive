import type { Caret, ClickSearch, ClickTarget, Diagnostic, DocumentStats, MarkPosition, MarkRequest, PagePoint, PreviewPages, SelectionBox, SpeakerNote } from '../typst-api';
import { loadCachedPreview, saveCachedPreview } from '../cache';

export type LiveTarget = { kind: 'document' | 'project'; id: string };

export type PreviewDrafts = Record<string, string>;

type UpdateMessage = {
	type: 'update';
	version: number;
	entrypoint: string;
	hashes?: string[];
	pages: Record<string, string>;
	stats?: DocumentStats;
	notes?: (SpeakerNote | null)[];
	errors: Diagnostic[];
	caret: Caret | null;
	selection: SelectionBox[];
};

type MoreMessage = { type: 'more'; version: number; pages: Record<string, string> };

type ReplyMessage =
	| { type: 'jump'; seq: number; positions: PagePoint[] }
	| { type: 'click'; seq: number; target: ClickTarget | null };

type CaretMessage = { type: 'caret'; caret: Caret | null; selection: SelectionBox[] };

type MarksMessage = { type: 'marks'; marks: MarkPosition[] };

type ServerMessage = UpdateMessage | MoreMessage | CaretMessage | MarksMessage | ReplyMessage;

type CursorPosition = { path: string | undefined; offset: number; anchor: number };

const RETRY_MIN_MS = 1000;
const RETRY_MAX_MS = 30000;
const REPLY_TIMEOUT_MS = 10000;
const CACHE_SAVE_DELAY_MS = 2000;

function socketUrl(target: LiveTarget) {
	const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
	return `${protocol}//${window.location.host}/yjs/preview/${target.kind}/${encodeURIComponent(target.id)}`;
}

export class LivePreview {
	svgs = $state.raw<string[]>([]);
	errors = $state.raw<Diagnostic[]>([]);
	stats = $state.raw<DocumentStats | null>(null);
	notes = $state.raw<(SpeakerNote | null)[]>([]);
	caret = $state.raw<Caret | null>(null);
	selection = $state.raw<SelectionBox[]>([]);
	markPositions = $state.raw<MarkPosition[]>([]);
	entrypoint = $state('');
	version = $state(0);
	connected = $state(false);

	private hashes: string[] = [];
	private held = new Map<string, string>();
	private socket: WebSocket | null = null;
	private retryTimer: ReturnType<typeof setTimeout> | undefined;
	private cacheTimer: ReturnType<typeof setTimeout> | undefined;
	private retryDelay = RETRY_MIN_MS;
	private closed = false;
	private nextSeq = 0;
	private replies = new Map<number, (message: ReplyMessage | null) => void>();
	private drafts: string | null = null;
	private viewport: number[] = [];
	private cursor: CursorPosition | null = null;
	private marks = '[]';
	private receivedPages = false;

	constructor(
		private target: LiveTarget,
		private cacheOwner: string | null = null
	) {
		document.addEventListener('visibilitychange', this.saveWhenHidden);
		this.loadCache();
		this.connect();
	}

	close() {
		this.closed = true;
		clearTimeout(this.retryTimer);
		document.removeEventListener('visibilitychange', this.saveWhenHidden);
		if (this.cacheTimer) this.saveCache();
		this.socket?.close(1000);
		this.socket = null;
		this.answerAll();
	}

	pages(): PreviewPages {
		return { svgs: this.svgs, hashes: this.hashes };
	}

	setViewport(pages: number[]) {
		if (pages.join(',') === this.viewport.join(',')) return;
		this.viewport = pages;
		this.send({ type: 'viewport', pages });
	}

	setDrafts(files: PreviewDrafts | null) {
		const serialized = files && Object.keys(files).length > 0 ? JSON.stringify(files) : null;
		if (serialized === this.drafts) return;
		this.drafts = serialized;
		this.send({ type: 'drafts', files: serialized ? files : null });
	}

	refresh() {
		this.send({ type: 'refresh' });
	}

	async jump(path: string | undefined, offset: number): Promise<PagePoint[]> {
		const reply = await this.request({ type: 'jump', path, offset });
		return reply?.type === 'jump' ? reply.positions : [];
	}

	followCursor(path: string | undefined, offset: number, edited: boolean, anchor = offset) {
		this.cursor = { path, offset, anchor };
		this.send({ type: 'cursor', path, offset, anchor, edited });
	}

	stopFollowingCursor() {
		this.caret = null;
		this.selection = [];
		if (!this.cursor) return;
		this.cursor = null;
		this.send({ type: 'cursor', edited: false });
	}

	setMarks(marks: MarkRequest[]) {
		const serialized = JSON.stringify(marks);
		if (serialized === this.marks) return;
		this.marks = serialized;
		if (marks.length === 0) this.markPositions = [];
		this.send({ type: 'marks', marks });
	}

	async click({ page, x, y }: PagePoint, search?: ClickSearch): Promise<ClickTarget | null> {
		const reply = await this.request({ type: 'click', page, x, y, search });
		return reply?.type === 'click' ? reply.target : null;
	}

	private connect() {
		const socket = new WebSocket(socketUrl(this.target));
		this.socket = socket;
		socket.onopen = () => {
			this.connected = true;
			this.retryDelay = RETRY_MIN_MS;
			if (this.held.size > 0) this.send({ type: 'known', hashes: [...this.held.keys()] });
			if (this.viewport.length > 0) this.send({ type: 'viewport', pages: this.viewport });
			if (this.drafts) this.send({ type: 'drafts', files: JSON.parse(this.drafts) });
			if (this.cursor) this.send({ type: 'cursor', ...this.cursor, edited: false });
			if (this.marks !== '[]') this.send({ type: 'marks', marks: JSON.parse(this.marks) });
		};
		socket.onmessage = (event) => this.receive(String(event.data));
		socket.onclose = () => {
			if (this.socket !== socket) return;
			this.socket = null;
			this.connected = false;
			this.answerAll();
			if (!this.closed) this.scheduleRetry();
		};
	}

	private scheduleRetry() {
		this.retryTimer = setTimeout(() => this.connect(), this.retryDelay);
		this.retryDelay = Math.min(this.retryDelay * 2, RETRY_MAX_MS);
	}

	private send(message: Record<string, unknown>) {
		if (this.socket?.readyState === WebSocket.OPEN) this.socket.send(JSON.stringify(message));
	}

	private request(message: Record<string, unknown>): Promise<ReplyMessage | null> {
		if (this.socket?.readyState !== WebSocket.OPEN) return Promise.resolve(null);
		const seq = ++this.nextSeq;
		return new Promise((resolve) => {
			const timer = setTimeout(() => this.answer(seq, null), REPLY_TIMEOUT_MS);
			this.replies.set(seq, (reply) => {
				clearTimeout(timer);
				resolve(reply);
			});
			this.send({ ...message, seq });
		});
	}

	private answer(seq: number, reply: ReplyMessage | null) {
		const resolve = this.replies.get(seq);
		this.replies.delete(seq);
		resolve?.(reply);
	}

	private answerAll() {
		for (const seq of [...this.replies.keys()]) this.answer(seq, null);
	}

	private receive(data: string) {
		let message: ServerMessage;
		try {
			message = JSON.parse(data);
		} catch {
			return;
		}
		if (message.type === 'update') this.applyUpdate(message);
		else if (message.type === 'more') this.applyMore(message);
		else if (message.type === 'caret') this.showCaret(message);
		else if (message.type === 'marks') this.markPositions = this.marks === '[]' ? [] : message.marks;
		else this.answer(message.seq, message);
	}

	private showCaret({ caret, selection }: Pick<CaretMessage, 'caret' | 'selection'>) {
		this.caret = this.cursor ? caret : null;
		this.selection = this.cursor ? selection : [];
	}

	private applyUpdate(message: UpdateMessage) {
		this.version = message.version;
		this.entrypoint = message.entrypoint;
		if (message.stats) this.stats = message.stats;
		if (message.notes) this.notes = message.notes;
		this.errors = message.errors;
		this.showCaret(message);
		if (message.hashes) {
			this.receivedPages = true;
			this.assemble(message.hashes, message.pages);
		}
	}

	private applyMore(message: MoreMessage) {
		if (message.version !== this.version) return;
		this.assemble(this.hashes, message.pages);
	}

	private assemble(hashes: string[], incoming: Record<string, string>) {
		for (const [hash, svg] of Object.entries(incoming)) this.held.set(hash, svg);
		const previous = this.svgs;
		const svgs = hashes.map((hash, index) => this.held.get(hash) ?? previous[index] ?? '');
		const kept = new Map<string, string>();
		for (const hash of hashes) {
			const svg = this.held.get(hash);
			if (svg !== undefined) kept.set(hash, svg);
		}
		this.held = kept;
		this.hashes = hashes;
		this.svgs = svgs;
		this.scheduleCacheSave();
	}

	private async loadCache() {
		if (!this.cacheOwner) return;
		const cached = await loadCachedPreview(this.cacheOwner, this.cacheKey());
		if (!cached || this.receivedPages || this.closed) return;
		cached.hashes.forEach((hash, index) => this.held.set(hash, cached.svgs[index]));
		this.hashes = cached.hashes;
		this.svgs = cached.svgs;
		this.send({ type: 'known', hashes: cached.hashes });
	}

	private cacheKey() {
		return this.target.kind === 'project' ? this.target.id : `document:${this.target.id}`;
	}

	private scheduleCacheSave() {
		if (!this.cacheOwner) return;
		clearTimeout(this.cacheTimer);
		this.cacheTimer = setTimeout(() => this.saveCache(), CACHE_SAVE_DELAY_MS);
	}

	private saveCache() {
		clearTimeout(this.cacheTimer);
		this.cacheTimer = undefined;
		if (!this.cacheOwner || this.hashes.length === 0 || this.hashes.length !== this.svgs.length) return;
		saveCachedPreview(this.cacheOwner, this.cacheKey(), this.pages());
	}

	private saveWhenHidden = () => {
		if (document.visibilityState === 'hidden' && this.cacheTimer) this.saveCache();
	};
}
