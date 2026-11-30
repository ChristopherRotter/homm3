# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content): increment 1 in progress. **T1a to T1d done** 2026-11-30 (the survey `docs/rules/surveys/E35-wog.md`: §1 ERA 2.304, §2 the sources and WoG 3.58f, §3 the diff, §4 every feature and ERA fix; hashes in `E35-wog-era-2.304-files.tsv`, `E35-wog-3.58f-files.tsv`; records `E35-log.md`). **T1d's checkpoint** (WOG-Q3, decisions 8 to 11): the oracle is **ERA 2.304 + WoG 3.9.20**; ERA's fixes of SoD's bugs are **an ERA profile**; ERA's rule changes are **switches that take ERA's or HotA's variant**; the core, then every option. **Next: T1e**, the ADR draft and WoG's requirements for E18 (with E34's), then T1f.
- **Open pull requests:** **#1255** (`wog/e35-t1d`, T1d, docs only, with the hota lane's inbox note). Watch it until it merges.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`). WoG's code and packs are built after the base game's epics and E18, split between this lane and the owning lanes by T1e's ADR draft (decision 4).
- **Versions:** none yet.
- **Ids:** questions `WOG-Q<n>` (next 4), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 1), decisions next 12.
- **Waiting on the user:** T1e (the ADR draft's review).
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment and inside increment 1 at T1e; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-11-30 — E35 T1d, the survey and the checkpoint (`wog/e35-t1d`)

With the user, in a cloud sandbox. Staged ERA's tar, T1c's listings and 3.58f's `main1` to `main5`. Read the feature guide (3.58f's, unchanged in ERA), both dialogs' texts, the scripts' headers and ERA's changelog (its bug-fix plugin's ~150 entries); wrote the survey's §4 (17 core entries, 233 options, ERA's fixes against the ledgers). Checkpoint WOG-Q3: ERA 2.304 the oracle; an ERA profile; switches shared with HotA (the hota lane's inbox); the core, then every option.

### 2026-11-30 — E35 T1c, the diff (`wog/e35-t1c`)

Without the user, in a cloud sandbox. Staged ERA's tars and 3.58f's `main1` to `main5`, read `GrayFace/wog`'s `T1` for facts (decision 7), and diffed: the 14 tables field by field (WoG's records end at CRLF; the game plays `ZCrTrait.txt`), the scripts paired (ERA's number = 78 − classic), WoG's code sections matched by function through 3.58f's tracing ids, the hook tables, ERA's patches and debug maps (survey §3). Listings on the PC.

### 2026-11-30 — E35 T1b, sourcing WoG 3.58f (`wog/e35-t1b`)

The user's ERA link is the packaged build (tag 2.304 = the installation), the sources `ethernidee/era` and `GrayFace/wog` have no licence: WOG-Q2, read for facts only (decision 7), 3.58f sourced. The 3.58f installer failed on the user's Windows 10 and 7; the package was catalogued from its RAR parts instead (`unrar`, not `unar`). `h3wog.exe` shares `h3era.exe`'s patched 3.2 base byte for byte; 38 tables and 78 scripts compared at file level (survey §2).
