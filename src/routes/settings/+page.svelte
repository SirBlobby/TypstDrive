<script lang="ts">
    import { brandingStore } from '#lib/ts/themes/branding';
    import { goto } from '$app/navigation';
    import { page } from '$app/state';
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { userStore, signOut } from '#lib/ts/account/auth';
    import SettingsSidebar from '#lib/components/settings/SettingsSidebar.svelte';
    import AccountSection from '#lib/components/settings/sections/AccountSection.svelte';
    import AppearanceSection from '#lib/components/settings/sections/AppearanceSection.svelte';
    import EditorSection from '#lib/components/settings/sections/EditorSection.svelte';
    import FontsSection from '#lib/components/settings/sections/FontsSection.svelte';
    import SnippetsSection from '#lib/components/settings/sections/SnippetsSection.svelte';
    import NotificationsSection from '#lib/components/settings/sections/NotificationsSection.svelte';
    import WebhooksSection from '#lib/components/settings/sections/WebhooksSection.svelte';
    import BackupsSection from '#lib/components/settings/sections/BackupsSection.svelte';
    import StorageSection from '#lib/components/settings/sections/StorageSection.svelte';
    import ApiKeysSection from '#lib/components/settings/sections/ApiKeysSection.svelte';
    import DevicesSection from '#lib/components/settings/sections/DevicesSection.svelte';
    import PublicLinksSection from '#lib/components/settings/sections/PublicLinksSection.svelte';
    import CitationsSection from '#lib/components/settings/sections/CitationsSection.svelte';
    import GitSection from '#lib/components/settings/sections/GitSection.svelte';
    import SecuritySection from '#lib/components/settings/sections/SecuritySection.svelte';

    const navItems = [
        { id: 'account', label: 'Account', icon: 'mdi:account-outline' },
        { id: 'security', label: 'Security', icon: 'mdi:shield-lock-outline' },
        { id: 'notifications', label: 'Notifications', icon: 'mdi:bell-outline' },
        { id: 'appearance', label: 'Appearance', icon: 'mdi:palette-outline' },
        { id: 'editor', label: 'Editor', icon: 'mdi:code-braces' },
        { id: 'snippets', label: 'Snippets', icon: 'mdi:text-box-plus-outline' },
        { id: 'fonts', label: 'Fonts', icon: 'mdi:format-font' },
        { id: 'storage', label: 'Storage', icon: 'mdi:harddisk' },
        { id: 'backups', label: 'Backups', icon: 'mdi:cloud-upload-outline' },
        { id: 'public-links', label: 'Public Links', icon: 'mdi:earth' },
        { id: 'citations', label: 'Citations', icon: 'ph:quotes' },
        { id: 'git', label: 'Git', icon: 'mdi:git' },
        { id: 'api-keys', label: 'API Keys', icon: 'mdi:key-outline' },
        { id: 'webhooks', label: 'Webhooks', icon: 'mdi:webhook' },
        { id: 'devices', label: 'Devices', icon: 'mdi:devices' }
    ];

    const requestedSection = page.url.searchParams.get('section');
    let activeSection = $state(navItems.some((item) => item.id === requestedSection) ? requestedSection! : 'account');

    async function logout() {
        await signOut();
        goto('/login');
    }

    onMount(() => {
        if (!$userStore) goto('/login');
    });
</script>

<svelte:head>
    <title>Settings - {$brandingStore.site_name}</title>
    <meta name="description" content={`Manage your ${$brandingStore.site_name} settings.`} />
</svelte:head>

<div class="h-screen flex flex-col">
    <nav class="bg-[var(--color-surface)] border-b border-[var(--color-line)] px-6 py-3 flex justify-between items-center z-10 flex-shrink-0">
        <h1 class="text-lg font-semibold text-[var(--color-ink)] flex items-center gap-2">
            <Icon icon="mdi:cog-outline" class="text-[var(--color-accent)] text-2xl" />
            Settings
        </h1>
        <button onclick={() => goto('/drive')} class="text-sm font-medium text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] transition-colors border border-[var(--color-line)] hover:bg-[var(--color-surface-sunken)] px-3 py-1.5 rounded-md flex items-center gap-2">
            <Icon icon="mdi:arrow-left" class="text-lg" />
            Back to Drive
        </button>
    </nav>

    <div class="flex flex-1 min-h-0">
        <SettingsSidebar {navItems} {activeSection} onSelect={(id) => (activeSection = id)} onLogout={logout} />

        <main class="flex-1 min-w-0 overflow-y-auto bg-[var(--color-surface-muted)] px-4 py-8 sm:px-8 lg:px-12">
            {#if $userStore}
                {#if activeSection === 'account'}
                    <AccountSection />
                {:else if activeSection === 'security'}
                    <SecuritySection />
                {:else if activeSection === 'appearance'}
                    <AppearanceSection />
                {:else if activeSection === 'editor'}
                    <EditorSection />
                {:else if activeSection === 'backups'}
                    <BackupsSection />
                {:else if activeSection === 'webhooks'}
                    <WebhooksSection />
                {:else if activeSection === 'notifications'}
                    <NotificationsSection />
                {:else if activeSection === 'snippets'}
                    <SnippetsSection />
                {:else if activeSection === 'fonts'}
                    <FontsSection />
                {:else if activeSection === 'storage'}
                    <StorageSection />
                {:else if activeSection === 'public-links'}
                    <PublicLinksSection />
                {:else if activeSection === 'citations'}
                    <CitationsSection />
                {:else if activeSection === 'git'}
                    <GitSection />
                {:else if activeSection === 'api-keys'}
                    <ApiKeysSection />
                {:else if activeSection === 'devices'}
                    <DevicesSection />
                {/if}
            {/if}
        </main>
    </div>
</div>
