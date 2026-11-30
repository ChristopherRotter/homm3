# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): refined 2026-11-30 (HTA-Q1). **M1 closed** 2026-11-30 at its checkpoint (HTA-Q2; `docs/epics/E34-archive.md`): the installation, the survey (`docs/rules/surveys/E34-hota.md`, 72 items; E18's requirements in §6), the harness under HotA, the decoder (`tools/hota_lod.py`, 80 % named). **Decision 3 corrected:** E18 makes HotA and WoG playable together in one game. **M2 refined** (the `hota` pack, harvested by this lane: decision 9); T2a to T2e queued `blocked`.
- **Next:** nothing ready. M2 waits for E18's refinement (after E35's T1e hands WoG's requirements) and the base game's epics (decision 4). Then T2a (`QUEUE.md`).
- **Open pull requests:** **#1258** `hota/e34-t1d` and **#1257** `shared/e34-t1d` (T1d; the shared one first). Watch them until merged.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`); from M2's T2a also `packs/hota/` and `h3-harvest`'s `hota` module (decision 9). HotA's rules and clients are built by the domain lanes (decision 4); `docs/exe/`'s files for `HotA.dll` are shared, the capture harness common.
- **Versions:** none yet.
- **Ids:** questions `HTA-Q<n>` (next 3), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 1), decisions next 10, survey items `HT-<n>` (next 73).
- **Waiting on other lanes:** E18 (no lane yet; refined with the user after E35's T1e) and the base game's epics.
- **Working agreement:** a checkpoint with the user per milestone; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7) or on the user's computer (`device_bash`; the decoder runs there in seconds).

## Recent sessions

### 2026-11-30 — M1 T1d, the checkpoint (`hota/e34-t1d`, `shared/e34-t1d`)

On the user's computer and in a cloud clone. The survey's count and E18's requirements summarised, the decoder shown (three decoded backgrounds; town codes added to its name search: 4 180 named). Four answers (HTA-Q2): E18 makes HotA and WoG playable together; plain HotA the reference and the not-built list confirmed; the building by layer; the hota lane harvests. M1 archived, M2 refined, the wog lane's inbox told, the BACKLOG and README in the shared PR.

### 2026-11-30 — M1 T1b and T1c (`hota/e34-t1b-t1c`)

T1b: `HotA.dat` unpacked and `HotA_lng.lod`'s tables diffed against SoD's (two new tools); the wiki's changelog and HotA's notes read; the survey lists 72 items by lane, class and room. HotA 1.8.1 has three towns (Bulwark too). T1c: HotA runs under Wine once `xdd.dll` answers a NULL `VirtualProtect` as Windows does (a Wine 9 bug) and loads into `h3hota.exe` (the run copy's import renamed); three recipes recorded twice, identical (the load moves with the clock; the map's animations masked; the main menu on HotA's own timer).

### 2026-11-30 — M1 T1a (`hota/e34-t1a`, `shared/e34-hota-map`)

The installation's files and hashes; `HotA.dat`'s and `HotA_lng.lod`'s layouts; `HotA.lod` found obfuscated, not encrypted (hashed names, xored numbers, plain zlib), with a decoder that names 78 % of it; `HotA.dll`'s 8 066 patches decoded and placed in 1 692 GOG functions. HotA runs on `h3hota.exe` (SoD 3.2's layout), not the GOG build: corrected in the epic, a trap in `TRAPS.md`. Facts in the lane's survey file rather than `installation.md` (the battle lane's).
