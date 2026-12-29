# Quirks ledger: town lane

Known differences between the original game's behaviour and a clean design, in the town lane's rules (a town's record and setup, the derivations over it, the town on the map; E09). Classes, the decision guide and profiles are in `docs/04-rules-and-sources.md` §4; the entry template is in `docs/rules/quirks-ledger.md` (the battle lane's ledger). Ids are `TWN-QUIRK-<n>` (`docs/08-work-process.md`, "Lanes"); 1 to 4 are the quirk candidates T-1 to T-4 (E09 design note §19): E09 T7a1 entered 1 and 4, E09 T7b1 2 and 3 with the pool.

A candidate becomes an entry here only once it is confirmed for SoD (by an experiment, by original data, or by a code reading that a second look confirms). Until then it waits in its survey and the engine implements the clean behaviour. `exploit-fix` entries and those not reproduced need no confirmation.

## Entries

### TWN-QUIRK-1 — A random town's alignment byte past the colours
- Class: fix, no flag (the user, 2026-11-02, TWN-Q2, T-1: refused, typed; the epic's decision 12)
- Context / rules affected: town, the import of a random town (class 77; E09 T7a1), TWN-SET-002 (a random town's faction; E09 T7b)
- Original behavior: `load_town_body` (0x5019F0) reads SoD's alignment byte after the events and, for class 77, takes the chosen faction of the colour it names when that colour plays (0x5020AB). The byte is a signed index into the playable flags: a byte from 8 to 254 reads past the eight colours (up to 127 forward, 128 to 254 backward into other fields) and may take a faction from another table entry.
- Intended/expected behavior: the import refuses such a town with a typed error (`h3_map::ImportError::Alignment`, the object's index); `0xFF` is no alignment and 0 to 7 a colour.
- Impact: none on the shipped maps (the editor writes 0 to 7 or 255; no shipped map has another byte); a hand-edited map is refused rather than read past the table.
- Community status: VCMI 1.7.5's reader warns on 8 to 15 ("not as player", HotA) and on the rest ("corrupted") and keeps the town as the owner's or random (survey §2.5).
- Sources: code reading of `load_town_body` 0x5019F0 (E09 T1a1; survey `docs/rules/surveys/E09-towns.md` §2.3, §3 T-1).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-map/src/tests/towns.rs`, `a_random_towns_alignment_is_a_colour_or_none`
- Decided by / date: the user, 2026-11-02 (TWN-Q2; the epic's decision 12); entered by E09 T7a1, 2026-11-04

### TWN-QUIRK-2 — The starting-hero pick is not reserved
- Class: fix, no flag (the user, 2026-11-02, TWN-Q2, T-2: a state-corrupting bug; the epic's decision 12)
- Context / rules affected: town, TWN-SET-005 (the pool; E09 T7b1), TWN-SET-006 (the pick), TWN-SET-008 (a random hero)
- Original behavior: `new_game_heroes` marks a human's chosen hero (0x4BFF83), the map read's `hero_pool_init` (0x4C4E30) frees it again (0x4C4E6B), and neither `load_hero_body` nor `main_town_heroes` checks a choice before placing it. Another colour's random hero, or an earlier colour's main-town draw, can take the chosen hero, which is then placed a second time for its chooser: one hero type on two tiles and in two players' lists.
- Intended/expected behavior: each player's pick is taken by its colour in the pool before any draw (`h3_game`'s `HeroPool::new`), so no other colour's draw gives it; its first random hero takes it, and a pick no random hero took goes back free after the draws.
- Impact: none on the shipped maps' imports (the import picks nothing); a start where a colour picks and another colour can draw its faction's heroes no longer places one type twice.
- Community status: VCMI 1.7.5 reserves the choices before any draw (survey §4.7).
- Sources: code reading of `new_game_heroes`, `hero_pool_init` 0x4C4E30, `load_hero_body` and `main_town_heroes` 0x4CA040 (E09 T1a2; survey `docs/rules/surveys/E09-towns.md` §4.2, §4.3, §6 T-2).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/pool.rs`, `twn_quirk_2_a_pick_is_reserved_before_any_draw`
- Decided by / date: the user, 2026-11-02 (TWN-Q2; the epic's decision 12); entered by E09 T7b1, 2026-11-04

### TWN-QUIRK-3 — A random hero can take a later hero's type
- Class: fix, no flag (the user, 2026-11-02, TWN-Q2, T-3; the epic's decision 12)
- Context / rules affected: town, TWN-SET-005 (the pool; E09 T7b1), TWN-SET-008 (a random hero)
- Original behavior: a placed hero or a prisoner marks its type in the pool only when its body is read (`load_hero_body`), so a random hero earlier in the file can draw it when the map allows it; the later body then overwrites the type's record (`hero_setup` by type).
- Intended/expected behavior: every placed hero's and prisoner's type is taken in the pool before the random heroes are drawn (`h3_game`'s `HeroPool::new`, whatever the allowed set), as VCMI does.
- Impact: none on the shipped maps (no placed hero's or prisoner's type is allowed on its map, survey §4.2); a map that allows one never gets that type twice.
- Community status: VCMI 1.7.5 draws the random heroes after every object is read (survey §4.7).
- Sources: code reading of `load_hero_body` and `hero_pool_init` 0x4C4E30 (E09 T1a2; survey `docs/rules/surveys/E09-towns.md` §4.2, §4.4, §6 T-3).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/pool.rs`, `twn_quirk_3_a_random_hero_draws_no_later_placed_heros_type`
- Decided by / date: the user, 2026-11-02 (TWN-Q2; the epic's decision 12); entered by E09 T7b1, 2026-11-04

### TWN-QUIRK-4 — The start's draws' empty cases
- Class: fix, no flag (the user, 2026-11-02, TWN-Q2, T-4: typed; the epic's decision 12)
- Context / rules affected: town, TWN-SET-001 (the player's main town; E09 T7a1), TWN-SET-007 and TWN-SET-009 (the draw and the main town's hero; E09 T7b)
- Original behavior: `main_town_heroes` (0x4CA040) looks for the town whose position equals the main town's; when none matches, the town pointer stays null and is used. A draw with no free hero at all (`hero_draw_of_faction` 0x4BB400) calls `random_between(1, 0)` and reads below the list. A faction outside 0 to 8 draws from Castle's classes. A colour's Random over an empty set plays Castle without a draw (`random_allowed_faction` 0x5132D0; T-44, E09 T86, survey `E09-last-rules.md` §2, folded here by design note §163).
- Intended/expected behavior: each case is typed. The import refuses a main town whose position is no town's entrance (`h3_map::ImportError::MainTown`, the colour; E09 T7a1); a draw with nothing free fails typed (E09 T7b); the faction is always one of the ruleset's with a town record (the setup refuses a player's set holding another, `h3_game::GameSetupError::Choice`; E09 T7a2).
- Impact: none on the shipped maps (all 553 main towns match a town; 156 heroes); a malformed map or an exhausted pool fails typed instead of reading memory it should not.
- Community status: VCMI 1.7.5 throws when no hero is left (survey §4.7).
- Sources: code reading of `main_town_heroes` 0x4CA040 (read whole) and `hero_draw_of_faction` 0x4BB400 (E09 T1a2; survey `docs/rules/surveys/E09-towns.md` §4.4, §4.5, §6 T-4).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-map/src/tests/towns.rs`, `a_main_town_is_the_town_whose_entrance_the_header_names` (the import's case); `crates/h3-game/src/town/tests/pool.rs`, `the_draw_falls_back_to_every_free_type_then_fails` (the draw's, `GameSetupError::NoFreeHero`; E09 T7b1); `crates/h3-game/src/town/tests.rs`, `a_players_choice_is_among_its_factions_which_have_town_records` (Random over `FactionSet::EMPTY` refused, `GameSetupError::Choice`; T-44, E09 T87)
- Decided by / date: the user, 2026-11-02 (TWN-Q2; the epic's decision 12); entered by E09 T7a1, 2026-11-04

### TWN-QUIRK-5 — A custom set's horde leaves its dwelling standing
- Class: fix, no flag (the user, 2026-11-03, TWN-Q6, T-6; the epic's decision 29)
- Context / rules affected: town, TWN-SET-003 (the buildings at the start; E09 T6c), TWN-SIE-003 (the keep's count of a siege's turrets)
- Original behavior: `town_buildings_setup` (0x5C08C0) builds a custom set's buildings in id order through `town_build` (0x5BE930), which takes out of the standing set only what is standing when it builds. A horde (18 or 24) comes before the dwelling it supersedes (30 + its level, brought in by the horde's supersede set), so the dwelling's later build removes nothing: both stand. The same buildings built in play (the dwelling first, the horde then replacing it) leave the horde alone. The keep (`town_turret_count` 0x5BF4F0) counts one more structure in such a town, and the town screen draws both.
- Intended/expected behavior: the standing set is derived from the buildings ever built (`h3_towns::Town::standing`: those less every building an ever-built one supersedes), so a horde never leaves its dwelling standing, however it came to be built.
- Impact: gameplay-altering (small): a siege's keep has one structure more in a town whose map's custom set builds a horde (T7a's census counts the shipped maps' cases).
- Community status: unknown.
- Sources: code reading of `town_buildings_setup` 0x5C08C0 and `town_build` 0x5BE930, read whole (E09 T5b1; survey `docs/rules/surveys/E09-towns.md` §16.2, §16.5), read again 2026-12-28 for the inbox sweep: `town_build` puts the horde into the standing set +0x150 (0x5BE952), takes everything it supersedes out (0x5BE97F to 0x5BE9AB), then the dwelling 30 + level (0x5BE9CD to 0x5BE9F0), so in play the two never stand together (the horde 18 requires the Castle's 32); no hire tests the standing set (the Fort's list tests the ever-built set +0x158, 0x5DCE83; `recruit_dialog_init_town` 0x551560 tests neither). Observation: the recordings `town-hire-horde` and `hall-build-horde` show the Castle's 18 and 32 both standing, on `castle-horde`, whose town is a map's custom set; VCMI 1.7.5 keeps one set of built buildings and no standing set (survey §16.8).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-towns/src/setup/tests.rs`, `twn_quirk_5_a_custom_sets_horde_never_leaves_its_dwelling_standing`
- Decided by / date: the user, 2026-11-03 (TWN-Q6; decision 29)

### TWN-QUIRK-6 — A main town's hero is drawn over the town's visitor
- Class: fix, no flag (state-corrupting: two heroes on one tile, which AGENTS.md always fixes; quirk candidate T-7)
- Context / rules affected: town, TWN-SET-009 (the main town's hero; E09 T7b2b), TWN-SET-010 (a hero right of a town's entrance starts on it)
- Original behavior: `main_town_heroes` (0x4CA040) puts the main town's hero on the town's entrance (`town_hero_place` 0x5C13B0) without testing for a hero already there; a placed hero that `placed_heroes_setup` (0x4CAE10) moved onto the same entrance stays the town's visitor (+0x10, `hero_show`), the new hero is drawn over it on the same tile, and the guild's spells (0x5BE030) then go to that visitor, not to the new hero.
- Intended/expected behavior: the build refuses the setup: the adventure's check of the heroes' tiles refuses the main town's hero, whose id follows the setup's heroes, on a tile another hero stands on (`h3_game::GameSetupError::Adventure` with `SetupError::HeroTile` and `StandError::Occupied`).
- Impact: none on the shipped maps (no hero moved onto an entrance stands in a main town that generates a hero, survey §4.6; the census: all 156 maps that import build); a hand-made map with one is refused instead of starting with two heroes on one tile.
- Community status: VCMI 1.7.5 asserts that the tile is free when it places a starting hero.
- Sources: code reading of `main_town_heroes` 0x4CA040 and `placed_heroes_setup` 0x4CAE10 (E09 T1a2, read again in T7b2b; survey `docs/rules/surveys/E09-towns.md` §4.5, §4.6; `docs/exe/map.toml`).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/heroes.rs`, `twn_quirk_6_a_main_towns_hero_is_refused_on_a_visitors_entrance`
- Decided by / date: the agent, 2026-11-05 (state-corrupting, so fixed; the refusal proposed to the user at the task's start, the user told of it after the reading); entered by E09 T7b2b, 2026-11-05

### TWN-QUIRK-7 — A town event's bits past the map's slots
- Class: fix, no flag (a read past a table, which the engine never reproduces; quirk candidate T-9; the user, 2026-11-07, TWN-Q10, the epic's decision 51)
- Context / rules affected: town, TWN-EVT-003 (a town event's buildings; E09 T17b), TWN-SET-003 (the map's slots resolved through the faction)
- Original behavior: `town_events_apply` (0x5BFEB0) loops over the 44 masks of `building_bits` (0x66CD98, 8 bytes a building id, the loop's end its 0x160 bytes) and maps each set bit of the event through `map_building_ids` (0x6888C0) at faction × 41 + bit, a table of 41 entries a faction: the bits 41 to 43 would read the next faction's entries 0 to 2 (past the table for the Conflux, the last faction). The map has 41 slots; no shipped event sets those bits (survey `E09-construction.md` §10).
- Intended/expected behavior: a town event's buildings are its slots below the map's 41 (the import drops the higher bits by its format's table, `h3_map`'s `TownFormat::building_slots`, since E09 T91c; before it `h3_towns::SlotSet` dropped them, now a 64-slot engine capacity), each resolved through the town's own faction (`SlotSet::buildings`); the bits 41 to 47 build nothing.
- Impact: none on the shipped maps; a hand-made map setting those bits builds nothing instead of another faction's building.
- Community status: unknown; VCMI 1.7.5 reads the event's bits through the town's faction alone (survey §9).
- Sources: code reading of `town_events_apply` 0x5BFEB0, read whole (E09 T12b; survey `docs/rules/surveys/E09-construction.md` §8.3), the loop's bound and index read again by E09 T17b (0x5BFEF9 to 0x5BFF4C).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-towns/src/build.rs`, `twn_quirk_7_an_events_bits_past_the_maps_slots_build_nothing`; the import's drop: `crates/h3-map/src/tests/towns.rs`, `a_towns_buildings_garrison_name_and_events_are_the_maps`
- Decided by / date: the user, 2026-11-07 (TWN-Q10; decision 51); entered by E09 T17b, 2026-11-09

### TWN-QUIRK-8 — A town's 16-bit counts wrap
- Class: fix, no flag (state-corrupting: a count past 32 767 turns negative; quirk candidate T-10; fixed by proposal, the epic's decision 73, accepted at TWN-Q12 and TWN-Q14)
- Context / rules affected: town, TWN-GRO-001 (a dwelling's growth), TWN-GRO-005 (the first creatures); the week's growth, the month's doubling, the town events' creatures and the Portal's count to come (TWN-GRO-003, -004, -007, TWN-EVT-004; E09 T25b, T26a)
- Original behavior: a town's available creatures (+0x16, fourteen i16) are added to by the week (`town_week_growth` 0x5BFDD0) and the events, and doubled by a creature's month (`new_month` 0x4C8F40), without a cap: past 32 767 they wrap negative, and the town screen and the hire read the wrapped count. `town_dwelling_growth` (0x5BFB60) sums on an i16 too. Reachable only in very long games (survey `E09-growth.md` §13: a neutral town's level 1 with a Castle grows 14 a week).
- Intended/expected behavior: every count and every growth is held at `h3_towns::MAX_AVAILABLE` (32 767): sums in wider integers, then saturated; below the bound nothing differs. The Portal's count too.
- Impact: none below the bound (every shipped map's first months); a very long game keeps its counts at the bound instead of wrapping.
- Community status: unknown (survey §13 found no report; VCMI 1.7.5 and the wiki say nothing of the bound).
- Sources: code reading of `town_dwelling_growth` 0x5BFB60 and `town_week_growth` 0x5BFDD0 (E09 T21; survey `docs/rules/surveys/E09-growth.md` §1, §2, §13).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-towns/src/record.rs`, `twn_quirk_8_a_town_s_counts_saturate_at_the_bound`; `crates/h3-towns/src/growth/tests.rs`, `a_growth_is_held_at_the_bound`; `crates/h3-towns/src/week/tests.rs`, `a_week_s_count_is_held_at_the_bound_and_a_town_without_a_record_grows_nothing` and the month's doubling in `a_creature_s_month_doubles_its_creature_s_counts_after_the_week` (E09 T25b1)
- Decided by / date: the agent's proposal (decision 73), the user at TWN-Q12 and TWN-Q14, 2026-11-11; entered by E09 T25a, 2026-11-12

### TWN-QUIRK-9 — The Plague takes a neutral town's whole growth
- Class: fix-optional (the user, 2026-11-11, TWN-Q12, TD-14 and T-12: "fix-optional"; the epic's decision 70)
- Context / rules affected: town, TWN-GRO-004 (a town's month of growth; E09 T25b1), TWN-GRO-003 (the week a neutral town grows half)
- Original behavior: `new_month` (0x4C8F40) in the Plague takes each growing index's whole growth g (`town_dwelling_growth` 0x5BFB60, unhalved) off the count, at least 0, then halves it; the week before (`town_week_growth` 0x5BFDD0) added only g ÷ 2 to a town without an owner, so a neutral town keeps max(0, before − ⌈g ÷ 2⌉) ÷ 2 of its count before the week, an owned one half of it.
- Intended/expected behavior: with the flag off a town without an owner loses g ÷ 2 (what its week added), so every town keeps half of its count before the week.
- Impact: gameplay, small: a neutral town's creatures for the month after a Plague (a smaller population to fight or, once captured, to hire).
- Community status: VCMI 1.7.5 and the fandom page halve the count after the week for every town (refuted for the original by batch TWN-3's row 3).
- Sources: code reading of `new_month` 0x4C8F40 and `town_week_growth` 0x5BFDD0 (E09 T21; survey `docs/rules/surveys/E09-growth.md` §2, §3, §13 TD-14, T-12); batch TWN-3's row TWN-3-3 (`experiments/results/E09-batch-3a.md`, `-3a-run2.md`: N1 17 and 10 from 42 and 25 before the week; survey §17).
- Flag: `quirk.town.neutral_plague_full_growth` (registry position 40, E09 T24)
- Defaults: faithful = on (the whole growth), strict-fixed = off (half of the count before the week)
- Regression test: `crates/h3-towns/src/week/tests.rs`, `the_plague_takes_the_growth_then_halves` (on) and `twn_quirk_9_off_every_town_keeps_half_its_count_before_the_week` (off)
- Decided by / date: the user, 2026-11-11 (TWN-Q12; decision 70); the flag added by E09 T24; entered by E09 T25b1, 2026-11-12

### TWN-QUIRK-10 — A creature's month doubles the exact creature only
- Class: fix-optional (the user, 2026-11-11, TWN-Q12, TD-13 and T-13: "fix-optional flag"; the epic's decision 69)
- Context / rules affected: town, TWN-GRO-004 (a town's month of growth; E09 T25b1)
- Original behavior: `new_month` (0x4C8F40) in a creature's month doubles a growing index's count only when the index's creature is the month's: a base creature's month misses every town whose dwelling of that level is upgraded (its base index grows nothing, its upgrade's creature is another), and an upgrade's month doubles only upgraded dwellings.
- Intended/expected behavior: with the flag off the count doubles when the month's creature is either of the index's level's creatures (VCMI 1.7.5's rule): a Griffin's month doubles the Royal Griffins too.
- Impact: gameplay: every creature month with an upgraded dwelling of the month's base creature (most shipped maps' mid-game; survey §13).
- Community status: the wiki's growth page and VCMI's forum say the exact creature (an upgraded dwelling gets no bonus for its base creature's month); VCMI 1.7.5's code doubles the level.
- Sources: code reading of `new_month` 0x4C8F40 (E09 T21; survey `docs/rules/surveys/E09-growth.md` §3, §11, §13 TD-13); batch TWN-3's row TWN-3-1 (`experiments/results/E09-batch-3a.md`, `-3a-run2.md`: K1's Royal Griffins 47 kept, K2's Griffins 47 doubled to 94; survey §17).
- Flag: `quirk.town.creature_month_exact` (registry position 39, E09 T24)
- Defaults: faithful = on (the exact creature), strict-fixed = off (the level)
- Regression test: `crates/h3-towns/src/week/tests.rs`, `a_creature_s_month_doubles_its_creature_s_counts_after_the_week` (on) and `twn_quirk_10_off_a_creature_s_month_doubles_either_form_of_its_level` (off)
- Decided by / date: the user, 2026-11-11 (TWN-Q12; decision 69); the flag added by E09 T24; entered by E09 T25b1, 2026-11-12

### TWN-QUIRK-11 — A garrison hero without a stack does not defend
- Class: preserve, no flag: the rule in every profile (the user, 2026-11-02, TWN-Q2, T-5: the original's, built with increment 3; the epic's decision 12)
- Context / rules affected: town, TWN-VIS-001 (a step onto a town of another team), TWN-SIE-001 (who defends a siege), TWN-CAP-001 (the capture), GAM-BAT-003 (a garrison hero's battle's end; E09 T28b2)
- Original behavior: `town_defended` (0x5BDFE0) finds a town defended by a visitor (+0x10), else by a creature in its garrison hero's army (+0xC's +0x91) when one stands there, else by a creature in the town's own army (+0xE0): a garrison hero whose army is empty does not defend. The step then enters the town (§7.1's case 98), and `town_visit`'s undefended path (0x4AB0EE) sends that garrison hero back to the pool (0x4D9EC0 with 1, 0, as a hero that lost a battle; its artifacts with it), clears the town's garrison hero (−1) and captures the town: no battle, no experience, nothing taken. Such a hero comes from the town screen's dismissal of its last stack (a reader's comment) or from a defence its side won with creatures the battle made alone (the survivors stay in the army the battle was given, `adventure_battle` 0x4AD470, survey §9.3).
- Intended/expected behavior: the same (faithful in every profile): a garrison hero with an empty army does not defend; the first visitor of another team enters and captures its town, the hero back to the pool. The engine's bars keep a hero's last stack (`ArmyCommandError::LastStack`, ADV-ARM-004), so only the second way reaches it: a garrison hero that won its siege with no stack of its own left stays in its garrison with an empty army (`AdventureState::end_town_hero_battle`; a hero on the map leaves it, BAT-END-001).
- Impact: gameplay, small: a town held by a garrison hero that won with summoned creatures alone falls to the next visitor without a battle.
- Community status: VCMI 1.7.5's `CGTownInstance::armedGarrison` counts any garrison hero as armed (a battle against an empty army), but VCMI never leaves a garrison hero without a stack; the wiki is silent.
- Sources: code reading of `town_visit` 0x4AAFD0 (0x4AB0EE to 0x4AB19E; E09 T1b1, survey `docs/rules/surveys/E09-towns.md` §8.1 step 1, §10) and of `town_defended` 0x5BDFE0, read independently by E24 M3 T6a1 and T7b2 (`docs/exe/map.toml`) and checked again by E09 T28b2; VCMI 1.7.5 `lib/mapObjects/CGTownInstance.cpp` (`onHeroVisit`, `armedGarrison`), retrieved 2026-11-14.
- Flag: none (the rule in every profile)
- Defaults: faithful = the original's, strict-fixed = the original's
- Regression test: `crates/h3-game/src/town/tests/rows.rs`, `twn_quirk_11_a_garrison_hero_without_a_stack_does_not_defend`; `crates/h3-adventure/src/town/rows/tests.rs`, `a_garrison_hero_alone_defends_its_town_s_siege_with_its_own_army` (its last part) and `a_garrison_hero_s_battle_ends_in_its_town`
- Decided by / date: the user, 2026-11-02 (TWN-Q2; the epic's decision 12); entered by E09 T28b2, 2026-11-14

### TWN-QUIRK-12 — A leave's movement points over the cleared army
- Class: fix-optional (the user, 2026-11-16, TWN-Q18, T-16: "fix-optional flag, on in faithful"; the epic's decision 116)
- Context / rules affected: town, TWN-TAV-006 (a hero that leaves the game; built by E09 T38b1, the dismissal's leave by T38b2), GAM-BAT-003 and the capture's leave (amended by T38b1), TWN-TAV-004 (the replacement)
- Original behavior: `hero_leave_game` (0x4D9EC0) frees a hero that leaves without returning (a loss, a draw, the capture's leave, the dismissal), refills its spell points and its movement points, then puts one creature of its first starting stack into its emptied army: the refill runs while the seven slots are empty, so `hero_max_land_movement` (0x4E4990) starts from the empty slots' speed, 20, the land table's most (with the hero's Logistics and artifacts), whatever the one creature's speed.
- Intended/expected behavior: with the flag off the points left and the day's maximum are the land maximum of the one creature the hero keeps.
- Impact: gameplay, small: the points are seen only when the freed type is drawn as a replacement and hired in the same turn (a week's or a start's fill sets them again at the owner's turn start, design `E09-design.md` §68); such a hero walks with the table's most on its first day.
- Community status: the wiki is silent; VCMI 1.7.5 gives every tavern offer its movement at each day's start (survey `docs/rules/surveys/E09-tavern.md` §8, TD-20), its leave's points not read.
- Sources: code reading of `hero_leave_game` 0x4D9EC0 (E09 T32, the refill's order by T33a; survey `docs/rules/surveys/E09-tavern.md` §4; design `E09-design.md` §67); batch TWN-4's row TWN-4-4 (`experiments/results/E09-batch-4b.md`, `-4b-run2.md`: TWN-4-4b lost, its 1 Centaur with 2 000 points of 2 000; survey §14).
- Flag: `quirk.town.leave_points_over_cleared_army` (`LEAVE_POINTS_OVER_CLEARED_ARMY`, registry position 42, E09 T35b)
- Defaults: faithful = on (the cleared army's), strict-fixed = off (the one creature's)
- Regression test: `crates/h3-game/src/town/tests/hire/leave.rs`, `a_beaten_hero_leaves_with_one_creature_full_spell_points_and_its_land_maximum` (E09 T38b1; both settings: the test pack's `t:leave` on, `t:faithful` off; `h3_game`'s `town::leave` reads the flag)
- Decided by / date: the user, 2026-11-16 (TWN-Q18; decision 116); the flag added and the entry made by E09 T35b, 2026-11-16

### TWN-QUIRK-13 — The Thieves' Guild counts the backpacks' artifacts alone
- Class: fix-optional (the user, 2026-11-16, TWN-Q18, T-17: a `fix-optional` flag over the agent's `preserve`; the epic's decision 117)
- Context / rules affected: town, TWN-TAV-008 (the Thieves' Guild's rows; E09 T39b1)
- Original behavior: the Thieves' Guild's artifacts row (`thieves_guild_row_value` 0x5DEE70, at 0x5DEFF8) sums over a player's heroes on the map the backpack's count (`hero_backpack_count` 0x4D90C0) and `hero_worn_count` (0x4D9070) with argument 1, which counts nothing with that argument (its flag's test at 0x4D9090 skips every position; with 0, the tavern dialog's, it counts the worn artifacts but the spell book and the war machines): a hero's worn artifacts never count.
- Intended/expected behavior: with the flag off the row counts the worn and the backpack's artifacts (VCMI's).
- Impact: information only, no state touched: which player the row ranks first (batch TWN-4's TWN-4-7: one artifact in a backpack ranks above three worn).
- Community status: VCMI 1.7.5 counts the worn artifacts and the backpack's (survey `docs/rules/surveys/E09-tavern.md` §13); the wiki is silent.
- Sources: code reading of `thieves_guild_fill` 0x5DDA10, `thieves_guild_row_value` 0x5DEE70 and `hero_worn_count` 0x4D9070 (E09 T33b; survey `docs/rules/surveys/E09-tavern.md` §13, T-17); batch TWN-4's row TWN-4-7 (`experiments/results/E09-batch-4c.md`, `-4c-run2.md`: artifacts 1st Blue, one in a backpack against Red's three worn; survey §14).
- Flag: `quirk.town.guild_artifacts_by_backpacks` (`GUILD_ARTIFACTS_BY_BACKPACKS`, registry position 43, E09 T35b)
- Defaults: faithful = on (the backpacks alone), strict-fixed = off (the worn and the backpack's)
- Regression test: `crates/h3-game/src/town/tests/hire/thieves.rs`, `the_artifacts_row_counts_the_backpacks_alone_under_twn_quirk_13` (E09 T39b1: two worn rings against a charm in a backpack, both settings)
- Decided by / date: the user, 2026-11-16 (TWN-Q18; decision 117); the flag added and the entry made by E09 T35b, 2026-11-16

### TWN-QUIRK-14 — The Aurora Borealis teaches a spell the scenario bans
- Class: fix-optional (the user, 2026-11-20, TWN-Q31, T-18 with TD-26: the original's set, T-18 `fix-optional`; the epic's decision 169)
- Context / rules affected: town, TWN-GLD-004 (what a hero learns: the Aurora set, built by E09 T47a1; its learning, built by E09 T48a), GAM-SET-003 (the scenario's bans, read by the guild's draw and, with this flag off, by the Aurora set)
- Original behavior: `town_heroes_learn_spells` (0x5BE030), in a Conflux whose ever-built set holds the Aurora Borealis (building 26) and a Mage Guild, teaches a hero with a spell book every spell 0 to 69 of a level up to its learnable level that the town's banned set (+0xD4) does not hold, but 57 (Titan's Lightning Bolt); the map-wide bans (game +0x4A) are never tested there (0x5BE10C to 0x5BE172), so a spell the scenario bans is learned. The guild's draw (`town_setup_spells` 0x5BE600) and the random Shrines' draw read the map-wide bans; this path alone does not.
- Intended/expected behavior: with the flag off the scenario's bans are taken out of the Aurora set too (both bans respected; the town's banned spells and those granted by name only are out in both settings).
- Impact: gameplay, small: a map's intent broken, no state corrupted; reachable on a shipped map where a Conflux has the Grail building at the start (`The Great Race` bans 7 spells map-wide and has a random neutral town with the Grail building, a Conflux when it resolves to one; survey §1, §5), or once a Conflux's Grail is built (increment 7).
- Community status: VCMI 1.7.5's Aurora (`giveSpells`, `conflux.json`'s `auroraBorealis`) teaches the map's allowed spells and does not test the town's bans (survey `docs/rules/surveys/E09-guild.md` §7, §8 TD-26); the wiki says every spell "not banned", by whom unsaid.
- Sources: code reading of `town_heroes_learn_spells` 0x5BE030 (E09 T7b2b, again at T42a; survey `docs/rules/surveys/E09-guild.md` §5, T-18); batch TWN-5's row TWN-5-2 (`experiments/results/E09-batch-5a.md`, `-5a-run2.md`: the Expert in Wisdom at a Conflux with the Aurora and Mage Guild 1 learned 68 spells, every one of 0 to 69 but Implosion, the town's ban, and 57, Armageddon, the map's ban, among them; survey §21).
- Flag: `quirk.town.aurora_ignores_map_bans` (`AURORA_IGNORES_MAP_BANS`, registry position 44, E09 T45)
- Defaults: faithful = on (the scenario's bans not tested), strict-fixed = off (both bans respected)
- Regression test: `crates/h3-pack/src/tests.rs`, `the_harvested_flag_of_e09_increment_5` (the profiles, E09 T45); the rule's `crates/h3-towns/src/guild/tests.rs`, `twn_quirk_14_the_aurora_set_holds_the_scenario_s_bans_only_with_the_flag_on` (E09 T47a1: the scenario's ban in the set with the flag on, out of it with the flag off; the town's ban, the spell granted by name only and the creature ability out of it in both)
- Decided by / date: the user, 2026-11-20 (TWN-Q31; decision 169); confirmed by batch TWN-5 (E09 T44, TWN-5-2); the flag added and the entry made by E09 T45, 2026-11-20

### TWN-QUIRK-15 — The visitor-only trades
- Class: fix-optional (the user, 2026-11-24, TWN-Q35, TD-28 as the new candidate T-28; the epic's decision 202)
- Context / rules affected: town, the window's hero at a town (TWN-MKT-002, design §101 call 2) for the Artifact Merchants' purchase and sale (TWN-MKT-004, TWN-MKT-005), the Freelancer's Guild's creature sale (TWN-MKT-003) and the Blacksmith and the Ballista Yard (TWN-SMT-001); the rules come with E09 T58a, T58b and T59a
- Original behavior: the Artifact Merchants (building 17), the Freelancer's Guild (the Stronghold's 21, `town_freelancers_guild_trade`), the Blacksmith (16) and the Ballista Yard (the Stronghold's 22, the Castle's Blacksmith dialog) read only the town's visiting hero (+0x10): without one each shows GENRLTXT 274 ("only a visiting hero may use" the building) in an OK box and opens nothing (0x5E9D28, 0x5E9EAA, 0x5D1D4D to 0x5D1D8F); a garrison hero (+0xC) alone is never served, where the Mage Guild's spell book, the Magic University, the Skeleton Transformer and the Grail's build take it. The Marketplace still opens its resource screens and the transfer without a visitor.
- Intended/expected behavior: with the flag off the window's hero (and the Blacksmith's) is the visitor, else the garrison hero, as the town's other services take it.
- Impact: gameplay, small: a garrison hero must step out of the garrison to buy or sell an artifact, sell creatures or buy a war machine; no state corrupted.
- Community status: VCMI 1.7.5's server accepts a hero of the actor's on the entrance, the garrison hero included (its client passes the visitor, else the garrison hero); the wiki says "a visiting hero" (the merchants, the Ballista Yard) (survey `docs/rules/surveys/E09-trades.md` §10 TD-28).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §2, §4.2, T-28); batch TWN-6's row TWN-6-5 (`experiments/results/E09-batch-6a.md`, `-6a-run2.md`: with a garrison hero and no visitor the merchants, the Freelancer's Guild, the Blacksmith and the Ballista Yard each showed GENRLTXT 274 and opened nothing; the Marketplace opened screen 0 with only the transfer's button; survey §14).
- Flag: `quirk.town.visitor_only_trades` (`VISITOR_ONLY_TRADES`, registry position 54, E09 T55b)
- Defaults: faithful = on (the visitor only), strict-fixed = off (the visitor, else the garrison hero)
- Regression test: `crates/h3-pack/src/tests.rs`, `the_harvested_flags_of_e09_increment_6` (the profiles, E09 T55b); the rule's `crates/h3-game/src/town/tests/market.rs`, `the_garrison_hero_trades_only_with_the_visitor_only_flag_off` (E09 T58a1: the market window's hero; the Blacksmith's with E09 T59a)
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 202); confirmed by batch TWN-6 (E09 T54, TWN-6-5); the flag added and the entry made by E09 T55b, 2026-11-25

### TWN-QUIRK-16 — The Magic University teaches a school the scenario bans
- Class: fix-optional (the user, 2026-11-24, TWN-Q35, T-23 with TD-30, as T-18; the epic's decision 204)
- Context / rules affected: town, the Conflux's Magic University (TWN-UNI-001, E09 T59b1), GAM-SET-002 (the scenario's banned skills, read with this flag off)
- Original behavior: the Conflux's University offers Fire, Air, Water and Earth Magic (14 to 17, constants written into the dialog's buffer, 0x5D2F0A to 0x5D2F1F) and teaches them whatever the map bans: neither `university_slot_state` 0x5F0790, `university_slot_click` 0x5F0AC0, `university_learn` 0x5F0F60 nor `hero_learn_secondary_skill` 0x4E22D0 reads the map's banned skills. The map's University object draws its four among the unbanned skills.
- Intended/expected behavior: with the flag off the scenario's banned skills leave the four when the University opens (a banned school is neither offered nor taught).
- Impact: gameplay, small: a map's intent broken, no state corrupted; reachable on the shipped maps that ban a school and have a Conflux, or a random town that resolves to one (the census: `Heroes of Might not Magic` and its allied copy ban all four schools).
- Community status: VCMI 1.7.5 refuses a banned skill (`isAllowed`); the wiki's page did not load (survey `docs/rules/surveys/E09-trades.md` §10 TD-30).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §6.3, T-23); batch TWN-6's row TWN-6-7 (`experiments/results/E09-batch-6d.md`, `-6d-run2.md`: on a map banning Fire Magic the University offered Fire as learnable and its purchase taught Fire Magic at Basic for 2 000 gold; survey §14).
- Flag: `quirk.town.university_ignores_map_bans` (`UNIVERSITY_IGNORES_MAP_BANS`, registry position 55, E09 T55b)
- Defaults: faithful = on (the scenario's bans not tested), strict-fixed = off (the banned schools left out)
- Regression test: `crates/h3-pack/src/tests.rs`, `the_harvested_flags_of_e09_increment_6` (the profiles, E09 T55b); the rule's `crates/h3-game/src/town/tests/university.rs`, `a_banned_school_is_offered_only_with_the_flag_on` (E09 T59b1)
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 204); confirmed by batch TWN-6 (E09 T54, TWN-6-7); the flag added and the entry made by E09 T55b, 2026-11-25

### TWN-QUIRK-17 — The Artifact Merchants free at a count of 0
- Class: fix, no flag (an exploit, which AGENTS.md always fixes; quirk candidate T-19 with TD-29, the trader's count floored at 1 by the user's choice, 2026-11-24, TWN-Q35; the epic's decision 203)
- Context / rules affected: town, the trader's count of Marketplaces (TWN-MKT-001) and every rate a town's window reads at it: the merchants' purchase (TWN-MKT-004), the trades and the creature sale (TWN-MKT-003), the artifact sale (TWN-MKT-005, E09 T58b)
- Original behavior: the market window's count is the current player's towns with the Marketplace (at most 10), whoever owns the town traded at; a trader with none (at an ally's Tower, Dungeon, Conflux or Stronghold, or a preset town with the merchants and no Marketplace) trades at 0, the artifacts' factor 0, so every entry of the Artifact Merchants is priced 0 and given free, repeatably until the stock is empty; the resource and creature screens divide by zero there (inferred: nothing tradable).
- Intended/expected behavior: the count is at least 1: a trader without a Marketplace trades as with one, so an artifact always costs its first row's price (five times its cost with the shipped rows).
- Impact: gameplay: an exploit closed (seven free artifacts a month at an ally's merchants); nothing else moves, a trader with a Marketplace trades at its count as ever.
- Community status: VCMI 1.7.5 reads the town owner's count and a factor of 0.15 at 0, so never free; the wiki calls the free artifacts an exploit fixed by HD Mod and HotA (survey `docs/rules/surveys/E09-trades.md` §10 TD-29).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §2.1, §2.2, §10 T-19); batch TWN-6's row TWN-6-2 (`experiments/results/E09-batch-6b.md`, `-6b-run2.md`: at Blue's Tower, an ally's, Red's visitor at count 0, the merchants' entries priced 0 gold, the Trade giving the major with Red's treasury unchanged; survey §14).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/market.rs`, `the_count_is_the_traders_marketplaces_from_one_to_the_parameters_rows` and `the_merchants_sell_the_stock_to_the_visitor_and_an_entry_empties_for_everyone` (the purchase at a count of 0 priced at the first row)
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 203); confirmed by batch TWN-6 (E09 T54, TWN-6-2); entered by E09 T58a1, 2026-11-26

### TWN-QUIRK-18 — The artifact sale's backpack price after a scroll
- Class: fix, no flag (an exploit, which AGENTS.md always fixes; quirk candidate T-20, fixed by construction by the user's acceptance of the agent's calls, 2026-11-24, TWN-Q35; the epic's decision 207)
- Context / rules affected: town, the Artifact Merchants' artifact sale (TWN-MKT-005, E09 T58b)
- Original behavior: screen 3 shows five backpack places; with six or more artifacts its arrows move a backpack offset. Every rate (the pick 0x5EE4C0, `market_artifact_sale_rate` 0x5ECDE7, the scroll's recomputation, the price labels) reads backpack place *p* − 18 without the offset, while the removal (0x5EE0D8), the offer text and the right click add it modulo the count; the offset stays after a sale. After a scroll the player is paid the price of place *p* − 18 for the artifact shown at *p*: a cheap artifact sells at an expensive one's price, repeatably.
- Intended/expected behavior: the sale names one place; that place's artifact is priced and that artifact removed (`MarketAnswer::SellArtifact { place, take }`, `AdventureState::check_artifact_sale`: the place priced is the place removed). No window state, no offset.
- Impact: gameplay: an exploit closed; every other sale prices and removes as the original's with the offset 0.
- Community status: not recorded (the survey's comparison with VCMI 1.7.5 and the wiki, `docs/rules/surveys/E09-trades.md` §9, has no row for the backpack's scroll).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §2.4, §10 T-20; `docs/exe/map.toml` 0x5EE4C0); batch TWN-6's row TWN-6-3 (`experiments/results/E09-batch-6a.md`, `-6a-run2.md`: at count 8, after the right arrow, the place showing Badge of Courage offered 5 500 gold, Titan's Gladius's price, and the Trade removed Badge of Courage; survey §14).
- Flag: none (fixed in every profile, by construction)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-adventure/src/state/tests/markets.rs`, `a_towns_window_buys_its_heros_artifact_at_the_place_it_names`; `crates/h3-game/src/town/tests/market.rs`, `the_merchants_buy_the_visitors_artifact_at_the_place_it_names_for_its_price`
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 207); confirmed by batch TWN-6 (E09 T54, TWN-6-3); entered by E09 T58b, 2026-11-27

### TWN-QUIRK-19 — A town's boat over a docked boat or hero
- Class: fix, no flag (state-corrupting, which AGENTS.md always fixes; quirk candidate T-21, refused by the user's acceptance of the agent's calls, 2026-11-24, TWN-Q35; the epic's decision 207)
- Context / rules affected: town, the boat built at a town's Shipyard (TWN-SHY-001, E09 T59a); the town's spot (TWN-SET-011)
- Original behavior: neither the town screen's Shipyard case (0x5D36B4), its dialog nor `create_boat` (0x4BB250) tests the spot. The ship (20) the screen builds while a boat or a hero stands there covers the Shipyard's click zone but for 1 pixel in a Fortress and 2 to 4 in a Conflux; a click there and Build put a second boat on the spot, the one below kept as its under-object (two boat records on one tile).
- Intended/expected behavior: the boat is refused while an empty boat lies on the spot or a hero stands there, in a boat (`TownCommandError::BoatSpotTaken`; the map's Shipyard's rule, ADV-SHY-002, GENRLTXT 52); with the spot free it is built as the original's.
- Impact: gameplay: none but at those pixels; the state keeps one boat or hero a tile.
- Community status: VCMI 1.7.5 builds on the second of the two tiles instead (TD-31, refuted by TWN-6-6); the wiki says a boat there blocks a new one (survey `docs/rules/surveys/E09-trades.md` §9).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §5.4, §5.8, §10 T-21); batch TWN-6's row TWN-6-6 (`experiments/results/E09-batch-6d.md`, `-6d-run2.md`: in a Fortress, a click at (233, 341) and Build put a second boat on the spot; survey §14).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/boat.rs`, `a_boat_is_launched_on_the_towns_spot_then_paid`
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 207); confirmed by batch TWN-6 (E09 T54, TWN-6-6); entered by E09 T59a, 2026-11-27

### TWN-QUIRK-20 — The fifth misc position never offered at the artifact sale
- Class: fix, no flag (harmless, fixed by the user's choice over accepted, the recommendation, and `fix-optional`; quirk candidate T-22, 2026-11-24, TWN-Q35; the epic's decision 205)
- Context / rules affected: town, the Artifact Merchants' artifact sale (TWN-MKT-005, E09 T58b); SoD's fifth misc position (the original's position 18, the engine's 13: `h3_heroes::Position`)
- Original behavior: screen 3 shows 18 worn positions, 0 to 17; SoD's fifth misc position (18, after the spell book) is never shown, so an artifact worn there cannot be sold (moving it in the hero's screen first works).
- Intended/expected behavior: an artifact worn in the fifth misc position sells like the other worn ones; the war machines, the Catapult and the Spell Book stay refused (HER-ART-002, `NotTradable`).
- Impact: none to gameplay but convenience: the same artifacts sell as in the original, one move fewer.
- Community status: VCMI 1.7.5 sells it (survey `docs/rules/surveys/E09-trades.md` §9's table).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §2.4, §10 T-22).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-sim/src/adventure/tests.rs`, `tiles_and_actions_encode_as_documented` (the env's entry of worn position 13); the rule's sale of any worn position whose slot the backpack takes: `crates/h3-adventure/src/state/tests/markets.rs`, `a_towns_window_buys_its_heros_artifact_at_the_place_it_names`
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 205); entered by E09 T58b, 2026-11-27

### TWN-QUIRK-21 — The Artifact Merchants' draw with every artifact banned
- Class: fix, no flag (state-corrupting: a hang, which AGENTS.md always fixes; quirk candidate T-24, an empty entry accepted by the user with the agent's calls, 2026-11-24, TWN-Q35; the epic's decision 207)
- Context / rules affected: town, the Artifact Merchants' stock (TWN-STK-001 at the new game, TWN-STK-002 each month; E09 T57); ADV-OBJ-006's picker
- Original behavior: `random_artifact_of_level` (0x4C94D0) widens a class without an artifact left to treasure, minor, major and relic (0x1E) and resets their marks; when every artifact of the four is banned the count stays 0 and the loop never ends (0x4C9549). The merchants' seven are drawn at every new game and on every month's first day whether or not any town has the merchants, so a map banning that much never starts.
- Intended/expected behavior: where even the widening finds nothing the stock's entry stays empty (`None`), drawn as an empty entry; the other entries are drawn as ever.
- Impact: none on the shipped maps (none bans every artifact of the four classes, survey §1.6); a map that does starts.
- Community status: VCMI 1.7.5 gives the Grail where nothing is left (survey `docs/rules/surveys/E09-trades.md` §9); the wiki says nothing.
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §3.1, §10 T-24; `docs/exe/map.toml` 0x4C94D0).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-adventure/src/town/merchants/tests.rs`, `a_class_banned_whole_widens_and_nothing_left_leaves_the_entry_empty`
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 207); entered by E09 T57, 2026-11-26

### TWN-QUIRK-22 — The Blacksmith charges every cost as gold
- Class: fix, no flag (harmless; quirk candidate T-25, the cost per resource by the user's acceptance of the agent's calls, 2026-11-24, TWN-Q35; the epic's decision 207)
- Context / rules affected: town, a war machine bought at the Blacksmith or the Ballista Yard (TWN-SMT-001, E09 T59a)
- Original behavior: the dialog tests the viewing player's gold alone against the machine's creature's gold cost; the purchase (`town_blacksmith_buy`, 0x5D1E6D to 0x5D1E87) subtracts each of the creature's seven costs from the gold, the loop never moving to the next resource. A ruleset giving a machine another resource would charge that amount in gold.
- Intended/expected behavior: the creature's cost is charged resource by resource, each tested against its own amount in the treasury (`h3_towns::check_war_machine`'s price, `CannotPay`).
- Impact: none with the shipped tables (every machine costs gold only: the Ballista 2 500, the Ammo Cart 1 000, the First Aid Tent 750); a modded ruleset's machine costs what its creature costs.
- Community status: VCMI 1.7.5 tests and charges gold only (survey `docs/rules/surveys/E09-trades.md` §9).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §4.5, §10 T-25).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/smith.rs`, `a_purchase_gives_the_visitor_the_machine_for_its_creatures_price` (a cart of gold and wood); `crates/h3-towns/src/service/tests.rs`, `a_standing_smith_sells_its_war_machine_at_its_creatures_cost`
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 207); entered by E09 T59a, 2026-11-27

### TWN-QUIRK-23 — The Transformer's stacks lost when the turn's time runs out
- Class: fix, no flag (state-corrupting, which AGENTS.md always fixes; quirk candidate T-26, fixed by construction by the user's acceptance of the agent's calls, 2026-11-24, TWN-Q35; the epic's decision 207)
- Context / rules affected: town, the Necropolis's Skeleton Transformer (TWN-TRF-001, E09 T59b2)
- Original behavior: the Transformer's dialog (`transformer_dialog_create` 0x5654F0) holds an army of its own; the player moves stacks into it, converts them (`transformer_convert` 0x566C20) and the close (`transformer_close` 0x566B30) returns every holding stack to the given army. When a timed game's turn runs out, `dialog_proc_base` 0x41B1C0 calls `dialog_close_on_time_expired` 0x5F1180, which ends the dialog without the close's return: the stacks lying in the holding army are lost, and a hero whose stacks all lay there is left with an empty army (the Altar's A-48 class, `ADV-QUIRK-50`).
- Intended/expected behavior: a transformation names one whole stack of the town's visitor's army or of its upper bar's (`TownCommand::Transform { town, army, slot }`) and changes it in place in one command; nothing lies in a dialog between commands, so a turn's end loses nothing.
- Impact: a timed game's player who left stacks in the original's dialog loses them; untimed games and every transformation's result are the original's.
- Community status: not documented (the survey's comparison with VCMI 1.7.5 and the wiki, `docs/rules/surveys/E09-trades.md` §9, has no row for the turn's end).
- Sources: code reading (E09 T52; survey `docs/rules/surveys/E09-trades.md` §7.3, §7.6, §10 T-26); no batch row (moot by construction).
- Flag: none (fixed in every profile, by construction)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/transform.rs`, `the_visitor_transforms_a_whole_stack_into_its_target_for_free` (one command, one stack, changed in place)
- Decided by / date: the user, 2026-11-24 (TWN-Q35; decision 207); entered by E09 T59b2, 2026-11-28

### TWN-QUIRK-24 — Every Castle Lighthouse serves every player's heroes
- Class: fix-optional (the user, 2026-12-01, TWN-Q39, quirk candidate T-30; the epic's decision 241; E08's A-30, ADR-0013 point 13.6)
- Context / rules affected: town and adventure, a hero's day's sea points (TWN-LHT-001; ADV-OWN-005, HER-ADV-009's input; E09 T68c)
- Original behavior: `hero_max_land_movement` 0x4E4990's sea branch (0x4E4A81 to 0x4E4B03), after the map Lighthouses the hero's owner holds, adds `movement_lighthouse` (0x698B0C, 500) for each town of the map that is a Castle with the Lighthouse (17) built, with no owner test: a neutral's, an enemy's and an ally's Lighthouse speed every player's boats as much as the owner's (the computer's estimates of enemy heroes too).
- Intended/expected behavior: with the flag off only the player's own towns with a standing Lighthouse count for its heroes (VCMI's); with it on, the original's. Either way the towns' sea points are counted at the new game, a build and a capture (`h3_game`'s `town::lighthouse`) and read where the map's Lighthouses are (a turn's start in a boat, a boarding).
- Impact: gameplay: under the original a Lighthouse helps the enemy's sea movement as much as its owner's (TWN-7-6: 1 500 + 3 × 500 with one enemy and two neutral Lighthouses); one shipped map starts with one built (The Mandate of Heaven #0, neutral; survey `docs/rules/surveys/E09-hero-buildings.md` §1.6).
- Community status: the Heroes 3 wiki calls it a bug of the original that HotA fixed; VCMI 1.7.5 gives the town's Lighthouse to its owner's heroes only (survey §12).
- Sources: code reading (E09 T62; survey `docs/rules/surveys/E09-hero-buildings.md` §5, §13 T-30); batch TWN-7's row TWN-7-6 (`experiments/results/E09-batch-7b.md`, `-7b-run2.md`: 3 000 sea points on days 2 and 3; survey §14.1, T-30 confirmed).
- Flag: `quirk.town.lighthouse_every_owner` (`LIGHTHOUSE_EVERY_OWNER`, registry position 73, E09 T65)
- Defaults: faithful = on (every town of the map for every player), strict-fixed = off (each player's own towns)
- Regression test: `crates/h3-pack/src/tests.rs`, `the_harvested_flag_of_e09_increment_7` (the profiles, E09 T65); the rule's `crates/h3-game/src/town/tests/lighthouse.rs`, `the_new_game_counts_each_town_s_lighthouse_by_the_profile` and `a_capture_moves_the_lighthouse_to_its_new_owner_only_when_owners_count` (E09 T68c)
- Decided by / date: the user, 2026-12-01 (TWN-Q39; decision 241); confirmed by batch TWN-7 (E09 T64, TWN-7-6); the flag added by E09 T65, 2026-12-01; the entry made by E09 T68c, 2026-12-03

### TWN-QUIRK-25 — Another team's hero on the entrance of a player's own town
- Class: exploit-fix, no flag (an exploit, which AGENTS.md always fixes; quirk candidate T-29, the user's own option at the checkpoint, 2026-12-01, TWN-Q39; the epic's decision 240)
- Context / rules affected: town and adventure, a hero on a town's entrance (TWN-SET-010, TWN-VIS-002, TWN-SIE-001, E09 T67b)
- Original behavior: a hero the map places on, or one column right of, a town's entrance becomes that town's visitor whatever the town's owner (`placed_heroes_setup` 0x4CAE10, `hero_show` 0x4D75D0). When the town's owner (or its team) steps onto it, `visit_hero` 0x4A2800 sends the step to `town_visit` 0x4AAFD0, which opens the town screen with that hero as the visitor: no battle, the owner can never attack it in its own turn. The screen's services read the visitor with no owner test: the owner sells its creatures and artifacts for its own gold, turns its army into Skeletons, sends it away by the Castle Gate, while the visitor gains the buildings visited once and the guild's spells.
- Intended/expected behavior: the import refuses a map placing a hero (not a prisoner) on, or right of, the entrance of a town owned at the start by a player not of its team (`h3_map::Unsupported::HeroAtEnemyTown`, map import v31). Wherever the state still arises (a crafted save), such a hero is not the town's visitor (`AdventureState::visits_town`): no service, gain, learning or siege, and a step onto it meets it as a hero, a field battle at the gate against it alone (GAM-BAT-004); its own team's step meets it (GAM-MET-001). VCMI's fix. A neutral town's visitor is any hero on its entrance, as before.
- Impact: exploit, outside the shipped maps (the 23 heroes on a town's entrance all stand on their own player's town, survey `docs/rules/surveys/E09-hero-buildings.md` §1.7); a crafted map is refused, a crafted state fights.
- Community status: VCMI 1.7.5 never makes such a hero the town's visitor; the step is a plain field battle (survey §12). The wiki is silent.
- Sources: code reading (E10 T3c1; E09 T62, survey `docs/rules/surveys/E09-hero-buildings.md` §10); no batch row (TWN-7-10 dropped once the quirk was classified fixed).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-map/src/tests/towns.rs`, `a_hero_on_another_team_s_town_s_entrance_is_refused`; `crates/h3-game/src/town/tests/siege/ally.rs`, `twn_quirk_25_a_hero_of_another_team_than_the_town_s_on_its_entrance_is_met_as_a_hero`
- Decided by / date: the user, 2026-12-01 (TWN-Q39; decision 240); entered by E09 T67b, 2026-12-02

### TWN-QUIRK-26 — The upgrade's price wraps
- Class: exploit-fix, no flag (an exploit, which AGENTS.md always fixes; quirk candidate T-31, fixed by construction, the user's acceptance of the survey's calls at the checkpoint, 2026-12-01, TWN-Q39; the epic's decision 245 (9b))
- Context / rules affected: town, the creature upgrade (TWN-UPG-001, E09 T70)
- Original behavior: `upgrade_cost` 0x54E750 multiplies each resource's cost difference by the stack's count with `imul` in 32 bits (0x54E797); the button's test (0x5F41CD) compares it signed and the payment (0x4C6F06) subtracts it unchecked. Near 1.07 million Angels (Δ 2 000 gold) the price wraps negative: the button enables and the "payment" adds resources. The Hill Fort's price and the computer's inline price share it.
- Intended/expected behavior: the price is taken in 64 bits and saturated to 32 bits (`h3_towns::upgrade_price`), above any treasury (2³¹ − 1, GAM-RES-001), so such an upgrade is refused (`CannotPay`) and never paid; the engine's Hill Fort already prices so (ADV-HFT-002). The base pack's most creatures a stack (1 000 000, ADV-ARM-007) keeps a stack below the wrap anyway.
- Impact: none within the base pack's stack limit; a pack that raises it (or a crafted state) would otherwise gain resources from an upgrade.
- Community status: not documented (the survey's comparison with VCMI 1.7.5 and the wiki, `docs/rules/surveys/E09-hero-buildings.md` §12, compares the price's terms only).
- Sources: code reading (E09 T62; survey `docs/rules/surveys/E09-hero-buildings.md` §8.3, §13 T-31); no batch row (moot by construction; TWN-7-9 confirms the price's terms).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-towns/src/upgrade/tests.rs`, `the_price_is_the_cost_difference_times_the_count_in_64_bits`; `crates/h3-game/src/town/tests/upgrade.rs`, `each_refusal_changes_nothing_in_its_order` (200 000 000 imps with a stack's most raised: refused)
- Decided by / date: the user, 2026-12-01 (TWN-Q39; decision 245 (9b)); entered by E09 T70, 2026-12-03

### TWN-QUIRK-27 — The Treasury's unbounded growth
- Class: fix, no flag (state-corrupting: an integer overflow, which AGENTS.md always fixes; quirk candidate T-32, fixed by construction, the user's acceptance of the survey's calls at the checkpoint, 2026-12-01, TWN-Q39; the epic's decision 245 (4))
- Context / rules affected: town and game, the day's income on a week's first day (TWN-TRS-001, GAM-RES-001; E09 T68a)
- Original behavior: `player_daily_income` 0x4B8AF0 adds trunc(gold / 10) per owned Treasury town to the owner's gold income in signed i32 with no cap, and `new_day` 0x4C7FE0 adds the income to the i32 treasury unsaturated: n Treasuries add n × trunc(G / 10) a week, so the gold grows by 10 % or more each week and overflows in a long game (negative gold).
- Intended/expected behavior: each Treasury's gold is trunc(G × percent / 100) of the owner's gold before the income, the product in 64 bits (`h3_towns::treasury_gold`), added to the income saturating and gained into the saturating treasury (GAM-RES-001): the gold stops at the treasury's most, 2³¹ − 1, never wraps.
- Impact: none before the gold nears 2^31 (a long game with several Treasuries); no shipped map's start comes near it.
- Community status: not documented (the survey's comparison with VCMI 1.7.5 and the wiki, `docs/rules/surveys/E09-hero-buildings.md` §12, compares the amount and the factors only).
- Sources: code reading (E09 T62; survey `docs/rules/surveys/E09-hero-buildings.md` §4.1, §13 T-32); no batch row (moot by construction; TWN-7-4 confirms the amount).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/income.rs`, `twn_quirk_27_two_treasuries_each_pay_a_tenth_of_the_same_gold_and_the_treasury_saturates`; `crates/h3-towns/src/income.rs`, `a_treasury_ever_built_gives_its_percent_of_the_gold`
- Decided by / date: the user, 2026-12-01 (TWN-Q39; decision 245 (4)); entered by E09 T68a, 2026-12-02

### TWN-QUIRK-28 — A look at the puzzle map reseeds the game's generator
- Class: fix, no flag (a view that changes the state; quirk candidate T-34, fixed in every profile, the user's acceptance of the survey's calls at the checkpoint, 2026-12-04, TWN-Q43; the epic's decision 278)
- Context / rules affected: town, the puzzle map (TWN-PUZ-001, TWN-PUZ-002; E09 T81a)
- Original behavior: every look at the puzzle (`puzzle_map_show` 0x41A7F0: a human's first Obelisk visit, the Adventure Options' button, the key; the computer's `puzzle_map_compute` 0x52C9B0 at its Obelisk visit, its turn's start and after a dig) reseeds the one generator from the colour (`puzzle_pieces_revealed` 0x4BAF00, before the count's test, so at 0 pieces too) and, with obelisks, again from the Grail's tile (`puzzle_origin` 0x4CEA70) with two draws, so the game's later draws depend on whether and how often a player looked.
- Intended/expected behavior: the puzzle is a projection built on request (`h3_game::puzzle`), a pure function of the state: the walk's and the view's generators are a local port of the C runtime's, seeded as the original seeds them, never a stream of the game (ADR-0003); the state is the same whether or how often a player looks.
- Impact: none on the pieces and the view a player sees (the same seeds give the same pictures); the original's later draws after a look (the battles', the computer's, the week's) are not reproduced, as no engine stream is the original's one generator.
- Community status: VCMI 1.7.5 draws nothing for the puzzle (a fixed order per faction, the view centred); the wiki is silent.
- Sources: code reading (E09 T73; survey `docs/rules/surveys/E09-travel-grail.md` §5, §12.2 T-34); no batch row (moot by construction).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/puzzle.rs`, `a_player_s_puzzle_shows_its_team_s_pieces_and_the_terrain_they_uncover` (the state hash unchanged by looks) and `the_view_shows_nothing_off_the_map_and_no_seed_of_the_game`
- Decided by / date: the user, 2026-12-04 (TWN-Q43; the epic's decision 278); entered by E09 T81a, 2026-12-08

### TWN-QUIRK-29 — The Castle Gate sends an ally's visitor
- Class: fix-optional (the user, 2026-12-04, TWN-Q43, quirk candidate T-35; the epic's decision 279; the agent recommended `faithful`)
- Context / rules affected: town, the Castle Gate (TWN-CGT-001; E09 T79a)
- Original behavior: `town_castle_gate` 0x5D8480, from the town screen's building 22 of the Inferno (`town_castle_gate_click` 0x5D3B6D), moves the screen town's visitor with no owner test: the screen player sends whatever hero visits its town. An ally's hero visiting the player's Inferno is moved to the player's other gated Infernos (the list is the screen player's own towns); from an ally's Inferno the player's own visitor goes to its own. Allies only: an enemy's hero never visits a player's town (`TWN-QUIRK-25`).
- Intended/expected behavior: with the flag on (the original's) the actor's command sends its own town's visitor whoever of its team owns it, and its own visitor from an ally's town; with it off the visitor must be the actor's own (`TownCommandError::NotOwner` otherwise; VCMI's). Either way the destinations are the actor's own towns that ever built the gate, free, and an ally's visitor is played by the command, never by the env (design note §154). With the flag on the gate is the one service an own town gives an ally's visitor (E10 decision 24 serves it nothing, fixed).
- Impact: gameplay in team games only: a player may move an ally's hero across its own towns (TWN-8-4: Red's gate sent Blue's visitor to Red's other gated Inferno, at no cost).
- Community status: VCMI 1.7.5 sends only the town owner's visitor (survey `docs/rules/surveys/E09-travel-grail.md` §11.1, §12.2 T-35); the wiki is silent on an ally's hero.
- Sources: code reading (E09 T73; survey `docs/rules/surveys/E09-travel-grail.md` §3, §12.2 T-35); batch TWN-8's row TWN-8-4 (`experiments/results/E09-batch-8a.md`, `-8a-run2.md`; survey §13.1: T-35 confirmed).
- Flag: `quirk.town.castle_gate_any_visitor` (`CASTLE_GATE_ANY_VISITOR`, registry position 83, E09 T76)
- Defaults: faithful = on (the visitor whoever owns it), strict-fixed = off (the actor's own visitor alone)
- Regression test: `crates/h3-pack/src/tests.rs`, `the_harvested_flags_of_e09_increment_8` (the profiles, E09 T76); the rule's `crates/h3-game/src/town/tests/gate.rs`, `twn_quirk_29_an_ally_s_visitor_at_an_own_town_goes_only_with_the_flag` (E09 T79a)
- Decided by / date: the user, 2026-12-04 (TWN-Q43; decision 279); confirmed by batch TWN-8 (E09 T75, TWN-8-4); the flag added by E09 T76, 2026-12-06; the entry made by E09 T79a, 2026-12-07

### TWN-QUIRK-30 — The Grail sold for one unit, sacrificed for nothing
- Class: faithful, no flag (harmless and accepted: the player gives up its Grail; quirk candidate T-36, the user's classification at the checkpoint, 2026-12-04, TWN-Q43; the epic's decision 280; the agent recommended `faithful`)
- Context / rules affected: town and adventure, the Artifact Merchants' purchase from the hero (TWN-MKT-005) and the Altar of Sacrifice's artifacts (E08's), the Grail as any backpack artifact (TWN-GRB-001, -003; E09 T83a)
- Original behavior: `market_sell_artifact_proc` 0x5EDF60 tests no artifact's id: the Grail, of cost 0, sells at the sale's least, 1 unit of the resource chosen (`market_artifact_sale_rate` 0x5ECDC0's floor of 1), and is gone; the Altar takes it as any backpack artifact, its class's experience (the special class: 0, inferred). The Merchants never offer it (their stock draws the treasure, minor and major classes).
- Intended/expected behavior: the same: the Merchants offer to buy the hero's Grail at 1 of every valued resource and the sale removes it; the Altar takes it for its class's experience.
- Impact: a player who sells or sacrifices its Grail loses it (and with it the Grail's building and a Grail victory), for almost nothing; nobody is wronged but the seller.
- Community status: the wiki and VCMI 1.7.5 are silent on the sale (VCMI's market prices an artifact by its cost likewise).
- Sources: code reading (E09 T73; survey `docs/rules/surveys/E09-travel-grail.md` §8.4, §12.2 T-36); batch TWN-8's row TWN-8-7 (`experiments/results/E09-batch-8c.md`, `-8c-run2.md`; survey §13.1: the Grail offered at 1 of every resource, sold for 1 gold, gone, no message, the stock without it).
- Flag: none (kept in every profile)
- Defaults: faithful = kept, strict-fixed = kept
- Regression test: `crates/h3-game/src/town/tests/market.rs`, `twn_quirk_30_the_merchants_buy_the_grail_for_one_unit_of_any_resource` (the offer, the listing, the sale for 1 gold, never stocked; E09 T83a); `crates/h3-adventure/src/state/tests/altar.rs`, `twn_quirk_30_the_altar_takes_the_grail_for_no_experience_beside_another_artifact` (offered at 0, alone refused, beside another taken for nothing, `ADV-QUIRK-49`; E09 T85)
- Decided by / date: the user, 2026-12-04 (TWN-Q43; decision 280); confirmed by batch TWN-8 (E09 T75, TWN-8-7); entered by E09 T83a, 2026-12-09

### TWN-QUIRK-31 — No candidate for the Grail on a one-level map
- Class: fix, no flag (state-corrupting: tiles read past the map; quirk candidate T-37, fixed by construction, the user's acceptance of the survey's calls at the checkpoint, 2026-12-04, TWN-Q43; the epic's decision 281)
- Context / rules affected: town and adventure, the Grail's place at the new game (TWN-GRL-001; E09 T80b)
- Original behavior: `grail_place` 0x4C0870 walks the candidates' box on the place's level and, finding no diggable tile there, flips the level and walks again, as many passes as the map has levels; on a one-level map the flip goes to level 1, which does not exist, and `tile_diggable` 0x4FCCF0 reads the map items past the last tile, so whatever memory follows could place the Grail on a level the map lacks.
- Intended/expected behavior: the passes stay on the map's levels (the other level only on a map of two); no diggable tile in the box on any of them: no Grail, nothing drawn for the tile.
- Impact: none on the shipped maps (each Grail object's box and each drawn place has candidates, survey `docs/rules/surveys/E09-travel-grail.md` §1); a one-level map whose box holds no diggable tile (rock, water or objects everywhere within the margins).
- Community status: VCMI 1.7.5 pools both levels' tiles and falls back on the object's tile (TD-46, the original's kept); the wiki is silent.
- Sources: code reading (E09 T73; survey `docs/rules/surveys/E09-travel-grail.md` §6, §12.2 T-37); no batch row (moot by construction).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-adventure/src/town/grail/tests.rs`, `twn_quirk_31_no_candidate_on_one_level_is_no_grail`
- Decided by / date: the user, 2026-12-04 (TWN-Q43); entered by E09 T80b, 2026-12-08

### TWN-QUIRK-32 — An Obelisk past the 48th
- Class: fix, no flag (state-corrupting: an index read past the marks' table; quirk candidate T-38, fixed by construction, the user's acceptance of the survey's calls at the checkpoint, 2026-12-04, TWN-Q43; the epic's decision 281)
- Context / rules affected: town and adventure, the Obelisks' numbers and marks (TWN-OBL-001; E09 T80a)
- Original behavior: `setup_obelisk_index` 0x4C19A7 gives the k-th Obelisk the index k in its entrance tile's word only while fewer than 48 are counted; a 49th keeps whatever word the map's load left there, so its visit (`visit_obelisk_case` 0x4A9872) reads and writes the mark byte at that index: another Obelisk's, or a byte past the 48 (the count's and what follows it).
- Intended/expected behavior: an Obelisk past the cap gets no number; its visit is a repeat's (`ObeliskVisited` without `first`), nothing read or written.
- Impact: none on the shipped maps (at most 25 Obelisks a map, survey `docs/rules/surveys/E09-travel-grail.md` §1, §4); a map made with more than 48.
- Community status: VCMI 1.7.5 counts every Obelisk (no cap: TD-42, the original's cap kept); the wiki is silent.
- Sources: code reading (E09 T73; survey `docs/rules/surveys/E09-travel-grail.md` §4, §12.2 T-38); no batch row (moot by construction).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-adventure/src/state/tests/obelisks.rs`, `twn_quirk_32_an_obelisk_past_the_cap_is_never_marked`
- Decided by / date: the user, 2026-12-04 (TWN-Q43); entered by E09 T80a, 2026-12-08

### TWN-QUIRK-33 — The dig's full day after the hero screen
- Class: fix, no flag (quirk candidate T-39, fixed by construction: the engine has no hero screen; the user's classification at T74, decision 285)
- Context / rules affected: town and adventure, the dig (TWN-DIG-001; E09 T82a)
- Original behavior: the hero screen's close (0x4E1A33) rewrites the hero's day's maximum (+0x49) alone when its movement artifacts changed, the points left (+0x4D) kept; the dig's full-day test (`dig_full_day_test` 0x40ECE7) then finds them unequal, and a hero that has not moved is refused the dig (GENRLTXT 57) for that day.
- Intended/expected behavior: an artifact moved changes neither the points nor the day's maximum (the maximum moves only at the turn's start, a boarding or a landing and with the Stables and the like), so a hero that has not moved digs after any artifact moves.
- Impact: a hero that swaps a movement artifact (the Boots of Speed, say) in the hero screen before digging, without moving; the shipped maps alike.
- Community status: the wiki and VCMI 1.7.5 are silent (VCMI's full-day test compares with the hero's movement maximum as it stands).
- Sources: code reading (E09 T73; survey `docs/rules/surveys/E09-travel-grail.md` §7, §12.2 T-39); batch TWN-8's row TWN-8-5 (`experiments/results/E09-batch-8c.md`, `-8c-run2.md`; survey §13.1: T-39 observed, 2 600 points and a maximum of 2 000 after the Boots taken off, the dig refused).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-adventure/src/town/dig/tests.rs`, `a_dig_lays_a_hole_spends_the_day_and_never_digs_there_again` (the full-day test on the points and the maximum alone)
- Decided by / date: the user, 2026-12-05 (decision 285, T74); entered by E09 T82a, 2026-12-08

### TWN-QUIRK-35 — The dig on a hidden event's tile tells of the event
- Class: faithful, no flag (harmless and accepted: a view's leak, as the landing's, ADV-SEA-003; the user at E09 T82a, 2026-12-08, decision 308)
- Context / rules affected: town and adventure, the dig (TWN-DIG-001; E09 T82a) and the events' fog (ADV-FOG-007)
- Original behavior: an event's entrance tile has the tile class 26 whoever it fires for, so `tile_diggable` 0x4FCCF0 refuses a dig there (GENRLTXT 98); a hero standing on an event that does not fire for its colour (a colour the event leaves out, or a human or computer flag) is refused, which tells its player that an event lies there before it fires.
- Intended/expected behavior: the same; the refusal (`NotDiggable`) and the dig's absence from the listing tell of the event under the hero, as the landing's refusal tells of one on a coastal tile.
- Impact: a hero on an event's tile that has not fired for it (few maps: an event of chosen colours, or one for humans or computers alone).
- Community status: VCMI 1.7.5's `diggingStatus` tests the tile's objects (an event among them, refused likewise); the wiki is silent.
- Sources: code reading (E09 T73; survey `docs/rules/surveys/E09-travel-grail.md` §6, §7: `tile_diggable` and the class 26 on an event's entrance, the Grail's candidates' test at the new game); the events' property test in `h3-game` found the leak (E09 T82a).
- Flag: none (kept in every profile)
- Defaults: faithful = kept, strict-fixed = kept
- Regression test: `crates/h3-adventure/src/town/dig/tests.rs`, `the_refusals_come_in_the_originals_order_each_free` (an event's tile not diggable); `crates/h3-game/src/tests/events.rs`, `a_hidden_event_changes_nothing_a_player_sees_until_it_fires` (the dig on the event's tile its one exception)
- Decided by / date: the user, 2026-12-08 (decision 308, E09 T82a); entered by E09 T82a, 2026-12-08

### TWN-QUIRK-36 — An ally's visitor gives its Grail to the town's build
- Class: fix-optional (the user at E09 T83a, 2026-12-09, decision 311; the agent recommended the original's in every profile)
- Context / rules affected: town, the Grail's building (TWN-GRB-001; E09 T83a)
- Original behavior: `town_grail_build` 0x5D30D0, at the hall's click, reads the town's visitor (+0x10) whoever owns it and, only when none stands there, its garrison hero (+0xC), and tests that hero alone for the Grail (`hero_has_artifact` 2): an ally's hero visiting the player's town gives up its Grail to the player's build (`hero_take_artifact`), and an ally's visitor without the Grail hides the player's garrison hero's.
- Intended/expected behavior: with the flag on (the original's) the town's visitor whoever owns it, else its garrison hero; with it off the town owner's visitor, else its garrison hero, so an ally's visitor neither gives nor hides a Grail.
- Impact: gameplay in team games only (an ally's hero on the player's town's entrance in the player's turn); the shipped maps alike.
- Community status: the wiki and VCMI 1.7.5 are silent on an ally's hero (VCMI's build reads the town's visiting hero).
- Sources: code reading (E09 T12a, T73; survey `docs/rules/surveys/E09-travel-grail.md` §8.1; re-read at E09 T83a: 0x5D30D4 to 0x5D3126); no batch row.
- Flag: `quirk.town.grail_any_visitor` (`QuirkFlag(86)`; E12 T13b took 85), registered by E09 T83b's `shared/e09-t83b` (#1574) and read by `h3_game`'s `town::grail::any_visitor` since T83b (`TWN-STUB-27` lifted)
- Defaults: faithful = on (the visitor whoever owns it), strict-fixed = off (the owner's visitor, else the garrison hero)
- Regression test: `crates/h3-game/src/town/tests/grail_building.rs`, `the_visitor_hides_the_garrison_heroes_grail_and_an_allys_gives_its_own` (both ways of `town::grail::carrier`; through the game the ally's Grail taken with the flag on and passed over with it off; E09 T83a, T83b)
- Decided by / date: the user, 2026-12-09 (decision 311, E09 T83a); entered by E09 T83a, 2026-12-09

### TWN-QUIRK-37 — The town names' draw never ends once every list is used up
- Class: fix, no flag (a hang; quirk candidate T-42, survey `docs/rules/surveys/E09-last-rules.md` §1.5; the user, 2026-12-10, `TWN-Q52`, decision 321's design note §162)
- Context / rules affected: town, the town's name at the game's build (TWN-NAM-001; E09 T88)
- Original behavior: `setup_towns` 0x4CAA70 draws an unnamed town's name from its faction's sampler, and once its sixteen are used, `random_between(0, 8)` for a faction and its sampler again until one gives a name (0x4CACE5 to 0x4CACFE): with all 144 names used it loops for ever. The original's 48 towns a map never reach it.
- Intended/expected behavior: once every list is used up, every list starts again (the town's own record's first), so a map past 144 unnamed towns (the engine's store holds 65 536) names every town, some names twice.
- Impact: none on the shipped maps (at most 48 towns); a crafted map past 144 unnamed towns only.
- Community status: VCMI 1.7.5's `initTownNames` names such a town with a placeholder text; the wiki is silent.
- Sources: code reading (E09 T86, survey `docs/rules/surveys/E09-last-rules.md` §1.1); no batch row.
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-towns/src/name/tests.rs`, `every_list_used_up_starts_every_list_again`
- Decided by / date: the user, 2026-12-10 (`TWN-Q52`; design note §162, decision 321); entered by E09 T88, 2026-12-10

### TWN-QUIRK-41 — The siege merge's stack values wrap
- Class: fix, no flag (state-corrupting: an integer overflow, which AGENTS.md always fixes; quirk candidate T-52, survey `docs/rules/surveys/E09-last-rules.md` §7.5; the agent's call accepted at the checkpoint, the user, 2026-12-10, `TWN-Q52`, the epic's decision 331; as `TWN-QUIRK-8`'s and `-26`'s wraps)
- Context / rules affected: town, the siege's garrison merge (TWN-SIE-002; `AdventureState::merge_garrison` and its read `merged_visitor`, E09 T87)
- Original behavior: `garrison_merge` 0x44B820 values a stack as its creature's AI value times its count in 32 signed bits (`imul` at 0x44B861 and 0x44B8A5): a stack worth 2³¹ or more (e.g. 27 238 Azure Dragons at 78 845) wraps negative and is merged as the least valuable, so it never joins the visitor and is lost with the town, or is swapped out as the weakest. The computer's own port (`computer::armies::Army::merge`, CPU-TWN-024) copies the wrap for its plans, the ai lane's.
- Intended/expected behavior: the engine values a stack in 128 bits (`h3_adventure::town::merge`), so no value wraps; both profiles merge the same.
- Impact: none on the shipped maps (no garrison near the bound); a crafted garrison or a very long game only.
- Community status: VCMI 1.7.5's `CGTownInstance::mergeGarrisonOnSiege` merges by its own order (TD-7) in 64 bits; the wiki is silent.
- Sources: code reading (E09 T1b1, E31 T5b; the `imul`s seen at E09 T86, survey `docs/rules/surveys/E09-last-rules.md` §7.5); no batch row (decision 329).
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-adventure/src/town/tests.rs`, `the_merged_visitor_is_the_sieges_merge_and_changes_nothing` (a stack worth 3 000 000 000 swapped in as the most valuable)
- Decided by / date: the user, 2026-12-10 (`TWN-Q52`; decision 331, the agent's call of design note §168.5); entered by E09 T87, 2026-12-10

### TWN-QUIRK-40 — The computer's artifact exchange in its own town
- Class: fix-optional (fairness: a computer-only ability; the user, 2026-12-10, `TWN-Q52`, decisions 322 and 323: every rule for a computer player is a slip under AI-QUIRK-1's flag or a matter of fairness with its own flag, as battle's BAT-QUIRK-27; quirk candidate T-51, AI-Q50)
- Context / rules affected: town, the management of a town's two heroes (TWN-ROW-006; GAM-MAN-001 and -002 amended; E09 T89a)
- Original behavior: at each visit of its own town above Easy with movement points left, the original's computer moves artifacts between the town's visitor and its garrison hero (`ai_town_visit` 0x5253D0: an own town 0x52554E, the points 0x525543, the difficulty 0x5258D1 to 0x5258DF, a garrison hero 0x5258E4; `ai_heroes_artifact_exchange` 0x433FE0 the visitor to the garrison hero at 0x5258EC, then the other way at 0x5258F5), after the Artifact Merchants and before the war machines. The human's town screen moves no artifact between the two (`town_garrison_click` 0x5D4C10 modes 7 to 9 move or swap the heroes; the RoE manual, p. 54): a human takes a hero out and meets it on the map.
- Intended/expected behavior: with the flag on (the original's) a player whose `PlayerSetup::human` is false may give `Manage::Artifact` between its own town's visitor (with points left) and the town's garrison hero outside a decision, above Easy, either way, HER-ART-005's move as a meeting's; with it off no player moves an artifact between a town's two heroes outside a meeting.
- Impact: gameplay of the computer players above Easy (a computer town often holds a garrison hero, survey `E09-last-rules.md` §6.1); nothing for a human seat.
- Community status: VCMI 1.7.5 lets every player exchange between a town's two heroes (`CGameHandler::isAllowedExchange`, its town window's exchange); the HD Mod adds an exchange to the human's town screen; the wiki is silent.
- Sources: code reading (E31 T1a3c; E09 T86, survey `docs/rules/surveys/E09-last-rules.md` §6.1, two independent readings, decision 329: no batch TWN-9).
- Flag: `quirk.town.computer_town_exchange` (`QuirkFlag(88)`), registered by E09 T89a's `shared/e09-t89a` (#1622) and read by `h3_game`'s `town::exchange::admits` since T89a
- Defaults: faithful = on (the computer exchanges), strict-fixed = off (no exchange outside a meeting)
- Regression test: `crates/h3-game/src/town/tests/exchange.rs`, `twn_quirk_40_a_computer_exchanges_artifacts_between_its_town_s_two_heroes` and `every_other_town_pair_is_not_together` (a human, Easy, the flag off, the visitor without points, a hero beside the town; the listing exactly the moves `apply` admits)
- Decided by / date: the user, 2026-12-10 (`TWN-Q52`; decisions 322, 323); entered by E09 T89a, 2026-12-10

### TWN-QUIRK-42 — A capture clears the day's build mark only for a human team
- Class: fix-optional (fairness: the original's companion of a computer-only team's second build day; the user, 2026-12-10, `TWN-Q52`, decisions 323 and 331; quirk candidate T-53)
- Context / rules affected: town, the day's build mark at a capture (TWN-BLD-004 amended; E09 T89a)
- Original behavior: `town_change_owner` 0x4C633B to 0x4C63B8 clears the town's day's mark (+0x2) when the old owner's team holds no human (`team_has_human` 0x42B9E0, a defeated human counted) and the new owner's team holds one; any other capture keeps it, a neutral old owner too (the test is skipped). So a human team builds the same day in a town a computer-only team built in today, while a computer-only team that takes a town a human built in today waits.
- Intended/expected behavior: with the flag on (the original's) the clear by teams as read; with it off every capture keeps the mark (the town was built in today, whoever owns it). Before E09 T89a the engine tested the two players, not their teams, and cleared for a neutral old owner (survey §3.2's divergence, fixed as read).
- Impact: a capture on the day of a build only; with mixed teams (a computer allied with a human) the original's and the old per-player test differ; no build marks a neutral town.
- Community status: VCMI 1.7.5 has no team term (one build a town a day for every player, the town's counter reset only at the new day; survey §3.3); the wiki is silent on the capture.
- Sources: code reading (E09 T12a; re-read at E09 T86, survey `docs/rules/surveys/E09-last-rules.md` §3.1); no batch row (decision 329).
- Flag: `quirk.town.capture_clears_for_human` (`QuirkFlag(89)`), registered by E09 T89a's `shared/e09-t89a` (#1622) and read by `h3_game`'s `town::capture::clears_mark` since T89a
- Defaults: faithful = on (the clear by teams), strict-fixed = off (every capture keeps the mark)
- Regression test: `crates/h3-game/src/town/tests/capture.rs`, `a_capture_clears_the_day_s_mark_by_teams_under_twn_quirk_42` (the mixed-team, computer-to-computer and neutral rows in both profiles)
- Decided by / date: the user, 2026-12-10 (`TWN-Q52`; decisions 323, 331); entered by E09 T89a, 2026-12-10

### TWN-QUIRK-38 — The original computer's slips in the town's rules
- Class: fix-optional (a slip: the original computer's own computation of a human's action; the user, 2026-12-10, `TWN-Q52`, decisions 322 and 323: every rule for a computer player is a slip under AI-QUIRK-1's flag or a matter of fairness with its own flag; quirk candidates T-45, T-46, T-47 and T-50, AI-Q47)
- Context / rules affected: town, the Castle Gate (TWN-CGT-002, E09 T89b1); the market's lot, its gain and the merchants' price at a town's window (ADV-MKT-002, -003, TWN-MKT-006: E09 T89b2, design note §165); Town Portal (TWN-TPT-004, E09 T92c)
- Original behavior: (T-50, built) the computer's walk jumps its own hero through the Castle Gate for 100 movement points, at least 0 after it (`ai_hero_walk` 0x4304A3 to 0x4304C2), then `hero_relocate` 0x41D930 with (0, 0, 1, 0) at 0x4304D6 makes the hero the target's visitor with no learning, no buildings' visit and no victory test, and the walk ends (0x430540); the hero's next pick on the entrance visits the town. The human's gate (`town_castle_gate` 0x5D8480) is free and the target's guild and buildings act at once. (T-45, T-46, T-47, built by T89b2) the computer trades at its own lot (`market_trade_factor` 0x5ECD20: f = v(t) / (v(s) × R) at 53 bits, trunc(f + 0.999) of s for one t, else one s for trunc(1 / f); worse than the human's in 98 of the base pack's 420 cells, never better), buys at the merchants at its own price (`ai_artifact_market_price` 0x524550: trunc(f32(cost) / A) gold, trunc(2p / v(r)) of another resource; one unit under the human's in 61.0 % of the grid, never above) and its sales for gold at 75 and 150 per unit gain one gold short for 3 781 of the lots 1 to 20 000 each (`ai_market_trades` 0x42AC20: trunc(g / fl64(1 / n))). It trades at its own Marketplaces' count, 0 none (the engine's floor of 1 kept, TWN-MKT-001), and at no map market but the Black Market (the adventure lane's). (Town Portal, built by T92c) the computer's walk jumps by `hero_relocate` 0x41D930 itself (`ai_hero_walk` 0x4304DD..0x430539), not the human's cast (`hero_relocate_spell` 0x41D360): no points minimum (300, 200 at Expert taken at least 0), no ground test (Cursed Ground, an anti-magic garrison), its owner's own towns, below Advanced the nearest on the hero's level (`pathfinder_town_portal` 0x56B18F..0x56B23E; none if it has a visitor), the mana and the points at the mastery on the destination's tile, and no guild learning, goal 10 test or visit.
- Intended/expected behavior: with AI-QUIRK-1's flag on (the original's) a player whose `PlayerSetup::human` is false jumps its own visitor in the computer's form: the town part's `castle_gate_computer_points` (100) off its points, at least 0, no refusal, no learning and no visit; with it off, or for a human, or for an ally's visitor sent under `TWN-QUIRK-29`, the human's gate. At a town's window (`h3_game`'s `town::market::trader`, the window's `h3_adventure::Trader`) the same player trades at the computer's lot (`MarketParams::computer_lot`), gains the computer's gain (`Trader::gain`) and buys at the merchants for the computer's price (`MarketParams::computer_artifact_price`, never 0: T-48 fixed by construction), in the view, the listing and the answers alike; the creature and artifact sales stay the human's; a map market's window is the human's for every player (the Black Market's price and a Trading Post's lot are the adventure lane's call). The policy plans at the same (CPU-TRD-004, CPU-TWN-023, `POLICY_VERSION` 27). The same player's Town Portal is the walk's jump (TWN-TPT-004: the book's spell-point test and the boat's refusal kept, which the computer's plan always passes), its listing alike; the policy jumps wherever its search offers it (CPU-PLN-011, CPU-WLK-014, `POLICY_VERSION` 30, `AI-STUB-43` lifted).
- Impact: the computer players' play where one holds two Infernos with the gate (the search offers the jump from every own Inferno's entrance; a hero left below 100 points visits only next day), and where it trades at 2, 5, 6, 7 or 8 Marketplaces, sells a resource for gold at 75 or 150 a unit, or buys at the merchants (one gold or unit less); where a computer hero knows Town Portal (it jumps with fewer than 300 points, from Cursed Ground, below Advanced to its own town on its level, and neither it nor the town's garrison hero learns there); nothing for a human seat. The engine's goldens hold no computer jump; T89b2 re-recorded those where a computer trades or buys.
- Community status: VCMI 1.7.5's gate (`teleportHero`) is free for every player and visits the target at once, and no VCMI AI uses it (`PathfinderOptions::useCastleGate` false, set by no AI; survey `E09-last-rules.md` §5.4); its market has one offer for every player (`IMarket::getOffer`, survey §4.3); the wiki is silent on the computer's.
- Sources: code reading (E31 T1a; E09 T86, survey `docs/rules/surveys/E09-last-rules.md` §4.1, §5.1; each slip's deciding addresses confirmed by a blind re-read at E09 T89b1, `E09-log.md` T89b1; decision 329: no batch TWN-9; Town Portal: E31 T1a1c and T6c2b, survey `E31-computer-player.md` §3.6 rules row 9, confirmed by a blind re-read at E09 T92c).
- Flag: none of its own: AI-QUIRK-1's `quirk.computer.original_ai_slips` (`ORIGINAL_COMPUTER_SLIPS`), read by `h3_game`'s `town::gate::Form::of` since T89b1, `town::market::trader` since T89b2 and `town::travel::computer_portal` since T92c (decision 323: no registry position, no profile value moved)
- Defaults: faithful = on (the computer's form, lot, gain and price, its Town Portal), strict-fixed = off (the human's gate, market and Town Portal for every player)
- Regression test: `crates/h3-game/src/town/tests/gate.rs`, `twn_cgt_002_a_computer_s_jump_takes_100_points_at_least_0_and_makes_no_arrival` and `twn_cgt_002_the_human_s_form_for_a_human_seat_without_the_flag_and_an_ally_s_visitor`; `crates/h3-adventure/src/town/gate/tests.rs`, `the_computer_s_form_takes_its_points_after_the_move_at_least_0`; the market (T89b2): `crates/h3-adventure/src/market/tests/computer.rs` (the 98 cells, T-47's 3 781, the price grid), `crates/h3-adventure/src/state/tests/markets.rs`, `a_computer_s_window_trades_and_buys_at_its_own_lot_and_price`, `crates/h3-game/src/town/tests/market/computer.rs` (`twn_mkt_006_*`), `crates/h3-game/src/computer/trades/tests.rs`, `the_computer_s_trades_are_at_its_own_lot_and_gain`; Town Portal (T92c): `crates/h3-game/src/town/tests/travel/computer.rs`, `twn_tpt_004_a_computer_s_portal_makes_no_arrival`, `twn_tpt_004_a_computer_s_portal_jumps_short_of_its_points_to_0`, `twn_tpt_004_no_ground_and_the_owner_s_nearest_town_on_the_level`, `twn_tpt_004_a_computer_s_points_and_cost_are_the_destination_s`, `twn_tpt_004_a_computer_s_refused_jump_changes_nothing`; `crates/h3-adventure/src/state/tests/portal.rs`, `the_computer_s_jump_tests_no_points_and_goes_to_its_own_towns_on_the_level`, `the_computer_s_jump_is_refused_where_a_hero_stands_the_caster_included`, `the_computer_s_jump_arrives_and_takes_its_points_at_least_0`
- Decided by / date: the user, 2026-12-10 (`TWN-Q52`; decisions 322, 323); entered by E09 T89b1, 2026-12-10 (the gate); the market's slips added by E09 T89b2, 2026-12-10; Town Portal added by E09 T92c, 2026-12-15 (decision 334)

### TWN-QUIRK-39 — The computer's jump at an ally's gateless Inferno
- Class: exploit-fix, no flag (another player's treasury and town changed by the computer's walk, and the gate's service without the gate; quirk candidate T-49; E09 design note §166, decision 322)
- Context / rules affected: town, the Castle Gate (TWN-CGT-001, TWN-CGT-002; `TownCommand::Build`'s `NotOwner`)
- Original behavior: the computer's plan offers a jump from a town of its hero's team (`pathfinder_castle_gate` 0x56A8A2: an ally's Inferno passes); the walk buys the gate at a town that never built it (`town_buy` 0x5BF3C0 at 0x430433 and 0x43049E, the result dropped), which charges the town's owner (0x5BF44C: an ally's treasury and day's build; a computer ally first trades for it, a human ally is not asked), and jumps whether or not the purchase succeeded.
- Intended/expected behavior: no player's treasury pays another's jump and no jump leaves a town without a standing gate: `TownCommand::CastleGate` refuses a gateless source (`NoGate`) and `TownCommand::Build` refuses an ally's town (`NotOwner`), so the computer's walk is played as its own builds and the gate; nothing is built for it.
- Impact: none on a game the engine plays (the case cannot be expressed); the original's computer allied with an Inferno's owner only.
- Community status: VCMI 1.7.5 buys nothing at a jump and no VCMI AI uses the gate (survey `E09-last-rules.md` §5.4); the wiki is silent.
- Sources: code reading (E09 T86, survey `docs/rules/surveys/E09-last-rules.md` §5.1, §5.8; the purchases' dropped results confirmed by the blind re-read at E09 T89b1); exploit-fix, no confirmation needed.
- Flag: none (fixed in every profile)
- Defaults: faithful = fixed, strict-fixed = fixed
- Regression test: `crates/h3-game/src/town/tests/gate.rs`, `each_refusal_changes_nothing_in_its_order` (`NoGate` at a gateless source, an ally's town no destination)
- Decided by / date: the user, 2026-12-10 (`TWN-Q52`; decision 322); entered by E09 T89b1, 2026-12-10
