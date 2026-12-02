<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { OpenFile } from '#lib/ts/collab/yjs-project';

	let { openFiles, onReveal, onClose }: {
		openFiles: OpenFile[];
		onReveal: (fileId: string, offset: number, query: string) => void;
		onClose: () => void;
	} = $props();

	type Match = { line: string; offset: number; lineNumber: number };
	type FileResult = { file: OpenFile; matches: Match[] };

	let input: HTMLInputElement;
	let query = $state('');
	let results = $state<FileResult[]>([]);
	let totalMatches = $derived(results.reduce((n, r) => n + r.matches.length, 0));

	$effect(() => {
		const q = query.trim().toLowerCase();
		if (q.length < 2) { results = []; return; }
		results = openFiles
			.map((file) => ({ file, matches: searchFile(file.text.toString(), q) }))
			.filter((r) => r.matches.length > 0);
	});

	function searchFile(text: string, q: string): Match[] {
		const matches: Match[] = [];
		const lines = text.split('\n');
		let offset = 0;
		for (let i = 0; i < lines.length; i++) {
			const lower = lines[i].toLowerCase();
			let col = lower.indexOf(q);
			while (col !== -1) {
				matches.push({ line: lines[i].trimStart(), offset: offset + col, lineNumber: i + 1 });
				col = lower.indexOf(q, col + 1);
			}
			offset += lines[i].length + 1;
		}
		return matches;
	}

	function fileName(path: string) {
		return path.split('/').pop() ?? path;
	}

	function handleKey(event: KeyboardEvent) {
		if (event.key === 'Escape') onClose();
	}

	onMount(() => input?.focus());
</script>

<div class="flex flex-col h-full bg-[var(--color-surface)] border-r border-[var(--color-line)]">
	<div class="flex items-center justify-between px-3 py-2 border-b border-[var(--color-line)] flex-shrink-0">
		<span class="text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Find in files</span>
		<button onclick={onClose} aria-label="Close" class="p-1 rounded hover:bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]">
			<Icon icon="mdi:close" class="text-lg" />
		</button>
	</div>

	<div class="px-2 pt-2 flex-shrink-0">
		<div class="flex items-center gap-2 rounded-md border border-[var(--color-line)] bg-[var(--color-surface-sunken)] px-2">
			<Icon icon="mdi:magnify" class="text-base text-[var(--color-ink-muted)] flex-shrink-0" />
			<input
				bind:this={input}
				bind:value={query}
				onkeydown={handleKey}
				type="search"
				placeholder="Search…"
				class="flex-1 py-1.5 bg-transparent text-sm text-[var(--color-ink)] placeholder:text-[var(--color-ink-muted)] focus:outline-none"
			/>
		</div>
		{#if query.trim().length >= 2}
			<p class="mt-1 px-1 text-xs text-[var(--color-ink-muted)]">{totalMatches} result{totalMatches === 1 ? '' : 's'} in {results.length} file{results.length === 1 ? '' : 's'}</p>
		{/if}
	</div>

	<div class="flex-1 overflow-y-auto py-1 mt-1">
		{#if query.trim().length < 2}
			<p class="px-3 py-4 text-xs text-[var(--color-ink-muted)]">Type at least 2 characters to search.</p>
		{:else if results.length === 0}
			<p class="px-3 py-4 text-xs text-[var(--color-ink-muted)]">No results.</p>
		{:else}
			{#each results as result (result.file.fileId)}
				<div class="mb-2">
					<div class="px-3 py-1 text-xs font-semibold text-[var(--color-ink)] sticky top-0 bg-[var(--color-surface)]">
						{fileName(result.file.path)}
						<span class="ml-1 text-[var(--color-ink-muted)] font-normal">{result.matches.length}</span>
					</div>
					{#each result.matches as match (match.offset)}
						<button
							onclick={() => onReveal(result.file.fileId, match.offset, query.trim())}
							class="w-full text-left px-3 py-0.5 text-xs hover:bg-[var(--color-surface-muted)] font-mono flex items-baseline gap-2 min-w-0"
						>
							<span class="flex-shrink-0 w-7 text-right tabular-nums text-[var(--color-ink-muted)] opacity-50 select-none">{match.lineNumber}</span>
							<span class="truncate text-[var(--color-ink)]">{match.line}</span>
						</button>
					{/each}
				</div>
			{/each}
		{/if}
	</div>
</div>
