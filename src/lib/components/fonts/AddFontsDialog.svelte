<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
	import { importGoogleFamily, searchGoogleFonts, uploadFonts, type AddedFonts, type GoogleFamily } from '#lib/ts/integrations/font-library';

	type Tab = 'upload' | 'google';

	let { library, googleEnabled, onAdded, onclose }: {
		library: string;
		googleEnabled: boolean;
		onAdded: () => void;
		onclose: () => void;
	} = $props();

	const ACCEPTED = '.ttf,.otf,.ttc,.otc,.zip';
	const SEARCH_DELAY_MS = 250;

	let activeTab = $state<Tab>('upload');
	let chosenFiles = $state<File[]>([]);
	let dragging = $state(false);
	let busy = $state(false);
	let error = $state('');
	let result = $state<AddedFonts | null>(null);
	let query = $state('');
	let searchResults = $state<GoogleFamily[]>([]);
	let searching = $state(false);
	let addingFamily = $state('');
	let addedGoogleFamilies = $state<string[]>([]);
	let fileInput: HTMLInputElement | undefined = $state();

	$effect(() => {
		const search = query.trim();
		if (activeTab !== 'google' || !search) {
			searchResults = [];
			return;
		}
		const timer = setTimeout(async () => {
			searching = true;
			error = '';
			try {
				searchResults = await searchGoogleFonts(search);
			} catch (err) {
				error = (err as Error).message;
			}
			searching = false;
		}, SEARCH_DELAY_MS);
		return () => clearTimeout(timer);
	});

	function addChosen(files: FileList | null) {
		if (!files) return;
		const known = new Set(chosenFiles.map((file) => `${file.name}:${file.size}`));
		chosenFiles = [...chosenFiles, ...[...files].filter((file) => !known.has(`${file.name}:${file.size}`))];
		result = null;
	}

	function drop(event: DragEvent) {
		event.preventDefault();
		dragging = false;
		addChosen(event.dataTransfer?.files ?? null);
	}

	async function upload() {
		if (!chosenFiles.length) return;
		busy = true;
		error = '';
		try {
			result = await uploadFonts(library, chosenFiles);
			chosenFiles = [];
			onAdded();
		} catch (err) {
			error = (err as Error).message;
		}
		busy = false;
	}

	async function addGoogle(family: string) {
		addingFamily = family;
		error = '';
		try {
			await importGoogleFamily(library, family);
			addedGoogleFamilies = [...addedGoogleFamilies, family];
			onAdded();
		} catch (err) {
			error = (err as Error).message;
		}
		addingFamily = '';
	}

	function tabClass(tab: Tab) {
		return activeTab === tab
			? 'border-[var(--color-accent)] text-[var(--color-ink)]'
			: 'border-transparent text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]';
	}
</script>

