<script lang="ts">
  // Asks for a protected PDF's password (#183), in the document sheet. The
  // sheet's Unlock button submits it too.
  import { onMount } from "svelte";
  import { m } from "#lib/i18n/index.ts";

  let {
    id,
    value = $bindable(""),
    library,
    disabled,
    onsubmit,
  }: {
    /** The form's id, for the button that submits it from outside. */
    id: string;
    value: string;
    /** Encrypted with the library password, as far as the phone knows. */
    library: boolean;
    disabled: boolean;
    onsubmit: () => void;
  } = $props();

  /** Android keeps passwords its own way (#183). */
  const tx = /Android/i.test(navigator.userAgent) ? m.phone.android : null;
  let shown = $state(false);
  let input: HTMLInputElement | undefined = $state();

  onMount(() => input?.focus());
</script>

<form
  {id}
  onsubmit={(e) => {
    e.preventDefault();
    if (value && !disabled) onsubmit();
  }}
>
  <label>
    <span>{library ? m.phone.libraryPassword : m.protectedPdf.password}</span>
    <input
      bind:this={input}
      bind:value
      type={shown ? "text" : "password"}
      autocomplete="off"
      autocapitalize="off"
      autocorrect="off"
      spellcheck="false"
      enterkeyhint="go"
      {disabled}
    />
  </label>
  <label class="show">
    <input type="checkbox" bind:checked={shown} />
    {m.protectedPdf.show}
  </label>
  <p>{library ? (tx?.libraryPasswordNote ?? m.phone.libraryPasswordNote) : (tx?.passwordNote ?? m.phone.passwordNote)}</p>
</form>

<style>
  form {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin: 0 0 16px;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  label > span,
  p {
    font-size: 13px;
    color: var(--muted);
  }
  p {
    margin: 0;
    line-height: 1.4;
  }
  label > input:not([type="checkbox"]) {
    /* 16px: the iPhone zooms into anything smaller. */
    font: inherit;
    font-size: 16px;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 10px;
    padding: 10px 12px;
  }
  label > input:not([type="checkbox"]):focus {
    outline: 1px solid var(--accent);
    border-color: var(--accent);
  }
  .show {
    flex-direction: row;
    align-items: center;
    gap: 8px;
    font-size: 15px;
  }
  .show input {
    accent-color: var(--accent);
    width: 18px;
    height: 18px;
    margin: 0;
  }
</style>
