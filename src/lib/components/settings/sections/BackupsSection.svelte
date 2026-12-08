<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import BackupForm from '#lib/components/settings/backups/BackupForm.svelte';
    import { userStore } from '#lib/ts/account/auth';
    import { refreshTeams, teamsStore } from '#lib/ts/account/workspace';
    import { formatTimestamp } from '#lib/ts/drive/item-info';
    import { primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import {
        createBackupTarget,
        deleteBackupTarget,
        describeLocation,
        fetchBackupTargets,
        runBackupNow,
        updateBackupTarget,
        type BackupDraft,
        type BackupTarget
    } from '#lib/ts/integrations/backups';

    let targets = $state<BackupTarget[]>([]);
    let editing = $state<BackupTarget | null>(null);
    let creating = $state(false);
    let message = $state('');

    let owners = $derived([
        { id: $userStore?.id ?? '', label: 'Your drive' },
        ...$teamsStore.filter((team) => team.role !== 'viewer').map((team) => ({ id: team.id, label: team.name }))
    ]);

    async function reload() {
        targets = await fetchBackupTargets().catch(() => []);
    }

    onMount(() => {
        reload();
        refreshTeams().catch(() => {});
    });

    async function save(draft: BackupDraft) {
        if (editing) await updateBackupTarget(editing.id, draft);
        else await createBackupTarget(draft);
        editing = null;
        creating = false;
        await reload();
    }

    async function runNow(target: BackupTarget) {
        message = '';
        await runBackupNow(target.id).catch((error) => (message = error.message));
        message = message || `Backing up to ${target.name}. This page shows the result when you open it again.`;
    }

    async function remove(target: BackupTarget) {
        await deleteBackupTarget(target.id).catch((error) => (message = error.message));
        await reload();
    }

    function blankDraft(): BackupDraft {
        return { account_id: $userStore?.id ?? '', name: '', kind: 'webdav', location: '', username: '', secret: '', schedule: 'weekly', keep_count: 4 };
    }
</script>

<SettingsHeader title="Backups" description="Keep a copy of your drive outside this server, or download it all at once." icon="mdi:cloud-upload-outline" />

<SettingsCard title="Download everything">
    <SettingsRow label="Your whole drive as a ZIP" description="Documents as .typ and .tex files, projects as folders, drawings as .excalidraw files and uploads as they are. Switch to a team space first to download the team's drive.">
        <a href="/api/drive/download" download class={secondaryButtonClass}><Icon icon="mdi:download" class="text-base" /> Download ZIP</a>
    </SettingsRow>
</SettingsCard>

<div class="mb-4 mt-6 flex items-center justify-between">
    <h3 class="text-sm font-semibold text-[var(--color-ink)]">Automatic backups</h3>
    <button onclick={() => (creating = true)} class={primaryButtonClass}><Icon icon="mdi:plus" class="text-base" /> New backup</button>
</div>

{#if message}<p class="mb-3 text-sm text-[var(--color-ink-muted)]">{message}</p>{/if}

{#if targets.length === 0}
    <p class="rounded-md border border-dashed border-[var(--color-line)] p-6 text-center text-sm text-[var(--color-ink-muted)]">No automatic backups yet. Add a Nextcloud folder or an S3 bucket.</p>
{:else}
    <ul class="divide-y divide-[var(--color-line)] rounded-md border border-[var(--color-line)] bg-[var(--color-surface)]">
        {#each targets as target (target.id)}
            <li class="flex items-center gap-3 px-4 py-3">
                <Icon icon={target.kind === 's3' ? 'mdi:bucket-outline' : 'mdi:folder-network-outline'} class="text-xl text-[var(--color-ink-muted)]" />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-medium text-[var(--color-ink)]">{target.name} <span class="font-normal text-[var(--color-ink-muted)]">· {target.owner_name ?? 'Your drive'} · {target.schedule === 'daily' ? 'every day' : 'every week'}, keeps {target.keep_count}</span></p>
                    <p class="truncate text-xs text-[var(--color-ink-muted)]">{describeLocation(target)}</p>
                    <p class="truncate text-xs {target.last_status?.startsWith('Failed') ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}">
                        {target.last_run_at ? `${formatTimestamp(target.last_run_at)}: ${target.last_status}` : 'Not run yet'}
                    </p>
                </div>
                <button onclick={() => runNow(target)} class="rounded px-2 py-1 text-xs text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Back up now</button>
                <button onclick={() => (editing = target)} class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]" aria-label={`Edit ${target.name}`}><Icon icon="mdi:pencil-outline" class="text-base" /></button>
                <button onclick={() => remove(target)} class="rounded p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-danger)]" aria-label={`Delete ${target.name}`}><Icon icon="mdi:trash-can-outline" class="text-base" /></button>
            </li>
        {/each}
    </ul>
{/if}

{#if creating || editing}
    <BackupForm
        draft={editing ? { account_id: editing.account_id, name: editing.name, kind: editing.kind, location: editing.location, username: editing.username ?? '', secret: '', schedule: editing.schedule, keep_count: editing.keep_count } : blankDraft()}
        {owners}
        editing={editing !== null}
        onSave={save}
        onClose={() => { creating = false; editing = null; }}
    />
{/if}
