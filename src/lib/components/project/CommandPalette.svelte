<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ProjectFile } from '#lib/ts/drive/project-tree';
	import { fuzzyMatch } from '#lib/ts/editor/slash/fuzzy-match';
	import { closePalette } from '#lib/ts/editor/palette';
	import { shortcutText } from '#lib/ts/editor/keybinds/key-format';

	let { files, openTabs, onSelectFile }: {
		files: ProjectFile[];
		openTabs: string[];
		onSelectFile: (file: ProjectFile) => void;
	} = $props();

	let query = $state('');
	let selectedIndex = $state(0);

	let items = $derived.by((): ProjectFile[] => {
		const textFiles = files.filter((f) => f.kind === 'text');
		const q = query.trim();
		if (!q) {
			const tabSet = new Set(openTabs);
			const recent = openTabs.map((id) => textFiles.find((f) => f.id === id)).filter((f): f is ProjectFile => !!f);
			const rest = textFiles.filter((f) => !tabSet.has(f.id));
			return [...recent, ...rest];
		}
		return textFiles
			.map((file) => ({ file, match: fuzzyMatch(q, file.path) }))
			.filter((r): r is { file: ProjectFile; match: NonNullable<ReturnType<typeof fuzzyMatch>> } => r.match !== null)
			.sort((a, b) => b.match.score - a.match.score)
			.map(({ file }) => file);
	});

	$effect(() => {
		void items;
		selectedIndex = 0;
	});

	function handleKey(event: KeyboardEvent) {
		event.stopPropagation();
		if (event.key === 'Escape') { closePalette(); return; }
		if (event.key === 'ArrowDown') { event.preventDefault(); selectedIndex = Math.min(selectedIndex + 1, items.length - 1); }
		if (event.key === 'ArrowUp') { event.preventDefault(); selectedIndex = Math.max(selectedIndex - 1, 0); }
		if (event.key === 'Enter') { event.preventDefault(); if (items[selectedIndex]) { onSelectFile(items[selectedIndex]); closePalette(); } }
	}

	function openModal(dialog: HTMLDialogElement) {
		dialog.showModal();
		return { destroy: () => dialog.close() };
	}

	function fileName(path: string) {
		return path.split('/').pop() ?? path;
	}

	function fileFolder(path: string) {
		const slash = path.lastIndexOf('/');
		return slash === -1 ? '' : path.slice(0, slash);
	}
</script>

<dialog
	use:openModal
	class="fixed inset-0 m-0 flex h-screen max-h-none w-screen max-w-none items-start justify-center border-0 p-0 pt-[15vh] bg-black/40"
	aria-label="Go to file"
	oncancel={(event) => { event.preventDefault(); closePalette(); }}
	onmousedown={(e) => { if (e.target === e.currentTarget) closePalette(); }}
>
	<div class="w-full max-w-lg rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] shadow-2xl overflow-hidden">
		<div class="flex items-center gap-2 px-3 border-b border-[var(--color-line)]">
			<Icon icon="mdi:magnify" class="text-lg text-[var(--color-ink-muted)] flex-shrink-0" />
			<input
				bind:value={query}
				onkeydown={handleKey}
				type="text"
				placeholder="Go to file…"
				class="flex-1 py-3 bg-transparent text-sm text-[var(--color-ink)] placeholder:text-[var(--color-ink-muted)] focus:outline-none"
			/>
		</div>

		<ul class="max-h-80 overflow-y-auto py-1" role="listbox">
			{#if items.length === 0}
				<li class="px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">No results.</li>
			{/if}
			{#each items as file, i (file.id)}
				{@const active = i === selectedIndex}
				<li role="option" aria-selected={active}>
					<button
						class="w-full flex items-center gap-3 px-3 py-2 text-sm text-left {active ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-muted)]'}"
						onmouseenter={() => (selectedIndex = i)}
						onclick={() => { onSelectFile(file); closePalette(); }}
					>
						<Icon icon="mdi:file-document-outline" class="text-base flex-shrink-0 text-[var(--color-ink-muted)]" />
						<span class="flex-1 min-w-0">
							<span class="block truncate">{fileName(file.path)}</span>
							{#if fileFolder(file.path)}
								<span class="text-xs text-[var(--color-ink-muted)] truncate">{fileFolder(file.path)}</span>
							{/if}
						</span>
					</button>
				</li>
			{/each}
		</ul>

		<div class="px-3 py-1.5 border-t border-[var(--color-line)] flex gap-4 text-xs text-[var(--color-ink-muted)]">
			<span><kbd class="font-mono">↑↓</kbd> navigate</span>
			<span><kbd class="font-mono">↵</kbd> open</span>
			<span><kbd class="font-mono">Esc</kbd> close</span>
			<span class="ml-auto opacity-60">{shortcutText('Mod-Shift-p')} for commands</span>
		</div>
	</div>
</dialog>
