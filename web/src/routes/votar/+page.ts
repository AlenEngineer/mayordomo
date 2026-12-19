import { redirect } from "@sveltejs/kit";
import { signedIn } from "#lib/session.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent }) => {
  const { me, setup } = await signedIn(parent);
  if (!setup || !me.may.record_votes) redirect(307, "/");
  return { setup };
};
