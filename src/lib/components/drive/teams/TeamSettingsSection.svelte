<script lang="ts">
    import type { Snippet } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';

    let { title, icon, note = '', children }: { title: string; icon: string; note?: string; children: Snippet } = $props();
</script>

<section>
    <header class="mb-3 flex items-center gap-2">
        <Icon {icon} class="block flex-shrink-0 text-lg text-[var(--color-ink-muted)]" />
        <h3 class="flex-1 text-sm font-semibold leading-none text-[var(--color-ink)]">{title}</h3>
        {#if note}
            <span class="text-xs leading-none text-[var(--color-ink-muted)]">{note}</span>
        {/if}
    </header>
    {@render children()}
</section>
