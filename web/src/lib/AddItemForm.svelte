<script lang="ts">
  import { invalidateAll } from "$app/navigation";
  import type { Meeting } from "#generated/Meeting.ts";
  import type { NewItem } from "#generated/NewItem.ts";
  import type { Request } from "#generated/Request.ts";
  import { api } from "./api";
  import { requestLabel, type RequestKind } from "./board";
  import { attempt } from "./toasts.svelte";

  let { meeting }: { meeting: Meeting } = $props();
  // svelte-ignore state_referenced_locally
  const blank = { section: meeting.sections[0]?.id ?? "", title: "", presenter: "", kind: "accept_report" as RequestKind };
  let { section, title, presenter, kind } = $state(blank);

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const request: Request = kind === "approve_expense" ? { approve_expense: { amount: null } } : kind;
    const item: NewItem = {
      section,
      office: null,
      title: title.trim(),
      presenter: presenter.trim() || null,
      request,
      explanation: "",
      received_on: null,
      scans: [],
      activity: null,
      plan: null,
    };
    void attempt(() => api(`/api/meetings/${meeting.id}/items`, "POST", item).then(() => {
      ({ section, title, presenter, kind } = blank);
      return invalidateAll();
    }));
  }
</script>

<form class="sheet" onsubmit={submit}>
  <h3>Agregar un punto</h3>
  <div class="form">
    <label class="span2">Punto <input required autocomplete="off" bind:value={title} /></label>
    <label
      >Sección
      <select bind:value={section}>
        {#each meeting.sections as s (s.id)}<option value={s.id}>{s.title}</option>{/each}
      </select>
    </label>
    <label
      >Qué le pide a la junta
      <select bind:value={kind}>
        {#each Object.keys(requestLabel) as RequestKind[] as k (k)}<option value={k}>{requestLabel[k]}</option>{/each}
      </select>
    </label>
    <label class="span2">Lo presenta (opcional) <input placeholder="Por ejemplo: Ministerio Joven" autocomplete="off" bind:value={presenter} /></label>
  </div>
  <button>Agregar punto</button>
</form>
