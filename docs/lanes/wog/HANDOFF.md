# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content): increment 1 in progress. **T1a to T1e done** 2026-11-30 (the survey `docs/rules/surveys/E35-wog.md`: §1 ERA 2.304, §2 the sources and WoG 3.58f, §3 the diff, §4 every feature and ERA fix, §5 E18's requirements, the switches, the ERA profiles' flags; records `E35-log.md`). The oracle is **ERA 2.304 + WoG 3.9.20** (WOG-Q3). **The ADR draft** `adr-drafts/wog-extension.md` is reviewed (WOG-Q4, decisions 12 to 15): two ERA profiles `era-base` and `era-fixed`; flags for WoG's bugs ERA fixed (a WoG ledger); the switches by the packs' precedence, E18 to settle; the split with a pure crate `h3-wog`. It stays Proposed until E18's shape. **Next: T1f**, the cut (with the user).
- **Open pull requests:** `shared/e35-t1e` (ADR-0009 amendment 4, the vision) and `wog/e35-t1e` (T1e, docs only, with the hota lane's inbox note); numbers in the newest session entry. Watch both until they merge.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`). From increment 2 (decision 15): `packs/wog/`, a `wog` module of `h3-harvest`, `h3-wog`, the WoG ledger; the owning lanes build their rules from their inboxes.
- **Versions:** none yet.
- **Ids:** questions `WOG-Q<n>` (next 5), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 1), decisions next 16.
- **Waiting on the user:** T1f (the cut). **On other lanes:** E18's refinement (the draft's shared parts), the hota lane's T1d (HotA's switch column, its E18 requirements).
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment and inside increment 1 at T1f; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-11-30 — E35 T1e, the ADR draft and the review (`wog/e35-t1e`, `shared/e35-t1e`)

With the user, in a cloud sandbox, docs only. Read ADR-0006, -0007, -0009, the packs' profiles, the seam's army and outcome types, E11's decision 4 and E34's §3 and §6; wrote the draft (13 points) and the survey's §5 (W1 to W19, 13 switches, the ERA profiles' flags; HTA-Q2's combined game taken in). Review WOG-Q4: two ERA profiles, flags for WoG's bugs, the switches by the packs' precedence (E18's), the split with `h3-wog`; the draft and §5 revised, the hota lane's inbox told. In progress at the end: both pull requests open (numbers above once opened).

### 2026-11-30 — E35 T1d, the survey and the checkpoint (`wog/e35-t1d`)

With the user, in a cloud sandbox. Staged ERA's tar, T1c's listings and 3.58f's `main1` to `main5`. Read the feature guide (3.58f's, unchanged in ERA), both dialogs' texts, the scripts' headers and ERA's changelog (its bug-fix plugin's ~150 entries); wrote the survey's §4 (17 core entries, 233 options, ERA's fixes against the ledgers). Checkpoint WOG-Q3: ERA 2.304 the oracle; an ERA profile; switches shared with HotA (the hota lane's inbox); the core, then every option.

### 2026-11-30 — E35 T1c, the diff (`wog/e35-t1c`)

Without the user, in a cloud sandbox. Staged ERA's tars and 3.58f's `main1` to `main5`, read `GrayFace/wog`'s `T1` for facts (decision 7), and diffed: the 14 tables field by field (WoG's records end at CRLF; the game plays `ZCrTrait.txt`), the scripts paired (ERA's number = 78 − classic), WoG's code sections matched by function through 3.58f's tracing ids, the hook tables, ERA's patches and debug maps (survey §3). Listings on the PC.
