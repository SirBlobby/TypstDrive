<script lang="ts">
    import Modal from './Modal.svelte';
    import { keybindsStore } from '#lib/ts/editor/keybinds/keybinds-store';
    import { editorSettingsStore } from '#lib/ts/editor/settings';
    import { allShortcutSections, isTypingTarget } from '#lib/ts/editor/keybinds/shortcut-sections';

    let open = $state(false);
    let sections = $derived(allShortcutSections($keybindsStore, $editorSettingsStore.slashCommands));

    function toggleOnQuestionMark(event: KeyboardEvent) {
        if (event.key !== '?' || event.ctrlKey || event.metaKey || event.altKey) return;
        if (isTypingTarget(event.target)) return;
        event.preventDefault();
        open = !open;
    }
</script>

<svelte:window onkeydown={toggleOnQuestionMark} />

{#if open}
    <Modal title="Keyboard shortcuts" icon="ph:keyboard" width="max-w-2xl" description="Change the editor shortcuts in Settings, Keybinds." onclose={() => (open = false)}>
        <div class="grid gap-6 sm:grid-cols-2">
            {#each sections as section (section.title)}
                <section>
                    <h3 class="mb-2 text-[11px] font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">{section.title}</h3>
                    <ul class="space-y-1">
                        {#each section.shortcuts as shortcut (shortcut.label)}
                            <li class="flex items-center justify-between gap-4 text-sm text-[var(--color-ink)]">
                                <span>{shortcut.label}</span>
                                <kbd class="whitespace-nowrap rounded border border-[var(--color-line)] bg-[var(--color-surface-sunken)] px-1.5 py-0.5 font-mono text-[11px] text-[var(--color-ink-muted)]">{shortcut.key || 'Not set'}</kbd>
                            </li>
                        {/each}
                    </ul>
                </section>
            {/each}
        </div>
    </Modal>
{/if}
