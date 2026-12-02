<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { ROLE_DESCRIPTIONS, ROLE_ICONS, ROLE_LABELS } from '#lib/ts/account/workspace';

    let { value = $bindable() }: { value: 'member' | 'viewer' } = $props();

    const roles = ['member', 'viewer'] as const;
</script>

<div role="radiogroup" aria-label="Role for new members" class="space-y-2">
    {#each roles as role (role)}
        {@const selected = value === role}
        <label
            class="relative flex cursor-pointer items-center gap-3 rounded-lg border px-3 py-2.5 transition-colors focus-within:ring-2 focus-within:ring-[var(--color-accent)]/40 {selected
                ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)]'
                : 'border-[var(--color-line)] hover:bg-[var(--color-surface-sunken)]'}"
        >
            <input type="radio" name="team-default-role" value={role} bind:group={value} class="sr-only" />
            <span class="flex h-9 w-9 flex-shrink-0 items-center justify-center rounded-md {selected ? 'bg-[var(--color-accent)] text-white' : 'bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]'}">
                <Icon icon={ROLE_ICONS[role]} class="block text-xl" />
            </span>
            <span class="min-w-0 flex-1">
                <span class="block text-sm font-medium leading-5 text-[var(--color-ink)]">{ROLE_LABELS[role]}</span>
                <span class="block text-xs leading-4 text-[var(--color-ink-muted)]">{ROLE_DESCRIPTIONS[role]}</span>
            </span>
            <span class="flex h-5 w-5 flex-shrink-0 items-center justify-center rounded-full border-2 {selected ? 'border-[var(--color-accent)]' : 'border-[var(--color-ink-muted)]'}">
                {#if selected}<span class="block h-2.5 w-2.5 rounded-full bg-[var(--color-accent)]"></span>{/if}
            </span>
        </label>
    {/each}
</div>
