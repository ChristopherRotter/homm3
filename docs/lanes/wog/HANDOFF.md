# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content): increment 1 in progress. **T1a, T1b and T1c done** 2026-11-30 (the survey's §1 ERA 2.304, §2 the sources and WoG 3.58f, §3 the diff, `docs/rules/surveys/E35-wog.md`; hashes in `E35-wog-era-2.304-files.tsv`, `E35-wog-3.58f-files.tsv`; records `E35-log.md`). **Next: T1d**, the survey of every feature and ERA fix and its checkpoint with the user (the oracle, the mod set, the fixes' classes, what is built); its leads are §3.4.
- **Open pull requests:** **#PR_T1C** (`wog/e35-t1c`, T1c, docs only). Watch it until it merges.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`). WoG's code and packs are built after the base game's epics and E18, split between this lane and the owning lanes by T1e's ADR draft (decision 4).
- **Versions:** none yet.
- **Ids:** questions `WOG-Q<n>` (next 3), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 1), decisions next 8.
- **Waiting on the user:** T1d (the oracle, the mod set, the fixes' classes), T1e (the ADR draft).
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment and inside increment 1 at T1b, T1d, T1e; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-11-30 — E35 T1c, the diff (`wog/e35-t1c`)

Without the user, in a cloud sandbox. Staged ERA's tars and 3.58f's `main1` to `main5`, read `GrayFace/wog`'s `T1` for facts (decision 7), and diffed: the 14 tables field by field (WoG's records end at CRLF; the game plays `ZCrTrait.txt`), the scripts paired (ERA's number = 78 − classic), WoG's code sections matched by function through 3.58f's tracing ids, the hook tables, ERA's patches and debug maps (survey §3). Listings on the PC.

### 2026-11-30 — E35 T1b, sourcing WoG 3.58f (`wog/e35-t1b`)

The user's ERA link is the packaged build (tag 2.304 = the installation), the sources `ethernidee/era` and `GrayFace/wog` have no licence: WOG-Q2, read for facts only (decision 7), 3.58f sourced. The 3.58f installer failed on the user's Windows 10 and 7; the package was catalogued from its RAR parts instead (`unrar`, not `unar`). `h3wog.exe` shares `h3era.exe`'s patched 3.2 base byte for byte; 38 tables and 78 scripts compared at file level (survey §2).

### 2026-11-30 — E35 T1a, the catalogue of ERA 2.304 (`wog/e35-t1a`)

Copied the WoG part of `D:\Heroes3\HoMM 3 WoG` (560 files, with Era Erm Framework and WoG Fix Lite beyond the scope) into `original-data/wog/era-2.304/`, hashed both installations, listed every archive and table, mapped the 92 scripts to the dialog's 216 options, and wrote the survey's §1. Main finding: `h3era.exe` is WoG's `H3WOG.EXE` on SoD 3.2's code (H3API's addresses), not on Complete's 4.0. `h3-formats` reads all 15 `.pac` archives and 80 tables. The battle lane's inbox got the identity lines and the E11 lead. Then T1b's start (`wog/e35-t1b`): the user's link `ERA-Projects/era-project-eng` is ERA's packaged build (tag 2.304 = the installation), the sources are `ethernidee/era` and `GrayFace/wog` without licences; WOG-Q2 (read for facts only; the user gets 3.58f's installer).
