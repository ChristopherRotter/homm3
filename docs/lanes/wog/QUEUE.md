# WoG lane — QUEUE

Pre-refined tasks of the wog lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E35-wog.md` (increment 1 closed, increment 2 refined and 3 to 14 cut 2026-12-01, WOG-Q5). Each task's scope in full is in the epic's "Increment 2". The building waits for E18's refinement (the counts as parameters, the options' registry, the packs' ranking) and the base game's epics (decision 4); T2a's readers and T2f's harness need nothing of E18's shape and can start before it if the user releases them.

- **T2a — The lane's paths and the readers** (`lanes.toml`: `packs/wog/`, `h3-harvest`'s `wog` module, `h3-wog`, the WoG ledger and the catalog `wog.toml`; `arch.toml`; the rule context `wog`; a `shared/` PR, `cross-lane`; the readers of `hmm35wog.pac`, `wog scripts.pac` and WoG's tables, synthetic tests). Status: `blocked` (E18, decision 4).
- **T2b — The pack's frame** (`packs/wog/` on `sod`, the edition's identity and hashes, the counts in E18's shape, the number-to-key tables). Depends on: T2a. Status: `blocked` (E18, decision 4).
- **T2c — WoG's content** (creatures 150 to 196, artifacts, the Commanders', experience and banks' tables, objects, 8th-level dwellings, specialties). Depends on: T2b. Status: `blocked` (E18, decision 4).
- **T2d — SoD's content changed** (WoG's overrides of SoD's entities). Depends on: T2b. Status: `blocked` (E18, decision 4).
- **T2e — The options** (the 213 rule options and ERA's toggles registered, unbuilt ones refused). Depends on: T2b. Status: `blocked` (E18, decision 4).
- **T2f — The harness under ERA** (ERA 2.304 under Wine with the mod list cut; a battle and a day recorded). Status: `blocked` (decision 4; needs nothing of E18's).

## Inbox

(empty)
