<script lang="ts">
	import { tick } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type * as Y from 'yjs';
	import { hasOutline, parseOutline, type OutlineEntry } from '#lib/ts/editor/outline';
	import { currentRowKey, outlineRows, parentKeys, visibleRows, type OutlineRow } from '#lib/ts/editor/outline-tree';
	import { editorViewStore, outlineVisibleStore, outlineWidthStore } from '#lib/ts/store';

	let { text, filePath, onJump }: {
		text: Y.Text | null;
		filePath: string;
		onJump: (offset: number) => void;
	} = $props();

	const REFRESH_DELAY_MS = 200;
	const INDENT_REM = 0.85;
	const MIN_WIDTH = 160;
	const MAX_WIDTH = 480;
	const CURSOR_EVENTS = ['keyup', 'mouseup', 'focusin'] as const;

	let entries = $state<OutlineEntry[]>([]);
	let collapsed = $state(new Set<string>());
	let filter = $state('');
	let cursorOffset = $state<number | null>(null);
	let focusedKey = $state<string | null>(null);
	let list: HTMLElement | undefined = $state();

	let supported = $derived(hasOutline(filePath));
	let rows = $derived(outlineRows(entries));
	let shown = $derived(visibleRows(rows, collapsed, filter));
	let currentKey = $derived(currentRowKey(rows, shown, cursorOffset));
	let allCollapsed = $derived(parentKeys(rows).length > 0 && parentKeys(rows).every((key) => collapsed.has(key)));

	$effect(() => {
		const source = text;
		const path = filePath;
		if (!source) {
			entries = [];
			return;
		}
		const refresh = () => {
			entries = parseOutline(source.toString(), path);
			readCursor();
		};
		refresh();
		let refreshTimer: ReturnType<typeof setTimeout> | undefined;
		const scheduleRefresh = () => {
			clearTimeout(refreshTimer);
			refreshTimer = setTimeout(refresh, REFRESH_DELAY_MS);
		};
		source.observe(scheduleRefresh);
		return () => {
			clearTimeout(refreshTimer);
			source.unobserve(scheduleRefresh);
		};
	});

	$effect(() => {
		const view = $editorViewStore;
		if (!view) {
			cursorOffset = null;
			return;
		}
		readCursor();
		for (const event of CURSOR_EVENTS) view.dom.addEventListener(event, readCursor);
		return () => {
			for (const event of CURSOR_EVENTS) view.dom.removeEventListener(event, readCursor);
		};
	});

	$effect(() => {
		const key = currentKey;
		if (!key || !list) return;
		tick().then(() => list?.querySelector(`[data-key="${CSS.escape(key)}"]`)?.scrollIntoView({ block: 'nearest' }));
	});

	function readCursor() {
		const view = $editorViewStore;
		cursorOffset = view ? view.state.selection.main.head : null;
	}

	function jump(row: OutlineRow) {
		focusedKey = row.key;
		onJump(row.entry.offset);
		cursorOffset = row.entry.offset;
	}

	function toggle(row: OutlineRow) {
		const next = new Set(collapsed);
		if (next.has(row.key)) next.delete(row.key);
		else next.add(row.key);
		collapsed = next;
	}

	function toggleAll() {
		collapsed = allCollapsed ? new Set() : new Set(parentKeys(rows));
	}

	function focusRow(key: string) {
		focusedKey = key;
		tick().then(() => (list?.querySelector(`[data-key="${CSS.escape(key)}"]`) as HTMLElement | null)?.focus());
	}

	function handleKey(event: KeyboardEvent, row: OutlineRow) {
		const index = shown.findIndex((candidate) => candidate.key === row.key);
		if (event.key === 'ArrowDown' && index < shown.length - 1) focusRow(shown[index + 1].key);
		else if (event.key === 'ArrowUp' && index > 0) focusRow(shown[index - 1].key);
		else if (event.key === 'ArrowRight' && row.hasChildren && collapsed.has(row.key)) toggle(row);
		else if (event.key === 'ArrowLeft' && row.hasChildren && !collapsed.has(row.key)) toggle(row);
		else if (event.key === 'Enter' || event.key === ' ') jump(row);
		else return;
		event.preventDefault();
	}

	function startResize(event: PointerEvent) {
		event.preventDefault();
		const startX = event.clientX;
		const startWidth = $outlineWidthStore;
		const move = (moveEvent: PointerEvent) => outlineWidthStore.set(Math.round(Math.min(MAX_WIDTH, Math.max(MIN_WIDTH, startWidth + moveEvent.clientX - startX))));
		const stop = () => {
			window.removeEventListener('pointermove', move);
			window.removeEventListener('pointerup', stop);
		};
		window.addEventListener('pointermove', move);
		window.addEventListener('pointerup', stop);
	}

	function rowClass(row: OutlineRow) {
		if (row.key === currentKey) return 'bg-[var(--color-accent-soft)] text-[var(--color-accent)] font-medium';
		return row.level === 0 ? 'text-[var(--color-ink)]' : 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]';
	}
