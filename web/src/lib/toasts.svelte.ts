/** Messages at the bottom of the screen that go away by themselves. */

type Toast = { id: number; message: string; kind: "error" | "ok" };

let next = 1;
export const toasts = $state<Toast[]>([]);

export function notify(message: string, kind: Toast["kind"] = "ok") {
  const id = next++;
  toasts.push({ id, message, kind });
  setTimeout(
    () => {
      const at = toasts.findIndex((t) => t.id === id);
      if (at >= 0) toasts.splice(at, 1);
    },
    kind === "error" ? 8000 : 4000,
  );
}

/** Runs `action` and shows what went wrong. */
export async function attempt(action: () => Promise<unknown> | unknown) {
  try {
    await action();
  } catch (e) {
    notify((e as Error).message, "error");
  }
}
