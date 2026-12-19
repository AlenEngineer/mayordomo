<!--
  A desk: one charge's own page. Its Plan holds the work that charge alone
  allows, and its history belongs to the office, so a new holder reads what
  the votes decided before them.
-->
<script lang="ts">
  import { boardTodos } from "#lib/board.ts";
  import { officeName, serving, touches } from "#lib/church.ts";
  import { hasPlan } from "#lib/plan.ts";
  import EntryRow from "#lib/EntryRow.svelte";
  import { andList, churchYearSpan, today } from "#lib/format.ts";
  import MeetingView from "#lib/MeetingView.svelte";
  import NewMeetingForm from "#lib/NewMeetingForm.svelte";
  import OfficersSheet from "#lib/OfficersSheet.svelte";
  import type { Todo } from "#lib/todo.ts";
  import Todos from "#lib/Todos.svelte";
  import VotesWork from "#lib/VotesWork.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const me = $derived(data.me!);
  const { desk, setup, tab } = $derived(data);
  const charge = $derived(desk.charge);
  const name = $derived(officeName(setup, charge.office));
  const base = $derived(`/cargo/${charge.id}`);

  const needs = $derived.by((): Todo[] => {
    const list: Todo[] = [];
    if (desk.may.run_board) list.push(...boardTodos(data.meetings, today()));
    if (desk.may.record_votes) {
      const without = serving(setup).filter((c) => !c.holder.email);
      const names = [...new Set(without.map((c) => c.holder.name))];
      if (names.length > 0)
        list.push({
          title: names.length === 1 ? "Un oficial sin correo" : `${names.length} oficiales sin correo`,
          detail: `${andList(without.map((c) => `${c.holder.name} (${officeName(setup, c.office)})`))} ${names.length === 1 ? "no puede" : "no pueden"} entrar. El correo se anota con un voto que lo elija de nuevo.`,
        });
    }
    return list;
  });
  const mine = $derived(data.history.filter((e) => touches(setup, e, charge)).reverse());
</script>

<div class="stack">
  <header class="intro">
    <a href="/" class="back">‹ Inicio</a>
    <h1>{name}</h1>
    <p>
      Por {charge.term.length === "two_years" ? "dos años" : "un año"} desde el año eclesiástico {charge.term.start_year} ({churchYearSpan(
        charge.term.start_year,
        setup.year_starts,
      )})
    </p>
  </header>
  <nav class="tabs" aria-label={name}>
    {#if hasPlan(desk)}<a href="{base}/plan" aria-current={tab === "plan" ? "page" : undefined}>Plan</a>{/if}
    <a href="{base}/responsabilidades" aria-current={tab === "responsabilidades" ? "page" : undefined}>Responsabilidades</a>
    <a href="{base}/historial" aria-current={tab === "historial" ? "page" : undefined}>Historial</a>
  </nav>

  {#if tab === "plan"}
    <div class="desk-grid">
      <div class="stack">
        {#if needs.length > 0}
          <section class="needs"><h2 class="label">Para hacer</h2><ul class="rows"><Todos todos={needs} /></ul></section>
        {/if}
        {#if desk.may.run_board}
          <section class="stack">
            <div class="intro">
              <h2>Junta directiva</h2>
              <p>Prepara la agenda, convoca la junta y márcala como celebrada. Los miembros de la junta la leen en Junta directiva.</p>
            </div>
            <NewMeetingForm />
            {#each data.meetings.filter((m) => m.state !== "held") as meeting (meeting.id)}<MeetingView {meeting} runs />{/each}
            <p><a href="/junta">Ver todas las juntas</a></p>
          </section>
        {/if}
        {#if desk.may.record_votes}<VotesWork history={data.history} />{/if}
      </div>
      <aside class="stack">{#if desk.may.record_votes}<OfficersSheet {me} {setup} />{/if}</aside>
    </div>
  {:else if tab === "historial"}
    {#if mine.length > 0}
      <div>{#each mine as entry (entry.id)}<EntryRow {setup} {entry} office={charge.office} />{/each}</div>
    {:else}
      <p class="muted">Ningún voto registrado toca este oficio todavía.</p>
    {/if}
  {:else if charge.responsibilities.length > 0}
    <ul class="rows">
      {#each charge.responsibilities as r, i (i)}
        <li><span class="grow">{r.summary}</span>{#if r.page !== null}<span class="page">p. {r.page}</span>{/if}</li>
      {/each}
    </ul>
  {:else}
    <p class="muted">Las responsabilidades de este oficio todavía no están escritas en Mayordomo.</p>
  {/if}
</div>
