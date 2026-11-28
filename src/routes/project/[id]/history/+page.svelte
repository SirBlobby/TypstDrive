<script lang="ts">
    import { onMount } from 'svelte';
    import { goto } from '$app/navigation';
    import { page } from '$app/state';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { brandingStore } from '#lib/ts/themes/branding';
    import { diffLines, summarize } from '#lib/ts/review/line-diff';
    import { versionDay, versionKindLabels, versionTime } from '#lib/ts/review/versions';
    import { fetchCurrentFiles, fetchProjectVersions, fetchVersionFiles, renameProjectVersion, restoreProjectVersion, type ProjectVersion, type SnapshotFile } from '#lib/ts/review/project-versions';
    import { compareSnapshots, isTextChange } from '#lib/ts/review/project-diff';
    import VersionTimeline from '#lib/components/history/VersionTimeline.svelte';
    import VersionDiffView from '#lib/components/history/VersionDiffView.svelte';
    import FileChangeList from '#lib/components/history/FileChangeList.svelte';
    import BinaryChangeNotice from '#lib/components/history/BinaryChangeNotice.svelte';
    import PersonAvatar from '#lib/components/people/PersonAvatar.svelte';
    import ConfirmModal from '#lib/components/ConfirmModal.svelte';
    import PromptModal from '#lib/components/PromptModal.svelte';

    type CompareTarget = 'previous' | 'current';

    let projectId = $derived(page.params.id ?? '');
    let projectName = $state('Project');
    let canEdit = $state(false);
    let versions = $state<ProjectVersion[]>([]);
    let selected = $state<ProjectVersion | null>(null);
    let compareTarget = $state<CompareTarget>('previous');
    let selectedFiles = $state<SnapshotFile[]>([]);
    let otherFiles = $state<SnapshotFile[]>([]);
    let selectedPath = $state<string | null>(null);
    let showUnchanged = $state(false);
    let loading = $state(true);
    let filesLoading = $state(false);
    let errorMessage = $state('');
    let confirmRestore = $state(false);
    let renaming = $state(false);
    let busy = $state(false);

    const versionFiles = new Map<string, SnapshotFile[]>();
    let currentFiles: SnapshotFile[] | null = null;

    let previousVersion = $derived.by(() => {
        if (!selected) return null;
        const index = versions.findIndex((version) => version.id === selected!.id);
        return index >= 0 ? versions[index + 1] ?? null : null;
    });

    let changes = $derived(compareTarget === 'current' ? compareSnapshots(selectedFiles, otherFiles) : compareSnapshots(otherFiles, selectedFiles));
    let changedCount = $derived(changes.filter((change) => change.status !== 'unchanged').length);
    let selectedChange = $derived(changes.find((change) => change.path === selectedPath) ?? changes.find((change) => change.status !== 'unchanged') ?? null);
    let diff = $derived(selectedChange && isTextChange(selectedChange) ? diffLines(selectedChange.before?.text ?? '', selectedChange.after?.text ?? '') : []);
    let changeSummary = $derived(summarize(diff));

    async function filesOf(version: ProjectVersion) {
        const cached = versionFiles.get(version.id);
        if (cached) return cached;
        const files = await fetchVersionFiles(projectId, version.id);
        versionFiles.set(version.id, files);
        return files;
    }

    async function loadCurrentFiles() {
        currentFiles ??= await fetchCurrentFiles(projectId);
        return currentFiles;
    }

    async function loadComparison(version: ProjectVersion, target: CompareTarget, previous: ProjectVersion | null) {
        filesLoading = true;
        try {
            const [files, compared] = await Promise.all([
                filesOf(version),
                target === 'current' ? loadCurrentFiles() : previous ? filesOf(previous) : Promise.resolve([])
            ]);
            if (selected?.id !== version.id || compareTarget !== target) return;
            selectedFiles = files;
            otherFiles = compared;
        } catch (err) {
            errorMessage = (err as Error).message;
        }
        filesLoading = false;
    }

    $effect(() => {
        if (selected) loadComparison(selected, compareTarget, previousVersion);
    });

    async function loadProject() {
        const res = await fetch(`/api/projects/${projectId}`);
        if (!res.ok) return;
        const project = await res.json();
        projectName = project.name ?? projectName;
        canEdit = project.effective_role === 'owner' || project.effective_role === 'editor';
    }

    async function load() {
        loading = true;
        errorMessage = '';
        try {
            await loadProject();
            versions = await fetchProjectVersions(projectId);
            selected = versions.find((version) => version.id === selected?.id) ?? versions[0] ?? null;
        } catch (err) {
            errorMessage = (err as Error).message;
        }
        loading = false;
    }

    function selectVersion(version: ProjectVersion) {
        selected = version;
        selectedPath = null;
    }

    async function submitRename(label: string) {
        renaming = false;
        if (!selected) return;
        try {
            await renameProjectVersion(projectId, selected.id, label);
            await load();
        } catch (err) {
            errorMessage = (err as Error).message;
        }
    }

    async function restoreSelected() {
        confirmRestore = false;
        if (!selected) return;
        busy = true;
        try {
            await restoreProjectVersion(projectId, selected.id);
            goto(`/project/${projectId}`);
        } catch (err) {
            errorMessage = (err as Error).message;
        }
        busy = false;
    }

    onMount(load);
</script>

<svelte:head>
    <title>Version history - {projectName} - {$brandingStore.site_name}</title>
</svelte:head>

