<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import DriveSectionTitle from './DriveSectionTitle.svelte';
    import { fetchRecent, openedAgo, recentIcon, recentUrl, type RecentItem } from '#lib/ts/drive/recent';

    let items = $state<RecentItem[]>([]);

    onMount(async () => {
        items = await fetchRecent();
    });
</script>

{#if items.length > 0}
    <section class="mb-8">
        <DriveSectionTitle title="Continue where you left off" />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {#each items as item (`${item.kind}:${item.id}`)}
                <a href={recentUrl(item)} class="flex items-center gap-3 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2.5 transition hover:border-[var(--color-accent)]">
                    <span class="flex h-9 w-9 flex-shrink-0 items-center justify-center rounded-md bg-[var(--color-accent-soft)] text-[var(--color-accent)]">
                        <Icon icon={recentIcon(item)} class="text-xl" />
                    </span>
                    <span class="min-w-0">
                        <span class="block truncate text-sm font-medium text-[var(--color-ink)]">{item.name}</span>
                        <span class="block text-xs text-[var(--color-ink-muted)]">{openedAgo(item.opened_at)}</span>
                    </span>
                </a>
            {/each}
        </div>
    </section>
{/if}
