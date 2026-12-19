/**
 * A desk's Plan: the work its charge alone allows, one entry per permission,
 * each with what that work reads. The desk page loads the entries its desk
 * carries, so work that is not listed here is never loaded. A desk whose
 * charge carries none of them has no Plan tab.
 */
import type { Desk } from "#generated/Desk.ts";
import type { Entry } from "#generated/Entry.ts";
import type { May } from "#generated/May.ts";
import type { Meeting } from "#generated/Meeting.ts";
import { read } from "./api";

type Fetch = typeof fetch;
export type PlanData = { meetings: Meeting[]; history: Entry[] };

/** The church's recorded votes, which the clerk's Plan and every desk's Historial read. */
export const readHistory = async (fetch: Fetch): Promise<Partial<PlanData>> => ({ history: await read<Entry[]>(fetch, "/api/setup/history") });

export const PLAN_WORK = {
  run_board: async (fetch: Fetch): Promise<Partial<PlanData>> => ({ meetings: await read<Meeting[]>(fetch, "/api/meetings") }),
  record_votes: readHistory,
} satisfies Partial<Record<keyof May, (fetch: Fetch) => Promise<Partial<PlanData>>>>;

/** The Plan work a desk carries. */
export function planWork(desk: Desk): (keyof typeof PLAN_WORK)[] {
  return (Object.keys(PLAN_WORK) as (keyof typeof PLAN_WORK)[]).filter((work) => desk.may[work]);
}

export function hasPlan(desk: Desk): boolean {
  return planWork(desk).length > 0;
}