<div class="flex h-screen flex-col bg-[var(--color-surface-muted)]">
    <header class="flex items-center gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-3">
        <button onclick={() => goto(`/project/${projectId}`)} class="rounded-md p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]" title="Back to the project" aria-label="Back to the project">
            <Icon icon="mdi:arrow-left" class="text-xl" />
        </button>
        <div class="min-w-0">
            <p class="text-xs text-[var(--color-ink-muted)]">Version history</p>
            <h1 class="truncate text-base font-semibold text-[var(--color-ink)]">{projectName}</h1>
        </div>
        <div class="ml-auto flex items-center gap-2">
            {#if selected && canEdit}
                <button onclick={() => (renaming = true)} class="flex items-center gap-1.5 rounded-md border border-[var(--color-line)] px-3 py-1.5 text-sm font-medium text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)]">
                    <Icon icon="mdi:tag-outline" class="text-base" />
                    {selected.label ? 'Rename' : 'Name this version'}
                </button>
                <button onclick={() => (confirmRestore = true)} disabled={busy} class="flex items-center gap-1.5 rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-sm font-semibold text-white hover:opacity-90 disabled:opacity-50">
                    <Icon icon={busy ? 'mdi:loading' : 'mdi:restore'} class="text-base {busy ? 'animate-spin' : ''}" />
                    Restore this version
                </button>
            {/if}
        </div>
    </header>

    {#if errorMessage}
        <div class="border-b border-[var(--color-danger)]/30 bg-[var(--color-danger)]/10 px-4 py-2 text-sm text-[var(--color-danger)]">{errorMessage}</div>
    {/if}

    <div class="flex min-h-0 flex-1 flex-col-reverse md:flex-row">
        {#if loading}
            <main class="flex-1 p-6">
                <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading history...</p>
            </main>
        {:else if !selected}
            <main class="flex flex-1 flex-col items-center justify-center gap-2 p-6 text-center text-[var(--color-ink-muted)]">
                <Icon icon="mdi:history" class="text-5xl opacity-50" />
                <p class="text-sm font-medium text-[var(--color-ink)]">No versions yet</p>
                <p class="max-w-sm text-sm">A snapshot of the whole project is saved every time someone leaves after making changes, or when you click Save version.</p>
            </main>
        {:else}
            <aside class="h-56 flex-shrink-0 border-b border-[var(--color-line)] bg-[var(--color-surface)] md:h-auto md:w-64 md:border-b-0 md:border-r">
                <FileChangeList {changes} selectedPath={selectedChange?.path ?? null} onSelect={(path) => (selectedPath = path)} />
            </aside>
            <main class="min-h-0 flex-1 overflow-y-auto p-4 md:p-6">
                <div class="mb-4 flex flex-wrap items-center gap-3">
                    <div class="flex -space-x-1.5">
                        {#each selected.editors as editor (editor.id)}
                            <PersonAvatar person={editor} sizeClass="h-8 w-8" textClass="text-xs" />
                        {/each}
                    </div>
                    <div class="min-w-0">
                        <p class="text-sm font-semibold text-[var(--color-ink)]">
                            {selected.label ?? `${versionKindLabels[selected.kind]} version`}
                        </p>
                        <p class="text-xs text-[var(--color-ink-muted)]">
                            {versionDay(selected)} at {versionTime(selected)} · {changedCount} {changedCount === 1 ? 'file' : 'files'} changed · Edited by {selected.editors.map((editor) => editor.name).join(', ') || 'unknown'}
                        </p>
                    </div>
                    <div class="ml-auto flex items-center gap-3">
                        <select bind:value={compareTarget} aria-label="Compare with" class="rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2 py-1 text-xs text-[var(--color-ink)]">
                            <option value="previous">Changes in this version</option>
                            <option value="current">Compare with current project</option>
                        </select>
                        <label class="flex items-center gap-1.5 text-xs text-[var(--color-ink-muted)]">
                            <input type="checkbox" bind:checked={showUnchanged} class="rounded border-[var(--color-line)]" />
                            Show all lines
                        </label>
                    </div>
                </div>

                {#if filesLoading}
                    <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Loading files...</p>
                {:else if !selectedChange}
                    <p class="text-sm text-[var(--color-ink-muted)]">This version has no files.</p>
                {:else}
                    <div class="mb-2 flex items-center gap-3">
                        <p class="truncate font-mono text-sm font-semibold text-[var(--color-ink)]">{selectedChange.path}</p>
                        {#if isTextChange(selectedChange)}
                            <span class="text-xs font-semibold text-emerald-600 dark:text-emerald-400">+{changeSummary.added}</span>
                            <span class="text-xs font-semibold text-rose-600 dark:text-rose-400">-{changeSummary.removed}</span>
                        {/if}
                    </div>
                    {#if isTextChange(selectedChange)}
                        <VersionDiffView lines={diff} {showUnchanged} />
                    {:else}
                        <BinaryChangeNotice change={selectedChange} />
                    {/if}
                {/if}
            </main>
        {/if}

        <aside class="h-72 flex-shrink-0 border-b border-[var(--color-line)] bg-[var(--color-surface)] md:h-auto md:w-80 md:border-b-0 md:border-l">
            <VersionTimeline {versions} selectedId={selected?.id ?? null} onSelect={selectVersion} />
        </aside>
    </div>
</div>

{#if confirmRestore && selected}
    <ConfirmModal
        title="Restore this version"
        message="Every file in the project will be put back the way it was in this version, for everyone. Files added since then are removed. The current project is saved as a version first, so you can undo this from history."
        confirmLabel="Restore"
        tone="accent"
        onconfirm={restoreSelected}
        onclose={() => (confirmRestore = false)}
    />
{/if}

{#if renaming && selected}
    <PromptModal
        title="Name this version"
        label="Version name"
        icon="mdi:tag-outline"
        value={selected.label ?? ''}
        confirmLabel="Save"
        onsubmit={submitRename}
        onclose={() => (renaming = false)}
    />
{/if}
