<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import WebhookForm from '#lib/components/settings/webhooks/WebhookForm.svelte';
    import { userStore } from '#lib/ts/account/auth';
    import { refreshTeams, teamsStore } from '#lib/ts/account/workspace';
    import { formatTimestamp } from '#lib/ts/drive/item-info';
    import { primaryButtonClass } from '#lib/ts/ui/settings';
    import {
        createWebhook,
        deleteWebhook,
        fetchDeliveries,
        fetchWebhooks,
        testWebhook,
        updateWebhook,
        webhookEvents,
        webhookStyle,
        type Webhook,
        type WebhookDelivery,
        type WebhookDraft
    } from '#lib/ts/integrations/webhooks';

    let webhooks = $state<Webhook[]>([]);
    let editing = $state<Webhook | null>(null);
    let creating = $state(false);
    let openLog = $state<string | null>(null);
    let deliveries = $state<WebhookDelivery[]>([]);
    let shownSecret = $state<string | null>(null);
    let message = $state('');

    let owners = $derived([
        { id: $userStore?.id ?? '', label: 'Your own items' },
        ...$teamsStore.filter((team) => team.role !== 'viewer').map((team) => ({ id: team.id, label: team.name }))
    ]);

    async function reload() {
        webhooks = await fetchWebhooks().catch(() => []);
    }

    onMount(() => {
        reload();
        refreshTeams().catch(() => {});
    });

    async function save(draft: WebhookDraft) {
        if (editing) await updateWebhook(editing.id, draft);
        else await createWebhook(draft);
        editing = null;
        creating = false;
        await reload();
    }

    async function remove(hook: Webhook) {
        await deleteWebhook(hook.id).catch((error) => (message = error.message));
        await reload();
    }

    async function sendTest(hook: Webhook) {
        message = '';
        await testWebhook(hook.id).catch((error) => (message = error.message));
        message = message || `A test message is on its way to ${hook.name}.`;
        setTimeout(() => showLog(hook, true), 2000);
    }

    async function showLog(hook: Webhook, keepOpen = false) {
        if (openLog === hook.id && !keepOpen) {
            openLog = null;
            return;
        }
        openLog = hook.id;
        deliveries = await fetchDeliveries(hook.id).catch(() => []);
    }

    function eventLabels(hook: Webhook) {
        return webhookEvents.filter((event) => hook.events.includes(event.value)).map((event) => event.label).join(', ');
    }

    function blankDraft(): WebhookDraft {
        return { account_id: $userStore?.id ?? '', name: '', url: '', events: ['comment', 'mention'], enabled: true };
    }
</script>

<SettingsHeader
    title="Webhooks"
    description="Send a message to Discord, Slack or your own service when something happens. Team webhooks cover the team's items."
    icon="mdi:webhook"
/>

<div class="mb-4 flex justify-end">
    <button onclick={() => (creating = true)} class={primaryButtonClass}><Icon icon="mdi:plus" class="text-base" /> New webhook</button>
</div>

{#if message}
    <p class="mb-3 text-sm text-[var(--color-ink-muted)]">{message}</p>
{/if}

{#if webhooks.length === 0}
    <p class="rounded-md border border-dashed border-[var(--color-line)] p-6 text-center text-sm text-[var(--color-ink-muted)]">No webhooks yet.</p>
{:else}
    <ul class="divide-y divide-[var(--color-line)] rounded-md border border-[var(--color-line)] bg-[var(--color-surface)]">
        {#each webhooks as hook (hook.id)}
            <li class="px-4 py-3">
                <div class="flex items-center gap-3">
                    <Icon icon={webhookStyle(hook.url) === 'Discord' ? 'mdi:discord' : webhookStyle(hook.url) === 'Slack' ? 'mdi:slack' : 'mdi:webhook'} class="text-xl text-[var(--color-ink-muted)]" />
                    <div class="min-w-0 flex-1">
                        <p class="truncate text-sm font-medium text-[var(--color-ink)]">{hook.name}{hook.enabled ? '' : ' (off)'}</p>
                        <p class="truncate text-xs text-[var(--color-ink-muted)]">{hook.owner_name ?? 'Your items'} · {eventLabels(hook)}</p>
                    </div>
                    <button onclick={() => sendTest(hook)} class="rounded px-2 py-1 text-xs text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Send test</button>
                    <button onclick={() => showLog(hook)} class="rounded px-2 py-1 text-xs text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Deliveries</button>
                    <button onclick={() => (shownSecret = shownSecret === hook.id ? null : hook.id)} class="rounded px-2 py-1 text-xs text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Secret</button>
                    <button onclick={() => (editing = hook)} class="rounded p-1.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]" aria-label={`Edit ${hook.name}`}><Icon icon="mdi:pencil-outline" class="text-base" /></button>
                    <button onclick={() => remove(hook)} class="rounded p-1.5 text-[var(--color-ink-muted)] hover:text-[var(--color-danger)]" aria-label={`Delete ${hook.name}`}><Icon icon="mdi:trash-can-outline" class="text-base" /></button>
                </div>
                {#if shownSecret === hook.id}
                    <p class="mt-2 text-xs text-[var(--color-ink-muted)]">Requests carry <code>X-Typserif-Signature: sha256=</code> and the HMAC-SHA256 of the body with this secret: <code class="select-all break-all text-[var(--color-ink)]">{hook.secret}</code></p>
                {/if}
                {#if openLog === hook.id}
                    <ul class="mt-2 space-y-1 text-xs">
                        {#each deliveries as delivery (delivery.created_at)}
                            <li class="flex gap-2 text-[var(--color-ink-muted)]">
                                <Icon icon={delivery.status_code && delivery.status_code < 300 ? 'mdi:check-circle' : 'mdi:alert-circle'} class="text-sm {delivery.status_code && delivery.status_code < 300 ? 'text-[var(--color-success)]' : 'text-[var(--color-danger)]'}" />
                                <span>{formatTimestamp(delivery.created_at)} · {delivery.event} · {delivery.status_code ?? delivery.error}{delivery.attempts > 1 ? ` · ${delivery.attempts} tries` : ''}</span>
                            </li>
                        {:else}
                            <li class="text-[var(--color-ink-muted)]">Nothing sent yet.</li>
                        {/each}
                    </ul>
                {/if}
            </li>
        {/each}
    </ul>
{/if}

{#if creating || editing}
    <WebhookForm
        draft={editing ? { account_id: editing.account_id, name: editing.name, url: editing.url, events: editing.events, enabled: editing.enabled } : blankDraft()}
        {owners}
        editing={editing !== null}
        onSave={save}
        onClose={() => { creating = false; editing = null; }}
    />
{/if}
