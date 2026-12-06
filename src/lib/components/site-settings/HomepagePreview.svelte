<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { darkModeStore } from '#lib/ts/store';
	import { DEVICE_WIDTHS, previewDocument, themeVariables, type PreviewDevice, type PreviewMode } from '#lib/ts/site/homepage-preview';

	let { html }: { html: string } = $props();

	const DEVICES: { id: PreviewDevice; label: string; icon: string }[] = [
		{ id: 'desktop', label: 'Desktop', icon: 'mdi:monitor' },
		{ id: 'tablet', label: 'Tablet', icon: 'mdi:tablet' },
		{ id: 'phone', label: 'Phone', icon: 'mdi:cellphone' }
	];

	let device = $state<PreviewDevice>('desktop');
	let mode = $state<PreviewMode>($darkModeStore ? 'dark' : 'light');
	let fullScreen = $state(false);
	let frameWidth = $state(0);
	let frameHeight = $state(0);

	let pageWidth = $derived(DEVICE_WIDTHS[device]);
	let scale = $derived(frameWidth > 0 ? Math.min(1, frameWidth / pageWidth) : 1);
	let source = $derived(previewDocument(html, themeVariables(mode)));

	function closeOnEscape(event: KeyboardEvent) {
		if (fullScreen && event.key === 'Escape') fullScreen = false;
	}

	function buttonClass(active: boolean) {
		return active
			? 'bg-[var(--color-surface)] text-[var(--color-ink)] shadow-sm'
			: 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]';
	}
</script>

<svelte:window onkeydown={closeOnEscape} />

{#snippet toolbar()}
	<div class="flex flex-wrap items-center gap-2">
		<div class="flex rounded-md bg-[var(--color-surface-sunken)] p-0.5" role="radiogroup" aria-label="Screen size">
			{#each DEVICES as entry (entry.id)}
				<button role="radio" aria-checked={device === entry.id} onclick={() => (device = entry.id)} title={entry.label} aria-label={entry.label} class="rounded px-2 py-1 {buttonClass(device === entry.id)}">
					<Icon icon={entry.icon} class="text-base" />
				</button>
			{/each}
		</div>
		<div class="flex rounded-md bg-[var(--color-surface-sunken)] p-0.5" role="radiogroup" aria-label="Color mode">
			<button role="radio" aria-checked={mode === 'light'} onclick={() => (mode = 'light')} title="Light" aria-label="Light" class="rounded px-2 py-1 {buttonClass(mode === 'light')}"><Icon icon="mdi:white-balance-sunny" class="text-base" /></button>
			<button role="radio" aria-checked={mode === 'dark'} onclick={() => (mode = 'dark')} title="Dark" aria-label="Dark" class="rounded px-2 py-1 {buttonClass(mode === 'dark')}"><Icon icon="mdi:weather-night" class="text-base" /></button>
		</div>
		<span class="text-xs tabular-nums text-[var(--color-ink-muted)]">{pageWidth} px{scale < 1 ? ` · ${Math.round(scale * 100)}%` : ''}</span>
		<button onclick={() => (fullScreen = !fullScreen)} class="ml-auto flex items-center gap-1 rounded-md px-2 py-1 text-xs font-medium text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]">
			<Icon icon={fullScreen ? 'mdi:fullscreen-exit' : 'mdi:fullscreen'} class="text-base" />
			{fullScreen ? 'Exit full screen' : 'Full screen'}
		</button>
	</div>
{/snippet}

<div class={fullScreen ? 'fixed inset-0 z-[200] flex flex-col gap-3 bg-[var(--color-surface)] p-4' : 'flex flex-col gap-2'}>
	{@render toolbar()}
	<div
		bind:clientWidth={frameWidth}
		bind:clientHeight={frameHeight}
		class="relative overflow-hidden rounded-md border border-[var(--color-line)] bg-[var(--color-surface-sunken)] {fullScreen ? 'min-h-0 flex-1' : 'h-[30rem]'}"
	>
		<iframe
			title="Homepage preview"
			srcdoc={source}
			sandbox="allow-popups allow-popups-to-escape-sandbox"
			class="absolute left-1/2 top-0 origin-top border-0 bg-white"
			style="width: {pageWidth}px; height: {scale > 0 ? frameHeight / scale : frameHeight}px; transform: translateX(-50%) scale({scale});"
		></iframe>
	</div>
</div>
