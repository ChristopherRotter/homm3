# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): refined 2026-11-30 (HTA-Q1; `docs/epics/E34-hota.md`, decisions 1 to 5). **M1 T1a to T1c done** 2026-11-30: the installation (`docs/rules/surveys/E34-installation.md`), the survey (`docs/rules/surveys/E34-hota.md`: 72 items HT-1 to HT-72, E18's requirements in §6), the harness under HotA (`clients/capture/hota-setup.sh`, the runbook's "HotA", recipes `hota-map`, `hota-town`, `hota-battle`). **Next: T1d** (the checkpoint with the user; `QUEUE.md`).
- **Open pull request:** **#1253** `hota/e34-t1b-t1c` (T1b and T1c, the harness's changes with them). Watch it until merged.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`). HotA's code and packs are built by the domain lanes after the base game (decision 4); `docs/exe/`'s files for `HotA.dll` are shared, the capture harness common.
- **Versions:** none yet.
- **Ids:** questions `HTA-Q<n>` (next 2), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 1), decisions next 6, survey items `HT-<n>` (next 73).
- **Waiting on other lanes:** nothing for M1. E34's M2 waits for E18's shape (decision 3) and the base game's epics (decision 4).
- **Working agreement:** a checkpoint with the user per milestone; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7).

## Recent sessions

### 2026-11-30 — M1 T1b and T1c (`hota/e34-t1b-t1c`)

T1b: `HotA.dat` unpacked and `HotA_lng.lod`'s tables diffed against SoD's (two new tools); the wiki's changelog and HotA's notes read; the survey lists 72 items by lane, class and room. HotA 1.8.1 has three towns (Bulwark too). T1c: HotA runs under Wine once `xdd.dll` answers a NULL `VirtualProtect` as Windows does (a Wine 9 bug) and loads into `h3hota.exe` (the run copy's import renamed); three recipes recorded twice, identical (the load moves with the clock; the map's animations masked; the main menu on HotA's own timer).

### 2026-11-30 — M1 T1a (`hota/e34-t1a`, `shared/e34-hota-map`)

The installation's files and hashes; `HotA.dat`'s and `HotA_lng.lod`'s layouts; `HotA.lod` found obfuscated, not encrypted (hashed names, xored numbers, plain zlib), with a decoder that names 78 % of it; `HotA.dll`'s 8 066 patches decoded and placed in 1 692 GOG functions. HotA runs on `h3hota.exe` (SoD 3.2's layout), not the GOG build: corrected in the epic, a trap in `TRAPS.md`. Facts in the lane's survey file rather than `installation.md` (the battle lane's).

### 2026-11-30 — E34 refined (`shared/e34-refined`)

A first look at the user's HotA 1.8.1 installation (the files, `HotA.dat`'s `HDAT` container, `HotA_lng.lod`'s 60 tables, `HotA.lod` encrypted, 69 maps of format 0x20), then four questions to the user (HTA-Q1). The epic was written and the lane opened.
