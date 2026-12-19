<!-- The editor for the first setup and for every later vote of the church, office by office, then a review by person. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { Change } from "#generated/Change.ts";
  import type { NewEntry } from "#generated/NewEntry.ts";
  import Action from "./Action.svelte";
  import { api } from "./api";
  import { stampLines } from "./church";
  import { MONTHS, andList, churchYearSpan, matching, monthName, saved } from "./format";
  import Stamp from "./Stamp.svelte";
  import { DRAFT_KEY, type Base, type Draft, asOffice, freshDraft, knownPeople, refusal, slug, toChange, yearFor } from "./setup";
  import { notify } from "./toasts.svelte";

  let { base, onSaved }: { base: Base; onSaved: (firstNewCharge: number) => void } = $props();

  // svelte-ignore state_referenced_locally
  const stored = saved.get<Draft>(DRAFT_KEY);
  // svelte-ignore state_referenced_locally
  const draft = $state<Draft>(stored && stored.after === base.latest ? stored : freshDraft(base));
  let finished = false;
  $effect(() => {
    const snapshot = $state.snapshot(draft);
    if (!finished) saved.set(DRAFT_KEY, snapshot);
  });

  let nextKey = Math.max(0, ...draft.rows.map((r) => r.key)) + 1;
  // The row "+ Otra persona" just added, focused once when its input appears.
  let focusKey: number | null = null;
  let filter = $state("");
  let reviewing = $state<Change | null>(null);
  let newOffice = $state({ name: "", board: false });

  const allOffices = $derived([...base.offices, ...base.hidden, ...draft.added.map((o) => asOffice(o, draft.church))]);
  const officeName = (id: string) => allOffices.find((o) => o.id === id)?.name ?? id;
  const isUsed = (id: string) =>
    draft.added.some((o) => o.id === id) ||
    (base.offices.some((o) => o.id === id) && !draft.hide.includes(id)) ||
    (base.hidden.some((o) => o.id === id) && draft.restore.includes(id));
  const used = $derived(allOffices.filter((o) => isUsed(o.id)));
  const unused = $derived(allOffices.filter((o) => !isUsed(o.id)));
  const people = $derived(knownPeople(base, draft));
  const holdersOf = (office: string) => base.charges.filter((c) => c.office === office && base.serving.includes(c.id));
  const rowsOf = (office: string) => draft.rows.filter((r) => r.office === office);

  // Every office in use has a row to write a name in.
  $effect.pre(() => {
    for (const office of used) if (!draft.rows.some((r) => r.office === office.id)) draft.rows.push({ key: nextKey++, office: office.id, name: "", email: "" });
  });

  // What is typed in a card's rows is not its text, so the search adds it. It is
  // read untracked: the cards are filtered again when the query changes, never
  // while a row is being typed in, which would hide the row under the cursor.
  const rowsText = (office: string) => rowsOf(office).map((r) => `${r.name} ${r.email}`).join(" ");

  function addRow(office: string) {
    const key = nextKey++;
    draft.rows.push({ key, office, name: "", email: "" });
    focusKey = key;
  }

  function nameChanged(row: Draft["rows"][number]) {
    const known = people.get(row.name.trim());
    if (known && !row.email) row.email = known;
  }

  // Main redrew the editor, with an empty search, whenever the offices in use
  // changed; clearing the query keeps an office that comes or goes in sight.
  function notUsed(office: string) {
    filter = "";
    if (draft.added.some((o) => o.id === office)) {
      draft.added = draft.added.filter((o) => o.id !== office);
      draft.rows = draft.rows.filter((r) => r.office !== office);
    } else if (base.hidden.some((o) => o.id === office)) draft.restore = draft.restore.filter((id) => id !== office);
    else draft.hide.push(office);
  }

  function use(office: string) {
    filter = "";
    if (draft.hide.includes(office)) draft.hide = draft.hide.filter((id) => id !== office);
    else draft.restore.push(office);
  }

  function toggleRelease(charge: number) {
    draft.release = draft.release.includes(charge) ? draft.release.filter((id) => id !== charge) : [...draft.release, charge];
  }

  function addOffice(event: SubmitEvent) {
    event.preventDefault();
    const title = newOffice.name.trim();
    if (!title) return;
    let id = slug(title);
    while (allOffices.some((o) => o.id === id)) id += "-2";
    draft.added.push({ id, name: title, board_member: newOffice.board });
    newOffice = { name: "", board: false };
    filter = "";
  }

  function monthChanged() {
    if (base.first) draft.term_year = yearFor(draft.year_starts);
  }

  function review() {
    const change = toChange(base, draft, isUsed);
    const why = refusal(base, draft, change, officeName);
    if (why) {
      notify(why, "error");
      return;
    }
    reviewing = change;
    window.scrollTo(0, 0);
  }

  const currentYear = $derived(base.church_year ?? yearFor(draft.year_starts));

  // ---- The review, from the change taken when "Revisar cambios" was pressed ----

  const elected = $derived.by(() => {
    const byPerson = new Map<string, { name: string; email: string | null; offices: string[] }>();
    for (const c of reviewing?.elect ?? []) {
      const key = c.holder.email ?? `nombre:${c.holder.name.toLowerCase()}`;
      const person = byPerson.get(key) ?? { name: c.holder.name, email: c.holder.email, offices: [] };
      person.offices.push(officeName(c.office));
      byPerson.set(key, person);
    }
    return [...byPerson.values()].sort((a, b) => a.name.localeCompare(b.name, "es"));
  });
  const ending = $derived(base.charges.filter((c) => reviewing?.release.includes(c.id)));
  const churchChanges = $derived(
    reviewing
      ? [
          reviewing.church !== null && !base.first && `La iglesia pasa a llamarse ${reviewing.church}.`,
          reviewing.year_starts !== null &&
            `El año eclesiástico empieza en ${monthName(reviewing.year_starts)}${base.first ? "" : ` (antes, ${monthName(base.year_starts)})`}.`,
          ...reviewing.catalog.offices.map((o) => `Se crea el oficio ${o.name}${o.board_member ? ", miembro de la junta directiva" : ""}.`),
          ...reviewing.catalog.hide.map((id) => `La iglesia deja de usar ${officeName(id)}.`),
          ...reviewing.catalog.restore.map((id) => `La iglesia vuelve a usar ${officeName(id)}.`),
        ].filter((line): line is string => typeof line === "string")
      : [],
  );
  const term = $derived(`${draft.two_years ? "dos años" : "un año"} desde ${draft.term_year} (${churchYearSpan(draft.term_year, draft.year_starts)})`);
  // The stamp shows exactly what saving records, filling in as the vote is written.
  const preview = $derived(draft.date ? stampLines({ kind: "vote", body: "church", date: draft.date, minute: draft.minute.trim() || null }) : []);
  let dateInput = $state<HTMLInputElement>();

  async function save() {
    if (!reviewing) return;
    const before = Math.max(0, ...base.charges.map((c) => c.id));
    if (base.first) {
      await api("/api/setup/initial", "POST", reviewing);
    } else {
      if (!draft.date) {
        dateInput?.reportValidity();
        throw new Error("Falta la fecha del voto.");
      }
      const entry: NewEntry = { after: base.latest, vote: { body: "church", date: draft.date, minute: draft.minute.trim() || null }, change: reviewing };
      await api("/api/setup/history", "POST", entry);
    }
    finished = true;
    saved.remove(DRAFT_KEY);
    onSaved(before + 1);
  }
