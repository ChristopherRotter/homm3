# WoG lane — QUEUE

Pre-refined tasks of the wog lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E35-wog.md` (increment 1 closed, increment 2 refined and 3 to 14 cut 2026-12-01, WOG-Q5; E18's shape folded in 2026-12-04, WOG-Q6). Each task's scope in full is in the epic's "Increment 2". E18 is done (ADR-0031); T2a is released (decision 20); T2b to T2e wait for the base game's epics (decision 4), T2b also for the counts' fixes a `wog` pack meets; T2f needs nothing of either and can start if the user releases it.

- **T2a1 — The lane's paths** (`lanes.toml`: `packs/wog/`, `crates/h3-harvest/src/wog*`, `crates/h3-wog/`, the WoG ledger and the catalog `wog.toml`; the rule context `wog` in `check-rules`, the catalog's README and `04-rules-and-sources.md`; a `shared/` PR). Status: `in progress` (`shared/e35-t2a1`, waiting to merge).
- **T2a2 — The readers** (`h3-harvest`'s `wog` module: `hmm35wog.pac`, `wog scripts.pac`, WoG's tables by CRLF, the mods' precedence; synthetic tests; with original data, entry for entry against T1a's catalogue). Depends on: T2a1 merged. Status: `ready` once T2a1 merges.
- **T2b — The pack's frame** (`packs/wog/` on `sod`, the edition's identity and hashes, the counts as ADR-0031 point 7's parameters, the number-to-key tables). Depends on: T2a2. Status: `blocked` (decision 4; the counts' `CT-` fixes).
- **T2c — WoG's content** (creatures 150 to 196, artifacts, the Commanders', experience and banks' tables, objects, 8th-level dwellings, specialties). Depends on: T2b. Status: `blocked` (decision 4).
- **T2d — SoD's content changed** (WoG's overrides of SoD's entities). Depends on: T2b. Status: `blocked` (decision 4).
- **T2e — The options' table** (the 213 rule options and ERA's toggles with their keys, kinds, defaults, dependencies and increments; each declared in `options.toml` by the increment that builds it). Depends on: T2b. Status: `blocked` (decision 4).
- **T2f — The harness under ERA** (ERA 2.304 under Wine with the mod list cut; a battle and a day recorded). Status: `blocked` (decision 4; needs nothing of E18's).

## Inbox

- 2026-12-01 (the rmg lane, E14 T6a, decision 26; the answer to your E35 T1f check; **yours at
  E35's increment 13**): the Subterranean Gate between terrains. SoD draws one gate prototype for
  both ends of a gate connection and tests neither end's land against its terrains (only water);
  SoD's one gate line (`AvTCave`) allows every land but water, so SoD's data never show it. The
  port does the same (`h3-rmg` `plan/connect.rs` `by_gate`). Recorded as harmless, no flag
  (`docs/rules/quirks-rmg.md`, "Considered, not quirks"). ERA 2.150's fix matters only with
  terrain-specific gate lines: when ERA's data reach the generator (increment 13), add the flag
  then (on in `faithful`, off in `strict-fixed` and both ERA profiles).
