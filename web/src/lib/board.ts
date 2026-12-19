/** The board's meetings: what each state and request is called, and the work they leave. */
import { invalidateAll } from "$app/navigation";
import type { Meeting } from "#generated/Meeting.ts";
import type { Request } from "#generated/Request.ts";
import { api } from "./api";
import { count, dayMonth } from "./format";
import type { Todo } from "./todo";

export const stateLabel = { draft: "Borrador, sin convocar", called: "Convocada", held: "Celebrada" } as const;
export const nextLabel = { draft: "Convocar", called: "Marcar como celebrada", held: null } as const;

export type RequestKind = Extract<Request, string> | "approve_expense";
export const requestLabel: Record<RequestKind, string> = {
  accept_report: "aceptar un informe",
  approve_plan: "aprobar un plan o actividad",
  approve_expense: "aprobar un gasto",
  recommend_to_church: "recomendar a la iglesia",
  other_decision: "otra decisión",
  inform: "solo informar",
};

export function requestText(request: Request): string {
  if (typeof request === "string") return requestLabel[request];
  const amount = request.approve_expense.amount;
  return amount === null ? requestLabel.approve_expense : `${requestLabel.approve_expense} de B/. ${amount}`;
}

export function advance(meeting: Meeting): Promise<void> {
  return api(`/api/meetings/${meeting.id}/advance`, "POST").then(() => invalidateAll());
}

/**
 * What the meetings leave to whoever runs the board: a draft to call (or, with
 * `agendaAt`, to open), and a meeting that passed but was never marked held.
 */
export function boardTodos(meetings: Meeting[], now: string, agendaAt?: string): Todo[] {
  return meetings.flatMap((m): Todo[] => {
    const title = `Junta del ${dayMonth(m.date)}`;
    if (m.state === "draft")
      return [
        {
          title,
          detail: `Sin convocar, con ${count(m.items.length, "punto", "puntos")}`,
          action: agendaAt ? { label: "Ver la agenda", href: agendaAt } : { label: "Convocar", run: () => advance(m) },
        },
      ];
    if (m.state === "called" && m.date < now)
      return [{ title, detail: "Ya pasó y sigue convocada", action: { label: "Marcar como celebrada", run: () => advance(m) } }];
    return [];
  });
}
