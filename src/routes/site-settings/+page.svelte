<script lang="ts">
    import { brandingStore } from '#lib/ts/themes/branding';
    import { onMount } from 'svelte';
    import { goto } from '$app/navigation';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { userStore, signOut } from '#lib/ts/account/auth';
    import SettingsSidebar from '#lib/components/settings/SettingsSidebar.svelte';
    import UserManagement from '#lib/components/site-settings/UserManagement.svelte';
    import ApiAccessSettings from '#lib/components/site-settings/ApiAccessSettings.svelte';
    import RegistrationSettings from '#lib/components/site-settings/RegistrationSettings.svelte';
    import StorageSettings from '#lib/components/site-settings/StorageSettings.svelte';
    import PackageSettings from '#lib/components/site-settings/PackageSettings.svelte';
    import PublicLinkSettings from '#lib/components/site-settings/PublicLinkSettings.svelte';
    import CitationSettings from '#lib/components/site-settings/CitationSettings.svelte';
    import LatexSettings from '#lib/components/site-settings/LatexSettings.svelte';
    import LanguageServerSettings from '#lib/components/site-settings/LanguageServerSettings.svelte';
    import LivePreviewSettings from '#lib/components/site-settings/LivePreviewSettings.svelte';
    import ZipImportSettings from '#lib/components/site-settings/ZipImportSettings.svelte';
    import FontSettings from '#lib/components/site-settings/FontSettings.svelte';
    import HomepageSettings from '#lib/components/site-settings/HomepageSettings.svelte';
    import PeopleSearchSettings from '#lib/components/site-settings/PeopleSearchSettings.svelte';
    import GitSettings from '#lib/components/site-settings/GitSettings.svelte';
    import ServerSettings from '#lib/components/site-settings/ServerSettings.svelte';
    import AuthenticationSettings from '#lib/components/site-settings/AuthenticationSettings.svelte';
    import EmailSettings from '#lib/components/site-settings/EmailSettings.svelte';
    import TeamSettings from '#lib/components/site-settings/TeamSettings.svelte';
    import BrandingSettings from '#lib/components/site-settings/BrandingSettings.svelte';
    import ThemeSettings from '#lib/components/site-settings/ThemeSettings.svelte';
    import AuditLog from '#lib/components/site-settings/AuditLog.svelte';
    import PerformanceSettings from '#lib/components/site-settings/PerformanceSettings.svelte';
    import AboutSettings from '#lib/components/site-settings/AboutSettings.svelte';

    const navItems = [
        {
            id: 'people',
            label: 'People',
            icon: 'mdi:account-group-outline',
            children: [
                { id: 'users', label: 'Users', icon: 'mdi:account-multiple-outline' },
                { id: 'accounts', label: 'Accounts', icon: 'mdi:account-cog-outline' },
                { id: 'teams', label: 'Team Spaces', icon: 'mdi:account-supervisor-outline' },
                { id: 'people-search', label: 'People Search', icon: 'mdi:account-search-outline' }
            ]
        },
        {
            id: 'security',
            label: 'Security',
            icon: 'mdi:shield-lock-outline',
            children: [
                { id: 'authentication', label: 'Authentication', icon: 'mdi:shield-key-outline' },
                { id: 'email', label: 'Email', icon: 'mdi:email-outline' },
                { id: 'audit-log', label: 'Audit Log', icon: 'mdi:clipboard-text-clock-outline' }
            ]
        },
        {
            id: 'content',
            label: 'Content',
            icon: 'mdi:folder-multiple-outline',
            children: [
                { id: 'storage', label: 'Storage', icon: 'mdi:harddisk' },
                { id: 'fonts', label: 'Fonts', icon: 'mdi:format-font' },
                { id: 'packages', label: 'Packages', icon: 'mdi:package-variant-closed' },
                { id: 'public-links', label: 'Public Links', icon: 'mdi:earth' },
                { id: 'citations', label: 'Citations', icon: 'ph:quotes' },
                { id: 'latex', label: 'LaTeX', icon: 'mdi:sigma' },
                { id: 'language-server', label: 'Editor Suggestions', icon: 'mdi:lightbulb-on-outline' },
                { id: 'live-preview', label: 'Live Preview', icon: 'mdi:lightning-bolt-outline' },
                { id: 'zip-import', label: 'ZIP Import', icon: 'mdi:folder-zip-outline' },
                { id: 'git', label: 'Git', icon: 'mdi:git' }
            ]
        },
        {
            id: 'appearance',
            label: 'Appearance',
            icon: 'mdi:palette-outline',
            children: [
                { id: 'branding', label: 'Branding', icon: 'mdi:palette-swatch-outline' },
                { id: 'homepage', label: 'Homepage', icon: 'mdi:home-edit-outline' },
                { id: 'themes', label: 'Themes', icon: 'mdi:format-paint' }
            ]
        },
        { id: 'api-access', label: 'API Access', icon: 'mdi:api' },
        {
            id: 'system',
            label: 'System',
            icon: 'mdi:server-outline',
            children: [
                { id: 'server', label: 'Server', icon: 'mdi:server-network' },
                { id: 'performance', label: 'Performance', icon: 'mdi:speedometer' },
                { id: 'about', label: 'About', icon: 'mdi:information-outline' }
            ]
        }
    ];

    let activeSection = $state('users');

    async function logout() {
        await signOut();
        goto('/login');
    }

    onMount(() => {
        if (!$userStore) {
            goto('/login');
        } else if (!$userStore.is_admin) {
            goto('/drive');
        }
    });
