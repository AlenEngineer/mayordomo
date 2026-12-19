# Design rules

Each line is a rule a change must keep. The design review reads this file (CONTRIBUTING.md,
review step), and a root cause's fix adds its line here when no check can enforce it
(CONTRIBUTING.md, "A root's fix"). A line marked **(check)** is enforced in CI once the fix of
the issue it cites lands; until then the review holds it. Each line cites the issue it came
from.

## Web

- An `/api` endpoint's path, method and success toast live in `lib/endpoints.ts`; nothing else
  names `/api/`. **(check)** [#54]
- Facts derived from the setup (who is the same person, who cannot sign in, the to-dos) are
  named functions in `lib/church.ts`; views and routes only render them. [#55]
- Every write the viewer triggers, from a button or a form, goes through one pending guard.
  **(check)** [#56]
- "Signed in" is owned by `routes/(app)/+layout.ts`, which returns `me: Viewer`; a page
  declares its own layout facts (such as its width) in its `load`. **(check)** [#57]
- A type with a runtime list or default is derived from that value (`as const`,
  `const x: T = …`), never written beside it. **(check)** [#58]
- What a view shows is `$derived` from the data it renders, never read back from the DOM; a
  consequence of a change is derived from the state it follows, never repeated in each
  handler. **(check, for the DOM half)** [#59]
- The text an officer reads is Spanish: either the server's `{error}` is Spanish, or the web
  maps each status to Spanish text in one place. [#61]
- Modules import each other as `#lib/…` and `#generated/…`, never by relative path.
  **(check)** [#62]

## Server

- The server's only way to fail a request is `ApiError`: no `unwrap`, `expect`, `panic!`,
  `unreachable!` or `todo!` outside tests, except under an `#[expect]` whose reason names the
  invariant. **(check)** [#70]
- A test's scratch files come from a guard that removes them on drop, never from
  `std::env::temp_dir()` directly. **(check)** [#63]

## Scripts and docs

- A script that starts a program takes that program's state from it (its pid, exit and
  output) and its settings from one exported variable, never from a copy. **(check, for the
  ports)** [#60]
- A script rejects an argument it doesn't know, with its usage and exit 2. [#64]
- The scripts need Linux and bash 5.1 or later, and each refuses a lower bash in its first
  lines. **(check)** [#67]
- An area defined by a kind of file is written as a pattern for that kind, not a list of
  where such files are. **(check)** [#65]
- Behaviour is described once, beside the code that does it; other docs point there. Each
  unit with its own manifest has its own line in the README's Layout. **(check, for Layout)**
  [#66]
