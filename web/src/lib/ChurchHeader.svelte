<!-- La iglesia's heading and its two pages, Oficiales and Votos. -->
<script lang="ts">
  import type { Setup } from "#generated/Setup.ts";
  import type { Viewer } from "#generated/Viewer.ts";
  import { outsideDesks } from "./church";
  import { churchYearSpan } from "./format";

  let { me, setup, current }: { me: Viewer; setup: Setup; current: "oficiales" | "votos" } = $props();
</script>

<header class="intro">
  <h1>{setup.church}</h1>
  <p>Año eclesiástico {setup.church_year}: {churchYearSpan(setup.church_year, setup.year_starts)}.</p>
  {#if outsideDesks(me, "record_votes")}<p class="act"><a href="/votar" class="button primary">Registrar un voto</a></p>{/if}
</header>
<nav class="tabs" aria-label="Iglesia">
  <a href="/iglesia" aria-current={current === "oficiales" ? "page" : undefined}>Oficiales</a>
  <a href="/iglesia/votos" aria-current={current === "votos" ? "page" : undefined}>Votos</a>
</nav>
