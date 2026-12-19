<script lang="ts">
  import { invalidateAll } from "$app/navigation";
  import type { NewMeeting } from "#generated/NewMeeting.ts";
  import { api } from "./api";
  import { attempt } from "./toasts.svelte";

  let date = $state("");

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const meeting: NewMeeting = { date, kind: "regular" };
    void attempt(() => api("/api/meetings", "POST", meeting).then(() => {
      date = "";
      return invalidateAll();
    }));
  }
</script>

<form class="row-form" onsubmit={submit}>
  <input type="date" required aria-label="Fecha de la junta" bind:value={date} />
  <button class="primary">Nueva junta</button>
</form>
