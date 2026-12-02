<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import Modal from '../Modal.svelte';

    let { folderId, onimported, onclose }: { folderId: string | null; onimported: (projectId: string) => void; onclose: () => void } = $props();

    let chosenFile = $state<File | null>(null);
    let importing = $state(false);
    let error = $state('');
    let fileInput = $state<HTMLInputElement | null>(null);

    function chooseFile(event: Event) {
        const input = event.currentTarget as HTMLInputElement;
        chosenFile = input.files?.[0] ?? null;
        error = '';
    }

    async function importArchive() {
        if (!chosenFile || importing) return;
        importing = true;
        error = '';
        const form = new FormData();
        form.append('file', chosenFile);
        if (folderId) form.append('folder_id', folderId);
        try {
            const res = await fetch('/api/projects/import-zip', { method: 'POST', body: form });
            if (!res.ok) {
                error = (await res.text()) || 'The archive could not be imported.';
                return;
            }
            const project = await res.json();
            onimported(project.id);
        } catch {
            error = 'Could not reach the server. Check your connection and try again.';
        } finally {
            importing = false;
        }
    }
</script>

<Modal title="Import from ZIP" icon="mdi:folder-zip-outline" width="max-w-[520px]" {onclose}>
    <div class="flex flex-col gap-3 text-sm">
        <p class="text-[var(--color-ink-muted)]">
            Create a project from a .zip archive, for example one downloaded from GitHub. A folder that holds every file is removed, and hidden files are skipped.
        </p>
        <input type="file" accept=".zip,application/zip" bind:this={fileInput} onchange={chooseFile} class="hidden" />
        <button
            onclick={() => fileInput?.click()}
            disabled={importing}
            class="flex items-center gap-2 rounded-md border border-dashed border-[var(--color-line)] px-3 py-3 text-left text-[var(--color-ink)] transition hover:bg-[var(--color-surface-sunken)] disabled:opacity-50"
        >
            <Icon icon="mdi:folder-zip-outline" class="text-xl text-amber-500" />
            <span class="min-w-0 flex-1 truncate">{chosenFile ? chosenFile.name : 'Choose a .zip file'}</span>
        </button>
        {#if error}
            <p class="text-[var(--color-danger)]">{error}</p>
        {/if}
    </div>

    {#snippet footer()}
        <button onclick={onclose} class="rounded-md border border-[var(--color-line)] px-3 py-1.5 text-xs font-medium text-[var(--color-ink)] transition hover:bg-[var(--color-surface-sunken)]">Cancel</button>
        <button
            onclick={importArchive}
            disabled={!chosenFile || importing}
            class="flex items-center gap-1.5 rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-xs font-semibold text-white transition hover:opacity-90 disabled:opacity-50"
        >
            {#if importing}
                <Icon icon="mdi:loading" class="animate-spin" />
                Importing...
            {:else}
                Import project
            {/if}
        </button>
    {/snippet}
</Modal>
