# HotA lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E34** (HotA's content, HotA 1.8.1 as its own edition): refined 2026-11-30 (HTA-Q1; `docs/epics/E34-hota.md`, decisions 1 to 5). **M1 T1a done** 2026-11-30 (`docs/rules/surveys/E34-installation.md`). **Next: T1b** (the survey; `QUEUE.md`), T1c beside it.
- **Open pull requests:** #1245 `shared/e34-hota-map` (`docs/exe/hota-map.toml`, the README's file row; merges first), then #1246 `hota/e34-t1a`. Watch both until merged.
- **Owns** (`lanes.toml`): E34's epic, surveys and experiments, this folder (with the reading tools in `tools/`). HotA's code and packs are built by the domain lanes after the base game (decision 4); `docs/exe/`'s files for `HotA.dll` are shared.
- **Versions:** none yet.
- **Ids:** questions `HTA-Q<n>` (next 2), quirks `HTA-QUIRK-<n>` (next 1), stubs `HTA-STUB-<n>` (next 1), decisions next 6.
- **Waiting on other lanes:** nothing for M1. E34's M2 waits for E18's shape (decision 3) and the base game's epics (decision 4).
- **Working agreement:** a checkpoint with the user per milestone; tokens first; HotA's installation `D:\Heroes3\HoMM 3 HotA` read-only; nothing of HotA's committed but findings, addresses, our names and harvested numbers (decision 1). Read in the cloud sandbox (staging set: `E34-installation.md` §7).

## Recent sessions

### 2026-11-30 — M1 T1a (`hota/e34-t1a`, `shared/e34-hota-map`)

The installation's files and hashes; `HotA.dat`'s and `HotA_lng.lod`'s layouts; `HotA.lod` found obfuscated, not encrypted (hashed names, xored numbers, plain zlib), with a decoder that names 78 % of it; `HotA.dll`'s 8 066 patches decoded and placed in 1 692 GOG functions. HotA runs on `h3hota.exe` (SoD 3.2's layout), not the GOG build: corrected in the epic, a trap in `TRAPS.md`. Facts in the lane's survey file rather than `installation.md` (the battle lane's).

### 2026-11-30 — E34 refined (`shared/e34-refined`)

A first look at the user's HotA 1.8.1 installation (the files, `HotA.dat`'s `HDAT` container, `HotA_lng.lod`'s 60 tables, `HotA.lod` encrypted, 69 maps of format 0x20), then four questions to the user (HTA-Q1). The epic was written and the lane opened.
