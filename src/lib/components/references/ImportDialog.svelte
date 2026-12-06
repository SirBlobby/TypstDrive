<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import ImportReview from './ImportReview.svelte';
	import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
	import { collectionLabels, fetchZoteroCollections, fetchZoteroLibraries, fetchZoteroStatus, type ZoteroCollection, type ZoteroLibrary } from '#lib/ts/integrations/citations';
	import { applyImport, previewImport, type ImportDiff, type ImportSource, type ReferenceCollection } from '#lib/ts/integrations/references';

	type Source = 'file' | 'zotero';

	let { library, collections, initialSource = null, onImported, onclose }: {
		library: string;
		collections: ReferenceCollection[];
		initialSource?: ImportSource | null;
		onImported: () => void;
		onclose: () => void;
	} = $props();

	const fieldClass = `${inputClass} sm:max-w-none`;

	let source = $state<Source>('file');
	let diff = $state<ImportDiff | null>(null);
	let busy = $state(false);
	let error = $state('');
	let summary = $state('');
	let zoteroConnected = $state<boolean | null>(null);
	let zoteroLibraries = $state<ZoteroLibrary[]>([]);
	let zoteroCollections = $state<ZoteroCollection[]>([]);
	let zoteroLibrary = $state('');
	let zoteroCollection = $state('');
	let targetCollection = $state('');
	let selectedNew = $state(new Set<number>());
	let selectedChanged = $state(new Set<number>());
	let selectedRemoved = $state(new Set<string>());

	let chosenCount = $derived(selectedNew.size + selectedChanged.size + selectedRemoved.size);

	async function preview(request: ImportSource) {
		busy = true;
		error = '';
		try {
			const result = await previewImport(library, request);
			selectedNew = new Set(result.entries.flatMap((entry, index) => (entry.status === 'new' ? [index] : [])));
			selectedChanged = new Set(result.entries.flatMap((entry, index) => (entry.status === 'changed' ? [index] : [])));
			selectedRemoved = new Set();
			diff = result;
		} catch (err) {
			error = (err as Error).message;
		}
		busy = false;
	}

	async function chooseFile(event: Event) {
		const file = (event.currentTarget as HTMLInputElement).files?.[0];
		if (file) await preview({ source: 'file', file_name: file.name, text: await file.text() });
	}

	async function loadZotero() {
		try {
			const status = await fetchZoteroStatus();
			zoteroConnected = status.connected;
			if (!status.connected) return;
			zoteroLibraries = await fetchZoteroLibraries();
			zoteroLibrary = zoteroLibraries[0]?.id ?? '';
		} catch (err) {
			error = (err as Error).message;
			zoteroConnected = false;
		}
	}

	$effect(() => {
		const chosen = zoteroLibrary;
		zoteroCollection = '';
		zoteroCollections = [];
		if (chosen) fetchZoteroCollections(chosen).then((list) => (zoteroCollections = list)).catch(() => {});
	});

	async function apply() {
		if (!diff) return;
		busy = true;
		error = '';
		try {
			const entries = diff.entries;
			const result = await applyImport(library, {
				add: [...selectedNew].map((index) => entries[index].incoming),
				update: [...selectedChanged].map((index) => ({ item_id: entries[index].item_id!, incoming: entries[index].incoming })),
				remove: [...selectedRemoved],
				collection_id: targetCollection || null
			});
			summary = `Added ${result.added}, updated ${result.updated} and removed ${result.removed} ${result.added + result.updated + result.removed === 1 ? 'reference' : 'references'}.`;
			onImported();
		} catch (err) {
			error = (err as Error).message;
		}
		busy = false;
	}

	onMount(() => {
		if (initialSource) preview(initialSource);
	});
</script>

