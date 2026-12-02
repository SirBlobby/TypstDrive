<script lang="ts">
    import type { Snippet } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import FolderColorPicker from '../FolderColorPicker.svelte';
    import { iconLabel, matchingIconGroups, teamIcon } from '#lib/ts/account/team-icons';

    let { icon = $bindable(), color = $bindable(), children }: { icon: string; color: string | null; children: Snippet } = $props();

    let open = $state(false);
    let query = $state('');
    let groups = $derived(matchingIconGroups(query));
</script>

<div class="space-y-3">
    <div class="flex items-center gap-4">
        <button
            type="button"
            onclick={() => (open = !open)}
            aria-expanded={open}
            aria-label="Change icon and color"
            title="Change icon and color"
            class="group relative flex h-16 w-16 flex-shrink-0 items-center justify-center rounded-xl bg-[var(--color-accent-soft)] text-[var(--color-accent)] ring-offset-2 ring-offset-[var(--color-surface)] transition hover:ring-2 hover:ring-[var(--color-accent)] {open ? 'ring-2 ring-[var(--color-accent)]' : ''}"
            style={color ? `color: ${color}; background-color: ${color}1a;` : ''}
        >
            <Icon icon={teamIcon(icon)} class="block text-4xl" />
            <span class="absolute -bottom-1.5 -right-1.5 rounded-full border border-[var(--color-line)] bg-[var(--color-surface)] p-1 text-[var(--color-ink-muted)] group-hover:text-[var(--color-ink)]">
                <Icon icon="mdi:pencil-outline" class="block text-xs" />
            </span>
        </button>
        <div class="min-w-0 flex-1">{@render children()}</div>
    </div>

    {#if open}
        <div class="space-y-3 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-muted)] p-3">
            <FolderColorPicker {color} label="Team color" defaultColor="var(--color-accent)" columnsClass="grid-cols-10" onchange={(value) => (color = value)} />
            <input
                type="search"
                bind:value={query}
                placeholder="Search icons"
                aria-label="Search icons"
                class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-1.5 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none"
            />
            <div class="max-h-48 space-y-2 overflow-y-auto">
                {#each groups as group (group.label)}
                    <div>
                        <p class="pb-1 text-[11px] font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">{group.label}</p>
                        <div class="flex flex-wrap gap-1">
                            {#each group.icons as option (option)}
                                <button
                                    type="button"
                                    onclick={() => (icon = option)}
                                    aria-pressed={teamIcon(icon) === option}
                                    aria-label={iconLabel(option)}
                                    title={iconLabel(option)}
                                    class="flex h-9 w-9 items-center justify-center rounded-md transition {teamIcon(icon) === option ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]'}"
                                >
                                    <Icon icon={option} class="text-xl" />
                                </button>
                            {/each}
                        </div>
                    </div>
                {:else}
                    <p class="py-4 text-center text-xs text-[var(--color-ink-muted)]">No icon matches your search.</p>
                {/each}
            </div>
        </div>
    {/if}
</div>
