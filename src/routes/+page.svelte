<script lang="ts">
    import { brandingStore } from '#lib/ts/themes/branding';
    import { onMount } from 'svelte';
    import { goto } from '$app/navigation';
    import { userStore } from '#lib/ts/account/auth';
    import CustomHomepage from '#lib/components/site/CustomHomepage.svelte';
    import { buildHomepage, fetchHomepage } from '#lib/ts/site/homepage';

    let homepage = $state<string | null>(null);

    function redirect() {
        goto($userStore ? '/drive' : '/login');
    }

    onMount(async () => {
        const view = await fetchHomepage().catch(() => null);
        const showHomepage = view?.enabled && view.html.trim() && (!$userStore || view.signed_in === 'homepage');
        if (!view || !showHomepage) return redirect();
        const built = buildHomepage(view.html, view.data);
        if (built.error) return redirect();
        homepage = built.html;
    });
</script>

<svelte:head>
	<title>{$brandingStore.site_name}</title>
	<meta name="description" content={$brandingStore.tagline || 'Collaborative Typst Editor.'} />
</svelte:head>

{#if homepage !== null}
    <CustomHomepage html={homepage} />
{:else}
    <div class="h-full flex items-center justify-center text-[var(--color-ink-muted)]">
        Loading...
    </div>
{/if}
