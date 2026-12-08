<script lang="ts">
	import '../app.css';
	import '#lib/ts/ui/icons';
	import { fetchUser, userStore } from '#lib/ts/account/auth';
	import { installWorkspaceHeader } from '#lib/ts/account/workspace';
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { themeStore, darkModeStore } from '#lib/ts/store';
	import { resolveEditorColors } from '#lib/ts/themes/colors';
	import { customThemesStore, loadCustomThemes, findCustomTheme, isCustomThemeKey } from '#lib/ts/themes/custom';
	import { applyCustomThemeStyles } from '#lib/ts/themes/styles';
	import { brandingStore, loadBranding, faviconUrl, applyAccentColor } from '#lib/ts/themes/branding';
	import BrandingCredit from '#lib/components/BrandingCredit.svelte';
	import ShortcutsDialog from '#lib/components/ShortcutsDialog.svelte';
	import Toasts from '#lib/components/Toasts.svelte';
	import { reportPageLoad } from '#lib/ts/site/page-load';
	import { retainPreviewCacheFor } from '#lib/ts/preview/cache';

	let { children } = $props();
	let loaded = $state(false);

	const routesWithoutCredit = ['/doc/[id]', '/project/[id]', '/preview', '/present', '/slides/[slug]', '/slides/[slug]/speaker'];
	let showCredit = $derived($brandingStore.customized && !routesWithoutCredit.includes(page.route.id ?? ''));

	onMount(async () => {
		installWorkspaceHeader();
		loadBranding();
		const setupRes = await fetch('/api/setup');
		if (setupRes.ok) {
			const { needs_setup } = await setupRes.json();
			if (needs_setup) {
				if (page.url.pathname !== '/setup') {
					await goto('/setup');
				}
				loaded = true;
				return;
			}
		}
		await fetchUser();
		loaded = true;
		if ($userStore) reportPageLoad();
	});

	let currentColors = $derived.by(() => {
		$customThemesStore;
		return resolveEditorColors($themeStore, $darkModeStore);
	});

	let themesReady = $state(false);
	let themesLoadedFor: string | null | undefined = undefined;

	$effect(() => {
		const viewerId = $userStore?.id ?? null;
		if (!loaded || viewerId === themesLoadedFor) return;
		themesLoadedFor = viewerId;
		loadCustomThemes().then((succeeded) => {
			if (succeeded) themesReady = true;
		});
	});

	$effect(() => {
		const viewerId = $userStore?.id ?? null;
		if (loaded) retainPreviewCacheFor(viewerId);
	});

	$effect(() => applyCustomThemeStyles($customThemesStore));

	$effect(() => {
		if (themesReady && isCustomThemeKey($themeStore) && !findCustomTheme($customThemesStore, $themeStore)) {
			$themeStore = 'Cerberus';
		}
	});

	$effect(() => applyAccentColor($brandingStore.accent_color));
</script>

<svelte:head>
	<title>{$brandingStore.site_name}</title>
	<link rel="icon" href={faviconUrl($brandingStore)} />
	<meta name="description" content={`${$brandingStore.site_name} - ${$brandingStore.tagline}`} />
	<meta name="theme-color" content={currentColors.background} />
	<meta property="og:title" content={$brandingStore.site_name} />
	<meta property="og:description" content={$brandingStore.tagline} />
	<meta property="og:type" content="website" />
</svelte:head>

{#if loaded}
	<div
		class="min-h-screen w-full flex flex-col bg-[var(--color-surface-muted)] text-[var(--color-ink)] font-sans transition-colors duration-200"
	>
		{@render children()}
	</div>
	{#if showCredit}
		<BrandingCredit />
	{/if}
	<ShortcutsDialog />
	<Toasts />
{:else}
	<div class="min-h-screen w-full flex items-center justify-center bg-[var(--color-surface-muted)]">
		<div class="text-[var(--color-ink-muted)] font-medium animate-pulse">Loading {$brandingStore.site_name}...</div>
	</div>
{/if}
