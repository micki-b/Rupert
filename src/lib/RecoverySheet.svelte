<script lang="ts">
  // The library password's words (#183) on screen, with Print and Copy, and
  // the sheet that's printed: only on paper, it isn't saved anywhere.
  import { api } from "#lib/api.ts";
  import { m } from "#lib/i18n/index.ts";

  let { password }: { password: string } = $props();

  const words = $derived(password.split("-"));
  let copied = $state(false);
  let error = $state<string | null>(null);
  const today = new Date().toLocaleDateString(undefined, { dateStyle: "long" });

  // The page's title names the PDF when the sheet is saved from the print
  // dialog. Printing returns before the dialog closes (macOS), so the title
  // goes back only when the sheet does. Window titles are set separately.
  let titleBefore: string | null = null;
  $effect(() => () => {
    if (titleBefore !== null) document.title = titleBefore;
  });

  async function print() {
    error = null;
    titleBefore ??= document.title;
    document.title = m.encrypt.sheetTitle;
    try {
      await api.printRecoverySheet();
    } catch (e) {
      error = String(e);
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(password);
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch (e) {
      error = String(e);
    }
  }

  /** The sheet goes straight into the page's body, so that printing can
   * leave out everything else. */
  function toBody(node: HTMLElement) {
    document.body.appendChild(node);
    return { destroy: () => node.remove() };
  }
</script>

<ol class="words">
  {#each words as w, i (i)}<li><span class="n">{i + 1}</span>{w}</li>{/each}
</ol>
<div class="buttons">
  <button type="button" class="primary" onclick={print}>{m.common.ellipsis(m.encrypt.print)}</button>
  <button type="button" onclick={copy}>{copied ? m.encrypt.copied : m.encrypt.copy}</button>
</div>
{#if error}<p class="error" role="alert">{error}</p>{/if}

<div class="recovery-sheet" use:toBody aria-hidden="true">
  <h1>{m.encrypt.sheetTitle}</h1>
  <p>{m.encrypt.sheetIntro}</p>
  <ol>
    {#each words as w, i (i)}<li><span>{i + 1}.</span> {w}</li>{/each}
  </ol>
  <p>{m.encrypt.sheetTyped} <code>{password}</code></p>
  <p>{m.encrypt.sheetUse}</p>
  <p>{m.encrypt.sheetKeep}</p>
  <p class="made">{m.encrypt.sheetMade(today)}</p>
</div>

<style>
  .words {
    list-style: none;
    margin: 0;
    padding: 12px;
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--panel);
    font-size: 15px;
    font-weight: 600;
    user-select: text;
  }
  .words li {
    display: flex;
    align-items: baseline;
    gap: 6px;
  }
  .n {
    min-width: 1em;
    text-align: right;
    font-size: 11px;
    font-weight: 400;
    color: var(--muted);
  }
  .buttons {
    display: flex;
    gap: 8px;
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
  .error {
    margin: 0;
    font-size: 12px;
    color: var(--danger, #c0392b);
  }
  .recovery-sheet {
    display: none;
  }
  @media print {
    :global(body > *:not(.recovery-sheet)) {
      display: none !important;
    }
    :global(html),
    :global(body) {
      background: #fff !important;
      height: auto !important;
      overflow: visible !important;
    }
    .recovery-sheet {
      display: block !important;
      color: #000;
      font: 12pt/1.5 system-ui, sans-serif;
      padding: 12mm;
    }
    .recovery-sheet h1 {
      font-size: 20pt;
      margin: 0 0 6mm;
    }
    .recovery-sheet ol {
      list-style: none;
      margin: 8mm 0;
      padding: 0;
      columns: 2;
      font-size: 18pt;
      font-weight: 600;
    }
    .recovery-sheet li span {
      display: inline-block;
      min-width: 2em;
      font-weight: 400;
      color: #555;
    }
    .recovery-sheet code {
      font-size: 12pt;
    }
    .made {
      margin-top: 10mm;
      color: #555;
    }
  }
</style>