</script>

<aside class="relative hidden h-full flex-shrink-0 flex-col overflow-hidden border-r border-[var(--color-line)] bg-[var(--color-surface)] md:flex" style="width: {$outlineWidthStore}px" aria-label="Outline">
	<div class="flex items-center gap-1 border-b border-[var(--color-line)] py-1.5 pl-3 pr-1.5">
		<span class="flex-1 text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Outline</span>
		{#if parentKeys(rows).length}
			<button onclick={toggleAll} title={allCollapsed ? 'Expand all' : 'Collapse all'} aria-label={allCollapsed ? 'Expand all' : 'Collapse all'} class="rounded p-1 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
				<Icon icon={allCollapsed ? 'mdi:unfold-more-horizontal' : 'mdi:unfold-less-horizontal'} class="text-base" />
			</button>
		{/if}
		<button onclick={() => outlineVisibleStore.set(false)} title="Hide outline" aria-label="Hide outline" class="rounded p-1 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
			<Icon icon="mdi:chevron-left" class="text-lg" />
		</button>
	</div>

	{#if supported && entries.length > 0}
		<div class="border-b border-[var(--color-line)] px-2 py-1.5">
			<div class="flex items-center gap-1.5 rounded-md bg-[var(--color-surface-sunken)] px-2">
				<Icon icon="mdi:magnify" class="flex-shrink-0 text-sm text-[var(--color-ink-muted)]" />
				<input bind:value={filter} type="search" placeholder="Filter headings" aria-label="Filter headings" class="min-w-0 flex-1 bg-transparent py-1 text-xs focus:outline-none" />
			</div>
		</div>
	{/if}

	<div bind:this={list} class="min-h-0 flex-1 overflow-y-auto py-1" role="tree" aria-label="Headings">
		{#if !supported}
			<p class="px-3 py-2 text-xs text-[var(--color-ink-muted)]">Open a Typst, LaTeX or Markdown file to see its outline.</p>
		{:else if entries.length === 0}
			<p class="px-3 py-2 text-xs text-[var(--color-ink-muted)]">No headings yet. Add one with <code>=</code> in Typst, <code>\section</code> in LaTeX or <code>#</code> in Markdown.</p>
		{:else if shown.length === 0}
			<p class="px-3 py-2 text-xs text-[var(--color-ink-muted)]">No headings match.</p>
		{/if}
		{#each shown as row (row.key)}
			{@const isCollapsed = collapsed.has(row.key)}
			<div
				data-key={row.key}
				role="treeitem"
				aria-level={row.level + 1}
				aria-selected={row.key === currentKey}
				aria-expanded={row.hasChildren && !filter ? !isCollapsed : undefined}
				tabindex={row.key === (focusedKey ?? currentKey ?? shown[0]?.key) ? 0 : -1}
				onclick={() => jump(row)}
				onkeydown={(event) => handleKey(event, row)}
				title={row.entry.title}
				class="mx-1 flex cursor-pointer items-center gap-0.5 rounded py-1 pr-2 text-sm transition-colors hover:bg-[var(--color-surface-muted)] focus:outline-none focus-visible:ring-2 focus-visible:ring-[var(--color-accent)]/40 {rowClass(row)}"
				style="padding-left: {0.25 + (filter ? 0 : row.level) * INDENT_REM}rem"
			>
				{#if row.hasChildren && !filter}
					<button
						tabindex="-1"
						onclick={(event) => { event.stopPropagation(); toggle(row); }}
						aria-label={isCollapsed ? `Expand ${row.entry.title}` : `Collapse ${row.entry.title}`}
						class="flex h-4 w-4 flex-shrink-0 items-center justify-center rounded text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]"
					>
						<Icon icon={isCollapsed ? 'mdi:chevron-right' : 'mdi:chevron-down'} class="text-sm" />
					</button>
				{:else}
					<span class="w-4 flex-shrink-0"></span>
				{/if}
				<span class="truncate">{row.entry.title}</span>
			</div>
		{/each}
	</div>

	<button
		type="button"
		aria-label="Resize outline"
		onpointerdown={startResize}
		class="absolute right-0 top-0 h-full w-1 cursor-col-resize bg-transparent transition-colors hover:bg-[var(--color-accent)]/30"
	></button>
</aside>
