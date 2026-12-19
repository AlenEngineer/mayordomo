<script lang="ts">
  import { dateMark } from "./format";

  let { date }: { date: string } = $props();
  const mark = $derived(dateMark(date));
</script>

<div class="date">{mark.day}<b>{mark.n}</b></div>
