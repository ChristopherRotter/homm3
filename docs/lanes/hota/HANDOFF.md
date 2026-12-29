# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): M1 closed 2026-11-30 (HTA-Q2; `docs/epics/E34-archive.md`). **M2 is being built**, released whole by the user 2026-12-29 (decision 11, HTA-Q4): T2a (the readers), T2b (the pack's frame) and **T2c (the new content, T2c1 to T2c3c) done**.
- **Next:** **T2d**, SoD's content as HotA changes it (`QUEUE.md`, the epic's "M2"): the pack format needs override kinds it has not (a town record's building, the parameters), so first the format, in a `shared/` or `cross-lane` pull request; then T2e.
- **Open pull request:** `hota/e34-t2c3c` (T2c3c, on `master`, `cross-lane`), #PR#. #1844 and #1849 to #1852 merged 2026-12-29.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`), `packs/hota/`, `crates/h3-harvest/src/hota*` and `crates/h3-harvest/examples/hota*` (decision 9). HotA's rules and clients are built by the domain lanes (decision 4); `docs/exe/`'s files for `HotA.dll` are shared, the capture harness common.
- **Versions:** the pack's `version` is `harvest-1`.
- **Ids:** questions `HTA-Q<n>` (next 5), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 10), decisions next 13, survey items `HT-<n>` (next 73).
- **Waiting on other lanes:** nothing for M2.
- **Working agreement:** a checkpoint with the user per milestone; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7) or on the user's computer (`device_bash`; the Python tools run there in seconds).

## Recent sessions

### 2026-12-29 — M2 T2c3c: the other objects, the monoliths, the map sizes (`hota/e34-t2c3c`)

In a cloud clone. `hota::objects` with the gap-fill file's `[[object]]` rows, each checked against the map editor's line in `HotA.dat` (`mapeddescr0`): 29 objects (ten in the game's terms, nineteen named, HTA-STUB-9), monoliths to channels 11 and 24, `largest_map` 252. Engine (decision 12): that key, and an `empty` object visited from a neighbour. Record: `E34-log.md`.

### 2026-12-29 — M2 T2b to T2c3b: the frame, the content, the towns, the map's content (#1844, #1849 to #1852)

In a cloud clone, with the user at the start (HTA-Q4: M2 released, the cross-lane edits). `packs/hota/` harvested by `h3_harvest::hota` (`pack`, `numbers`, `content`, `towns`, `adventure`, `battlefields`; facts from code in its `gapfill.toml`) and checked against the installation: terrains, factions, the original numbers; creatures, skills, classes, heroes, artifacts; the three towns with Conflux's Vault of Ashes; dwellings, banks, warehouses, battlefields, obstacles. What the engine has no term for is named in the pack (HTA-STUB-1 to -8). A game with `hota` loads and plays (`h3-files`' `tests/hota.rs`). Records: `E34-log.md`.

### 2026-12-05 — M2 T2a2, the names (`hota/e34-t2a2`)

In a cloud clone, the reference listing made with `hota_lod.py` on the user's computer. `h3_harvest::hota::names` (the four rounds, `decode`, `check_decoded`) with synthetic tests; `hota_list lod` and `decode` equal the tool's listing and decoded bytes on 1.8.1 (4 180 named); `check_installation` names when the lists are staged (27 s). T2a done; the lane waits on the base game.
