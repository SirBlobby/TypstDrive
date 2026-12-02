<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { editorSettingsStore } from '#lib/ts/editor/settings';
	import type { Diagnostic } from '#lib/ts/preview/typst-api';
	import type { ErrorLocation } from '#lib/ts/preview/error-location';

	const SHOW_DELAY_MS = 600;
	const PACKAGE_FILE = '@package';

	let {
		errors = [],
		locate,
		onOpen,
		openWithoutLocation = false
	}: {
		errors: Diagnostic[];
		locate?: (error: Diagnostic) => ErrorLocation | null;
		onOpen?: (error: Diagnostic) => void;
		openWithoutLocation?: boolean;
	} = $props();

	let visible = $state(false);
	let expanded = $state($editorSettingsStore.errorBar === 'details');
	let hasErrors = $derived(errors.length > 0);
	let items = $derived(errors.map((error) => ({ error, location: locate?.(error) ?? null })));

	$effect(() => {
		if (!hasErrors) {
			visible = false;
			return;
		}
		const timer = setTimeout(() => (visible = true), SHOW_DELAY_MS);
		return () => clearTimeout(timer);
	});

	function canOpen(location: ErrorLocation | null) {
		return !!onOpen && (location !== null || openWithoutLocation);
	}

	function place(error: Diagnostic, location: ErrorLocation | null) {
		const file = error.file === PACKAGE_FILE ? 'In a package' : error.file;
		return [file, location ? `line ${location.line}` : ''].filter(Boolean).join(', ');
	}

	function openFirst() {
		const first = items[0];
		if (first && canOpen(first.location)) onOpen?.(first.error);
		else expanded = !expanded;
	}
</script>

{#snippet details(error: Diagnostic, location: ErrorLocation | null)}
	<span class="block break-words text-sm text-[var(--color-ink)]">{error.message}</span>
	{#if place(error, location)}
		<span class="mt-0.5 block text-xs text-[var(--color-ink-muted)]">{place(error, location)}</span>
	{/if}
	{#if location}
		<code class="mt-2 block overflow-x-auto whitespace-pre rounded bg-[var(--color-surface-sunken)] px-2 pb-2 pt-1.5 font-mono text-xs text-[var(--color-ink)]">{location.before}<span class="underline decoration-[var(--color-danger)] decoration-wavy underline-offset-4">{location.marked}</span>{location.after}</code>
	{/if}
	{#each error.hints ?? [] as hint}
		<span class="mt-1.5 flex items-start gap-1.5 text-xs text-[var(--color-ink-muted)]">
			<Icon icon="mdi:lightbulb-outline" class="mt-px flex-shrink-0 text-sm" />
			<span class="min-w-0 break-words">{hint}</span>
		</span>
	{/each}
{/snippet}

{#if visible && hasErrors && $editorSettingsStore.errorBar !== 'hidden'}
	<div
		role="status"
		class="z-10 w-full flex-shrink-0 border-t border-[var(--color-line)] bg-[var(--color-surface)]"
	>
		<div class="flex items-center gap-2 px-3 py-2">
			<Icon icon="mdi:alert-circle-outline" class="flex-shrink-0 text-lg text-[var(--color-danger)]" />
			{#if expanded}
				<span class="min-w-0 flex-1 text-sm font-semibold text-[var(--color-ink)]">{errors.length === 1 ? '1 error' : `${errors.length} errors`}</span>
			{:else}
				<button
					onclick={openFirst}
					title={canOpen(items[0].location) ? 'Go to the error' : 'Show details'}
					class="flex min-w-0 flex-1 items-baseline gap-2 text-left text-sm hover:underline"
				>
					<span class="min-w-0 truncate text-[var(--color-ink)]">{items[0].error.message}</span>
					<span class="flex-shrink-0 text-xs text-[var(--color-ink-muted)]">
						{items[0].location ? `Line ${items[0].location.line}` : ''}
					</span>
				</button>
				{#if errors.length > 1}
					<span class="flex-shrink-0 rounded-full bg-[var(--color-surface-sunken)] px-2 py-0.5 text-xs text-[var(--color-ink-muted)]">+{errors.length - 1}</span>
				{/if}
			{/if}
			<button
				onclick={() => (expanded = !expanded)}
				aria-expanded={expanded}
				aria-label={expanded ? 'Hide error details' : 'Show error details'}
				title={expanded ? 'Hide details' : 'Show details'}
				class="flex-shrink-0 rounded p-1 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]"
			>
				<Icon icon={expanded ? 'mdi:chevron-down' : 'mdi:chevron-up'} class="text-lg" />
			</button>
		</div>
		{#if expanded}
			<ul class="max-h-[35vh] divide-y divide-[var(--color-line)] overflow-y-auto border-t border-[var(--color-line)]">
				{#each items as { error, location }}
					<li>
						{#if canOpen(location)}
							<button onclick={() => onOpen?.(error)} title="Go to the error" class="block w-full px-3 pb-5 pt-3 text-left hover:bg-[var(--color-surface-muted)]">
								{@render details(error, location)}
							</button>
						{:else}
							<div class="px-3 pb-5 pt-3">{@render details(error, location)}</div>
						{/if}
					</li>
				{/each}
			</ul>
		{/if}
	</div>
{/if}
