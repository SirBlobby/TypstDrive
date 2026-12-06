<script lang="ts">
	import Modal from '#lib/components/Modal.svelte';
	import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
	import { lookUpReference } from '#lib/ts/integrations/references';

	let { library, collectionId = null, onAdded, onclose }: {
		library: string;
		collectionId?: string | null;
		onAdded: () => void;
		onclose: () => void;
	} = $props();

	let identifier = $state('');
	let busy = $state(false);
	let error = $state('');
	let added = $state(0);

	async function add(event: SubmitEvent) {
		event.preventDefault();
		if (!identifier.trim()) return;
		busy = true;
		error = '';
		try {
			await lookUpReference(library, identifier.trim(), collectionId);
			added += 1;
			identifier = '';
			onAdded();
		} catch (err) {
			error = (err as Error).message;
		}
		busy = false;
	}
</script>

<Modal title="Add by identifier" icon="mdi:magnify" description="Paste a DOI, arXiv ID, PubMed ID or Semantic Scholar link." {onclose}>
	<form id="lookup-form" onsubmit={add}>
		<input bind:value={identifier} placeholder="10.1038/nature14539" aria-label="Identifier" spellcheck="false" class="{inputClass} sm:max-w-none font-mono" />
	</form>
	{#if added}
		<p class="mt-2 text-sm text-[var(--color-success)]" role="status">Added {added} {added === 1 ? 'reference' : 'references'}. Paste another to keep going.</p>
	{/if}
	{#if error}
		<p class="mt-2 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
	{/if}
	{#snippet footer()}
		<button type="button" onclick={onclose} class={secondaryButtonClass}>Done</button>
		<button type="submit" form="lookup-form" disabled={busy || !identifier.trim()} class={primaryButtonClass}>{busy ? 'Looking up...' : 'Add'}</button>
	{/snippet}
</Modal>
