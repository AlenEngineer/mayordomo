<!-- A button that runs `action`, stays disabled while it runs, and shows what went wrong. -->
<script lang="ts">
  import { attempt } from "./toasts.svelte";

  let { label, action, class: cls = "" }: { label: string; action: () => Promise<unknown> | unknown; class?: string } = $props();
  let running = $state(false);

  async function run() {
    running = true;
    await attempt(action);
    running = false;
  }
</script>

<button type="button" class={cls} disabled={running} onclick={run}>{label}</button>
