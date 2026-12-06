<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import Modal from '#lib/components/Modal.svelte';
    import TeamDangerSettings from './TeamDangerSettings.svelte';
    import TeamGeneralSettings from './TeamGeneralSettings.svelte';
    import TeamMembersSettings from './TeamMembersSettings.svelte';
    import FontLibrary from '#lib/components/fonts/FontLibrary.svelte';
    import { userStore } from '#lib/ts/account/auth';
    import { teamIcon } from '#lib/ts/account/team-icons';
    import { fetchTeam, ROLE_LABELS, type TeamDetail, type TeamMember, type TeamSummary } from '#lib/ts/account/workspace';

    type Tab = 'general' | 'members' | 'fonts' | 'danger';

    let { teamId, onClose, onChanged, onLeft }: {
        teamId: string;
        onClose: () => void;
        onChanged: () => void;
        onLeft: () => void;
    } = $props();

    let team = $state<TeamDetail | null>(null);
    let activeTab = $state<Tab>('general');
    let error = $state('');

    let canManage = $derived(team?.role === 'owner' || team?.role === 'admin');
    let tabs = $derived<{ id: Tab; label: string; icon: string }[]>([
        { id: 'general', label: 'General', icon: 'mdi:cog-outline' },
        { id: 'members', label: 'Members', icon: 'mdi:account-multiple-outline' },
        { id: 'fonts', label: 'Fonts', icon: 'mdi:format-font' },
        { id: 'danger', label: team?.role === 'owner' ? 'Delete' : 'Leave', icon: team?.role === 'owner' ? 'mdi:trash-can-outline' : 'mdi:logout' }
    ]);

    let subtitle = $derived(
        team ? `${team.members.length} ${team.members.length === 1 ? 'member' : 'members'} · Your role: ${ROLE_LABELS[team.role]}` : undefined
    );

    function tabClass(id: Tab) {
        if (activeTab !== id) return 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]';
        if (id === 'danger') return 'bg-[var(--color-danger)]/10 font-medium text-[var(--color-danger)]';
        return 'bg-[var(--color-accent-soft)] font-medium text-[var(--color-accent)]';
    }

    function settingsSaved(summary: TeamSummary) {
        if (team) team = { ...team, ...summary };
        onChanged();
    }

    function membersChanged(members: TeamMember[]) {
        if (!team) return;
        const ownRole = members.find((member) => member.user_id === $userStore?.id)?.role ?? team.role;
        team = { ...team, members, member_count: members.length, role: ownRole };
        onChanged();
    }

    onMount(async () => {
        try {
            team = await fetchTeam(teamId);
        } catch (err) {
            error = (err as Error).message;
        }
    });
</script>

<Modal title={team?.name ?? 'Team settings'} description={subtitle} icon={teamIcon(team?.icon)} width="max-w-3xl" onclose={onClose}>
    {#if !team}
        <p class="text-sm text-[var(--color-ink-muted)]">{error || 'Loading team...'}</p>
    {:else}
        <div class="flex flex-col gap-5 sm:min-h-[28rem] sm:flex-row sm:gap-6">
            <div role="tablist" aria-label="Team settings" class="flex flex-shrink-0 gap-1 overflow-x-auto sm:sticky sm:top-0 sm:w-44 sm:flex-col sm:self-start">
                {#each tabs as tab (tab.id)}
                    <button
                        role="tab"
                        aria-selected={activeTab === tab.id}
                        onclick={() => (activeTab = tab.id)}
                        class="flex items-center gap-2.5 rounded-md px-3 py-2 text-left text-sm transition-colors {tabClass(tab.id)}"
                    >
                        <Icon icon={tab.icon} class="block flex-shrink-0 text-lg" />
                        <span class="flex-1">{tab.label}</span>
                        {#if tab.id === 'members'}
                            <span class="rounded-full bg-[var(--color-surface-sunken)] px-2 py-1 text-xs leading-none tabular-nums text-[var(--color-ink-muted)]">{team.members.length}</span>
                        {/if}
                    </button>
                {/each}
            </div>

            <div class="min-w-0 flex-1">
                <div class={activeTab === 'general' ? '' : 'hidden'}>
                    <TeamGeneralSettings {team} {canManage} onSaved={settingsSaved} />
                </div>
                {#if activeTab === 'members'}
                    <TeamMembersSettings {team} {canManage} onMembersChanged={membersChanged} />
                {:else if activeTab === 'fonts'}
                    <FontLibrary library={team.id} emptyText={canManage ? 'This team has no fonts yet. Fonts added here work in all of the team\'s documents and projects.' : 'This team has no fonts yet. Owners and admins can add them.'} />
                {:else if activeTab === 'danger'}
                    <TeamDangerSettings {team} {onLeft} />
                {/if}
            </div>
        </div>
    {/if}
</Modal>
