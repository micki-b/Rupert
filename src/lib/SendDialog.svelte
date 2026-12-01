<script lang="ts">
  // How documents with a protected PDF among them are sent (#183): with a
  // password for this one time, or unprotected. Also "Share with a
  // Password…" for any PDF. The password is shown until this is closed;
  // Rupert doesn't keep it.
  import { api, atElement, type ShareAt } from "#lib/api.ts";
  import { m } from "#lib/i18n/index.ts";
  import ProtectFields, { type Protection } from "#lib/ProtectFields.svelte";
  import { sendAsk } from "#lib/send.svelte.ts";

  let { os }: { os: string | undefined } = $props();

  const ask = $derived(sendAsk.value!);
  // svelte-ignore state_referenced_locally
  let choice = $state<Protection>(sendAsk.value!.only || sendAsk.value!.info.library ? "password" : "asIs");
  let password = $state("");
  let working = $state(false);
  let sent = $state(false);
  let error = $state<string | null>(null);

  async function send(how: "share" | "email", at: ShareAt) {
    working = true;
    error = null;
    const protect = choice === "password" ? { password } : choice === "unprotected" ? ("unprotected" as const) : null;
    const docs = $state.snapshot(ask.docs);
    try {
      await (how === "share" ? api.shareDocuments(docs, at, protect) : api.emailDocuments(docs, protect));
      if (choice === "password") sent = true;
      else sendAsk.close();
    } catch (e) {
      error = String(e);
    } finally {
      working = false;
    }
  }

  let copied = $state(false);
  async function copy() {
    await navigator.clipboard.writeText(password).catch(() => {});
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !working && sendAsk.close()} />

<div class="backdrop" role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="send-title">
    <h1 id="send-title">{ask.only ? m.sending.withPasswordTitle(ask.docs.length) : m.sending.title(ask.docs.length)}</h1>
    {#if sent}
      <p>{m.sending.tellPassword}</p>
      <p class="shown">{password}</p>
      <p class="small muted">{m.sending.notKept}</p>
      <div class="footer">
        <button onclick={copy}>{copied ? m.encrypt.copied : m.encrypt.copy}</button>
        <span class="grow"></span>
        <button class="primary" onclick={() => sendAsk.close()}>{m.encrypt.close}</button>
      </div>
    {:else}
      {#if !ask.only}<p>{m.sending.intro(ask.info.protected, ask.docs.length)}</p>{/if}
      <ProtectFields info={ask.info} bind:choice bind:password only={ask.only} />
      {#if error}<p class="small error" role="alert">{error}</p>{/if}
      <div class="footer">
        <span class="grow"></span>
        <button onclick={() => sendAsk.close()} disabled={working}>{m.common.cancel}</button>
        {#if ask.how !== "share"}
          <button
            class:primary={ask.how === "email" || os === "linux"}
            onclick={(ev) => send("email", atElement(ev.currentTarget))}
            disabled={working || (choice === "password" && !password.trim())}>{m.share.email}</button
          >
        {/if}
        {#if ask.how !== "email" && os !== "linux"}
          <button
            class="primary"
            onclick={(ev) => send("share", atElement(ev.currentTarget))}
            disabled={working || (choice === "password" && !password.trim())}>{m.share.share}</button
          >
        {/if}
      </div>
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.3);
    display: grid;
    place-items: center;
    z-index: 40;
  }
  .dialog {
    width: min(460px, calc(100vw - 32px));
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
  .shown {
    padding: 10px 12px;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--panel);
    font-weight: 600;
    user-select: text;
    overflow-wrap: anywhere;
  }
  .small {
    font-size: 12px;
  }
  .muted {
    color: var(--muted);
  }
  .error {
    color: var(--danger, #c0392b);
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
