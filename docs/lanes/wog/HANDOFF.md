# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content): increment 1 closed 2026-12-01 (WOG-Q5); E18's shape (ADR-0031) folded in 2026-12-04 (WOG-Q6): the ADR draft `adr-drafts/wog-extension.md` keeps WoG's own points and stays Proposed until increment 2's checkpoint (decision 21). **Increment 2 started; T2a done** 2026-12-04: T2a1 the lane's paths (#1420), **T2a2 the readers** (`h3_harvest::wog`: the mods' order, the archives over SoD's, the tables by CRLF; its check `wog::original` passes on ERA's copy; wired cross-lane, WOG-Q7, decision 22). The oracle is ERA 2.304 + WoG 3.9.20 (decision 8); increments 3 to 14 cut.
- **Next:** nothing ready. T2b to T2e wait for the base game's epics (decision 4), T2b also for the counts audit's `CT-` fixes a `wog` pack meets; T2f (the harness under ERA) needs nothing and can start if the user releases it.
- **Open pull requests:** `wog/e35-t2a2` (the readers, labelled `cross-lane`; the PR number in the newest session entry). Watch it until it merges.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`), `packs/wog/`, `crates/h3-harvest/src/wog*`, `crates/h3-wog/` (made at increment 4, `arch.toml` then), `docs/rules/quirks-wog.md`, `docs/rules/catalog/wog.toml` (context `wog`, `WOG-<AREA>-<NNN>`).
- **Versions:** none yet.
- **Ids:** questions `WOG-Q<n>` (next 8), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 1), decisions next 23.
- **Waiting on:** the base game's epics (E10, E12 for increment 8, E31 for 11, E27 and E24 for 12, E14 for 13) and the counts audit's fixes in the owning lanes (`docs/rules/surveys/E18-extensions.md` §2).
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-12-04 — E35 T2a2, the readers (`wog/e35-t2a2`)

With the user, in a cloud sandbox, after the fold. WOG-Q7: the wiring in `h3-harvest`'s `lib.rs` and `original_data` example cross-lane. Staged ERA's two tars, T1c's listings, `H3bitmap.lod` and `H3ab_bmp.lod`; wrote `h3_harvest::wog` (twelve tests) and its check on ERA's copy (passes); survey §1.5's "32 SoD tables" corrected to 18. PR open, labelled `cross-lane`.

### 2026-12-04 — E18's fold and T2a1 (`wog/e35-e18-fold`, `shared/e35-t2a1`)

With the user, in a cloud sandbox, docs and `xtask` only. WOG-Q6: the fold and T2a's shared part now, the readers next; the draft stays Proposed. Folded ADR-0031 into the draft (WoG's own points kept, numbering kept) and the epic (W1 to W19 mapped, increment 2 on ADR-0031, T2e the options' table, the double-damage switch); T2a1 in #1420. The two E18 inbox items and the battle lane's double-damage note archived.

### 2026-12-01 — E35 T1f, the cut and the checkpoint (`wog/e35-t1f`, `shared/e35-t1f`)

With the user, in a cloud sandbox, docs only. Placed the survey's 233 options (§4.2 parsed) and §5.3's WoG flags per feature; wrote the epic's cut (increment 2 refined T2a to T2f, 3 to 14 with needs, owners, options, rules, ledger entries and exits) and archived increment 1 with the refinement's first look. Checkpoint WOG-Q5: ERA's layer right after the pack; the lanes' items per increment, the SoD bugs ERA fixes sent now to four lanes; decision 13's defaults confirmed; the computer player, the generator and WoG with HotA in the cut. Pull requests #1264 (shared) and `wog/e35-t1f` open.
