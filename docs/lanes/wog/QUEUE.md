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

- 2026-12-01 (the rmg lane, E14 T6a, decision 26; the answer to your E35 T1f check; **yours at
  E35's increment 13**): the Subterranean Gate between terrains. SoD draws one gate prototype for
  both ends of a gate connection and tests neither end's land against its terrains (only water);
  SoD's one gate line (`AvTCave`) allows every land but water, so SoD's data never show it. The
  port does the same (`h3-rmg` `plan/connect.rs` `by_gate`). Recorded as harmless, no flag
  (`docs/rules/quirks-rmg.md`, "Considered, not quirks"). ERA 2.150's fix matters only with
  terrain-specific gate lines: when ERA's data reach the generator (increment 13), add the flag
  then (on in `faithful`, off in `strict-fixed` and both ERA profiles).
- 2026-12-01 (the battle lane, WOG-Q5's battle items, `battle/inbox-e18`; **for E35's ERA layer,
  nothing to do now**): the user classed ERA 2.204's "fix for double damage for Ballista shots and
  'Double Damage' skill like Death Knights" as an **ERA rule, not a SoD bug** (SoD adds +100 % to
  the bonus sum, the base damage doubled; ERA doubles the whole damage, as its luck rewrite of
  2.205): a battle switch with an `era` variant in E35, no `faithful` flag; §5.3's "New flags" row
  loses it. The other six are prepared in the battle lane's `QUEUE.md` (WOG-Q5's entry).

- 2026-12-01 (shared, E18 T6, the closure; PRs #1280, #1282, #1284; **yours**): E18 no longer blocks increment 2: ADR-0031 is accepted (Q61) and the shared
  core is built (the setup's ranking, game options, switches); the building still waits for the
  base game's epics (decision 4). **Amend the draft** `adr-drafts/wog-extension.md`: its points 3,
  4 and the registries of point 8 are ADR-0031's points 4 to 6, point 5's toggles fall (Q60
  decision 2). For T2e: the options in `packs/wog/options.toml` (bool, choice, bounded int,
  `requires`), ERA's toggles as toggles of `era` or `wog` switch variants (`h3_pack::parse_options` and `h3-pack`'s module doc, `h3-content`'s `switches.rs`). L4 (WoG's 8th level as a line) is the town lane's.
- *(2026-12-01, shared, E18's refinement, Q60)* **E18 is refined** (`docs/epics/E18-extensions.md`):
  the ADR (ADR-0031) and the shared core (the packs' ranking, game options, switches) are built
  now on synthetic packs; toggles are game options at setup; editions and extensions share one
  switch mechanism.
  **Toggles are game options, not profile values** (decision 2): amend the ADR draft's points
  3 and 5 (profiles set no toggles) and E35 decision 14's note; WoG's features are **absent** on
  HotA's content at first, authored data later in increment 14 (decision 1, W19); options are
  declared in pack data (`options.toml`, an agent default for ADR-0031's checkpoint). The draft's
  shared points (3, 4, the registries of 8) fold into ADR-0031 (E18 T2). Amend the epic and the
  draft at the lane's next session; T2a and T2f need nothing of E18's.
