import { redirect } from "@sveltejs/kit";
import type { Setup } from "#generated/Setup.ts";
import type { Viewer } from "#generated/Viewer.ts";
import { SignInFailed, read } from "#lib/api.ts";
import type { LayoutLoad } from "./$types";

// The server serves the API; the page is static and renders in the browser.
export const ssr = false;

export const load: LayoutLoad = async ({ url, fetch }) => {
  let me: Viewer;
  try {
    me = await read<Viewer>(fetch, "/api/me");
  } catch (e) {
    if (e instanceof SignInFailed) return { me: null, setup: null, signIn: e.message };
    throw e;
  }
  // Until the church has a setup, the developer may only enter it.
  if (me.may.start_setup && url.pathname !== "/") redirect(307, "/");
  const setup = me.may.read_setup && !me.may.start_setup ? await read<Setup>(fetch, "/api/setup") : null;
  return { me, setup, signIn: null };
};
