/** A row of "Para hacer". It comes only from the data, never from a hand-kept list. */
export type Todo = {
  title: string;
  detail: string;
  action?: { label: string; href: string } | { label: string; run: () => Promise<unknown> };
};
