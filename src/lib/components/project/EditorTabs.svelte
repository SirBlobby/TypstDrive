<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { ProjectFile } from '#lib/ts/drive/project-tree';

	let {
		tabs,
		activeId,
		onSelect,
		onClose,
		onReorder
	}: {
		tabs: ProjectFile[];
		activeId: string;
		onSelect: (file: ProjectFile) => void;
		onClose: (fileId: string) => void;
		onReorder: (draggedId: string, targetId: string) => void;
	} = $props();

	const TAB_DRAG_TYPE = 'application/x-typserif-tab';

	let draggedId = $state<string | null>(null);
	let dragOverId = $state<string | null>(null);

	function fileName(path: string) {
		return path.split('/').pop() ?? path;
	}

	function closeOnMiddleClick(event: MouseEvent, fileId: string) {
		if (event.button !== 1) return;
		event.preventDefault();
		onClose(fileId);
	}

	function handleDragStart(event: DragEvent, fileId: string) {
		if (!event.dataTransfer) return;
		draggedId = fileId;
		event.dataTransfer.effectAllowed = 'move';
		event.dataTransfer.setData(TAB_DRAG_TYPE, fileId);
	}

	function handleDragOver(event: DragEvent, fileId: string) {
		if (!draggedId || draggedId === fileId) return;
		event.preventDefault();
		if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
		dragOverId = fileId;
	}

	function handleDrop(event: DragEvent, fileId: string) {
		event.preventDefault();
		if (draggedId && draggedId !== fileId) onReorder(draggedId, fileId);
		draggedId = null;
		dragOverId = null;
	}

	function handleDragEnd() {
		draggedId = null;
		dragOverId = null;
	}
</script>

{#if tabs.length > 0}
	<div class="flex shrink-0 overflow-x-auto border-b border-[var(--color-line)] bg-[var(--color-surface-sunken)]" role="tablist" aria-label="Open files">
		{#each tabs as tab (tab.id)}
			{@const active = tab.id === activeId}
			{@const dragging = tab.id === draggedId}
			{@const dropTarget = tab.id === dragOverId}
			<div
				class="group flex shrink-0 items-center border-r border-[var(--color-line)] text-sm transition-opacity
					{active ? 'bg-[var(--theme-bg)] text-[var(--color-ink)]' : 'text-[var(--color-ink-muted)] hover:bg-[var(--theme-border)]'}
					{dragging ? 'opacity-40' : ''}
					{dropTarget ? 'border-l-2 border-l-[var(--color-accent)]' : ''}"
				draggable="true"
				ondragstart={(e) => handleDragStart(e, tab.id)}
				ondragover={(e) => handleDragOver(e, tab.id)}
				ondragleave={() => { if (dragOverId === tab.id) dragOverId = null; }}
				ondrop={(e) => handleDrop(e, tab.id)}
				ondragend={handleDragEnd}
				onauxclick={(event) => closeOnMiddleClick(event, tab.id)}
				role="presentation"
			>
				<button role="tab" aria-selected={active} title={tab.path} onclick={() => onSelect(tab)} class="max-w-48 truncate py-1.5 pl-3 pr-1">
					{fileName(tab.path)}
				</button>
				<button
					onclick={() => onClose(tab.id)}
					aria-label="Close {fileName(tab.path)}"
					class="mr-1.5 rounded p-0.5 hover:bg-[var(--theme-border)] {active ? 'opacity-100' : 'opacity-0 group-hover:opacity-100 focus:opacity-100'}"
				>
					<Icon icon="mdi:close" class="text-sm" />
				</button>
			</div>
		{/each}
	</div>
{/if}
