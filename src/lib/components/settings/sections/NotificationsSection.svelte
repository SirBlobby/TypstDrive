<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import { inputClass } from '#lib/ts/ui/settings';
    import { fetchNotificationSettings, saveNotificationSettings, type EmailTiming, type NotificationSettings } from '#lib/ts/account/notifications';

    const rows: { key: keyof NotificationSettings; label: string; description: string }[] = [
        { key: 'email_mentions', label: 'Mentions', description: 'Someone writes @ and your name in a comment.' },
        { key: 'email_assignments', label: 'Assigned comments', description: 'Someone assigns a comment to you.' },
        { key: 'email_replies', label: 'Replies', description: 'Someone replies in a thread you wrote in.' },
        { key: 'email_comments', label: 'Comments on your items', description: 'Someone starts a comment thread on your document or project.' },
        { key: 'email_shares', label: 'Shared with you', description: 'Someone shares a document or project with you.' }
    ];
    const timings: { value: EmailTiming; label: string }[] = [
        { value: 'instant', label: 'Right away' },
        { value: 'daily', label: 'In a daily summary' },
        { value: 'off', label: 'No email' }
    ];

    let settings = $state<NotificationSettings | null>(null);
    let message = $state('');

    onMount(async () => {
        settings = await fetchNotificationSettings();
    });

    async function change(key: keyof NotificationSettings, value: EmailTiming) {
        if (!settings) return;
        const previous = settings[key];
        settings[key] = value;
        message = '';
        try {
            await saveNotificationSettings(settings);
        } catch (error) {
            settings[key] = previous;
            message = (error as Error).message;
        }
    }
</script>

<SettingsHeader
    title="Notifications"
    description="The bell in the top bar always shows what happened. Choose which of these also reach you by email. Mute a document or project from its menu to stop all notifications from it."
    icon="mdi:bell-outline"
/>

{#if !settings}
    <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading...</p>
{:else}
    <SettingsCard title="Email">
        {#each rows as row (row.key)}
            <SettingsRow label={row.label} description={row.description} forId={`notify-${row.key}`}>
                <select id={`notify-${row.key}`} value={settings[row.key]} onchange={(event) => change(row.key, event.currentTarget.value as EmailTiming)} class={inputClass}>
                    {#each timings as timing (timing.value)}
                        <option value={timing.value}>{timing.label}</option>
                    {/each}
                </select>
            </SettingsRow>
        {/each}
    </SettingsCard>
    {#if message}
        <p class="mt-2 text-sm text-[var(--color-danger)]">{message}</p>
    {/if}
{/if}
