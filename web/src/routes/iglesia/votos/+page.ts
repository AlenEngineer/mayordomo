import type { Entry } from "#generated/Entry.ts";
import { read } from "#lib/api.ts";
import type { PageLoad } from "./$types";

export const load: PageLoad = async ({ fetch }) => ({ history: await read<Entry[]>(fetch, "/api/setup/history") });
