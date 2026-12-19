import { redirect } from "@sveltejs/kit";
import { signedIn } from "#lib/session.ts";
import type { LayoutLoad } from "./$types";

export const load: LayoutLoad = async ({ parent }) => {
  const { setup } = await signedIn(parent);
  if (!setup) redirect(307, "/");
  return { setup };
};
