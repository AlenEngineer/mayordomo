/** The one way the page calls the server. */

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message);
  }
}

/** Signing in just failed, so going straight back could loop: the page says why and waits for a click. */
export class SignInFailed extends Error {}

/** A request from something the viewer did. */
export function api<T>(path: string, method = "GET", body?: unknown): Promise<T> {
  return request<T>(fetch, path, method, body);
}

/** A read from a page's load, with the `fetch` SvelteKit passes it. */
export function read<T>(loadFetch: typeof fetch, path: string): Promise<T> {
  return request<T>(loadFetch, path, "GET");
}

async function request<T>(fetch: typeof globalThis.fetch, path: string, method: string, body?: unknown): Promise<T> {
  const res = await fetch(path, {
    method,
    headers: body ? { "content-type": "application/json" } : undefined,
    body: body ? JSON.stringify(body) : undefined,
  });
  if (res.status === 401) {
    const failure = new URLSearchParams(location.search).get("login");
    if (failure) throw new SignInFailed(failure === "unverified" ? "Tu correo no está verificado." : "No se pudo iniciar sesión.");
    location.assign("/api/auth/login");
    // The page is leaving, so the caller must not go on.
    return new Promise<T>(() => {});
  }
  const data = await res.json().catch(() => null);
  if (!res.ok) throw new ApiError(data?.error ?? `${path}: ${res.status}`, res.status);
  return data as T;
}

/** Signing out ends the session at WorkOS too, which takes a navigation, not a fetch. */
export function signOut() {
  const form = document.createElement("form");
  form.method = "post";
  form.action = "/api/auth/logout";
  document.body.append(form);
  form.submit();
}
