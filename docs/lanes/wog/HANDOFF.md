# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content): increment 1 closed 2026-12-01 (WOG-Q5); **E18's shape (ADR-0031) folded in 2026-12-04** (WOG-Q6): the ADR draft `adr-drafts/wog-extension.md` keeps WoG's own points (numbers kept, the shared ones point to ADR-0031) and stays Proposed until increment 2's checkpoint (decision 21); the epic's increment 2 is on ADR-0031 (T2a cut into T2a1 and T2a2, T2e the options' table). **Increment 2 started:** T2a released (decision 20), **T2a1 done** (the lane's paths, the rule context `wog`). The oracle is ERA 2.304 + WoG 3.9.20 (decision 8); increments 3 to 14 cut (the epic's "How the building is cut").
- **Next:** **T2a2, the readers** (`h3-harvest`'s `wog` module), once #1420 merges: stage `original-data/wog/era-2.304.tar` and `-extra.tar` (`TRAPS.md`, "The PC and staging"). T2b to T2e wait for the base game's epics (decision 4), T2b also for the counts audit's `CT-` fixes; T2f needs nothing and can start if the user releases it.
- **Open pull requests:** **#1420** `shared/e35-t2a1` (the paths, the rule context, README's, BACKLOG's and the global HANDOFF's rows; merges first) and `wog/e35-e18-fold` (the fold, T2a1's record, docs only; its PR opened after #1420 merges). Watch both until they merge.
- **Owns** (`lanes.toml`, from #1420): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`), `packs/wog/`, `crates/h3-harvest/src/wog*`, `crates/h3-wog/` (made at increment 4, `arch.toml` then), `docs/rules/quirks-wog.md`, `docs/rules/catalog/wog.toml` (context `wog`, `WOG-<AREA>-<NNN>`).
- **Versions:** none yet.
- **Ids:** questions `WOG-Q<n>` (next 7), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 1), decisions next 22.
- **Waiting on:** the base game's epics (E10, E12 for increment 8, E31 for 11, E27 and E24 for 12, E14 for 13) and the counts audit's fixes in the owning lanes (`docs/rules/surveys/E18-extensions.md` §2).
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-12-04 — E18's fold and T2a1 (`wog/e35-e18-fold`, `shared/e35-t2a1`)

With the user, in a cloud sandbox, docs and `xtask` only. WOG-Q6: the fold and T2a's shared part now, the readers next; the draft stays Proposed. Folded ADR-0031 into the draft (WoG's own points kept, numbering kept) and the epic (W1 to W19 mapped, increment 2 on ADR-0031, T2e the options' table, the double-damage switch); T2a1 in #1420. The two E18 inbox items and the battle lane's double-damage note archived.

### 2026-12-01 — E35 T1f, the cut and the checkpoint (`wog/e35-t1f`, `shared/e35-t1f`)

With the user, in a cloud sandbox, docs only. Placed the survey's 233 options (§4.2 parsed) and §5.3's WoG flags per feature; wrote the epic's cut (increment 2 refined T2a to T2f, 3 to 14 with needs, owners, options, rules, ledger entries and exits) and archived increment 1 with the refinement's first look. Checkpoint WOG-Q5: ERA's layer right after the pack; the lanes' items per increment, the SoD bugs ERA fixes sent now to four lanes; decision 13's defaults confirmed; the computer player, the generator and WoG with HotA in the cut. Pull requests #1264 (shared) and `wog/e35-t1f` open.

### 2026-11-30 — E35 T1e, the ADR draft and the review (`wog/e35-t1e`, `shared/e35-t1e`)

With the user, in a cloud sandbox, docs only. Read ADR-0006, -0007, -0009, the packs' profiles, the seam's army and outcome types, E11's decision 4 and E34's §3 and §6; wrote the draft (13 points) and the survey's §5 (W1 to W19, 13 switches, the ERA profiles' flags; HTA-Q2's combined game taken in). Review WOG-Q4: two ERA profiles, flags for WoG's bugs, the switches by the packs' precedence (E18's), the split with `h3-wog`; the draft and §5 revised, the hota lane's inbox told. Pull requests #1261 (shared) and #1262 (lane) open.