</script>

<svelte:head>
    <title>Site Settings - {$brandingStore.site_name}</title>
    <meta name="description" content={`Manage site-wide ${$brandingStore.site_name} settings.`} />
</svelte:head>

<div class="h-screen flex flex-col">
    <nav class="bg-[var(--color-surface)] border-b border-[var(--color-line)] px-6 py-3 flex justify-between items-center z-10 flex-shrink-0">
        <h1 class="text-lg font-semibold text-[var(--color-ink)] flex items-center gap-2">
            <Icon icon="mdi:shield-crown-outline" class="text-amber-500 dark:text-amber-400 text-2xl" />
            Site Settings
        </h1>
        <button onclick={() => goto('/drive')} class="text-sm font-medium text-[var(--color-ink-muted)] hover:text-[var(--color-ink)] transition-colors border border-[var(--color-line)] hover:bg-[var(--color-surface-sunken)] px-3 py-1.5 rounded-md flex items-center gap-2">
            <Icon icon="mdi:arrow-left" class="text-lg" />
            Back to Drive
        </button>
    </nav>

    <div class="flex flex-1 min-h-0">
        <SettingsSidebar {navItems} {activeSection} onSelect={(id) => (activeSection = id)} onLogout={logout} />

        <main class="flex-1 min-w-0 overflow-y-auto bg-[var(--color-surface-muted)] px-4 py-8 sm:px-8 lg:px-12">
            {#if $userStore?.is_admin}
                {#if activeSection === 'users'}
                    <UserManagement />
                {:else if activeSection === 'accounts'}
                    <RegistrationSettings />
                {:else if activeSection === 'authentication'}
                    <AuthenticationSettings />
                {:else if activeSection === 'email'}
                    <EmailSettings />
                {:else if activeSection === 'branding'}
                    <BrandingSettings />
                {:else if activeSection === 'themes'}
                    <ThemeSettings />
                {:else if activeSection === 'teams'}
                    <TeamSettings />
                {:else if activeSection === 'storage'}
                    <StorageSettings />
                {:else if activeSection === 'packages'}
                    <PackageSettings />
                {:else if activeSection === 'public-links'}
                    <PublicLinkSettings />
                {:else if activeSection === 'citations'}
                    <CitationSettings />
                {:else if activeSection === 'latex'}
                    <LatexSettings />
                {:else if activeSection === 'language-server'}
                    <LanguageServerSettings />
                {:else if activeSection === 'live-preview'}
                    <LivePreviewSettings />
                {:else if activeSection === 'zip-import'}
                    <ZipImportSettings />
                {:else if activeSection === 'fonts'}
                    <FontSettings />
                {:else if activeSection === 'homepage'}
                    <HomepageSettings />
                {:else if activeSection === 'people-search'}
                    <PeopleSearchSettings />
                {:else if activeSection === 'git'}
                    <GitSettings />
                {:else if activeSection === 'api-access'}
                    <ApiAccessSettings />
                {:else if activeSection === 'audit-log'}
                    <AuditLog />
                {:else if activeSection === 'server'}
                    <ServerSettings />
                {:else if activeSection === 'performance'}
                    <PerformanceSettings />
                {:else if activeSection === 'about'}
                    <AboutSettings />
                {/if}
            {/if}
        </main>
    </div>
</div>
