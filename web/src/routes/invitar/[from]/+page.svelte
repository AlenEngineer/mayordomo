<script lang="ts">
  import Invitations from "#lib/Invitations.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<Invitations setup={data.setup} from={data.from} viewer={data.me!.email} last={data.last} />
