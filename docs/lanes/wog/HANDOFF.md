# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content), **increment 2 (the pack) in progress**; the oracle is ERA 2.304 + WoG 3.9.20 (decision 8). Done: T2a the readers, **T2b the pack's frame and T2c1 WoG's creatures** (2026-12-29): `packs/wog/` on `sod`, harvested by `h3-harvest --wog`, the edition pinned by hashes; 25 creatures with their numbers, town, level and flags, no abilities of WoG's code yet (`WOG-STUB-1`). A game with `wog` loads, plays and replays; no rule of WoG's is built.
- **Next: T2c2, the artifacts** (`QUEUE.md` has the leads); then T2c3 to T2f in any order, all ready (decision 23: decision 4's epics are done), then increment 2's checkpoint (the ADR draft `adr-drafts/wog-extension.md` is Proposed until then, decision 21).
- **Open pull requests:** none yet: `wog/e35-t2b` (T2b, T2c1) is pushed and checked; it waits for the user's consent to its cross-lane parts (WOG-Q8), then open it labelled `cross-lane`.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`), `packs/wog/`, `crates/h3-harvest/src/wog*`, `crates/h3-wog/` (made at increment 4, `arch.toml` then), `docs/rules/quirks-wog.md`, `docs/rules/catalog/wog.toml` (context `wog`, `WOG-<AREA>-<NNN>`).
- **Versions:** the pack's is the edition, `era-2.304`; no format of its own.
- **Ids:** questions `WOG-Q<n>` (next 9), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 2), decisions next 24.
- **Waiting on:** nothing for increment 2; increment 12 for E24's last task.
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-12-29 — E35 T2b and T2c1, the pack and WoG's creatures (`wog/e35-t2b`)

The user: "resume work on E35". In a cloud sandbox with ERA's copy staged. Built the pack and its harvest, read the creature records and ERA's flag changes (survey §5.4: no level 8, so no level count to wait for), checked every number a second time by a script of its own. Small cross-lane parts: `h3-harvest`'s `lib.rs` and `main.rs`, a test in `h3-files`, the packaging list, `packs/README.md`. The log has the record.

### 2026-12-04 — E35 T2a2, the readers (`wog/e35-t2a2`)

With the user, in a cloud sandbox, after the fold. WOG-Q7: the wiring in `h3-harvest`'s `lib.rs` and `original_data` example cross-lane. Staged ERA's two tars, T1c's listings, `H3bitmap.lod` and `H3ab_bmp.lod`; wrote `h3_harvest::wog` (twelve tests) and its check on ERA's copy (passes); survey §1.5's "32 SoD tables" corrected to 18. PR #1426, labelled `cross-lane`.

### 2026-12-04 — E18's fold and T2a1 (`wog/e35-e18-fold`, `shared/e35-t2a1`)

With the user, in a cloud sandbox, docs and `xtask` only. WOG-Q6: the fold and T2a's shared part now, the readers next; the draft stays Proposed. Folded ADR-0031 into the draft (WoG's own points kept, numbering kept) and the epic (W1 to W19 mapped, increment 2 on ADR-0031, T2e the options' table, the double-damage switch); T2a1 in #1420. The two E18 inbox items and the battle lane's double-damage note archived.
