<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { documentZoomStore } from '#lib/ts/store';
	import { MAX_ZOOM, MIN_ZOOM, previewPagesStore, requestPreview, setZoom, stepZoom, zoomPresets, type FitMode } from '#lib/ts/preview/preview-controls';

	const buttonClass = 'flex items-center justify-center p-1 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)] rounded transition-colors disabled:opacity-40 disabled:pointer-events-none';
	const menuItemClass = 'flex w-full items-center gap-2 px-3 py-1.5 text-left text-xs text-[var(--theme-text)] hover:bg-[var(--theme-border)]';
	const fitOptions: { mode: FitMode; label: string; icon: string }[] = [
		{ mode: 'fit-width', label: 'Fit width', icon: 'mdi:arrow-expand-horizontal' },
		{ mode: 'fit-page', label: 'Fit page', icon: 'mdi:fit-to-page-outline' }
	];

	let menuPosition = $state<{ top: number; right: number } | null>(null);
	let pageInput = $state('');
	let hasPages = $derived($previewPagesStore.total > 0);

	$effect(() => {
		pageInput = String($previewPagesStore.current || '');
	});

	function goToPage(page: number) {
		const total = $previewPagesStore.total;
		if (total === 0 || Number.isNaN(page)) return;
		requestPreview({ kind: 'page', page: Math.min(total, Math.max(1, Math.round(page))) });
	}

	function submitPage(event: SubmitEvent) {
		event.preventDefault();
		goToPage(Number(pageInput));
	}

	function toggleMenu(event: MouseEvent) {
		event.stopPropagation();
		if (menuPosition) {
			menuPosition = null;
			return;
		}
		const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
		menuPosition = { top: bounds.bottom + 4, right: window.innerWidth - bounds.right };
	}

	function choose(action: () => void) {
		menuPosition = null;
		action();
	}
</script>

<svelte:window onclick={() => (menuPosition = null)} onkeydown={(event) => event.key === 'Escape' && (menuPosition = null)} />

<div class="flex shrink-0 items-center gap-2">
	{#if hasPages}
		<form onsubmit={submitPage} class="hidden sm:flex items-center gap-0.5 text-[11px] font-semibold text-[var(--color-ink-muted)]">
			<button type="button" class={buttonClass} title="Previous page" disabled={$previewPagesStore.current <= 1} onclick={() => goToPage($previewPagesStore.current - 1)}>
				<Icon icon="mdi:chevron-up" class="text-base" />
			</button>
			<input
				bind:value={pageInput}
				onblur={() => (pageInput = String($previewPagesStore.current || ''))}
				inputmode="numeric"
				aria-label="Page number"
				class="w-8 rounded border border-[var(--color-line)] bg-[var(--color-surface)] py-0.5 text-center text-[11px] text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none"
			/>
			<span class="whitespace-nowrap px-1">/ {$previewPagesStore.total}</span>
			<button type="button" class={buttonClass} title="Next page" disabled={$previewPagesStore.current >= $previewPagesStore.total} onclick={() => goToPage($previewPagesStore.current + 1)}>
				<Icon icon="mdi:chevron-down" class="text-base" />
			</button>
		</form>
	{/if}

	<div class="flex items-center rounded border border-[var(--color-line)] bg-[var(--color-surface)] shadow-sm">
		<button class="{buttonClass} px-1.5" title="Zoom out" disabled={$documentZoomStore <= MIN_ZOOM} onclick={() => stepZoom(-1)}>
			<Icon icon="mdi:minus" class="text-sm" />
		</button>
		<button
			onclick={toggleMenu}
			ondblclick={() => setZoom(100)}
			class="flex min-w-[3.75rem] items-center justify-center gap-0.5 px-1 py-1 text-[11px] font-semibold text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] transition-colors"
			title="Zoom options"
			aria-haspopup="menu"
			aria-expanded={menuPosition !== null}
		>
			{$documentZoomStore}%
			<Icon icon="mdi:chevron-down" class="text-xs" />
		</button>
		<button class="{buttonClass} px-1.5" title="Zoom in" disabled={$documentZoomStore >= MAX_ZOOM} onclick={() => stepZoom(1)}>
			<Icon icon="mdi:plus" class="text-sm" />
		</button>
	</div>
</div>

{#if menuPosition}
	<div role="menu" class="fixed z-[100] w-40 rounded-xl border border-[var(--theme-border)] bg-[var(--theme-bg)] py-1 shadow-xl" style="top: {menuPosition.top}px; right: {menuPosition.right}px;">
		{#if hasPages}
			{#each fitOptions as option (option.mode)}
				<button role="menuitem" class={menuItemClass} onclick={() => choose(() => requestPreview({ kind: option.mode }))}>
					<Icon icon={option.icon} class="text-sm" />
					{option.label}
				</button>
			{/each}
			<div class="my-1 h-px bg-[var(--theme-border)]"></div>
		{/if}
		{#each zoomPresets as preset (preset)}
			<button role="menuitem" class="{menuItemClass} justify-between" onclick={() => choose(() => setZoom(preset))}>
				{preset}%
				{#if preset === $documentZoomStore}
					<Icon icon="mdi:check" class="text-sm text-[var(--color-accent)]" />
				{/if}
			</button>
		{/each}
	</div>
{/if}
