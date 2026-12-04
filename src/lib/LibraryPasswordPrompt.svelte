<script lang="ts">
  // A PDF is filed, moved or copied into a folder kept encrypted (#183) on a
  // computer without the library's password: the six words from the
  // recovery sheet, so this computer has it too. Then it's tried again.
  import { api } from "#lib/api.ts";
  import { m } from "#lib/i18n/index.ts";

  let { ondone }: { ondone: (kept: boolean) => void } = $props();

  let typed = $state("");
  let error = $state<string | null>(null);
  let busy = $state(false);

  async function keep() {
    busy = true;
    error = null;
    try {
      await api.libraryPasswordKeep(typed);
      ondone(true);
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !busy && ondone(false)} />

<div class="backdrop" role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="library-title">
    <h1 id="library-title">{m.keptEncrypted.askTitle}</h1>
    <p>{m.keptEncrypted.askIntro}</p>
    <!-- svelte-ignore a11y_autofocus -->
    <textarea
      bind:value={typed}
      rows="3"
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
      autofocus
      aria-label={m.encrypt.words}
    ></textarea>
    {#if error}<p class="small error" role="alert">{error}</p>{/if}
    <div class="footer">
      <span class="grow"></span>
      <button onclick={() => ondone(false)} disabled={busy}>{m.common.cancel}</button>
      <button class="primary" onclick={keep} disabled={!typed.trim() || busy}>{m.encrypt.next}</button>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.3);
    display: grid;
    place-items: center;
    z-index: 45;
  }
  .dialog {
    width: min(440px, calc(100vw - 32px));
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 12px;
    box-shadow: 0 20px 60px rgb(0 0 0 / 0.3);
    padding: 18px 20px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  h1 {
    margin: 0;
    font-size: 15px;
  }
  p {
    margin: 0;
    line-height: 1.45;
  }
  .small {
    font-size: 12px;
  }
  .error {
    color: var(--danger, #c0392b);
  }
  textarea {
    font: inherit;
    font-size: 15px;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 6px 8px;
    resize: vertical;
  }
  .footer {
    display: flex;
    gap: 8px;
  }
  .grow {
    flex: 1;
  }
  button {
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    border-radius: 6px;
    padding: 4px 12px;
    font: inherit;
  }
  button.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: #fff;
    font-weight: 600;
  }
  button:disabled {
    opacity: 0.5;
  }
</style>
