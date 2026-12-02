<script lang="ts">
    import { dangerButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { userStore } from '#lib/ts/account/auth';
    import { deleteTeam, removeTeamMember, type TeamDetail } from '#lib/ts/account/workspace';

    let { team, onLeft }: { team: TeamDetail; onLeft: () => void } = $props();

    let confirming = $state(false);
    let typedName = $state('');
    let busy = $state(false);
    let error = $state('');

    let isOwner = $derived(team.role === 'owner');

    async function confirm() {
        busy = true;
        error = '';
        try {
            if (isOwner) await deleteTeam(team.id);
            else await removeTeamMember(team.id, $userStore?.id ?? '');
            onLeft();
        } catch (err) {
            error = (err as Error).message;
        }
        busy = false;
    }

    function cancel() {
        confirming = false;
        typedName = '';
    }
</script>

<div class="space-y-3 rounded-md border border-[var(--color-danger)]/30 p-4">
    <div>
        <p class="text-sm font-semibold text-[var(--color-ink)]">{isOwner ? 'Delete team' : 'Leave team'}</p>
        <p class="mt-1 text-xs text-[var(--color-ink-muted)]">
            {isOwner
                ? 'Deletes the team and everything in its drive for good. This skips the trash. To leave instead, make someone else the owner under Members first.'
                : 'You lose access to everything in this team until someone adds you again. The work you made here stays with the team.'}
        </p>
    </div>
    {#if confirming && isOwner}
        <label class="block text-xs text-[var(--color-ink-muted)]">
            Type {team.name} to confirm
            <input type="text" bind:value={typedName} autocomplete="off" class="mt-1 w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm text-[var(--color-ink)] focus:border-[var(--color-danger)] focus:outline-none" />
        </label>
    {/if}
    {#if error}
        <p class="text-xs text-[var(--color-danger)]">{error}</p>
    {/if}
    <div class="flex justify-end gap-2">
        {#if confirming}
            <button onclick={cancel} class="{secondaryButtonClass} !px-3 !py-1.5 !text-xs">Cancel</button>
            <button onclick={confirm} disabled={busy || (isOwner && typedName.trim() !== team.name)} class={dangerButtonClass}>{isOwner ? 'Delete for good' : 'Yes, leave'}</button>
        {:else}
            <button onclick={() => (confirming = true)} class={dangerButtonClass}>{isOwner ? 'Delete team' : 'Leave team'}</button>
        {/if}
    </div>
</div>
