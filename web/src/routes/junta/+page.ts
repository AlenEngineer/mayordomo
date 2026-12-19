import { redirect } from "@sveltejs/kit";
import type { Meeting } from "#generated/Meeting.ts";
import { read } from "#lib/api.ts";
import { signedIn } from "#lib/session.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent, fetch }) => {
  const { me } = await signedIn(parent);
  if (!me.may.read_board) redirect(307, "/");
  return { meetings: await read<Meeting[]>(fetch, "/api/meetings") };
};
