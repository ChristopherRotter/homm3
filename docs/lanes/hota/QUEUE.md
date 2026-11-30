# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 closed, M2 refined 2026-11-30, HTA-Q2). Each task's scope in full is in the epic's "M2". All wait for E18's refinement (the counts as parameters, the slots of an extension's primitives and switches; decision 3) and the base game's epics (decision 4).

- **T2a — The readers and the lane's paths** (`lanes.toml`: `packs/hota/` and `h3-harvest`'s `hota` module, a `shared/` PR; `hota_dat.py` and `hota_lod.py` ported, synthetic tests). Status: `blocked` (E18, decision 4).
- **T2b — The pack's frame** (`packs/hota/` on `sod`, the edition's identity and hashes, the counts in E18's shape). Depends on: T2a. Status: `blocked` (E18, decision 4).
- **T2c — The new content** (§1's D items and the P items' data). Depends on: T2b. Status: `blocked` (E18, decision 4).
- **T2d — SoD's content changed** (§2's D items, the overrides). Depends on: T2b. Status: `blocked` (E18, decision 4).
- **T2e — The edition switched on, the inboxes filled** (M3 to M7 to their lanes). Depends on: T2c, T2d. Status: `blocked` (E18, decision 4).

## Inbox

(empty)
