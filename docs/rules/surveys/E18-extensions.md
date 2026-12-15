# E18 — the counts audit (T1): what in the crates stops HotA's and WoG's counts

E18 T1, 2026-12-01 (a `shared/` session). Reading only. Input for ADR-0031 (E18 T2) and, at T6,
for the lanes' inboxes (Q60 decision 4: the findings are fixed by the owning lanes alongside the
base game). The counts come from the two surveys (`E34-hota.md` §6, `E35-wog.md` §5.1).

## 0. How this was made and how to read it

- **Method.** Seven sub-agents read the crates by lane (grep, then the matched slices; no build),
  each against the same brief: the counts below; fixed arrays, consts, bit sets, closed enums or
  matches over content, narrow ids, validation bounds, encoding and wire sizes, number-to-key
  tables. The session read the shared core itself and spot-checked a sample of the hard rows
  against the code (CT-5, CT-44, CT-68, CT-103, CT-36, CT-59: as reported). Paths are under
  `crates/` unless named; line numbers as at `master` 360fe56. Test code was skipped.
- **Out of scope:** the clients (`clients/`, E18's non-goals; E34's M5, E35's increment 12), and
  `python/` except where it mirrors a Rust encoding size.
- **Severity.** **hard**: breaks at the new count (out of bounds, overflow, a refused value, a
  closed enum, a fixed encoding size), *silent* where it gives a wrong result without an error;
  **soft**: a SoD constant or capacity that still works, or works if changed in one place, but
  should be a parameter or derived from data; **port**: a reader or a port of one original's code
  whose SoD shape is right for SoD (the harvest of SoD's tables, the ported map generator, SoD's
  map writer, the measuring tools): an extension gets its own reader or tables, and the port must
  refuse content it has no row for instead of misreading it (open point O1).
- **Ids** `CT-<n>`, by lane. Each lane's rows are its inbox items at T6 (§6).

## 1. The counts

| Count | SoD | HotA 1.8.1 | WoG (ERA 2.304) |
|---|---|---|---|
| towns | 9 | 12 (Cove, Factory, Bulwark) | 9 |
| creature original numbers | 0–149 | to 199 | to 196 (ERA's ERM cap) |
| creature levels | 1–7 | 1–7 | **1–8** |
| a town's dwellings | 7 levels × (base, one upgrade) | **two level-7 dwellings** (Factory), **a second upgrade** (Cove's Pirate) | an 8th level above each 7th |
| heroes / classes | 156 / 18 | 215 / 24 | + some / 18 |
| specialty kinds | 8 (0–7) | + kind 8 (Frederick) | + 2 |
| artifact original numbers | 0–143 | to 165 | to 170, + 10 Commander artifacts |
| secondary skills | 28 | 30 | 28 |
| terrains | 10 | 12 (Highlands, Wasteland) | 10 |
| spell numbers | 0–80 | to 81 | about the same |
| war machines | 4 | 5 (the Cannon) | 4 |
| map side | ≤ 144 | 180, 216, 252 (H, XH, G) | ≤ 144 |
| map formats | 0x0E, 0x15, 0x1C | 0x20 with sub-versions | 0x33 |
| banks, object classes | SoD's | + 12 banks, new subtypes and classes | new classes |
| battlefields | SoD's | + 3, + 60 obstacles, battles on ships | – |
| vehicles | the boat | four ship kinds, the Airship | – |
| town buildings | SoD's | new ones (the new towns'; Conflux's Vault of Ashes) | demolition: a built set that shrinks |

Unchanged: players 8, resources 7, army slots 7, primary skills 4, spell levels 5, skill levels 3.

**Already fine** (evidence in the agents' notes, kept here in one line each): content handles are
`u16` (`h3-kernel/src/handle.rs:14`), so are `HeroId`, `TownId` and the wire's handles; no
`match` on a faction, terrain or creature number in the battle, the adventure's movement, the
town's construction and Tavern, the battle AI or the server; terrains, factions, obstacles,
battlefields, sieges, hero pools and Tavern weights are tables; spells fit every capacity
(`MAX_SPELLS = 128`, the guild's `u128`, the battle's `[u64; 2]`, the encodings); buildings fit
`BuildingSet(u64)` (SoD's largest record 38); map sides fit every coordinate type (`u16`, the
import's `u8` to 255, `usize` grids); the hero's sets are `Vec<u64>` by the highest index; the
observation carries handles as scalars (no one-hot by content); the wire's key tables are `Vec`s.

## 2. The findings

### shared

| Id | Where | What | Count | Severity | Fix |
|---|---|---|---|---|---|
| CT-1 | `h3-content/src/effect.rs:760`, `:1259` | `TOWN_GROWTH_LEVELS = 7`, a `town_growth` effect's level validated `1..=7` | levels → 8 | hard | the bound from the town part's level count (CT-66), one place; **done** (E09 T91a, decision 330): an engine capacity of 8 (ADR-0031 point 7), the message `1..=8`; the town part's lines past it grow no Legion (`h3-pack`'s and `h3-content`'s tests: level 8 compiles, 9 refused) |
| CT-2 | `h3-content/src/quirks.rs:14`, `:567` | `MAX_QUIRKS = 128`, the profile a `u128` (68 used) | flags + ~40 (W5) | soft | widen to a fixed bit array when the registry passes ~120 |
| CT-3 | `h3-contracts/src/hero.rs:281` (read at `h3-battle/src/hero.rs:377`) | `EffectSource::Building { index: u8 }` | buildings | soft | fine below 256 per record |

### battle

| Id | Where | What | Count | Severity | Fix |
|---|---|---|---|---|---|
| CT-4 | `h3-content-battle/src/params.rs:136`, `:106`, `:221`; `h3-pack-battle/src/lib.rs:297` | `WAR_MACHINE_KINDS = 3` sizes `war_machine_positions` and refuses other lengths | war machines → 5 | hard | a ruleset table of machine kinds; positions a list |
| CT-5 | `h3-battle/src/state.rs:366-385`, `:51`, `:46-64`, `:412`, `:437` | a machine's kind by literal indices (shooter 0, ammo 1, tent 2, Catapult last); `RECORD_ORDER = [CATAPULT_KIND, 0, 2, 1]`; Ballista-only rules by `kind == 0` | → 5 | hard | look machines up in the table of CT-4; the Ballista's rules by its kind's data (the Cannon is a shooter too) |
| CT-6 | `h3-battle/src/hero.rs:77-81`, `:136-140`, `:564-574`, `:49-54`; `estimate.rs:155`; `command.rs` | one named field and command per machine (`ballista`, `tent`, `catapult`) | → 5 | hard | the hero's machine controls a list by kind |
| CT-7 | `h3-content-battle/src/spell.rs:730`, `:738`, `:750`; `h3-pack-battle/src/lib.rs:878` | `SPECIALIST_LEVELS = 7`, `CreatureLevel([u8; 7])`, the pack a fixed array; level 8 clamps to 7's value | levels → 8 | hard | a list by the level count, "higher levels take the last" kept |
| CT-8 | `h3-content-battle/src/params.rs:35`; `h3-battle/src/morale.rs:95` | `MAX_AURA_VALUES = 8` (refused above), the modifier pool sized by it | new auras | soft | check the packs' counts; fails loudly |
| CT-9 | `h3-content-battle/src/ruleset.rs:37`; `h3-battle/src/created.rs:24` | `MAX_SUMMON_SPELLS = 4`, the created stacks' templates sized by it | WoG's summons | soft | raise or size by the ruleset |
| CT-10 | `h3-battle/src/state.rs:69`, `:76-79`; `h3-content-battle/src/params.rs:17` | 21 stack slots per side (army, machines, Catapult, turrets, created) | a 5th machine, the Commander | soft | recompute the budget; the asserts stay |
| CT-11 | `h3-battle/src/state.rs:86`, `:1190` | `MAX_BACKGROUND = 2` | + 3 battlefields | soft | the bound from the battlefield's data |
| CT-12 | `h3-battle/src/natural.rs:23`, `:28`; `h3-content-battle/src/ruleset.rs:88` | 16 removable obstacles, 8 hexes a type | + 60 obstacles | soft | check HotA's shapes; refused loudly |
| CT-13 | `h3-content-battle/src/siege.rs:23-29`; `h3-pack-battle/src/lib.rs:262` | siege geometry: 8 wall targets, 3 turrets, 4 Ballistics levels | the new towns' sieges | soft | structure counts; check against HT-3 |
| CT-14 | `h3-battle-ai/src/hero.rs:209`, `spells/harms.rs:23`, `binds.rs:15`, `scores.rs:176` | stack masks `u64` (`STACK_CAPACITY <= 64` asserted), record bits `u32` | stacks per side (CT-10) | soft | the assert flags it |
| CT-15 | `h3-battle-ai/src/spells/defenses.rs:19` | `MAX_LEVEL: u8 = 5` | spell levels (unchanged) | soft | from the ruleset |
| CT-16 | `h3-harvest/src/lib.rs:40`, `:263-306`, `:445` | `CREATURE_COUNT = 150`: CRTRAITS and the executable's table must have 150 rows | creatures | port | the `hota` and `wog` harvest modules read their own row counts |
| CT-17 | `h3-formats/src/exe.rs:710-760` | `KNOWN_BUILDS`: one build's counts (150, 156, 81, 144, 9) | all | port | per build by design; HotA.dll and ERA need readers of their own |
| CT-18 | `h3-formats/src/exe/towns.rs:15-32` | the executable's town record: 14 creatures, 41 map slots, 44 building ids | levels, dwellings, buildings | port | an extension's town records come from its own source |
| CT-19 | `h3-harvest/src/towns.rs:99-101`, `:179`, `:902`, `:927`, `:1064` | 7 levels × (base, upgrade), dwelling building = 30 + level | the town tree (§3) | port | the extension's harvest writes the tree's new shape (CT-70); **done** (E09 T91b, `cross-lane` battle): the SoD harvest writes `[line, step]`, the packs regenerated; an extension's harvest is E34's and E35's |
| CT-20 | `h3-harvest/src/towns.rs:55-91` | `Building.txt`, `BldgSpec.txt`, `Dwelling.txt` row layouts by faction | new buildings, 12 towns | port | per-edition layouts as data |
| CT-21 | `h3-harvest/src/heroes.rs:21-30`, `:336` | fixed column counts of HCTRAITS, HOTRAITS, SPTRAITS | 12 towns (HotA's columns) | port | a column map per edition |
| CT-22 | `h3-harvest/src/heroes.rs:1456-1580` | specialty kinds matched 0–7 (6 absent), others reported unmodelled | kinds + 1, + 2 | soft | new kinds as hero effects (Tier 3) |
| CT-23 | `h3-harvest/src/heroes.rs:37-46` | `TABLE_SKILLS`: 13 skills' effects by SoD number | skills → 30 | soft | rows for Interference and Runes |
| CT-24 | `h3-harvest/src/artifacts.rs:21-44`, `:353`, `:380-386` | artifact rows must equal the executable's 144; the pack chosen by id prefix (AB first, SoD after) | artifacts → 171 | port | per-edition table and pack-of-id map (HotA and WoG both from 141) |
| CT-25 | `h3-harvest/src/lib.rs:477-486`, `:657-690`, `:720`, `:826`, `:842` | creature and town ownership split `base`/`ab`/`sod` | ids from 150 | port | a pack per extension, ids from its gap-fill |
| CT-26 | `h3-harvest/src/gapfill.rs:132`, `:228`; `battlefields.rs:14-16`; `split.rs:36` | battlefields only for `base`, `sod` | + 3 battlefields | soft | the extension pack joins `PACKS` |
| CT-27 | `h3-harvest/src/sieges.rs:18-42`; `h3-formats/src/exe.rs:1148`, `:1286` | WALLS.TXT a block of 18 parts per town | 12 towns | port | blocks counted from the table |
| CT-28 | `h3-formats/src/exe.rs:380`, `:1020`, `:171`, `:889` | the executable's RMG object types 232, bank stacks 7, obstacle shapes | object classes | port | HotA's generator reads HotA.dll |
| CT-29 | `h3-formats/src/lod.rs:24-30` | LOD limits (10 000 entries) | HotA's `.lod`, WoG's `.pac` | soft | check HotA's archives; a `.pac` reader is new |
| CT-30 | `h3-experiment/src/lib.rs:80-90`, `:97` | `FACTIONS: [&str; 9]`, SoD's building bits | towns, buildings | port | the measuring tool writes SoD maps; extension maps would need it widened |
| CT-31 | `h3-experiment/src/lib.rs:171`, `:1192`, `:1042`, `:3063`; `tables.rs:19-21`, `:213` | SoD map-format fields: 70 spells, 4 skill bytes, sizes to 144, class numbers | spells, sizes | port | as CT-30 |
| CT-32 | `h3-cli/src/main.rs:230-235` | the computer bench's pack list `base`, `ab`, `sod` | extension packs | soft | packs from an argument |

### adventure

| Id | Where | What | Count | Severity | Fix |
|---|---|---|---|---|---|
| CT-33 | `h3-adventure/src/ruleset.rs:83`, `:263`, `:943`, `:971`, `:1180`, `:1188`, `:1905`; `ruleset/objects.rs:1549`; `state/holds.rs:117`; `h3-pack-adventure/src/lib.rs:430`, `:694` | `DWELLING_LEVELS = 7`: random dwellings' tables `[_; 7]`, guard and free-level bounds | levels → 8 | hard | a list by the level count |
| CT-34 | `h3-adventure/src/ruleset/trades.rs:142`; `state/hill_fort.rs:90-95` | the Hill Fort's `gold: [u8; 7]`; a level-8 creature pays the full price | levels → 8 | hard, silent | a list; refuse a short table |
| CT-35 | `h3-adventure/src/ruleset.rs:943`, `:971`, `:1180`; `ruleset/objects.rs:1549-1595` | a random dwelling resolves to one object type per (faction, level); the check wants the level's non-upgrade | two level-7 dwellings, a second upgrade | hard | a list per level and a draw (open point L6) |
| CT-36 | `h3-adventure/src/search.rs:1077-1078`, `:248`, `:278`, `:847` | the computer's search keeps path costs in `u16` (`as u16`), wrapping | sides → 252 | hard, silent | `u32` or saturate; is the wrap the original's? (L5) |
| CT-37 | `h3-adventure/src/state/boats.rs:42`; `setup.rs:324`; `observe.rs:228`; `state/shipyards.rs`; `movement.rs:81-109`; `state/passage.rs:30-50` | one vehicle: sails on water, one points table, its kind a picture | ships, the Airship | hard | a vehicle kind with data (passage, points, price, battlefield) (L7) |
| CT-38 | `h3-adventure/src/state.rs:2415-2437`; `ruleset.rs:432-449` | one deck, one two-boats field, one sea terrain | ship battles | soft | the field by the vehicle's kind |
| CT-39 | `h3-heroes/src/choice.rs:14-68`, `:179-215` | the level-up choice reads a skill by its position (SoD's number) | skills → 30 | soft | a per-skill value in the pack; position-independent |
| CT-40 | `h3-adventure/src/ruleset/banks.rs:22-36`; `state/banks.rs:83` | banks: ≤ 4 levels, ≤ 4 guard groups, 4 artifact classes | + 12 banks | soft | check HotA's banks |
| CT-41 | `h3-adventure/src/command.rs:611-624`; `state/altar.rs:59`, `:270` | the Altar's places: worn 32 bits, backpack 64 | Commander artifacts | soft | widths from the core, a second holder |
| CT-42 | `h3-adventure/src/state/pool.rs:14-19` | `ANY_CLASS: [ArtifactClass; 4]` | a new class | soft | from `ArtifactClass::ALL` |
| CT-43 | `state/hill_fort.rs:123`; `state/banks.rs:74`; `split.rs:91`; `state.rs:2647`; `answer.rs:181` | an upgrade is `upgrades(creature).first()` | a second upgrade | soft | a rule per site |
| CT-44 | `h3-map/src/model/mod.rs:14-44`; `parse/mod.rs:113`; `error.rs:26` | `enum Version { RoE, Ab, Sod }`, other codes refused | 0x20, 0x33 | hard | a format = code + sub-version (ADR-0031 point 9) |
| CT-45 | `h3-map/src/parse/mod.rs:41-246` (about 12 branches) | the layout chosen by `== Version::X` | 0x20, 0x33 | hard | layout flags as the version's methods |
| CT-46 | `h3-map/src/model/mod.rs:47-61`; `parse/mod.rs:40`, `:58` | the header's hero and artifact bit-set sizes per version (156, 144) | heroes, artifacts | hard | per format |
| CT-47 | `h3-map/src/model/mod.rs:70`; `parse/mod.rs:172`; `parse/objects.rs:563` | town sets 16 bits | towns → 12 | soft | fits; a format value |
| CT-48 | `h3-map/src/parse/mod.rs:61` | `bits(9, "banned spells")`, `bits(4, "banned skills")` | spells → 82 | hard | widths per format |
| CT-49 | `h3-map/src/model/mod.rs:81-85`; `parse/objects.rs:116`, `:416`, `:456` | hero and spell codes one byte | 215, 82 | soft | fits |
| CT-50 | `h3-map/src/limits.rs:3`, `:42` | the reader's defaults: side 144, 156 placeholders, 28 skills | sides, heroes, skills | hard | defaults per format |
| CT-51 | `h3-map/src/import/codes.rs:9-20`; `import/mod.rs:1153`, `:1165` | `TERRAINS: [&str; 10]` | → 12 | hard | the edition's table (point 9) |
| CT-52 | `h3-map/src/import/codes.rs:630`; `import/mod.rs:1604` | `CREATURES`, SoD's numbering | from 150 | hard | per edition |
| CT-53 | `h3-map/src/import/codes.rs:941`; `import/mod.rs:1485`, `:1519` | `ARTIFACTS: [&str; 141]`; banned bits past 141 dropped by `.min` | from 141 | hard, silent | per edition; never truncate |
| CT-54 | `h3-map/src/import/codes.rs:780`; `import/mod.rs:1292` | `HERO_TYPES: [&str; 156]` | → 215 | hard | per edition |
| CT-55 | `h3-map/src/import/codes.rs:1087`, `:1198`; `import/mod.rs:1034` | `SPELLS: [&str; 81]`, `SKILLS: [&str; 28]`; "all skills" built from SoD's 28 | spells, skills | hard | per edition; "all" from the ruleset |
| CT-56 | `h3-map/src/import/codes.rs:286`; `import/mod.rs:788`, `:850` | `FACTIONS: [&str; 9]` | → 12 | hard | per edition |
| CT-57 | `h3-map/src/import/mod.rs:20`, `:218`, `:772`, `:787` | random-dwelling level codes 0–6 | levels → 8 | hard | the format's levels, the ruleset's count |
| CT-58 | `h3-map/src/import/codes.rs:112`, `:196`, `:98`, `:250` | subclass tables: dwellings 80, mines 8, banks 7 | banks, dwellings | hard | per edition, as data |
| CT-59 | `h3-map/src/import/codes.rs:476-500`; `parse/objects.rs:79-146`, `:157` | a closed `match` over SoD's classes; an unknown class reads `Body::None` without its bytes | new classes | hard | the body kind per format; refuse unknown classes |
| CT-60 | `h3-map/src/import/mod.rs:516-518` | an object of a class not in the table is dropped without an error | new classes | hard, silent | refuse (point 9); **done** (E12 T9, ADV-OBJ-012): it was kept as an untyped blocker, not dropped; now a class without a type is a blocker only when the adventure part names it scenery (each pack's `scenery` ranges, HotA's and WoG's their own) or E12 lists it (`ADV-STUB-24`), any other refused, `ImportError::Class` (`h3-map`'s `the_class_rule_sorts_every_class`) |
| CT-61 | `h3-map/src/parse/objects.rs:82`; `import/codes.rs:488-497` | random monsters by level: classes 71–75, 162–164 | level 8 | hard | through CT-59's table |
| CT-62 | `h3-map/src/import/codes.rs:327-330`; `import/mod.rs:672` | `BOAT_KINDS = 3` | ships | hard | from the pack |
| CT-63 | `h3-map/src/import/codes.rs:344-365` | `scenery`, `GROUND_PICTURES: [_; 88]` | terrains | soft | per-terrain data |
| CT-64 | `h3-map/src/writer.rs:226-235`, `:370-385`, `:410`, `:1083`; `writer/extras.rs:98-107` | the writer: SoD's format, counts, `enum Terrain` of 10, bit sets of 28 skills and 9 towns | all | port | SoD's writer (staged maps); a format parameter if a lane writes HotA maps |
| CT-65 | `h3-game/src/observe.rs:311-318` | `HireSeen::Town { index }`: "level − 1, + 7 upgraded" | the town tree | hard | follows CT-67's index; **done** (E09 T91e, `cross-lane` adventure): the index documented as the part's flat `line − 1 + lines × step` |

### town

| Id | Where | What | Count | Severity | Fix |
|---|---|---|---|---|---|
| CT-66 | `h3-towns/src/ruleset.rs:30`; `ruleset/compile.rs:559-560` | `MAX_CREATURE_LEVELS = 7`; more levels refused | levels → 8 | hard | a town-part parameter: the most levels of an enabled record; **done** (E09 T91b to T91e): `MAX_CREATURE_LEVELS` gone; the part's `lines()`, `steps()`, `levels()`, `indexes()` from the enabled records, bounded by the engine's capacities `MAX_LINES` 15, `MAX_STEPS` 4, `MAX_CREATURE_INDEXES` 32, a record or part past one `TownCompileError::Capacity` (`h3-towns`' `a_record_s_lines_and_the_part_s_indexes_are_within_the_engine_s_capacities`) |
| CT-67 | `h3-towns/src/record.rs:18-20`, `:52` | `CREATURE_INDEXES = 14`, `available: [u16; 14]`, index `level − 1 (+ 7)` | the tree | hard | index by (line, step) (§3); **done** (E09 T91d1, T91e): the index `line − 1 + lines × step` (`TownRuleset::index_of`, `line_step`), `available: [u16; MAX_CREATURE_INDEXES]`, `CREATURE_INDEXES` gone |
| CT-68 | `h3-towns/src/growth.rs:71-75`, `:79-115` | `index_bit` packs into a `u16`, 0 past level 7: such a dwelling never grows | levels → 8 | hard, silent | a set by the index count; refuse at compile; **done** (E09 T91d1, T91d2a): the growing set a `u32` of the part's indexes (`TownGrowth`), a part past 32 indexes refused |
| CT-69 | `h3-towns/src/ruleset/compile.rs:565-571`, `:921-926` | a level is its position in `creatures`; a dwelling unique by (level, upgraded) | two level-7s | hard | lines by position, the level from the creature; **done** (E09 T91b, T91d2b): lines by position, the level the base's core level, non-decreasing, several lines a level; a dwelling unique by (line, step) |
| CT-70 | `h3-towns/src/ruleset.rs:343-360`; `h3-pack-towns/src/lib.rs:400-404`, `:527-532`; `packs/*/towns.toml` | `Dwelling` / `Horde { level, upgraded: bool }`, TOML `[n, bool]` | the tree | hard | `{ line, step }`; **done** (E09 T91b): `Dwelling` / `Horde { line, step }`, TOML `[line, step]` |
| CT-71 | `h3-towns/src/ruleset.rs:233-240`, `:630-636`; `h3-pack-towns/src/lib.rs:359`, `:567-576` | `upgrade: Option`; a third creature on a level refused | a second upgrade | hard | `upgrades` a list; **done** (E09 T91b, T91d2a): a line one to four creatures, each step an upgrade of the one before; a branch (HotA's Sea Dog) `TWN-STUB-29`, E34's |
| CT-72 | `h3-towns/src/growth.rs:132`, `:201-256`; `recruit.rs:56-60`, `:165-172`; `garrison.rs:174`; `h3-game/src/town/growth.rs:137` | binary base ↔ upgrade rules by `index ± 7` | the tree | hard | over a line's steps (§3); **done** (E09 T91d2a): growth, first creatures, hire, upgrade and the garrison week over a line's steps (the 3-step fixtures in `h3-towns` and `h3-game`) |
| CT-73 | `h3-towns/src/store.rs:307` | the state hash writes the 14 counts | the index count | hard | hash the part's count of entries (no length: the ruleset fixes it), so SoD's hashes stay; **done** (E09 T91d1): the hash writes the part's `indexes()` counts without a length; SoD's bytes unchanged |
| CT-74 | `h3-map/src/import/town.rs:323` | copies the format's `[u16; 7]` into `[u16; MAX_CREATURE_LEVELS]` | levels → 8 | hard (build) | copy into the first 7; **done** (E09 T91c, T91d2b): the event's seven slots a `Vec` by line (`TownEventSetup::creatures`), padded or cut to the part's lines at the setup |
| CT-75 | `h3-towns/src/ruleset.rs:396-407`; `ruleset/compile.rs:263-291` | `TownPatch` changes moat, siege obstacles, silo, Tavern only; a second record is `DuplicateTown` | Vault of Ashes, HT-46, WoG's 8th level on SoD's towns | hard | patch operations: buildings, creature lines, guild weights; **done** (E09 T91f): `TownPatch`'s line and building appends (the appended references in the appending pack's closure, the record compiled again, its ids kept); `synthetic-ext` appends a level-8 line and its dwelling to `vale` (`h3-pack-towns`' `the_expansion_s_appended_line_plays_through_the_part`); a guild weights' patch left to the first extension whose new spells need one, and HT-46's changed building effects E34's (ADR-0006 tier 3): the hota and wog lanes' inboxes |
| CT-76 | `h3-map/src/import/town.rs:24-34`, `:87-91`, `:183-186` | `FACTIONS: [&str; 9]`; codes 9–11 refused, allowed bits 9–11 dropped | → 12 | hard, silent | the edition's table; **done** (E09 T91c): `TownFormat` by edition (the factions' codes, allowed bits past them dropped); HotA's 0x20 row E34's, WoG's 0x33 E35's |
| CT-77 | `h3-map/src/import/town.rs:84-85` | RoE's "all eight ⇒ Conflux" sets bit `len − 1` | → 12 | hard, silent | name Conflux's code; **done** (E09 T91c): Conflux's code named in the table, RoE's rule by edition |
| CT-78 | `h3-map/src/import/town.rs:42-45`, `:381-384` | `CONFLUX_HEROES = 128..144`, 156 hero codes | → 215 | hard, silent | the edition's table; **done** (E09 T91c): the hero codes and RoE's extra heroes in the edition's table |
| CT-79 | `h3-towns/src/growth.rs:30`, `record.rs:240`, `setup.rs:154`; `h3-game/src/town/events.rs:101`, `growth.rs:123`, `view.rs:90` | arrays sized by the two consts | levels | soft | follow CT-66; **done** (E09 T91d1, T91e): arrays sized by the engine's capacities; the views and the wire by `h3_towns::Counts` of the part's indexes |
| CT-80 | `h3-map/src/import/town.rs:49`, `:232` | `TOWN_SPELLS = 70`, SoD's spell codes | spells | soft | per format; **done** (E09 T91c): the spells in the edition's table |
| CT-81 | `h3-towns/src/ruleset/compile.rs:544` | the garrison week's weights bounded by 7 | levels | soft | the part's count; **done** (E09 T91d1): bounded by the Legion's capacity `TOWN_GROWTH_LEVELS` (8, one to seven weights); a drawn level without a line grows nothing |
| CT-82 | `h3-towns/src/ruleset.rs:32-34`; `setup.rs:40` | `BUILDING_SLOTS = 41` (the h3m's bits) | 0x20's buildings | soft | per format; **done** (E09 T91c): `SlotSet` 64 slots (`MAX_BUILDING_SLOTS`), the slots the format's table's; whether 0x20 renumbers them E34's |
| CT-83 | `h3-map/src/writer/town.rs:27-36`, `:64`, `:83`, `:202` | the writer's town: 7 event levels, 9 factions | – | port | as CT-64; **kept** (E09 T91c, T91d2b): SoD's writer with its own format types (seven event slots, nine factions), a port |
| CT-84 | `h3-towns/src/ruleset.rs:279-341` | `BuildingRoles`, a closed struct | new building effects | soft | a role per new effect (Tier 3); **handed on** (E09 T91f): a new effect's role is the extension epic's (E34's HT-46 and the new towns, E35's), ADR-0006 tier 3; the hota and wog lanes' inboxes |
| CT-85 | `h3-towns/src/setup.rs:330-339` | the standard start: levels 1 and 2 by chance | HT-61 | soft | the switch `town.starting_dwellings` (E35 §5.2); **handed on** (E09 T91b): lines 1 and 2's base dwellings, the compile requiring both; the switch `town.starting_dwellings` E35's (§5.2), the wog lane's inbox |

### rmg

The ported generator reads SoD's executable; its tables are SoD's by design (open point O1).

| Id | Where | What | Count | Severity | Fix |
|---|---|---|---|---|---|
| CT-86 | `h3-rmg/src/settings.rs:16`, `:278`; `part.rs:960`; `towns.rs:139`, `:508`; `template.rs:12` | `TOWN_TYPES = 9`, `[i32; 9]`, Conflux and Fortress as bits | towns | port | refuse other faction counts, or size from the ruleset; **done** (E14 T7e): the part's compile refuses a core of more than 9 factions, `RmgCompileError::Factions` (`h3-pack-rmg`'s `a_core_past_sods_factions_or_terrains_is_refused`) |
| CT-87 | `h3-pack-rmg/src/lib.rs:415`, `:428`; `h3-rmg/src/part.rs:107`, `:123`; `layout.rs:332`; `towns.rs:315-318` | zone town masks of 9 marks; draws `% 9` | towns | port | as CT-86 (a changed count changes the draws); **done** (E14 T7e): as CT-86, the same refusal and test |
| CT-88 | `h3-rmg/src/guards.rs:318-331` | `allowed = [false; 10]`: a faction past Conflux never fits | towns | hard, silent | size from the factions, or refuse; **done** (E14 T7e): unreachable from the packs, CT-86's refusal; a faction without a row is 9, which no zone allows (CT-90) |
| CT-89 | `h3-rmg/src/guards.rs:26-183`, `:332-377` | `GUARD_CREATURES = 145`, keys by number; a higher subclass faults to "no monster" | creatures | hard | key by content, size from the ruleset, or refuse; **done** (E14 T7e): keyed by content already (`CREATURE_KEYS`); a monster line (class group 54) past subclass 144 refused, `RmgCompileError::Monster` (`object_lines_past_sods_classes_are_refused`) |
| CT-90 | `h3-rmg/src/guards.rs:222-224` | a faction's handle taken as the original's town number | faction order | soft | through the pack's number; **done** (E14 T7e): the town by the faction's key (`FACTION_KEYS`, Castle 0 to Conflux 8), not its handle; none: 9 (`the_guards_take_a_creatures_town_by_its_factions_key`) |
| CT-91 | `h3-rmg/src/part.rs:115`, `:798`; `h3-pack-rmg/src/lib.rs:419`; `layout.rs:30-31`, `:353` | the zone's terrain mask a `u8` (8 marks) | terrains | port | `u16` (a hash version) if widened; **done** (E14 T7e): not widened, a core of more than 10 terrains refused, `RmgCompileError::Terrains` (`a_core_past_sods_factions_or_terrains_is_refused`) |
| CT-92 | `h3-rmg/src/part.rs:259-262`, `:957-969`; `h3-pack-rmg/src/lib.rs:385`; `painter.rs:34-40`; `objects.rs:178`, `:201` | `TERRAINS = 9` tables, the painter's terrain numbers | terrains | port | as CT-86; **done** (E14 T7e): as CT-91, the same refusal and test |
| CT-93 | `h3-rmg/src/settings.rs:20-41`; `template.rs:30` | `enum MapSize` S to XL | sides | port | HotA's generator (HT-62, HT-66); **no change** (E14 T7a) |
| CT-94 | `h3-rmg/src/settings.rs:104-121` | `enum MapFormat { RoE, AB, SoD }` gating rules | formats | port | as CT-93; **no change** (E14 T7a) |
| CT-95 | `h3-rmg/src/cells.rs:46`, `:82-99`; `partition.rs:402`, `:609`; `terrain.rs:45` | a zone's index in a byte (`i8`, −1 none) | zones ≤ 127 | soft | assert in the part's validation; **done** (E14 T7e): a template of more than 127 zones refused, `RmgCompileError::Zones` (`a_template_past_127_zones_is_refused`) |
| CT-96 | `h3-rmg/src/part.rs:249`, `:338-340`, `:952`; `objects.rs:30-34`; `towns.rs:35`; `mines.rs:42`; `plan/connect.rs:57-69` | `OBJECT_TYPES = 232`, classes `u8` | classes | port | as CT-86; **done** (E14 T7e): an `objects.txt` line of a class past 231 refused, `RmgCompileError::ObjectClass` (`object_lines_past_sods_classes_are_refused`) |
| CT-97 | `h3-rmg/src/part.rs:266-274`; `painter.rs:216` | picture and shape widths (127, 28, 6) | terrains | soft | re-check with HotA's data; **no change** (E14 T7a) |
| CT-98 | `h3-rmg/src/part.rs:106-110`; `h3-pack-rmg/src/lib.rs:415-428` | the template's zone fields; footprints 8 × 6 | templates | port | HotA's templates in its own format; **no change** (E14 T7a) |

### ai

| Id | Where | What | Count | Severity | Fix |
|---|---|---|---|---|---|
| CT-99 | `h3-sim/src/encounter/table.rs:16`, `:75-91`; `encounter.rs:210-790` | `LEVELS = 7`, one (base, first upgrade) pair per level | the tree, level 8 | hard | the faction's lines from the town part (L8) |
| CT-100 | `h3-sim/src/adventure/action.rs:422-432` | `BuildingMask = [bool; 64]` by the record's place | buildings | soft | capacity; follows `MAX_BUILDINGS` |
| CT-101 | `h3-sim/src/adventure/action.rs:261-393` | fixed heads: 14 worn, 8 backpack, 2 machine buildings, 4 University, 4 hire, 2 Tavern | artifacts, machines | soft | with `ACTION_ENCODING_VERSION` |
| CT-102 | `h3-sim/src/adventure/action.rs:366` | the cast head by `AdventureSpell::ALL` | adventure spells | soft | follows the adventure's enum |
| CT-103 | `h3-game/src/computer/artifacts.rs:172`, `:977`, `:47-65`, `:1118` | `TABLE: [&[Effect]; 144]` by **handle index**; past 144 (or another load order) an artifact is worth 0; the mean over 7–140 | artifacts | hard, silent | key by content key (O1); the extension's values as data |
| CT-104 | `h3-game/src/computer/artifacts.rs:819-886`; `towns.rs:401`, `:438`; `start.rs:262`, `:387` | `MAX_LEVELS` from the town's const, `index = level − 1 (+ 7)`; level 8 aliases "level 1 upgraded" | the tree | hard | follows CT-67; **done** (E09 T91b, T91d1, T91d2b, `cross-lane` ai): the computer reads a town's counts by the part's indexes and its SoD tables by the level's first line |
| CT-105 | `h3-game/src/computer/towns.rs:72-78`; `armies.rs:51-60`, `:181`; `skills.rs:21`; `objects/visits.rs:32`; `objects/fights.rs:33` | original numbers used as handle raws (Legion parts, Angels, Diplomacy, schools …) | load order | soft | resolve by key at the ruleset's load (O1) |
| CT-106 | `h3-game/src/computer/objects.rs:62-141`; `vision.rs:19`; `plan/reach.rs:83-111`; `walk/door.rs:33` | value tables by the original class number in a `u8`; others worth 0 | classes | soft | key by the pack's class |
| CT-107 | `h3-cli/src/ai/census.rs:34`, `:414-426` | the census: 9 towns, SoD versions and sizes | – | port | SoD maps only |
| CT-108 | `python/h3env/train/entity.py:49` | the creature embedding: 256 handles, clamped | SoD + HotA + WoG ≈ 250 | soft | raise with the encoding version before a combined game trains |

### server

| Id | Where | What | Count | Severity | Fix |
|---|---|---|---|---|---|
| CT-109 | `h3-protocol/src/wire/game.rs:1578`, `:1115`; `map/game.rs:895-905` | `TownBuildings.available: [u16; 14]` | the tree | hard | a list by the record's lines and steps, `PROTOCOL_VERSION`; **done** (E09 T91e, `cross-lane` server): `TownBuildings::available` and `Week::Of::creatures` lists by the part, protocol v141 |
| CT-110 | `h3-protocol/src/wire/game.rs:1121`; `map/game.rs:1106` | `HireSeen::Town { index: u8 }`'s meaning | the tree | soft | follows CT-67; **done** (E09 T91e, `cross-lane` server): `HireSeen::Town`'s index documented as the part's |
| CT-111 | `h3-protocol/src/wire/game/command.rs:99-154`, `:831`; `map/game/command.rs:351-380`; `wire/game.rs:1564`, `:1572` | building `u8`, sets `u64`, `MAX_BUILDINGS = 64` | buildings | soft | capacity (SoD 38 a record) |
| CT-112 | `h3-protocol/src/map/mod.rs:852` | binders as a `u64` mask, `0..64` | stacks | soft | the mask's own width |
| CT-113 | `h3-protocol/src/map/mod.rs:808` | `Stack.id` saturates to 255 | stacks | soft | an error, or `u16` |
| CT-114 | `h3-protocol/src/codec.rs:15`; `wire/game/command.rs:215` | client frames 4 096 bytes: a path of ~150 steps | sides → 252 | soft | bound the path, or raise |
| CT-115 | `h3-protocol/src/record.rs:32`; `h3-server/src/config.rs:637-696` | outbound 2 MiB, records 512 KiB | a G map's snapshot (127 008 tiles) | soft | confirm against a G map |
| CT-116 | `h3-protocol/src/wire/game/command.rs:440-445` | Altar and University answers: worn `u32`, backpack `u64` | Commander artifacts | soft | positions as a list |
| CT-117 | `h3-protocol/src/wire/game/fold.rs:50-52`, `:1396`, `:1457` | footprints 8 × 6 in a `u64` | objects | soft | a format constant |
| CT-118 | `h3-server/src/bin/h3-server-journals.rs:99` | the journal bench's map is SoD XL | sides | soft | add a G map |

## 3. The town tree (HotA's (4), WoG's W10)

TWN-GRO-001 indexes 7 levels ("level − 1 the creature, level − 1 + 7 its upgrade",
`docs/rules/catalog/town.toml:1076`, its source "building 30 + i … 37 + i"). Today a town's
creature *line is its level*, with one optional upgrade.

- **(a) Two level-7 dwellings (Factory).** A second level-7 creature cannot be an 8th entry (its
  level is 7, and an 8th entry is refused), its dwelling `[7, false]` is "a dwelling twice", it has
  no count index, and a horde or `week_of` cannot say which line it means (CT-66, CT-69, CT-70).
  **Shape:** separate the line from the level: `creatures` a list of lines, each with its level
  from the creature (non-decreasing) and its upgrades; dwellings and hordes name a line and a step.
- **(b) A second upgrade (Cove's Pirate).** A third creature on a level is refused, there is no
  step 2 and the base ↔ upgrade rules are binary (CT-71, CT-72). **Shape:** `upgraded: bool` →
  `step`; the core already allows several upgrades a creature (`MAX_UPGRADES = 3`). "The highest
  step ever built grows, takes the lower steps' counts and sells them all", if a chain; a branch
  (Corsair *or* Sea Dog) needs a supersede relation of its own (L3).
- **(c) An 8th level (WoG).** The 8th entry is refused; setting the const to 8 breaks the import's
  build (CT-74) and changes every SoD game's state hash and wire (CT-73, CT-109). **Shape:** the
  level and step counts are the town part's, from the enabled records (7 × 2 under SoD); the WoG
  pack appends a level-8 line to SoD's nine records (needs CT-75's patch); its dwelling requires
  the upgraded level-7 dwelling (data); TWN-GRO-001 holds as it stands once worded by line and
  step. The army upgrade 7↑ → 8 is the core's `upgrades`, not the tree.

Index = line + lines × step, sized by the part: every reader of the 14-slot layout follows
(CT-65, CT-99, CT-104, CT-109, CT-110; the harvest CT-19).

## 4. Seen in passing: the new state (ADR-0031 point 8)

- **Per-stack state (W6):** `ArmyStack { slot, creature, count }` (`h3-contracts/src/lib.rs:71`)
  and the battle's `Stack` carry none.
- **A second participant (W7):** `BattleSetup.heroes: [Option<BattleHero>; 2]` (`lib.rs:121`),
  the battle's `heroes: [Option<HeroRecord>; 2]`, `StackOrigin` without a Commander, the game's
  battle sides (`h3-game/src/state/battle.rs:259`), the wire's `own_hero`; the side's stack budget
  (CT-10) and the computer's army plans assume one hero.
- **Objects made during play (W9):** the import's `ObjectSetup` holds only the map's objects and
  "no object added in play is a ground" (`h3-adventure/src/state.rs:2440`); boats already are
  records appended to a table and never removed (`state/boats.rs:55`), the model to follow.
- **A shrinking built set (W9):** the town's `built` is "every building ever built", the standing
  ones derived by supersession (`h3-towns/src/record.rs:42-45`); growth reads the ever-built set;
  the computer (`h3-game/src/computer/towns.rs:564`) and the wire (`wire/game.rs:1572`) too.
- **The manifest** (`h3-protocol/src/wire/game/manifest.rs:20-40`) has packs, profile and hashes;
  no ranking and no options yet (ADR-0031 point 6, the server lane's part).

## 5. Open points

**For ADR-0031's checkpoint (E18 T2):**

- **O1 Ports of one original.** The harvest of SoD's tables, the ported map generator, the
  computer player, SoD's map writer and the measuring tools read or reproduce one original; their
  SoD tables are right for SoD. Proposed: they keep them, an extension's original gets its own
  reader, tables or port (HotA's generator HT-62; E34 T2a's and E35 T2a's harvest modules), and
  every port **keys its tables by content key, never by handle position**, and refuses content it
  has no row for (or gives it a documented default) instead of misreading it (CT-88, CT-89,
  CT-103, CT-105). The `port` rows then need only that, not generality.
- **O2 A town's dwellings are lines and steps,** not (level, upgraded), in every context and on
  the wire (§3); the counts are the town part's, from the enabled records.
- **O3 Growing a count keeps SoD's hashes:** a list whose length the ruleset fixes is hashed
  without a length (CT-73), so a SoD game's hashes and replays stay.
- **O4 Formats and unknown objects:** a map format is a code and a sub-version with its layout;
  an unknown format or object class is refused, never skipped (CT-44, CT-59, CT-60).

**For the lanes, when they build** (observation or a rule question first):

- **L1** (battle, hota) The Cannon beside the Ballista or in its place (HT-8; CT-4 to CT-6).
- **L2** (town, hota) Factory's second level-7 line against data keyed by level (the map's town
  events, random garrisons, `week_of`, Legion, the month's creature).
- **L3** (town, hota) The Sea Dog: a chain after the Corsair or a branch beside it.
- **L4** (town, wog) WoG's 8th level as a line of its own (§3 (c) assumes so).
- **L5** (adventure, ai) The search's `u16` path cost (CT-36): the original's wrap kept on SoD's
  sizes behind a flag, or widened for all.
- **L6** (adventure, hota) What a random level-7 dwelling draws in a Factory (CT-35).
- **L7** (adventure, hota) A vehicle record (passage, points, price, battlefield) for the ships
  and the Airship (CT-37, CT-38, CT-62): the lane's design when HT-24 is built.
- **L8** (ai) The encounter sampler from the town part's lines (CT-99).
- **L9** (ai) The creature embedding's capacity before a combined game trains (CT-108).

## 6. For T6: the inboxes

Each lane gets its section of §2 as one inbox item (its hard rows first, the `port` rows with O1's
answer), plus §3 for the town, battle (harvest), adventure, ai and server lanes and its L points.
The hota and wog queues get the pointer and the lifted E18 block.

| Lane | Hard | Soft | Port |
|---|---|---|---|
| shared | CT-1 | CT-2, CT-3 | – |
| battle | CT-4 to CT-7 | CT-8 to CT-15, CT-22, CT-23, CT-26, CT-29, CT-32 | CT-16 to CT-21, CT-24, CT-25, CT-27, CT-28, CT-30, CT-31 |
| adventure | CT-33 to CT-37, CT-44 to CT-46, CT-48, CT-50 to CT-62, CT-65 | CT-38 to CT-43, CT-47, CT-49, CT-63 | CT-64 |
| town | CT-66 to CT-78 | CT-79 to CT-82, CT-84, CT-85 | CT-83 |
| rmg | CT-88, CT-89 | CT-90, CT-95, CT-97 | CT-86, CT-87, CT-91 to CT-94, CT-96, CT-98 |
| ai | CT-99, CT-103, CT-104 | CT-100 to CT-102, CT-105, CT-106, CT-108 | CT-107 |
| server | CT-109 | CT-110 to CT-118 | – |
