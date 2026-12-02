<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { OpenFile } from '#lib/ts/collab/yjs-project';

	let { openFiles, onReveal, onClose }: {
		openFiles: OpenFile[];
		onReveal: (fileId: string, offset: number, query: string) => void;
		onClose: () => void;
	} = $props();

	type Match = { line: string; offset: number; lineNumber: number };
	const SEARCH_DELAY_MS = 150;

	let query = $state('');
	let searchText = $state('');
	let selectedIndex = $state(0);
	let itemElements = $state<HTMLButtonElement[]>([]);

	let results = $derived.by(() => {
		if (searchText.length < 2) return [];
		const pattern = new RegExp(searchText.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'gi');
		return openFiles
			.map((file) => ({ file, matches: searchFile(file.text.toString(), pattern) }))
			.filter((r) => r.matches.length > 0);
	});
	let matches = $derived(results.flatMap(({ file, matches }) => matches.map((match) => ({ ...match, file }))));

	$effect(() => {
		const nextSearchText = query.trim();
		const searchTimer = setTimeout(() => (searchText = nextSearchText), SEARCH_DELAY_MS);
		return () => clearTimeout(searchTimer);
	});

	$effect(() => {
		void matches;
		selectedIndex = 0;
	});

	$effect(() => {
		itemElements[selectedIndex]?.scrollIntoView({ block: 'nearest' });
	});

	function searchFile(text: string, pattern: RegExp): Match[] {
		const matches: Match[] = [];
		const lines = text.split('\n');
		let offset = 0;
		for (let i = 0; i < lines.length; i++) {
			for (const match of lines[i].matchAll(pattern)) {
				matches.push({ line: lines[i].trimStart(), offset: offset + match.index, lineNumber: i + 1 });
			}
			offset += lines[i].length + 1;
		}
		return matches;
	}

	function revealMatch(index: number) {
		const match = matches[index];
		if (match) onReveal(match.file.fileId, match.offset, searchText);
	}

	function handleKey(event: KeyboardEvent) {
		event.stopPropagation();
		if (event.key === 'Escape') { event.preventDefault(); onClose(); return; }
		if (event.key === 'ArrowDown') { event.preventDefault(); selectedIndex = Math.min(selectedIndex + 1, Math.max(0, matches.length - 1)); }
		if (event.key === 'ArrowUp') { event.preventDefault(); selectedIndex = Math.max(selectedIndex - 1, 0); }
		if (event.key === 'Enter') { event.preventDefault(); revealMatch(selectedIndex); }
	}

	function openModal(dialog: HTMLDialogElement) {
		dialog.showModal();
		return { destroy: () => dialog.close() };
	}
</script>

<dialog
	use:openModal
	class="fixed inset-0 m-0 flex h-dvh max-h-none w-screen max-w-none items-start justify-center border-0 bg-transparent px-3 pb-4 pt-4 sm:pt-8"
	aria-label="Find in Files"
	oncancel={(event) => { event.preventDefault(); onClose(); }}
	onmousedown={(event) => { if (event.target === event.currentTarget) onClose(); }}
>
	<div class="flex max-h-full w-full max-w-2xl flex-col overflow-hidden rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] shadow-2xl">
		<div class="flex shrink-0 items-center gap-2 border-b border-[var(--color-line)] px-3">
			<Icon icon="mdi:file-search-outline" class="text-lg text-[var(--color-ink-muted)] shrink-0" />
			<input
				bind:value={query}
				onkeydown={handleKey}
				type="search"
				aria-label="Search text in project files"
				placeholder="Find in files…"
				class="min-w-0 flex-1 bg-transparent py-3 text-sm text-[var(--color-ink)] placeholder:text-[var(--color-ink-muted)] focus:outline-none"
			/>
			<button onclick={onClose} aria-label="Close Find in Files" title="Close (Esc)" class="rounded p-1 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
				<Icon icon="mdi:close" class="text-lg" />
			</button>
		</div>

		<ul class="max-h-96 min-h-0 overflow-y-auto py-1" role="listbox" aria-label="Search results">
			{#if searchText.length < 2}
				<li class="px-3 py-3 text-center text-sm text-[var(--color-ink-muted)]">Type at least 2 characters to search.</li>
			{:else if matches.length === 0}
				<li class="px-3 py-3 text-center text-sm text-[var(--color-ink-muted)]">No results.</li>
			{/if}
			{#each matches as match, index (match.file.fileId + ':' + match.offset)}
				{#if index === 0 || matches[index - 1].file.fileId !== match.file.fileId}
					<li role="presentation" title={match.file.path} class="sticky top-0 truncate bg-[var(--color-surface)] px-3 py-1 text-xs font-semibold text-[var(--color-ink)]">{match.file.path}</li>
				{/if}
				<li role="option" aria-selected={index === selectedIndex}>
					<button
						bind:this={itemElements[index]}
						onmouseenter={() => (selectedIndex = index)}
						onmousedown={(event) => event.preventDefault()}
						onclick={() => revealMatch(index)}
						title={`${match.file.path}:${match.lineNumber} — ${match.line}`}
						class="flex w-full min-w-0 items-baseline gap-2 px-3 py-1.5 text-left font-mono text-xs {index === selectedIndex ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-muted)]'}"
					>
						<span class="w-7 shrink-0 select-none text-right tabular-nums text-[var(--color-ink-muted)]">{match.lineNumber}</span>
						<span class="truncate">{match.line}</span>
					</button>
				</li>
			{/each}
		</ul>

		<div class="flex shrink-0 flex-wrap gap-x-4 gap-y-1 border-t border-[var(--color-line)] px-3 py-1.5 text-xs text-[var(--color-ink-muted)]">
			<span><kbd class="font-mono">↑↓</kbd> navigate</span>
			<span><kbd class="font-mono">↵</kbd> open</span>
			<span><kbd class="font-mono">Esc</kbd> close</span>
			<span class="ml-auto" role="status">{matches.length} result{matches.length === 1 ? '' : 's'} in {results.length} file{results.length === 1 ? '' : 's'}</span>
		</div>
	</div>
</dialog>

<style>
	dialog::backdrop {
		background: transparent;
		backdrop-filter: none;
	}
</style>
