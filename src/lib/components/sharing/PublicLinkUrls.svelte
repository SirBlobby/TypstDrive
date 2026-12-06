<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { FORMATS, copyText, formatUrl, imageUrl, type PublicLink } from '#lib/ts/sharing/public-links';

    let { link, drawing = false }: { link: PublicLink; drawing?: boolean } = $props();

    type Row = { key: string; label: string; icon: string; url: string; views: number };

    let copiedKey = $state<string | null>(null);

    let rows = $derived.by((): Row[] => {
        if (drawing) {
            if (!link.pdf.enabled) return [];
            return [
                { key: 'svg', label: 'SVG image', icon: 'mdi:svg', url: imageUrl(link.slug, 'svg'), views: link.pdf.views },
                { key: 'png', label: 'PNG image', icon: 'mdi:image-outline', url: imageUrl(link.slug, 'png'), views: link.pdf.views }
            ];
        }
        return FORMATS.filter((entry) => link[entry.format].enabled).map((entry) => ({
            key: entry.format,
            label: entry.label,
            icon: entry.icon,
            url: formatUrl(entry.format, link.slug),
            views: link[entry.format].views
        }));
    });

    async function copy(row: Row) {
        if (await copyText(row.url)) {
            copiedKey = row.key;
            setTimeout(() => (copiedKey = null), 2000);
        }
    }
</script>

<div class="space-y-2">
    {#each rows as row (row.key)}
        <div class="flex items-center gap-2">
            <Icon icon={row.icon} class="flex-shrink-0 text-base text-[var(--color-ink-muted)]" />
            <input readonly value={row.url} aria-label="{row.label} link" class="min-w-0 flex-1 rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-2.5 py-1.5 font-mono text-xs text-[var(--color-ink)]" />
            <span class="hidden w-16 flex-shrink-0 text-right text-xs text-[var(--color-ink-muted)] sm:block">
                {row.views} {row.views === 1 ? 'view' : 'views'}
            </span>
            <button onclick={() => copy(row)} title="Copy {row.label} link" aria-label="Copy {row.label} link" class="rounded-md p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
                <Icon icon={copiedKey === row.key ? 'mdi:check' : 'mdi:content-copy'} class="text-base" />
            </button>
            <a href={row.url} target="_blank" rel="noopener" title="Open {row.label}" aria-label="Open {row.label}" class="rounded-md p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">
                <Icon icon="mdi:open-in-new" class="text-base" />
            </a>
        </div>
    {/each}
</div>
