<!-- Inicio: what is the viewer's across all their charges. Until the church has a setup, the developer enters it here. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { boardTodos } from "#lib/board.ts";
  import { officeName, serving } from "#lib/church.ts";
  import DateMark from "#lib/DateMark.svelte";
  import { addDays, andList, dayDate, today } from "#lib/format.ts";
  import SetupEditor from "#lib/SetupEditor.svelte";
  import { baseFromManual } from "#lib/setup.ts";
  import type { Todo } from "#lib/todo.ts";
  import Todos from "#lib/Todos.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  const me = $derived(data.me!);
  const setup = $derived(data.setup);
  const now = today();

  const todos = $derived.by((): Todo[] => {
    const list: Todo[] = [];
    if (me.may.run_board) {
      const board = me.desks.find((d) => d.may.run_board);
      list.push(...boardTodos(data.meetings, now, board ? `/cargo/${board.charge.id}` : "/junta"));
    }
    if (me.may.record_votes && setup) {
      const clerk = me.desks.find((d) => d.may.record_votes);
      const names = [...new Set(serving(setup).filter((c) => !c.holder.email).map((c) => c.holder.name))];
      if (names.length > 0)
        list.push({
          title: names.length === 1 ? "Un oficial sin correo" : `${names.length} oficiales sin correo`,
          detail: `${andList(names.slice(0, 3))}${names.length > 3 ? " y otros" : ""} ${names.length === 1 ? "no puede" : "no pueden"} entrar`,
          action: { label: "Ver oficiales", href: clerk ? `/cargo/${clerk.charge.id}` : "/iglesia" },
        });
    }
    return list;
  });
  const week = $derived(data.meetings.filter((m) => m.state !== "held" && m.date >= now && m.date <= addDays(now, 7)));
  const hour = new Date().getHours();
  const greeting = hour < 12 ? "Buenos días" : hour < 19 ? "Buenas tardes" : "Buenas noches";
</script>

{#if data.manual}
  <!-- After the first setup, what the viewer may do changes, so the whole session loads again. -->
  <SetupEditor base={baseFromManual(data.manual)} onSaved={(from) => goto(`/invitar/${from}`, { invalidateAll: true })} />
{:else}
  <div class="stack">
    <header class="intro"><h1>{greeting}, {me.name.split(" ")[0]}</h1><p>{dayDate(now)}</p></header>
    {#if todos.length > 0}
      <section class="needs" aria-labelledby="hacer">
        <h2 id="hacer" class="label">Para hacer</h2>
        <ul class="rows"><Todos {todos} /></ul>
      </section>
    {/if}
    {#if week.length > 0}
      <section aria-labelledby="semana">
        <h2 id="semana" class="label">Esta semana</h2>
        <ul class="rows">
          {#each week as m (m.id)}
            <li>
              <DateMark date={m.date} />
              <a href="/junta" class="grow plain-link">Junta directiva<div class="sub">{m.state === "called" ? "Convocada" : "Sin convocar"}</div></a>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    <section aria-labelledby="cargos">
      <h2 id="cargos" class="label">Mis cargos</h2>
      {#if me.desks.length > 0}
        <div>
          {#each me.desks as { charge } (charge.id)}
            <a href="/cargo/{charge.id}" class="desk-link"><span>{officeName(setup, charge.office)}</span><span>desde {charge.term.start_year}</span></a>
          {/each}
        </div>
      {:else}
        <p class="muted">No tienes un cargo vigente en esta iglesia.</p>
      {/if}
    </section>
  </div>
{/if}
