<!-- Beside the clerk's work: how many charges serve, and an invitation for each officer with an email. -->
<script lang="ts">
  import type { Charge } from "#generated/Charge.ts";
  import type { Setup } from "#generated/Setup.ts";
  import type { Viewer } from "#generated/Viewer.ts";
  import Action from "./Action.svelte";
  import { api } from "./api";
  import { officeName, serving } from "./church";
  import { andList } from "./format";
  import { notify } from "./toasts.svelte";

  let { me, setup }: { me: Viewer; setup: Setup } = $props();
  const charges = $derived(serving(setup));
  const people = $derived.by(() => {
    const byEmail = new Map<string, Charge[]>();
    for (const c of charges) if (c.holder.email && c.holder.email !== me.email) byEmail.set(c.holder.email, [...(byEmail.get(c.holder.email) ?? []), c]);
    return [...byEmail.values()].sort((a, b) => a[0]!.holder.name.localeCompare(b[0]!.holder.name, "es"));
  });
  const sent = $state<Record<number, boolean>>({});

  async function invite(first: Charge) {
    await api(`/api/setup/charges/${first.id}/invitation`, "POST");
    notify(`Invitación enviada a ${first.holder.email}`);
    sent[first.id] = true;
  }
</script>

{#snippet list()}
  <ul class="rows">
    {#each people as held (held[0]!.id)}
      {@const first = held[0]!}
      <li>
        <div class="grow">
          {first.holder.name}
          <div class="sub">{sent[first.id] ? "Invitación enviada" : andList(held.map((c) => officeName(setup, c.office)))}</div>
        </div>
        {#if !sent[first.id]}<Action label="Invitar" action={() => invite(first)} />{/if}
      </li>
    {/each}
  </ul>
{/snippet}

<section class="sheet">
  <h2>Oficiales</h2>
  <p class="muted small">{charges.length} {charges.length === 1 ? "cargo" : "cargos"} en el año eclesiástico {setup.church_year}.</p>
  {#if people.length > 6}
    <details class="unused"><summary>Invitar a un oficial ({people.length})</summary>{@render list()}</details>
  {:else if people.length > 0}
    <div><h3 class="label">Invitar a un oficial</h3>{@render list()}</div>
  {/if}
</section>
