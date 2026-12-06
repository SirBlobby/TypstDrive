<script lang="ts">
    import { onMount } from 'svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';

    const POLICY_URL = '/api/admin/people-policy';

    let enabled = $state<boolean | null>(null);
    let error = $state('');

    async function readPolicy(response: Response) {
        if (!response.ok) throw new Error((await response.text().catch(() => '')) || 'Request failed');
        const policy: { suggestions_enabled: boolean } = await response.json();
        enabled = policy.suggestions_enabled;
    }

    async function save(value: boolean) {
        error = '';
        try {
            await readPolicy(await fetch(POLICY_URL, { method: 'PUT', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ suggestions_enabled: value }) }));
        } catch (err) {
            error = (err as Error).message;
        }
    }

    onMount(async () => {
        try {
            await readPolicy(await fetch(POLICY_URL));
        } catch (err) {
            error = (err as Error).message;
        }
    });
</script>

<SettingsHeader
    title="People Search"
    description="Suggestions when someone shares an item or adds a team member."
    icon="mdi:account-search-outline"
/>

{#if error}
    <p class="text-sm text-[var(--color-danger)]" role="alert">{error}</p>
{/if}
{#if enabled !== null}
    <SettingsCard title="Suggestions">
        <SettingsRow label="Suggest people" description="Shows people someone already shares with, has shared with them, or is in a team with, searchable by name and email. Anyone else is only found by typing their complete email address. When this is off, people type the full email address.">
            <ToggleSwitch label="Suggest people" checked={enabled} onchange={save} />
        </SettingsRow>
    </SettingsCard>
{/if}
