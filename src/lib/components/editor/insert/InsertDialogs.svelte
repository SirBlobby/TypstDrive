<script lang="ts">
    import { editorViewStore } from '#lib/ts/store';
    import { insertDialogStore } from '#lib/ts/editor/insert-dialog';
    import { insertAtCursor, insertBlock, relativePathTo } from '#lib/ts/editor/insert';
    import { symbolCategories, type PickerCharacter } from '#lib/ts/editor/symbols';
    import { emojiCategories } from '#lib/ts/editor/emoji';
    import type { ImageCodeFormat, ImageLibrary } from '#lib/ts/editor/image-library';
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
</script>

{#if $insertDialogStore === 'image'}
    <InsertImageModal library={imageLibrary} format={resolvedImageFormat} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'table'}
    <InsertTableModal onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'document' && docId}
    <InsertDocumentModal currentDocId={docId} onInsert={insertAsBlock} onClose={close} />
{:else if $insertDialogStore === 'symbol'}
    <CharacterPickerModal title="Insert symbol" icon="mdi:omega" categories={symbolCategories} onPick={pickCharacter} onClose={close} />
{:else if $insertDialogStore === 'emoji'}
    <CharacterPickerModal title="Insert emoji" icon="mdi:emoticon-happy-outline" categories={emojiCategories} onPick={pickCharacter} onClose={close} />
{/if}
