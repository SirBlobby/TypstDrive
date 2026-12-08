<script lang="ts">
    import { onMount } from 'svelte';
    import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
    import SettingsCard from '#lib/components/settings/SettingsCard.svelte';
    import { formatTimestamp } from '#lib/ts/drive/item-info';
    import { inputClass, secondaryButtonClass } from '#lib/ts/ui/settings';

    interface AppPassword {
        id: string;
        name: string;
        created_at: string;
        last_used_at: string | null;
    }

    let passwords = $state<AppPassword[]>([]);
    let newName = $state('');
    let created = $state<string | null>(null);
    let errorMessage = $state('');

    let davAddress = $derived(typeof window === 'undefined' ? '/dav/' : `${window.location.origin}/dav/`);

    async function reload() {
        const res = await fetch('/api/app-passwords').catch(() => null);
        passwords = res?.ok ? await res.json() : [];
    }

    onMount(reload);

    async function create(event: SubmitEvent) {
        event.preventDefault();
        errorMessage = '';
        const res = await fetch('/api/app-passwords', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ name: newName.trim() })
        });
        if (!res.ok) {
            errorMessage = (await res.text()) || 'Could not make an app password';
            return;
        }
        created = (await res.json()).password;
        newName = '';
        await reload();
    }

    async function revoke(id: string) {
        await fetch(`/api/app-passwords/${encodeURIComponent(id)}`, { method: 'DELETE' });
        await reload();
    }
</script>

<SettingsCard title="App passwords" description={`For programs that cannot use your normal sign-in, such as a WebDAV drive. Connect to ${davAddress} with your email and an app password.`}>
    <div class="space-y-3 px-5 py-4">
        <form onsubmit={create} class="flex gap-2">
            <input bind:value={newName} required maxlength="60" placeholder="Name, such as Laptop Finder" aria-label="App password name" class="{inputClass} flex-1" />
            <button type="submit" class={secondaryButtonClass}><Icon icon="mdi:plus" class="text-base" /> Create</button>
        </form>
        {#if errorMessage}<p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>{/if}
        {#if created}
            <div class="rounded-md border border-[var(--color-accent)] bg-[var(--color-accent-soft)] p-3 text-sm">
                <p class="mb-1 font-medium text-[var(--color-ink)]">Copy this password now. It is not shown again.</p>
                <code class="select-all break-all text-[var(--color-ink)]">{created}</code>
            </div>
        {/if}
        <ul class="divide-y divide-[var(--color-line)]">
            {#each passwords as password (password.id)}
                <li class="flex items-center gap-3 py-2 text-sm">
                    <span class="min-w-0 flex-1">
                        <span class="block truncate text-[var(--color-ink)]">{password.name}</span>
                        <span class="block text-xs text-[var(--color-ink-muted)]">Made {formatTimestamp(password.created_at)} · {password.last_used_at ? `last used ${formatTimestamp(password.last_used_at)}` : 'not used yet'}</span>
                    </span>
                    <button onclick={() => revoke(password.id)} class="rounded px-2 py-1 text-xs text-[var(--color-danger)] hover:bg-[var(--color-danger)]/10">Revoke</button>
                </li>
            {/each}
        </ul>
    </div>
</SettingsCard>
