import type { CatalogOffice } from "#generated/CatalogOffice.ts";
import type { Meeting } from "#generated/Meeting.ts";
import { read } from "#lib/api.ts";
import { signedIn } from "#lib/session.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ parent, fetch }) => {
  const { me } = await signedIn(parent);
  if (me.may.start_setup) return { manual: (await read<{ offices: CatalogOffice[] }>(fetch, "/api/setup/initial")).offices, meetings: [] };
  return { manual: null, meetings: me.may.read_board ? await read<Meeting[]>(fetch, "/api/meetings") : [] };
};
