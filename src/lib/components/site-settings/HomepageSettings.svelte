<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';
    import HomepagePreview from './HomepagePreview.svelte';
    import HtmlCodeEditor from '#lib/components/site/HtmlCodeEditor.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { buildHomepage, fetchHomepage, fetchHomepageSettings, saveHomepageSettings, STARTER_HOMEPAGE, type HomepageSettings } from '#lib/ts/site/homepage';

    const PREVIEW_DELAY_MS = 300;
    const TEMPLATE_HELP = 'Write {{data.site.name}} for a value, {{#if ...}}{{else}}{{/if}} and {{#unless ...}} for conditions, and {{#each ...}}{{this.name}}{{/each}} for lists. Values are shown as text, so they cannot add HTML.';

    let settings = $state<HomepageSettings | null>(null);
    let saved = $state('');
    let data = $state<unknown>(null);
    let preview = $state({ html: '', error: null as string | null });
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(!!settings && JSON.stringify(settings) !== saved);
    let fields = $derived(flatten(data, 'data'));

    function flatten(value: unknown, path: string): { path: string; value: string }[] {
        if (Array.isArray(value)) return [{ path, value: `list of ${value.length}, use {{#each ${path}}}` }, ...(value[0] !== undefined ? flatten(value[0], 'this') : [])];
        if (value !== null && typeof value === 'object') return Object.entries(value).flatMap(([key, child]) => flatten(child, `${path}.${key}`));
        return [{ path, value: value === null || value === undefined ? '' : String(value) }];
    }

    $effect(() => {
        const template = settings?.html ?? '';
        const values = data;
        const timer = setTimeout(() => (preview = buildHomepage(template, values)), PREVIEW_DELAY_MS);
        return () => clearTimeout(timer);
    });

    async function save() {
        if (!settings) return;
        saving = true;
        message = null;
        try {
            settings = await saveHomepageSettings(settings);
            saved = JSON.stringify(settings);
            message = { kind: 'success', text: 'Homepage saved.' };
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        saving = false;
    }

    onMount(async () => {
        try {
            settings = await fetchHomepageSettings();
            saved = JSON.stringify(settings);
            data = (await fetchHomepage()).data;
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
    });
</script>

<SettingsHeader
    title="Homepage"
    description="Replace the page at this server's address with your own HTML and CSS. Scripts are removed."
    icon="mdi:home-edit-outline"
/>

{#if settings}
    <div class="space-y-6">
        <SettingsCard title="Page">
            <SettingsRow label="Use a custom homepage" description="When this is off, visitors go straight to sign in, or to their drive.">
                <ToggleSwitch label="Use a custom homepage" bind:checked={settings.enabled} />
            </SettingsRow>
            <SettingsRow label="Signed-in visitors" description="Where people who are already signed in go when they open the server's address." forId="homepage-signed-in">
                <select id="homepage-signed-in" bind:value={settings.signed_in} disabled={!settings.enabled} class="{inputClass} !w-auto">
                    <option value="drive">Their drive</option>
                    <option value="homepage">The homepage</option>
                </select>
            </SettingsRow>
            {#snippet footer()}
                {#if message}
                    <p class="mr-auto text-xs font-medium {message.kind === 'success' ? 'text-[var(--color-success)]' : 'text-[var(--color-danger)]'}">{message.text}</p>
                {/if}
                <button onclick={() => settings && (settings.html = STARTER_HOMEPAGE)} class={secondaryButtonClass}>Use starter page</button>
                <button onclick={save} disabled={!hasChanges || saving || !!preview.error} class={primaryButtonClass}>
                    <Icon icon={saving ? 'mdi:loading' : 'mdi:content-save-outline'} class={saving ? 'animate-spin' : ''} />
                    {saving ? 'Saving...' : 'Save homepage'}
                </button>
            {/snippet}
        </SettingsCard>

        <div class="flex flex-col gap-6">
            <div class="flex flex-col gap-2">
                <p class="text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">HTML and CSS</p>
                <HtmlCodeEditor bind:value={settings.html} label="Homepage HTML and CSS" />
                {#if preview.error}
                    <p class="text-xs text-[var(--color-danger)]" role="alert">{preview.error}</p>
                {/if}
            </div>
            <div class="flex flex-col gap-2">
                <p class="text-xs font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Preview</p>
                <HomepagePreview html={preview.html} />
            </div>
        </div>

        <SettingsCard title="Data you can use" description={TEMPLATE_HELP}>
            <table class="w-full table-fixed text-xs">
                <tbody>
                    {#each fields as field (field.path)}
                        <tr class="border-b border-[var(--color-line)] last:border-b-0">
                            <td class="w-1/2 py-1.5 pl-5 font-mono text-[var(--color-ink)]">{`{{${field.path}}}`}</td>
                            <td class="truncate py-1.5 pr-5 text-[var(--color-ink-muted)]">{field.value}</td>
                        </tr>
                    {/each}
                </tbody>
            </table>
        </SettingsCard>
    </div>
{:else if message}
    <p class="text-sm text-[var(--color-danger)]">{message.text}</p>
{/if}
