<script lang="ts">
  import Action from "./Action.svelte";
  import type { Todo } from "./todo";

  let { todos }: { todos: Todo[] } = $props();
</script>

{#each todos as todo (todo.title + todo.detail)}
  <li>
    <div class="grow"><strong>{todo.title}</strong><div class="sub">{todo.detail}</div></div>
    {#if todo.action && "href" in todo.action}
      <a href={todo.action.href} class="button">{todo.action.label}</a>
    {:else if todo.action}
      <Action label={todo.action.label} action={todo.action.run} />
    {/if}
  </li>
{/each}
