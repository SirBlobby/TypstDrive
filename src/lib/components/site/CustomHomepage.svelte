<script lang="ts">
	import { TYPSERIF_HOMEPAGE_CSS } from '#lib/ts/site/homepage-styles';

	let { html }: { html: string } = $props();

	let host: HTMLDivElement;
	let shadow: ShadowRoot | null = null;

	$effect(() => {
		shadow ??= host.attachShadow({ mode: 'open' });
		shadow.innerHTML = `<style>${TYPSERIF_HOMEPAGE_CSS}</style>${html}`;
	});
</script>

<div bind:this={host} class="custom-homepage min-h-screen"></div>
