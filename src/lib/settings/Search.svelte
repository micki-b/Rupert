<script lang="ts">
  // Settings ▸ Search: search by meaning (#114). Turning it on downloads the
  // model once (its progress shows here), then the indexer works through
  // the library in idle time (that shows in the main window's status line).
  import { onMount } from "svelte";
  import { api, onMeaningStatus, type MeaningStatus, type Settings } from "#lib/api.ts";
  import { formatSize } from "#lib/format.ts";
  import { m } from "#lib/i18n/index.ts";

  let { settings = $bindable() }: { settings: Settings } = $props();

  let status = $state<MeaningStatus | null>(null);

  onMount(() => {
    api.meaningStatus().then((s) => (status = s)).catch(() => {});
    const off = onMeaningStatus((s) => (status = s));
    return () => {
      off.then((f) => f());
    };
  });

  function toggle(on: boolean) {
    settings.meaningSearch = on;
    // Answers the search results' offer too.
    settings.meaningOffered = true;
  }
</script>

<div class="form">
  <span class="lab">{m.settings.meaningTitle}</span>
  <div>
    <label class="check">
      <input type="checkbox" checked={settings.meaningSearch} onchange={(e) => toggle(e.currentTarget.checked)} />
      {m.settings.meaningSearch}
    </label>
    <p class="note">{m.settings.meaningNote}</p>
    <p class="note">{m.settings.meaningModel(formatSize(status?.size ?? 220_192_456))}</p>
    {#if settings.meaningSearch && status}
      {#if status.downloading}
        <div class="download">
          <progress max={status.size} value={status.done}></progress>
          <span class="muted">{m.settings.meaningDownloading(formatSize(status.done), formatSize(status.size))}</span>
        </div>
      {:else if status.error}
        <p class="error-note">{status.error}</p>
        <button onclick={() => api.retryMeaningDownload()}>{m.settings.meaningRetry}</button>
      {:else if status.installed}
        <p class="note ready">{m.settings.meaningReady}</p>
      {/if}
    {/if}
  </div>
</div>

<style>
  .download {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 6px 0;
    max-width: 56ch;
  }
  progress {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
  }
  .error-note {
    color: var(--danger);
    margin: 6px 0;
    max-width: 56ch;
  }
</style>
