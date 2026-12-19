/** The church as it stands: who serves, and the votes behind it. */
import type { Approval } from "#generated/Approval.ts";
import type { Charge } from "#generated/Charge.ts";
import type { Desk } from "#generated/Desk.ts";
import type { Entry } from "#generated/Entry.ts";
import type { May } from "#generated/May.ts";
import type { Setup } from "#generated/Setup.ts";
import type { Viewer } from "#generated/Viewer.ts";
import { andList, longDate, monthName } from "./format";

export function officeName(setup: Setup | null, id: string): string {
  return setup?.catalog.offices.find((o) => o.id === id)?.name ?? setup?.catalog.hidden.find((o) => o.id === id)?.name ?? id;
}

export function serving(setup: Setup): Charge[] {
  return setup.charges.filter((c) => setup.serving.includes(c.id));
}

/**
 * Whether the viewer may do `what` and no desk of theirs carries it: the
 * developer, who holds nothing. Only then does the work appear outside a desk.
 */
export function outsideDesks(me: Viewer, what: keyof May): boolean {
  return me.may[what] && !me.desks.some((d) => d.may[what]);
}

/**
 * The work a desk's Plan shows, one entry per permission a charge can carry:
 * the desk page loads and shows a block for each. A desk whose charge carries
 * none of them has no Plan tab.
 */
export const PLAN_WORK = ["run_board", "record_votes"] as const satisfies readonly (keyof May)[];

/** Whether a desk has a Plan, so its page opens there by default. */
export function hasPlan(desk: Desk): boolean {
  return PLAN_WORK.some((work) => desk.may[work]);
}

const bodyName = { church: "Voto de la iglesia", board: "Junta directiva" } as const;

/** What a stamp says: the body, the day and the minute. */
export function stampLines(approval: Approval): string[] {
  if (approval.kind === "initial") return ["Configuración inicial"];
  return [bodyName[approval.body], longDate(approval.date), approval.minute].filter((l): l is string => !!l);
}

/** What one recorded vote changed, a line each. With `office`, only the lines about that office. */
export function entryLines(setup: Setup, entry: Entry, office?: string): string[] {
  const name = (id: string) => officeName(setup, id);
  const about = (id: string) => office === undefined || id === office;
  const c = entry.change;
  const released = c.release.map((id) => setup.charges.find((ch) => ch.id === id)).filter((ch): ch is Charge => !!ch && about(ch.office));
  return [
    office === undefined && c.church !== null && `Nombre: ${c.church}`,
    office === undefined && c.year_starts !== null && `El año eclesiástico empieza en ${monthName(c.year_starts)}`,
    ...c.catalog.offices.filter((o) => about(o.id)).map((o) => `Oficio nuevo: ${o.name}`),
    ...c.catalog.hide.filter(about).map((id) => `Deja de usar: ${name(id)}`),
    ...c.catalog.restore.filter(about).map((id) => `Vuelve a usar: ${name(id)}`),
    office === undefined && c.catalog.board_agenda !== null && "Nueva agenda de la junta directiva",
    ...released.map((ch) => `Termina: ${ch.holder.name}${office === undefined ? `, ${name(ch.office)}` : ""}`),
    ...c.elect.filter((e) => about(e.office)).map((e) => `${name(e.office)}: ${e.holder.name} (desde ${e.term.start_year})`),
  ].filter((line): line is string => typeof line === "string");
}

/** Whether a vote touched the office `charge` holds. */
export function touches(setup: Setup, e: Entry, charge: Charge): boolean {
  return (
    e.change.elect.some((c) => c.office === charge.office) ||
    e.change.release.some((id) => setup.charges.find((c) => c.id === id)?.office === charge.office) ||
    e.change.catalog.hide.includes(charge.office) ||
    e.change.catalog.restore.includes(charge.office) ||
    e.change.catalog.offices.some((o) => o.id === charge.office)
  );
}

/** "3 elegidos y 1 termina", what a vote did in a few words. */
export function entrySummary(e: Entry): string {
  const c = e.change;
  const offices = c.catalog.offices.length + c.catalog.hide.length + c.catalog.restore.length;
  const parts = [
    c.elect.length > 0 && (c.elect.length === 1 ? "1 elegido" : `${c.elect.length} elegidos`),
    c.release.length > 0 && (c.release.length === 1 ? "1 termina" : `${c.release.length} terminan`),
    offices > 0 && (offices === 1 ? "1 cambio de oficios" : `${offices} cambios de oficios`),
    (c.church !== null || c.year_starts !== null) && e.approval.kind === "vote" && "datos de la iglesia",
  ].filter((p): p is string => typeof p === "string");
  return parts.length > 0 ? andList(parts) : "Sin cambios";
}

/** Serving charges grouped by person: by email, or by name for those without one. */
export function byPerson(charges: Charge[]): Charge[][] {
  const people = new Map<string, Charge[]>();
  for (const c of charges) {
    const key = c.holder.email ?? `nombre:${c.holder.name}`;
    people.set(key, [...(people.get(key) ?? []), c]);
  }
  return [...people.values()].sort((a, b) => a[0]!.holder.name.localeCompare(b[0]!.holder.name, "es"));
}
