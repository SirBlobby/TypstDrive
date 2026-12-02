<script lang="ts">
	import { modalCancelClass, modalPrimaryClass } from '#lib/ts/ui/modal';
	import { onMount } from 'svelte';
	import Icon from '@iconify/svelte/dist/OfflineIcon.svelte';
	import Modal from './Modal.svelte';
	import { fetchUserPackagePolicy, type PackageVisibility, type UserPackagePolicy } from '#lib/ts/integrations/packages';
	import { formatBytes } from '#lib/ts/ui/settings';

	let {
		projectId,
		onClose
	}: {
		projectId: string;
		onClose: () => void;
	} = $props();

	let version = $state('');
	let visibility = $state<PackageVisibility>('public');
	let publishing = $state(false);
	let error = $state('');
	let success = $state('');
	let policy = $state<UserPackagePolicy | null>(null);
	let publisherId = $state('');

	let handle = $derived(policy?.publishers.find((publisher) => publisher.account_id === publisherId)?.handle ?? policy?.handle ?? 'username');

	let blockedReason = $derived.by(() => {
		if (!policy || policy.can_publish) return '';
		return policy.publishing_enabled
			? 'Only administrators can publish packages on this instance.'
			: 'Package publishing is disabled on this instance.';
	});
	let limitsLabel = $derived.by(() => {
		if (!policy) return '';
		const limits = [];
		if (policy.max_package_size_bytes > 0) limits.push(`up to ${formatBytes(policy.max_package_size_bytes)}`);
		if (policy.max_versions_per_package > 0) limits.push(`at most ${policy.max_versions_per_package} versions per package`);
		return limits.length > 0 ? `Limits: ${limits.join(', ')}.` : '';
	});

	onMount(async () => {
		policy = await fetchUserPackagePolicy(projectId);
		publisherId = policy?.publisher_id ?? '';
		if (policy?.can_publish_private && policy.default_visibility === 'private') visibility = 'private';
	});

	async function publish() {
		publishing = true;
		error = '';
		success = '';
		try {
			const res = await fetch('/api/packages/publish', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({
					project_id: projectId,
					version: version.trim() || undefined,
					visibility,
					publisher_id: publisherId || undefined
				})
			});
			if (!res.ok) {
				error = await res.text();
			} else {
				const pkg = await res.json();
				success = `Published @${pkg.namespace}/${pkg.name}:${pkg.latest_version}`;
			}
		} catch (e) {
			error = 'Network error while publishing.';
		}
		publishing = false;
	}
</script>

<Modal title="Publish as package" icon="ph:package" onclose={onClose}>
	<p class="text-sm text-[var(--color-ink-muted)] mb-4">
		Snapshots this project's files into an immutable package version, importable as
		<code class="font-mono text-xs bg-[var(--color-surface-sunken)] px-1.5 py-0.5 rounded">@{handle}/&lt;name&gt;:&lt;version&gt;</code>.
		The name, version and entrypoint come from your <code class="font-mono text-xs bg-[var(--color-surface-sunken)] px-1.5 py-0.5 rounded">typst.toml</code>.
	</p>

	{#if policy && policy.publishers.length > 1}
		<label class="block text-xs font-medium text-[var(--color-ink-muted)] mb-1" for="pkg-publisher">Publish under</label>
		<select
			id="pkg-publisher"
			bind:value={publisherId}
			class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm mb-1 focus:border-[var(--color-accent)] focus:outline-none"
		>
			{#each policy.publishers as publisher (publisher.account_id)}
				<option value={publisher.account_id}>@{publisher.handle} ({publisher.is_team ? `team ${publisher.name}` : 'you'})</option>
			{/each}
		</select>
		<p class="text-xs text-[var(--color-ink-muted)] mb-3">
			A package under a team's name space belongs to the team, so its members can publish new versions.
		</p>
	{/if}

	<label class="block text-xs font-medium text-[var(--color-ink-muted)] mb-1" for="pkg-version">Version override (optional)</label>
	<input
		id="pkg-version"
		bind:value={version}
		placeholder="e.g. 0.1.0 (defaults to typst.toml)"
		class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm mb-2 focus:border-[var(--color-accent)] focus:outline-none"
	/>

	<label class="block text-xs font-medium text-[var(--color-ink-muted)] mb-1 mt-3" for="pkg-visibility">Who can use it</label>
	<select
		id="pkg-visibility"
		bind:value={visibility}
		disabled={!policy?.can_publish_private}
		class="w-full rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] px-3 py-2 text-sm focus:border-[var(--color-accent)] focus:outline-none disabled:opacity-60"
	>
		<option value="public">Public: everyone on this instance</option>
		<option value="private">Private: only you or the project's team, until you share it</option>
	</select>
	<p class="text-xs text-[var(--color-ink-muted)] mt-1">
		Applies when the package is first published. Share a private package with people or team spaces from the Packages page.
	</p>

	{#if limitsLabel}
		<p class="text-xs text-[var(--color-ink-muted)] mt-1">{limitsLabel}</p>
	{/if}

	{#if blockedReason}
		<div class="text-sm text-[var(--color-danger)] mt-2">{blockedReason}</div>
	{/if}
	{#if error}
		<div class="text-sm text-[var(--color-danger)] mt-2 break-words">{error}</div>
	{/if}
	{#if success}
		<div class="text-sm text-[var(--color-success)] mt-2">{success}</div>
	{/if}

	{#snippet footer()}
		<button onclick={onClose} class={modalCancelClass}>Close</button>
		<button onclick={publish} disabled={publishing || Boolean(blockedReason)} class={modalPrimaryClass}>
			{#if publishing}<Icon icon="mdi:loading" class="animate-spin" />{/if}
			Publish
		</button>
	{/snippet}
</Modal>
