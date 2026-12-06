<script lang="ts">
    import SettingsHeader from '#lib/components/settings/SettingsHeader.svelte';
    import FontLibrary from '#lib/components/fonts/FontLibrary.svelte';
    import { PERSONAL_LIBRARY } from '#lib/ts/integrations/font-library';
</script>

<SettingsHeader
    title="Fonts"
    description="Fonts you add here work in all your Typst and LaTeX documents and projects, for everyone who opens them. Fonts added by the server and your teams are also available."
    icon="mdi:format-font"
/>

<FontLibrary library={PERSONAL_LIBRARY} emptyText="You have not added any fonts yet. Upload font files or a ZIP, or add a family from Google Fonts." />
