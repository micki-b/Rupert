<script lang="ts">
  // Encrypt… and Remove Encryption… (#183) for one PDF or several, and
  // Keep Encrypted… and Stop Keeping Encrypted… for a folder. The first
  // time, the library's password is made (and written down) or typed from
  // another computer's recovery sheet.
  import { onMount } from "svelte";
  import { api, onEncryptProgress, type DocPlace, type FolderEncryption } from "#lib/api.ts";
  import { m } from "#lib/i18n/index.ts";
  import RecoverySheet from "#lib/RecoverySheet.svelte";

  let {
    docs: given = [],
    name,
    remove = false,
    folder = null,
    onclose,
  }: {
    docs?: DocPlace[];
    /** The document's name, when it's only one; the folder's. */
    name: string | null;
    remove?: boolean;
    /** Keep this folder encrypted, or with `stop` stop. */
    folder?: { sourceId: string; relPath: string; stop: boolean } | null;
    onclose: () => void;
  } = $props();

  /** The folder's documents, once looked at. */
  let plan = $state<FolderEncryption | null>(null);
  const docs = $derived(folder ? (plan?.pdfs ?? []) : given);

  type Stage = "loading" | "setup" | "new" | "existing" | "confirm" | "working" | "done";
  let stage = $state<Stage>("loading");
  let password = $state("");
  let writtenDown = $state(false);
  let typed = $state("");
  let error = $state<string | null>(null);
  let busy = $state(false);
  let progress = $state<{ done: number; total: number; name: string } | null>(null);
  let stopping = $state(false);
  let result = $state<{ done: number; failed: [string, string][]; stopped: boolean } | null>(null);

  onMount(() => {
    // svelte-ignore state_referenced_locally
    const f = folder;
    // svelte-ignore state_referenced_locally
    if (remove || f?.stop) stage = "confirm";
    else
      Promise.all([api.libraryPasswordSet(), f ? api.folderEncryption(f.sourceId, f.relPath) : null])
        .then(([set, p]) => {
          plan = p;
          stage = set || p?.inbox ? "confirm" : "setup";
        })
        .catch((e) => (error = String(e)));
    const off = onEncryptProgress((p) => (progress = p));
    return () => {
      off.then((f) => f());
    };
  });

  async function make() {
    error = null;
    try {
      password ||= await api.libraryPasswordNew();
      stage = "new";
    } catch (e) {
      error = String(e);
    }
  }

  async function keep(words: string) {
    busy = true;
    error = null;
    try {
      await api.libraryPasswordKeep(words);
      stage = "confirm";
    } catch (e) {
      error = String(e);
    } finally {
      busy = false;
    }
  }

  async function run() {
    stage = "working";
    error = null;
    try {
      if (folder) {
        await api.setFolderEncrypted(folder.sourceId, folder.relPath, !folder.stop);
        if (folder.stop) return onclose();
      }
      result = docs.length
        ? await api.encryptDocuments($state.snapshot(docs) as DocPlace[], remove)
        : { done: 0, failed: [], stopped: false };
      stage = "done";
    } catch (e) {
      error = String(e);
      stage = "confirm";
    } finally {
      stopping = false;
    }
  }

  function stop() {
    stopping = true;
    api.encryptStop();
  }

  const title = $derived(
    folder?.stop
      ? m.keptEncrypted.stopTitle(name ?? "")
      : folder && !(stage === "setup" || stage === "new" || stage === "existing")
        ? m.keptEncrypted.title(name ?? "")
        : remove
      ? name
        ? m.encrypt.removeOne(name)
        : m.encrypt.removeSeveral(docs.length)
      : stage === "setup" || stage === "new" || stage === "existing"
        ? m.encrypt.setupTitle
        : name
          ? m.encrypt.encryptOne(name)
          : m.encrypt.encryptSeveral(docs.length),
  );
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && stage !== "working" && !busy && onclose()} />

