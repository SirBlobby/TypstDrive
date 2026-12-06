<script lang="ts">
    import { onMount } from 'svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';
    import FontLibrary from '#lib/components/fonts/FontLibrary.svelte';
    import { fetchFontAdminPolicy, saveFontAdminPolicy, SERVER_LIBRARY } from '#lib/ts/integrations/font-library';

    let googleEnabled = $state<boolean | null>(null);
    let error = $state('');

    async function setGoogle(enabled: boolean) {
        error = '';
        try {
            googleEnabled = (await saveFontAdminPolicy({ google_enabled: enabled })).google_enabled;
        } catch (err) {
            error = (err as Error).message;
        }
    }

    onMount(async () => {
        try {
            googleEnabled = (await fetchFontAdminPolicy()).google_enabled;
        } catch (err) {
            error = (err as Error).message;
        }
    });
</script>

<SettingsHeader
    title="Fonts"
    description="Fonts added here work in every Typst and LaTeX document and project on this server."
    icon="mdi:format-font"
/>

<div class="space-y-6">
    {#if googleEnabled !== null}
        <SettingsCard title="Google Fonts">
            <SettingsRow label="Allow Google Fonts import" description="The server downloads font files from Google. Turn this off on servers without internet access, or if you do not want to contact Google.">
                <ToggleSwitch label="Allow Google Fonts import" checked={googleEnabled} onchange={setGoogle} />
            </SettingsRow>
        </SettingsCard>
    {/if}
    {#if error}
        <p class="text-sm text-[var(--color-danger)]" role="alert">{error}</p>
    {/if}
    <FontLibrary library={SERVER_LIBRARY} emptyText="No server fonts yet. Fonts added here are available to everyone." />
</div>
