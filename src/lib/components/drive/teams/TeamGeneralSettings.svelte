<script lang="ts">
    import { untrack } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import TeamIconPicker from './TeamIconPicker.svelte';
    import TeamOverviewPanel from './TeamOverviewPanel.svelte';
    import TeamRoleOptions from './TeamRoleOptions.svelte';
    import TeamSettingsSection from './TeamSettingsSection.svelte';
    import { primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { teamIcon } from '#lib/ts/account/team-icons';
    import { updateTeam, type TeamDetail, type TeamSummary } from '#lib/ts/account/workspace';

    let { team, canManage, onSaved }: { team: TeamDetail; canManage: boolean; onSaved: (summary: TeamSummary) => void } = $props();

    const MAX_DESCRIPTION_LENGTH = 300;
    const labelClass = 'block text-xs font-medium text-[var(--color-ink)]';
    const fieldClass =
        'mt-1.5 w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm font-normal text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none';

    function formFor(source: TeamSummary) {
        return {
            name: source.name,
            description: source.description ?? '',
            icon: teamIcon(source.icon),
            color: source.color ?? null,
            namespace: source.namespace ?? '',
            default_role: source.default_role ?? ('member' as const)
        };
    }

    let form = $state(untrack(() => formFor(team)));
    let namespaceLocked = $derived(team.overview.packages > 0);
    let saving = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    let hasChanges = $derived(JSON.stringify(form) !== JSON.stringify(formFor(team)));
    let savedNow = $derived(message?.kind === 'success' && !hasChanges);

    function discard() {
        form = formFor(team);
        message = null;
    }

    async function save(event: Event) {
        event.preventDefault();
        saving = true;
        message = null;
        try {
            const summary = await updateTeam(team.id, { ...form, color: form.color ?? '' });
            onSaved(summary);
            form = formFor(summary);
            message = { kind: 'success', text: 'Settings saved.' };
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        saving = false;
    }
</script>

<div class="space-y-6">
    {#if canManage}
        <form id="team-general-form" onsubmit={save} class="space-y-6">
            <TeamSettingsSection title="Profile" icon="mdi:card-account-details-outline">
                <div class="space-y-4">
                    <TeamIconPicker bind:icon={form.icon} bind:color={form.color}>
                        <label class={labelClass}>
                            Team name
                            <input type="text" required maxlength="80" bind:value={form.name} class={fieldClass} />
                        </label>
                    </TeamIconPicker>
                    <label class={labelClass}>
                        <span class="flex items-center justify-between gap-3">
                            Description
                            <span class="font-normal tabular-nums text-[var(--color-ink-muted)]">{form.description.length}/{MAX_DESCRIPTION_LENGTH}</span>
                        </span>
                        <textarea rows="2" maxlength={MAX_DESCRIPTION_LENGTH} bind:value={form.description} placeholder="What is this team for?" class="{fieldClass} block resize-none"></textarea>
                    </label>
                    <div>
                        <label class={labelClass}>
                            Name space
                            <span class="mt-1.5 flex items-center rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] focus-within:border-[var(--color-accent)] {namespaceLocked ? 'opacity-60' : ''}">
                                <span class="pl-3 text-sm font-normal text-[var(--color-ink-muted)]" aria-hidden="true">@</span>
                                <input
                                    type="text"
                                    required
                                    maxlength="60"
                                    autocomplete="off"
                                    spellcheck="false"
                                    disabled={namespaceLocked}
                                    bind:value={form.namespace}
                                    class="w-full min-w-0 rounded-md bg-transparent py-2 pl-0.5 pr-3 font-mono text-sm font-normal text-[var(--color-ink)] focus:outline-none"
                                />
                            </span>
                        </label>
                        <p class="mt-1.5 text-xs text-[var(--color-ink-muted)]">
                            The team's username for packages. Members publish under it, and others import them as
                            <code class="font-mono">@{form.namespace || 'name'}/package:version</code>.
                            {namespaceLocked
                                ? 'It is fixed now that the team has published packages.'
                                : 'Lowercase letters, digits, - and _. It is fixed once the team publishes its first package.'}
                        </p>
                    </div>
                </div>
            </TeamSettingsSection>
            <hr class="border-[var(--color-line)]" />
            <TeamSettingsSection title="Role for new members" icon="mdi:account-plus-outline">
                <TeamRoleOptions bind:value={form.default_role} />
                <p class="mt-3 text-xs text-[var(--color-ink-muted)]">Picked for you when you add someone. You can still change it.</p>
            </TeamSettingsSection>
        </form>
        <hr class="border-[var(--color-line)]" />
    {:else if team.description}
        <TeamSettingsSection title="About" icon="mdi:information-outline">
            <p class="whitespace-pre-line text-sm text-[var(--color-ink)]">{team.description}</p>
        </TeamSettingsSection>
        <hr class="border-[var(--color-line)]" />
    {/if}

    <TeamOverviewPanel {team} />

    {#if hasChanges}
        <div class="sticky bottom-0 flex flex-wrap items-center justify-end gap-2 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] p-3 shadow-lg">
            <p class="mr-auto text-xs {message?.kind === 'error' ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">
                {message?.kind === 'error' ? message.text : 'You have unsaved changes.'}
            </p>
            <button type="button" onclick={discard} disabled={saving} class="{secondaryButtonClass} !px-3 !py-1.5">Discard</button>
            <button type="submit" form="team-general-form" disabled={saving || !form.name.trim()} class="{primaryButtonClass} !px-3 !py-1.5">
                {#if saving}<Icon icon="mdi:loading" class="animate-spin text-base" />{/if}
                {saving ? 'Saving...' : 'Save changes'}
            </button>
        </div>
    {:else if savedNow}
        <p role="status" class="flex items-center gap-1.5 text-xs font-medium text-[var(--color-success)]">
            <Icon icon="mdi:check-circle-outline" class="text-sm" />
            Settings saved.
        </p>
    {/if}
</div>
