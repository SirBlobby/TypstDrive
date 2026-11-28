<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { fetchLspAdminPolicy, saveLspAdminPolicy, type LspPolicy } from '#lib/ts/editor/lsp/policy';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';

    let policy = $state<LspPolicy | null>(null);
    let saved = $state<LspPolicy | null>(null);
    let loadError = $state('');
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(!!policy && !!saved && JSON.stringify(policy) !== JSON.stringify(saved));

    function apply(value: LspPolicy) {
        policy = { ...value };
        saved = { ...value };
    }

    async function save() {
        if (!policy) return;
        saving = true;
        message = null;
        try {
            apply(await saveLspAdminPolicy({ ...policy, max_sessions: Number(policy.max_sessions), max_sessions_per_user: Number(policy.max_sessions_per_user) }));
            message = { kind: 'success', text: 'Settings saved.' };
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        saving = false;
    }

    onMount(async () => {
        try {
            apply(await fetchLspAdminPolicy());
        } catch (err) {
            loadError = (err as Error).message;
        }
    });
</script>

<SettingsHeader
    title="Editor Suggestions"
    description="Suggestions, hover help, go to definition and live error checking in the Typst editor come from a language server (tinymist) that runs on this server while someone edits."
    icon="mdi:lightbulb-on-outline"
/>

{#if loadError}
    <p class="text-sm text-[var(--color-danger)]">{loadError}</p>
{:else if !policy}
    <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading...</p>
{:else}
    <SettingsCard title="Language server">
        <SettingsRow label="Allow editor suggestions" description="When this is off, no language server is started. Editing, the preview and the built-in snippets keep working.">
            <ToggleSwitch label="Allow editor suggestions" bind:checked={policy.enabled} />
        </SettingsRow>
        <SettingsRow label="Sessions for the whole server" description="Each open editor uses one session. New editors get no suggestions while the limit is reached." forId="lsp-max-sessions">
            <input id="lsp-max-sessions" type="number" min="1" max="1000" bind:value={policy.max_sessions} disabled={!policy.enabled} class="{inputClass} !w-32 text-right tabular-nums" />
        </SettingsRow>
        <SettingsRow label="Sessions for each person" description="How many editors one person can have open with suggestions at the same time." forId="lsp-max-sessions-per-user">
            <input id="lsp-max-sessions-per-user" type="number" min="1" max="50" bind:value={policy.max_sessions_per_user} disabled={!policy.enabled} class="{inputClass} !w-32 text-right tabular-nums" />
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
