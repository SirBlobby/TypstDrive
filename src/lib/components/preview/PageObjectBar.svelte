<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { editorViewStore } from '#lib/ts/store';
	import { deleteImage, imageDetails, isImageWidth, setImageAlt, setImageWidth } from '#lib/ts/editor/image-edit';
	import { availableTableActions, editTable, type TableAction } from '#lib/ts/editor/table-edit';
	import { CODE_TEXT_MESSAGE, editorRevisionStore, type PreviewTyping } from '#lib/ts/preview/live/preview-typing.svelte';

	let { typing }: { typing: PreviewTyping } = $props();

	const widths = ['auto', '25%', '50%', '75%', '100%'];
	const tableButtons: { action: TableAction; label: string; icon: string }[] = [
		{ action: 'add-row', label: 'Add row below', icon: 'mdi:table-row-plus-after' },
		{ action: 'delete-row', label: 'Delete row', icon: 'mdi:table-row-remove' },
		{ action: 'add-column', label: 'Add column to the right', icon: 'mdi:table-column-plus-after' },
		{ action: 'delete-column', label: 'Delete column', icon: 'mdi:table-column-remove' }
	];
	const buttonClass = 'rounded p-1.5 hover:bg-[var(--theme-border)] disabled:opacity-40';
	const inputClass = 'rounded border border-[var(--theme-border)] bg-[var(--color-surface)] px-2 py-1 text-sm text-[var(--color-ink)]';

	let widthInput = $state<HTMLInputElement | null>(null);

	let image = $derived.by(() => {
		void $editorRevisionStore;
		return typing.imageSelected && $editorViewStore ? imageDetails($editorViewStore.state) : null;
	});
	let tableActions = $derived.by(() => {
		void $editorRevisionStore;
		return !typing.imageSelected && $editorViewStore ? availableTableActions($editorViewStore.state) : [];
	});

	$effect(() => {
		widthInput?.focus();
	});

	function changeWidth(value: string) {
		const width = value.trim() || 'auto';
		if ($editorViewStore && isImageWidth(width)) setImageWidth($editorViewStore, width);
	}

	function removeImage() {
		typing.imageSelected = false;
		if ($editorViewStore) deleteImage($editorViewStore);
	}

	function editCode() {
		typing.imageSelected = false;
		typing.openPopup({ reason: 'code', message: CODE_TEXT_MESSAGE });
	}

	function closeOnEscape(event: KeyboardEvent) {
		if (event.key === 'Escape') typing.imageSelected = false;
	}
</script>

<svelte:window onkeydown={closeOnEscape} />

{#if image || tableActions.length > 0}
	<div
		role="toolbar"
		aria-label={image ? 'Image' : 'Table'}
		class="fixed bottom-12 left-1/2 z-[54] flex max-w-[calc(100%-2rem)] -translate-x-1/2 flex-wrap items-center gap-1.5 rounded-lg border border-[var(--theme-border)] bg-[var(--theme-bg)] px-2 py-1 text-sm text-[var(--theme-text)] shadow-xl"
	>
		{#if image}
			<Icon icon="mdi:image-outline" class="text-lg" />
			<input
				bind:this={widthInput}
				value={image.width}
				list="image-widths"
				aria-label="Image width"
				title="Width, such as 50% or 6cm"
				onchange={(event) => changeWidth(event.currentTarget.value)}
				class="w-24 {inputClass}"
			/>
			<datalist id="image-widths">
				{#each widths as width}<option value={width}></option>{/each}
			</datalist>
			<input
				value={image.alt}
				placeholder="Description"
				aria-label="Image description"
				onchange={(event) => $editorViewStore && setImageAlt($editorViewStore, event.currentTarget.value)}
				class="w-48 {inputClass}"
			/>
			<button type="button" title="Edit code" aria-label="Edit code" onclick={editCode} class={buttonClass}><Icon icon="mdi:code-braces" class="text-lg" /></button>
			<button type="button" title="Delete image" aria-label="Delete image" disabled={!image.canDelete} onclick={removeImage} class={buttonClass}><Icon icon="mdi:delete-outline" class="text-lg" /></button>
			<button type="button" title="Close (Esc)" aria-label="Close" onclick={() => (typing.imageSelected = false)} class={buttonClass}><Icon icon="mdi:close" class="text-lg" /></button>
		{:else}
			<Icon icon="mdi:table" class="text-lg" />
			{#each tableButtons as button (button.action)}
				<button
					type="button"
					title={button.label}
					aria-label={button.label}
					disabled={!tableActions.includes(button.action)}
					onmousedown={(event) => event.preventDefault()}
					onclick={() => $editorViewStore && editTable($editorViewStore, button.action)}
					class={buttonClass}
				>
					<Icon icon={button.icon} class="text-lg" />
				</button>
			{/each}
		{/if}
	</div>
{/if}
