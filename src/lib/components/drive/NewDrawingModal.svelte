<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import Modal from '#lib/components/Modal.svelte';
    import { builtInTemplates, fetchDrawingTemplates, type TemplateChoice } from '#lib/ts/drawing/templates';

    let { onCreate, onClose }: { onCreate: (title: string, template: TemplateChoice | null) => void; onClose: () => void } = $props();

    let title = $state('Untitled Drawing');
    let chosen = $state<TemplateChoice>({ kind: 'built-in', id: 'blank' });
    let ownTemplates = $state<{ id: string; title: string }[]>([]);

    onMount(async () => {
        ownTemplates = await fetchDrawingTemplates();
    });

    function isChosen(choice: TemplateChoice) {
        return chosen.kind === choice.kind && chosen.id === choice.id;
    }

    function submit(event: SubmitEvent) {
        event.preventDefault();
        if (!title.trim()) return;
        onCreate(title.trim(), chosen.kind === 'built-in' && chosen.id === 'blank' ? null : chosen);
    }

    const optionClass = 'flex flex-col items-start gap-1 rounded-lg border p-3 text-left transition';
</script>

{#snippet option(choice: TemplateChoice, name: string, description: string, icon: string)}
    <button
        type="button"
        onclick={() => (chosen = choice)}
        aria-pressed={isChosen(choice)}
        class="{optionClass} {isChosen(choice) ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)]' : 'border-[var(--color-line)] hover:border-[var(--color-accent)]'}"
    >
        <Icon {icon} class="text-xl text-orange-500" />
        <span class="text-sm font-medium text-[var(--color-ink)]">{name}</span>
        <span class="text-xs text-[var(--color-ink-muted)]">{description}</span>
    </button>
{/snippet}

<Modal title="Create drawing" icon="mdi:draw" width="max-w-xl" onclose={onClose}>
    <form id="new-drawing-form" onsubmit={submit} class="flex flex-col gap-4">
        <label class="flex flex-col gap-1 text-xs font-medium text-[var(--color-ink-muted)]">
            Drawing title
            <input bind:value={title} required class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
        </label>
        <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
            {#each builtInTemplates as template (template.id)}
                {@render option({ kind: 'built-in', id: template.id }, template.name, template.description, template.icon)}
            {/each}
        </div>
        {#if ownTemplates.length > 0}
            <div>
                <p class="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">Your templates</p>
                <div class="grid grid-cols-2 gap-2 sm:grid-cols-3">
                    {#each ownTemplates as template (template.id)}
                        {@render option({ kind: 'drawing', id: template.id }, template.title, 'A copy of this drawing', 'mdi:draw')}
                    {/each}
                </div>
            </div>
        {/if}
    </form>
    {#snippet footer()}
        <button type="button" onclick={onClose} class="rounded-md px-3 py-1.5 text-sm text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Cancel</button>
        <button type="submit" form="new-drawing-form" class="rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white hover:opacity-90">Create</button>
    {/snippet}
</Modal>
