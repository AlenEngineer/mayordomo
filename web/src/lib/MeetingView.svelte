<!-- One meeting's agenda, numbered as the board reads it. Sections with no items are left out; with `runs`, a draft also takes new items. -->
<script lang="ts">
  import { invalidateAll } from "$app/navigation";
  import type { Meeting } from "#generated/Meeting.ts";
  import Action from "./Action.svelte";
  import AddItemForm from "./AddItemForm.svelte";
  import { api } from "./api";
  import { advance, nextLabel, requestText, stateLabel } from "./board";
  import { dayDate } from "./format";

  let { meeting, runs }: { meeting: Meeting; runs: boolean } = $props();
  const next = $derived(runs ? nextLabel[meeting.state] : null);
  const editable = $derived(runs && meeting.state === "draft");
  const used = $derived(meeting.sections.filter((s) => meeting.items.some((i) => i.section === s.id)));
</script>

<article class="meeting">
  <header>
    <div>
      <h2>{dayDate(meeting.date)}</h2>
      <p class="muted small">{stateLabel[meeting.state]}</p>
    </div>
    {#if next}<Action label={next} action={() => advance(meeting)} />{/if}
  </header>
  {#if used.length > 0}
    <ol class="agenda">
      {#each used as section, n (section.id)}
        <li>
          <h3>{n + 1}. {section.title}</h3>
          <ol class="items">
            {#each meeting.items.filter((i) => i.section === section.id) as item, m (item.id)}
              <li>
                <span class="num">{n + 1}.{m + 1}</span>
                <div class="grow">
                  {item.title}
                  <div class="sub">{[item.presenter, requestText(item.request)].filter(Boolean).join(", ")}</div>
                </div>
                {#if editable}
                  <Action label="Quitar" class="link" action={() => api(`/api/meetings/${meeting.id}/items/${item.id}`, "DELETE").then(() => invalidateAll())} />
                {/if}
              </li>
            {/each}
          </ol>
        </li>
      {/each}
    </ol>
  {:else}
    <p class="muted">La agenda no tiene puntos todavía.</p>
  {/if}
  {#if editable}<AddItemForm {meeting} />{/if}
</article>
