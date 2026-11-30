# HotA lane — QUEUE archive

Finished tasks moved out of `QUEUE.md`, verbatim, newest first. Nothing here is a task.

## Finished

- *(done 2026-11-30, `hota/e34-t1b-t1c`; record in `docs/epics/E34-log.md`)* **T1b — The survey** `docs/rules/surveys/E34-hota.md`. Depends on: T1a (done: start from `docs/rules/surveys/E34-installation.md` §6's areas and `docs/exe/hota-map.toml`). Status: `ready` (next).
- *(done 2026-11-30, `hota/e34-t1b-t1c`; record in `docs/epics/E34-log.md`)* **T1c — The harness under HotA** (plain `h3hota.exe` under Wine). Depends on: T1a (done; the staging set in `E34-installation.md` §7). Status: `ready`.
- *(done 2026-11-30, `hota/e34-t1a`; record in `docs/epics/E34-log.md`)* **T1a — The installation and the reading's map.** Scope: HotA 1.8.1's identity in `installation.md`; `HotA.dat`'s layout, `HotA_lng.lod`'s tables against SoD's, `HotA.lod`'s encryption read from `HotA.dll` with a local decoder into `original-data/hota/` (its form shown at T1d), the map and `.h3t` formats listed; `HotA.dll`'s map (the patched `Heroes3.exe` functions, its own by area; the DLL's address file a `shared/` change). Acceptance: every HotA archive's entries listed locally; the decoder's output opens as LOD entries the game shows (a DEF, a PCX, a text table). Status: `ready` (next).
