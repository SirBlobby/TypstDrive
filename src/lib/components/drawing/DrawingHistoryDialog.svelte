<script lang="ts">
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import Modal from '#lib/components/Modal.svelte';
	import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
	import type { DrawingExporter } from './ExcalidrawCanvas.svelte';

	interface Version {
		id: string;
		author: { name: string } | null;
		content: string;
		created_at: string;
		kind: string;
		label: string | null;
	}

	let { documentId, exporter, onclose }: {
		documentId: string;
		exporter: DrawingExporter | null;
		onclose: () => void;
	} = $props();

	let versions = $state<Version[]>([]);
	let selected = $state<Version | null>(null);
	let preview = $state('');
	let label = $state('');
	let busy = $state(false);
	let error = $state('');
	let notice = $state('');

	function when(value: string) {
		const date = new Date(value.includes('T') ? value : `${value.replace(' ', 'T')}Z`);
		return Number.isNaN(date.getTime()) ? value : date.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
	}

	function toDataUrl(svg: string) {
		return `data:image/svg+xml;base64,${btoa(unescape(encodeURIComponent(svg)))}`;
	}

	async function load() {
		const response = await fetch(`/api/docs/${documentId}/versions`);
		if (!response.ok) {
			error = (await response.text()) || 'Could not load the history';
			return;
		}
		versions = await response.json();
	}

	async function select(version: Version) {
		selected = version;
		preview = '';
		error = '';
		if (!exporter) return;
		try {
			preview = toDataUrl(await exporter.svgOfScene(version.content));
		} catch {
			error = 'This version could not be shown.';
		}
	}

	async function saveVersion(event: SubmitEvent) {
		event.preventDefault();
		busy = true;
		error = '';
		const response = await fetch(`/api/docs/${documentId}/versions`, {
			method: 'POST',
			headers: { 'Content-Type': 'application/json' },
			body: JSON.stringify({ label: label.trim() || null })
		});
		busy = false;
		if (!response.ok) {
			error = (await response.text()) || 'Could not save a version';
			return;
		}
		const result: { created: boolean } = await response.json();
		notice = result.created ? 'Version saved.' : 'Nothing changed since the last version.';
		label = '';
		await load();
	}

	async function restore() {
		if (!selected) return;
		busy = true;
		error = '';
		const response = await fetch(`/api/docs/${documentId}/versions/${selected.id}/restore`, { method: 'POST' });
		busy = false;
		if (!response.ok) {
			error = (await response.text()) || 'Could not restore this version';
			return;
		}
		onclose();
	}

	onMount(load);
</script>

<Modal title="Version history" icon="mdi:history" width="max-w-4xl" description="Versions are saved when people leave the drawing, and whenever you save one here." {onclose}>
	<form onsubmit={saveVersion} class="mb-4 flex gap-2">
		<input bind:value={label} placeholder="Name this version (optional)" aria-label="Version name" maxlength="120" class="{inputClass} sm:max-w-none flex-1" />
		<button type="submit" disabled={busy} class={secondaryButtonClass}><Icon icon="mdi:content-save-outline" /> Save version</button>
	</form>
	{#if notice}
		<p class="mb-3 text-xs text-[var(--color-success)]" role="status">{notice}</p>
	{/if}

	<div class="grid min-h-[22rem] gap-4 md:grid-cols-[16rem_1fr]">
		<ul class="max-h-[26rem] overflow-y-auto rounded-md border border-[var(--color-line)]">
			{#each versions as version (version.id)}
				<li>
					<button
						onclick={() => select(version)}
						class="w-full border-b border-[var(--color-line)] px-3 py-2 text-left last:border-b-0 {selected?.id === version.id ? 'bg-[var(--color-accent-soft)]' : 'hover:bg-[var(--color-surface-sunken)]'}"
					>
						<span class="block truncate text-sm font-medium">{version.label ?? when(version.created_at)}</span>
						<span class="block truncate text-xs text-[var(--color-ink-muted)]">{version.label ? `${when(version.created_at)} · ` : ''}{version.author?.name ?? 'Someone'}</span>
					</button>
				</li>
			{:else}
				<li class="px-3 py-6 text-center text-sm text-[var(--color-ink-muted)]">No versions yet.</li>
			{/each}
		</ul>
		<div class="flex min-h-0 flex-col rounded-md border border-[var(--color-line)] bg-white">
			{#if preview}
				<img src={preview} alt="Preview of the selected version" class="m-auto max-h-[24rem] max-w-full object-contain p-3" />
			{:else}
				<p class="m-auto px-6 text-center text-sm text-gray-500">{selected ? 'Loading the preview...' : 'Choose a version to see it.'}</p>
			{/if}
		</div>
	</div>

	{#if error}
		<p class="mt-3 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
	{/if}

	{#snippet footer()}
		<button onclick={onclose} class={secondaryButtonClass}>Close</button>
		<button onclick={restore} disabled={!selected || busy} class={primaryButtonClass}>{busy ? 'Restoring...' : 'Restore this version'}</button>
	{/snippet}
</Modal>
