<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import BibliographyFilePicker from './BibliographyFilePicker.svelte';
	import ImportDialog from '../references/ImportDialog.svelte';
	import { formatDate } from '#lib/ts/ui/settings';
	import { editorViewStore } from '#lib/ts/store';
	import { citationMarkup, createSync, deleteSync, fetchBibliographyFiles, fetchSyncs, runSync, type CitationSync, type CitationTargetKind } from '#lib/ts/integrations/citations';
	import { fetchLibraries, fetchLibrary, matchesQuery, referenceAuthors, referenceTitle, referenceYear, type LibraryView, type ReferenceLibrary } from '#lib/ts/integrations/references';

	let { kind, itemId, latex, onchanged }: { kind: CitationTargetKind; itemId: string; latex: boolean; onchanged: () => void } = $props();

	const MAX_MATCHES = 8;
	const selectClass = 'rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none';

	let libraries = $state<ReferenceLibrary[]>([]);
	let libraryId = $state('me');
	let view = $state<LibraryView | null>(null);
	let collectionId = $state('');
	let query = $state('');
	let syncs = $state<CitationSync[]>([]);
	let files = $state<string[]>([]);
	let fileName = $state('references.bib');
	let importFile = $state('');
	let importing = $state(false);
	let busyId = $state<string | null>(null);
	let error = $state('');
	let inserted = $state('');

	let syncedFiles = $derived(new Set(syncs.map((sync) => sync.file_name)));
	let librarySyncs = $derived(syncs.filter((sync) => sync.source === 'library'));
	let replacesExisting = $derived(files.includes(fileName) && !syncedFiles.has(fileName));
	let libraryName = $derived(libraries.find((entry) => entry.id === libraryId)?.name ?? 'My references');
	let collectionName = $derived(view?.collections.find((entry) => entry.id === collectionId)?.name ?? null);
	let matches = $derived(
		(view?.items ?? []).filter((item) => (!collectionId || item.collections.includes(collectionId)) && matchesQuery(item, query)).slice(0, MAX_MATCHES)
	);

	async function loadLibrary() {
		view = await fetchLibrary(libraryId).catch(() => null);
		collectionId = '';
	}

	async function loadTarget() {
		[syncs, files] = await Promise.all([fetchSyncs(kind, itemId), fetchBibliographyFiles(kind, itemId)]);
		importFile = files.find((file) => file.toLowerCase().endsWith('.bib')) ?? '';
	}

	async function act(id: string, action: () => Promise<void>) {
		busyId = id;
		error = '';
		try {
			await action();
			onchanged();
		} catch (err) {
			error = (err as Error).message;
		}
		busyId = null;
	}

	function syncLibrary() {
		act('new', async () => {
			const created = await createSync(kind, itemId, {
				source: 'library',
				library_id: libraryId,
				library_name: libraryName,
				collection_key: collectionId || null,
				collection_name: collectionName,
				file_name: fileName
			});
			syncs = [...syncs, created];
			files = files.includes(created.file_name) ? files : [...files, created.file_name];
		});
	}

	function refresh(sync: CitationSync) {
		act(sync.id, async () => {
			const updated = await runSync(sync.id);
			syncs = syncs.map((entry) => (entry.id === updated.id ? updated : entry));
		});
	}

	function stop(sync: CitationSync) {
		act(sync.id, async () => {
			await deleteSync(sync.id);
			syncs = syncs.filter((entry) => entry.id !== sync.id);
		});
	}

	function insert(key: string) {
		const editor = $editorViewStore;
		if (!editor) return;
		editor.dispatch(editor.state.replaceSelection(citationMarkup(key, latex)));
		inserted = key;
	}

	onMount(async () => {
		libraries = await fetchLibraries().catch(() => []);
		await Promise.all([loadLibrary(), loadTarget()]);
	});
</script>

