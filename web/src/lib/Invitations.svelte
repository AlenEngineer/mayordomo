<!-- Invitations for the people a save elected: one per person, sent only on a click. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import type { Charge } from "#generated/Charge.ts";
  import type { Entry } from "#generated/Entry.ts";
  import type { Setup } from "#generated/Setup.ts";
  import Action from "./Action.svelte";
  import { api } from "./api";
  import { officeName, stampLines } from "./church";
  import { andList } from "./format";
  import Stamp from "./Stamp.svelte";

  let { setup, from, viewer, last }: { setup: Setup; from: number; viewer: string; last: Entry | undefined } = $props();

  const elected = $derived(setup.charges.filter((c) => c.id >= from));
  const byEmail = $derived.by(() => {
    const people = new Map<string, Charge[]>();
    // Whoever is saving has signed in already and needs no invitation.
    for (const c of elected) if (c.holder.email && c.holder.email !== viewer) people.set(c.holder.email, [...(people.get(c.holder.email) ?? []), c]);
    return [...people.entries()];
  });
  const without = $derived(elected.filter((c) => !c.holder.email));
  const status = $state<Record<string, { text: string; ok: boolean }>>({});

  async function send(email: string, charges: Charge[]) {
    if (status[email]?.ok) return;
    try {
      await api(`/api/setup/charges/${charges[0]!.id}/invitation`, "POST");
      status[email] = { text: "Invitación enviada", ok: true };
    } catch (e) {
      status[email] = { text: (e as Error).message, ok: false };
    }
  }

  async function sendAll() {
    for (const [email, charges] of byEmail) await send(email, charges);
  }
</script>

<div class="stack">
  <header class="intro">
    <h1>Guardado</h1>
    <p>Invita a los elegidos para que puedan entrar. Cada persona recibe un solo correo, aunque tenga varios cargos.</p>
  </header>
  {#if last}<Stamp lines={stampLines(last.approval)} pressed />{/if}
  {#if byEmail.length > 0}
    <section>
      <div class="actions start"><Action label="Invitar a todos" action={sendAll} class="primary" /></div>
      <ul class="rows">
        {#each byEmail as [email, charges] (email)}
          <li>
            <div class="grow">
              <strong>{charges[0]!.holder.name}</strong>
              <span class="muted small">{email}</span>
              <div class="sub">{andList(charges.map((c) => officeName(setup, c.office)))}</div>
              {#if status[email]}<span class={status[email].ok ? "done small" : "warn small"}>{status[email].text}</span>{/if}
            </div>
            {#if !status[email]?.ok}<Action label="Invitar" action={() => send(email, charges)} />{/if}
          </li>
        {/each}
      </ul>
    </section>
  {:else}
    <p>Nadie elegido tiene correo, así que no hay invitaciones que enviar.</p>
  {/if}
  {#if without.length > 0}
    <section>
      <h2>Sin correo</h2>
      <p class="muted">No podrán entrar hasta que un voto registre su correo.</p>
      <ul class="rows">{#each without as c (c.id)}<li>{c.holder.name}: {officeName(setup, c.office)}</li>{/each}</ul>
    </section>
  {/if}
  <div class="actions"><button type="button" onclick={() => goto("/iglesia")}>Listo</button></div>
</div>
