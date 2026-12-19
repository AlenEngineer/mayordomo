<!-- One recorded vote: what it changed beside its stamp. With `office`, only the lines about that office. -->
<script lang="ts">
  import type { Entry } from "#generated/Entry.ts";
  import type { Setup } from "#generated/Setup.ts";
  import { entryLines, stampLines } from "./church";
  import Stamp from "./Stamp.svelte";

  let { setup, entry, office }: { setup: Setup; entry: Entry; office?: string } = $props();
</script>

<article class="entry">
  <ul>
    {#each entryLines(setup, entry, office) as line, i (i)}<li>{line}</li>{/each}
  </ul>
  <Stamp lines={stampLines(entry.approval)} />
</article>
