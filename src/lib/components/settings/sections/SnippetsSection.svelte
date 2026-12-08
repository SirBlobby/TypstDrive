<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SnippetForm from '#lib/components/settings/snippets/SnippetForm.svelte';
    import { userStore } from '#lib/ts/account/auth';
    import { refreshTeams, teamsStore } from '#lib/ts/account/workspace';
    import { primaryButtonClass } from '#lib/ts/ui/settings';
    import { createSnippet, deleteSnippet, loadSnippets, snippetsStore, updateSnippet, type Snippet, type SnippetDraft } from '#lib/ts/editor/snippets';

    const languageLabels = { any: 'All files', typst: 'Typst', latex: 'LaTeX' };

    let editing = $state<Snippet | null>(null);
    let creating = $state(false);
    let errorMessage = $state('');

    let owners = $derived([
        { id: $userStore?.id ?? '', label: 'Only me' },
        ...$teamsStore.filter((team) => team.role !== 'viewer').map((team) => ({ id: team.id, label: team.name }))
    ]);
    let groups = $derived.by(() => {
        const byOwner = new Map<string, Snippet[]>();
        for (const entry of $snippetsStore) {
            const owner = entry.owner_name ?? 'Your snippets';
            byOwner.set(owner, [...(byOwner.get(owner) ?? []), entry]);
        }
        return [...byOwner.entries()];
    });

    onMount(() => {
        loadSnippets(true);
        refreshTeams().catch(() => {});
    });

    function blankDraft(): SnippetDraft {
        return { account_id: $userStore?.id ?? '', name: '', shortcut: '', body: '', language: 'any' };
    }

    async function save(draft: SnippetDraft) {
        if (editing) await updateSnippet(editing.id, draft);
        else await createSnippet(draft);
        editing = null;
        creating = false;
    }

    async function remove(entry: Snippet) {
        errorMessage = '';
        try {
            await deleteSnippet(entry.id);
        } catch (error) {
            errorMessage = (error as Error).message;
        }
    }
</script>

<SettingsHeader
    title="Snippets"
    description="Pieces of text you use often. Type / in the editor and pick one, or type its shortcut and choose it from the suggestions. Team snippets are shared with everyone in the team."
    icon="mdi:text-box-plus-outline"
/>

<div class="mb-4 flex justify-end">
    <button onclick={() => (creating = true)} class={primaryButtonClass}>
        <Icon icon="mdi:plus" class="text-base" />
        New snippet
    </button>
</div>

{#if errorMessage}
    <p class="mb-3 text-sm text-[var(--color-danger)]">{errorMessage}</p>
{/if}

{#if $snippetsStore.length === 0}
    <p class="rounded-md border border-dashed border-[var(--color-line)] p-6 text-center text-sm text-[var(--color-ink-muted)]">You have no snippets yet.</p>
{:else}
    <div class="space-y-6">
        {#each groups as [owner, entries] (owner)}
            <section>
                <h3 class="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">{owner}</h3>
                <ul class="divide-y divide-[var(--color-line)] rounded-md border border-[var(--color-line)] bg-[var(--color-surface)]">
                    {#each entries as entry (entry.id)}
                        <li class="flex items-center gap-3 px-4 py-2.5">
                            <div class="min-w-0 flex-1">
                                <p class="truncate text-sm font-medium text-[var(--color-ink)]">{entry.name}</p>
                                <p class="truncate text-xs text-[var(--color-ink-muted)]"><code>{entry.shortcut}</code> · {languageLabels[entry.language]}</p>
                            </div>
                            {#if entry.can_edit}
                                <button onclick={() => (editing = entry)} class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]" aria-label={`Edit ${entry.name}`} title="Edit">
                                    <Icon icon="mdi:pencil-outline" class="text-base" />
                                </button>
                                <button onclick={() => remove(entry)} class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-danger)]" aria-label={`Delete ${entry.name}`} title="Delete">
                                    <Icon icon="mdi:trash-can-outline" class="text-base" />
                                </button>
                            {/if}
                        </li>
                    {/each}
                </ul>
            </section>
        {/each}
    </div>
{/if}

{#if creating || editing}
    <SnippetForm
        draft={editing ? { account_id: editing.account_id, name: editing.name, shortcut: editing.shortcut, body: editing.body, language: editing.language } : blankDraft()}
        {owners}
        editing={editing !== null}
        onSave={save}
        onClose={() => { creating = false; editing = null; }}
    />
{/if}
