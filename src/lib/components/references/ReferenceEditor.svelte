<script lang="ts">
	import { untrack } from 'svelte';
	import Modal from '#lib/components/Modal.svelte';
	import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
	import { cslFromForm, emptyForm, formFromCsl, REFERENCE_TYPES, type TextField } from '#lib/ts/integrations/reference-form';
	import { addReference, updateReference, type ReferenceItem } from '#lib/ts/integrations/references';

	let { library, item = null, collectionId = null, onSaved, onclose }: {
		library: string;
		item?: ReferenceItem | null;
		collectionId?: string | null;
		onSaved: () => void;
		onclose: () => void;
	} = $props();

	const fieldClass = `${inputClass} sm:max-w-none`;
	const DETAIL_FIELDS: { field: TextField; label: string; wide?: boolean }[] = [
		{ field: 'container-title', label: 'Published in (journal, book or conference)', wide: true },
		{ field: 'volume', label: 'Volume' },
		{ field: 'issue', label: 'Issue' },
		{ field: 'page', label: 'Pages' },
		{ field: 'edition', label: 'Edition' },
		{ field: 'publisher', label: 'Publisher or institution' },
		{ field: 'publisher-place', label: 'Place' },
		{ field: 'DOI', label: 'DOI' },
		{ field: 'URL', label: 'URL' },
		{ field: 'ISBN', label: 'ISBN' },
		{ field: 'ISSN', label: 'ISSN' }
	];

	let form = $state(untrack(() => (item ? formFromCsl(item.csl, item.citation_key) : emptyForm())));
	let saving = $state(false);
	let error = $state('');

	async function save(event: SubmitEvent) {
		event.preventDefault();
		if (!form.fields.title.trim()) {
			error = 'A reference needs a title.';
			return;
		}
		saving = true;
		error = '';
		try {
			const csl = cslFromForm(form, item?.csl ?? {});
			if (item) await updateReference(library, item.id, csl);
			else await addReference(library, csl, collectionId);
			onSaved();
			onclose();
		} catch (err) {
			error = (err as Error).message;
		}
		saving = false;
	}
</script>

<Modal title={item ? 'Edit reference' : 'New reference'} icon="ph:quotes" width="max-w-2xl" {onclose}>
	<form id="reference-form" onsubmit={save} class="grid grid-cols-2 gap-3 text-sm">
		<label class="col-span-2 sm:col-span-1 flex flex-col gap-1">
			<span class="text-xs font-medium text-[var(--color-ink-muted)]">Type</span>
			<select bind:value={form.type} class={fieldClass}>
				{#each REFERENCE_TYPES as type (type.value)}
					<option value={type.value}>{type.label}</option>
				{/each}
			</select>
		</label>
		<label class="col-span-2 sm:col-span-1 flex flex-col gap-1">
			<span class="text-xs font-medium text-[var(--color-ink-muted)]">Citation key</span>
			<input bind:value={form.citationKey} placeholder="Made from author, year and title" spellcheck="false" class="{fieldClass} font-mono" />
		</label>
		<label class="col-span-2 flex flex-col gap-1">
			<span class="text-xs font-medium text-[var(--color-ink-muted)]">Title</span>
			<input bind:value={form.fields.title} required class={fieldClass} />
		</label>
		<label class="col-span-2 sm:col-span-1 flex flex-col gap-1">
			<span class="text-xs font-medium text-[var(--color-ink-muted)]">Authors, one per line</span>
			<textarea bind:value={form.authors} rows="3" placeholder={'Lovelace, Ada\n{World Health Organization}'} class={fieldClass}></textarea>
		</label>
		<label class="col-span-2 sm:col-span-1 flex flex-col gap-1">
			<span class="text-xs font-medium text-[var(--color-ink-muted)]">Editors, one per line</span>
			<textarea bind:value={form.editors} rows="3" class={fieldClass}></textarea>
		</label>
		<div class="col-span-2 flex gap-2">
			<label class="flex flex-1 flex-col gap-1">
				<span class="text-xs font-medium text-[var(--color-ink-muted)]">Year</span>
				<input bind:value={form.year} inputmode="numeric" class={fieldClass} />
			</label>
			<label class="flex w-20 flex-col gap-1">
				<span class="text-xs font-medium text-[var(--color-ink-muted)]">Month</span>
				<input bind:value={form.month} inputmode="numeric" class={fieldClass} />
			</label>
			<label class="flex w-20 flex-col gap-1">
				<span class="text-xs font-medium text-[var(--color-ink-muted)]">Day</span>
				<input bind:value={form.day} inputmode="numeric" class={fieldClass} />
			</label>
		</div>
		{#each DETAIL_FIELDS as detail (detail.field)}
			<label class="flex flex-col gap-1 {detail.wide ? 'col-span-2' : 'col-span-2 sm:col-span-1'}">
				<span class="text-xs font-medium text-[var(--color-ink-muted)]">{detail.label}</span>
				<input bind:value={form.fields[detail.field]} class={fieldClass} />
			</label>
		{/each}
		<label class="col-span-2 flex flex-col gap-1">
			<span class="text-xs font-medium text-[var(--color-ink-muted)]">Abstract</span>
			<textarea bind:value={form.fields.abstract} rows="3" class={fieldClass}></textarea>
		</label>
		<label class="col-span-2 flex flex-col gap-1">
			<span class="text-xs font-medium text-[var(--color-ink-muted)]">Note</span>
			<input bind:value={form.fields.note} class={fieldClass} />
		</label>
	</form>
	{#if error}
		<p class="mt-3 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
	{/if}

	{#snippet footer()}
		<button type="button" onclick={onclose} class={secondaryButtonClass}>Cancel</button>
		<button type="submit" form="reference-form" disabled={saving} class={primaryButtonClass}>{saving ? 'Saving...' : 'Save'}</button>
	{/snippet}
</Modal>
