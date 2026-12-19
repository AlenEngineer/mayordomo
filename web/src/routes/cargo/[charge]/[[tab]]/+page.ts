import { redirect } from "@sveltejs/kit";
import type { Entry } from "#generated/Entry.ts";
import type { Meeting } from "#generated/Meeting.ts";
import { read } from "#lib/api.ts";
import { hasPlan } from "#lib/church.ts";
import { signedIn } from "#lib/session.ts";
import type { PageLoad } from "./$types";

export type DeskTab = "plan" | "responsabilidades" | "historial";

export const load: PageLoad = async ({ parent, params, fetch }) => {
  const { me, setup } = await signedIn(parent);
  const desk = me.desks.find((d) => d.charge.id === Number(params.charge));
  if (!desk || !setup) redirect(307, "/");
  const asked = params.tab === "plan" || params.tab === "responsabilidades" || params.tab === "historial" ? params.tab : null;
  const tab: DeskTab = asked === "plan" && !hasPlan(desk) ? "responsabilidades" : (asked ?? (hasPlan(desk) ? "plan" : "responsabilidades"));
  const [meetings, history] = await Promise.all([
    tab === "plan" && desk.may.run_board ? read<Meeting[]>(fetch, "/api/meetings") : [],
    tab === "historial" || (tab === "plan" && desk.may.record_votes) ? read<Entry[]>(fetch, "/api/setup/history") : [],
  ]);
  return { desk, setup, tab, meetings, history };
};
