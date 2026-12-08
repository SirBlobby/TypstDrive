<script lang="ts">
    import { brandingStore, logoUrl, type LogoVariant } from '#lib/ts/themes/branding';
    import { darkModeStore } from '#lib/ts/store';

    let { boxClass, imageClass, variant }: { boxClass: string; imageClass: string; variant?: LogoVariant } = $props();

    let shownVariant = $derived<LogoVariant>(variant ?? ($darkModeStore ? 'dark' : 'light'));
    let showBackground = $derived($brandingStore.logo_background);
</script>

<span class="inline-flex shrink-0 items-center justify-center overflow-hidden {boxClass} {showBackground ? 'bg-[var(--color-accent)]' : ''}">
    <img src={logoUrl($brandingStore, shownVariant)} alt={$brandingStore.site_name} class="object-contain {showBackground ? imageClass : 'h-full w-full'}" />
</span>
