<script lang="ts" module>
	// Where the dialog was last dragged to, kept while the page is open.
	let lastPosition: { x: number; y: number } | null = null;
</script>

<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { get } from 'svelte/store';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ProjectFile } from '#lib/ts/drive/project-tree';
	import type { OpenFile } from '#lib/ts/collab/yjs-project';
	import { previewKindFor } from '#lib/ts/drive/file-preview';
	import { closePalette, paletteFocusStore, paletteTabStore, replaceOpenStore } from '#lib/ts/editor/palette';
	import { ALL_TAB_GROUP_LIMIT, nextPaletteTab, PALETTE_TABS, paletteSections, parsePaletteInput, type PaletteItem, type PaletteTab } from '#lib/ts/editor/palette-items';
	import { buildMatcher, MAX_MATCHES, searchFiles, type FileMatch, type FindOptions } from '#lib/ts/editor/find-in-files';
	import { recentFiles } from '#lib/ts/editor/recent-files';
	import type { SlashConfig } from '#lib/ts/editor/slash/slash-session';
	import { pageActionsStore } from '#lib/ts/editor/slash/page-actions';
	import { editorViewStore } from '#lib/ts/store';
	import TextSearchPanel from './TextSearchPanel.svelte';

	let { projectId, files, openTabs, commandConfig, onSelectFile, textFiles, canReplace, suggesting, onReveal }: {
		projectId: string;
		files: ProjectFile[];
		openTabs: string[];
		commandConfig: SlashConfig | null;
		onSelectFile: (file: ProjectFile) => void;
		/** Every text file of the project as a live document, searched by the Text tab. */
		textFiles: OpenFile[];
		canReplace: boolean;
		suggesting: boolean;
		onReveal: (fileId: string, offset: number, options: FindOptions) => void;
	} = $props();

	type ListItem = PaletteItem | { kind: 'text'; id: string; result: FileMatch };
	type ListSection = { title: string; items: ListItem[]; total: number | string };

	const WIDTH = 720;
	const MARGIN = 12;
	const labels: Record<PaletteTab, string> = { all: 'All', files: 'Files', commands: 'Commands', text: 'Text' };
	const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
	const mod = isMac ? 'Cmd' : 'Ctrl';

	let recent = $derived(recentFiles(projectId));
	let input: HTMLInputElement | undefined = $state();
	let panel: TextSearchPanel | undefined = $state();
	let query = $state('');
	let searchQuery = $state('');
	let selectedIndex = $state(0);
	let matchCase = $state(false);
	let wholeWord = $state(false);
	let regex = $state(false);
	let replaceText = $state('');
	let summary = $state('');
	let status = $state('');
	let viewport = $state({ width: window.innerWidth, height: window.innerHeight });
	let position = $state(lastPosition ?? initialPosition());
	let tab = $derived($paletteTabStore);
	let replacing = $derived(tab === 'text' && $replaceOpenStore && canReplace && !suggesting);
	let textOptions = $derived<FindOptions>({ query: searchQuery, matchCase, wholeWord, regex });
	let width = $derived(Math.min(WIDTH, viewport.width - 2 * MARGIN));

	$effect(() => {
		const next = query;
		if (!next || next === searchQuery) {
			searchQuery = next;
			return;
		}
		const timer = setTimeout(() => (searchQuery = next), 120);
		return () => clearTimeout(timer);
	});

	let sections = $derived.by((): ListSection[] => {
		void $pageActionsStore;
		const listed: ListSection[] = paletteSections(tab, files, recent, commandConfig, query, openTabs);
		const text = tab === 'all' ? textSection() : null;
		return text ? [...listed, text] : listed;
	});
	let items = $derived(sections.flatMap((section) => section.items));

	$effect(() => {
		void items;
		selectedIndex = 0;
	});

	$effect(() => {
		const { target } = $paletteFocusStore;
		tick().then(() => (target === 'replace' && replacing ? panel?.focusReplace() : input?.focus()));
	});

	onMount(() => {
		const measure = () => {
			viewport = { width: window.innerWidth, height: window.innerHeight };
			position = clamp(position.x, position.y);
		};
		window.addEventListener('resize', measure);
		return () => window.removeEventListener('resize', measure);
	});

	/** Plain, case-insensitive text matches for the All tab. */
	function textSection(): ListSection | null {
		if (searchQuery.trim().length < 2) return null;
		const matcher = buildMatcher({ query: searchQuery, matchCase: false, wholeWord: false, regex: false });
		if (!matcher?.ok) return null;
		const found = searchFiles(textFiles.map((entry) => ({ id: entry.fileId, path: entry.path, text: entry.text.toString() })), matcher.regex);
		if (!found.results.length) return null;
		return {
			title: 'Text',
			items: found.results.slice(0, ALL_TAB_GROUP_LIMIT).map((result) => ({ kind: 'text', id: `${result.fileId}:${result.match.from}`, result })),
			total: found.truncated ? `${MAX_MATCHES}+` : found.results.length
		};
	}

	function initialPosition() {
		const w = Math.min(WIDTH, window.innerWidth - 2 * MARGIN);
		return { x: Math.round(Math.max(MARGIN, (window.innerWidth - w) / 2)), y: window.innerWidth >= 640 ? 32 : 16 };
	}

	function clamp(x: number, y: number) {
		return {
			x: Math.round(Math.min(Math.max(MARGIN, x), Math.max(MARGIN, viewport.width - width - MARGIN))),
			y: Math.round(Math.min(Math.max(MARGIN, y), Math.max(MARGIN, viewport.height - 160)))
		};
	}

	function startDrag(event: PointerEvent) {
		if (event.button !== 0 || (event.target as HTMLElement).closest('button')) return;
		event.preventDefault();
		const handle = event.currentTarget as HTMLElement;
		const startX = event.clientX - position.x;
		const startY = event.clientY - position.y;
		handle.setPointerCapture(event.pointerId);
		const move = (moveEvent: PointerEvent) => (position = clamp(moveEvent.clientX - startX, moveEvent.clientY - startY));
		const stop = () => {
			lastPosition = position;
			handle.removeEventListener('pointermove', move);
			handle.removeEventListener('pointerup', stop);
			handle.removeEventListener('pointercancel', stop);
			input?.focus();
		};
		handle.addEventListener('pointermove', move);
		handle.addEventListener('pointerup', stop);
		handle.addEventListener('pointercancel', stop);
	}

	function setTab(next: PaletteTab) {
		paletteTabStore.set(next);
		input?.focus();
	}

	function toggleReplace() {
		replaceOpenStore.update((open) => !open);
		tick().then(() => (get(replaceOpenStore) ? panel?.focusReplace() : input?.focus()));
	}

	function handleInput(event: Event) {
		const raw = (event.currentTarget as HTMLInputElement).value;
		const parsed = parsePaletteInput(tab, raw);
		if (parsed.tab !== tab) paletteTabStore.set(parsed.tab);
		query = parsed.query;
		if (input && input.value !== parsed.query) input.value = parsed.query;
	}

	function handleKey(event: KeyboardEvent) {
		event.stopPropagation();
		const target = event.target as HTMLElement;
		if (event.key === 'Escape') { event.preventDefault(); closePalette(); return; }
		if (event.key === 'Tab' && target === input) {
			event.preventDefault();
			setTab(nextPaletteTab(tab, event.shiftKey ? -1 : 1));
			return;
		}
		if (event.key === 'Backspace' && target === input && query === '' && tab === 'commands') { event.preventDefault(); setTab('all'); return; }
		if (tab === 'text') {
			if (panel?.handleKey(event)) event.preventDefault();
			return;
		}
		if (event.key === 'ArrowDown') { event.preventDefault(); selectedIndex = Math.min(selectedIndex + 1, items.length - 1); }
		if (event.key === 'ArrowUp') { event.preventDefault(); selectedIndex = Math.max(selectedIndex - 1, 0); }
		if (event.key === 'Enter') { event.preventDefault(); if (items[selectedIndex]) selectItem(items[selectedIndex]); }
	}

	async function selectItem(item: ListItem) {
		if (item.kind === 'file') {
			onSelectFile(item.file);
			closePalette();
			return;
		}
		if (item.kind === 'text') {
			onReveal(item.result.fileId, item.result.match.from, { query: searchQuery, matchCase: false, wholeWord: false, regex: false });
			closePalette();
			return;
		}
		const view = get(editorViewStore);
		const config = commandConfig;
		if (!view || !config || view.state.readOnly) return;
		closePalette();
		await tick();
		view.focus();
		item.command.run(view, config.context);
	}

	function openModal(dialog: HTMLDialogElement) {
		dialog.showModal();
		input?.focus();
		return { destroy: () => dialog.close() };
	}

	function fileName(path: string) {
		return path.split('/').pop() ?? path;
	}

	function fileFolder(path: string) {
		const slash = path.lastIndexOf('/');
		return slash === -1 ? '' : path.slice(0, slash);
	}

	function fileIcon(file: ProjectFile) {
		const preview = previewKindFor(file.mime_type, file.path);
		if (preview === 'image') return 'mdi:image-outline';
		if (preview === 'pdf') return 'mdi:file-pdf-box';
		return file.kind === 'text' ? 'mdi:file-document-outline' : 'mdi:file-outline';
	}

	function itemLabel(item: ListItem) {
		if (item.kind === 'command') return item.command.label;
		if (item.kind === 'file') return fileName(item.file.path);
		return item.result.match.lineText.trim();
	}

	function itemDetail(item: ListItem) {
		if (item.kind === 'command') return item.command.description;
		if (item.kind === 'file') return fileFolder(item.file.path);
		return `${fileName(item.result.path)} ${item.result.match.line}`;
	}

	function itemIcon(item: ListItem) {
		if (item.kind === 'command') return item.command.icon;
		if (item.kind === 'file') return fileIcon(item.file);
		return 'mdi:text-search';
	}

	function offsetOf(sectionIndex: number) {
		return sections.slice(0, sectionIndex).reduce((sum, section) => sum + section.items.length, 0);
	}

	function commandGroupBefore(sectionItems: ListItem[], index: number) {
		if (tab !== 'commands' || query.trim()) return '';
		const item = sectionItems[index];
		const previous = sectionItems[index - 1];
		if (item.kind !== 'command') return '';
		return previous?.kind !== 'command' || previous.command.group !== item.command.group ? item.command.group : '';
	}

	function placeholder() {
		if (tab === 'commands') return 'Search commands…';
		if (tab === 'files') return 'Go to file…';
		if (tab === 'text') return 'Find in files…';
		return 'Search files, commands and text, or type / for commands…';
	}
