# HotA lane — QUEUE

Pre-refined tasks of the hota lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E34-hota.md` (M1 refined 2026-11-30, HTA-Q1). Each task's scope in full is in the epic's "M1".

- **T1a — The installation and the reading's map.** Scope: HotA 1.8.1's identity in `installation.md`; `HotA.dat`'s layout, `HotA_lng.lod`'s tables against SoD's, `HotA.lod`'s encryption read from `HotA.dll` with a local decoder into `original-data/hota/` (its form shown at T1d), the map and `.h3t` formats listed; `HotA.dll`'s map (the patched `Heroes3.exe` functions, its own by area; the DLL's address file a `shared/` change). Acceptance: every HotA archive's entries listed locally; the decoder's output opens as LOD entries the game shows (a DEF, a PCX, a text table). Status: `ready` (next).
- **T1b — The survey** `docs/rules/surveys/E34-hota.md`. Depends on: T1a. Status: `ready`.
- **T1c — The harness under HotA** (plain `h3hota.exe` under Wine). Depends on: T1a (the staging set). Status: `ready`.
- **T1d — The checkpoint with the user** (M2 refined, E18's HotA requirements handed over). Depends on: T1b, T1c. Status: `ready`.

## Inbox

(empty)
