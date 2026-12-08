<script lang="ts">
    import { documentStatsStore } from '../ts/store';
    import { connectionStatus, hasUnsavedEdits, signedOutStore } from '../ts/collab/sync-status';
    import { keybindsStore } from '../ts/editor/keybinds/keybinds-store';
    import { editorSettingsStore } from '../ts/editor/settings';
    import { shortcutText, editShortcuts } from '../ts/editor/keybinds/key-format';
    import { keybindActions } from '../ts/editor/keybinds/keybind-actions';

    let { inProject = false }: { inProject?: boolean } = $props();

    let showStatsModal = $state(false);
    let showShortcuts = $state(false);

    function toggleModal() { showStatsModal = !showStatsModal; }

    let connected = $derived($connectionStatus === 'connected');
    let synced = $derived(connected && !$hasUnsavedEdits);
    let syncLabel = $derived.by(() => {
        if ($signedOutStore) return 'Signed out, sign in again to save your changes';
        if ($hasUnsavedEdits) return connected ? 'Saving...' : 'Not saved, reconnecting...';
        return connected ? 'Document synced' : 'Connecting...';
    });

    const projectShortcuts = [
        { label: 'Search Everywhere', key: shortcutText('Mod-p') },
        { label: 'Find in Files', key: shortcutText('Mod-Shift-f') },
        { label: 'Replace in Files', key: shortcutText('Mod-Shift-h') }
    ];

    let editorShortcuts = $derived([
        ...($editorSettingsStore.slashCommands ? [{ label: 'Slash commands', key: '/' }] : []),
        { label: 'Undo', key: shortcutText(editShortcuts.undo) },
        { label: 'Redo', key: shortcutText(editShortcuts.redo) },
        ...keybindActions.map((action) => ({ label: action.label, key: shortcutText($keybindsStore[action.id]) }))
    ]);

    let shortcutSections = $derived([
        ...(inProject ? [{ title: 'Project', shortcuts: projectShortcuts }] : []),
        { title: 'Editor', shortcuts: editorShortcuts }
    ]);

    function closeOnEscape(event: KeyboardEvent) {
        if (event.key === 'Escape') showShortcuts = false;
    }
</script>

<svelte:window onclick={() => { showShortcuts = false; }} onkeydown={closeOnEscape} />

<div class="h-8 border-t border-[var(--theme-border)] bg-[var(--theme-bg)] flex items-center justify-between px-4 text-xs text-[var(--theme-text)] select-none z-[60] relative">
    <div class="flex items-center gap-4">
        <div class="flex items-center gap-1.5 font-medium {
            synced ? 'text-[var(--color-success)]' : 'text-amber-600 dark:text-amber-400'
        }">
            <div class="w-1.5 h-1.5 rounded-full {synced ? 'bg-[var(--color-success)] shadow-[0_0_4px_rgba(16,185,129,0.4)]' : 'bg-amber-500 animate-pulse'}"></div>
            {syncLabel}
        </div>

        {#if $documentStatsStore}
            <button class="hover:bg-[var(--color-surface-sunken)] px-2 py-0.5 rounded transition-colors flex items-center gap-1 cursor-pointer" onclick={(e) => { e.stopPropagation(); toggleModal(); }} aria-label="Word count statistics">
                <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="opacity-70"><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20"/></svg>
                {$documentStatsStore.words} words
            </button>
        {/if}
    </div>

    <div class="relative">
        <button
            onclick={(e) => { e.stopPropagation(); showShortcuts = !showShortcuts; }}
            aria-label="Keyboard shortcuts"
            aria-expanded={showShortcuts}
            class="flex items-center gap-1 px-2 py-0.5 rounded transition-colors hover:bg-[var(--color-surface-sunken)] opacity-60 hover:opacity-100"
        >
            <svg xmlns="http://www.w3.org/2000/svg" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="20" height="16" x="2" y="4" rx="2"/><path d="M6 8h.001M10 8h.001M14 8h.001M18 8h.001M8 12h.001M12 12h.001M16 12h.001M7 16h10"/></svg>
            Shortcuts
        </button>

        {#if showShortcuts}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <div
                class="absolute bottom-full right-0 mb-2 w-72 rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] shadow-xl text-xs"
                onclick={(e) => e.stopPropagation()}
            >
                {#each shortcutSections as section (section.title)}
                    <p class="px-3 pt-2.5 pb-1 text-[10px] font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">{section.title}</p>
                    {#each section.shortcuts as shortcut (shortcut.label)}
                        <div class="flex items-center justify-between px-3 py-0.5">
                            <span class="text-[var(--color-ink-muted)]">{shortcut.label}</span>
                            {#if shortcut.key}
                                <kbd class="rounded border border-[var(--color-line)] bg-[var(--color-surface-muted)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--color-ink)]">{shortcut.key}</kbd>
                            {/if}
                        </div>
                    {/each}
                {/each}
                <div class="pb-2"></div>
            </div>
        {/if}
    </div>
</div>

{#if showStatsModal}
    <!-- svelte-ignore a11y_click_events_have_key_events -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="fixed inset-0 bg-black/40 z-[100] flex items-center justify-center" onclick={toggleModal}>
        <div class="bg-[var(--theme-bg)] text-[var(--theme-text)] border border-[var(--theme-border)] rounded-xl shadow-xl w-80 overflow-hidden" onclick={e => e.stopPropagation()}>
            <div class="px-4 py-3 border-b border-[var(--theme-border)] flex items-center justify-between">
                <h3 class="font-semibold text-sm">Word count</h3>
                <button onclick={toggleModal} aria-label="Close" class="text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]">
                    <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="18" y1="6" x2="6" y2="18"></line><line x1="6" y1="6" x2="18" y2="18"></line></svg>
                </button>
            </div>
            <div class="p-4 flex flex-col gap-3 text-sm">
                <div class="flex justify-between items-center pb-2 border-b border-[var(--theme-border)] border-dashed">
                    <span class="opacity-70">Pages</span>
                    <span class="font-medium">{$documentStatsStore?.pages || 0}</span>
                </div>
                <div class="flex justify-between items-center pb-2 border-b border-[var(--theme-border)] border-dashed">
                    <span class="opacity-70">Words</span>
                    <span class="font-medium">{$documentStatsStore?.words || 0}</span>
                </div>
                <div class="flex justify-between items-center pb-2 border-b border-[var(--theme-border)] border-dashed">
                    <span class="opacity-70">Characters</span>
                    <span class="font-medium">{$documentStatsStore?.characters || 0}</span>
                </div>
                <div class="flex justify-between items-center">
                    <span class="opacity-70">Characters excluding spaces</span>
                    <span class="font-medium">{$documentStatsStore?.characters_excluding_spaces || 0}</span>
                </div>
            </div>
        </div>
    </div>
{/if}
