# Web lane — QUEUE

Pre-refined tasks of the web lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E21-web-portal.md`; each task's scope in full is in its "M1", the exit after T7. No task needs the original's files or the user's machine.

- **T1 — The skeleton** (`web/`, one build command, the checks, the first Playwright test, the CI job, the ADR draft). Status: `ready`.
- **T2 — The protocol module** (`h3-protocol`'s checks on `wasm32`, the messages' types tested against Rust's frames). Depends on: T1. Status: `ready` after it.
- **T3 — The connection and the frame** (a connection per view, the pinned key, the error pages, the look). Depends on: T2. Status: `ready` after it.
- **T4 — The server's part**: the server lane's (its queue). Status: there.
- **T5 — The pages**, each with its Playwright test. Depends on: T3; the replays' page also on T4. Status: `ready` after them.
- **T6 — Serving it** (nginx and Caddy, the headers, the security doc's section, a `shared/` part). Depends on: T5.
- **T7 — The closure** (the suite whole, a reviewer agent, the checkpoint, M2 refined). Depends on: T4 to T6.

## Inbox

- 2026-12-22 (the map-client lane, E24 M8 T9, **#1765**, protocol v152; **for T3**): your `TRAPS.md`'s
  first line is no longer true: a connection in no game still closes 60 s after its hello
  (`lobby_timeout_ms`), but each `ListGames` puts that off, to at most an hour (`[limits]
  lobby_listing_ms`). A lobby page may keep its connection by asking again; it holds one of its
  address's places (8) meanwhile. Correct the line when you take this.
- 2026-12-21 (E22's refinement): `web/dist/` and the operator's page go into E22's archives, from your one build command; until M1 is there its script skips them. M3's listener needs an explicit setting to bind elsewhere than loopback (E22 M3, the container; in the epic).
- 2026-12-21 (E28's refinement, CLT-Q188): a player's client keeps no key unless "Stay logged in" is ticked, so M2's links may lead to a password prompt in the client first; the page's words must not promise an instant start.
