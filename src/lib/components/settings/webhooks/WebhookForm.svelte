<script lang="ts">
    import { untrack } from 'svelte';
    import Modal from '#lib/components/Modal.svelte';
    import { inputClass, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { webhookEvents, webhookStyle, type WebhookDraft } from '#lib/ts/integrations/webhooks';

    let { draft: initialDraft, owners, editing, onSave, onClose }: {
        draft: WebhookDraft;
        owners: { id: string; label: string }[];
        editing: boolean;
        onSave: (draft: WebhookDraft) => Promise<void>;
        onClose: () => void;
    } = $props();

    let draft = $state(untrack(() => ({ ...initialDraft, events: [...initialDraft.events] })));
    let saving = $state(false);
    let errorMessage = $state('');

    function toggleEvent(value: WebhookDraft['events'][number]) {
        draft.events = draft.events.includes(value) ? draft.events.filter((event) => event !== value) : [...draft.events, value];
    }

    async function submit(event: SubmitEvent) {
        event.preventDefault();
        saving = true;
        errorMessage = '';
        try {
            await onSave(draft);
        } catch (error) {
            errorMessage = (error as Error).message;
        }
        saving = false;
    }
</script>

<Modal title={editing ? 'Edit webhook' : 'New webhook'} icon="mdi:webhook" width="max-w-lg" onclose={onClose}>
    <form id="webhook-form" onsubmit={submit} class="flex flex-col gap-3">
        <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
            Name
            <input bind:value={draft.name} required maxlength="60" placeholder="Team Discord" class={inputClass} />
        </label>
        <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
            Address
            <input bind:value={draft.url} required type="url" placeholder="https://discord.com/api/webhooks/..." class="{inputClass} !max-w-none" />
            <span class="font-normal">Sent as a {webhookStyle(draft.url)} message.</span>
        </label>
        {#if owners.length > 1 && !editing}
            <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
                For
                <select bind:value={draft.account_id} class={inputClass}>
                    {#each owners as owner (owner.id)}
                        <option value={owner.id}>{owner.label}</option>
                    {/each}
                </select>
            </label>
        {/if}
        <fieldset class="flex flex-col gap-1.5">
            <legend class="mb-1 text-xs font-medium text-[var(--color-ink-muted)]">Send when</legend>
            {#each webhookEvents as option (option.value)}
                <label class="flex items-start gap-2 text-sm text-[var(--color-ink)]">
                    <input type="checkbox" checked={draft.events.includes(option.value)} onchange={() => toggleEvent(option.value)} class="mt-0.5 rounded border-[var(--color-line)]" />
                    <span>{option.label}<span class="block text-xs text-[var(--color-ink-muted)]">{option.description}</span></span>
                </label>
            {/each}
        </fieldset>
        {#if editing}
            <label class="flex items-center gap-2 text-sm text-[var(--color-ink)]">
                <input type="checkbox" bind:checked={draft.enabled} class="rounded border-[var(--color-line)]" />
                Turned on
            </label>
        {/if}
        {#if errorMessage}
            <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
        {/if}
    </form>
    {#snippet footer()}
        <button type="button" onclick={onClose} class={secondaryButtonClass}>Cancel</button>
        <button type="submit" form="webhook-form" disabled={saving || draft.events.length === 0} class={primaryButtonClass}>{saving ? 'Saving...' : 'Save webhook'}</button>
    {/snippet}
</Modal>
