# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): M1 closed 2026-11-30 (HTA-Q2; `docs/epics/E34-archive.md`). **M2 is being built**, released whole by the user 2026-12-29 (decision 11, HTA-Q4): T2a (the readers), T2b (the pack's frame), T2c1 (creatures, skills, classes, heroes, artifacts) T2c2 (the three towns) T2c3a (dwellings, banks, warehouses) and **T2c3b (battlefields, obstacles) done**.
- **Next:** **T2c3c**, the other map objects and the map sizes (`QUEUE.md`, the epic's "M2"), then T2d, T2e.
- **Open pull requests**, a stack, all `cross-lane`, each on the one before: **#1844** `hota/e34-t2b` (T2b, on `master`, CI green), **#1849** `hota/e34-t2c1`, **#1850** `hota/e34-t2c2`, **#1851** `hota/e34-t2c3a` (changes a bound of the adventure part, ADV-BNK-001), **#1852** `hota/e34-t2c3b`. Watch them until merged. After a squash merge rebase the next (`git rebase --onto origin/master <old base head>`, force-push with lease), set its base to `master`, and so on up.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`), `packs/hota/`, `crates/h3-harvest/src/hota*` and `crates/h3-harvest/examples/hota*` (decision 9). HotA's rules and clients are built by the domain lanes (decision 4); `docs/exe/`'s files for `HotA.dll` are shared, the capture harness common.
- **Versions:** the pack's `version` is `harvest-1`.
- **Ids:** questions `HTA-Q<n>` (next 5), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 8), decisions next 13, survey items `HT-<n>` (next 73).
- **Waiting on other lanes:** nothing for M2.
- **Working agreement:** a checkpoint with the user per milestone; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7) or on the user's computer (`device_bash`; the Python tools run there in seconds).

## Recent sessions

### 2026-12-29 — M2 T2b to T2c3b: the frame, the content, the towns, the map's content (#1844, #1849 to #1852)

In a cloud clone, with the user at the start (HTA-Q4: M2 released, the cross-lane edits). `packs/hota/` harvested by `h3_harvest::hota` (`pack`, `numbers`, `content`, `towns`, `adventure`, `battlefields`; facts from code in its `gapfill.toml`) and checked against the installation: terrains, factions, the original numbers; creatures, skills, classes, heroes, artifacts; the three towns with Conflux's Vault of Ashes; dwellings, banks, warehouses, battlefields, obstacles. What the engine has no term for is named in the pack (HTA-STUB-1 to -7). A game with `hota` loads and plays (`h3-files`' `tests/hota.rs`). Records: `E34-log.md`.

### 2026-12-05 — M2 T2a2, the names (`hota/e34-t2a2`)

In a cloud clone, the reference listing made with `hota_lod.py` on the user's computer. `h3_harvest::hota::names` (the four rounds, `decode`, `check_decoded`) with synthetic tests; `hota_list lod` and `decode` equal the tool's listing and decoded bytes on 1.8.1 (4 180 named); `check_installation` names when the lists are staged (27 s). T2a done; the lane waits on the base game.

### 2026-12-04 — M2 T2a1, the containers read in Rust (`hota/e34-t2a1`, `shared/e34-t2a`)

In a cloud clone. The user released T2a and took the seam (HTA-Q3). `h3_harvest::hota`'s `dat` and `lod` readers with synthetic tests, `check_installation` in the `original_data` example, `examples/hota_list.rs`; on the staged 1.8.1 files equal to `hota_dat.py list` and `hota_lod.py list`'s first five columns. Decision 3 settled by E18; the inbox's four notes placed into T2b, T2c, T2e and archived.