</script>

<div class="stack">
  {#if !reviewing}
    {#if base.first}
      <header class="intro">
        <h1>Configurar la iglesia</h1>
        <p>
          Anota la iglesia y los oficiales que sirven hoy. Esta configuración inicial no necesita voto; los cambios posteriores se registran con el voto que los
          aprobó.
        </p>
      </header>
    {:else}
      <header class="intro">
        <h1>Registrar un voto</h1>
        <p>Anota lo que votó la iglesia, oficio por oficio. Antes de guardar verás el resumen por persona.</p>
      </header>
    {/if}

    <section class="sheet">
      <div class="form">
        <label>Nombre de la iglesia <input bind:value={draft.church} required placeholder="Iglesia Adventista de …" autocomplete="off" /></label>
        <label
          >El año eclesiástico empieza en
          <select bind:value={draft.year_starts} onchange={monthChanged}>
            {#each MONTHS as month, i (month)}<option value={i + 1}>{month}</option>{/each}
          </select>
        </label>
      </div>
    </section>

    <section class="sheet">
      <div class="form">
        <label
          >Los elegidos sirven desde el año eclesiástico
          <select bind:value={draft.term_year}>
            {#each [currentYear - 1, currentYear, currentYear + 1] as year (year)}
              <option value={year}>{year} ({churchYearSpan(year, draft.year_starts)})</option>
            {/each}
          </select>
        </label>
        <label
          >Por un período de
          <select bind:value={draft.two_years}>
            <option value={false}>un año</option>
            <option value={true}>dos años</option>
          </select>
        </label>
      </div>
      <p class="muted small">Quien ya tiene el cargo sigue sirviendo hasta que empiece el período de su sucesor (Manual, pp. 91-92).</p>
    </section>

    <div class="toolbar"><input type="search" placeholder="Buscar oficio o persona" aria-label="Buscar" bind:value={filter} /></div>

    <div class="ledger">
      {#each used as office (office.id)}
        {@const isNew = draft.added.some((o) => o.id === office.id)}
        {@const rows = rowsOf(office.id)}
        <article class="office" {@attach matching(filter, untrack(() => rowsText(office.id)))}>
          <header>
            <h3>{office.name}{#if isNew}<span class="new">nuevo</span>{/if}</h3>
            <button type="button" class="link" onclick={() => notUsed(office.id)}>{isNew ? "Quitar" : "No se usa"}</button>
          </header>
          <div class="holders">
            {#each holdersOf(office.id) as charge (charge.id)}
              {@const ends = draft.release.includes(charge.id)}
              <div class={["holder", ends && "ends"]}>
                <span>{charge.holder.name} <span class="muted small">{charge.holder.email ?? "sin correo"}, desde {charge.term.start_year}</span></span>
                <button type="button" class="link" onclick={() => toggleRelease(charge.id)}>{ends ? "Deshacer" : "Termina"}</button>
              </div>
            {/each}
            {#each rows as row (row.key)}
              <div class="person">
                <input
                  bind:value={row.name}
                  onchange={() => nameChanged(row)}
                  list="personas"
                  placeholder="Nombre"
                  autocomplete="off"
                  aria-label="Nombre"
                  {@attach (node) => {
                    if (row.key !== focusKey) return;
                    node.focus();
                    focusKey = null;
                  }}
                />
                <input bind:value={row.email} type="email" placeholder="Correo" autocomplete="off" aria-label="Correo" />
                {#if rows.length > 1}
                  <button type="button" class="link icon" onclick={() => (draft.rows = draft.rows.filter((r) => r.key !== row.key))}>×</button>
                {/if}
              </div>
            {/each}
            <div><button type="button" class="link" onclick={() => addRow(office.id)}>+ Otra persona</button></div>
          </div>
        </article>
      {/each}
    </div>

    <form class="sheet" onsubmit={addOffice}>
      <h3>Oficio propio de la iglesia</h3>
      <p class="muted small">Para un oficio que el Manual no trae y que la iglesia votó crear.</p>
      <label>Nombre del oficio <input bind:value={newOffice.name} placeholder="Por ejemplo: Coordinador de multimedia" autocomplete="off" /></label>
      <div class="row-form">
        <label class="check"><input type="checkbox" bind:checked={newOffice.board} />Miembro de la junta directiva</label>
        <button>Agregar</button>
      </div>
    </form>

    {#if unused.length > 0}
      <details class="unused">
        <summary>Oficios que la iglesia no usa ({unused.length})</summary>
        <ul class="rows">
          {#each unused as office (office.id)}
            <li><span class="grow">{office.name}</span><button type="button" class="link" onclick={() => use(office.id)}>Usar</button></li>
          {/each}
        </ul>
      </details>
    {/if}

    <div class="actions sticky"><button type="button" class="primary" onclick={review}>Revisar cambios</button></div>
    <datalist id="personas">
      {#each [...people.keys()].sort() as name (name)}<option value={name}></option>{/each}
    </datalist>
  {:else}
    <header class="intro"><h1>Revisar antes de guardar</h1><p>{base.first ? draft.church : base.church}</p></header>
    {#if churchChanges.length > 0}
      <section>
        <h2>La iglesia</h2>
        <ul class="rows">{#each churchChanges as line, i (i)}<li>{line}</li>{/each}</ul>
      </section>
    {/if}
    {#if elected.length > 0}
      <section>
        <h2>Elegidos ({elected.length} {elected.length === 1 ? "persona" : "personas"})</h2>
        <p class="muted">Por {term}.</p>
        <ul class="rows">
          {#each elected as person, i (i)}
            <li>
              <div class="grow">
                <strong>{person.name}</strong>
                {#if person.email}<span class="muted small">{person.email}</span>{:else}<span class="warn small">sin correo: no podrá entrar</span>{/if}
                <div class="sub">{andList(person.offices)}</div>
              </div>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    {#if ending.length > 0}
      <section>
        <h2>Terminan su cargo</h2>
        <ul class="rows">{#each ending as charge (charge.id)}<li>{officeName(charge.office)}: {charge.holder.name}</li>{/each}</ul>
      </section>
    {/if}
    {#if base.first}
      <section class="sheet"><p>Esta es la configuración inicial: no lleva voto. Después podrás enviar las invitaciones.</p></section>
    {:else}
      <section class="sheet">
        <h2>El voto</h2>
        <p class="muted small">
          La elección de oficiales y los cambios de oficios los vota la iglesia, en el culto del sábado o en una reunión administrativa (Manual, p. 145).
        </p>
        <div class="form">
          <label>Fecha del voto de la iglesia <input type="date" required bind:value={draft.date} bind:this={dateInput} /></label>
          <label>Acta (opcional) <input bind:value={draft.minute} placeholder="Por ejemplo: Acta 12/2026" /></label>
        </div>
        <div><Stamp lines={preview} /></div>
      </section>
    {/if}
    <div class="actions sticky">
      <button type="button" onclick={() => (reviewing = null)}>Volver a editar</button>
      <Action label={base.first ? "Guardar configuración" : "Guardar voto"} action={save} class="primary" />
    </div>
  {/if}
</div>
