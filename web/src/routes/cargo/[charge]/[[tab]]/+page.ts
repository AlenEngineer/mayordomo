import { redirect } from "@sveltejs/kit";
import { hasPlan, PLAN_WORK, type PlanData, planWork, readHistory } from "#lib/plan.ts";
import { signedIn } from "#lib/session.ts";
import type { PageLoad } from "./$types";

export type DeskTab = "plan" | "responsabilidades" | "historial";

export const load: PageLoad = async ({ parent, params, fetch }) => {
  const { me, setup } = await signedIn(parent);
  const desk = me.desks.find((d) => d.charge.id === Number(params.charge));
  if (!desk || !setup) redirect(307, "/");
  const asked = params.tab === "plan" || params.tab === "responsabilidades" || params.tab === "historial" ? params.tab : null;
  const tab: DeskTab = asked === "plan" && !hasPlan(desk) ? "responsabilidades" : (asked ?? (hasPlan(desk) ? "plan" : "responsabilidades"));
  const reads = tab === "plan" ? planWork(desk).map((work) => PLAN_WORK[work](fetch)) : tab === "historial" ? [readHistory(fetch)] : [];
  const data: PlanData = Object.assign({ meetings: [], history: [] }, ...(await Promise.all(reads)));
  return { desk, setup, tab, ...data };
};
