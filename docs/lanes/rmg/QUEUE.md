# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E14-original-map-generator.md` (increments 2 to 7 cut 2026-11-24, RMG-Q2; increments 1 to 6 closed, the last 2026-12-02, decision 32). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`) and the increment's exit criteria (a) to (f) (the epic, "Increments 2 to 7"). The design: ADR-0029 (`docs/adr/0029-original-map-generator.md`).

Increment 7 (the file and the game: the writer, a game on a generated map, the census), refined 2026-12-02 at increment 6's checkpoint (decision 32); the epic's "Increment 7's tasks" has each task's scope and output. In this order, about one session each:

- **T7a** — read first (code reading, docs only; the executable staged): WRT-007's object settings +0xC, the file's last fields; `rmg_write_map` and its bodies against `h3_map::writer` field by field, the final gap list; RMG-QUIRK-16, -21's description, -23 re-read; E18's counts-audit rows placed. Status: `ready`.
- **T7b** — the writer's gaps closed in `h3_map::writer` and `writer/town.rs` (`cross-lane`, the user's consent, decision 32). Status: after T7a.
- **T7c** — `h3_map::generated` (a `shared/` change for the edge `h3-map → h3-rmg` and the paths): the uncompressed `.h3m` equal on 25 of 25. Status: after T7b.
- **T7d** — a game on a generated map (read, import, `GameSetup`, the CLI; RMG-QUIRK-23). Status: after T7c.
- **T7e** — the census (RoE and AB oracle cases, port-only runs in both profiles, E18's audit rows, the benchmark). Status: after T7d.
- **T7f** — the closure (the client's and server's inboxes, README, BACKLOG, the checkpoints). Status: after T7e.

## Inbox

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "rmg": hard CT-88, CT-89; soft CT-90, CT-95, CT-97;
  ports CT-86, CT-87, CT-91 to CT-94, CT-96, CT-98 (O1 accepted: the ported generator keeps SoD's
  tables, keyed by content key, and refuses content it has no row for; HotA's generator is a port
  of its own, HT-62). Fixed with your current work (Q60 decision 4). **Decision 25:** a row whose file increment 6
  touches is fixed in passing; the rest, CT-88 and CT-89 among them, at increment 7.
  (b) `h3-pack-rmg`'s compile takes a profile only; the rmg part's `SwitchRegistry` (context
  `rmg`) comes with its first switch.
