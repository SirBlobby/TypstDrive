<script lang="ts">
    import { untrack } from 'svelte';
    import Modal from '#lib/components/Modal.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import type { SnippetDraft } from '#lib/ts/editor/snippets';

    let { draft: initialDraft, owners, editing, onSave, onClose }: {
        draft: SnippetDraft;
        owners: { id: string; label: string }[];
        editing: boolean;
        onSave: (draft: SnippetDraft) => Promise<void>;
        onClose: () => void;
    } = $props();

    let draft = $state(untrack(() => ({ ...initialDraft })));
    let saving = $state(false);
    let errorMessage = $state('');

    async function submit(event: SubmitEvent) {
        event.preventDefault();
        saving = true;
        errorMessage = '';
        try {
            await onSave({ ...draft, shortcut: draft.shortcut.trim().toLowerCase() });
        } catch (error) {
            errorMessage = (error as Error).message;
        }
        saving = false;
    }
</script>

<Modal title={editing ? 'Edit snippet' : 'New snippet'} icon="mdi:text-box-plus-outline" width="max-w-xl" onclose={onClose}>
    <form id="snippet-form" onsubmit={submit} class="flex flex-col gap-3">
        <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
            Name
            <input bind:value={draft.name} required maxlength="60" placeholder="Theorem box" class={inputClass} />
        </label>
        <div class="flex flex-wrap gap-3">
            <label class="flex flex-1 flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
                Shortcut
                <input bind:value={draft.shortcut} required maxlength="30" pattern="[A-Za-z0-9_\-]+" placeholder="thm" class={inputClass} />
            </label>
            <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
                Files
                <select bind:value={draft.language} class={inputClass}>
                    <option value="any">All files</option>
                    <option value="typst">Typst</option>
                    <option value="latex">LaTeX</option>
                </select>
            </label>
            {#if owners.length > 1}
                <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
                    Belongs to
                    <select bind:value={draft.account_id} disabled={editing} class={inputClass}>
                        {#each owners as owner (owner.id)}
                            <option value={owner.id}>{owner.label}</option>
                        {/each}
                    </select>
                </label>
            {/if}
        </div>
        <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
            Text
            <textarea bind:value={draft.body} required rows="8" spellcheck="false" placeholder={'#block(stroke: 1pt, inset: 8pt)[\n  *Theorem.* $1\n]'} class="{inputClass} resize-y font-mono !max-w-none"></textarea>
        </label>
        <p class="text-xs text-[var(--color-ink-muted)]">Write <code>$1</code>, <code>$2</code> and so on where the cursor should stop. Press <kbd>Tab</kbd> to go to the next one.</p>
        {#if errorMessage}
            <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
        {/if}
    </form>
    {#snippet footer()}
        <button type="button" onclick={onClose} class={secondaryButtonClass}>Cancel</button>
        <button type="submit" form="snippet-form" disabled={saving} class={primaryButtonClass}>{saving ? 'Saving...' : 'Save snippet'}</button>
    {/snippet}
</Modal>
