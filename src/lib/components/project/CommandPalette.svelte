<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ProjectFile } from '#lib/ts/drive/project-tree';
	import { fuzzyMatch } from '#lib/ts/editor/slash/fuzzy-match';
	import { closePalette, paletteModeStore, type PaletteMode } from '#lib/ts/editor/palette';
	import { insertDialogStore } from '#lib/ts/editor/insert-dialog';

	let { files, openTabs, onSelectFile }: {
		files: ProjectFile[];
		openTabs: string[];
		onSelectFile: (file: ProjectFile) => void;
	} = $props();

	let input: HTMLInputElement;
	let query = $state('');
	let selectedIndex = $state(0);

	type Command = { label: string; icon: string; run: () => void };

	const commands: Command[] = [
		{ label: 'Insert symbol', icon: 'mdi:omega', run: () => { insertDialogStore.set('symbol'); closePalette(); } },
		{ label: 'Insert emoji', icon: 'mdi:emoticon-happy-outline', run: () => { insertDialogStore.set('emoji'); closePalette(); } },
		{ label: 'Insert image', icon: 'mdi:image-outline', run: () => { insertDialogStore.set('image'); closePalette(); } },
		{ label: 'Insert table', icon: 'mdi:table', run: () => { insertDialogStore.set('table'); closePalette(); } },
	];

	type Item = { kind: 'file'; file: ProjectFile } | { kind: 'command'; command: Command };

	let mode = $derived<PaletteMode>(query.startsWith('>') ? 'commands' : 'files');

	let items = $derived.by((): Item[] => {
		if (mode === 'commands') {
			const q = query.slice(1).trim().toLowerCase();
			const matched = q
				? commands.filter((c) => fuzzyMatch(q, c.label))
				: commands;
			return matched.map((command) => ({ kind: 'command' as const, command }));
		}

		const textFiles = files.filter((f) => f.kind === 'text');
		const q = query.trim();
		if (!q) {
			// recent first: open tabs, then the rest
			const tabSet = new Set(openTabs);
			const recent = openTabs.map((id) => textFiles.find((f) => f.id === id)).filter((f): f is ProjectFile => !!f);
			const rest = textFiles.filter((f) => !tabSet.has(f.id));
			return [...recent, ...rest].map((file) => ({ kind: 'file' as const, file }));
		}
		return textFiles
			.map((file) => ({ file, match: fuzzyMatch(q, file.path) }))
			.filter((r): r is { file: ProjectFile; match: NonNullable<ReturnType<typeof fuzzyMatch>> } => r.match !== null)
			.sort((a, b) => b.match.score - a.match.score)
			.map(({ file }) => ({ kind: 'file' as const, file }));
	});

	$effect(() => {
		void items;
		selectedIndex = 0;
	});

	function select(item: Item) {
		if (item.kind === 'file') {
			onSelectFile(item.file);
			closePalette();
		} else {
			item.command.run();
		}
	}

	function handleKey(event: KeyboardEvent) {
		if (event.key === 'Escape') { closePalette(); return; }
		if (event.key === 'ArrowDown') { event.preventDefault(); selectedIndex = Math.min(selectedIndex + 1, items.length - 1); }
		if (event.key === 'ArrowUp') { event.preventDefault(); selectedIndex = Math.max(selectedIndex - 1, 0); }
		if (event.key === 'Enter') { event.preventDefault(); if (items[selectedIndex]) select(items[selectedIndex]); }
	}

	onMount(() => input?.focus());

	function fileName(path: string) {
		return path.split('/').pop() ?? path;
	}

	function fileFolder(path: string) {
		const slash = path.lastIndexOf('/');
		return slash === -1 ? '' : path.slice(0, slash);
	}
</script>

<div
	class="fixed inset-0 z-50 flex items-start justify-center pt-[15vh] bg-black/40"
	role="presentation"
	onmousedown={(e) => { if (e.target === e.currentTarget) closePalette(); }}
>
	<div class="w-full max-w-lg rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] shadow-2xl overflow-hidden">
		<div class="flex items-center gap-2 px-3 border-b border-[var(--color-line)]">
			<Icon icon={mode === 'commands' ? 'mdi:chevron-right' : 'mdi:magnify'} class="text-lg text-[var(--color-ink-muted)] flex-shrink-0" />
			<input
				bind:this={input}
				bind:value={query}
				onkeydown={handleKey}
				type="text"
				placeholder={mode === 'commands' ? 'Type a command…' : 'Go to file… (> for commands)'}
				class="flex-1 py-3 bg-transparent text-sm text-[var(--color-ink)] placeholder:text-[var(--color-ink-muted)] focus:outline-none"
			/>
		</div>

		<ul class="max-h-80 overflow-y-auto py-1" role="listbox">
			{#if items.length === 0}
				<li class="px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">No results.</li>
			{/if}
			{#each items as item, i (i)}
				{@const active = i === selectedIndex}
				<li role="option" aria-selected={active}>
					<button
						class="w-full flex items-center gap-3 px-3 py-2 text-sm text-left {active ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-muted)]'}"
						onmouseenter={() => (selectedIndex = i)}
						onclick={() => select(item)}
					>
						{#if item.kind === 'file'}
							<Icon icon="mdi:file-document-outline" class="text-base flex-shrink-0 text-[var(--color-ink-muted)]" />
							<span class="flex-1 min-w-0">
								<span class="block truncate">{fileName(item.file.path)}</span>
								{#if fileFolder(item.file.path)}
									<span class="text-xs text-[var(--color-ink-muted)] truncate">{fileFolder(item.file.path)}</span>
								{/if}
							</span>
						{:else}
							<Icon icon={item.command.icon} class="text-base flex-shrink-0 text-[var(--color-ink-muted)]" />
							<span class="flex-1 truncate">{item.command.label}</span>
						{/if}
					</button>
				</li>
			{/each}
		</ul>

		<div class="px-3 py-1.5 border-t border-[var(--color-line)] flex gap-4 text-xs text-[var(--color-ink-muted)]">
			<span><kbd class="font-mono">↑↓</kbd> navigate</span>
			<span><kbd class="font-mono">↵</kbd> open</span>
			<span><kbd class="font-mono">Esc</kbd> close</span>
			<span class="ml-auto"><kbd class="font-mono">&gt;</kbd> commands</span>
		</div>
	</div>
</div>
