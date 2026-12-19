<!-- The church's stamp, pressed only on what a body recorded. With no lines it is the empty outline of a vote not yet saved. -->
<script lang="ts">
  let { lines, pressed = false, small = false }: { lines: string[]; pressed?: boolean; small?: boolean } = $props();
  const unset = $derived(lines.length === 0);
</script>

<div class={["stamp", unset && "unset", pressed && "pressed", small && "small"]} role={unset ? undefined : "img"} aria-label={unset ? undefined : lines.join(", ")}>
  {#if unset}Sin sellar{:else}{#each lines as line, i}{#if i > 0}<br />{/if}{line}{/each}{/if}
</div>
