# RMG lane — QUEUE

Pre-refined tasks of the rmg lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E14-original-map-generator.md` (increments 2 to 7 cut 2026-11-24, RMG-Q2; increments 1 to 6 closed, the last 2026-12-02, decision 32). Every entry's acceptance includes the Definition of Done (`docs/05-testing.md`) and the increment's exit criteria (a) to (f) (the epic, "Increments 2 to 7"). The design: ADR-0029 (`docs/adr/0029-original-map-generator.md`).

Increment 7 (the file and the game: the writer, a game on a generated map, the census), refined 2026-12-02 at increment 6's checkpoint (decision 32); the epic's "Increment 7's tasks" has each task's scope and output. In this order, about one session each:

- **T7c2** — the objects: the template table as given, the order (decorations first), every body (the extra objects, the rewards, the identifiers): the uncompressed `.h3m` equal on 25 of 25 (`kept.txt`'s `h3m=`). Status: `ready` (T7c1 done 2026-12-03, decision 34).
- **T7c3** — the fixed sides: RMG-QUIRK-16's flag (`quirk.rmg.witch_hut_mask`, a registry position, the re-hash and the replays), RMG-QUIRK-21's description (`quirk.rmg.cosmetic` off: the chosen town's name, the humans counted). Status: after T7c2.
- **T7d** — a game on a generated map (read, import, `GameSetup`, the CLI; RMG-QUIRK-23). Status: after T7c.
- **T7e** — the census (RoE and AB oracle cases, port-only runs in both profiles, E18's audit rows, the benchmark). Status: after T7d.
- **T7f** — the closure (the client's and server's inboxes, README, BACKLOG, the checkpoints). Status: after T7e.

## Inbox

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18's shared core is built and ADR-0031 accepted (Q61).
  (a) **The counts audit's rows**, `docs/rules/surveys/E18-extensions.md` §2 "rmg": hard CT-88, CT-89; soft CT-90, CT-95, CT-97;
  ports CT-86, CT-87, CT-91 to CT-94, CT-96, CT-98 (O1 accepted: the ported generator keeps SoD's
  tables, keyed by content key, and refuses content it has no row for; HotA's generator is a port
  of its own, HT-62). Fixed with your current work (Q60 decision 4). **Decision 25:** a row whose file increment 6
  touches is fixed in passing; the rest, CT-88 and CT-89 among them, at increment 7. **Placed at
  T7a** (the epic, under "Increment 7's tasks"): CT-86 to CT-92, CT-95, CT-96 at T7e; no change
  CT-93, CT-94, CT-97, CT-98.
  (b) `h3-pack-rmg`'s compile takes a profile only; the rmg part's `SwitchRegistry` (context
  `rmg`) comes with its first switch.
