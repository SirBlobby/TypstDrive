<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import TeamSettingsSection from './TeamSettingsSection.svelte';
    import { formatBytes, formatDate } from '#lib/ts/ui/settings';
    import type { TeamDetail } from '#lib/ts/account/workspace';

    let { team }: { team: TeamDetail } = $props();

    let usage = $derived(team.overview.usage);
    let quotaBytes = $derived(team.overview.quota_bytes);
    let barScale = $derived(quotaBytes > 0 ? quotaBytes : usage.total_size_bytes);
    let overQuota = $derived(quotaBytes > 0 && usage.total_size_bytes >= quotaBytes);
    let contentTypes = $derived([
        { label: 'Documents', icon: 'mdi:file-document-outline', count: team.overview.documents, bytes: usage.documents_size_bytes, barClass: 'bg-[var(--color-accent)]', iconClass: 'text-[var(--color-accent)]' },
        { label: 'Files', icon: 'mdi:paperclip', count: team.overview.files, bytes: usage.files_size_bytes, barClass: 'bg-purple-500', iconClass: 'text-purple-500' },
        { label: 'Projects', icon: 'mdi:folder-outline', count: team.overview.projects, bytes: usage.projects_size_bytes, barClass: 'bg-teal-500', iconClass: 'text-teal-500' }
    ]);

    function share(bytes: number) {
        return barScale > 0 ? Math.min(100, (bytes / barScale) * 100) : 0;
    }
</script>

<TeamSettingsSection title="Overview" icon="mdi:chart-box-outline" note={`Created ${formatDate(team.created_at)}`}>
    <div class="flex items-baseline justify-between gap-3">
        <p class="text-2xl font-semibold leading-none tabular-nums {overQuota ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink)]'}">
            {formatBytes(usage.total_size_bytes)}
            <span class="text-xs font-normal text-[var(--color-ink-muted)]">used</span>
        </p>
        <p class="text-xs text-[var(--color-ink-muted)]">{quotaBytes > 0 ? `${formatBytes(quotaBytes)} limit` : 'No storage limit'}</p>
    </div>

    <div class="mt-3 flex h-2 w-full overflow-hidden rounded-full bg-[var(--color-surface-sunken)]" aria-hidden="true">
        {#if overQuota}
            <div class="h-full w-full bg-[var(--color-danger)]"></div>
        {:else}
            {#each contentTypes as type (type.label)}
                <div class="h-full {type.barClass}" style="width: {share(type.bytes)}%"></div>
            {/each}
        {/if}
    </div>

    <ul class="mt-3 divide-y divide-[var(--color-line)]">
        {#each contentTypes as type (type.label)}
            <li class="flex items-center gap-3 py-2.5 text-sm last:pb-0">
                <Icon icon={type.icon} class="block flex-shrink-0 text-lg {type.iconClass}" />
                <span class="flex-1 text-[var(--color-ink)]">{type.label}</span>
                <span class="font-medium tabular-nums text-[var(--color-ink)]">{type.count}</span>
                <span class="w-20 text-right text-xs tabular-nums text-[var(--color-ink-muted)]">{formatBytes(type.bytes)}</span>
            </li>
        {/each}
        <li class="flex items-center gap-3 py-2.5 text-sm last:pb-0">
            <Icon icon="ph:package" class="block flex-shrink-0 text-lg text-amber-500" />
            <span class="flex-1 text-[var(--color-ink)]">Packages</span>
            <span class="font-medium tabular-nums text-[var(--color-ink)]">{team.overview.packages}</span>
            <span class="w-20 truncate text-right font-mono text-xs text-[var(--color-ink-muted)]" title="Name space">
                {team.namespace ? `@${team.namespace}` : ''}
            </span>
        </li>
    </ul>
</TeamSettingsSection>
