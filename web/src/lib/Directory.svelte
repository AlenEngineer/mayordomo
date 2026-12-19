<!-- Oficiales: who serves in what this church year, by office or by person. -->
<script lang="ts">
  import type { Charge } from "#generated/Charge.ts";
  import type { Setup } from "#generated/Setup.ts";
  import type { Viewer } from "#generated/Viewer.ts";
  import Action from "./Action.svelte";
  import { api } from "./api";
  import { byPerson as groupByPerson, officeName, outsideDesks, serving } from "./church";
  import ChurchHeader from "./ChurchHeader.svelte";
  import { andList, fold } from "./format";
  import { notify } from "./toasts.svelte";

  let { me, setup, byPerson }: { me: Viewer; setup: Setup; byPerson: boolean } = $props();

  const records = $derived(outsideDesks(me, "record_votes"));
  const charges = $derived(serving(setup));
  let filter = $state("");
  const shown = (text: string) => filter === "" || fold(text).includes(fold(filter));
  const holderText = (c: Charge) => `${c.holder.name} ${c.holder.email ?? "sin correo"}`;
  const canInvite = (c: Charge) => records && !!c.holder.email && c.holder.email !== me.email;
  const invite = async (c: Charge) => {
    await api(`/api/setup/charges/${c.id}/invitation`, "POST");
    notify(`Invitación enviada a ${c.holder.email}`);
  };
  const hidden = $derived(setup.catalog.hidden.length);
</script>

{#snippet email(c: Charge)}
  {#if c.holder.email}<span class="muted small">{c.holder.email}</span>{:else}<span class={records ? "warn small" : "muted small"}>sin correo</span>{/if}
{/snippet}

<div class="stack">
  <ChurchHeader {me} {setup} current="oficiales" />
  <div class="toolbar">
    <nav class="tabs bare" aria-label="Ordenar">
      <a href="/iglesia" aria-current={byPerson ? undefined : "page"}>Por oficio</a>
      <a href="/iglesia/personas" aria-current={byPerson ? "page" : undefined}>Por persona</a>
    </nav>
    <input type="search" placeholder={byPerson ? "Buscar persona" : "Buscar oficio o persona"} aria-label="Buscar" bind:value={filter} />
  </div>
  <div class="ledger">
    {#if byPerson}
      {#each groupByPerson(charges) as held (held[0]!.id)}
        {@const first = held[0]!}
        {@const offices = andList(held.map((c) => officeName(setup, c.office)))}
        <div class="office" hidden={!shown(`${holderText(first)} ${offices}`)}>
          <header><h3>{first.holder.name}</h3>{@render email(first)}</header>
          <div class="holders">
            <div class="holder">
              <span>{offices}</span>
              {#if canInvite(first)}<Action label="Invitar" class="link" action={() => invite(first)} />{/if}
            </div>
          </div>
        </div>
      {/each}
    {:else}
      {#each setup.catalog.offices as office (office.id)}
        {@const holders = charges.filter((c) => c.office === office.id)}
        <div class="office" hidden={!shown(`${office.name} ${holders.length === 0 ? "Vacante" : holders.map(holderText).join(" ")}`)}>
          <header><h3>{office.name}</h3></header>
          <div class="holders">
            {#each holders as c (c.id)}
              <div class="holder">
                <span>{c.holder.name} {@render email(c)}</span>
                {#if canInvite(c)}<Action label="Invitar" class="link" action={() => invite(c)} />{/if}
              </div>
            {:else}
              <div class="holder muted">Vacante</div>
            {/each}
          </div>
        </div>
      {/each}
    {/if}
  </div>
  <p class="muted">{hidden === 1 ? "1 oficio del Manual no se usa en esta iglesia." : `${hidden} oficios del Manual no se usan en esta iglesia.`}</p>
</div>