</script>

<dialog
	use:openModal
	class="fixed inset-0 m-0 h-dvh max-h-none w-screen max-w-none border-0 bg-transparent p-0"
	aria-label="Search everywhere"
	oncancel={(event) => { event.preventDefault(); closePalette(); }}
	onmousedown={(event) => { if (event.target === event.currentTarget) closePalette(); }}
	onkeydown={handleKey}
>
	<section
		class="absolute flex flex-col overflow-hidden rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] text-[var(--color-ink)] shadow-2xl"
		style:left="{position.x}px"
		style:top="{position.y}px"
		style:width="{width}px"
		style:max-height="{viewport.height - position.y - MARGIN}px"
	>
		<!-- Dragging only moves the window; the keyboard does not need it. -->
		<!-- svelte-ignore a11y_no_static_element_interactions -->
		<header class="flex shrink-0 cursor-move select-none items-end gap-1 border-b border-[var(--color-line)] bg-[var(--color-surface-muted)] px-2" onpointerdown={startDrag}>
			<div class="flex items-end" role="tablist" aria-label="Search in">
				{#each PALETTE_TABS as id (id)}
					<button
						role="tab"
						aria-selected={tab === id}
						tabindex="-1"
						onmousedown={(event) => event.preventDefault()}
						onclick={() => setTab(id)}
						class="border-b-2 px-2.5 py-2 text-xs {tab === id ? 'border-[var(--color-accent)] font-semibold text-[var(--color-accent)]' : 'border-transparent text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
					>{labels[id]}</button>
				{/each}
			</div>
			<span class="ml-auto self-center truncate text-[11px] text-[var(--color-ink-muted)]" role="status">{tab === 'text' ? summary : 'Tab to switch'}</span>
		</header>

		<div class="flex shrink-0 items-center gap-2 border-b border-[var(--color-line)] px-3">
			<Icon icon={tab === 'text' ? 'mdi:text-search' : 'mdi:magnify'} class="shrink-0 text-lg text-[var(--color-ink-muted)]" />
			<input
				bind:this={input}
				value={query}
				oninput={handleInput}
				type="text"
				spellcheck="false"
				aria-label="Search files, commands and text"
				placeholder={placeholder()}
				class="min-w-0 flex-1 bg-transparent py-3 text-sm placeholder:text-[var(--color-ink-muted)] focus:outline-none"
			/>
			{#if tab === 'text'}
				{#each [{ label: 'Match case', text: 'Aa', on: matchCase, set: () => (matchCase = !matchCase) }, { label: 'Whole words', text: 'W', on: wholeWord, set: () => (wholeWord = !wholeWord) }, { label: 'Regex', text: '.*', on: regex, set: () => (regex = !regex) }] as option (option.label)}
					<button
						aria-pressed={option.on}
						aria-label={option.label}
						title={option.label}
						onmousedown={(event) => event.preventDefault()}
						onclick={option.set}
						class="h-6 min-w-6 rounded px-1 font-mono text-xs {option.on ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)] ring-1 ring-[var(--color-accent)]' : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]'}"
					>{option.text}</button>
				{/each}
				{#if canReplace}
					<span class="mx-0.5 h-4 w-px bg-[var(--color-line)]" aria-hidden="true"></span>
					<button
						aria-pressed={replacing}
						aria-label="Replace"
						disabled={suggesting}
						title={suggesting ? 'Switch to Editing to replace' : `Replace (${mod}+Shift+H)`}
						onclick={toggleReplace}
						class="flex h-6 items-center rounded px-1 disabled:cursor-not-allowed disabled:opacity-50 {replacing ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)] ring-1 ring-[var(--color-accent)]' : 'text-[var(--color-ink-muted)] enabled:hover:bg-[var(--color-surface-sunken)]'}"
					><Icon icon="mdi:find-replace" class="text-base" /></button>
				{/if}
			{/if}
		</div>

		{#if tab === 'text'}
			<TextSearchPanel bind:this={panel} files={textFiles} options={textOptions} {replacing} bind:replaceText bind:summary bind:status {onReveal} />
		{:else}
			<div class="h-80 min-h-0 shrink overflow-y-auto py-1" role="listbox" aria-label="Results">
				{#if tab === 'commands' && !commandConfig}
					<p class="px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">Open a text file you can edit to run commands.</p>
				{:else if items.length === 0}
					<p class="px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">{query.trim() ? 'No results.' : 'Type to search files, commands and text, or / for commands.'}</p>
				{/if}
				{#each sections as section, sectionIndex (section.title)}
					{#if tab !== 'commands'}
						<div class="flex justify-between px-3 pb-1 pt-2 text-[10px] font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]" role="presentation">
							<span>{section.title}</span>
							{#if String(section.total) !== String(section.items.length)}<span class="font-normal normal-case tracking-normal">{section.items.length} of {section.total}</span>{/if}
						</div>
					{/if}
					{#each section.items as item, i (item.kind + item.id)}
						{@const index = offsetOf(sectionIndex) + i}
						{@const active = index === selectedIndex}
						{@const detail = itemDetail(item)}
						{@const group = commandGroupBefore(section.items, i)}
						{#if group}
							<div class="px-3 py-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]" role="presentation">{group}</div>
						{/if}
						<button
							role="option"
							aria-selected={active}
							class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[13px] leading-4 {active ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-muted)]'}"
							title={item.kind === 'file' ? item.file.path : `${itemLabel(item)}: ${detail}`}
							onmouseenter={() => (selectedIndex = index)}
							onmousedown={(event) => event.preventDefault()}
							onclick={() => selectItem(item)}
						>
							<Icon icon={itemIcon(item)} class="shrink-0 text-sm text-[var(--color-ink-muted)]" />
							<span class="flex min-w-0 flex-1 items-baseline gap-2">
								<span class="truncate {item.kind === 'text' ? 'font-mono text-xs' : ''} {detail ? 'max-w-[65%] shrink-0' : 'flex-1'}">{itemLabel(item)}</span>
								{#if detail}
									<span class="min-w-0 flex-1 truncate text-xs text-[var(--color-ink-muted)] {item.kind === 'text' ? 'text-right' : ''}">{detail}</span>
								{/if}
							</span>
						</button>
					{/each}
				{/each}
			</div>
		{/if}

		<footer class="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1 border-t border-[var(--color-line)] px-3 py-1.5 text-xs text-[var(--color-ink-muted)]">
			{#if tab === 'text'}
				<span><kbd class="font-mono">↑↓</kbd> select</span>
				<span><kbd class="font-mono">↵</kbd> {replacing ? 'open (in Replace field: replace)' : 'open'}</span>
				{#if replacing}<span><kbd class="font-mono">Space</kbd> include or skip (in list)</span>{/if}
				<span><kbd class="font-mono">Esc</kbd> close</span>
				{#if status}
					<span class="ml-auto text-[var(--color-ink)]" role="status">{status}</span>
				{:else if canReplace && suggesting}
					<span class="ml-auto">Switch to Editing to replace</span>
				{/if}
			{:else}
				<span><kbd class="font-mono">↑↓</kbd> navigate</span>
				<span><kbd class="font-mono">↵</kbd> open or run</span>
				<span><kbd class="font-mono">Esc</kbd> close</span>
				<span class="ml-auto opacity-70">{mod}+P again: Files</span>
			{/if}
		</footer>
	</section>
</dialog>

<style>
	dialog::backdrop {
		background: transparent;
		backdrop-filter: none;
	}
</style>
