<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import type { SourcePopup } from '#lib/ts/preview/live/preview-typing.svelte';

	let { popup, onClose }: { popup: SourcePopup; onClose: () => void } = $props();

	function closeOnEscape(event: KeyboardEvent) {
		if (event.key === 'Escape') onClose();
	}
</script>

<svelte:window onkeydown={closeOnEscape} />

<div class="flex items-center gap-2 border-b border-[var(--color-line)] px-3 py-2 text-sm {popup.reason === 'error' ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">
	<Icon icon={popup.reason === 'error' ? 'mdi:alert-circle-outline' : 'mdi:code-braces'} class="flex-shrink-0 text-base" />
	<span class="min-w-0 flex-1 truncate" title={popup.message}>{popup.message}</span>
	<button onclick={onClose} aria-label="Close source" title="Close (Esc)" class="rounded p-1 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
		<Icon icon="mdi:close" class="text-base" />
	</button>
</div>
