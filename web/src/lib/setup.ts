/**
 * Entering the church's setup: the first one, which the developer enters
 * with no vote, and every later vote of the church, which the clerk or the
 * first elder records. The clerk reads from the nominating committee's
 * report, which lists offices, so the editor goes office by office; the
 * review regroups the change by person.
 */
import type { CatalogOffice } from "#generated/CatalogOffice.ts";
import type { Change } from "#generated/Change.ts";
import type { Charge } from "#generated/Charge.ts";
import type { NewCharge } from "#generated/NewCharge.ts";
import type { Setup } from "#generated/Setup.ts";
import { fold } from "./format";

/** What the editor starts from: the church as it stands, or the bare manual for a first setup. */
export type Base = {
  first: boolean;
  church: string;
  year_starts: number;
  latest: number;
  offices: CatalogOffice[];
  hidden: CatalogOffice[];
  charges: Charge[];
  serving: number[];
  church_year: number | null;
};

export function baseFromSetup(setup: Setup): Base {
  return {
    first: false,
    church: setup.church,
    year_starts: setup.year_starts,
    latest: setup.latest,
    offices: setup.catalog.offices,
    hidden: setup.catalog.hidden,
    charges: setup.charges,
    serving: setup.serving,
    church_year: setup.church_year,
  };
}

export function baseFromManual(offices: CatalogOffice[]): Base {
  return { first: true, church: "", year_starts: 1, latest: 0, offices, hidden: [], charges: [], serving: [], church_year: null };
}

/** Someone the vote elects to an office. An empty name is a row not filled in. */
export type Row = { key: number; office: string; name: string; email: string };

export type NewOffice = { id: string; name: string; board_member: boolean };

/** Kept in the browser until it is saved, so a closed tab loses nothing. */
export type Draft = {
  /** The `latest` of the setup the draft was started against. */
  after: number;
  church: string;
  year_starts: number;
  hide: string[];
  restore: string[];
  release: number[];
  rows: Row[];
  added: NewOffice[];
  term_year: number;
  two_years: boolean;
  date: string;
  minute: string;
};

export const DRAFT_KEY = "mayordomo:borrador";

/** The church year today falls in, for a first setup whose month is still being chosen. */
export function yearFor(starts: number): number {
  const now = new Date();
  return now.getUTCMonth() + 1 >= starts ? now.getUTCFullYear() : now.getUTCFullYear() - 1;
}

export function freshDraft(base: Base): Draft {
  return {
    after: base.latest,
    church: base.church,
    year_starts: base.year_starts,
    hide: [],
    restore: [],
    release: [],
    rows: [],
    added: [],
    term_year: base.church_year ?? yearFor(base.year_starts),
    two_years: false,
    date: "",
    minute: "",
  };
}

/** An office the church adds, as the catalog lists it. */
export function asOffice(office: NewOffice, layer: string): CatalogOffice {
  return { ...office, page: null, approved_by: null, variant_of: null, responsibilities: [], layer };
}

export function slug(text: string): string {
  return fold(text)
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
}

/** Everyone the editor knows by name, with an email when one was written: for suggesting names and filling in emails. */
export function knownPeople(base: Base, draft: Draft): Map<string, string> {
  const known = new Map<string, string>();
  for (const c of base.charges) known.set(c.holder.name, c.holder.email ?? known.get(c.holder.name) ?? "");
  for (const r of draft.rows) if (r.name.trim()) known.set(r.name.trim(), r.email.trim() || known.get(r.name.trim()) || "");
  return known;
}

/** The change the draft amounts to. `isUsed` says which offices the draft leaves in use. */
export function toChange(base: Base, draft: Draft, isUsed: (office: string) => boolean): Change {
  const hidden = new Set(draft.hide);
  // A hidden office keeps no holders, so hiding it ends their charges.
  const release = base.charges.filter((c) => draft.release.includes(c.id) || hidden.has(c.office)).map((c) => c.id);
  // A name written once with its email and again without it is one person.
  const known = knownPeople(base, draft);
  const elect: NewCharge[] = draft.rows
    .filter((r) => r.name.trim() !== "" && isUsed(r.office))
    .map((r) => ({
      office: r.office,
      holder: { name: r.name.trim(), email: r.email.trim() || known.get(r.name.trim()) || null },
      term: { start_year: draft.term_year, length: draft.two_years ? "two_years" : "one_year", extended: false },
    }));
  const church = draft.church.trim();
  return {
    church: base.first || church !== base.church ? church : null,
    year_starts: base.first || draft.year_starts !== base.year_starts ? draft.year_starts : null,
    catalog: { offices: draft.added.map((o) => asOffice(o, "")), hide: draft.hide, restore: draft.restore, board_agenda: null },
    elect,
    release,
  };
}

/** Why the change can't be saved, or null. */
export function refusal(base: Base, draft: Draft, change: Change, officeName: (id: string) => string): string | null {
  if (!draft.church.trim()) return "Falta el nombre de la iglesia.";
  const nothing =
    change.church === null &&
    change.year_starts === null &&
    change.elect.length === 0 &&
    change.release.length === 0 &&
    change.catalog.offices.length === 0 &&
    change.catalog.hide.length === 0 &&
    change.catalog.restore.length === 0;
  if (nothing) return "No hay cambios que guardar.";
  // Re-electing someone for a later year is a new term; for the same year it would hold the office twice.
  const twice = change.elect.find((e) =>
    base.charges.some(
      (c) =>
        c.office === e.office &&
        c.term.start_year === e.term.start_year &&
        !change.release.includes(c.id) &&
        (c.holder.email ? c.holder.email === e.holder.email : c.holder.name === e.holder.name),
    ),
  );
  if (twice) return `${twice.holder.name} ya es ${officeName(twice.office)} desde ${twice.term.start_year}.`;
  return null;
}
