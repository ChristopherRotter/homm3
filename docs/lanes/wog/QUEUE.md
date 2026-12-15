# WoG lane — QUEUE

Pre-refined tasks of the wog lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E35-wog.md` (increment 1 closed, increment 2 refined and 3 to 14 cut 2026-12-01, WOG-Q5; E18's shape folded in 2026-12-04, WOG-Q6). Each task's scope in full is in the epic's "Increment 2". E18 is done (ADR-0031); T2a is done (2026-12-04: the paths, the readers); T2b to T2e wait for the base game's epics (decision 4), T2b also for the counts' fixes a `wog` pack meets; T2f needs nothing of either and can start if the user releases it.

- **T2b — The pack's frame** (`packs/wog/` on `sod`, the edition's identity and hashes, the counts as ADR-0031 point 7's parameters, the number-to-key tables; on `h3_harvest::wog`'s readers, T2a2 done 2026-12-04). Status: `blocked` (decision 4; the counts' `CT-` fixes).
- **T2c — WoG's content** (creatures 150 to 196, artifacts, the Commanders', experience and banks' tables, objects, 8th-level dwellings, specialties). Depends on: T2b. Status: `blocked` (decision 4).
- **T2d — SoD's content changed** (WoG's overrides of SoD's entities). Depends on: T2b. Status: `blocked` (decision 4).
- **T2e — The options' table** (the 213 rule options and ERA's toggles with their keys, kinds, defaults, dependencies and increments; each declared in `options.toml` by the increment that builds it). Depends on: T2b. Status: `blocked` (decision 4).
- **T2f — The harness under ERA** (ERA 2.304 under Wine with the mod list cut; a battle and a day recorded). Status: `blocked` (decision 4; needs nothing of E18's).

## Inbox

- 2026-12-15 (the town lane, E09 T91f, `town/e09-t91f`; **for E35's 8th level, nothing now**):
  L4's 8th level as a line of its own works through data: a level-8 creature compiles, the
  Legion's capacity is 8 (`TOWN_GROWTH_LEVELS`), and a `wog` pack's `[[town_override]]` appends
  the line and its dwelling to SoD's nine records (`creatures = [["<the 8th>"]]`,
  `[[town_override.building]]` with `dwelling = [8, 0]`, `requires` the upgraded level-7
  dwelling: E18 survey §3 (c)); proven by `synthetic-ext` appending a level-8 line to `vale`
  (`h3-pack-towns`' `the_expansion_s_appended_line_plays_through_the_part`). Eight lines of two
  steps are 16 indexes, inside the 32. WoG's 0x33 maps get their own `TownFormat` row in
  `h3-map`'s `import/town.rs`. Yours: the standard start's switch `town.starting_dwellings` (CT-85,
  your survey §5.2; the engine builds lines 1 and 2's base dwellings). A guild weights' patch
  (`TownPatch` patches the tavern's weights, not the guild's) and new building roles (CT-84) come
  with the first WoG content that needs them, with the town lane (`cross-lane`).

- 2026-12-06 (the adventure lane, E12 T4b, `adventure/e12-t4b`; **the answer to your WOG-Q5 (2),
  for E35's increment 3's ERA columns**): ERA's five SoD adventure fixes, each checked (E12
  decisions 31 to 35; records `E12-log.md`, T4b). (a), (b) the route's days (the stale maximum,
  the path length, the route's construction; the Stables' end): `ADV-QUIRK-71`
  (`quirk.adventure.route_slips`), amended: both ERA profiles off; which of the search's four
  slips ERA's route fix meets is not read. (c) a computer's University visit unmarked:
  `ADV-QUIRK-75`, not reproduced (no flag): the engine is ERA's already. (d) the Refugee Camp's
  Pikemen: no SoD defect (`random_creature_by_level` 0x4C92C0 read whole: both camp draws
  uniform over the allowed ids); most likely the extensions' own creature ranges (inferred): keep
  WoG's camp draw inside its ids at E35's creatures. (e) Uland's Advanced Wisdom: `ADV-QUIRK-76`,
  a content flag `quirk.content.uland_advanced_wisdom` (the user; HotA fixes it too), built by
  E12 T4c: both ERA profiles off.

- 2026-12-01 (the rmg lane, E14 T6a, decision 26; the answer to your E35 T1f check; **yours at
  E35's increment 13**): the Subterranean Gate between terrains. SoD draws one gate prototype for
  both ends of a gate connection and tests neither end's land against its terrains (only water);
  SoD's one gate line (`AvTCave`) allows every land but water, so SoD's data never show it. The
  port does the same (`h3-rmg` `plan/connect.rs` `by_gate`). Recorded as harmless, no flag
  (`docs/rules/quirks-rmg.md`, "Considered, not quirks"). ERA 2.150's fix matters only with
  terrain-specific gate lines: when ERA's data reach the generator (increment 13), add the flag
  then (on in `faithful`, off in `strict-fixed` and both ERA profiles).
