import { redirect } from "@sveltejs/kit";
import type { Entry } from "#generated/Entry.ts";
import { read } from "#lib/api.ts";
import { signedIn } from "#lib/session.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent, params, fetch }) => {
  const { me, setup } = await signedIn(parent);
  if (!setup || !me.may.record_votes) redirect(307, "/");
  const history = await read<Entry[]>(fetch, "/api/setup/history");
  return { setup, from: Number(params.from), last: history.at(-1) };
};
