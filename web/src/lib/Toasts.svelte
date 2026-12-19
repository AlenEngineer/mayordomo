<script lang="ts">
  import { toasts } from "./toasts.svelte";
</script>

{#each toasts as toast (toast.id)}
  <div class="toast {toast.kind}" role={toast.kind === "error" ? "alert" : "status"}>{toast.message}</div>
{/each}
