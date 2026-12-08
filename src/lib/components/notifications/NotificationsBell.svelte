<script lang="ts">
    import { onMount } from 'svelte';
    import { goto } from '$app/navigation';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { formatTimestamp } from '#lib/ts/drive/item-info';
    import {
        loadNotifications,
        markNotificationsRead,
        notificationsStore,
        unreadNotificationsStore,
        watchNotifications,
        type NotificationItem
    } from '#lib/ts/account/notifications';

    let { buttonClass = '' }: { buttonClass?: string } = $props();

    const kindIcons: Record<NotificationItem['kind'], string> = {
        mention: 'mdi:at',
        assigned: 'mdi:account-arrow-right-outline',
        reply: 'mdi:reply-outline',
        comment: 'mdi:comment-outline',
        shared: 'mdi:share-variant-outline'
    };

    let open = $state(false);
    let container = $state<HTMLDivElement | null>(null);

    onMount(() => watchNotifications());

    function toggle() {
        open = !open;
        if (open) loadNotifications();
    }

    async function openItem(item: NotificationItem) {
        open = false;
        if (!item.read) await markNotificationsRead([item.id]);
        goto(item.path);
    }

    function closeOutside(event: MouseEvent) {
        if (open && container && !container.contains(event.target as Node)) open = false;
    }
</script>

<svelte:window onclick={closeOutside} onkeydown={(event) => event.key === 'Escape' && (open = false)} />

<div class="relative" bind:this={container}>
    <button
        onclick={toggle}
        class="relative flex items-center justify-center rounded-md p-1.5 text-[var(--color-ink-muted)] transition-colors hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)] {buttonClass}"
        title="Notifications"
        aria-label={$unreadNotificationsStore > 0 ? `${$unreadNotificationsStore} unread notifications` : 'Notifications'}
        aria-haspopup="menu"
        aria-expanded={open}
    >
        <Icon icon={$unreadNotificationsStore > 0 ? 'mdi:bell-badge-outline' : 'mdi:bell-outline'} class="text-lg" />
        {#if $unreadNotificationsStore > 0}
            <span class="absolute -right-0.5 -top-0.5 min-w-[1rem] rounded-full bg-[var(--color-danger)] px-1 text-center text-[10px] font-bold leading-4 text-white">{$unreadNotificationsStore > 99 ? '99+' : $unreadNotificationsStore}</span>
        {/if}
    </button>

    {#if open}
        <div role="menu" class="absolute right-0 top-full z-[120] mt-1 w-80 overflow-hidden rounded-xl border border-[var(--color-line)] bg-[var(--color-surface)] shadow-xl">
            <div class="flex items-center justify-between border-b border-[var(--color-line)] px-4 py-2.5">
                <h2 class="text-sm font-semibold text-[var(--color-ink)]">Notifications</h2>
                {#if $unreadNotificationsStore > 0}
                    <button onclick={() => markNotificationsRead()} class="text-xs font-medium text-[var(--color-accent)] hover:underline">Mark all as read</button>
                {/if}
            </div>
            <ul class="max-h-[60vh] overflow-y-auto">
                {#each $notificationsStore as item (item.id)}
                    <li>
                        <button role="menuitem" onclick={() => openItem(item)} class="flex w-full gap-3 px-4 py-3 text-left hover:bg-[var(--color-surface-sunken)] {item.read ? '' : 'bg-[var(--color-accent-soft)]/40'}">
                            <span class="mt-0.5 flex h-7 w-7 flex-shrink-0 items-center justify-center rounded-full bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]">
                                <Icon icon={kindIcons[item.kind] ?? 'mdi:bell-outline'} class="text-sm" />
                            </span>
                            <span class="min-w-0 flex-1">
                                <span class="block text-sm text-[var(--color-ink)] {item.read ? '' : 'font-semibold'}">{item.summary}</span>
                                {#if item.preview}
                                    <span class="mt-0.5 block line-clamp-2 text-xs text-[var(--color-ink-muted)]">{item.preview}</span>
                                {/if}
                                <span class="mt-1 block text-[11px] text-[var(--color-ink-muted)]">{formatTimestamp(item.created_at)}</span>
                            </span>
                            {#if !item.read}
                                <span class="mt-2 h-2 w-2 flex-shrink-0 rounded-full bg-[var(--color-accent)]"></span>
                            {/if}
                        </button>
                    </li>
                {:else}
                    <li class="px-4 py-8 text-center text-sm text-[var(--color-ink-muted)]">You are all caught up.</li>
                {/each}
            </ul>
            <a href="/settings?section=notifications" onclick={() => (open = false)} class="block border-t border-[var(--color-line)] px-4 py-2 text-center text-xs text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]">Notification settings</a>
        </div>
    {/if}
</div>
