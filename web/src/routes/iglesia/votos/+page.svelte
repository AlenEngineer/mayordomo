<!-- Votos: every change of the officers and the offices, with the vote that approved it. -->
<script lang="ts">
  import ChurchHeader from "#lib/ChurchHeader.svelte";
  import EntryRow from "#lib/EntryRow.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const newestFirst = $derived([...data.history].reverse());
</script>

<div class="stack">
  <ChurchHeader me={data.me!} setup={data.setup} current="votos" />
  <p class="muted">Cada cambio de los oficiales y los oficios, con el voto que lo aprobó.</p>
  <div>{#each newestFirst as entry (entry.id)}<EntryRow setup={data.setup} {entry} />{/each}</div>
</div>
