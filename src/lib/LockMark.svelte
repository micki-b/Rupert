<script lang="ts">
  // The small lock on a PDF protected with a password (#183), in lists.
  import Icon from "#lib/Icon.svelte";
  import { m } from "#lib/i18n/index.ts";

  let { size = 13 }: { size?: number } = $props();
</script>

<span class="lock" role="img" title={m.protectedPdf.title} aria-label={m.protectedPdf.title}>
  <Icon name="lock" {size} />
</span>

<style>
  .lock {
    flex: none;
    display: inline-grid;
    place-items: center;
    color: var(--muted);
  }
</style>
