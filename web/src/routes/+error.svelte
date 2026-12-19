<script lang="ts">
  import { page } from "$app/state";
</script>

{#if page.status !== 401}
  <div class="stack">
    <h1>Algo salió mal</h1>
    <p>{page.error?.message}</p>
    <p><a href="/" class="button">Volver a Inicio</a></p>
  </div>
{/if}