<div class="flex flex-col gap-4 text-sm">
	<div class="grid gap-3 sm:grid-cols-2">
		<label class="flex flex-col gap-1.5 text-xs">
			<span class="font-medium text-[var(--color-ink-muted)]">Library</span>
			<select bind:value={libraryId} onchange={loadLibrary} class={selectClass}>
				{#each libraries as entry (entry.id)}
					<option value={entry.id}>{entry.name}</option>
				{/each}
			</select>
		</label>
		<label class="flex flex-col gap-1.5 text-xs">
			<span class="font-medium text-[var(--color-ink-muted)]">Collection</span>
			<select bind:value={collectionId} class={selectClass}>
				<option value="">All references</option>
				{#each view?.collections ?? [] as entry (entry.id)}
					<option value={entry.id}>{entry.name}</option>
				{/each}
			</select>
		</label>
	</div>

	<section class="flex flex-col gap-2 rounded-lg border border-[var(--color-line)] p-3">
		<p class="text-xs font-medium">Cite from the library</p>
		<input bind:value={query} type="search" placeholder="Search title, author, year or key" aria-label="Search the library" class={selectClass} />
		{#if view && view.items.length === 0}
			<p class="text-xs text-[var(--color-ink-muted)]">This library is empty. Add references on the <a href="/references" class="text-[var(--color-accent)] hover:underline">References</a> page.</p>
		{/if}
		<ul class="divide-y divide-[var(--color-line)]">
			{#each matches as item (item.id)}
				<li class="flex items-center gap-2 py-1.5">
					<div class="min-w-0 flex-1">
						<p class="truncate">{referenceTitle(item)}</p>
						<p class="truncate text-xs text-[var(--color-ink-muted)]">{[referenceAuthors(item.csl), referenceYear(item.csl)].filter(Boolean).join(' · ')} · <span class="font-mono">{item.citation_key}</span></p>
					</div>
					<button onclick={() => insert(item.citation_key)} class="flex-shrink-0 rounded-md border border-[var(--color-line)] px-2.5 py-1 text-xs font-medium hover:bg-[var(--color-surface-sunken)]">Insert</button>
				</li>
			{/each}
		</ul>
		{#if inserted}
			<p class="text-xs text-[var(--color-success)]">Inserted {citationMarkup(inserted, latex)}. The entry must be in a bibliography file, for example one synced below.</p>
		{/if}
	</section>

	<section class="flex flex-col gap-3 rounded-lg border border-[var(--color-line)] p-3">
		<p class="text-xs font-medium">Sync into a bibliography file</p>
		{#each librarySyncs as sync (sync.id)}
			<div class="flex items-center gap-3">
				<Icon icon="mdi:sync" class="flex-shrink-0 text-lg text-[var(--color-ink-muted)]" />
				<div class="min-w-0 flex-1">
					<p class="truncate font-mono">{sync.file_name}</p>
					<p class="truncate text-xs text-[var(--color-ink-muted)]">
						{sync.collection_name ?? sync.library_name} · {sync.item_count} {sync.item_count === 1 ? 'entry' : 'entries'}{#if sync.last_synced_at} · Updated {formatDate(sync.last_synced_at)}{/if}
					</p>
				</div>
				<button onclick={() => refresh(sync)} disabled={busyId !== null} title="Update now" aria-label="Update now" class="rounded-md p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] disabled:opacity-50">
					<Icon icon={busyId === sync.id ? 'mdi:loading' : 'mdi:refresh'} class={busyId === sync.id ? 'animate-spin' : ''} />
				</button>
				<button onclick={() => stop(sync)} disabled={busyId !== null} title="Stop syncing" aria-label="Stop syncing" class="rounded-md p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-danger)] disabled:opacity-50">
					<Icon icon="mdi:link-variant-off" />
				</button>
			</div>
		{/each}
		<BibliographyFilePicker files={files.filter((file) => !syncedFiles.has(file))} bind:value={fileName} defaultName="references.bib" label="Save to" preferExisting={false} />
		{#if replacesExisting}
			<p class="text-xs text-amber-600 dark:text-amber-400">Everything in {fileName} will be replaced by the library's entries.</p>
		{/if}
		<p class="text-xs text-[var(--color-ink-muted)]">The file updates by itself whenever the library or collection changes.</p>
		<div class="flex justify-end">
			<button onclick={syncLibrary} disabled={busyId !== null || !fileName || syncedFiles.has(fileName)} class="flex items-center gap-1.5 rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-xs font-semibold text-white hover:opacity-90 disabled:opacity-60">
				<Icon icon={busyId === 'new' ? 'mdi:loading' : 'mdi:sync'} class={busyId === 'new' ? 'animate-spin' : ''} /> Sync to {fileName}
			</button>
		</div>
	</section>

	{#if view?.can_edit && files.some((file) => file.toLowerCase().endsWith('.bib') && !syncedFiles.has(file))}
		<section class="flex flex-wrap items-center gap-2 rounded-lg border border-[var(--color-line)] p-3">
			<p class="w-full text-xs font-medium">Add a bibliography file's entries to the library</p>
			<select bind:value={importFile} aria-label="Bibliography file" class="{selectClass} flex-1">
				{#each files.filter((file) => file.toLowerCase().endsWith('.bib') && !syncedFiles.has(file)) as file (file)}
					<option value={file}>{file}</option>
				{/each}
			</select>
			<button onclick={() => (importing = true)} disabled={!importFile} class="rounded-md border border-[var(--color-line)] px-3 py-2 text-xs font-medium hover:bg-[var(--color-surface-sunken)]">Review and add</button>
		</section>
	{/if}

	{#if error}
		<p class="text-xs text-[var(--color-danger)]" role="alert">{error}</p>
	{/if}
</div>

{#if importing}
	<ImportDialog
		library={libraryId}
		collections={view?.collections ?? []}
		initialSource={{ source: 'bibliography', kind, item_id: itemId, file_name: importFile }}
		onImported={loadLibrary}
		onclose={() => (importing = false)}
	/>
{/if}
