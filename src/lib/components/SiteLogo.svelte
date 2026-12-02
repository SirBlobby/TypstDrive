<script lang="ts">
    import { brandingStore, logoUrl } from '#lib/ts/themes/branding';

    let { boxClass, imageClass }: { boxClass: string; imageClass: string } = $props();

    let hasCustomLogo = $derived($brandingStore.logo_updated_at !== null);
</script>

<span class="inline-flex shrink-0 items-center justify-center overflow-hidden {boxClass} {hasCustomLogo ? 'bg-[var(--color-accent)]' : ''}">
    <img src={logoUrl($brandingStore)} alt={$brandingStore.site_name} class="object-contain {hasCustomLogo ? imageClass : 'h-full w-full'}" />
</span>
