<script lang="ts">
  import Directory from "#lib/Directory.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
</script>

<Directory me={data.me!} setup={data.setup} byPerson={false} />
