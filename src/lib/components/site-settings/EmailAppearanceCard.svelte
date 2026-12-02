<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { builtinThemeNames } from '#lib/ts/themes/builtin-palettes';
    import { customThemesStore, themeKey } from '#lib/ts/themes/custom';
    import {
        emailModes,
        fetchEmailAppearance,
        previewEmail,
        sampleMessages,
        saveEmailAppearance,
        type EmailAppearance,
        type EmailPreview,
        type SampleMessage
    } from '#lib/ts/account/email-appearance';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';

    let appearance = $state<EmailAppearance | null>(null);
    let saved = $state<EmailAppearance | null>(null);
    let sample = $state<SampleMessage>('email_verification');
    let preview = $state<EmailPreview | null>(null);
    let previewError = $state('');
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(!!appearance && !!saved && (appearance.theme !== saved.theme || appearance.mode !== saved.mode));

    function apply(value: EmailAppearance) {
        appearance = { ...value };
        saved = { ...value };
    }

    async function save() {
        if (!appearance) return;
        saving = true;
        message = null;
        try {
            apply(await saveEmailAppearance(appearance));
            message = { kind: 'success', text: 'Settings saved.' };
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        saving = false;
    }

    $effect(() => {
        if (!appearance) return;
        let outdated = false;
        previewEmail({ theme: appearance.theme, mode: appearance.mode }, sample)
            .then((result) => {
                if (outdated) return;
                preview = result;
                previewError = '';
            })
            .catch((err) => {
                if (!outdated) previewError = (err as Error).message;
            });
        return () => {
            outdated = true;
        };
    });

    onMount(async () => {
        try {
            apply(await fetchEmailAppearance());
        } catch (err) {
            previewError = (err as Error).message;
        }
    });
</script>

<SettingsCard title="Email theme" description="Colors for every email this server sends. The accent color from Branding is used instead of the theme's when one is set.">
    {#if appearance}
        <SettingsRow label="Theme" forId="email-theme">
            <select id="email-theme" bind:value={appearance.theme} class={inputClass}>
                <optgroup label="Built-in themes">
                    {#each builtinThemeNames as name (name)}
                        <option value={name}>{name}</option>
                    {/each}
                </optgroup>
                {#if $customThemesStore.site.length > 0}
                    <optgroup label="Site themes">
                        {#each $customThemesStore.site as theme (theme.id)}
                            <option value={themeKey('site', theme.id)}>{theme.name}</option>
                        {/each}
                    </optgroup>
                {/if}
            </select>
        </SettingsRow>
        <SettingsRow label="Light or dark" description="Some email apps ignore this and choose their own." forId="email-mode">
            <select id="email-mode" bind:value={appearance.mode} class={inputClass}>
                {#each emailModes as mode (mode.value)}
                    <option value={mode.value}>{mode.label}</option>
                {/each}
            </select>
        </SettingsRow>
        <SettingsRow label="Preview" description="Example content, not sent to anyone." forId="email-sample">
            <select id="email-sample" bind:value={sample} class={inputClass}>
                {#each sampleMessages as option (option.value)}
                    <option value={option.value}>{option.label}</option>
                {/each}
            </select>
        </SettingsRow>
    {/if}
    {#if previewError}
        <p class="px-5 py-3 text-xs text-[var(--color-danger)]">{previewError}</p>
    {/if}
    {#if preview}
        <div class="px-5 py-4">
            <p class="mb-2 truncate text-xs text-[var(--color-ink-muted)]">Subject: <span class="text-[var(--color-ink)]">{preview.subject}</span></p>
            <iframe title="Email preview" sandbox="" srcdoc={preview.html} class="h-[34rem] w-full rounded-lg border border-[var(--color-line)]"></iframe>
        </div>
    {/if}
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
