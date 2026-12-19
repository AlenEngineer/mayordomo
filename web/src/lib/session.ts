import { error } from "@sveltejs/kit";
import type { Setup } from "#generated/Setup.ts";
import type { Viewer } from "#generated/Viewer.ts";

/** The viewer and the church, for a page's load. Without a viewer the layout shows why signing in failed. */
export async function signedIn(parent: () => Promise<{ me: Viewer | null; setup: Setup | null }>): Promise<{ me: Viewer; setup: Setup | null }> {
  const { me, setup } = await parent();
  if (!me) error(401, "Sin sesión");
  return { me, setup };
}
