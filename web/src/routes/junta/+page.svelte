<!-- Junta directiva: every board member reads the meetings here; whoever runs the board prepares them from their own desk. -->
<script lang="ts">
  import { outsideDesks } from "#lib/church.ts";
  import { today } from "#lib/format.ts";
  import MeetingView from "#lib/MeetingView.svelte";
  import NewMeetingForm from "#lib/NewMeetingForm.svelte";
  import type { PageProps } from "./$types";

  let { data }: PageProps = $props();
  // Read-only, unless the viewer runs the board without a desk for it.
  const runs = $derived(outsideDesks(data.me!, "run_board"));
  const now = today();
  const coming = $derived(data.meetings.filter((m) => m.state !== "held" || m.date >= now));
  const past = $derived(data.meetings.filter((m) => !coming.includes(m)).reverse());
</script>

<div class="stack">
  <header class="intro"><h1>Junta directiva</h1><p>Las juntas y sus agendas.</p></header>
  {#if runs}<NewMeetingForm />{/if}
  {#if data.meetings.length === 0}<p class="muted">Todavía no hay juntas.</p>{/if}
  {#each coming as meeting (meeting.id)}<MeetingView {meeting} {runs} />{/each}
  {#if past.length > 0}<h2>Juntas celebradas</h2>{/if}
  {#each past as meeting (meeting.id)}<MeetingView {meeting} runs={false} />{/each}
</div>
