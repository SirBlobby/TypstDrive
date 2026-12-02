<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { fetchZipImportAdminPolicy, saveZipImportAdminPolicy, type ZipImportPolicy } from '#lib/ts/drive/zip-import-policy';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';

    let policy = $state<ZipImportPolicy | null>(null);
    let saved = $state<ZipImportPolicy | null>(null);
    let loadError = $state('');
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(!!policy && !!saved && JSON.stringify(policy) !== JSON.stringify(saved));

    function apply(value: ZipImportPolicy) {
        policy = { ...value };
        saved = { ...value };
    }

    async function save() {
        if (!policy) return;
        saving = true;
        message = null;
        try {
            apply(await saveZipImportAdminPolicy({ ...policy, max_files: Number(policy.max_files), max_file_mb: Number(policy.max_file_mb), max_total_mb: Number(policy.max_total_mb) }));
            message = { kind: 'success', text: 'Settings saved.' };
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        saving = false;
    }

    onMount(async () => {
        try {
            apply(await fetchZipImportAdminPolicy());
        } catch (err) {
            loadError = (err as Error).message;
        }
    });
</script>

<SettingsHeader
    title="ZIP Import"
    description="People can create a project from a .zip archive in the drive."
    icon="mdi:folder-zip-outline"
/>

{#if loadError}
    <p class="text-sm text-[var(--color-danger)]">{loadError}</p>
{:else if !policy}
    <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading...</p>
{:else}
    <SettingsCard title="Archives">
        <SettingsRow label="Allow ZIP import" description="When this is off, From ZIP is not offered in the drive.">
            <ToggleSwitch label="Allow ZIP import" bind:checked={policy.enabled} />
        </SettingsRow>
        <SettingsRow label="Files in an archive" description="The most files one archive can hold." forId="zip-max-files">
            <input id="zip-max-files" type="number" min="1" max="10000" bind:value={policy.max_files} disabled={!policy.enabled} class="{inputClass} !w-32 text-right tabular-nums" />
        </SettingsRow>
        <SettingsRow label="Largest file (MB)" description="The unpacked size of one file." forId="zip-max-file-mb">
            <input id="zip-max-file-mb" type="number" min="1" max="2000" bind:value={policy.max_file_mb} disabled={!policy.enabled} class="{inputClass} !w-32 text-right tabular-nums" />
        </SettingsRow>
        <SettingsRow label="Unpacked size (MB)" description="All files together. Archives are unpacked in memory, so a high limit needs enough of it." forId="zip-max-total-mb">
            <input id="zip-max-total-mb" type="number" min="1" max="2000" bind:value={policy.max_total_mb} disabled={!policy.enabled} class="{inputClass} !w-32 text-right tabular-nums" />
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
