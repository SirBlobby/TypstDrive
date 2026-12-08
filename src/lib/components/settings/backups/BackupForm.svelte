<script lang="ts">
    import { untrack } from 'svelte';
    import Modal from '#lib/components/Modal.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { parseS3Location, type BackupDraft } from '#lib/ts/integrations/backups';

    let { draft: initialDraft, owners, editing, onSave, onClose }: {
        draft: BackupDraft;
        owners: { id: string; label: string }[];
        editing: boolean;
        onSave: (draft: BackupDraft) => Promise<void>;
        onClose: () => void;
    } = $props();

    let draft = $state(untrack(() => ({ ...initialDraft })));
    let s3 = $state(untrack(() => parseS3Location(initialDraft.kind === 's3' ? initialDraft.location : '')));
    let webdavUrl = $state(untrack(() => (initialDraft.kind === 'webdav' ? initialDraft.location : '')));
    let saving = $state(false);
    let errorMessage = $state('');

    const fieldClass = 'flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]';

    async function submit(event: SubmitEvent) {
        event.preventDefault();
        saving = true;
        errorMessage = '';
        try {
            await onSave({ ...draft, location: draft.kind === 's3' ? JSON.stringify(s3) : webdavUrl.trim() });
        } catch (error) {
            errorMessage = (error as Error).message;
        }
        saving = false;
    }
</script>

<Modal title={editing ? 'Edit backup' : 'New backup'} icon="mdi:cloud-upload-outline" width="max-w-lg" onclose={onClose}>
    <form id="backup-form" onsubmit={submit} class="flex flex-col gap-3">
        <label class={fieldClass}>Name<input bind:value={draft.name} required maxlength="60" placeholder="Nextcloud" class={inputClass} /></label>
        {#if owners.length > 1 && !editing}
            <label class={fieldClass}>
                What to back up
                <select bind:value={draft.account_id} class={inputClass}>
                    {#each owners as owner (owner.id)}<option value={owner.id}>{owner.label}</option>{/each}
                </select>
            </label>
        {/if}
        <label class={fieldClass}>
            Where
            <select bind:value={draft.kind} class={inputClass}>
                <option value="webdav">WebDAV (Nextcloud, ownCloud, a NAS)</option>
                <option value="s3">S3-compatible (AWS, Backblaze B2, Cloudflare R2, MinIO)</option>
            </select>
        </label>
        {#if draft.kind === 'webdav'}
            <label class={fieldClass}>Folder address<input bind:value={webdavUrl} required type="url" placeholder="https://cloud.example.com/remote.php/dav/files/me/Backups/" class="{inputClass} !max-w-none" /></label>
            <label class={fieldClass}>Username<input bind:value={draft.username} required autocomplete="off" class={inputClass} /></label>
            <label class={fieldClass}>Password or app password<input bind:value={draft.secret} type="password" required={!editing} autocomplete="new-password" placeholder={editing ? 'Leave empty to keep the current one' : ''} class={inputClass} /></label>
        {:else}
            <label class={fieldClass}>Endpoint<input bind:value={s3.endpoint} required type="url" placeholder="https://s3.us-west-002.backblazeb2.com" class="{inputClass} !max-w-none" /></label>
            <div class="flex gap-2">
                <label class="{fieldClass} flex-1">Bucket<input bind:value={s3.bucket} required class={inputClass} /></label>
                <label class="{fieldClass} flex-1">Region<input bind:value={s3.region} placeholder="us-east-1" class={inputClass} /></label>
            </div>
            <label class={fieldClass}>Folder in the bucket<input bind:value={s3.prefix} placeholder="typserif" class={inputClass} /></label>
            <label class={fieldClass}>Access key ID<input bind:value={draft.username} required autocomplete="off" class={inputClass} /></label>
            <label class={fieldClass}>Secret access key<input bind:value={draft.secret} type="password" required={!editing} autocomplete="new-password" placeholder={editing ? 'Leave empty to keep the current one' : ''} class={inputClass} /></label>
        {/if}
        <div class="flex gap-2">
            <label class="{fieldClass} flex-1">
                How often
                <select bind:value={draft.schedule} class={inputClass}><option value="daily">Every day</option><option value="weekly">Every week</option></select>
            </label>
            <label class="{fieldClass} flex-1">Keep the last<input bind:value={draft.keep_count} type="number" min="1" max="60" class={inputClass} /></label>
        </div>
        {#if errorMessage}<p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>{/if}
    </form>
    {#snippet footer()}
        <button type="button" onclick={onClose} class={secondaryButtonClass}>Cancel</button>
        <button type="submit" form="backup-form" disabled={saving} class={primaryButtonClass}>{saving ? 'Saving...' : 'Save backup'}</button>
    {/snippet}
</Modal>
