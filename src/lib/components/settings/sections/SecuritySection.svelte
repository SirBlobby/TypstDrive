<script lang="ts">
    import { takeSignInError } from '#lib/ts/account/sign-in-error';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import ActiveSessions from '#lib/components/settings/security/ActiveSessions.svelte';
    import ConnectedAccounts from '#lib/components/settings/security/ConnectedAccounts.svelte';
    import TwoFactorCard from '#lib/components/settings/security/TwoFactorCard.svelte';
    import AppPasswordsCard from '#lib/components/settings/security/AppPasswordsCard.svelte';

    const signInError = takeSignInError();
</script>

<SettingsHeader
    title="Security"
    description="Protect your account with a second step, and see where you are signed in."
    icon="mdi:shield-lock-outline"
/>

<div class="space-y-6">
    {#if signInError}
        <div class="flex items-center gap-2 rounded-md border border-[var(--color-danger)]/20 bg-[var(--color-danger)]/10 p-3 text-sm text-[var(--color-danger)]">
            <Icon icon="mdi:alert-circle" class="text-lg flex-shrink-0" />
            {signInError}
        </div>
    {/if}
    <TwoFactorCard />
    <AppPasswordsCard />
    <ActiveSessions />
    <ConnectedAccounts />
</div>