<Modal title="Import references" icon="mdi:tray-arrow-down" width="max-w-2xl" description={diff ? 'Choose what to bring into your library. Nothing changes until you import.' : undefined} {onclose}>
	{#if summary}
		<p class="flex items-center gap-2 text-sm text-[var(--color-success)]" role="status"><Icon icon="mdi:check-circle" /> {summary}</p>
	{:else if diff}
		<ImportReview {diff} bind:selectedNew bind:selectedChanged bind:selectedRemoved />
		{#if collections.length}
			<label class="mt-3 flex items-center gap-2 text-sm">
				<span class="text-[var(--color-ink-muted)]">Also put them in</span>
				<select bind:value={targetCollection} class="{inputClass} !w-auto">
					<option value="">No collection</option>
					{#each collections as collection (collection.id)}
						<option value={collection.id}>{collection.name}</option>
					{/each}
				</select>
			</label>
		{/if}
	{:else if busy}
		<p class="flex items-center gap-2 py-6 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Comparing with your library...</p>
	{:else}
		<div class="mb-4 flex gap-1 rounded-md bg-[var(--color-surface-sunken)] p-1" role="tablist">
			{#each [{ id: 'file', label: 'File' }, { id: 'zotero', label: 'Zotero' }] as tab (tab.id)}
				<button
					role="tab"
					aria-selected={source === tab.id}
					onclick={() => { source = tab.id as Source; if (tab.id === 'zotero' && zoteroConnected === null) loadZotero(); }}
					class="flex-1 rounded px-3 py-1.5 text-xs font-medium {source === tab.id ? 'bg-[var(--color-surface)] text-[var(--color-ink)] shadow-sm' : 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
				>{tab.label}</button>
			{/each}
		</div>
		{#if source === 'file'}
			<label class="flex cursor-pointer flex-col items-center gap-2 rounded-md border-2 border-dashed border-[var(--color-line)] px-4 py-8 text-center text-sm hover:bg-[var(--color-surface-sunken)]">
				<Icon icon="mdi:file-upload-outline" class="text-3xl text-[var(--color-ink-muted)]" />
				<span class="font-medium text-[var(--color-ink)]">Choose a BibTeX, RIS or CSL JSON file</span>
				<span class="text-xs text-[var(--color-ink-muted)]">Exported from Mendeley, EndNote, JabRef, Papers or any other reference manager. You see the differences before anything is added.</span>
				<input type="file" accept=".bib,.bibtex,.ris,.json,.txt" class="hidden" onchange={chooseFile} />
			</label>
		{:else if zoteroConnected === null}
			<p class="text-sm text-[var(--color-ink-muted)]">Checking your Zotero connection...</p>
		{:else if !zoteroConnected}
			<p class="text-sm text-[var(--color-ink-muted)]">Connect Zotero first in <a href="/settings?section=citations" class="text-[var(--color-accent)] hover:underline">Settings, Citations</a>. A read-only key is enough; Typserif never changes your Zotero library.</p>
		{:else}
			<div class="grid gap-3 text-sm sm:grid-cols-2">
				<label class="flex flex-col gap-1">
					<span class="text-xs font-medium text-[var(--color-ink-muted)]">Zotero library</span>
					<select bind:value={zoteroLibrary} class={fieldClass}>
						{#each zoteroLibraries as zotero (zotero.id)}
							<option value={zotero.id}>{zotero.name}</option>
						{/each}
					</select>
				</label>
				<label class="flex flex-col gap-1">
					<span class="text-xs font-medium text-[var(--color-ink-muted)]">Collection</span>
					<select bind:value={zoteroCollection} class={fieldClass}>
						<option value="">Whole library</option>
						{#each collectionLabels(zoteroCollections) as collection (collection.key)}
							<option value={collection.key}>{collection.label}</option>
						{/each}
					</select>
				</label>
			</div>
			<p class="mt-2 text-xs text-[var(--color-ink-muted)]">Comparing a whole library also lists references that were deleted in Zotero.</p>
		{/if}
	{/if}

	{#if error}
		<p class="mt-3 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
	{/if}

	{#snippet footer()}
		<button onclick={onclose} class={secondaryButtonClass}>{summary ? 'Close' : 'Cancel'}</button>
		{#if diff && !summary}
			<button onclick={apply} disabled={busy || chosenCount === 0} class={primaryButtonClass}>{busy ? 'Importing...' : `Import ${chosenCount} ${chosenCount === 1 ? 'change' : 'changes'}`}</button>
		{:else if !diff && source === 'zotero' && zoteroConnected}
			<button onclick={() => preview({ source: 'zotero', library_id: zoteroLibrary, collection_key: zoteroCollection || null })} disabled={busy || !zoteroLibrary} class={primaryButtonClass}>Compare</button>
		{/if}
	{/snippet}
</Modal>
