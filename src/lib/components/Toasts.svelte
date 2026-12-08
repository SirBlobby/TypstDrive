<script lang="ts">
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { dismissToast, runToastAction, toastsStore } from '#lib/ts/ui/toasts';
</script>

<div class="pointer-events-none fixed bottom-4 left-1/2 z-[200] flex -translate-x-1/2 flex-col items-center gap-2" aria-live="polite">
    {#each $toastsStore as toast (toast.id)}
        <div class="pointer-events-auto flex items-center gap-3 rounded-lg bg-[var(--color-ink)] px-4 py-2.5 text-sm text-[var(--color-surface)] shadow-xl">
            <span>{toast.message}</span>
            {#if toast.actionLabel}
                <button onclick={() => runToastAction(toast)} class="font-semibold text-[var(--color-accent-soft)] underline-offset-2 hover:underline">{toast.actionLabel}</button>
            {/if}
            <button onclick={() => dismissToast(toast.id)} class="opacity-70 hover:opacity-100" aria-label="Dismiss">
                <Icon icon="mdi:close" class="text-base" />
            </button>
        </div>
    {/each}
</div>
