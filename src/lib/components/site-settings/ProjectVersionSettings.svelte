<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';

    interface ProjectVersionSettings {
        max_versions: number;
        automatic_versions: boolean;
        max_file_mb: number;
    }

    const ENDPOINT = '/api/admin/project-versions';

    let draft = $state<ProjectVersionSettings | null>(null);
    let saved = $state<ProjectVersionSettings | null>(null);
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(!!draft && !!saved && JSON.stringify(normalized(draft)) !== JSON.stringify(saved));

    function normalized(settings: ProjectVersionSettings): ProjectVersionSettings {
        return { max_versions: Number(settings.max_versions), automatic_versions: settings.automatic_versions, max_file_mb: Number(settings.max_file_mb) };
    }

    function apply(settings: ProjectVersionSettings) {
        saved = normalized(settings);
        draft = { ...saved };
    }

    function removalSummary(removed: number) {
        if (removed === 0) return 'Settings saved.';
        return `Settings saved. Removed ${removed} old ${removed === 1 ? 'version' : 'versions'}.`;
    }

    async function save() {
        if (!draft || !saved) return;
        const next = normalized(draft);
        if (!Number.isInteger(next.max_versions) || next.max_versions < 0 || !Number.isInteger(next.max_file_mb) || next.max_file_mb < 0) {
            message = { kind: 'error', text: 'Enter whole numbers of 0 or more.' };
            return;
        }
        if (next.max_versions > 0 && (saved.max_versions === 0 || next.max_versions < saved.max_versions)) {
            if (!confirm(`Projects with more than ${next.max_versions} versions will lose their oldest versions. Continue?`)) return;
        }
        saving = true;
        message = null;
        try {
            const res = await fetch(ENDPOINT, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(next) });
            if (res.ok) {
                const data = await res.json();
                apply(data);
                message = { kind: 'success', text: removalSummary(data.removed_versions) };
            } else {
                message = { kind: 'error', text: (await res.text()) || 'Failed to save the settings.' };
            }
        } catch {
            message = { kind: 'error', text: 'Network error.' };
        }
        saving = false;
    }

    onMount(async () => {
        const res = await fetch(ENDPOINT);
        if (res.ok) apply(await res.json());
    });
</script>

{#if draft}
    <SettingsCard title="Project version history" description="A project version is a snapshot of every file in the project. Files that did not change are stored once.">
        <SettingsRow label="Automatic versions" description="Save a version when someone who changed a file leaves the project. People can always save a version themselves.">
            <ToggleSwitch label="Automatic versions" bind:checked={draft.automatic_versions} />
        </SettingsRow>
        <SettingsRow label="Maximum versions per project" description="When a project goes over the limit, its oldest versions are deleted. Use 0 to keep every version." forId="project-max-versions">
            <input id="project-max-versions" type="number" min="0" bind:value={draft.max_versions} class="{inputClass} !w-32 text-right tabular-nums" />
        </SettingsRow>
        <SettingsRow label="Largest file in a version (MB)" description="Bigger files are left out of versions and are kept as they are when a version is restored. Use 0 for no limit." forId="project-max-file">
            <input id="project-max-file" type="number" min="0" bind:value={draft.max_file_mb} class="{inputClass} !w-32 text-right tabular-nums" />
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
