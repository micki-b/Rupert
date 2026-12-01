<script lang="ts" module>
  /** How PDFs are sent or exported (#183). */
  export type Protection = "asIs" | "password" | "unprotected";
</script>

<script lang="ts">
  // How protected PDFs go along, and the password for this one time, when
  // sending (SendDialog) or exporting.
  import { onMount } from "svelte";
  import { api, type SendInfo } from "#lib/api.ts";
  import { m } from "#lib/i18n/index.ts";

  let {
    info,
    choice = $bindable(),
    password = $bindable(),
    only = false,
  }: {
    info: SendInfo;
    choice: Protection;
    password: string;
    /** Only the password: "Share with a Password…". */
    only?: boolean;
  } = $props();

  let copied = $state(false);

  onMount(() => {
    if (!password) fresh();
  });

  async function fresh() {
    password = await api.sendPasswordNew().catch(() => "");
  }

  async function copy() {
    await navigator.clipboard.writeText(password).catch(() => {});
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }
</script>

<div class="fields">
{#if !only}
  <fieldset>
    <legend>{m.sending.howLegend}</legend>
    {#if !info.library}
      <label><input type="radio" bind:group={choice} value="asIs" /> {info.protected ? m.sending.ownPassword : m.sending.asIs}</label>
    {/if}
    <label><input type="radio" bind:group={choice} value="password" /> {m.sending.withPassword}</label>
    {#if info.protected}
      <label><input type="radio" bind:group={choice} value="unprotected" /> {m.sending.unprotected}</label>
    {/if}
  </fieldset>
{/if}
{#if choice === "password"}
  <div class="row">
    <input
      class="password"
      bind:value={password}
      aria-label={m.protectedPdf.password}
      autocomplete="off"
      autocapitalize="off"
      spellcheck="false"
    />
    <button type="button" onclick={copy}>{copied ? m.encrypt.copied : m.encrypt.copy}</button>
    <button type="button" onclick={fresh} title={m.sending.anotherTip}>{m.sending.another}</button>
  </div>
  <p class="note">{m.sending.passwordNote}</p>
  {#if info.others}<p class="note warn">{m.sending.othersNote(info.others)}</p>{/if}
{:else if choice === "unprotected"}
  <p class="note warn">{m.sending.unprotectedNote}</p>
{/if}
{#if (info.locked || info.protected > info.library) && choice !== "asIs"}<p class="note">{m.sending.cantChange}</p>{/if}
</div>

<style>
  .fields {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  fieldset {
    border: 0;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  legend {
    font-size: 11px;
    color: var(--muted);
    padding: 0;
    margin-bottom: 4px;
  }
  label {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }
  .row {
    display: flex;
    gap: 8px;
  }
  .password {
    flex: 1;
    min-width: 0;
    font: inherit;
    font-weight: 600;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--border);
    border-radius: 6px;
    padding: 5px 8px;
  }
  button {
    border: 1px solid var(--border);
    background: var(--bg);
    color: var(--text);
    border-radius: 6px;
    padding: 4px 10px;
    font: inherit;
  }
  .note {
    margin: 0;
    font-size: 12px;
    line-height: 1.4;
    color: var(--muted);
  }
  .note.warn {
    color: var(--text);
    font-weight: 600;
  }
</style>