<Modal title="Add fonts" icon="mdi:format-font" width="max-w-xl" {onclose}>
	<div class="mb-4 flex gap-4 border-b border-[var(--color-line)]" role="tablist">
		<button role="tab" aria-selected={activeTab === 'upload'} onclick={() => (activeTab = 'upload')} class="-mb-px border-b-2 px-1 pb-2 text-sm font-medium {tabClass('upload')}">Upload</button>
		{#if googleEnabled}
			<button role="tab" aria-selected={activeTab === 'google'} onclick={() => (activeTab = 'google')} class="-mb-px border-b-2 px-1 pb-2 text-sm font-medium {tabClass('google')}">Google Fonts</button>
		{/if}
	</div>

	{#if activeTab === 'upload'}
		<button
			type="button"
			onclick={() => fileInput?.click()}
			ondragover={(event) => { event.preventDefault(); dragging = true; }}
			ondragleave={() => (dragging = false)}
			ondrop={drop}
			class="flex w-full flex-col items-center gap-2 rounded-md border-2 border-dashed px-4 py-8 text-center text-sm transition-colors {dragging ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)]' : 'border-[var(--color-line)] hover:bg-[var(--color-surface-sunken)]'}"
		>
			<Icon icon="mdi:tray-arrow-up" class="text-3xl text-[var(--color-ink-muted)]" />
			<span class="font-medium text-[var(--color-ink)]">Drop font files or a ZIP here, or click to choose</span>
			<span class="text-xs text-[var(--color-ink-muted)]">TTF, OTF, TTC or OTC. Add every style of a family at once: files are grouped by family automatically.</span>
		</button>
		<input bind:this={fileInput} type="file" multiple accept={ACCEPTED} class="hidden" onchange={(event) => addChosen((event.currentTarget as HTMLInputElement).files)} />

		{#if chosenFiles.length}
			<ul class="mt-3 max-h-40 overflow-y-auto rounded-md border border-[var(--color-line)] text-sm">
				{#each chosenFiles as file (file.name + file.size)}
					<li class="flex items-center gap-2 border-b border-[var(--color-line)] px-3 py-1.5 last:border-b-0">
						<Icon icon={file.name.toLowerCase().endsWith('.zip') ? 'mdi:folder-zip-outline' : 'mdi:format-font'} class="flex-shrink-0 text-[var(--color-ink-muted)]" />
						<span class="min-w-0 flex-1 truncate">{file.name}</span>
						<button onclick={() => (chosenFiles = chosenFiles.filter((chosen) => chosen !== file))} aria-label="Remove {file.name}" class="rounded p-0.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
							<Icon icon="mdi:close" />
						</button>
					</li>
				{/each}
			</ul>
		{/if}

		{#if result}
			<div class="mt-3 rounded-md bg-[var(--color-surface-sunken)] px-3 py-2 text-sm" role="status">
				<p>Added {result.families.join(', ')}.</p>
				{#each result.skipped as skipped (skipped.name)}
					<p class="mt-1 text-xs text-[var(--color-ink-muted)]">Skipped {skipped.name}: {skipped.reason}</p>
				{/each}
			</div>
		{/if}
	{:else}
		<input bind:value={query} type="search" placeholder="Search Google Fonts, such as Roboto or Lora" aria-label="Search Google Fonts" class="{inputClass} sm:max-w-none" />
		<div class="mt-3 max-h-80 overflow-y-auto">
			{#if searching}
				<p class="py-4 text-center text-sm text-[var(--color-ink-muted)]">Searching...</p>
			{:else if query.trim() && !searchResults.length}
				<p class="py-4 text-center text-sm text-[var(--color-ink-muted)]">No families found.</p>
			{/if}
			{#each searchResults as family (family.family)}
				{@const added = addedGoogleFamilies.includes(family.family)}
				<div class="flex items-center gap-3 border-b border-[var(--color-line)] py-2 last:border-b-0">
					<div class="min-w-0 flex-1">
						<p class="truncate text-sm font-medium text-[var(--color-ink)]">{family.family}</p>
						<p class="text-xs text-[var(--color-ink-muted)]">{family.category} · {family.styles.length} {family.styles.length === 1 ? 'style' : 'styles'}</p>
					</div>
					<button onclick={() => addGoogle(family.family)} disabled={added || !!addingFamily} class="{secondaryButtonClass} !px-3 !py-1 text-xs">
						{added ? 'Added' : addingFamily === family.family ? 'Adding...' : 'Add'}
					</button>
				</div>
			{/each}
		</div>
		<p class="mt-3 text-xs text-[var(--color-ink-muted)]">The server downloads every weight and italic of the family as TTF files.</p>
	{/if}

	{#if error}
		<p class="mt-3 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
	{/if}

	{#snippet footer()}
		<button onclick={onclose} class={secondaryButtonClass}>Close</button>
		{#if activeTab === 'upload'}
			<button onclick={upload} disabled={busy || !chosenFiles.length} class={primaryButtonClass}>
				{busy ? 'Adding...' : chosenFiles.length ? `Add ${chosenFiles.length} ${chosenFiles.length === 1 ? 'file' : 'files'}` : 'Add files'}
			</button>
		{/if}
	{/snippet}
</Modal>
