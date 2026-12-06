<script lang="ts" module>
    export type NewItem = {
        label: string;
        description: string;
        icon: string;
        color: string;
        busy?: boolean;
        action: () => void;
    };
</script>

<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';

    let { createItems, importItems, onClose }: {
        createItems: NewItem[];
        importItems: NewItem[];
        onClose: () => void;
    } = $props();

    function run(item: NewItem) {
        onClose();
        item.action();
    }

    function handleKeydown(event: KeyboardEvent) {
        if (event.key === 'Escape') onClose();
    }
</script>

<svelte:window onkeydown={handleKeydown} />

<div role="menu" aria-label="Create new" class="absolute right-0 top-full z-30 mt-1 w-[21rem] rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] p-2 shadow-xl">
    <p class="px-1.5 pb-1.5 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Create</p>
    <div class="grid grid-cols-3 gap-1">
        {#each createItems as item (item.label)}
            <button
                role="menuitem"
                title={item.description}
                onclick={() => run(item)}
                class="flex flex-col items-center gap-1.5 rounded-md px-1 py-2.5 text-center hover:bg-[var(--color-surface-sunken)] focus-visible:bg-[var(--color-surface-sunken)] focus-visible:outline-none"
            >
                <span class="flex h-9 w-9 items-center justify-center rounded-md bg-[var(--color-surface-muted)]">
                    <Icon icon={item.icon} class="text-xl {item.color}" />
                </span>
                <span class="text-xs font-medium leading-tight text-[var(--color-ink)]">{item.label}</span>
            </button>
        {/each}
    </div>

    {#if importItems.length > 0}
        <div class="mt-2 border-t border-[var(--color-line)] pt-2">
            <p class="px-1.5 pb-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Import</p>
            <div class="flex flex-col">
                {#each importItems as item (item.label)}
                    <button
                        role="menuitem"
                        onclick={() => run(item)}
                        disabled={item.busy}
                        class="flex items-center gap-2.5 rounded-md px-1.5 py-1.5 text-left hover:bg-[var(--color-surface-sunken)] focus-visible:bg-[var(--color-surface-sunken)] focus-visible:outline-none disabled:opacity-50"
                    >
                        <Icon icon={item.busy ? 'mdi:loading' : item.icon} class="shrink-0 text-lg {item.color} {item.busy ? 'animate-spin' : ''}" />
                        <span class="text-sm text-[var(--color-ink)]">{item.label}</span>
                        <span class="ml-auto truncate text-xs text-[var(--color-ink-muted)]">{item.description}</span>
                    </button>
                {/each}
            </div>
        </div>
    {/if}
</div>
