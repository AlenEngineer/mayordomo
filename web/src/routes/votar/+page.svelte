<script lang="ts">
  import { goto } from "$app/navigation";
  import SetupEditor from "#lib/SetupEditor.svelte";
  import { baseFromSetup } from "#lib/setup.ts";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<!-- A vote can change what the viewer may do, so the whole session loads again after it. -->
<SetupEditor base={baseFromSetup(data.setup)} onSaved={(from) => goto(`/invitar/${from}`, { invalidateAll: true })} />
