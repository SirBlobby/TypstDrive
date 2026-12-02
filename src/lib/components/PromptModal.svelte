<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import Modal from "./Modal.svelte";
  import { modalCancelClass, modalConfirmClass } from "#lib/ts/ui/modal";

  interface Props {
    title: string;
    label: string;
    icon?: string;
    value?: string;
    placeholder?: string;
    confirmLabel?: string;
    danger?: boolean;
    suffix?: string;
    selectFileName?: boolean;
    onsubmit: (value: string) => void;
    onclose: () => void;
    children?: Snippet;
  }

  let {
    title,
    label,
    icon = "ph:pencil-simple",
    value = "",
    placeholder = "",
    confirmLabel = "Create",
    danger = false,
    suffix = "",
    selectFileName = false,
    onsubmit,
    onclose,
    children,
  }: Props = $props();

  let text = $state(
    untrack(() =>
      suffix && value.endsWith(suffix) ? value.slice(0, -suffix.length) : value,
    ),
  );

  let form: HTMLFormElement | undefined = $state();

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!text.trim()) return;
    onsubmit(text.trim());
  }

  function fileNameRange(value: string): [number, number] {
    const start = value.lastIndexOf("/") + 1;
    const dot = value.lastIndexOf(".");
    return [start, dot > start ? dot : value.length];
  }

  // The autofocus attribute only takes effect when nothing else has focus, and the button that opened the dialog still does.
  function focusInput(input: HTMLInputElement) {
    requestAnimationFrame(() => {
      input.focus();
      if (selectFileName) input.setSelectionRange(...fileNameRange(input.value));
      else input.select();
    });
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      form?.requestSubmit();
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.stopPropagation();
      onclose();
    }
  }
</script>

<Modal {title} {icon} tone={danger ? "danger" : "accent"} {onclose}>
  <form id="prompt-form" bind:this={form} onsubmit={submit}>
    <label class="flex flex-col gap-1.5 text-sm">
      <span class="font-medium text-[var(--color-ink)]">{label}</span>
      <div
        class="flex items-center rounded-md border border-[var(--color-line)] bg-[var(--color-surface)] transition-colors focus-within:border-[var(--color-accent)] focus-within:ring-2 focus-within:ring-[var(--color-accent-soft)]"
      >
        <input
          use:focusInput
          onkeydown={handleKeydown}
          class="min-w-0 flex-1 bg-transparent px-3 py-2 text-sm focus:outline-none"
          bind:value={text}
          {placeholder}
        />
        {#if suffix}
          <span class="pr-3 text-sm text-[var(--color-ink-muted)]">{suffix}</span>
        {/if}
      </div>
    </label>
    {#if children}
      <div class="mt-4">
        {@render children()}
      </div>
    {/if}
  </form>

  {#snippet footer()}
    <button type="button" class={modalCancelClass} onclick={onclose}>Cancel</button>
    <button type="submit" form="prompt-form" class={modalConfirmClass(danger ? "danger" : "accent")}>{confirmLabel}</button>
  {/snippet}
</Modal>
