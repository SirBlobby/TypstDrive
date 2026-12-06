<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import ConfirmModal from '#lib/components/ConfirmModal.svelte';
	import AddFontsDialog from './AddFontsDialog.svelte';
	import { formatBytes, primaryButtonClass } from '#lib/ts/ui/settings';
	import {
		fetchFontLibrary,
		fetchFontPolicy,
		loadFontPreview,
		removeFontFamily,
		removeFontFile,
		styleLabel,
		type FontFamily,
		type FontFile
	} from '#lib/ts/integrations/font-library';

	let { library, emptyText }: {
		library: string;
		emptyText: string;
	} = $props();

	let families = $state<FontFamily[]>([]);
	let canEdit = $state(false);
	let googleEnabled = $state(false);
	let loaded = $state(false);
	let error = $state('');
	let showAdd = $state(false);
	let pendingRemoval = $state<FontFamily | null>(null);
	let previews = $state<Record<string, string>>({});

	function previewFile(family: FontFamily): FontFile | undefined {
		return family.files.find((file) => file.style === 'normal' && file.weight === 400) ?? family.files.find((file) => file.style === 'normal') ?? family.files[0];
	}

	function familySize(family: FontFamily) {
		return formatBytes(family.files.reduce((total, file) => total + file.size_bytes, 0));
	}

	async function loadPreviews() {
		for (const family of families) {
			const file = previewFile(family);
			if (!file || previews[family.id]) continue;
			const name = await loadFontPreview(file.id);
			if (name) previews = { ...previews, [family.id]: name };
		}
	}

	async function load() {
		error = '';
		try {
			const view = await fetchFontLibrary(library);
			families = view.families;
			canEdit = view.can_edit;
			loadPreviews();
		} catch (err) {
			error = (err as Error).message;
		}
		loaded = true;
	}

	async function removeFamily(family: FontFamily) {
		pendingRemoval = null;
		try {
			await removeFontFamily(library, family.id);
			await load();
		} catch (err) {
			error = (err as Error).message;
		}
	}

	async function removeStyle(file: FontFile) {
		try {
			await removeFontFile(library, file.id);
			await load();
		} catch (err) {
			error = (err as Error).message;
		}
	}

	onMount(async () => {
		await load();
		googleEnabled = await fetchFontPolicy().then((policy) => policy.google_enabled).catch(() => false);
	});
</script>

<div class="space-y-3">
	{#if canEdit}
		<div class="flex justify-end">
			<button onclick={() => (showAdd = true)} class={primaryButtonClass}>
				<Icon icon="mdi:plus" /> Add fonts
			</button>
		</div>
	{/if}

	{#if error}
		<p class="text-sm text-[var(--color-danger)]" role="alert">{error}</p>
	{/if}

	{#if loaded && !families.length && !error}
		<p class="rounded-md border border-dashed border-[var(--color-line)] px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">{emptyText}</p>
	{/if}

	{#each families as family (family.id)}
		<div class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-3">
			<div class="flex items-start gap-3">
				<div class="min-w-0 flex-1">
					<p class="truncate text-lg text-[var(--color-ink)]" style={previews[family.id] ? `font-family: '${previews[family.id]}'` : ''}>{family.family}</p>
					<p class="text-xs text-[var(--color-ink-muted)]">
						{family.files.length} {family.files.length === 1 ? 'style' : 'styles'} · {familySize(family)}{family.source === 'google' ? ' · Google Fonts' : ''}
					</p>
					{#if family.files.some((file) => file.missing)}
						<p class="mt-1 text-xs text-[var(--color-danger)]">Some files of this family are missing from storage. Add the family again to replace them.</p>
					{/if}
				</div>
				{#if canEdit}
					<button onclick={() => (pendingRemoval = family)} title="Remove {family.family}" aria-label="Remove {family.family}" class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-danger)]">
						<Icon icon="mdi:trash-can-outline" />
					</button>
				{/if}
			</div>
			<div class="mt-2 flex flex-wrap gap-1.5">
				{#each family.files as file (file.id)}
					<span class="inline-flex items-center gap-1 rounded-full px-2.5 py-0.5 text-xs {file.missing ? 'bg-[color-mix(in_srgb,var(--color-danger)_15%,transparent)] text-[var(--color-danger)] line-through' : 'bg-[var(--color-surface-sunken)] text-[var(--color-ink)]'}" title={file.missing ? `${file.file_name} is missing from storage` : file.file_name}>
						{styleLabel(file)}
						{#if canEdit && family.files.length > 1}
							<button onclick={() => removeStyle(file)} aria-label="Remove {styleLabel(file)} of {family.family}" class="-mr-1 rounded-full p-0.5 text-[var(--color-ink-muted)] hover:text-[var(--color-danger)]">
								<Icon icon="mdi:close" class="text-[10px]" />
							</button>
						{/if}
					</span>
				{/each}
			</div>
		</div>
	{/each}
</div>

{#if showAdd}
	<AddFontsDialog {library} {googleEnabled} onAdded={load} onclose={() => (showAdd = false)} />
{/if}

{#if pendingRemoval}
	{@const family = pendingRemoval}
	<ConfirmModal
		title="Remove {family.family}?"
		message="Documents that use this font will fall back to another font."
		confirmLabel="Remove"
		onconfirm={() => removeFamily(family)}
		onclose={() => (pendingRemoval = null)}
	/>
{/if}
