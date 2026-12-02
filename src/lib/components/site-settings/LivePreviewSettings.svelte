<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { fetchLivePreviewPolicy, saveLivePreviewPolicy, type LivePreviewPolicy } from '#lib/ts/preview/live/policy';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';

    let policy = $state<LivePreviewPolicy | null>(null);
    let saved = $state<LivePreviewPolicy | null>(null);
    let loadError = $state('');
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(!!policy && !!saved && JSON.stringify(policy) !== JSON.stringify(saved));

    function apply(value: LivePreviewPolicy) {
        policy = { ...value };
        saved = { ...value };
    }

    async function save() {
        if (!policy) return;
        saving = true;
        message = null;
        try {
            apply(await saveLivePreviewPolicy({ ...policy, max_per_user: Number(policy.max_per_user), max_per_address: Number(policy.max_per_address) }));
            message = { kind: 'success', text: 'Settings saved.' };
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        saving = false;
    }

    onMount(async () => {
        try {
            apply(await fetchLivePreviewPolicy());
        } catch (err) {
            loadError = (err as Error).message;
        }
    });
</script>

<SettingsHeader
    title="Live Preview"
    description="Every open document or project keeps a connection to this server that updates its preview while people type."
    icon="mdi:lightning-bolt-outline"
/>

{#if loadError}
    <p class="text-sm text-[var(--color-danger)]">{loadError}</p>
{:else if !policy}
    <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading...</p>
{:else}
    <SettingsCard title="Open previews">
        <SettingsRow label="Previews for each person" description="How many previews one account can have open at the same time." forId="live-preview-per-user">
            <input id="live-preview-per-user" type="number" min="1" max="1000" bind:value={policy.max_per_user} class="{inputClass} !w-32 text-right tabular-nums" />
        </SettingsRow>
        <SettingsRow label="Previews for each address when signed out" description="Visitors who opened a share link from the same network count together." forId="live-preview-per-address">
            <input id="live-preview-per-address" type="number" min="1" max="10000" bind:value={policy.max_per_address} class="{inputClass} !w-32 text-right tabular-nums" />
        </SettingsRow>
        {#snippet footer()}
            {#if message}
                <p class="mr-auto text-xs font-medium {message.kind === 'success' ? 'text-[var(--color-success)]' : 'text-[var(--color-danger)]'}">{message.text}</p>
            {/if}
            <button onclick={() => saved && apply(saved)} disabled={!hasChanges || saving} class={secondaryButtonClass}>Discard</button>
            <button onclick={save} disabled={!hasChanges || saving} class={primaryButtonClass}>
                <Icon icon={saving ? 'mdi:loading' : 'mdi:content-save-outline'} class="text-base {saving ? 'animate-spin' : ''}" />
                {saving ? 'Saving...' : 'Save settings'}
            </button>
        {/snippet}
    </SettingsCard>
{/if}
