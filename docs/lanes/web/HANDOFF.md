# Web lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E21** (the web portal): **refined** (2026-12-21, WEB-Q1; `docs/epics/E21-web-portal.md`, decisions 1 to 8). M1 the open portal (T1 to T7, refined), M2 a ranked match through the web, M3 the operator's page (sketched). Nothing is built.
- **Next:** **M1 T1**, the skeleton (`QUEUE.md`): its CI job in a `shared/` pull request first.
- **Open pull requests:** the refinement's branch `claude/tender-volta-vs07os` (all four refinements; E28's #1751 and E22's #1752 merged into it), on its way to `master`: its pull request needs the label `cross-lane`.
- **Owns** (`lanes.toml`): `web/` (made at T1), E21's epic files, this folder.
- **Versions:** none yet. The portal is of its server's version (decision 8).
- **Ids:** questions `WEB-Q<n>` (next 2), quirks `WEB-QUIRK-<n>`, stubs `WEB-STUB-<n>` (next 1 each).
- **Waiting on other lanes:** the server lane for M1 T4 (`ReplayInfo`, the card's web address, the visitors' bound: its queue); T5's replay page needs it, the rest of M1 does not.
- **Working agreement** (a default; the user confirms it at T1): as the client lanes, a checkpoint with the user per milestone after a fresh reviewer agent, the agent deciding the inner structure; a dependency that ships, a change to another lane's paths and anything about keys or logins stops the line.

## Recent sessions

### 2026-12-21 — E21's refinement (`claude/tender-volta-vs07os`)

In a cloud clone, docs only: one of four sketches refined in the same session (with E22, E28, E32). The wire and the server read for what a page can use and what it lacks; four questions (WEB-Q1). The lane opened: `lanes.toml`, this folder.
