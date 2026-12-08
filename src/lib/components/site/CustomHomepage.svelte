<script lang="ts">
	import { homepageBody, TYPSERIF_HOMEPAGE_CSS } from '#lib/ts/site/homepage-styles';
	import { darkModeStore } from '#lib/ts/store';

	let { html }: { html: string } = $props();

	let host: HTMLDivElement;
	let shadow: ShadowRoot | null = null;

	$effect(() => {
		shadow ??= host.attachShadow({ mode: 'open' });
		shadow.innerHTML = `<style>${TYPSERIF_HOMEPAGE_CSS}</style>${homepageBody(html, $darkModeStore)}`;
	});
</script>

<div bind:this={host} class="custom-homepage min-h-screen"></div>
