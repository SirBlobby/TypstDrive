<script lang="ts">
    import { untrack } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import TeamMembersList from './TeamMembersList.svelte';
    import PeoplePicker from '#lib/components/sharing/PeoplePicker.svelte';
    import { addTeamMember, ROLE_DESCRIPTIONS, ROLE_ICONS, ROLE_LABELS, type TeamDetail, type TeamMember, type TeamRole } from '#lib/ts/account/workspace';

    const SEARCH_FROM_MEMBERS = 6;

    let { team, canManage, onMembersChanged }: { team: TeamDetail; canManage: boolean; onMembersChanged: (members: TeamMember[]) => void } = $props();

    let inviteEmail = $state('');
    let inviteRole = $state<Exclude<TeamRole, 'owner'>>(untrack(() => team.default_role ?? 'member'));
    let query = $state('');
    let error = $state('');
    let notice = $state('');
    let adding = $state(false);

    let atMemberLimit = $derived(team.max_members > 0 && team.members.length >= team.max_members);

    async function invite(event: Event) {
        event.preventDefault();
        adding = true;
        error = '';
        notice = '';
        const email = inviteEmail.trim();
        try {
            onMembersChanged(await addTeamMember(team.id, email, inviteRole));
            notice = `${email} was added.`;
            inviteEmail = '';
        } catch (err) {
            error = (err as Error).message;
        }
        adding = false;
    }
</script>

<div class="space-y-5">
    {#if canManage}
        <form onsubmit={invite} class="space-y-1">
            <p class="text-xs font-medium text-[var(--color-ink-muted)]">Add a member</p>
            <div class="flex items-center gap-2 rounded-md border border-[var(--color-line)] p-1.5 focus-within:border-[var(--color-accent)]">
                <Icon icon="mdi:account-plus-outline" class="ml-1 block flex-shrink-0 text-xl text-[var(--color-ink-muted)]" />
                <PeoplePicker
                    bind:value={inviteEmail}
                    exclude={team.members.map((member) => member.email)}
                    placeholder="Name or email"
                    label="Name or email of the person to add"
                    disabled={atMemberLimit}
                    inputClass="bg-transparent px-1 py-1.5 text-sm focus:outline-none"
                />
                <select bind:value={inviteRole} aria-label="Role" class="bg-transparent px-1 text-sm text-[var(--color-ink-muted)] focus:outline-none">
                    {#if team.role === 'owner'}<option value="admin">{ROLE_LABELS.admin}</option>{/if}
                    <option value="member">{ROLE_LABELS.member}</option>
                    <option value="viewer">{ROLE_LABELS.viewer}</option>
                </select>
                <button type="submit" disabled={adding || atMemberLimit} class="rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-medium text-white hover:opacity-90 disabled:opacity-60">Add</button>
            </div>
            <p class="flex items-center gap-1.5 pt-1 text-xs text-[var(--color-ink-muted)]">
                <Icon icon={atMemberLimit ? 'mdi:alert-circle-outline' : ROLE_ICONS[inviteRole]} class="block flex-shrink-0 text-sm" />
                {atMemberLimit ? `This team has reached the limit of ${team.max_members} members.` : `${ROLE_LABELS[inviteRole]}: ${ROLE_DESCRIPTIONS[inviteRole]}.`}
            </p>
        </form>
    {/if}

    <div class="space-y-1.5">
        <p class="text-xs font-medium text-[var(--color-ink-muted)]">Members ({team.members.length}{team.max_members > 0 ? ` of ${team.max_members}` : ''})</p>
        {#if team.members.length >= SEARCH_FROM_MEMBERS}
            <input
                type="search"
                bind:value={query}
                placeholder="Search members"
                aria-label="Search members"
                class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none"
            />
        {/if}
        <TeamMembersList {team} {query} {onMembersChanged} onError={(message) => (error = message)} />
    </div>

    {#if error}
        <p class="text-xs text-[var(--color-danger)]">{error}</p>
    {/if}
    {#if notice}
        <p class="text-xs text-[var(--color-success)]">{notice}</p>
    {/if}
</div>
