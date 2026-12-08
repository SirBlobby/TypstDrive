<script lang="ts">
    import { goto } from '$app/navigation';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import Modal from '#lib/components/Modal.svelte';

    let { folderId, onClose }: { folderId: string | null; onClose: () => void } = $props();

    let file = $state<File | null>(null);
    let language = $state<'typst' | 'latex'>('typst');
    let busy = $state(false);
    let errorMessage = $state('');

    let isNotion = $derived(file?.name.toLowerCase().endsWith('.zip') ?? false);

    async function submit(event: SubmitEvent) {
        event.preventDefault();
        if (!file) return;
        busy = true;
        errorMessage = '';
        const form = new FormData();
        form.append('language', isNotion ? 'typst' : language);
        if (folderId) form.append('folder_id', folderId);
        form.append('file', file);
        try {
            const res = await fetch('/api/projects/import-document', { method: 'POST', body: form });
            if (!res.ok) throw new Error((await res.text()) || 'The import failed');
            const project = await res.json();
            onClose();
            goto(`/project/${project.id}`);
        } catch (error) {
            errorMessage = (error as Error).message;
        }
        busy = false;
    }
</script>

<Modal title="Import a document" icon="mdi:file-import-outline" width="max-w-md" onclose={onClose}>
    <form id="document-import-form" onsubmit={submit} class="flex flex-col gap-3 text-sm text-[var(--color-ink)]">
        <p class="text-xs text-[var(--color-ink-muted)]">
            A Word file (.docx) becomes a project with its pictures. For Google Docs, choose File, Download, Microsoft Word first. A Notion export (.zip, exported as Markdown and CSV) becomes a project with a Typst file for each page.
        </p>
        <input type="file" accept=".docx,.zip" required onchange={(event) => (file = event.currentTarget.files?.[0] ?? null)} class="text-sm" />
        {#if file && !isNotion}
            <fieldset class="flex gap-4">
                <legend class="mb-1 text-xs font-medium text-[var(--color-ink-muted)]">Convert to</legend>
                <label class="flex items-center gap-1.5"><input type="radio" bind:group={language} value="typst" /> Typst</label>
                <label class="flex items-center gap-1.5"><input type="radio" bind:group={language} value="latex" /> LaTeX</label>
            </fieldset>
        {/if}
        {#if errorMessage}
            <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
        {/if}
    </form>
    {#snippet footer()}
        <button type="button" onclick={onClose} class="rounded-md px-3 py-1.5 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Cancel</button>
        <button type="submit" form="document-import-form" disabled={!file || busy} class="flex items-center gap-1.5 rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white disabled:opacity-50">
            {#if busy}<Icon icon="mdi:loading" class="animate-spin" />{/if}
            {busy ? 'Importing...' : 'Import'}
        </button>
    {/snippet}
</Modal>
