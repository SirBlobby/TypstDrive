<script lang="ts">
    import { onMount, untrack } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import ConfirmModal from '../ConfirmModal.svelte';
    import {
        deleteGitLink,
        fetchGitAccounts,
        fetchGitSshKey,
        matchingAccount,
        parseExcludedPaths,
        scanGitHostKey,
        updateGitLink,
        type GitAccount,
        type GitLink,
        type GitLinkUpdate
    } from '#lib/ts/integrations/git';

    let { projectId, link, onupdated, onunlinked }: {
        projectId: string;
        link: GitLink;
        onupdated: (link: GitLink) => void;
        onunlinked: () => void;
    } = $props();

    const fieldClass = 'rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm text-[var(--color-ink)] focus:border-[var(--color-accent)] focus:outline-none';

    let token = $state('');
    let username = $state(untrack(() => link.username ?? ''));
    let excludedText = $state(untrack(() => link.excluded_paths.join('\n')));
    let busy = $state(false);
    let message = $state<{ kind: 'success' | 'error'; text: string } | null>(null);
    let confirmUnlink = $state(false);
    let accounts = $state<GitAccount[]>([]);
    let hasSshKey = $state(false);
    let scanned = $state<{ host_key: string; fingerprint: string } | null>(null);
    let scanning = $state(false);

    let savedAccount = $derived(matchingAccount(accounts, link.provider, link.repo_url));

    onMount(() => {
        fetchGitAccounts()
            .then((list) => (accounts = list))
            .catch(() => {});
        if (link.provider === 'ssh')
            fetchGitSshKey()
                .then((key) => (hasSshKey = key !== null))
                .catch(() => {});
    });

    async function checkServerKey() {
        scanning = true;
        message = null;
        try {
            scanned = await scanGitHostKey(projectId);
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        scanning = false;
    }

    async function saveServerKey() {
        if (!scanned) return;
        const hostKey = scanned.host_key;
        scanned = null;
        await save({ host_key: hostKey });
    }

    async function save(update: GitLinkUpdate) {
        busy = true;
        message = null;
        try {
            onupdated(await updateGitLink(projectId, update));
            token = '';
            message = { kind: 'success', text: 'Saved.' };
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        busy = false;
    }

    function saveSettings() {
        const update: GitLinkUpdate = { username, excluded_paths: parseExcludedPaths(excludedText) };
        if (token.trim()) update.token = token;
        save(update);
    }

    async function unlink() {
        confirmUnlink = false;
        busy = true;
        message = null;
        try {
            await deleteGitLink(projectId);
            onunlinked();
        } catch (err) {
            message = { kind: 'error', text: (err as Error).message };
        }
        busy = false;
    }
</script>

<div class="flex flex-col gap-3">
    {#if link.provider === 'ssh'}
        <div class="flex flex-col gap-1.5 text-xs">
            {#if link.ssh_key_missing && link.ssh_key_is_mine && !hasSshKey}
                <p class="text-amber-600 dark:text-amber-400">Your SSH key no longer exists. Create a new one in <a href="/settings?section=git" class="font-semibold text-[var(--color-accent)] hover:underline">Settings, Git</a>.</p>
            {:else if link.ssh_key_missing}
                <p class="text-amber-600 dark:text-amber-400">{link.ssh_key_user_name ? `The SSH key of ${link.ssh_key_user_name} can no longer be used for this link` : 'The SSH key for this link can no longer be used'}. {link.can_manage ? 'Use your own SSH key to keep syncing.' : 'Ask the project owner to switch keys.'}</p>
            {:else}
                <p class="flex items-center gap-1 text-[var(--color-ink-muted)]"><Icon icon="mdi:key-outline" class="text-sm" /> {link.ssh_key_is_mine || !link.ssh_key_user_name ? 'Uses your SSH key' : `Uses ${link.ssh_key_user_name}'s SSH key`}</p>
            {/if}
            {#if link.can_manage && (!link.ssh_key_is_mine || link.ssh_key_missing) && hasSshKey}
                <button type="button" onclick={() => save({ use_ssh_key: true })} disabled={busy} class="self-start text-xs font-semibold text-[var(--color-accent)] hover:underline disabled:opacity-60">Use my SSH key</button>
            {/if}
            {#if link.host_key_fingerprint}
                <p class="text-[var(--color-ink-muted)]">Server key: <span class="font-mono">{link.host_key_fingerprint}</span></p>
            {/if}
            {#if scanned}
                <div class="flex flex-col gap-1 rounded-md border border-[var(--color-line)] bg-[var(--color-surface-muted)] p-2">
                    <p class="text-[var(--color-ink-muted)]">Saved key: <span class="font-mono">{link.host_key_fingerprint ?? 'none'}</span></p>
                    <p class="text-[var(--color-ink)]">Server key now: <span class="font-mono">{scanned.fingerprint}</span></p>
                    {#if scanned.fingerprint === link.host_key_fingerprint}
                        <p class="text-[var(--color-success)]">The server key has not changed.</p>
                    {:else}
                        <p class="text-amber-600 dark:text-amber-400">Compare it with the fingerprint your Git server publishes before you save it.</p>
                    {/if}
                    <div class="flex gap-2">
                        <button type="button" onclick={saveServerKey} disabled={busy} class="rounded-md bg-[var(--color-accent)] px-3 py-1 font-semibold text-white hover:opacity-90 disabled:opacity-60">Save</button>
                        <button type="button" onclick={() => (scanned = null)} class="rounded-md border border-[var(--color-line)] px-3 py-1 font-medium text-[var(--color-ink)] hover:bg-[var(--color-surface-sunken)]">Cancel</button>
                    </div>
                </div>
            {:else if link.can_manage}
                <button type="button" onclick={checkServerKey} disabled={busy || scanning} class="self-start text-xs font-semibold text-[var(--color-accent)] hover:underline disabled:opacity-60">{scanning ? 'Checking...' : 'Check server key again'}</button>
            {/if}
        </div>
    {:else}
    <label class="flex flex-col gap-1.5 text-xs">
        <span class="font-medium text-[var(--color-ink-muted)]">Access token</span>
        <input bind:value={token} type="password" autocomplete="off" placeholder={link.account_username ? 'Enter a token to use instead of the saved account' : link.has_token ? 'Saved. Enter a new token to replace it.' : 'No token saved'} class={fieldClass} />
        {#if link.account_username}
            <span class="flex items-center gap-1 text-[var(--color-ink-muted)]"><Icon icon="mdi:account-check-outline" class="text-sm" /> Uses the saved account {link.account_username}.</span>
        {:else if savedAccount}
            <button type="button" onclick={() => save({ use_account: true })} disabled={busy} class="self-start text-xs font-semibold text-[var(--color-accent)] hover:underline disabled:opacity-60">Use my saved account {savedAccount.username} instead</button>
        {/if}
    </label>
    {/if}
    {#if link.provider === 'generic'}
        <label class="flex flex-col gap-1.5 text-xs">
            <span class="font-medium text-[var(--color-ink-muted)]">Username</span>
            <input bind:value={username} autocomplete="off" placeholder="git" class={fieldClass} />
        </label>
    {/if}
    <label class="flex flex-col gap-1.5 text-xs">
        <span class="font-medium text-[var(--color-ink-muted)]">Exclude paths</span>
        <textarea bind:value={excludedText} rows="3" placeholder={'data/\n*.csv'} class="{fieldClass} font-mono"></textarea>
    </label>

    {#if message}
        <p class="text-xs {message.kind === 'success' ? 'text-[var(--color-success)]' : 'text-[var(--color-danger)]'}">{message.text}</p>
    {/if}

    <div class="flex items-center justify-between gap-2">
        <div class="flex gap-2">
            <button onclick={() => (confirmUnlink = true)} disabled={busy} class="flex items-center gap-1.5 rounded-md px-3 py-1.5 text-xs font-medium text-[var(--color-danger)] hover:bg-[var(--color-danger)]/10 disabled:opacity-60">
                <Icon icon="mdi:link-variant-off" class="text-base" /> Unlink
            </button>
            {#if link.has_token && link.provider !== 'ssh'}
                <button onclick={() => save({ token: '' })} disabled={busy} class="rounded-md px-3 py-1.5 text-xs font-medium text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] disabled:opacity-60">{link.account_username ? 'Stop using account' : 'Remove token'}</button>
            {/if}
        </div>
        <button onclick={saveSettings} disabled={busy} class="flex items-center gap-1.5 rounded-md bg-[var(--color-accent)] px-3 py-1.5 text-xs font-semibold text-white hover:opacity-90 disabled:opacity-60">
            <Icon icon={busy ? 'mdi:loading' : 'mdi:content-save-outline'} class="text-base {busy ? 'animate-spin' : ''}" /> Save
        </button>
    </div>
</div>

{#if confirmUnlink}
    <ConfirmModal
        title="Unlink repository"
        message="Stop syncing this project with Git? The project files stay as they are, and nothing changes in the repository."
        confirmLabel="Unlink"
        tone="accent"
        onconfirm={unlink}
        onclose={() => (confirmUnlink = false)}
    />
{/if}
