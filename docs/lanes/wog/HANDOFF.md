# WoG lane — HANDOFF

Read after `docs/HANDOFF.md`. Budgets (`check-docs`: 10 000 bytes, three sessions; aim for 5 000): `docs/08-work-process.md`, "Keeping the start-of-session reading small". Tasks: `QUEUE.md`. Traps: `TRAPS.md`.

## Current state

- **E35** (WoG's content), **increment 2 (the pack) in progress**; the oracle is ERA 2.304 + WoG 3.9.20 (decision 8). Done: T2a the readers, **T2b the pack's frame, T2c1 WoG's creatures and T2c2 its artifacts** (2026-12-29): `packs/wog/` on `sod`, harvested by `h3-harvest --wog`, the edition pinned by hashes; 25 creatures with their numbers, town, level and flags, no abilities of WoG's code yet (`WOG-STUB-1`); 18 artifacts, without their effects (`WOG-STUB-2`), in the regular random draws (decision 24, a difference from ERA). A game with `wog` loads, plays and replays; no rule of WoG's is built.
- **Next: T2c3, the Commanders** (or T2c4 to T2f, all ready, in any order), then increment 2's checkpoint (decisions 23 and 24, WOG-Q10; the ADR draft `adr-drafts/wog-extension.md` is Proposed until then, decision 21).
- **Open pull requests:** `wog/e35-t2c2`'s (T2c2). Watch it until it merges.
- **Owns** (`lanes.toml`): E35's epic, surveys and experiments, this folder (ADR drafts in `adr-drafts/`), `packs/wog/`, `crates/h3-harvest/src/wog*`, `crates/h3-wog/` (made at increment 4, `arch.toml` then), `docs/rules/quirks-wog.md`, `docs/rules/catalog/wog.toml` (context `wog`, `WOG-<AREA>-<NNN>`).
- **Versions:** the pack's is the edition, `era-2.304`; no format of its own.
- **Ids:** questions `WOG-Q<n>` (next 11), quirks `WOG-QUIRK-<n>` (next 1), stubs `WOG-STUB-<n>` (next 3), decisions next 25.
- **Waiting on:** nothing for increment 2; increment 12 for E24's last task.
- **Original data:** on the PC in `original-data/wog/`: `era-2.304/` with its two tars and the installations' hashes, `3.58f/package/` (WoG 3.58f's package), `listings/` (T1c's listings and scratch tools, one tar); staging in `TRAPS.md`.
- **Working agreement:** a checkpoint with the user per increment; tokens first; the installations under `D:\Heroes3\` read-only (decision 6); nothing original committed (ADR-0009).

## Recent sessions

### 2026-12-29 — E35 T2c2, WoG's artifacts (`wog/e35-t2c2`)

The user: "continue work on E35". In a cloud sandbox with ERA's copy staged. Read how ERA hands out WoG's artifacts (its draw never does, WoGify swaps them in: survey §5.5) and asked how to keep them out of the engine's draws; the user's answer is to mix them in (decision 24, WOG-Q9). Harvested 18 artifacts; every value checked a second time by a script of its own. No other lane's file changed. Open for the checkpoint: WOG-Q10 (the creatures and WoGify's option 143 by the same principle).

### 2026-12-29 — E35 T2b and T2c1, the pack and WoG's creatures (`wog/e35-t2b`)

The user: "resume work on E35". In a cloud sandbox with ERA's copy staged. Built the pack and its harvest, read the creature records and ERA's flag changes (survey §5.4: no level 8, so no level count to wait for), checked every number a second time by a script of its own. Small cross-lane parts: `h3-harvest`'s `lib.rs` and `main.rs`, a test in `h3-files`, the packaging list, `packs/README.md`. The log has the record.

### 2026-12-04 — E35 T2a2, the readers (`wog/e35-t2a2`)

With the user, in a cloud sandbox, after the fold. WOG-Q7: the wiring in `h3-harvest`'s `lib.rs` and `original_data` example cross-lane. Staged ERA's two tars, T1c's listings, `H3bitmap.lod` and `H3ab_bmp.lod`; wrote `h3_harvest::wog` (twelve tests) and its check on ERA's copy (passes); survey §1.5's "32 SoD tables" corrected to 18. PR #1426, labelled `cross-lane`.
