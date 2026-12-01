<script lang="ts">
  // A protected PDF (#183) whose password Rupert doesn't know: asks for it,
  // in Details and in the inbox. Rupert keeps it in the system's keychain
  // and tries it on other protected PDFs too.
  import { api } from "#lib/api.ts";
  import Icon from "#lib/Icon.svelte";
  import { m } from "#lib/i18n/index.ts";

  let {
    sourceId,
    relPath,
    known = "",
    onunlocked,
  }: {
    sourceId: string;
    relPath: string;
    /** Details Rupert has anyway (kept beside it earlier), in words. */
    known?: string;
    onunlocked?: () => void;
  } = $props();

  let password = $state("");
  let shown = $state(false);
  let working = $state(false);
  let error = $state<string | null>(null);

  // Another document: start over.
  $effect(() => {
    void sourceId;
    void relPath;
    password = "";
    shown = false;
    error = null;
  });

  async function unlock(e: SubmitEvent) {
    e.preventDefault();
    if (!password || working) return;
    working = true;
    error = null;
    try {
      await api.unlockDocument(sourceId, relPath, password);
      password = "";
      onunlocked?.();
    } catch (e) {
      error = String(e);
    } finally {
      working = false;
    }
  }
</script>

<form class="unlock" onsubmit={unlock}>
  <p class="head"><Icon name="lock" size={15} /> <strong>{m.protectedPdf.title}</strong></p>
  <p class="muted">{m.protectedPdf.explain}</p>
  {#if known}<p class="muted">{m.details.alreadyKnown} {known}</p>{/if}
  <label class="field">
    <span>{m.protectedPdf.password}</span>
    <input
      type={shown ? "text" : "password"}
      bind:value={password}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
      disabled={working}
    />
  </label>
  <label class="show"><input type="checkbox" bind:checked={shown} /> {m.protectedPdf.show}</label>
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div>
    <button type="submit" class="primary" disabled={!password || working}>
      {working ? m.protectedPdf.unlocking : m.protectedPdf.unlock}
    </button>
  </div>
  <p class="muted small">{m.protectedPdf.kept}</p>
</form>

<style>
  .unlock {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--panel);
  }
  p {
    margin: 0;
    line-height: 1.4;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .muted {
    color: var(--muted);
  }
  .small {
    font-size: 11px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 3px;
  }
  .field > span {
    font-size: 11px;
    color: var(--muted);
  }
  .field input {
    font: inherit;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 5px 7px;
  }
  .show {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
  }
  .error {
    color: var(--danger, #c0392b);
    font-size: 12px;
  }
  button.primary {
    font: inherit;
    font-weight: 600;
    color: #fff;
    background: var(--accent);
    border: 1px solid var(--accent);
    border-radius: 6px;
    padding: 4px 12px;
  }
  button:disabled {
    opacity: 0.5;
  }
</style>
