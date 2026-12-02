<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { ROLE_ICONS, ROLE_LABELS, type TeamRole } from '#lib/ts/account/workspace';

    let { role }: { role: TeamRole } = $props();
</script>

<span class="inline-flex flex-shrink-0 items-center gap-1.5 rounded-md bg-[var(--color-surface-sunken)] px-2 py-1 text-xs font-medium leading-none text-[var(--color-ink-muted)]">
    <Icon icon={ROLE_ICONS[role]} class="block text-sm" />
    {ROLE_LABELS[role]}
</span>
