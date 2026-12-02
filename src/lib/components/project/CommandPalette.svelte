<script lang="ts">
	import { tick } from 'svelte';
	import { get } from 'svelte/store';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ProjectFile } from '#lib/ts/drive/project-tree';
	import { previewKindFor } from '#lib/ts/drive/file-preview';
	import { closePalette } from '#lib/ts/editor/palette';
	import { paletteItems, type PaletteItem } from '#lib/ts/editor/palette-items';
	import type { SlashConfig } from '#lib/ts/editor/slash/slash-session';
	import { pageActionsStore } from '#lib/ts/editor/slash/page-actions';
	import { editorViewStore } from '#lib/ts/store';

	let { files, openTabs, commandConfig, onSelectFile }: {
		files: ProjectFile[];
		openTabs: string[];
		commandConfig: SlashConfig | null;
		onSelectFile: (file: ProjectFile) => void;
	} = $props();

	let query = $state('');
	let selectedIndex = $state(0);

	let commandMode = $derived(query.trim().startsWith('/'));
	let items = $derived.by(() => {
		void $pageActionsStore;
		return paletteItems(files, openTabs, commandConfig, query);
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
		if (event.key === 'Enter') { event.preventDefault(); if (items[selectedIndex]) selectItem(items[selectedIndex]); }
	}

	async function selectItem(item: PaletteItem) {
		if (item.kind === 'file') {
			onSelectFile(item.file);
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

	function startsGroup(index: number) {
		const item = items[index];
		const previous = items[index - 1];
		return query.trim() === '/' && item.kind === 'command' &&
			(previous?.kind !== 'command' || previous.command.group !== item.command.group);
	}
</script>

<dialog
	use:openModal
	class="fixed inset-0 m-0 flex h-dvh max-h-none w-screen max-w-none items-start justify-center border-0 bg-transparent px-3 pb-4 pt-4 sm:pt-8"
	aria-label={commandMode ? 'Commands' : 'Go to file'}
	oncancel={(event) => { event.preventDefault(); closePalette(); }}
	onmousedown={(e) => { if (e.target === e.currentTarget) closePalette(); }}
>
	<div class="flex max-h-full w-full max-w-lg flex-col rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] shadow-2xl overflow-hidden">
		<div class="flex shrink-0 items-center gap-2 px-3 border-b border-[var(--color-line)]">
			<Icon icon="mdi:magnify" class="text-lg text-[var(--color-ink-muted)] flex-shrink-0" />
			<input
				bind:value={query}
				onkeydown={handleKey}
				type="text"
				placeholder="Go to file or type / for commands…"
				class="min-w-0 flex-1 py-3 bg-transparent text-sm text-[var(--color-ink)] placeholder:text-[var(--color-ink-muted)] focus:outline-none"
			/>
		</div>

		<ul class="max-h-96 min-h-0 overflow-y-auto py-1" role="listbox">
			{#if items.length === 0}
				<li class="px-4 py-3 text-center text-sm text-[var(--color-ink-muted)]">No results.</li>
			{/if}
			{#each items as item, i (item.kind + item.id)}
				{@const active = i === selectedIndex}
				{@const detail = item.kind === 'command' ? item.command.description : fileFolder(item.file.path)}
				{#if item.kind === 'command' && startsGroup(i)}
					<li class="px-3 py-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]" role="presentation">{item.command.group}</li>
				{/if}
				<li role="option" aria-selected={active}>
					<button
						class="w-full flex items-center gap-2 px-3 py-1.5 text-[13px] leading-4 text-left {active ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink)] hover:bg-[var(--color-surface-muted)]'}"
						title={item.kind === 'command' ? `${item.command.label}: ${detail}` : item.file.path}
						onmouseenter={() => (selectedIndex = i)}
						onmousedown={(event) => event.preventDefault()}
						onclick={() => selectItem(item)}
					>
						<Icon icon={item.kind === 'command' ? item.command.icon : fileIcon(item.file)} class="text-sm flex-shrink-0 text-[var(--color-ink-muted)]" />
						<span class="flex flex-1 min-w-0 items-baseline gap-2">
							<span class="truncate {detail ? 'max-w-[65%] shrink-0' : 'flex-1'}">{item.kind === 'command' ? item.command.label : fileName(item.file.path)}</span>
							{#if detail}
								<span class="min-w-0 flex-1 text-xs text-[var(--color-ink-muted)] truncate">{detail}</span>
							{/if}
						</span>
					</button>
				</li>
			{/each}
		</ul>

		<div class="px-3 py-1.5 border-t border-[var(--color-line)] flex shrink-0 flex-wrap gap-x-4 gap-y-1 text-xs text-[var(--color-ink-muted)]">
			<span><kbd class="font-mono">↑↓</kbd> navigate</span>
			<span><kbd class="font-mono">↵</kbd> {commandMode ? 'run' : 'open'}</span>
			<span><kbd class="font-mono">Esc</kbd> close</span>
			<span class="ml-auto opacity-60">Type / for commands</span>
		</div>
	</div>
</dialog>

<style>
	dialog::backdrop {
		background: transparent;
		backdrop-filter: none;
	}
</style>
