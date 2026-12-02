<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';

	let open = $state(false);

	const isMac = typeof navigator !== 'undefined' && /mac/i.test(navigator.platform);
	const mod = isMac ? '⌘' : 'Ctrl';
	const ctrl = 'Ctrl';

	const shortcuts = [
		{ keys: [`${mod}+P`],           label: 'Open file switcher' },
		{ keys: [`${mod}+Shift+P`],     label: 'Open command palette' },
		{ keys: [`${ctrl}+Shift+F`],    label: 'Find in Files' },
		{ keys: [`${mod}+S`],           label: 'Save version' },
		{ keys: [`${mod}+Z`],           label: 'Undo' },
		{ keys: [`${mod}+Shift+Z`],     label: 'Redo' },
		{ keys: ['/'],                   label: 'Insert command (slash palette)' },
		{ keys: [`${mod}+K`],           label: 'Insert link / bold / italic…' },
	];

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') open = false;
	}
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="fixed bottom-10 right-3 z-50">
	{#if open}
		<div class="mb-2 w-72 rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] shadow-xl text-xs">
			<div class="flex items-center justify-between px-3 py-2 border-b border-[var(--color-line)]">
				<span class="font-semibold text-[var(--color-ink)]">Keyboard shortcuts</span>
				<button onclick={() => (open = false)} aria-label="Close" class="p-0.5 rounded hover:bg-[var(--color-surface-muted)] text-[var(--color-ink-muted)]">
					<Icon icon="mdi:close" />
				</button>
			</div>
			<ul class="py-1">
				{#each shortcuts as s}
					<li class="flex items-center justify-between px-3 py-1 gap-4">
						<span class="text-[var(--color-ink-muted)]">{s.label}</span>
						<span class="flex gap-1 flex-shrink-0">
							{#each s.keys as key}
								<kbd class="rounded border border-[var(--color-line)] bg-[var(--color-surface-muted)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--color-ink)]">{key}</kbd>
							{/each}
						</span>
					</li>
				{/each}
			</ul>
		</div>
	{/if}
	<button
		onclick={() => (open = !open)}
		aria-label="Keyboard shortcuts"
		aria-expanded={open}
		class="flex items-center justify-center rounded-full w-7 h-7 border border-[var(--color-line)] bg-[var(--color-surface)] shadow-sm text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] hover:bg-[var(--color-surface-muted)] transition-colors"
	>
		<Icon icon="mdi:keyboard-outline" class="text-base" />
	</button>
</div>
