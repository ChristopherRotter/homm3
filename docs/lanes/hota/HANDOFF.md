# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): M1 closed 2026-11-30 (HTA-Q2; `docs/epics/E34-archive.md`). **M2 (the `hota` pack) is built**, released whole by the user 2026-12-29 (decision 11, HTA-Q4): T2a (the readers), T2b (the pack's frame), T2c (the new content), T2d (SoD's content changed), T2e (the rules listed, the lanes' inboxes filled). Its exit holds (`E34-log.md`, `## M2 T2e`).
- **Next:** **M2's checkpoint with the user**: what is in the pack and what is named as not built (HTA-STUB-1 to -12); which of M3 to M7 is released, in which order. Recommended: M3 first (the adventure lane: nothing reads a HotA map yet), beside it M4's rules read already (luck, Shackles, starting armies and dwellings, map dwellings). After it M2 moves to `E34-archive.md` and the README's epic row to 2/2 (a `shared/` change).
- **Open pull requests, in merge order:** **#1872** `hota/e34-t2d2` (T2d2); **#1874** `hota/e34-t2d3` (T2d3, on #1872); **#1875** `hota/e34-t2e` (T2e, on #1874), all `cross-lane`. #1870 (T2d1) and #1871 (pack format v57) merged 2026-12-29. **A squashed or rebased one makes those above it conflict with their own changes:** merge `master` up the stack with `git merge-tree --write-tree --merge-base=<the merged branch's head>`, or merge #1875 alone, which holds all three.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`), `packs/hota/`, `crates/h3-harvest/src/hota*` and `crates/h3-harvest/examples/hota*` (decision 9). HotA's rules and clients are built by the domain lanes (decision 4); `docs/exe/`'s files for `HotA.dll` are shared, the capture harness common.
- **Versions:** the pack's `version` is `harvest-1`.
- **Ids:** questions `HTA-Q<n>` (next 5), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 13), decisions next 13, survey items `HT-<n>` (next 73).
- **Waiting on other lanes:** nothing. M3 to M7 are in their inboxes, each marked "not before the user's release".
- **Working agreement:** a checkpoint with the user per milestone; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7) or on the user's computer (`device_bash`; the Python tools run there in seconds).

## Recent sessions

### 2026-12-29 — M2 T2e: the rules listed, the inboxes filled (#1875)

Same session as T2d. HotA's column of E35's switch table read in `HotA.dll` (survey §3, "Read at M2 T2e"); the pack lists 21 changed rules by their proposed switches (HTA-STUB-12); seven inboxes. The hook reader missed 42 patches of a kind (`skip`), found and in `hota-map.toml` now (`TRAPS.md`).

### 2026-12-29 — M2 T2d: SoD's content changed (#1870 to #1872, #1874)

In a cloud clone, one session. `hota::creatures` and `hota::changes` compare HotA's tables of the game's names with what the packs below give (`hota::game`) and write the differences as overrides; what code changes is in the gap-fill file, read in the start-up routine that writes every table of the game (survey §2). Two leads of the survey were taken back by HotA itself. `hota::parts` does the same for the towns and the map's objects, on two new override kinds of their parts. HTA-STUB-10, -11. Records: `E34-log.md`.

### 2026-12-29 — M2 T2b to T2c3b: the frame, the content, the towns, the map's content (#1844, #1849 to #1852)

In a cloud clone, with the user at the start (HTA-Q4: M2 released, the cross-lane edits). `packs/hota/` harvested by `h3_harvest::hota` (`pack`, `numbers`, `content`, `towns`, `adventure`, `battlefields`; facts from code in its `gapfill.toml`) and checked against the installation: terrains, factions, the original numbers; creatures, skills, classes, heroes, artifacts; the three towns with Conflux's Vault of Ashes; dwellings, banks, warehouses, battlefields, obstacles. What the engine has no term for is named in the pack (HTA-STUB-1 to -8). A game with `hota` loads and plays (`h3-files`' `tests/hota.rs`). Records: `E34-log.md`.
