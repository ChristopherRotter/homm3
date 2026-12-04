# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): refined 2026-11-30 (HTA-Q1); **M1 closed** 2026-11-30 (HTA-Q2; `docs/epics/E34-archive.md`). E18 is done (2026-12-01): decision 3 settled (WoG's features absent on HotA's content at first). **M2 refined**; its **T2a done** 2026-12-05 ahead of the base game (decision 10, HTA-Q3): `h3_harvest::hota` reads `HotA.dat` and `HotA.lod` (T2a1) and names `HotA.lod`'s entries (T2a2, `names`), each equal to the tools on 1.8.1.
- **Next:** none ready. T2b to T2e wait for the base game's epics (decision 4; `QUEUE.md`); ask the user before starting one early.
- **Open pull requests:** **#1428** `hota/e34-t2a2` (T2a2; lane paths only). Watch it until merged.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`), `packs/hota/`, `crates/h3-harvest/src/hota*` and `crates/h3-harvest/examples/hota*` (decision 9). HotA's rules and clients are built by the domain lanes (decision 4); `docs/exe/`'s files for `HotA.dll` are shared, the capture harness common.
- **Versions:** none yet.
- **Ids:** questions `HTA-Q<n>` (next 4), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 1), decisions next 11, survey items `HT-<n>` (next 73).
- **Waiting on other lanes:** the base game's epics (E09, E10, E12, E31, E24) for T2b on.
- **Working agreement:** a checkpoint with the user per milestone; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7) or on the user's computer (`device_bash`; the Python tools run there in seconds).

## Recent sessions

### 2026-12-05 — M2 T2a2, the names (`hota/e34-t2a2`)

In a cloud clone, the reference listing made with `hota_lod.py` on the user's computer. `h3_harvest::hota::names` (the four rounds, `decode`, `check_decoded`) with synthetic tests; `hota_list lod` and `decode` equal the tool's listing and decoded bytes on 1.8.1 (4 180 named); `check_installation` names when the lists are staged (27 s). T2a done; the lane waits on the base game.

### 2026-12-04 — M2 T2a1, the containers read in Rust (`hota/e34-t2a1`, `shared/e34-t2a`)

In a cloud clone. The user released T2a and took the seam (HTA-Q3). `h3_harvest::hota`'s `dat` and `lod` readers with synthetic tests, `check_installation` in the `original_data` example, `examples/hota_list.rs`; on the staged 1.8.1 files equal to `hota_dat.py list` and `hota_lod.py list`'s first five columns. Decision 3 settled by E18; the inbox's four notes placed into T2b, T2c, T2e and archived.

### 2026-11-30 — M1 T1d, the checkpoint (`hota/e34-t1d`, `shared/e34-t1d`)

On the user's computer and in a cloud clone. The survey's count and E18's requirements summarised, the decoder shown (three decoded backgrounds; town codes added to its name search: 4 180 named). Four answers (HTA-Q2): E18 makes HotA and WoG playable together; plain HotA the reference and the not-built list confirmed; the building by layer; the hota lane harvests. M1 archived, M2 refined, the wog lane's inbox told, the BACKLOG and README in the shared PR.
