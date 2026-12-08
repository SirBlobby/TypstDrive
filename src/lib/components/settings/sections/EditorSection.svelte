<script lang="ts">
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import SettingsRow from '#lib/components/settings/SettingsRow.svelte';
    import ToggleSwitch from '#lib/components/settings/ToggleSwitch.svelte';
    import { grammarAvailableStore } from '#lib/ts/editor/grammar/grammar-api';
    import KeybindsCard from '#lib/components/settings/KeybindsCard.svelte';
    import { inputClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import { editorFonts, findEditorFont, loadEditorFont } from '#lib/ts/editor/fonts';
    import {
        defaultEditorSettings,
        editorSettingsStore,
        keybindModeOptions,
        errorBarOptions,
        indentSizeOptions,
        MAX_FONT_SIZE,
        maxTabOptions,
        MIN_FONT_SIZE,
        spellCheckLanguages,
        updateEditorSettings,
        type KeybindMode,
        type ErrorBarMode
    } from '#lib/ts/editor/settings';
    import { minimapSizeOptions, type MinimapSize } from '#lib/ts/editor/minimap/minimap-sizes';

    const sampleText = '= Introduction\n#let total = 42\nThe quick brown fox jumps over the lazy dog.';

    let previewFont = $derived(findEditorFont($editorSettingsStore.fontFamily));

    $effect(() => {
        loadEditorFont($editorSettingsStore.fontFamily);
    });
</script>

<SettingsHeader title="Editor" description="Customize the code editor. Saved to this browser." icon="mdi:code-braces" />

<div class="space-y-6">
    <SettingsCard title="Text">
        <SettingsRow label="Font size" description="{MIN_FONT_SIZE} to {MAX_FONT_SIZE} pixels." forId="editor-font-size">
            <input
                id="editor-font-size"
                type="range"
                min={MIN_FONT_SIZE}
                max={MAX_FONT_SIZE}
                value={$editorSettingsStore.fontSize}
                oninput={(event) => updateEditorSettings({ fontSize: Number(event.currentTarget.value) })}
                class="w-40 accent-[var(--color-accent)]"
            />
            <span class="w-12 text-right text-sm tabular-nums text-[var(--color-ink)]">{$editorSettingsStore.fontSize}px</span>
        </SettingsRow>
        <SettingsRow label="Font family" description="Web fonts download the first time you use them." forId="editor-font-family">
            <select
                id="editor-font-family"
                value={$editorSettingsStore.fontFamily}
                onchange={(event) => updateEditorSettings({ fontFamily: event.currentTarget.value })}
                class={inputClass}
            >
                {#each editorFonts as font (font.name)}
                    <option value={font.name}>{font.name}</option>
                {/each}
            </select>
        </SettingsRow>
        <div class="px-5 pb-4">
            <pre
                class="overflow-x-auto rounded-md border border-[var(--color-line)] bg-[var(--color-surface-muted)] p-3 text-[var(--color-ink)]"
                style="font-family: {previewFont.stack}; font-size: {$editorSettingsStore.fontSize}px;">{sampleText}</pre>
        </div>
    </SettingsCard>

    <SettingsCard title="Spell checker" description="Checks your writing and skips code, math, labels and links. Right-click a marked word for suggestions.">
        <SettingsRow label="Check spelling">
            <ToggleSwitch label="Check spelling" checked={$editorSettingsStore.spellCheck} onchange={(checked) => updateEditorSettings({ spellCheck: checked })} />
        </SettingsRow>
        {#if $grammarAvailableStore}
            <SettingsRow label="Check grammar and style" description="Underlines grammar, punctuation and style mistakes, checked by this server's grammar checker. Hover over a mark for fixes.">
                <ToggleSwitch label="Check grammar and style" checked={$editorSettingsStore.grammarCheck} onchange={(checked) => updateEditorSettings({ grammarCheck: checked })} />
            </SettingsRow>
        {/if}
        <SettingsRow label="Language" description="Uses the dictionaries installed in your browser." forId="spell-check-language">
            <select
                id="spell-check-language"
                value={$editorSettingsStore.spellCheckLanguage}
                disabled={!$editorSettingsStore.spellCheck && !$editorSettingsStore.grammarCheck}
                onchange={(event) => updateEditorSettings({ spellCheckLanguage: event.currentTarget.value })}
                class={inputClass}
            >
                {#each spellCheckLanguages as language (language.code)}
                    <option value={language.code}>{language.label}</option>
                {/each}
            </select>
        </SettingsRow>
    </SettingsCard>

    <SettingsCard title="Editing">
        <SettingsRow label="Word wrap" description="Wrap long lines to fit the editor instead of scrolling sideways.">
            <ToggleSwitch label="Word wrap" checked={$editorSettingsStore.wordWrap} onchange={(checked) => updateEditorSettings({ wordWrap: checked })} />
        </SettingsRow>
        <SettingsRow label="Indent size" description="Spaces added when you press Tab." forId="indent-size">
            <select
                id="indent-size"
                value={$editorSettingsStore.indentSize}
                onchange={(event) => updateEditorSettings({ indentSize: Number(event.currentTarget.value) })}
                class={inputClass}
            >
                {#each indentSizeOptions as size (size)}
                    <option value={size}>{size} spaces</option>
                {/each}
            </select>
        </SettingsRow>
        <SettingsRow label="Close brackets and quotes" description="Type the closing bracket or quote for you, and wrap selected text when you type one.">
            <ToggleSwitch label="Close brackets and quotes" checked={$editorSettingsStore.autoCloseBrackets} onchange={(checked) => updateEditorSettings({ autoCloseBrackets: checked })} />
        </SettingsRow>
        <SettingsRow label="Slash commands" description="Open the command list when you type / at the start of a line or after a space, or over selected text.">
            <ToggleSwitch label="Slash commands" checked={$editorSettingsStore.slashCommands} onchange={(checked) => updateEditorSettings({ slashCommands: checked })} />
        </SettingsRow>
        <SettingsRow label="Format on save" description="Tidy Typst files with the formatter each time you save a version.">
            <ToggleSwitch label="Format on save" checked={$editorSettingsStore.formatOnSave} onchange={(checked) => updateEditorSettings({ formatOnSave: checked })} />
        </SettingsRow>
        <SettingsRow label="Writing goals and focus mode" description="Set a word goal for each document, see your progress in the footer, and hide everything but the text with focus mode.">
            <ToggleSwitch label="Writing goals and focus mode" checked={$editorSettingsStore.writingGoals} onchange={(checked) => updateEditorSettings({ writingGoals: checked })} />
        </SettingsRow>
        <SettingsRow label="Keybind mode" description="Special keybinding modes for advanced users.">
            <select
                id="keybind-mode"
                value={$editorSettingsStore.keybindMode}
                onchange={(event) => updateEditorSettings({ keybindMode: event.currentTarget.value as KeybindMode })}
                class={inputClass}
            >
                {#each keybindModeOptions as option (option.value)}
                    <option value={option.value}>{option.label}</option>
                {/each}
            </select>
        </SettingsRow>
    </SettingsCard>

    <SettingsCard title="Tabs" description="How files open in projects.">
        <SettingsRow label="Multiple tabs" description="Keep several files open as tabs. When off, opening a file replaces the current one.">
            <ToggleSwitch label="Multiple tabs" checked={$editorSettingsStore.multipleTabs} onchange={(checked) => updateEditorSettings({ multipleTabs: checked })} />
        </SettingsRow>
        <SettingsRow label="Reopen tabs" description="Open the same tabs again when you come back to a project.">
            <ToggleSwitch label="Reopen tabs" checked={$editorSettingsStore.restoreTabs} onchange={(checked) => updateEditorSettings({ restoreTabs: checked })} />
        </SettingsRow>
        <SettingsRow label="Most open tabs" description="When you open one more, the oldest tab closes." forId="max-tabs">
            <select
                id="max-tabs"
                value={$editorSettingsStore.maxTabs}
                disabled={!$editorSettingsStore.multipleTabs}
                onchange={(event) => updateEditorSettings({ maxTabs: Number(event.currentTarget.value) })}
                class={inputClass}
            >
                {#each maxTabOptions as option (option.value)}
                    <option value={option.value}>{option.label}</option>
                {/each}
            </select>
        </SettingsRow>
    </SettingsCard>

    <SettingsCard title="Preview">
        <SettingsRow label="Sync editor and preview" description="Clicking in the editor scrolls the preview to that spot, and clicking the preview jumps to its source.">
            <ToggleSwitch label="Sync editor and preview" checked={$editorSettingsStore.previewSync} onchange={(checked) => updateEditorSettings({ previewSync: checked })} />
        </SettingsRow>
        <SettingsRow label="Type in the preview" description="In Preview only, click a word on a page and type there. Typst documents and projects you can edit.">
            <ToggleSwitch label="Type in the preview" checked={$editorSettingsStore.typeInPreview} onchange={(checked) => updateEditorSettings({ typeInPreview: checked })} />
        </SettingsRow>
        <SettingsRow label="Error bar" description="How errors show below the preview. Mistakes stay underlined in the code either way." forId="error-bar">
            <select
                id="error-bar"
                value={$editorSettingsStore.errorBar}
                onchange={(event) => updateEditorSettings({ errorBar: event.currentTarget.value as ErrorBarMode })}
                class={inputClass}
            >
                {#each errorBarOptions as option (option.value)}
                    <option value={option.value}>{option.label}</option>
                {/each}
            </select>
        </SettingsRow>
    </SettingsCard>

    <SettingsCard title="Layout">
        <SettingsRow label="Line numbers" description="Show line numbers next to the code.">
            <ToggleSwitch label="Line numbers" checked={$editorSettingsStore.lineNumbers} onchange={(checked) => updateEditorSettings({ lineNumbers: checked })} />
        </SettingsRow>
        <SettingsRow label="Minimap" description="Show an overview of the whole file on the right side.">
            <ToggleSwitch label="Minimap" checked={$editorSettingsStore.minimap} onchange={(checked) => updateEditorSettings({ minimap: checked })} />
        </SettingsRow>
        <SettingsRow label="Minimap size" description="Width of the minimap and how large its lines are drawn." forId="minimap-size">
            <select
                id="minimap-size"
                value={$editorSettingsStore.minimapSize}
                disabled={!$editorSettingsStore.minimap}
                onchange={(event) => updateEditorSettings({ minimapSize: event.currentTarget.value as MinimapSize })}
                class={inputClass}
            >
                {#each minimapSizeOptions as option (option.value)}
                    <option value={option.value}>{option.label}</option>
                {/each}
            </select>
        </SettingsRow>
        {#snippet footer()}
            <button type="button" onclick={() => editorSettingsStore.set(defaultEditorSettings)} class={secondaryButtonClass}>Reset to defaults</button>
        {/snippet}
    </SettingsCard>

    <KeybindsCard />
</div>
