# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content): **increment 1 closed** 2026-12-01 at T1f (WOG-Q5; its tasks in `E35-archive.md`, records in `E35-log.md`). The oracle is **ERA 2.304 + WoG 3.9.20** (decision 8); the ADR draft `adr-drafts/wog-extension.md` stays Proposed until E18's shape. **The cut** (the epic's "How the building is cut", decisions 16 to 19): increment 2 refined (T2a to T2f, the `wog` pack, the options, the harness under ERA), 3 to 14 cut: ERA's layer (3, right after the pack), the core (4 stack experience, 5 Commanders, 6 the new creatures, 7 the artifacts and the town's core, 8 the objects and WoGification after E12), the options (9 on by default, 10 the rest), the computer player (11), the clients (12), the generator (13), WoG with HotA (14). Every one of the 233 options is placed once.
- **Next:** nothing ready. T2a to T2f wait for E18's refinement and the base game's epics (decision 4); T2a's readers and T2f's harness need nothing of E18's and can start earlier if the user releases them.
- **Open pull requests:** **#1264** `shared/e35-t1f` (the README's and BACKLOG's rows, `lanes.toml`'s comment; merges first) and `wog/e35-t1f` (T1f, docs only, with the battle, adventure, rmg and ai inboxes' notes). Watch both until they merge.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`). From T2a (decision 15): `packs/wog/`, a `wog` module of `h3-harvest`, `h3-wog`, the WoG ledger `docs/rules/quirks-wog.md`, the catalog `wog.toml` (context `wog`).
- **Versions:** none yet.
- **Ids:** questions `WOG-Q<n>` (next 6), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 1), decisions next 20.
- **Waiting on:** E18's refinement (the shape; survey §5), the base game's epics (E10, E12 for increment 8, E31 for 11, E27 and E24 for 12, E14 for 13). **Sent at T1f:** the SoD bugs ERA fixes that no ledger holds, as checks for `faithful` (survey §5.3, "New flags"), to the battle, adventure, rmg and ai inboxes (decision 17).
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-12-01 — E35 T1f, the cut and the checkpoint (`wog/e35-t1f`, `shared/e35-t1f`)

With the user, in a cloud sandbox, docs only. Placed the survey's 233 options (§4.2 parsed) and §5.3's WoG flags per feature; wrote the epic's cut (increment 2 refined T2a to T2f, 3 to 14 with needs, owners, options, rules, ledger entries and exits) and archived increment 1 with the refinement's first look. Checkpoint WOG-Q5: ERA's layer right after the pack; the lanes' items per increment, the SoD bugs ERA fixes sent now to four lanes; decision 13's defaults confirmed; the computer player, the generator and WoG with HotA in the cut. Pull requests #1264 (shared) and `wog/e35-t1f` open.

### 2026-11-30 — E35 T1e, the ADR draft and the review (`wog/e35-t1e`, `shared/e35-t1e`)

With the user, in a cloud sandbox, docs only. Read ADR-0006, -0007, -0009, the packs' profiles, the seam's army and outcome types, E11's decision 4 and E34's §3 and §6; wrote the draft (13 points) and the survey's §5 (W1 to W19, 13 switches, the ERA profiles' flags; HTA-Q2's combined game taken in). Review WOG-Q4: two ERA profiles, flags for WoG's bugs, the switches by the packs' precedence (E18's), the split with `h3-wog`; the draft and §5 revised, the hota lane's inbox told. Pull requests #1261 (shared) and #1262 (lane) open.

### 2026-11-30 — E35 T1d, the survey and the checkpoint (`wog/e35-t1d`)

With the user, in a cloud sandbox. Staged ERA's tar, T1c's listings and 3.58f's `main1` to `main5`. Read the feature guide (3.58f's, unchanged in ERA), both dialogs' texts, the scripts' headers and ERA's changelog (its bug-fix plugin's ~150 entries); wrote the survey's §4 (17 core entries, 233 options, ERA's fixes against the ledgers). Checkpoint WOG-Q3: ERA 2.304 the oracle; an ERA profile; switches shared with HotA (the hota lane's inbox); the core, then every option.
