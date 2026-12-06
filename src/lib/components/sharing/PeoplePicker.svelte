<script lang="ts">
	import { fetchPeopleSuggestions, initials, type Person } from '#lib/ts/sharing/people';

	let {
		value = $bindable(''),
		exclude = [],
		placeholder = 'Name or email',
		label = 'Name or email',
		disabled = false,
		inputClass = ''
	}: {
		value?: string;
		exclude?: string[];
		placeholder?: string;
		label?: string;
		disabled?: boolean;
		inputClass?: string;
	} = $props();

	const SEARCH_DELAY_MS = 150;
	const listId = `people-${Math.random().toString(36).slice(2)}`;

	let suggestions = $state<Person[]>([]);
	let open = $state(false);
	let highlighted = $state(-1);
	let input: HTMLInputElement | undefined = $state();

	let excluded = $derived(new Set(exclude.map((email) => email.toLowerCase())));
	let shown = $derived(suggestions.filter((person) => !excluded.has(person.email.toLowerCase())));

	$effect(() => {
		const query = value.trim();
		if (!open) return;
		const timer = setTimeout(async () => {
			suggestions = await fetchPeopleSuggestions(query).catch(() => []);
			highlighted = query ? 0 : -1;
		}, SEARCH_DELAY_MS);
		return () => clearTimeout(timer);
	});

	function choose(person: Person) {
		value = person.email;
		open = false;
		highlighted = -1;
		input?.focus();
	}

	function handleKey(event: KeyboardEvent) {
		if (!open || !shown.length) {
			if (event.key === 'ArrowDown') open = true;
			return;
		}
		if (event.key === 'ArrowDown') {
			event.preventDefault();
			highlighted = (highlighted + 1) % shown.length;
		} else if (event.key === 'ArrowUp') {
			event.preventDefault();
			highlighted = highlighted <= 0 ? shown.length - 1 : highlighted - 1;
		} else if (event.key === 'Enter' && highlighted >= 0 && highlighted < shown.length) {
			event.preventDefault();
			choose(shown[highlighted]);
		} else if (event.key === 'Escape') {
			event.preventDefault();
			event.stopPropagation();
			open = false;
		}
	}
</script>

<div class="relative min-w-0 flex-1">
	<input
		bind:this={input}
		bind:value
		type="text"
		inputmode="email"
		autocomplete="off"
		spellcheck="false"
		required
		{placeholder}
		{disabled}
		aria-label={label}
		role="combobox"
		aria-expanded={open && shown.length > 0}
		aria-controls={listId}
		aria-autocomplete="list"
		aria-activedescendant={highlighted >= 0 ? `${listId}-${highlighted}` : undefined}
		onfocus={() => (open = true)}
		oninput={() => (open = true)}
		onblur={() => setTimeout(() => (open = false), 120)}
		onkeydown={handleKey}
		class="w-full {inputClass}"
	/>
	{#if open && shown.length}
		<ul id={listId} role="listbox" aria-label="Suggested people" class="absolute left-0 right-0 top-full z-50 mt-2 max-h-72 overflow-y-auto rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] py-1 shadow-lg">
			{#if !value.trim()}
				<li role="presentation" class="px-3 pb-1 pt-1.5 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">People you work with</li>
			{/if}
			{#each shown as person, index (person.id)}
				<li
					id="{listId}-{index}"
					role="option"
					aria-selected={index === highlighted}
					onmousedown={(event) => { event.preventDefault(); choose(person); }}
					onmouseenter={() => (highlighted = index)}
					class="flex cursor-pointer items-center gap-2.5 px-3 py-1.5 {index === highlighted ? 'bg-[var(--color-surface-sunken)]' : ''}"
				>
					<span class="flex h-7 w-7 flex-shrink-0 items-center justify-center rounded-full bg-[var(--color-accent-soft)] text-[11px] font-semibold text-[var(--color-accent)]">{initials(person.username)}</span>
					<span class="min-w-0 flex-1">
						<span class="block truncate text-sm text-[var(--color-ink)]">{person.username}</span>
						<span class="block truncate text-xs text-[var(--color-ink-muted)]">{person.email}</span>
					</span>
					{#if !person.known}
						<span class="flex-shrink-0 text-[11px] text-[var(--color-ink-muted)]">New</span>
					{/if}
				</li>
			{/each}
		</ul>
	{/if}
</div>