<div class="backdrop" role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="encrypt-title">
    <h1 id="encrypt-title">{title}</h1>

    {#if stage === "loading"}
      <p class="muted">{m.common.loading}</p>
    {:else if stage === "setup"}
      <p>{m.encrypt.setupIntro}</p>
      <button class="choice" onclick={make}>
        <strong>{m.encrypt.makeNew}</strong>
        <span class="muted">{m.encrypt.makeNewNote}</span>
      </button>
      <button class="choice" onclick={() => ((error = null), (stage = "existing"))}>
        <strong>{m.encrypt.haveOne}</strong>
        <span class="muted">{m.encrypt.haveOneNote}</span>
      </button>
    {:else if stage === "new"}
      <p>{m.encrypt.newIntro}</p>
      <RecoverySheet {password} />
      <p class="warn">{m.encrypt.lost}</p>
      <label class="check"><input type="checkbox" bind:checked={writtenDown} /> {m.encrypt.writtenDown}</label>
    {:else if stage === "existing"}
      <p>{m.encrypt.existingIntro}</p>
      <textarea bind:value={typed} rows="3" autocomplete="off" autocapitalize="off" spellcheck="false" aria-label={m.encrypt.words}></textarea>
    {:else if stage === "confirm" && folder?.stop}
      <p>{m.keptEncrypted.stopIntro}</p>
    {:else if stage === "confirm" && plan?.inbox}
      <p>{m.keptEncrypted.inbox}</p>
    {:else if stage === "confirm" && folder && plan}
      <p>{m.keptEncrypted.intro}</p>
      <ul class="small">
        <li>{m.keptEncrypted.now(plan.pdfs.length)}</li>
        {#if plan.protected}<li>{m.keptEncrypted.protectedAlready(plan.protected)}</li>{/if}
        {#if plan.online}<li>{m.keptEncrypted.online(plan.online)}</li>{/if}
        {#if plan.others}<li>{m.keptEncrypted.others(plan.others)}</li>{/if}
        <li>{m.keptEncrypted.outside}</li>
      </ul>
      <ul class="small">
        <li>{m.encrypt.warnVersions}</li>
        <li>{m.encrypt.warnNames}</li>
        <li>{m.encrypt.warnLost}</li>
      </ul>
    {:else if stage === "confirm"}
      {#if remove}
        <p>{m.encrypt.removeIntro(docs.length)}</p>
      {:else}
        <p>{m.encrypt.intro(docs.length)}</p>
        <ul class="small">
          <li>{m.encrypt.warnVersions}</li>
          <li>{m.encrypt.warnNames}</li>
          <li>{m.encrypt.warnLost}</li>
        </ul>
      {/if}
    {:else if stage === "working"}
      <progress max={progress?.total ?? docs.length} value={progress?.done ?? 0}></progress>
      <p class="small muted name">{progress?.name ?? ""}</p>
    {:else if result}
      {#if folder}<p>{m.keptEncrypted.done(name ?? "")}</p>{/if}
      {#if !folder || result.done}
        <p>{remove ? m.encrypt.removed(result.done) : m.encrypt.encrypted(result.done)}</p>
      {/if}
      {#if result.failed.length}
        <p class="warn">{m.encrypt.notDone(result.failed.length)}</p>
        <ul class="small failed">
          {#each result.failed as [file, why], i (i)}<li><b>{file}</b>: {why}</li>{/each}
        </ul>
      {/if}
    {/if}

    {#if error}<p class="small error" role="alert">{error}</p>{/if}

    <div class="footer">
      {#if stage === "new" || stage === "existing"}
        <button onclick={() => ((error = null), (stage = "setup"))} disabled={busy}>{m.encrypt.back}</button>
      {/if}
      <span class="grow"></span>
      {#if stage === "working"}
        <button onclick={stop} disabled={stopping}>{stopping ? m.exportDocs.stopping : m.exportDocs.stop}</button>
      {:else if stage === "done"}
        <button class="primary" onclick={onclose}>{m.encrypt.close}</button>
      {:else}
        <button onclick={onclose} disabled={busy}>{m.common.cancel}</button>
        {#if stage === "new"}
          <button class="primary" onclick={() => keep(password)} disabled={!writtenDown || busy}>{m.encrypt.next}</button>
        {:else if stage === "existing"}
          <button class="primary" onclick={() => keep(typed)} disabled={!typed.trim() || busy}>{m.encrypt.next}</button>
        {:else if stage === "confirm" && folder}
          {#if folder.stop || (plan && !plan.inbox)}
            <button class="primary" onclick={run}>{folder.stop ? m.keptEncrypted.stop : m.keptEncrypted.keep}</button>
          {/if}
        {:else if stage === "confirm"}
          <button class="primary" onclick={run}>{remove ? m.encrypt.remove : m.encrypt.encrypt}</button>
        {/if}
      {/if}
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
    z-index: 40;
  }
  .dialog {
    width: min(480px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    overflow: auto;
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
    overflow-wrap: anywhere;
  }
  p {
    margin: 0;
    line-height: 1.45;
  }
  ul {
    margin: 0;
    padding-left: 18px;
    line-height: 1.45;
  }
  .small {
    font-size: 12px;
  }
  .muted {
    color: var(--muted);
  }
  .warn {
    font-weight: 600;
  }
  .error {
    color: var(--danger, #c0392b);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .failed {
    max-height: 160px;
    overflow: auto;
  }
  .choice {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    text-align: left;
    padding: 10px 12px;
  }
  .choice span {
    font-size: 12px;
    line-height: 1.4;
  }
  .check {
    display: flex;
    align-items: baseline;
    gap: 8px;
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
  progress {
    width: 100%;
    accent-color: var(--accent);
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
