<!-- Every page's frame: the church, the main areas, the viewer's own charges, and their account. -->
<script lang="ts">
  import "../style.css";
  import { page } from "$app/state";
  import { DropdownMenu } from "bits-ui";
  import { signOut } from "#lib/api.ts";
  import { officeName } from "#lib/church.ts";
  import Toasts from "#lib/Toasts.svelte";
  import type { LayoutProps } from "./$types";

  let { data, children }: LayoutProps = $props();

  const icons = {
    inicio: "M4 11l8-6 8 6v8a1 1 0 0 1-1 1h-4v-5h-6v5H5a1 1 0 0 1-1-1z",
    junta: "M5 4h14v16H5zM8 9h8M8 13h8M8 17h5",
    iglesia: "M12 3l8 5H4zM6 8v10M10 8v10M14 8v10M18 8v10M4 20h16",
  } as const;

  /** Which item of the main navigation the page belongs to: Inicio is personal, a desk is one charge, the rest is the church's. */
  const here = $derived.by(() => {
    const path = page.url.pathname;
    // The first setup is the church's, wherever the developer stands.
    if (data.me?.may.start_setup) return "iglesia";
    if (path === "/") return "inicio";
    if (path.startsWith("/junta")) return "junta";
    if (path.startsWith("/cargo")) return null;
    return "iglesia";
  });
  const wide = $derived(
    !!data.me?.may.start_setup || ["/iglesia", "/iglesia/personas", "/votar", "/cargo/[charge]/[[tab]]"].includes(page.route.id ?? ""),
  );
  const links = $derived(
    data.me
      ? [
          data.setup && (["inicio", "/", "Inicio", "Inicio"] as const),
          data.me.may.read_board && (["junta", "/junta", "Junta", "Junta directiva"] as const),
          data.me.may.read_setup && (["iglesia", "/iglesia", "Iglesia", "Iglesia"] as const),
        ].filter((l) => !!l)
      : [],
  );
  const current = $derived(page.params.charge ? Number(page.params.charge) : null);

  function initials(name: string): string {
    const words = name.split(/\s+/).filter(Boolean);
    return ((words[0]?.[0] ?? "") + (words.length > 1 ? words[words.length - 1]![0] : "")).toUpperCase() || "?";
  }
</script>

{#if !data.me}
  <main>
    <div class="stack">
      <h1>Mayordomo</h1>
      <p>{data.signIn}</p>
      <p><a href="/api/auth/login" class="button primary" data-sveltekit-reload>Iniciar sesión</a></p>
    </div>
  </main>
{:else}
  {@const me = data.me}
  <div class="shell">
    <header class="side">
      <a href="/" class="brand">{data.setup?.church ?? "Mayordomo"}</a>
      <div class="account">
        <DropdownMenu.Root>
          <DropdownMenu.Trigger class="trigger" aria-label="Cuenta de {me.name}">{initials(me.name)}</DropdownMenu.Trigger>
          <DropdownMenu.Content class="menu" align="end" sideOffset={8}>
            <p><strong>{me.name}</strong></p>
            <p class="muted small">{me.email}</p>
            <DropdownMenu.Item class="link" onSelect={signOut}>Salir</DropdownMenu.Item>
          </DropdownMenu.Content>
        </DropdownMenu.Root>
      </div>
      {#if links.length > 1}
        <nav class="main" aria-label="Principal">
          {#each links as [key, href, short, long] (key)}
            <a {href} aria-current={key === here ? "page" : undefined}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><path d={icons[key]} /></svg>
              <span class="short">{short}</span><span class="long">{long}</span>
            </a>
          {/each}
        </nav>
      {/if}
      {#if me.desks.length > 0}
        <section class="mine" aria-label="Mis cargos">
          <p class="label">Mis cargos</p>
          {#each me.desks as { charge } (charge.id)}
            <a href="/cargo/{charge.id}" aria-current={charge.id === current ? "page" : undefined}>{officeName(data.setup, charge.office)}</a>
          {/each}
        </section>
      {/if}
      <div class="who">
        <p>{me.name}</p>
        <form method="post" action="/api/auth/logout"><button class="link">Salir</button></form>
      </div>
    </header>
    <main class={wide ? "wide" : ""}>{@render children()}</main>
  </div>
{/if}
<Toasts />
