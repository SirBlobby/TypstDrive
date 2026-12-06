<script lang="ts">
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import { projectFileNamesStore, type AwarenessUser } from '#lib/ts/store';
	import { editingModeDetails } from './EditingModeBadge.svelte';

	let { user, followable, following }: {
		user: AwarenessUser;
		followable: boolean;
		following: boolean;
	} = $props();

	let mode = $derived(user.mode ? editingModeDetails[user.mode] : null);
	let openFile = $derived(user.activeFile ? $projectFileNamesStore[user.activeFile] : undefined);
</script>

<span
	aria-hidden="true"
	class="pointer-events-none absolute left-1/2 top-full z-50 mt-2 hidden -translate-x-1/2 flex-col gap-1 whitespace-nowrap rounded-lg bg-[var(--color-ink)] px-2.5 py-1.5 text-left text-xs text-[var(--color-surface)] shadow-lg group-hover:flex group-focus-visible:flex"
>
	<span class="flex items-center gap-1.5 font-medium">
		<span class="h-2 w-2 flex-shrink-0 rounded-full" style="background-color: {user.color};"></span>
		{user.name}
		{#if user.isLocal}
			<span class="font-normal opacity-70">(You)</span>
		{/if}
	</span>
	{#if mode}
		<span class="flex items-center gap-1.5">
			<span class="flex h-3.5 w-3.5 items-center justify-center rounded-full text-white {mode.colorClass}">
				<Icon icon={mode.icon} class="text-[8px]" />
			</span>
			{mode.label}
		</span>
	{/if}
	{#if openFile}
		<span class="flex items-center gap-1.5">
			<Icon icon="mdi:file-document-outline" class="text-[13px] opacity-70" />
			<span class="max-w-56 truncate">{openFile}</span>
		</span>
	{/if}
	{#if followable}
		<span class="opacity-70">{following ? 'Click to stop following' : 'Click to follow'}</span>
	{/if}
</span>
