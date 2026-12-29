# WoG lane — QUEUE

Pre-refined tasks of the wog lane, in order, then the inbox of discovered work. The task format, the runner/worker model and the `in progress` mark: `docs/08-work-process.md`, "Queues and long runs".

## Tasks

Epic: `docs/epics/E35-wog.md` (increment 2, the pack, in progress; 3 to 14 cut). Each task's scope in full is in the epic's "Increment 2". T2b onwards is released (decision 23, 2026-12-28). Done: T2a (2026-12-04), T2b and T2c1 (2026-12-29: `packs/wog/`, 25 creatures, `h3-harvest --wog`).

- **T2c2 — The artifacts** 141 to 143 and 146 to 160 into `packs/wog/core.toml`. First read which of them WoG's random draws hand out (the engine draws a pack's artifacts by their class): leads: eleven bounds in SoD's code go from 144 to 160 (`hooks-era.tsv`, value 0xA0: `S:48E5AF`, `S:4CF67C`, `S:4C2279`, `S:44C54B`, `S:44D1AA`, `S:4DC129` to `S:4DC31B`, `S:4DDFA6`); 146 to 155 (the Commanders') name no slot; 144, 145 and 161 to 170 are placeholders. Then the primary skills' table. Status: `ready`.
- **T2c3 — The Commanders** (`znpc00`, `znpc01`, the creatures 174 to 182; 183 to 191 are the defender's copies). Status: `ready`.
- **T2c4 — The experience tables** (`crexpbon`, `crexpmod`, `zcrexp`; levels 1 to 7 and single creatures). Status: `ready`.
- **T2c5 — The map's tables** (the banks, the objects' templates, the 8th level's dwellings, the specialties). Status: `ready`.
- **T2d — SoD's content changed**, what is left: Resurrection's chance in Necropolis' guild (10 → 0; needs a guild weights' patch, with the town lane), the object names. Status: `ready`.
- **T2e — The options' table** (the 213 rule options and ERA's toggles with their keys, kinds, defaults, dependencies and increments; each declared in `options.toml` by the increment that builds it). Status: `ready`.
- **T2f — The harness under ERA** (ERA 2.304 under Wine with the mod list cut; a battle and a day recorded). Status: `ready`.

The map import's table (increment 8, format 0x33): HotA's pack has it as `packs/hota/numbers.toml`, written by `h3_harvest::hota::numbers` from the packs' `# original id` (E34 T2b); make WoG's `numbers.toml` the same way, `wog::pack::numbers` then folding into that module (with the hota lane).

After them increment 2's checkpoint with the user: decision 23, the ADR draft's acceptance (decision 21).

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
  *(E35 T2b, 2026-12-29: WoG's 8th-level creatures are of level 7 in every table (survey
  `E35-wog.md` §5.4), so the appended line is a second line of level 7, as HotA's Factory has, not one
  of level 8.)*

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
