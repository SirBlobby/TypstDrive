<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import { formatDate, primaryButtonClass, secondaryButtonClass } from '#lib/ts/ui/settings';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import { createGitSshKey, deleteGitSshKey, fetchGitSshKey, type GitSshKey } from '#lib/ts/integrations/git';

    let { sshEnabled }: { sshEnabled: boolean } = $props();

    let key = $state<GitSshKey | null>(null);
    let loaded = $state(false);
    let busy = $state<string | null>(null);
    let confirmingReplace = $state(false);
    let copied = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);

    async function run(name: string, action: () => Promise<void>) {
        busy = name;
        message = null;
        try {
            await action();
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        busy = null;
    }

    const create = () =>
        run('create', async () => {
            key = await createGitSshKey();
            confirmingReplace = false;
            copied = false;
            message = { kind: 'success', text: 'Created your SSH key. Add the public key to your Git server.' };
        });

    const remove = () =>
        run('delete', async () => {
            await deleteGitSshKey();
            key = null;
            confirmingReplace = false;
        });

    async function copy() {
        if (!key) return;
        try {
            await navigator.clipboard.writeText(key.public_key);
            copied = true;
            setTimeout(() => (copied = false), 2000);
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
    }

    onMount(async () => {
        try {
            key = await fetchGitSshKey();
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        loaded = true;
    });
</script>

{#if loaded && (key || sshEnabled)}
    <SettingsCard title="SSH key" description="Use one SSH key for every Git server you link over SSH. TypstDrive keeps the private key; you add the public key to your Git server.">
        {#if key}
            <div class="flex flex-col gap-3 px-5 py-4">
                <div>
                    <p class="text-sm font-medium text-[var(--color-ink)]">Public key</p>
                    <p class="mt-0.5 text-xs text-[var(--color-ink-muted)]">Created {formatDate(key.created_at)}</p>
                </div>
                <div class="flex items-start gap-2">
                    <code class="min-w-0 flex-1 break-all rounded-md border border-[var(--color-line)] bg-[var(--color-surface-muted)] px-3 py-2 font-mono text-xs text-[var(--color-ink)]">{key.public_key}</code>
                    <button onclick={copy} class="{secondaryButtonClass} shrink-0">
                        <Icon icon={copied ? 'mdi:check' : 'mdi:content-copy'} class="text-base" />
                        {copied ? 'Copied' : 'Copy'}
                    </button>
                </div>
                <p class="break-all font-mono text-xs text-[var(--color-ink-muted)]">{key.fingerprint}</p>
            </div>
            <div class="flex flex-col gap-3 px-5 py-4">
                {#if confirmingReplace}
                    <p class="text-sm text-[var(--color-ink-muted)]">Repositories linked with this key stop syncing until you add the new public key to the Git server.</p>
                {/if}
                <div class="flex flex-wrap items-center gap-2">
                    {#if sshEnabled}
                        {#if confirmingReplace}
                            <button onclick={create} disabled={busy !== null} class={primaryButtonClass}>
                                <Icon icon={busy === 'create' ? 'mdi:loading' : 'mdi:key-change'} class="text-base {busy === 'create' ? 'animate-spin' : ''}" />
                                Replace key
                            </button>
                            <button onclick={() => (confirmingReplace = false)} disabled={busy !== null} class={secondaryButtonClass}>Cancel</button>
                        {:else}
                            <button onclick={() => (confirmingReplace = true)} disabled={busy !== null} class={secondaryButtonClass}>
                                <Icon icon="mdi:key-change" class="text-base" />
                                Replace key
                            </button>
                        {/if}
                    {/if}
                    <button onclick={remove} disabled={busy !== null} class={secondaryButtonClass}>
                        <Icon icon={busy === 'delete' ? 'mdi:loading' : 'mdi:delete-outline'} class="text-base {busy === 'delete' ? 'animate-spin' : ''}" />
                        Delete key
                    </button>
                </div>
                {#if message}
                    <p class="text-sm {message.kind === 'success' ? 'text-[var(--color-success)]' : 'text-[var(--color-danger)]'}">{message.text}</p>
                {/if}
            </div>
        {:else}
            <div class="flex flex-col gap-3 px-5 py-4">
                <div>
                    <button onclick={create} disabled={busy !== null} class={primaryButtonClass}>
                        <Icon icon={busy === 'create' ? 'mdi:loading' : 'mdi:key-plus'} class="text-base {busy === 'create' ? 'animate-spin' : ''}" />
                        Create SSH key
                    </button>
                </div>
                {#if message}
                    <p class="text-sm {message.kind === 'success' ? 'text-[var(--color-success)]' : 'text-[var(--color-danger)]'}">{message.text}</p>
                {/if}
            </div>
        {/if}
    </SettingsCard>
{/if}
