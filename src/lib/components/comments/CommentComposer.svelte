<script lang="ts">
    import { tick, untrack } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import PersonAvatar from '#lib/components/people/PersonAvatar.svelte';
    import { mentionablePeopleStore, mentionQuery, toEditableText, toStoredText } from '#lib/ts/review/mentions';
    import type { PersonSummary } from '#lib/ts/sharing/people';

    let { placeholder, submitLabel, initialValue = '', compact = false, onSubmit, onCancel }: {
        placeholder: string;
        submitLabel: string;
        initialValue?: string;
        compact?: boolean;
        onSubmit: (content: string) => Promise<void>;
        onCancel?: () => void;
    } = $props();

    const MAX_SUGGESTIONS = 6;
    const editable = untrack(() => toEditableText(initialValue));

    let content = $state(editable.text);
    let chosen = editable.chosen;
    let sending = $state(false);
    let errorMessage = $state('');
    let textarea = $state<HTMLTextAreaElement | null>(null);
    let mention = $state<{ start: number; query: string } | null>(null);
    let highlighted = $state(0);

    let suggestions = $derived(
        mention ? $mentionablePeopleStore.filter((person) => person.name.toLowerCase().includes(mention!.query)).slice(0, MAX_SUGGESTIONS) : []
    );

    function updateMention() {
        mention = textarea ? mentionQuery(content, textarea.selectionStart) : null;
        highlighted = 0;
    }

    async function choose(person: PersonSummary) {
        if (!mention || !textarea) return;
        const caret = textarea.selectionStart;
        const insertion = `@${person.name} `;
        content = content.slice(0, mention.start) + insertion + content.slice(caret);
        chosen.set(person.name, person.id);
        const position = mention.start + insertion.length;
        mention = null;
        await tick();
        textarea.focus();
        textarea.setSelectionRange(position, position);
        fitHeight();
    }

    function fitHeight() {
        if (!compact || !textarea) return;
        textarea.style.height = 'auto';
        textarea.style.height = `${textarea.scrollHeight}px`;
    }

    async function submit() {
        if (!content.trim() || sending) return;
        sending = true;
        errorMessage = '';
        try {
            await onSubmit(toStoredText(content.trim(), chosen));
            content = '';
            chosen = new Map();
            await tick();
            fitHeight();
        } catch (err) {
            errorMessage = (err as Error).message;
        }
        sending = false;
    }

    function handleKeydown(event: KeyboardEvent) {
        if (suggestions.length > 0) {
            if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
                event.preventDefault();
                highlighted = (highlighted + (event.key === 'ArrowDown' ? 1 : -1) + suggestions.length) % suggestions.length;
                return;
            }
            if (event.key === 'Enter' || event.key === 'Tab') {
                event.preventDefault();
                choose(suggestions[highlighted]);
                return;
            }
            if (event.key === 'Escape') {
                event.preventDefault();
                event.stopPropagation();
                mention = null;
                return;
            }
        }
        if (event.key === 'Enter' && !event.shiftKey) {
            event.preventDefault();
            submit();
        } else if (event.key === 'Escape' && onCancel) {
            onCancel();
        }
    }
</script>

{#snippet mentionMenu()}
    {#if suggestions.length > 0}
        <ul class="absolute bottom-full left-0 z-20 mb-1 w-64 overflow-hidden rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] py-1 shadow-xl" role="listbox" aria-label="People to mention">
            {#each suggestions as person, index (person.id)}
                <li>
                    <button
                        type="button"
                        role="option"
                        aria-selected={index === highlighted}
                        onmousedown={(event) => { event.preventDefault(); choose(person); }}
                        class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-sm {index === highlighted ? 'bg-[var(--color-accent-soft)]' : 'hover:bg-[var(--color-surface-sunken)]'}"
                    >
                        <PersonAvatar {person} sizeClass="h-5 w-5" textClass="text-[9px]" />
                        <span class="truncate text-[var(--color-ink)]">{person.name}</span>
                    </button>
                </li>
            {/each}
        </ul>
    {/if}
{/snippet}

{#if compact}
    <div class="relative flex flex-col gap-1">
        {@render mentionMenu()}
        <div class="flex items-end gap-1 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] py-1 pl-3 pr-1 transition focus-within:border-[var(--color-accent)]">
            <textarea
                bind:this={textarea}
                bind:value={content}
                {placeholder}
                rows="1"
                oninput={() => { fitHeight(); updateMention(); }}
                onclick={updateMention}
                onkeydown={handleKeydown}
                class="max-h-32 min-h-[1.75rem] flex-1 resize-none border-none bg-transparent py-1 text-sm text-[var(--color-ink)] placeholder:text-[var(--color-ink-muted)] focus:outline-none focus:ring-0"
            ></textarea>
            <button
                type="button"
                onclick={submit}
                disabled={!content.trim() || sending}
                title={submitLabel}
                aria-label={submitLabel}
                class="flex h-7 w-7 flex-shrink-0 items-center justify-center rounded-md text-[var(--color-accent)] transition hover:bg-[var(--color-accent-soft)] disabled:text-[var(--color-ink-muted)] disabled:opacity-50 disabled:hover:bg-transparent"
            >
                <Icon icon={sending ? 'mdi:loading' : 'mdi:send'} class="text-base {sending ? 'animate-spin' : ''}" />
            </button>
        </div>
        {#if errorMessage}
            <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
        {/if}
    </div>
{:else}
    <div class="relative flex flex-col gap-2">
        {@render mentionMenu()}
        <textarea
            bind:this={textarea}
            bind:value={content}
            {placeholder}
            rows="2"
            oninput={updateMention}
            onclick={updateMention}
            onkeydown={handleKeydown}
            class="w-full resize-none rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm text-[var(--color-ink)] placeholder:text-[var(--color-ink-muted)] focus:border-[var(--color-accent)] focus:outline-none"
        ></textarea>
        {#if errorMessage}
            <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
        {/if}
        <div class="flex items-center justify-end gap-2">
            {#if onCancel}
                <button type="button" onclick={onCancel} class="rounded-md px-2.5 py-1 text-xs font-medium text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Cancel</button>
            {/if}
            <button type="button" onclick={submit} disabled={!content.trim() || sending} class="flex items-center gap-1 rounded-md bg-[var(--color-accent)] px-2.5 py-1 text-xs font-semibold text-white hover:opacity-90 disabled:opacity-50">
                <Icon icon={sending ? 'mdi:loading' : 'mdi:send'} class="text-sm {sending ? 'animate-spin' : ''}" />
                {submitLabel}
            </button>
        </div>
    </div>
{/if}
