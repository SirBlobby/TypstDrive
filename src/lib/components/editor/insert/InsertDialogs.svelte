<script lang="ts">
    import { editorViewStore } from '#lib/ts/store';
    import { insertDialogStore } from '#lib/ts/editor/insert-dialog';
    import { insertAtCursor, insertBlock, relativePathTo } from '#lib/ts/editor/insert';
    import { symbolCategories, type PickerCharacter } from '#lib/ts/editor/symbols';
    import { emojiCategories } from '#lib/ts/editor/emoji';
    import { latexImageFormat, type ImageCodeFormat, type ImageLibrary } from '#lib/ts/editor/image-library';
    import { buildTableCode, emptyGrid, findTableAt, type FoundTable, type TableGrid } from '#lib/ts/editor/table-grid';
    import TableEditorModal from './TableEditorModal.svelte';
    import PromptModal from '#lib/components/PromptModal.svelte';
    import { imageFileName } from '#lib/ts/drawing/image-copies';
    import { attachImagePaste } from '#lib/ts/editor/image-paste';
    import InsertImageModal from './InsertImageModal.svelte';
    import InsertTableModal from './InsertTableModal.svelte';
    import InsertDocumentModal from './InsertDocumentModal.svelte';
    import CharacterPickerModal from './CharacterPickerModal.svelte';

    let { docId = undefined, imageLibrary, imageFormat, activePath = '' }: {
        docId?: string;
        imageLibrary: ImageLibrary;
        imageFormat: ImageCodeFormat;
        activePath?: string;
    } = $props();

    let resolvedImageFormat: ImageCodeFormat = $derived(activePath
        ? { ...imageFormat, build: (path: string, width: string) => imageFormat.build(relativePathTo(activePath, path), width) }
        : imageFormat
    );

    $effect(() => {
        const view = $editorViewStore;
        if (!view) return;
        return attachImagePaste(view, imageLibrary, resolvedImageFormat);
    });

    function close() {
        insertDialogStore.set(null);
    }

    function insertInline(insertion: string) {
        if ($editorViewStore) insertAtCursor($editorViewStore, insertion);
    }

    function insertAsBlock(block: string) {
        if ($editorViewStore) insertBlock($editorViewStore, block);
        close();
    }

    function pickCharacter(entry: PickerCharacter) {
        insertInline(entry.character);
    }

    let tableSyntax = $derived<'typst' | 'latex'>(imageFormat === latexImageFormat ? 'latex' : 'typst');
    let foundTable = $state<FoundTable | null>(null);
    let tableGrid = $state<TableGrid | null>(null);

    $effect(() => {
        if ($insertDialogStore !== 'table-editor') {
            tableGrid = null;
            return;
        }
        const view = $editorViewStore;
        foundTable = view ? findTableAt(view.state, view.state.selection.main.head, tableSyntax) : null;
        tableGrid = foundTable?.grid ?? emptyGrid(tableSyntax);
    });

    async function createDrawing(title: string) {
        const name = title.trim();
        if (!name) return;
        const response = await fetch('/api/docs', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ title: name, language: 'drawing' })
        });
        if (!response.ok) {
            alert((await response.text()) || 'The drawing could not be made');
            return;
        }
        const drawing = await response.json();
        window.open(`/drawing/${drawing.id}`, '_blank', 'noopener');
        const fileName = imageFileName(name, tableSyntax === 'latex' ? 'png' : 'svg');
        insertAsBlock(imageFormat.build(fileName, imageFormat.defaultWidth));
    }

    function saveTable(grid: TableGrid) {
        const view = $editorViewStore;
        const code = buildTableCode(grid, foundTable);
        if (view && foundTable && foundTable.to <= view.state.doc.length) {
            view.dispatch({ changes: { from: foundTable.from, to: foundTable.to, insert: code }, userEvent: 'input' });
            view.focus();
            close();
            return;
        }
        insertAsBlock(grid.syntax === 'typst' ? `#${code}` : code);
    }
</script>

{#if $insertDialogStore === 'image'}
    <InsertImageModal library={imageLibrary} format={resolvedImageFormat} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'table'}
    <InsertTableModal onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'table-editor' && tableGrid}
    <TableEditorModal grid={tableGrid} editing={foundTable !== null} onSave={saveTable} onClose={close} />
{:else if $insertDialogStore === 'new-drawing'}
    <PromptModal
        title="New drawing"
        label="Drawing title"
        icon="mdi:draw"
        value="Figure"
        confirmLabel="Create and insert"
        onsubmit={createDrawing}
        onclose={close}
    />
{:else if $insertDialogStore === 'document' && docId}
    <InsertDocumentModal currentDocId={docId} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'symbol'}
    <CharacterPickerModal title="Insert symbol" icon="mdi:omega" categories={symbolCategories} onPick={pickCharacter} onClose={close} />
{:else if $insertDialogStore === 'emoji'}
    <CharacterPickerModal title="Insert emoji" icon="mdi:emoticon-happy-outline" categories={emojiCategories} onPick={pickCharacter} onClose={close} />
{/if}
