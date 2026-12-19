<!-- The clerk's work with the church's votes: record the next one and see the last ones. -->
<script lang="ts">
  import type { Entry } from "#generated/Entry.ts";
  import { entrySummary, stampLines } from "./church";
  import { dayDate } from "./format";
  import Stamp from "./Stamp.svelte";

  let { history }: { history: Entry[] } = $props();
  const recent = $derived(history.slice(-3).reverse());
</script>

<section class="stack tight">
  <h2>Votos de la iglesia</h2>
  <p class="muted">Cada elección de oficiales y cada cambio de oficios se registra con el voto de la iglesia que lo aprobó.</p>
  <p><a href="/votar" class="button primary">Registrar un voto</a></p>
</section>
{#if recent.length > 0}
  <section>
    <h2>Votos recientes</h2>
    <ul class="rows">
      {#each recent as e (e.id)}
        <li>
          <div class="grow">
            {e.approval.kind === "vote" ? `Voto de la iglesia del ${dayDate(e.approval.date).toLowerCase()}` : "Configuración inicial"}
            <div class="sub">{entrySummary(e)}</div>
          </div>
          <Stamp lines={stampLines(e.approval)} small />
        </li>
      {/each}
    </ul>
    <p class="more"><a href="/iglesia/votos">Ver todos los votos</a></p>
  </section>
{/if}
