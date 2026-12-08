<script lang="ts">
    import { onDestroy } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { documentStatsStore } from '#lib/ts/store';
    import { currentKeybind } from '#lib/ts/editor/keybinds/keybinds-store';
    import { matchesKeybind, shortcutText } from '#lib/ts/editor/keybinds/key-format';
    import { focusModeStore, goalProgress, MAX_GOAL_WORDS, setWritingGoal, writingGoalsStore } from '#lib/ts/editor/writing-goals';

    let { goalKey }: { goalKey: string } = $props();

    let editing = $state(false);
    let goalInput = $state('');

    let goal = $derived($writingGoalsStore[goalKey] ?? 0);
    let words = $derived($documentStatsStore?.words ?? 0);
    let progress = $derived(goalProgress(words, goal));
    let reached = $derived(goal > 0 && words >= goal);

    function openEditor(event: MouseEvent) {
        event.stopPropagation();
        goalInput = goal ? String(goal) : '';
        editing = !editing;
    }

    function saveGoal(event: SubmitEvent) {
        event.preventDefault();
        setWritingGoal(goalKey, Number(goalInput));
        editing = false;
    }

    function clearGoal() {
        setWritingGoal(goalKey, null);
        editing = false;
    }

    function toggleFocusShortcut(event: KeyboardEvent) {
        if (!matchesKeybind(currentKeybind('focusMode'), event)) return;
        event.preventDefault();
        focusModeStore.update((focused) => !focused);
    }

    onDestroy(() => focusModeStore.set(false));
</script>

<svelte:window onkeydown={toggleFocusShortcut} />

<div class="relative flex items-center gap-2">
    <button onclick={openEditor} class="flex items-center gap-1.5 rounded px-2 py-0.5 transition-colors hover:bg-[var(--color-surface-sunken)]" title={goal ? 'Change the word goal' : 'Set a word goal'}>
        <Icon icon={reached ? 'mdi:flag-checkered' : 'mdi:flag-outline'} class="text-sm {reached ? 'text-[var(--color-success)]' : 'opacity-70'}" />
        {#if goal}
            <span class="tabular-nums">{words.toLocaleString()} / {goal.toLocaleString()}</span>
            <span class="h-1.5 w-16 overflow-hidden rounded-full bg-[var(--color-surface-sunken)]" aria-hidden="true">
                <span class="block h-full rounded-full {reached ? 'bg-[var(--color-success)]' : 'bg-[var(--color-accent)]'}" style="width: {progress * 100}%"></span>
            </span>
        {:else}
            <span>Word goal</span>
        {/if}
    </button>

    <button
        onclick={() => focusModeStore.update((focused) => !focused)}
        class="flex items-center gap-1 rounded px-2 py-0.5 transition-colors hover:bg-[var(--color-surface-sunken)] {$focusModeStore ? 'text-[var(--color-accent)]' : ''}"
        title="{$focusModeStore ? 'Leave' : 'Enter'} focus mode ({shortcutText(currentKeybind('focusMode'))})"
    >
        <Icon icon={$focusModeStore ? 'mdi:fullscreen-exit' : 'mdi:image-filter-center-focus'} class="text-sm" />
        {$focusModeStore ? 'Leave focus mode' : 'Focus'}
    </button>

    {#if editing}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <form onsubmit={saveGoal} onclick={(event) => event.stopPropagation()} class="absolute bottom-full left-0 mb-2 flex w-60 flex-col gap-2 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] p-3 shadow-xl">
            <label for="writing-goal" class="text-xs font-semibold text-[var(--color-ink)]">Word goal for this document</label>
            <input id="writing-goal" type="number" min="1" max={MAX_GOAL_WORDS} bind:value={goalInput} placeholder="2000" class="rounded border border-[var(--color-line)] bg-[var(--color-surface-muted)] px-2 py-1 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none" />
            <div class="flex justify-end gap-2">
                {#if goal}
                    <button type="button" onclick={clearGoal} class="rounded px-2 py-1 text-xs text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Remove goal</button>
                {/if}
                <button type="submit" class="rounded bg-[var(--color-accent)] px-3 py-1 text-xs font-semibold text-white">Save</button>
            </div>
        </form>
    {/if}
</div>

<svelte:document onclick={() => (editing = false)} />
