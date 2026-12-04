# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 closed, M2 refined 2026-11-30, HTA-Q2). Each task's scope in full is in the epic's "M2". E18 is done (2026-12-01). T2a runs ahead of the base game (decision 10, HTA-Q3; T2a1 done); T2b to T2e wait for the base game's epics (decision 4).

- **T2a2 — The names** (`hota_lod.py`'s naming ported into `h3_harvest::hota`; `hota_list` prints the names; acceptance: `hota_lod.py list` whole on 1.8.1). Status: `ready` (next).
- **T2b — The pack's frame** (`packs/hota/` on `sod`, the edition's identity and hashes, the counts in E18's shape). Depends on: T2a2. Status: `blocked` (decision 4).
- **T2c — The new content** (§1's D items and the P items' data). Depends on: T2b. Status: `blocked` (decision 4).
- **T2d — SoD's content changed** (§2's D items, the overrides). Depends on: T2b. Status: `blocked` (decision 4).
- **T2e — The edition switched on, the inboxes filled** (M3 to M7 to their lanes). Depends on: T2c, T2d. Status: `blocked` (decision 4).

## Inbox

(empty)
