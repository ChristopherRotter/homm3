# Content packs

For people who change the rules' data. Whoever only runs a server or plays needs nothing here: the
`README` one folder up is theirs.

Human-editable content packs (ADR-0006). Keys are namespaced `pack:name`. Since pack format v35
(R01, the content split) a pack folder holds one file per context:

| File | Holds | Parsed by, compiled by |
|---|---|---|
| `core.toml` | the `[pack]` manifest; resources, factions, terrains, creatures (identity and non-battle data: name, faction, level, speed, cost, growth, values, flags, upgrades, abilities outside battle), creature overrides' core halves, spell schools, spells (name, category, level, schools, cost, power, effect, `granted_by_name_only`), secondary skills, hero classes, heroes, hero overrides, artifact slots and their overrides, artifacts, `[hero_params]`, profiles | `h3-pack` into a `ContentPack`; `h3-content` into the core `Ruleset` |
| `battle.toml` | no manifest (it belongs to its folder's `core.toml`): `[battle]`, special battlefields (v36), sieges (v37), obstacles, each creature's battle data (`[[creature]]` with its `id`: attack, defense, damage, hit points, shots, casts, abilities), creature overrides' battle halves (`target`, `fixes` and those fields), each spell's battle magic (`[[spell]]` with its `id`: polarity and every targeting and effect field) | `h3-pack-battle` into a `BattlePack`; `h3-content-battle` into the `BattleRuleset` on the core |
| `adventure.toml` | the adventure map's data (owned by the adventure lane; format: `crates/h3-pack-adventure/src/lib.rs`) | `h3-pack-adventure` |
| `towns.toml` | the town part's data: per faction a town record, the part's parameters (owned by the town lane, ADR-0028 point 5; format: `crates/h3-pack-towns/src/lib.rs`, from E09 T5a). The synthetic packs' are hand-written (E09 T5b2a), the original packs' harvested (E09 T5b2b2: `base` the eight RoE factions and the parameters, `ab` Conflux, `sod` the moats as SoD plays them; since E09 T36 each record's tavern weights from `HCTRAITS.TXT`, `ab`'s overrides adding its two classes to the base records, and the hire's price; since E09 T39b1 the Thieves' Guild's resource rows, `RESTYPES.TXT`'s indexes from the gap-fill; since E09 T46 each record's guild weights from `SPTRAITS.TXT`'s town columns, the roles `guild`, `library`, `aurora` and `mana_vortex` and the guild's parameters from the gap-fill; since E09 T56 the roles `marketplace`, `artifact_merchants`, `freelancers`, `university` and `transformer` and the trades' parameters from the gap-fill, each Blacksmith's `war_machine` from the executable's `blacksmith_machine_creatures` (the Ballista Yard's from the gap-fill), the Skeleton Transformer's targets and each pack's `[town_transformer]` dragons from `skeleton_transformer_targets`; since E09 T66 every building's `original_id` (the executable's id), increment 7's roles `visit_primary`, `visit_experience`, `stables`, `lighthouse`, `treasury`, `pond`, `cover` and `necromancy` and the Mystic Pond's parameters from the gap-fill; since E31 T5h each puzzle piece's covered tiles, `covers`, from its picture's pixels: per-tile booleans, no pixels, AI-Q74; since E24 L8 its touched tiles too, `touches`, those with any drawn pixel of it) | `h3-pack-towns`; `h3-towns` into the `TownRuleset` on the core |
| `rmg.toml` | the map generator's tables (owned by the rmg lane, ADR-0029 point 5; format below, "The map generator's tables"): `ab` AB's `rmg.txt`, `objects.txt` and `rand_trn.txt` as the game reads them, `sod` what SoD's add (three templates, `objects.txt`'s 105 added and 2 changed lines) and the executable's constants (`[generator]`, E14 T2c; the object generators E14 T5c), each `objects.txt` line with its picture's `.msk` from the sprite archives (E14 T4b); harvested since E14 T2b; the synthetic pack's hand-written | `h3-pack-rmg`; `h3-rmg` into the `RmgRuleset` on the core (not part of the game's rulesets) |

**A new file here fails `cargo xtask check-packaging`** until it is decided whether the server's and
the client's downloads hold it: the message names the list to enter it into.

The TOML keys are the same in either file; the sections below show each table with all its
fields, whichever file a field lives in. Every creature and every spell of a pack has a row in
both files (an adventure spell's battle row holds its polarity); an override goes to the file(s)
whose fields it changes, an override without changes to `core.toml`, and `fixes` gates each half.
A pack folder without `battle.toml` (or `adventure.toml`) reads as an empty one.

| Pack | Purpose |
|---|---|
| `synthetic/` | Invented creatures with neutral names for tests, benchmarks, replays and the walking skeleton. **Not** original game data (docs/05-testing.md "Test data policy"). |
| `synthetic-ext/` | Invented expansion of `synthetic`: exercises dependencies and overrides the way `ab`/`sod` do. |
| `base/` | **Harvested**: The Restoration of Erathia, latest patch (Q15): resources, 10 terrains, 8 factions with native terrains, 90 obstacle types and 5 special battlefields (E04c T2b: the shore, Magic Plains, Cursed Ground, a ship's deck, two boats), 121 creatures (118 plus the war machines Ballista, First Aid Tent and Ammo Cart, E03 T8) with their upgrades, battle parameters (since E04c T5 with the siege's field), the 8 towns' sieges (E04c T5), profiles; since E04a T3 also 4 spell schools, 80 spells, 28 secondary skills, 16 hero classes and 128 heroes, and (T3b) 14 artifact slots (four misc positions) and 127 artifacts. |
| `ab/` | **Harvested**: Armageddon's Blade (depends on `base`): Conflux and its siege, 23 creatures, elementals moved to Conflux and given their upgrades; the 2 Conflux hero classes and 28 heroes (Conflux, Sir Mullich, the campaign heroes); Vial of Dragon Blood and Armageddon's Blade. |
| `sod/` | **Harvested**: The Shadow of Death (depends on `ab`): SoD-only changes as overrides; Titan's Lightning Bolt; the fifth misc position and the 12 combination artifacts; the 7 SoD battlefields (Holy Ground, Evil Fog, Clover Field, Lucid Pools, Fiery Fields, Rocklands, Magic Clouds) and their 35 obstacle types (E04c T2b). |
| `hota/` | **Harvested** (E34 M2, in the making): Horn of the Abyss 1.8.1 (depends on `sod`), from HotA's own files by `h3-harvest`'s `hota` module (`cargo run -p h3-harvest --example hota_pack`), the files pinned by hash. Built so far: HotA's terrains and factions, its creatures, skills, classes, heroes, artifacts, towns with Conflux's Vault of Ashes, dwellings, creature banks, warehouses, battlefields and obstacles; what the engine has no term for is a comment beside the entry (stubs HTA-STUB-<n>). `numbers.toml`: the content keys by original number under HotA's map format 0x20 and its sub-version (ADR-0031 point 9), for the import. No HotA rule is switched on yet (E34 M4). |

`wog/` is **harvested and being built** (E35): In the Wake of Gods as ERA 2.304 plays it (depends on
`sod`): 25 of its creatures, 18 artifacts, its dwellings, creature banks and map objects and what it
changes of SoD's; `wog.toml` is the file of WoG's own context (the Commanders, the stack experience, what
is WoG's alone on the map), its keys explained at its head. Nothing reads that file yet and no rule of
WoG's is played; the server's and the client's downloads leave the pack out.

The harvested packs `base` (RoE), `ab` and `sod` are generated from the user's installation by
`crates/h3-harvest` and committed (E02 T4; OPEN-QUESTIONS Q13: gameplay data and names only, no
flavor text; the rmg packs also the `.msk` files' footprints and colour masks, E14 T4b). Do not edit them by hand: change the harvester or its gap-fill file and re-run
`cargo run -p h3-harvest -- --install original-data/install --out packs` (it writes `core.toml`,
`battle.toml`, `towns.toml` and `ab`'s and `sod`'s `rmg.toml`; with `--wog original-data/wog/era-2.304`
also `wog`'s `core.toml`, `battle.toml`, `adventure.toml` and `wog.toml`, from `h3-harvest`'s `wog` module); `cargo xtask verify --with-original-data` checks that they match
the installation. Original files stay in the gitignored `original-data/`; the installation itself is
never written to. A pack folder's `adventure.toml` is the adventure context's file (ADR-0006, E08
amendment): hand-written source owned by the adventure lane, which the harvester never writes (but `hota`'s
and `wog`'s, harvested with their packs) and `--with-original-data` does not check; its format is in `crates/h3-pack-adventure/src/lib.rs`.

## Enabling packs

Which packs are enabled is configuration (a scenario's `packs = [...]`, the CLI). The compiler
(ADR-0006, E02 amendment):

- rejects an enabled pack whose `depends` are not all enabled (`MissingDependency`), unknown or
  duplicate pack ids, and dependency cycles;
- loads packs in dependency order: dependencies first; between two packs that do not depend on
  each other the **setup's ranking** decides (ADR-0031 point 2, E18 T4: a list of pack ids, the
  later applied last, recorded with the game), and only packs the ranking leaves out keep the
  tie-break by pack id. The order in which packs are listed is no ranking. A ranking that names
  a pack not enabled, names one twice or contradicts the dependencies is a setup error;
- gives each pack a **dependency closure** (itself plus everything it depends on, transitively).
  A pack may only refer to, or override, content of its closure. Two packs that override the same
  entity both apply, in load order, field by field (ADR-0031 point 3).

For the harvested packs: `sod` depends on `ab`, `ab` on `base`. Enabling `sod` without `ab` is an
error; with them alone there is nothing to rank.

A game's **ruleset setup** (`h3_content::RulesetSetup`, compiled by `Ruleset::compile_setup`) is
the profile, the ranking and the game options (below). Where it is written down: a scenario's
`ranking` and `[scenario.options]` ("Scenarios"), a battle replay header's pack order (replayed as
the ranking) and `[replay.options]`, the adventure replay's the same (`h3-files`).

### Game options (`options.toml`, E18 T4)

A pack may declare **game options** in an optional `options.toml` beside its `core.toml`
(ADR-0031 point 5; parsed by `h3_pack::parse_options`, checked by the core compile). Each is a
closed, typed choice for the game's creator, one set per game, chosen at setup; the key is
`option.<pack>.<name>`, formed from the pack's id:

```toml
[[option]]
kind = "bool"                  # "bool", "choice" or "int"
name = "commanders"            # the key is option.<pack>.commanders
default = true                 # what the pack's original plays
requires = [{ option = "option.<pack>.other", is = true }]  # optional: other options' values

[[option]]
kind = "choice"
name = "luck"
choices = ["sod", "era"]       # the names, the first not necessarily the default
default = "sod"

[[option]]
kind = "int"
name = "rounds"
min = 0                        # inclusive bounds (i32)
max = 100
default = 0
```

The setup refuses an unknown option, one of a pack not enabled, a value of the wrong kind or out
of range, a key given twice and a broken requirement. An option of a pack not enabled reads as
its rule's absence. Options are ruleset values (point 6): hashed so that a ruleset without
options keeps its hash; a replay header records only the options that differ from their
defaults. **Profiles stay about
bugs** (ADR-0007): they set quirk flags only, never options. No harvested pack declares options
yet.

### Switch variants (`[[switch]]` in `core.toml`, E18 T5)

A **switch** is an aspect of a rule that an edition or extension changes (ADR-0031 point 4): a
closed registry per context in code (`h3_content::SwitchRegistry`; `content`, `battle`,
`adventure`, `town`, `rmg`), each switch with variants named by their source (`base`, `ab`, `sod`,
`hota`, `era`, `wog`, …), the first the engine's plain rule. A pack **provides** a variant in data:

```toml
[[switch]]
switch = "battle.luck"          # "<context>.<name>", a switch of that context's registry
variant = "hota"                # a variant of that switch
toggle = "option.hota.luck"     # optional: a bool option of the pack's own (options.toml)
```

Of the enabled packs providing a variant of a switch, the last in load order whose toggle is on
(or that has none) wins; otherwise the switch keeps its default. The resolved variants are ruleset
values (a ruleset with every switch at its default keeps its hash). E11's edition differences are switches whose
variants `base`, `ab` and `sod` those packs provide without toggles (point 4). A context's part
gets its registry with its first switch; the battle part has none yet.

## Format v2 (E02)

Strict TOML: unknown fields and numbers that do not fit their type are errors. Every definition is
validated again by the compiler.

```toml
[pack]
id = "synthetic"                 # [a-z0-9_-]+, the namespace of the pack's keys
version = "0.1.0"
depends = []                     # pack ids

[[resource]]                     # resource kinds are data
id = "coin"
name = "Coin"

[[terrain]]                      # terrain types (E03; base: harvested from TERRNAME.txt)
id = "meadow"
name = "Meadow"

[[faction]]
id = "vale"
name = "Vale"
native_terrain = "meadow"        # optional: +1 attack/defense/speed there (BAT-TER-001)

[[battlefield]]                  # a special battlefield (pack format v36, E04c T2b; BAT-TER-002):
id = "hallow"                    # a battle names it by key (`BattleSetup.battlefield`); every
                                 # field is optional and read by one rule
own_obstacles = true             # random obstacles of the types listing it, not the terrain's
                                 # (BAT-GEO-004)
# blocked = [6, 7, 8]            # instead: these hexes and no random obstacle (two boats);
                                 # distinct standable hexes, not with own_obstacles
morale = [{ factions = ["vale"], amount = 1 }]  # per list of factions, -3..=3 and not 0; a
# luck = [...]                   # faction once per list; creatures without one never (BAT-TER-003)
# no_morale = true               # every stack's morale 0 (BAT-TER-003); `no_luck` its luck
# no_native = true               # no native bonus (BAT-TER-006)
# max_spell_level = 1            # 1..=5: none above cast or taking effect (BAT-TER-004)
# no_creature_casts = true       # no creature cast, raise or periodic cast (BAT-TER-004)
expert_schools = ["storm"]       # a hero's spells of these schools at Expert (BAT-TER-005)
# expert_other_casts = true      # creature, periodic and strike spells at Expert (BAT-TER-005)

[[siege]]                        # a town faction's siege (pack format v37, E04c T5; BAT-SIE-001):
faction = "vale"                 # a battle at its town reads this record (`BattleSetup.siege`);
                                 # one per faction, the field `siege` of `[battle]` required
moat_damage = 70                 # the damaging moat's damage on entering (BAT-SIE-005), at most
                                 # 10 000; with `mines` their least value
# second_moat = true             # the moat's second row (the Fortress, BAT-SIE-004)
# mines = "fire:land_mine"       # instead of a moat: land mines of this spell (one that places
                                 # mines; not with `second_moat`; the Tower, BAT-SIE-007)
hit_points = [2, 2, 2, 2, 2, 2, 2, 2]  # since v39 (E04c T6): each wall-shot target's hit points,
                                 # one per target of the field's `targets`, 1..=255 (BAT-SIE-010)

[[obstacle]]                     # obstacle types (E03, BAT-GEO-004)
id = "crag"
terrains = ["meadow"]            # terrains it appears on
# battlefields = ["hallow"]      # v36: battlefields with own obstacles it appears on (at least
                                 # one terrain or battlefield)
width = 3                        # usual obstacles: free hexes to the right of the anchor
height = 2                       # usual obstacles: rows needed above the anchor
blocked = [[0, 0], [1, 0], [1, -1]]  # [dx, dy] from the anchor (bottom-left hex, dy <= 0); a
                                 # usual obstacle blocks at most 8 hexes (the battle's
                                 # removable piece, BAT-GEO-003)
# absolute = true                # fixed position: `blocked` lists [x, y] hexes of the field

[[creature]]
id = "brute"
name = "Brute"                   # display names (default "")
plural = "Brutes"
faction = "vale"                 # optional; omitted = neutral
level = 2                        # >= 1 (default 1)
attack = 7                       # required battle stats
defense = 4
damage = [2, 5]                  # min >= 1 (war machines: or [0, 0]), max >= min
hit_points = 18                  # >= 1
speed = 5                        # >= 1 (war machines: 0)
shots = 0                        # default 0
casts = 0                        # spell casts per battle, default 0 (`spell_caster`, `random_spell_caster`; BAT-MAG-048, BAT-MAG-049)
cost = { coin = 120, shard = 1 } # resource -> amount, default {}
growth = 7                       # weekly growth, default 0
horde_growth = 3                 # default 0
fight_value = 220                # default 0
ai_value = 250                   # default 0
adventure_count = [10, 25]       # wandering-stack size range, high >= low, default [0, 0]
flags = ["alive", "two_hex"]     # closed set, see below; default []

[[creature_override]]            # change a creature of a pack in the dependency closure
target = "synthetic:wisp"        # always a full key
faction = "marsh"                # any creature field except `id`; only listed fields change
level = 2                        # `faction = ""` makes the creature neutral
```

**References.** A reference without `:` (`faction = "vale"`, `cost = { coin = 1 }`) means a key
of the pack itself; `pack:name` (quoted as a TOML key: `{ "synthetic:coin" = 1 }`) refers to
another pack, which must be in the dependency closure. Cost entries are stored in key order; a
resource may appear once.

**Overrides** are applied in load order after the target was defined; list fields (`cost`,
`flags`) are replaced as a whole. The patched creature is validated like a definition.

**Data quirks** (format v34, E04b T8e; ADR-0007, amendment E04b T8e): an override with
`fixes = "quirk.content.<name>"` fixes a quirk in the data. The entity keeps the original's
value; the override's target and references are resolved in every profile, and it is applied
(then validated with its entity) only in profiles that turn the flag off (`strict-fixed`; the
harvester compiles its packs in both profiles). The flag must be a registered `quirk.content` flag
(`CompileError::NotADataQuirk`). `[[hero_override]]` changes a hero type of the closure, the
pack's own included: `target` (a full key), optional `fixes`, `specialty` (replaces the whole
list) and, since v55 (E12 T4c), `skills` (the starting skills as a hero's, replacing the whole
list). Since v44 (E08 T26b) `[[hero_class_override]]` changes a hero class of the closure the same
way: `target`, optional `fixes`, and `offer_intervals`. **Since v57** (E34 M2 T2d2, an extension's
changes; no gate needed) a hero override also takes `name` and `army` (the starting army, replacing
the whole list), a class override `skill_weights` (the whole list), and there are two new kinds:
`[[spell_override]]` (`target`, and of the spell's data row `cost`, `power`, `effect`; its battle
row stays) and `[[artifact_override]]` (`target`, `name`, `cost`, `effects`; the cost of a
combination's part cannot change, since the combination's may be its parts' sum, HER-ART-008).
The harvested `ab` pack fixes Roland's
specialty (Q-0006), the Ice, Magma and Energy Elementals' levels (BAT-QUIRK-19) and the
Elementalist's intervals (ADV-QUIRK-10), the `base` pack Uland's Wisdom (ADV-QUIRK-76), so:

```toml
[[creature_override]]
target = "ab:ice_elemental"
fixes = "quirk.content.elemental_levels"
level = 3

[[hero_override]]
target = "ab:roland"
fixes = "quirk.content.roland_crusader_specialty"
specialty = [{ kind = "creature_specialty", creature = "base:swordsman", bp_per_step = 500, speed = 1 }]

[[hero_class_override]]
target = "ab:elementalist"
fixes = "quirk.content.elementalist_offer_intervals"
offer_intervals = [3, 3]

[[hero_override]]
target = "base:uland"
fixes = "quirk.content.uland_advanced_wisdom"
skills = [{ skill = "wisdom", level = 1 }, { skill = "ballistics", level = 1 }]
```

```toml
[[hero_override]]
target = "base:orrin"
army = [{ creature = "base:pikeman", count = [10, 20] }]

[[spell_override]]
target = "base:fire_wall"
power = 15

[[artifact_override]]
target = "base:ballista"
cost = { "base:gold" = 1500 }
```

**Creature flags** (`h3_content::CreatureFlag`, mirroring the executable's flag bits,
`docs/formats/installation.md` §5): `two_hex`, `flying`, `shooter`, `breath_attack`, `alive`,
`catapult`, `war_machine`, `king_1`, `king_2`, `king_3`, `mind_immune`, `no_melee_penalty`,
`fire_immune`, `strikes_twice`, `no_enemy_retaliation`, `no_morale`, `undead`,
`multi_headed`, `area_attack`, `dragon`. Read by battle rules so far: `two_hex`, `flying`,
`shooter`, `breath_attack`, `alive`, `no_melee_penalty`, `fire_immune`, `strikes_twice`,
`no_enemy_retaliation`, `no_morale`, `undead` (E03 T3–T6) and `war_machine` (E03 T8: placed at
a fixed hex, acts automatically, never retaliates, no morale, not counted for alignment or the
end of the battle; not allowed in army slots, BAT-WAR-001); `catapult` (E04c T6: with
`war_machine` the siege's Catapult, which the battle sets up and no setup lists, BAT-SIE-009;
otherwise it goes with the ability `wall_shots`); `multi_headed` and `area_attack` are
required by the matching abilities. The others are data only until their rules arrive.

**Abilities** (E03, ADR-0012; `h3_content::Ability`): behaviour beyond the flag bits, with
parameters. `abilities = [ ... ]` on a creature (or an override, replacing the whole list), each
entry an inline table with `kind` and that kind's parameters; unknown kinds or parameters are
errors:

| `kind` | Parameters | Meaning (rule ids in `docs/rules/catalog/battle.toml`) |
|---|---|---|
| `hate` | `creature`, `percent` | +`percent` % base damage against that creature (one entry per target; BAT-DMG-004) |
| `jousting` | `percent_per_hex` | +% base damage per hex travelled before a melee attack (BAT-DMG-005) |
| `charge_immunity` | — | attackers get no jousting bonus against it (BAT-DMG-005) |
| `defense_reduction` | `percent` (1–100) | the target's defense counts `100 − percent` % (rounded down; BAT-DMG-006) |
| `death_blow` | `chance_percent` | chance of +100 % base damage per attack (BAT-DMG-007) |
| `life_drain` | `percent` (1–1000) | heals/resurrects itself by that share of the damage dealt to living targets (BAT-DMG-008) |
| `regeneration` | — | top creature regains its lost hit points at the start of its turn (BAT-TRN-005) |
| `death_stare` | `chance_percent` | per creature, kills one living enemy creature after attacking (BAT-DMG-009) |
| `extra_retaliations` | `count` | retaliates `1 + count` times per round (BAT-RET-003) |
| `unlimited_retaliations` | — | retaliates against every attack (BAT-RET-003) |
| `strike_and_return` | — | returns to its starting hex after a melee attack (BAT-ATK-004) |
| `attacks_all_adjacent` | — | melee hits every adjacent enemy (requires flag `multi_headed`; BAT-ATK-003) |
| `three_headed_attack` | — | melee hits the target and the hexes beside it (requires `multi_headed`; BAT-ATK-003) |
| `teleports` | — | moves like a flyer (path irrelevant; BAT-MOV-002) |
| `morale_aura`, `luck_aura` | `amount`, `affects` (`allies`/`enemies`) | battle-wide morale/luck change; equal auras do not stack (BAT-MOR-001, BAT-LCK-001) |
| `minimum_morale`, `minimum_luck` | `value` | lower bound of its morale/luck (BAT-MOR-001, BAT-LCK-001) |
| `no_distance_penalty` | — | its shots have no distance penalty (BAT-RNG-002) |
| `no_wall_penalty` | — | since v37: its shots are not halved by a town's walls (BAT-SIE-008) |
| `wall_shots` | `level` (0..=3) | since v39: commanded for the attacker in a siege it may shoot the walls with this Ballistics level's record, whatever its shots and neighbours (requires flag `catapult`, which requires it, war machines excepted; the Cyclops 1, the Cyclops King 2; BAT-SIE-013) |
| `turret` | — | since v41 (E04c T7): a town's turret (the Arrow Tower): the battle sets the first war machine with it up for a town's defender, the keep with a Citadel, the towers too with a Castle; it shoots first every round, a draw of its damage per creature times the target's protections; immune to every spell, never a target (requires flags `war_machine` and `shooter`, not `catapult`; never listed in a setup; BAT-SIE-016 to BAT-SIE-019) |
| `area_shot` | `effect` (`fireball`/`death_cloud`) | its shots also hit the stacks around the target (requires flag `area_attack`; BAT-RNG-004) |
| `first_aid` | `min_hp`, `max_hp` (1 ≤ min ≤ max) | war machine only (requires flag `war_machine`; First Aid Tent): on its turn heals the top creature of a random hurt stack of its own side (also one the other side controls, BAT-MAG-026) by a uniform `min_hp..=max_hp` (BAT-WAR-003) |
| `ammo_supply` | — | war machine only (requires flag `war_machine`; Ammo Cart): while it lives its side's shots use no ammunition; it never acts (BAT-WAR-004) |
| `spell_level_immunity` | `max_level` (1..=5) | spells of this level and below cannot affect it (dragons, Magic Elemental; BAT-MAG-005) |
| `school_immunity` | `school` | the school's spells cannot affect it (one entry per school; fire immunity; BAT-MAG-005) |
| `spell_immunity` | `spell`, `absolute` (default false; since v31) | the spell cannot affect it (one entry per spell; elementals; BAT-MAG-005); an `absolute` one also not when the immunities are negated (Troglodytes against Blind and Stone Gaze, Gargoyles against Poison; BAT-MAG-066) |
| `spell_vulnerability` | `spell`, `percent` (1..=1000) | +`percent` % damage from the spell (one entry per spell; elementals; BAT-MAG-004) |
| `spell_damage_reduction` | `percent` (1..=100) | damage from spells × (100 − `percent`) / 100, rounded down (Golems; BAT-MAG-004) |
| `magic_resistance` | `percent` (1..=100) | the creature lets `100 − percent` % of hostile spells through (Dwarves, Crystal Dragon; BAT-MAG-008) |
| `magic_resistance_aura` | `percent` (1..=100) | the chance of adjacent stacks of the side that controls it (BAT-MAG-026) to be affected by a hostile spell × (100 − `percent`) %, the strongest aura once (Unicorns; BAT-MAG-008) |
| `spell_after_strike` | `spell`, `chance_percent` (1..=100), `mastery` (0..=3), `rounds` (≥ 1), `living`, `unless_active`, `defended` (v21) (default false) | since v19: after each melee strike casts `spell` (timed or dispel effects only) on the struck stack: the chance drawn (none at 100), the stack alive, of a living creature if `living`, not under the spell if `unless_active`, with a defense above 0 if `defended`, then the spell's test without the side test (none for a spell that `ignores_immunity`; a `bind` spell only once per striker); at `mastery`, lasting `rounds`, without a hero (one entry per spell; Unicorns, Black Knights, the flies, BAT-MAG-040; Dendroids, Rust Dragons, BAT-MAG-045, BAT-MAG-046) |
| `spell_damage_after_strike` | `spell`, `chance_percent` (1..=100), `per_creature` (≥ 1) | since v19: after each melee strike deals `per_creature` × its creatures damage as `spell` (a damage spell) to the struck stack, after the chance and the spell's test (the Thunderbird; BAT-MAG-041) |
| `damage_after_strike` | `chance_percent` (1..=100), `percent` (1..=100) | since v21: after each melee strike, on a living struck stack and after the chance, deals `percent` % of one roll of its damage range × its creatures (truncated; nothing if 0), without a test (the Rust Dragon; BAT-MAG-047) |
| `spell_caster` | `spell`, `mastery` (0..=3), `power` (≥ 1) | since v22: its stack may cast `spell` as its action, its creature's `casts` times a battle, at another living stack the spell may be aimed at (a creature's cast: `mastery`, value `power` × power factor + effect, timed effects lasting `power` rounds, no hero bonuses or cost, no resistance roll for the aimed stack); the spell has damage, timed, dispel or heal effects only, no health limit, and takes a target stack at `mastery` in every profile (Ogre Mage, the AB elementals; BAT-MAG-048) |
| `random_spell_caster` | `mastery` (0..=3), `power_per_creature` (≥ 1) | since v23: at each activation of its stack while it has casts left it draws one of its creature's `drawn_spell` entries by weight and may cast it as its action, its creature's `casts` times a battle, at a living stack other than itself that the spell can affect by its polarity (either side for a neutral spell; a hex spell at a hex of that stack, never an empty hex): a creature's cast at `mastery` with power `power_per_creature` × its creatures; the draw is private to its controller (the Faerie Dragon; BAT-MAG-049). Excludes `spell_caster`; needs `drawn_spell` entries |
| `drawn_spell` | `spell`, `weight` (≥ 1) | since v23: one spell a random caster (since v24 a helpful caster: then a stack spell; since v26 a periodic caster: then a spell without a target or damage) may draw, with its weight among the creature's entries (one entry per spell); the spell has damage, timed, dispel or heal effects only, no health limit or obstacle, and takes a target stack or hex at the caster's mastery in every profile (BAT-MAG-049) |
| `helpful_spell_caster` | `mastery` (0..=3), `power` (≥ 1) | since v24: its stack may cast as its action, its creature's `casts` times a battle, at another stack its side owns for which one of its creature's `drawn_spell` entries is useful (the spell's `useful`); the spell is drawn at the cast among the useful ones by weight: a creature's cast at `mastery` with `power` (the Master Genie; BAT-MAG-050). Excludes `spell_caster` and `random_spell_caster`; needs `drawn_spell` entries |
| `stack_raiser` | `spell` (a spell with a raise effect), `hit_points_per_creature` (≥ 1) | since v25: its stack may raise as its action, its creature's `casts` times a battle, another stack of its side, living or dead, for good by `hit_points_per_creature` × its creatures hit points, under `spell`'s test (its conditions, level and immunities; the hit points must reach one creature's health): the Archangel with Resurrection and 100 (BAT-MAG-051). Excludes the other caster kinds |
| `corpse_raiser` | `creature`, `hit_points_per_creature` (≥ 1) | since v25: its stack may raise as its action, its creature's `casts` times a battle, a stack of `creature` from the corpse of a stack of its side whose creature is `alive`: `min(start, min(hit_points_per_creature × its creatures, start × health) div the creature's health)` creatures with the corpse's start count and health, which take that stack's army slot: the Pit Lord's Demons with 50 (BAT-MAG-052). Excludes the other caster kinds |
| `periodic_spell_caster` | `rounds` (≥ 1), `mastery` (0..=3), `power` (≥ 1) | since v26: no action; at its stack's activation, when its controller's side has cast no such spell for `rounds` round starts (every battle starts ready), casts on its own one of its creature's `drawn_spell` entries, drawn by weight among those useful (the spell's `useful`) on a stack of the side it aims at (its own, the enemy's for a negative spell; with `quirk.battle.periodic_first_stack` on only that side's first stack), at `mastery` with `power` and no target: the Enchanter, every three rounds at Expert with power 3 (BAT-MAG-053). Excludes the other caster kinds; needs `drawn_spell` entries, each taking no target at `mastery` and doing no damage (so its cast ends no battle) |
| `spell_cost` | `amount` (−128..=127, not 0), `affects` (`allies` or `enemies`) | since v27: while its creature is in a side's army, alive or not (a stack created in the battle never counts), the hero of the side `affects` names pays `amount` more mana for each spell (at least 1; a spell costing 0 stays 0): a hero's cost changes by the largest increase and the largest reduction among such abilities, once each (the Pegasi +2 for the enemy hero, the Mages −2 for their own; BAT-MAG-054) |
| `mana_channel` | `percent` (1..=100) | since v27: after a hero's cast against its controller's side, while its stack lives, the hero of that side gains `percent` % of the cast's cost, rounded down, once per cast (the largest percent among that side's stacks; no cap at the maximum): the Familiars' 20 % (BAT-MAG-055) |
| `mana_drain` | `amount` (≥ 1) | since v27: at each activation of its stack in a round's normal phase (not once the waited stacks act), the hero of the side opposite its controller loses `amount` mana, at least 0: the Wraith's 2 (BAT-MAG-056) |
| `innate_spell` | `spell` (a spell with a timed `fire_shield` or `magic_mirror` change), `value` (1..=100) | since v28: its stack counts as having the spell's effect at `value` whenever the spell is not active on it with a larger value (the spell itself is not on it: Dispel cannot end it, and Hypnotize's refusal of a mirrored stack does not see it): the Efreet Sultan's 20 % Fire Shield (BAT-MAG-058), the Faerie Dragon's 20 % Magic Mirror (BAT-MAG-057). Several for different spells; the rules read only these two changes |
| `damage_penalty` | `creature`, `percent` (1..=100) | since v28: its strikes deal `percent` % less damage to `creature` (the original's damage stage 2, beside the defense factor; the largest penalty that applies): the Magic Elemental's half against Magic Elementals and Black Dragons (BAT-DMG-010). Several for different creatures |
| `damage_penalty_by_flag` | `flag` (a creature flag), `percent` (1..=100) | since v28: as `damage_penalty`, against creatures with flag `flag`: the Psychic Elemental's half against mind-immune creatures (BAT-DMG-010). Several for different flags |
| `rebirth` | `divisor` (≥ 1) | since v29: after the action that killed its stack (a strike, a cast, a mine's or Fire Wall's damage), if the stack has a cast left (its creature's `casts`) and is not a clone (nor a sacrificed one, BAT-QUIRK-17), one cast is used and the stack comes back for good on its hexes, without the effects it died with, with its count at the battle's start div `divisor` creatures, plus one for each of the count mod `divisor` others with a 1-in-`divisor` chance; it counts as having acted this round, and no creature comes back if none is drawn (the cast is used either way): the Phoenix's fifth (BAT-MAG-059) |
| `fear` | `percent` (1..=99: never certain, so that the frightened side gets to act) | since v29: while its stack lives, a stack of the other side (taken from the frightened stack's controller; the frightening stacks count by their real side, BAT-QUIRK-18) that is picked to act outside the round's wait phase, after the bad-morale check and not at the battle's first activation without a tactics phase, is frozen with `percent` % chance (one roll, the largest chance among the side's living stacks with `fear`): it loses its turn and counts as having acted. Creatures without morale and those with `fear` are never frozen: the Azure Dragon's 10 % (BAT-MAG-060) |
| `ignores_magic_block` | — | since v31: the creature's casts ignore a hero's `no_casting` (the Orb of Inhibition): the Faerie Dragon, whose F key casts under the Orb in the original, as the wiki says (BAT-MAG-061; the user, BAT-Q32 (2), 2026-10-13; batch 2e's cursor row saw the Orb stop the cursor) |

`creature` references follow the reference rules above (own pack, or `pack:name` in the
dependency closure) and may name creatures defined later in the same pack. At most one entry of
each kind, except `hate`, the three immunities, `spell_vulnerability` and `spell_after_strike` with different targets
(`school` and `spell` references follow the same rules); `extra_retaliations`/`unlimited_retaliations` and
the two attack patterns exclude each other. A ruleset has at most 8 distinct aura values (kind,
amount, `affects`; `MAX_AURA_VALUES`), which sizes the battle's modifier pool. The rule ids say
which rule reads each kind.

**Upgrades** (pack format v3, E04a T3): `upgrades = ["halberdier"]` on a creature (or an
override, replacing the list) names the creature types it upgrades into: at most 3, not itself,
none twice; references follow the reference rules and may name later creatures of the pack.
Hero effects that select "a creature" apply to it and its direct upgrades.

**Abilities outside battle** (pack format v50, E08 T81b; ADR-0015 amendment R01 point 1):
`abilities_outside_battle = [{ kind = "weekly_resource", resource = "base:crystal", amount = 3 }]`
on a creature in `core.toml` (or an override, replacing the list): what the creature does outside
battle, read by the game's day, never by the battle (its battle `abilities` are `battle.toml`'s,
ADR-0012). At most 4, one per resource. `weekly_resource` (`resource`, `amount` 1 to 2^31 - 1): on
a week's first day the player of a hero whose army holds the creature gains `amount` of
`resource`, once a type however many (GAM-RES-005; the `ab` pack's Crystal Dragon, 3 crystal).

## Hero content (format v3, E04a T3; battle magic format v4, E04b T2a; v5 T3a; v6 T3b1; v7 T3b1b; v8 T3b2; v9 T3c; v10 T4a; v11 T4b; v12 T4c; v13 T5a; v14 T5c1; v15 T5c2; v16 T5b; v17 T6a; v18 T6b; v19 T7a1; v20 T7a2; v21 T7a3; v22 T7b1; v23 T7b2a; v24 T7b2b; v25 T7b3; v26 T7b4; v27 T7c1; v28 T7c2a; v29 T7c2b; v30 T8a; v31 T8b)

Spell schools, spells, secondary skills, hero classes and hero types (ADR-0013). References follow
the reference rules above; every kind may refer to content of its dependency closure.

```toml
[[spell_school]]
id = "storm"
name = "Storm"
protection_rank = 1                # v6: where a spell of several schools meets this school's
                                   # protection under quirk Q-0007 (lower first; default 0)

[[spell]]                          # a data row, and since format v4 its battle magic
id = "spark"
name = "Spark"
category = "combat"                # adventure | combat | ability (a creature ability)
level = 1                          # 1..=5; abilities 0..=5
schools = ["storm"]                # at least one; abilities none
cost = [6, 5, 5, 5]                # mana by mastery: none, basic, advanced, expert
power = 10                         # effect per point of spell power (default 0)
effect = [10, 10, 20, 30]          # base effect by mastery
polarity = "negative"              # positive | neutral | negative
target = "hex"                     # v4: none (default) | stack | hex
area = { inner = 0, radius = [1, 1, 1, 2] }  # v4, target hex: hexes at distance inner..=radius[mastery]
side = "any"                       # v4: whose stacks it reaches: any (default) | enemy | own
excludes = ["war_machine"]         # v4: creature flags a reached stack may not have (`requires`: must have)
effects = [{ kind = "damage" }]    # v4: what it does to each stack reached (default none: not castable)
ai = { kinds = ["damage"], values = [10, 10, 10, 10] }  # v45 (E23 T3-0): what the original's computer
                                   # reads, no rule: its AI categories (each once; default none:
                                   # damage | damage_once | damage_all | effect | stacks | special,
                                   # the executable's flag bits 0x8000 to 0x100000) and its AI value
                                   # by mastery, none to expert (SPTRAITS.TXT); default none and 0

[[spell]]                          # a timed spell (pack format v5, E04b T3a)
id = "hasten"
category = "combat"
level = 1
schools = ["storm"]
cost = [6, 5, 5, 5]
effect = [3, 3, 5, 5]              # v: the change by mastery
polarity = "positive"
target = "stack"
side = "own"
mass = "expert"                    # v5: from this mastery no target, every stack it may reach
                                   # (v11: `fixed_mass = "expert"`: the mass version's later
                                   # mastery without quirk Q-0011, as Forgetfulness's)
mind = false                       # v5: a mind spell (creatures with flag mind_immune are immune)
excludes = ["war_machine"]
duration = "rounds"                # v5: rounds (default: power + duration bonuses) | permanent
                                   # (not with a blind, petrify or paralyze change: a stack must
                                   # get its turns back);
                                   # v8: own_turn (1 turn on the active stack, else 2, counted at
                                   # the stack's own turn start: Frenzy); v12: fixed, with
                                   # `fixed_rounds = 255` (whatever the power: Berserk)
cumulative = false                 # v5: a cast on an affected stack applies its changes again
ends = "never"                     # v11: never (default) | damaged (any damage the stack takes
                                   # ends the effect: Blind); v12: own_attack (its melee attack or
                                   # shot ends it, not a retaliation: Berserk)
health_limit = false               # v12: a stack's full hit points must not exceed the cast's
                                   # value (Hypnotize)
refuses = []                       # v12: timed changes whose active effects keep a stack from
                                   # being a target (Hypnotize: ["magic_mirror"])
counters = ["slow"]                # v5: spells whose effects a cast ends on each stack it affects
effects = [{ kind = "timed", change = "speed" }]
specialist = { kind = "creature_level", values = [3, 3, 2, 2, 1, 1, 0] }
                                   # v9: what a hero specialised in the spell adds to its value
                                   # by a rule of the spell's own: by the stack's creature level
                                   # from 1 (1 to 8 values, a higher level takes the last; E18's
                                   # CT-7), `{ kind = "fixed", amount = 2 }` or `{ kind =
                                   # "total", value = 3 }` (the value becomes 3); without it the
                                   # hero's spell_specialty rate scales the value (BAT-MAG-020)

[[spell]]                          # a dispel spell (pack format v7, E04b T3b1b)
id = "purge"
category = "combat"
level = 1
schools = ["storm"]
cost = [5, 4, 4, 4]
effect = [0, 0, 0, 0]
polarity = "neutral"
target = "stack"
side = "own"
any_side = "advanced"              # v7: from this mastery it reaches either side
needs_effect = true                # v7: a stack it is aimed at needs an active timed effect
ignores_immunity = true            # v7: no immunity, magic resistance or aura applies; v10: nor
                                   # Anti-Magic, and a Magic Mirror never sends it away; v21:
                                   # cast after a strike, no test at all (Bind, Acid Breath)
mass = "expert"
spares = ["poison"]                # v7: its dispel effect ends every effect but these (or
                                   # `dispels = [...]`: only these; not both)
clears_obstacles = "expert"        # v13: from this mastery a cast also removes every spell
                                   # obstacle (Expert Dispel; needs a dispel effect)
# dispels_positive = true          # v19: the dispel effect ends only positive spells' effects,
                                   # and a strike casts it only on a stack with one (Dispel
                                   # Helpful Spells, a creature ability; BAT-MAG-042)
# restores_health = true           # v20: (with a heal effect) a cast first gives back what
                                   # Poison took (Cure; BAT-MAG-044)
# useful = "wounded"               # v24: when a helpful caster finds it useful on a stack
                                   # (BAT-MAG-050): always (default), enemy_melee,
                                   # enemy_shooter, enemy_spell_book, wounded, melee, shooting,
                                   # not_acted, enemy_king
effects = [{ kind = "dispel" }]

[[spell]]                          # an obstacle spell (pack format v13, E04b T5a)
id = "scorch"
category = "combat"
level = 2
schools = ["storm"]
cost = [8, 6, 6, 6]
power = 10
effect = [10, 10, 20, 50]          # a fire obstacle keeps power × power + effect as its value
polarity = "neutral"
target = "hex"                     # an obstacle spell has target hex, no area
obstacle = { steps = ["top_right", "top_left"], hexes = [2, 2, 3, 3], mirrored = true, separate = true, rounds = 2 }
                                   # v13: the hexes after the target hex, each the previous one's
                                   # neighbour (right, bottom_right, bottom_left, left, top_left,
                                   # top_right) as the attacker casts it; `hexes`: how many by
                                   # mastery (1..=steps + 1); `mirrored`: the defender's hero casts
                                   # them mirrored left to right (default false); `separate`: one
                                   # obstacle per hex (default false: one over all); `rounds` it
                                   # lasts, the cast's included (v14: default 0, the whole battle)
effects = [{ kind = "obstacle", obstacle = "fire" }]   # v13: wall | fire; v14: pit; v15: mine

[[spell]]                          # an obstacle spell of a random shape (pack format v14, E04b
id = "mire"                        # T5c1): no target; each hex a random free one
category = "combat"
level = 2
schools = ["stone"]
cost = [8, 6, 6, 6]
effect = [0, 0, 0, 0]
polarity = "neutral"
obstacle = { hexes = [4, 4, 6, 8], random = true, separate = true }
                                   # v14: `random` (default false): no steps, not mirrored, hexes
                                   # 1..=8 by mastery; the spell's target is none
effects = [{ kind = "obstacle", obstacle = "pit" }]
                                   # v15: `mine` (Land Mine, BAT-MAG-033): hidden as a pit, with
                                   # the cast's value (`power` x 10 + `effect`) as its damage to a
                                   # stack of the other side that enters it unseen; not cast while
                                   # the other side's natives would see it

[[spell]]                          # a teleport (pack format v13): an own stack to a hex
id = "blink"
category = "combat"
level = 3
schools = ["storm"]
cost = [15, 12, 6, 3]
effect = [0, 0, 0, 0]
polarity = "positive"
target = "stack"
side = "own"
excludes = ["war_machine"]
effects = [{ kind = "teleport" }]  # v13: the cast's second target is the hex the stack goes to

[[spell]]                          # a remove effect (pack format v16, E04b T5b): the obstacle on
id = "uproot"                      # the target hex goes (BAT-MAG-034)
category = "combat"
level = 2
schools = ["stone"]
cost = [7, 5, 5, 5]
effect = [0, 0, 0, 0]
polarity = "neutral"
target = "hex"
removes = { fire = "advanced", wall = "expert", pit = "expert", mine = "expert" }
                                   # v16: a removable natural obstacle at every mastery; a spell
                                   # obstacle of a kind from the mastery named (default: never)
effects = [{ kind = "remove_obstacle" }]

[[spell]]                          # a raise effect (pack format v17, E04b T6a): a Resurrection
id = "revive"                      # (BAT-MAG-035)
category = "combat"
level = 4
schools = ["stone"]
cost = [20, 16, 16, 16]
power = 50
effect = [40, 40, 80, 160]
polarity = "positive"
target = "stack"                   # an own stack, living or dead
side = "own"
requires = ["alive"]
excludes = ["war_machine"]
temporary_below = "advanced"       # v17: below this mastery the creatures raised stay for the
                                   # battle only (default: always for good)
effects = [{ kind = "raise" }]

[[spell]]                          # a sacrifice effect (v17): a Sacrifice (BAT-MAG-036)
id = "offer"
category = "combat"
level = 5
schools = ["storm"]
cost = [25, 20, 20, 20]
power = 1
effect = [3, 3, 6, 10]
polarity = "positive"
target = "stack"                   # the stack it raises; the cast's second target is the victim
side = "own"
requires = ["alive"]
excludes = ["undead", "war_machine"]
tests_as = "revive"                # v17: a raise spell; under quirk BAT-QUIRK-5 the target is
                                   # tested as that spell's (required with a sacrifice effect)
effects = [{ kind = "sacrifice" }]

[[spell]]                          # a clone effect (v18, E04b T6b): a Clone (BAT-MAG-038)
id = "copy"
category = "combat"
level = 4
schools = ["storm"]
cost = [24, 20, 20, 20]
power = 0
effect = [1, 1, 2, 3]              # the highest creature level it copies, by mastery
polarity = "positive"
target = "stack"                   # an own living stack
side = "own"
excludes = ["war_machine"]
effects = [{ kind = "clone" }]

[[spell]]                          # a summon effect (v18): a Summon Elemental (BAT-MAG-039)
id = "conjure"
category = "combat"
level = 5
schools = ["stone"]
cost = [25, 20, 20, 20]
power = 0
effect = [2, 2, 3, 4]              # creatures per point of the caster's power, by mastery
polarity = "neutral"
summons = "shade"                  # v18: the creature (required with a summon effect)
effects = [{ kind = "summon" }]
# granted_by_name_only = true      # v30: only a `spells` effect naming it gives it, never one by
                                   # school or level (Titan's Lightning Bolt, the spell flag 0x2000)

[[secondary_skill]]
id = "marksmanship"
name = "Marksmanship"
basic = [{ kind = "ranged_damage", bp = 1000 }]   # hero effects per level (default [])
advanced = [{ kind = "ranged_damage", bp = 2500 }]
expert = [{ kind = "ranged_damage", bp = 5000 }]

[[hero_class]]
id = "warden"
name = "Warden"
faction = "vale"
primary = [2, 2, 1, 1]             # starting attack, defense, power, knowledge
primary_gain = [[40, 40, 10, 10], [30, 30, 20, 20]]  # level-up chances (%): levels 2-9, 10+; rows sum to 100
skill_weights = { marksmanship = 6, command = 8 }    # level-up weights; unlisted skills weigh 0
offer_intervals = [5, 4]           # v44: levels until `[hero_params]`'s wisdom and schools are offered; each >= 1

[[hero]]
id = "ansel"
name = "Ansel"
class = "warden"
skills = [{ skill = "command", level = 1 }]          # starting skills, levels 1..=3, at most 8
spell_book = false                 # default false; starting `spells = [...]` need it
army = [{ creature = "brute", count = [4, 7] }]       # at most army_slots stacks; 1 <= low <= high
war_machines = ["bolt_thrower"]    # creatures with flag war_machine (not in `army`)
specialty = [{ kind = "skill_specialty", skill = "marksmanship", bp_per_level = 500 }]
```

**Battle magic** (pack format v4, E04b T2a; `h3_content::SpellMagic`, ADR-0014 point 1): what
the caster names (`target`), the stacks a cast reaches and what it does to each. Without `target`
or with `target = "none"` a spell reaches every stack that meets its conditions (Armageddon).
`area` (target `hex` only) and `chain = { targets = [4, 4, 5, 5], factor_bp = 5000 }` (target
`stack` only: stacks struck in all by mastery, 1..=16; each further stack takes `factor_bp` of
the previous one's value) are exclusive; `requires`/`excludes` are creature flags (not both for one
flag). Effect kinds (at most four, distinct): `damage` (the value `power × power factor +
effect[mastery]` as damage; BAT-MAG rules, E04b T2b/T2d); `timed` (v5, E04b T3a: while the effect
lasts, `change` alters the stack by `v = effect[mastery]`: `speed` + v (never on war machines),
`speed_percent` × v % (rounded down, at least 1), `attack` + v, `attack_loss` − v (at most down to
0), `defense` + v, `defense_loss` − v (at most down to 0, never given back), `melee_attack` /
`ranged_attack` + v on melee / ranged attacks, `maximum_damage` (each creature deals its maximum +
v), `minimum_damage` (its minimum − v, at least 1), `morale`, `morale_loss`, `luck`, `luck_loss`
± v; BAT-MAG-009 to 011; since v6, E04b T3b1: `melee_protection` / `ranged_protection` (melee
strikes / shots taken deal v %, BAT-MAG-012), `school_protection` (spells of this spell's schools
deal v %, BAT-MAG-013), `slayer` (+ v attack against king creatures by mastery, BAT-MAG-014),
`retaliations` (+ v per round, BAT-MAG-015); since v8, E04b T3b2: `fire_shield` (melee strikes
taken reflect v % of their first stage onto the striker, BAT-MAG-018), `frenzy` (attack + defense
× v %, defense 0 when struck, BAT-MAG-019); since v10, E04b T4a: `spell_immunity` (no spell below
level v reaches the stack unless it is a creature ability or ignores immunity; the first cast ends
its negative effects below level v, BAT-MAG-021), `magic_mirror` (a stack spell aimed at it by
the other side's hero goes with a chance of v % to a random living stack of the caster's side; a
creature's spell is never sent away,
BAT-MAG-022); since v11, E04b T4b: `forgetfulness` (a shooter counts half its creatures, at
least one, on every strike; from the first cast's Advanced mastery it cannot shoot,
BAT-MAG-023), `blind` (the stack loses its turns; struck in melee while blind it retaliates
with v % of its damage, not at all at 0, BAT-MAG-024); since v12, E04b T4c: `berserk` (its
turns are automatic, attacking the nearest stack; next to any stack it counts as an enemy, but
its own side may not attack it, BAT-MAG-025), `hypnotize` (the other side controls it and may
attack it, its own side may not, BAT-MAG-026); since v20, E04b T7a2:
`petrify` (the stack loses its turns, takes half the damage of strikes and does not retaliate),
`paralyze` (it loses its turns; struck in melee it retaliates with v %, the smaller with Blind's;
both BAT-MAG-043), `poison` (its hit points per creature fall by a tenth of their start value at
the cast and at each round start while it lasts, to half, and stay down after it ends) and `age`
(halved while it lasts; both BAT-MAG-044); since v21, E04b T7a3: `bind` (the stack cannot move,
it attacks only next to it; it ends when its last binder, a striker whose `spell_after_strike`
cast it, moves, dies or is teleported, or when the stack is teleported, BAT-MAG-045)); since v13, E04b T5a: `obstacle` (with `obstacle = "wall"` or `"fire"` and the
spell's `obstacle` shape: places obstacles on the target hex's shape for its rounds; a wall blocks
its hexes, BAT-MAG-027; fire burns a stack that enters a hex or acts on one with the value as the
spell's damage, BAT-MAG-028; since v14, E04b T5c1, `"pit"`: hidden from the other side until revealed,
it stops a walker that enters it, BAT-MAG-031/032) and `teleport` (moves the target stack to the cast's second target,
a free hex, BAT-MAG-029); since v16, E04b T5b: `remove_obstacle` (target `hex`: takes away the
removable natural obstacle there, or the spell obstacles there of the kinds in `removes` from the
mastery named, as the caster sees them; BAT-MAG-034); since v17, E04b T6a: `raise` (target `stack`: an
own stack, living or dead, with fewer creatures than at the start, gains the value in hit points up to
that count; below `temporary_below` for the battle only; BAT-MAG-035) and `sacrifice` (target `stack`,
second target a victim of the side: kills it and raises the target by `(its creature's hit points + the
value) × its creatures`; `tests_as` names the raise spell whose test the target takes under quirk
BAT-QUIRK-5; BAT-MAG-036), each the spell's only effect, without area, chain or mass version; since
v18, E04b T6b: `clone` (target `stack`: an own stack of a creature level up to effect[mastery], no
clone and without one, is copied for the caster's power + its duration bonus rounds; BAT-MAG-038) and
`summon` (no target: effect[mastery] × the caster's power creatures of `summons` join the caster's
side; one summoned creature per side and battle; BAT-MAG-039), each the spell's only effect, a ruleset
having at most four summon spells; both create a stack only while the side has fewer than
`side_stack_limit` stacks (BAT-MAG-037); since v39, E04c T6: `earthquake` (no target, the spell's only
effect, castable only at a town with a fort: effect[mastery] hits on the wall-shot targets drawn as the
original draws them, 1 damage each; BAT-SIE-015); since
v7, E04b T3b1b: `dispel` (ends the stack's
timed effects: those of the spells in `dispels`, or without that list every one but those in
`spares`; never a permanent one; BAT-MAG-016) and `heal` (heals the top creature by the value,
raising none; BAT-MAG-017), applied after damage and before timed changes. `mass` needs target
`stack`, `fixed_mass` a `mass` and a later mastery; `duration`, `ends`, `cumulative`,
`health_limit` and `refuses` need a timed effect (an area timed spell, Berserk, has target
`hex`), `counters` too (and may not name the
spell itself); `dispels`, `spares` and `dispels_positive` need a dispel effect, `restores_health` a heal effect; `any_side` (a mastery) needs a `side`;
`needs_effect` needs target `stack`. Later tasks add kinds. Adventure spells have no battle magic; a spell without effects cannot be cast
yet. `side` limits whose stacks a stack spell may be *aimed* at (BAT-MAG-003; a chain's jumps
and an area reach either side): the harvester writes `enemy` for every single-target spell that
harms (the original's target test), and the gap-fill file for Chain Lightning, which is neutral
but which the original's targeting code refuses on the caster's own stacks (E04b T2e). At most four spell schools and
128 spells per ruleset (`MAX_SPELL_SCHOOLS`, `MAX_SPELLS`: the battle keeps one mastery per school
and spell books as bitsets).

**Hero effects** (`h3_content::HeroEffect`, ADR-0013 §3): what a skill level, a specialty or an
artifact gives. Percentages are **basis points** (`bp`, 1/100 %). The translation to the
battle (`h3-heroes`, E04a T4) and the rules that read them come with E04a T4–T10. At most 16 per
list; one entry per kind, except `morale`/`luck` for different sides and `creature_stat` for
different creatures or statistics.

| `kind` | Parameters | Meaning |
|---|---|---|
| `morale`, `luck` | `amount` (≠ 0), `affects` (`own` default, `enemy`, `both`) | battle-long morale/luck change of the affected stacks (Leadership, Luck) |
| `ranged_damage`, `melee_damage` | `bp` (≥ 1) | base-damage bonus of the hero's shots (Ballista included) / melee attacks (Archery, Offense) |
| `damage_reduction` | `bp` (1..=10000) | less physical damage to the hero's stacks (Armorer) |
| `surrender_discount` | `bp` (1..=10000) | cheaper surrender (Diplomacy) |
| `tactics` | `level` (1..=3) | the hero's Tactics level |
| `artillery` | `level` (1–3; pack format v43), `shots` (≥ 1), `double_damage_chance_bp` (≤ 10000) | the hero commands its Ballista: `shots` per command at one target, each with the chance of +100 % damage (BAT-WAR-006); `level` sets the computer's worth of the Ballista (BAT-SIE-021); several such effects: the largest of each value (HER-BAT-005) |
| `first_aid` | `heal_bp` (≥ 1) | the hero commands its First Aid Tent; its largest heal grows by `heal_bp` of the tent's own `first_aid` maximum (BAT-WAR-007); several such effects add up, a skill's grown by its skill specialty (HER-BAT-005) |
| `creature_stat` | `creatures` (omitted: all; `{ creature = "x" }`: x and its upgrades; `{ flag = "dragon" }`), `stat` (`attack`, `defense`, `speed`, `hit_points`, `min_damage`, `max_damage`), `amount` (≠ 0) | fixed change of a creature statistic |
| `skill_specialty` | `skill`, `bp_per_level` (≥ 1) | specialty: the skill's scalable values grow by `bp_per_level` of themselves per hero level |
| `creature_specialty` | `creature`, `bp_per_step` (≥ 1), `speed` (default 0) | specialty: attack and defense of the creature and its upgrades grow by `bp_per_step` of the creature's value (rounded up) per full step of (creature level) hero levels; speed + `speed` |
| `spell_specialty` | `spell`, `bp_per_level` (≥ 1) | specialty: the cast's damage to a stack grows by `bp_per_level` per (hero level div the stack's creature level), rounded up (SoD 300: 3 %; HER-BAT-012, BAT-MAG-004) |
| `primary_skills` | `attack`, `defense`, `power`, `knowledge` (each default 0, not all 0) | changes the hero's primary skills (artifacts); the only kind that counts once **per equipped copy** |
| `morale_at_most`, `luck_at_most` | `value`, `affects` | caps the morale/luck of the affected stacks for the battle (Spirit of Oppression, Hourglass of the Evil Hour: `value = 0`, `affects = "both"`) |
| `alignment_group` | `factions` (2..=16, distinct) | creatures of these factions count as one alignment for the army-alignment morale of the hero's side (BAT-MOR-002; Angelic Alliance) |
| `creature_stat_percent` | `creatures`, `stat`, `bp` (≥ 1) | change of a creature statistic by a share of the creature's own value (Elixir of Life: +25 % hit points) |
| `regeneration` | `creatures`, `hit_points` (≥ 1) | the top creature of each selected stack regains up to `hit_points` at the start of its turn (Elixir of Life) |
| `no_range_penalty`, `shoot_when_adjacent` | `creatures` | the selected creatures shoot without the range penalty / also while an enemy is adjacent (Golden Bow, Bow of the Sharpshooter) |
| `no_retreat` | — | neither side may retreat or surrender (Shackles of War) |
| `school_mastery` | `school`, `level` (1..=3) | the hero casts the school's spells at this mastery; the highest counts (the magic school skills; HER-BAT-011) |
| `spell_damage` | `bp` (≥ 1), `school` or `spell` (neither: every spell) | more damage from the hero's spells of that scope; sums per scope (Sorcery, the Orbs, Ciele; HER-BAT-012) |
| `spell_book` | — | the hero can cast its available spells (the Spell Book; HER-SPL-002, HER-BAT-011) |
| `magic_resistance` | `bp` (1..=10000) | the hero's stacks resist hostile spells: subtracted from their creatures' share; several sources add (Resistance, three artifacts; HER-BAT-013, BAT-MAG-008) |
| `spell_duration` | `rounds` (≥ 1) | the hero's timed spells last longer; artifact types add once each, a combination's parts too (the Conjuring artifacts, Ring of the Magi; HER-BAT-014, BAT-MAG-010) |
| `spells` | exactly one of `school`, `level` (1..=5), `spell` | since v30: while worn, the hero has every spell of the school or of the level (never a creature ability nor a spell with `granted_by_name_only`) or the named spell (the Tomes, Spellbinder's Hat, Titan's Thunder, Armageddon's Blade, the Sea Captain's Hat; HER-SPL-002) |
| `spell_mastery` | `spell`, `level` (1..=3) | since v30: the hero casts the spell at least at this mastery (Armageddon's Blade: Armageddon at Expert; HER-SPL-003) |
| `scroll` | — | since v30: each copy of the artifact holds a spell of its own, which the hero has while the copy is worn (the Spell Scroll; HER-ART-003) |
| `no_casting` | — | since v31: neither side casts in the hero's battles: no hero's spell, no creature's cast or raise, no periodic cast; the strike's creature magic stays (the Orb of Inhibition; HER-BAT-015, BAT-MAG-061) |
| `spell_level_limit` | `level` (1..=4) | since v31: in the hero's battles no spell above `level` is cast by a hero or affects a stack, whoever casts it; the smallest counts (Recanter's Cloak: 2; HER-BAT-015, BAT-MAG-062) |
| `spell_immunity` | `spell` | since v31: the stacks the hero controls are never affected by the spell, whoever casts it (the Pendants, the Sphere of Permanence, Armageddon's Blade; HER-BAT-016, BAT-MAG-063) |
| `spell_level_immunity` | `level` (1..=5) | since v31: the stacks the hero controls are never affected by a spell up to `level`, Dispel excepted; the largest counts (Power of the Dragon Father: 4; BAT-MAG-064) |
| `mind_immunity` | — | since v31: the stacks the hero controls are immune to mind spells unless negated (Badge of Courage; BAT-MAG-065) |
| `negate_immunities` | — | since v31: the side's spells, and spells at the stacks the hero controls, ignore the creatures' immunities and all magic resistance (the Orb of Vulnerability; BAT-MAG-066) |
| `opening_spell` | `spell`, `mastery` (0..=3), `power` (≥ 1) | since v33: the side casts the spell for free at its first stack activation outside the tactics phase, at the mastery, its power the effects' duration, if it affects some stack; in the order of the artifact types (Angelic Alliance: Expert Prayer, 10; Armor of the Damned: Expert Slow, Curse, Weakness, Misfortune, 50; HER-BAT-017, BAT-MAG-068) |
| `eagle_eye` | `bp` (1..=10 000), `max_level` (0..=5, default 0) | since v33: Eagle Eye's chance to pick a spell at each enemy hero cast grows by `bp` (a specialty grows the skill's), spells up to the largest `max_level` may be picked (the skill: 40/50/60 %, levels 2/3/4; the Bird of Perception, the Stoic Watchman, the Emblem of Cognizance: +5/+10/+15 % with the skill; HER-SPL-004, BAT-MAG-069) |
| `necromancy` | `bp` (1..=10 000), `unless_skill` (optional, since v40) | since v37 (E08 T18a; read from E08 T19a2b): after a won battle the hero raises this share of the killed enemy creatures as undead; sources add, a specialty grows the skill's; with `unless_skill` the share counts only while the hero lacks that skill (Necromancy: 10/20/30 %, the executable's table 0x63E9B8; the Amulet of the Undertaker, the Vampire's Cowl, Dead Man's Boots +5/+10/+15 % with the skill, so the Cloak of the Undead King through its parts +30 %; the Cloak's own +30 % without the skill, 0x4E3CD0) |
| `experience_gain` | `bp` (≥ 1) | since v37 (read from E08 T19a): the experience the hero gains grows by `bp` (Learning: 5/10/15 %, table 0x63EA58) |
| `max_mana` | `bp` (≥ 1) | since v37 (read from E08 T18b): the hero's maximum spell points (10 × Knowledge) grow by `bp` (Intelligence: 25/50/100 %, table 0x63EA88; an Intelligence specialist's grow) |
| `join_bonus` | `level` (1..=3) | since v37 (Diplomacy's 1/2/3 since E08 T20a1, `h3_heroes::join_bonus`; read by the wandering monsters' answer, T20b): wandering creatures are readier to join the hero; the levels add, at most 3 |
| `raises` | `priority` (default 0), and `creature`, or `skill` with `by_level` (4 creatures: without the skill, Basic, Advanced, Expert) | since v38 (E08 T19a2, decision 30): the creature the hero's Necromancy raises, by the hero's level in `skill` for `by_level`; of all the hero's `raises` the highest `priority` wins (Necromancy: Skeletons at 0; the Cloak of the Undead King: by the Necromancy level Skeletons, Walking Dead, Wights, Liches at 1, 0x4E3C60; mods may go higher); among equal priorities, if all come from artifacts the lowest artifact id (then creature id), otherwise the lowest creature id |
| `ballistics` | `level` (1..=3) | since v39 (E04c T6): the hero commands its Catapult with this Ballistics level, the highest of its sources (the skill: 1/2/3; HER-BAT-018, BAT-SIE-011) |
| `learn_level` | `levels` (1..=5) | since v40 (E08 T19a2b): the highest spell level the hero may learn grows by `levels` over `[hero_params]`'s `learn_level`; sources add, at most 5 (Wisdom: 1/2/3, so levels 3/4/5; the code's Wisdom + 2, 0x469FE0) |
| `pathfinding` | `level` (1..=3) | since v46 (E08 T35b; read from E08 T39): the hero's Pathfinding level, the highest of its sources; the adventure's step price reads it (the terrains' costs by level, ADV-MOV-003; the skill: 1/2/3, 0x4B1740) |
| `land_movement` | `bp` (≥ 1) | since v46: the day's land points grow by `bp` of the land table's entry, rounded down before the flat points; sources add, each skill's grown by its skill specialty (Logistics: 10/20/30 %, 0x4E4990; HER-ADV-003) |
| `land_movement_points` | `points` (≥ 1) | since v46: flat points added to the day's land points after the rates; sources add, each artifact type once (Boots of Speed 600, Equestrian's Gloves 300: `movement.txt`; HER-ADV-003) |
| `flying`, `water_walking` | `level` (0..=3) | since v46: the hero flies / walks on water on the adventure map; the level indexes the adventure part's fly and water-walk prices, the highest counts (Angel Wings, Boots of Levitation: 3, 0x4B18C0; the spells' levels later; HER-ADV-005) |
| `scouting_radius` | `tiles` (≥ 1) | since v46: the hero's scouting radius grows by `tiles` over the adventure part's base; sources add, each artifact type once (Scouting 1/2/3, the Speculum and the Spyglass 1 each, 0x4E4070; HER-ADV-006) |
| `meeting_spells` | `level` (1..=5) | since v47 (E08 T45; read from E08 T49): at a meeting of two heroes of one player, each learns the other's learned spells up to the lesser of its learnable level and this level, the highest of both heroes' sources, if both wear a spell book (Scholar: 2/3/4, the code's level + 1, 0x4A2940; HER-SPL-007) |
| `gives_spell_book` | — | since v47: equipping the artifact puts a Spell Book into the hero's empty spell book position, on every path (a move, a gain, a combination's build); removing it takes nothing back (Titan's Thunder, 0x4E2A00; HER-ART-007) |
| `navigation` | `level` (1..=3) | since v49 (E08 T70; read from E08 T71): the hero's Navigation level, the highest of its sources; it indexes the adventure part's sea table for the day's sea points (0 without; the skill: 1/2/3, 0x698AEC). A skill specialty on the skill adds its `bp_per_level` of the table's first entry per hero level while the hero has the skill (Sylvia and Voy: 500, so 75 a level; HER-ADV-009) |
| `sea_movement_points` | `points` (≥ 1) | since v49: flat points added to the day's sea points after the table's entry; sources add, each artifact type once, worn or a part of a worn combination (the Necklace of Ocean Guidance 1 000, the Sea Captain's Hat 500, so the Admiral's Hat 1 500 through its parts: 0x4E4990; HER-ADV-009) |
| `daily_resource` | `resource`, `amount` (1 to 2^31 - 1) | since v50 (E08 T81b; read from E08 T82): `amount` of `resource` a day to the hero's player; each worn copy counts, a worn combination's parts too; a skill level's grows with a skill specialty on it; one per resource in a list (the resource artifacts 1, the Cornucopia 4 of four, the Endless Sack, Bag and Purse of Gold 1 000, 750, 500; Estates 125, 250, 500 gold; the resource specialists 1, the gold specialists 350; GAM-RES-004) |
| `mana_regain` | `points` (1..=999) | since v50: the day's spell point regain, the highest of its sources, else `[hero_params]`'s `base_mana_regain` (Mysticism 2, 3, 4; HER-MAN-002) |
| `extra_mana_regain` | `points` (1..=999) | since v50: spell points regained a day on top, each worn artifact type once (the Charm, the Talisman and the Mystic Orb of Mana 1, 2, 3) |
| `full_mana` | — | since v50: the day's spell points fill to the hero's maximum when below it (the Wizard's Well) |
| `free_boarding` | — | since v49: a boarding or a landing converts the hero's points left to the new surface's instead of setting them to 0; only the artifact type that carries it counts, not its parts worn apart (the Admiral's Hat, 0x4A1010, 0x49E670; HER-ADV-009) |
| `whirlpool_protection` | — | since v51 (E08 T102; read from E08 T103a, `h3_heroes::whirlpool_protection`): a Whirlpool's visit takes nothing from the hero's army; any source, a worn artifact type or a part of a worn combination (the Sea Captain's Hat, so the Admiral's Hat through its part: `hero_wears_artifact` 0x4D91F0 with 123; HER-ADV-009, ADV-TEL-006) |
| `town_growth` | `level` (1..=8: an engine capacity since E09 T91a, SoD's 1 to 7), `amount` (≥ 1) | since v52 (E09 T24; read from E09 increment 3's growth): creatures a week added to the growth of a town's creature `level` while the hero is that town's garrison hero or visitor; each worn artifact type once, a worn combination's parts too; one per level in a list (the Legs, Loins, Torso, Arms and Head of Legion: +5, +4, +3, +2, +1 at levels 2 to 6; `town_legion_growth` 0x5BF900; TWN-GRO-001) |
| `owner_town_growth` | `bp` (1..=10 000) | since v52 (E09 T24): every town of the hero's owner grows by this share of its base and castle's growth a week; the highest of the owner's heroes on the map and in its towns' garrisons (the Statue of Legion 5 000; `player_hero_wears_artifact` 0x4BACB0; TWN-GRO-001) |
| `creature_upgrade` | `from` (1 to 8 creatures), `to` (a creature) | since v56 (E09 T92d; read by `h3_heroes::upgrade_specialty`): specialty: a stack of the hero's army whose creature is one of `from` or a direct upgrade of one of them may be upgraded into `to` (never `to` itself), at a town for the cost difference times the count (TWN-UPG-001, HER-ADV-010); at most one in a list; the harvest gives it from the specialty table's type-6 rows (Gelu: `["base:archer", "base:wood_elf"]` into `"sharpshooter"`; Dracon: `["base:monk", "base:mage"]` into `"enchanter"`) |

The three `*_specialty` kinds and `creature_upgrade` are allowed in a hero's `specialty` only.

**Artifacts** (format v3, E04a T3b; `h3_content::ArtifactType`, ADR-0013 §3). A slot is a *kind*
of equipment position with a count; an artifact fits any position of its slot.

```toml
[[artifact_slot]]
id = "charm"
name = "Charm"
count = 2                          # positions of this kind on a hero (1..=8, default 1; all slots together at most 32)
backpack = false                   # optional (default true): its artifacts never go to the backpack (since E04a T4a; HER-ART-002)

[[artifact_slot_override]]         # a later pack changes a slot of its closure (name and/or count)
target = "synthetic:charm"
count = 3

[[artifact]]
id = "sight_lens"
name = "Sight Lens"
class = "treasure"                 # treasure | minor | major | relic | special
cost = { coin = 2000 }             # value by resource (default: none)
slot = "charm"                     # omitted: carried in the backpack only
needs_skill = "marksmanship"       # optional: the effects apply only while the hero has the skill
war_machine = "bolt_thrower"       # optional: the war machine (flag war_machine) it places in battle
effects = [{ kind = "ranged_damage", bp = 500 }]   # hero effects, no *_specialty kinds
parts = ["a", "b"]                 # a combination's parts (2..=16, distinct)
grail = true                       # optional (default false; pack format v54, E09 T76): the Grail, which the dig finds and the Grail's building takes, never captured (HER-ART-004)
```

The compiler checks after all packs: effect lists as above; at most one artifact is the Grail
(`Ruleset::grail_artifact`; the base pack's artifact 2, from the gap-fill); a war-machine
artifact has a slot and is neither a combination nor a part; a combination's parts have slots, are not combinations
themselves and belong to no other combination, its own slot is one of its parts' slots, and the
slots have enough positions for all parts. A combination **locks** one position of every part's
slot except one of its own (`ArtifactType::locks`, derived: Angelic Alliance in the right hand
locks the torso, feet, neck, left hand and head). It gives its own effects, and its parts give
theirs (the derivation, HER-BAT-001). Identical artifacts count once, except `primary_skills`
(the original sums its artifact table per copy: two Quiet Eyes of the Dragon give +2/+2).

**What the harvested hero content leaves out** (the harvester's report lists it; sources and
layouts: `docs/formats/installation.md` §6–§7, `crates/h3-harvest/data/gapfill.toml`):

- Skills without effects yet: Mysticism, Diplomacy's join bonus (E08 T20a) and the adventure
  skills. Their `[[secondary_skill]]` entries exist without levels.
  The magic school skills give `school_mastery` (gap-fill), Sorcery `spell_damage`, Resistance
  `magic_resistance` and Eagle Eye `eagle_eye` with the level limit the skill's level + 1 (the
  executable's value tables, E04b T2a, T2d and T8d); since v37 (E08 T18b) Necromancy
  `necromancy`, Learning `experience_gain` and Intelligence `max_mana` (their tables, §7.4);
  Ballistics `ballistics` (gap-fill, E04c T6); since v40 (E08 T19a2b) Wisdom `learn_level` and
  Necromancy's `raises` Skeletons (gap-fill `[[heroes.skill_effects]]` and
  `[[heroes.skill_extra]]`, the latter added to a table skill's levels).
- Specialties not modelled: 13 resource and 2 creature-upgrade specialties (adventure), Adrienne
  (none). Spell specialties are `spell_specialty` with the SoD growth of 3 % per level (gap-fill
  `[heroes.spell_specialty]`), Ciele's and Luna's a fixed `spell_damage` (+50 % Magic Arrow,
  +100 % Fire Wall).
- Spells: battle magic only for the 13 damage spells (E04b T2a): `target` and the `damage`
  effect from the executable's flag word (installation.md §7.6), areas, Chain Lightning's chain
  and side and the target conditions from the gap-fill file (`[[spells.targeting]]`); the other kinds come
  with their tasks (E04b T3–T7). The town chances are the town records' (`[town.guild]`, E09 T46); hero classes:
  aggression (E09; their tavern weights are the town records', E09 T36); hero availability (campaign heroes, Lord Haart the Knight
  retired by the expansions; E08–E10).
- Checked by experiment batch 1a (SoD, `experiments/results/E04a-batch-1a.md`): Artillery gives
  one Ballista shot at Basic and two at Expert (R6, R7; dispute D1 goes to VCMI and the wiki, not
  the skill text); the creature specialties follow the executable's specialty table: Catherine
  and Sorsha raise Swordsmen and Crusaders, Roland only Crusaders (B4–B6, dispute H-1; the wiki's
  "Catherine only Crusaders" does not hold in SoD). Xeron's +1 speed (H-2, VCMI and the wiki)
  holds in SoD (batch 1b B7).

**What the harvested artifacts leave out** (the harvester's report lists it; facts and sources:
`docs/formats/installation.md` §6, §7.3, `crates/h3-harvest/data/gapfill.toml` `[artifacts]`,
research notes and disputes in `docs/rules/surveys/E04-artifacts.md`):

- The primary skills come from the executable's table; war machines, combination parts and every
  other effect from the gap-fill file. Effects no epic models yet are **pending** (the pack marks
  such entries `# pending: <epic>`): none for E04b since T8d (the opening spells of Angelic
  Alliance and Armor of the Damned and Eagle Eye's three artifacts were its last; the mana
  artifacts and the spell book that equipping Titan's Thunder adds went to E08–E10), the Catapult
  and the siege obstacle penalty (E04c) and the adventure effects (movement, vision, resources,
  growth, the Grail; E08–E10). Since v40 (E08 T19a2b) the three Necromancy artifacts and the Cloak
  of the Undead King have their shares and the Cloak its `raises`.
- Not harvested: the descriptions, the three unused SoD rows (Diplomat's Suit, Mired in Neutrality,
  Ironfist of the Ogre), the combinations' costs (blank in the original table; VCMI's values are
  its own).
- Angelic Alliance's `alignment_group` names the five towns of the SoD text and the wiki; batch
  1b R1 confirmed it in SoD (Conflux and neutral creatures stay separate; dispute D1: VCMI lets
  every non-evil faction mix; BAT-HER-007).
  Speed and hit-point artifacts use the selector "all creatures"; the battle gives war machines
  the hit points but not the speed (batch 1b R8, BAT-HER-005). The Golden Bow's "shooters"
  include the Ballista (open check 2, batch 1b R8; BAT-HER-006).

**Battle parameters** (`[battle]`, Tier 2; exactly one enabled pack provides them): field
size, army slots, damage rolls, attack/defense rates and caps, Defend bonus, the formation rows
`loose_formation` and `tight_formation` (`*_formation[n - 1]` = starting rows of an army with `n`
stacks in slot order, distinct rows of the field; the tight table since E03 T9, BAT-SET-001),
and since E03 `ranged_full_damage_distance`, `ranged_penalty_percent`, `melee_penalty_percent`
(BAT-RNG-002/003) and the morale and luck roll tables `morale_dice`, `good_morale_chances`,
`bad_morale_chances`, `luck_dice`, `good_luck_chances` (chances out of the die's sides per level,
bad-morale chances below the die's sides so that no stack freezes for certain,
at most 8 levels; the table lengths bound morale and luck, BAT-MOR-001..004, BAT-LCK-001/002),
and `war_machine_positions` (E03 T8: three front hexes `[x, y]` of the attacker's war machines by
kind — shooting machine, ammo supply, first aid — mirrored for the defender, BAT-WAR-001). A war
machine's kind follows from its data: flag `shooter`, ability `ammo_supply` or ability
`first_aid`. Since E04a T4a the compiler also checks that the positions leave room for two-hex
machines: each front hex has a hex behind it on the field (a two-hex machine's position), and no
two footprints of either side (the defender's mirrored) share a hex. These are the three
**roles'** places (a role is a machine's behaviour, a closed set in code); every war machine of a
role takes its role's place, so a side fields one machine per role. **Since pack format v54**
(E18's CT-4) a pack may give a machine a place of its own beside its role's with a
`[[war_machine]]` row (`creature = "cannon"`, `position = [x, y]`, the same front-hex rule; a
machine that replaces SoD's of its role needs none): the rows of the enabled packs, in load
order, follow the three places as further kinds, at most four kinds in all (the engine's
capacity, room for HotA's Cannon beside the Ballista); a row's creature must be a placed war
machine (flag `war_machine` with a role, not the Catapult or a turret) of the pack's dependency
closure, in one row at most, its footprints apart from every other kind's. A row's machine
records after its role's place (the original's order: the Catapult, the Ballista, the First Aid
Tent, the Ammo Cart) and takes the army slot after the turrets'; rows are hashed only when there
are any (battle part hash v8 kept). Since E04a T8 `tactics_zone_columns` (one width per skill
level: the tactics zone of a side whose Tactics level exceeds the enemy's by `d` is
`tactics_zone_columns[d - 1]` columns wide, each between 1 and the standable columns; `[3, 5, 7]`
in `base`, BAT-TAC-001; ruleset hash v12). Since E04a T9b the optional `surrender = { resource,
cost_percent }` (the price of a surrender is `cost_percent` of the summed cost in `resource` of
the side's living stacks; `{ resource = "gold", cost_percent = 50 }` in `base`; without it no
side can surrender; BAT-FLE-002, ruleset hash v13). Since E04b T2b `hero_casts_per_round` (how
many spells a hero may cast per round, 1 in `base`; BAT-MAG-001, ruleset hash v15). Since E04b
T6b `side_stack_limit` (a side creates stacks, Clone and Summon Elemental, only while it has fewer
stacks, dead ones included; 20 in `base`, at most 21; BAT-MAG-037, ruleset hash v27). Since E04c
T5 (pack format v37, battle part hash v3) the optional `siege = { walls, gate, moat, second_moat,
moat_defense_penalty, mine_power }`: the siege's field, each list one standable hex per row, left
to right the second moat row's, the moat's, the wall's, the gate one of the walls; the defense a
stack loses in the moat and the town's mines' power without a hero before SoD (BAT-SIE-002 to
BAT-SIE-007; `base` harvests the executable's tables, `installation.md` §7.27, §7.28). Records of
`[[siege]]` need it. Since E04c T6 (pack format v39, battle part hash v4) it also holds the wall
shots (BAT-SIE-009 to BAT-SIE-014; `base` harvests them from the executable and `BALLIST.TXT`,
`installation.md` §7.29): `catapult` (the Catapult's hex), `targets` (the wall-shot targets in the
original's order, each `{ kind = "keep" | "tower" | "gate" | "wall", wall = <hex> }`, the gate's and
a wall's hex one of `walls`, the gate's `gate`; at most 8), `missed` (where a miss lands: walls,
by index), `automatic` (the automatic Catapult's walls) and `fallback` (its next targets),
`castle_bonus` (hit points a Castle adds to each wall) and `ballistics` (four records, none to
Expert: `{ hit = [keep, tower, gate, wall] percent, shots, damage = [the chances of 0, 1, 2] }`,
each summing to 100). Since E04c T7 (pack format v41, battle part hash v5) the towers' and the
keep's targets hold their turrets, `{ kind = "keep", turret = 254 }` (an off-field position, each
its own, at most three; BAT-SIE-016, `installation.md` §7.30), and `turret_count` is the keep's
least creature count (4; `Siege.structures` adds to it). Since E04c T8 (pack format v42, battle
part hash v6) `teleport_moat` and `teleport_walls` (0 to 3) are the Teleport masteries from which a
teleported stack may cross the moat and pass the walls (2 and 3 in `base`, harvested from the
executable's 0x5A3700; BAT-SIE-026, `installation.md` §7.32). Since E08 T124a (pack format v53,
battle part hash v8) `bank_positions = { attacker, defender }`: a creature bank's battle's hexes
`[x, y]` per side, one per army slot, not mirrored; a side's stack takes the entry of its ordinal
among the filled slots, a two-hex stack's position its rear hex with the front one column toward
the enemy (BAT-SET-001, BAT-GEO-002). The compiler checks that each hex and the one in front of
it are standable and that no hex lies in two footprints of either side, so a bank's placement
cannot fail (its battle has no obstacles, war machines or walls). `base` harvests the executable's
`bank_battle_hexes` 0x63D0E0 (57, 61, 90, 93, 96, 125, 129; 15, 185, 172, 2, 100, 87, 8;
`installation.md` §7.62).

**Hero parameters** (`[hero_params]`, Tier 2, E04a T4a; at most one enabled pack provides them,
a ruleset without them cannot validate hero details): `primary_min` (four values, attack,
defense, power, knowledge: lower totals count as these), `primary_max` (the highest primary
skill, base and effective; every minimum at most this), `backpack` (the most artifacts in a
hero's backpack) and since v40 `learn_level` (0..=5: the highest spell level a hero may learn
without a `learn_level` effect). Since v44 (E08 T26b): `experience` (the experience of levels 1
to n: at least two, the first 0, rising strictly), `max_level` (the highest level; `experience`
lists at most `max_level + 1` levels), `wisdom` (the skill a level-up offers when the class's
first interval is due) and `schools` (distinct skills, drawn from when the second is due; HER-LVL-004).
Since v48 (E08 T59): `mana_ceiling` (the most spell points a reward record leaves a hero: its
mana is added and the total held between 0 and this, so a hero above it falls to it; HER-CHG-003,
read from E08 T60). Since v50 (E08 T81b): `base_mana_regain` (the day's spell point regain without
a `mana_regain` effect) and `regain_specialist_bonus` (added to a regain grown by a skill
specialty on its skill), each 0..=999 (HER-MAN-002).
The compiler continues the experience table to level `max_level + 1`, each step the previous
one + a fifth of it, rounded down (HER-EXP-002), and refuses a table above 32 bits (a
`max_level` above 78 with the base pack's levels); the last threshold bounds a hero's experience.
Rules HER-DET-001 and HER-ART-002; the base pack's values come from the gap-fill file
(`[heroes.params]`: 0/0/1/1, 99, 64, 2; the original's levels 1–12, 74, Wisdom, the four magic
schools; 999, `grant_rewards` 0x49FA90; 1 and 1, `skill_mysticism` 0x63E9C8 and 0x4E3FA8), the
resource specialists' income from `[heroes.resource_specialty]` (1, gold 350), the classes' intervals from `[heroes.offer_intervals]` (3 and 3 for the eight classes
the executable lists, 6 and 4 for the others).

**Profiles** (`[[profile]]` with `quirks = { "quirk.<context>.<name>" = true | false }`; unlisted
flags are off): the registered flags are in `h3_content::REGISTRY` and the quirks ledger
(`docs/rules/quirks-ledger.md`); the packs' `faithful` profiles turn every registered flag on
(the preserved and fix-optional quirks: the profile line's comment lists their ids), `strict-fixed`
every one off (since E04b T8e also the data quirks' `quirk.content` flags, which only gated
overrides read). A flag the profile names must be registered (`CompileError::UnknownQuirk`). A
retired flag is not: its position in the registry stays reserved, its name is gone, and a profile
that still names it, on or off, does not compile; the pack format's version does not change when
a flag comes or goes. Retired: `quirk.battle.attack_from_seen_pit` (BAT-QUIRK-2) and
`quirk.battle.creature_mirror_untested` (BAT-QUIRK-9), both on 2026-10-12;
`quirk.battle.natives_sight_at_start` (BAT-QUIRK-1) on 2026-10-13; the adventure lane's
`quirk.adventure.flying_inland_price` (ADV-QUIRK-16) on 2026-10-22.
Profile-level Tier-2 parameters are not implemented yet (backlog).

The compiled ruleset's canonical hash (encoding v15, `RULESET_HASH_VERSION`) covers packs,
profile, quirks, resources, terrains, factions, obstacles, all creature fields including abilities
and upgrades, the battle parameters and the hero content (spells with their battle magic) with
the artifacts and the hero parameters; replays record it.

## The map generator's tables (`rmg.toml`, E14 T2b, T2c, T4b, T4d2, T7c1)

The rmg part (ADR-0029 point 5; `crates/h3-rmg`, parsed by `crates/h3-pack-rmg`) holds the original
generator's three tables as the game reads them: the values as `c_atoi` reads them, a mark's
set-ness as `0` or `1` (survey `docs/rules/surveys/E14-generator.md` §3.1). It compiles from the
enabled packs' files in load order onto the compiled core, whose profile gates the overrides;
nothing is sorted or keyed: the generator draws over the templates in row order and numbers the
zones by row. A pack folder without the file reads as an empty one.

```toml
object_templates = [             # objects.txt's template lines, in file order (its count line is
                                 # their number); a later pack's lines are inserted `before` a line
                                 # (from 0) of the table the earlier packs left, else appended
  { before = 124, picture = "AVA0130.def", passability = "0111…", actions = "1000…", # 48 marks
    editor_terrains = "111111111", terrains = "011111111", # columns 3 and 4, 9 marks each: the
                                 # editor's, never tested, and the ones it stands on (+0x18)
    class = 5, subclass = 129, group = 4, overlay = 0,     # columns 5 to 8
    width = 2, height = 1,       # its picture's .msk (E14 T4b): bytes 0 and 1, 1-8 x 1-6
    colour = "1100…" },          # the .msk's colour mask, 48 marks in passability's order
                                 # (mark k: byte (47 - k) / 8, bit (47 - k) % 8); TOML wants an
                                 # inline table on one line
]
object_template_overrides = [    # replaces `line` of the earlier packs' table, once per line
  { line = 1186, picture = "AVXcrsd0.def", … },
]

[[template]]                     # rmg.txt's templates in row order; a pack appends its own
name = "Meeting \nin Muzgob"     # column 0, a line break as read
sizes = [4, 32]                  # columns 1 and 2: least and greatest map size
zones = [                        # its zone rows in order, every field as read:
  { id = 1, kind = "human_start",  # 3; 4-7: human_start | computer_start | treasure | junction
    base_size = 20, humans = [1, 8], players = [2, 8], ownership = 1, # 8; 9-10; 11-12; 13
    player_towns = [1, 0, 0, 0], neutral_towns = [0, 0, 0, 0],       # 14-17, 18-21
    same_type = false, town_types = "111111111",                       # 22; 23-31 marks
    mines = [1, 0, 1, 0, 0, 0, 0], mine_density = [0, 0, 0, 0, 0, 0, 0], # 32-38; 39-45
    terrain_match = true, terrains = "10000000",                       # 46; 47-54 marks
    strength = "average",        # 55 by its first letter: none | weak | average | strong
    monster_match = false, neutral_monsters = true, monster_towns = "000000000", # 56; 57; 58-66
    treasure = [[500, 3000, 9], [3000, 6000, 6], [0, 0, 0]] },        # 67-75: low, high, density
]
connections = [                  # its connection rows in order, one per row
  { zones = [1, 3], value = 3000, wide = false, border_guard = false, # 76-77; 78; 79; 80
    humans = [0, 0], players = [0, 0] },                                # 81-82; 83-84
]

[[connection_override]]          # changes a connection of the closure's templates
template = 43                    # its index in the table as it stands after the pack's templates
connection = 10                  # its index among the template's connections
fixes = "quirk.content.rmg_8xm8_zone_ids" # optional: a data quirk, applied only with its flag off
zones = [6, 37]

[[obstacle]]                     # rand_trn.txt's rows; a pack that gives them gives the whole table
type = 135                       # columns 3, 4 and 6
subtype = 0
terrain = 0
modifiers = [10, -5000, 10, 0, 0, 0, -5000, -5000, -5000] # 7-15, dirt to water
adjacent = [100, 10, …]          # one score per obstacle row (columns 16 on)
overlap = [5, 5, …]              # one score per obstacle row (after Adjacent)

[generator]                      # the executable's constants (E14 T2c; `sod` only): a later
                                 # pack's replace an earlier's; a part without them has no
                                 # generator (ADR-0029 point 5)
heroes_roe = "1111…0000"         # per hero id, the hero table 0x679DD0's byte +0x38 (RoE's)
heroes_expansions = "1111…1111"  # +0x39 (the expansions'), one mark per hero
heroes_campaign = "0000…1111"    # +0x3A (a campaign hero): RMG-SET-008's bans
map_limits = [[26, 200], …]      # object type and limit per map (0x640718), the table's order
zone_limits = [[2, 1], …]        # per zone (0x640808): RMG-SET-009
layout_cos = [10000, 9807, …]    # step 1's 32 cosines (0x682500) in ten-thousandths (E14 T3c): the
layout_sin = [0, 1951, …]        # table's doubles are the ones nearest them; the sines (0x682600)
terrain_towns = [[0, 1, 4, -1], …] # per terrain, dirt to lava and water, four town types
                                 # (0x682450; -1 ends a row's own, RMG-ZON-008, RMG-QUIRK-12)
native_terrains = [2, 2, 3, …]   # per town type, Castle to Conflux, its terrain (0x6408C8)
picture_sets = [                 # the terrain painter's sets (0x642BD8; E14 T3e), dirt to lava
  { through_dirt = true, land = true, share = 50, pictures = [[8, 0, 4], …] }, # and water:
  …                              # bytes +4 and +5, the decorated share in percent, the
]                                # pictures in order as runs [shape, flag, count] (RMG-TER-006)
rock_pictures = [[0, 0, 0, 8], …] # rock's (0x6424A8) as runs [shape, a, b, count]
object_not_entered = "0001…"     # the object settings by class 0 to 231 (object_settings_init
object_from_above = "0001…"      # 0x41B500; E14 T4b), one mark per class: +0x0 (not entered),
object_removable = "0000…"       # +0x1 (entered from above), +0x2 (removable), +0xC (a
object_decoration = "0000…"      # decoration, written first; E14 T7c1); the classes whose
object_class_groups = [[165, 114], …] # +0x8 (their templates' class, rmg_objects_read) is not
                                 # their own: class and group, in order (a class twice: the last)
guard_threshold_low = [50000, 2500, …] # a connection's guard value tables by monster strength 0
guard_threshold_high = [50000, 7500, …] # to 5 (E14 T4d2, RMG-CON-018): the low and high
guard_factor_low = [0, 2, 3, 4, 6, 6]   # thresholds (0x6823F0, 0x682408) and their factors
guard_factor_high = [0, 2, 3, 4, 4, 6]  # (0x682420, 0x682438), six values each
object_generators = [            # the object generators in order (0x538B10 run over values;
  { kind = "plain", type = 2, subtype = 0, value = 100, density = 20 }, # E14 T5c, RMG-OBJ-001):
  { kind = "tent", type = 10, value = 5000, density = 10 }, # kind (plain, random_artifact,
  { kind = "spells", type = 6, subtype = 0, value = 5000, density = 2, levels = [1, 1], schools = 15 },
  …                              # creature, experience, gold, spells, tent, dwelling, resource,
]                                # prison, scholar, shrine, witch_hut, seer_creature,
                                 # seer_experience, seer_gold, scroll), type, subtype (none for
                                 # tent, dwelling and the seer huts': the loop's), value (-1:
                                 # computed), density; `amount` (experience, gold, prison, the
                                 # seer huts' experience and gold), `level` (scroll), `levels` and
                                 # `schools` (spells: least and greatest level, air 1 fire 2 water
                                 # 4 earth 8); a creature reward stands for one per creature
reward_budget = [5000, 7000, …]  # a creature reward's budget by level 0 to 6 (0x6824E0)
reward_rounding = [50, 12, 5]    # its count over these to tens, fives, even (0x534250)
seer_reward_offset = 4000        # a seer hut's creature reward: (2v - 4000) / 3 (0x534B70)
reward_creatures = [118, 145]    # RoE's and the expansions' creature ids walked (0x538BBC),
dwelling_subtypes = [58, 80]     # dwelling subtypes (0x539786), heroes a prison draws among
prison_heroes = [128, 145]       # (rmg_hero_draw 0x54B112)
dwelling_creatures = [106, 96, …] # the creature of each class 17 dwelling by subtype (0x63D570)
map_name = "…"                   # the writer's texts (rmg_write_header 0x549CB0; E14 T7c1,
description = "…%s…%i…"          # decision 34): the map's name; the description's c_sprintf
description_versions = ["…", "…", "…"] # format (`%s`, `%i`, `%%` only: the template's name,
description_separator = "…"      # the seed, the width, the levels, the players, the computers,
description_human = "…"          # the water's name, the strength) and its suffix by format;
description_town_choice = "…"    # per colour the separator, the human clause and the town
colour_names = ["…", …]          # choice's; eight colours' names, nine town types', three
town_names = ["…", …]            # water settings' (RMG-WRT-001, -010)
water_names = ["…", "…", "…"]
```

The `.msk` is the one `msk_load` 0x514610 finds: the picture's name from its last `.` replaced
by `.msk`, in `H3sprite.lod`, then `H3ab_spr.lod` (the game's sprite search order, the first
holding it winning), else `default.msk` (1 × 1, its anchor coloured); every shipped line has its
own (survey §2.1).

The compiler refuses a line, template or connection index past its table or outside the pack's
dependency closure, a line replaced twice by one pack, a `fixes` that is no registered
`quirk.content` flag (checked in every profile), and an obstacle row without one Adjacent and one
Overlap score per row, and generator's tables whose three hero mark strings differ in length,
whose limits name an object type past 231, or without 32 cosines and sines, nine rows of town
types from -1 to 8 and a terrain from 0 to 8 per town type, or without nine picture sets of
shares up to 100, each set and rock's of at most 127 pictures of shapes up to 28, or without 232
object settings whose class groups are below 232, or whose object generators' counts pass what
they walk (the creatures past 145, the dwelling subtypes past `dwelling_creatures`, the prisons'
heroes past the hero marks) or name a dwelling's creature outside 0 to 144, or whose writer's
texts name other than eight colours, nine town types and three water settings or whose
description's conversions are not `%s`, five `%i`, `%s`, `%i` (E14 T7c1) (a flag or variant
other than 0 and 1, an object generator with a subtype where its kind loops or without one where
it does not, or with another kind's fields, runs past
127 pictures, object settings' mark strings of another length than 232 or a class group's class
past 231, a colour mask not of 48 marks, a footprint outside 1-8 × 1-6 and a guard table not of
six values are refused when the pack is read). The harvested `ab` pack carries 8XM8's six overrides (RMG-QUIRK-22, from the
gap-fill); `cargo xtask verify --with-original-data` also compares the compiled part with the text
tables (`crates/h3-pack-rmg/examples/original_data.rs`) and the packs' `.msk` fields and object
settings with the sprite archives and the executable (`crates/h3-harvest/examples/original_data.rs`).

## Scenarios

A scenario (`synthetic/scenarios/*.toml`, parsed by `h3-pack-battle`) is a battle setup for tests,
the CLI and benchmarks:

```toml
[scenario]
id = "skirmish"
packs = ["synthetic"]            # enabled packs (any order)
profile = "synthetic:faithful"
obstacles = [58, 75]             # optional: blocked hexes, row-major (BAT-GEO-003)
terrain = "synthetic:meadow"     # optional: the battlefield's terrain (BAT-TER-001)
battlefield = "synthetic:hallow" # optional: the special battlefield's key (E04c, BAT-TER-002),
                                 # resolved by the battle
anti_magic = true                # optional: at an anti-magic garrison (BAT-MAG-061)
random_obstacles = true          # optional: generate obstacles for the terrain and battlefield
                                 # (BAT-GEO-004; the tools use stream OBSTACLES of the battle
                                 # seed); not together with `obstacles`
attacker_war_machines = ["synthetic:bolt_thrower", "synthetic:aid_tent"]  # optional, per side:
defender_war_machines = ["synthetic:supply_wagon"]  # war machines by key, one per kind (BAT-WAR-001)
tight_formation = ["defender"]   # optional: sides in tight formation, the others loose (BAT-SET-001)
attacker_funds = 2000            # optional, per side (`defender_funds`): what the side can pay
                                 # for a surrender (BAT-FLE-002; default 0)
difficulty = 2                   # optional: the game's difficulty, 0 Easy to 4 Impossible
human = ["attacker"]             # optional: the sides whose player is human (both default to
                                 # a game of two computer players on Easy; ADR-0023 point 7:
                                 # only the computer's choices read them, BAT-SIE-023)
ranking = ["synthetic"]          # optional: the packs' ranking, pack ids, the later applied last
                                 # ("Enabling packs"; default: none, the tie-break by pack id)

[scenario.options]               # optional: the game options that differ from their defaults
# "option.<pack>.<name>" = true  # by key, a bool, an integer or a choice's name ("Game options")

[scenario.attacker_hero]         # optional, per side (`defender_hero`): the battle hero leading
hero_type = "synthetic:brea"     # the side, given directly (BAT-HER-001, Q31); a side without
attack = 2                       # one is not led by a hero (quirk Q-0003). Every field but
defense = 2                      # hero_type defaults to 0 (effects: none, no spell book); the
power = 1                        # Catapult's control joins with sieges (E04c)
knowledge = 1
tactics = 2
mana = 10
max_mana = 10
ranged_bp = 1000                 # damage bonuses in basis points (BAT-HER-004): the side's shots,
melee_bp = 1000                  # its melee strikes, and the reduction of strikes against it
reduction_bp = 500               # (at most 10 000); optional `ranged_single`, `melee_single`,
                                 # `reduction_single`: the original's single-precision value of
                                 # the rate as an f32 bit pattern, which a derived hero carries
                                 # under quirk Q-0005 (OPEN-QUESTIONS Q45, E04b T3c); the tent's
                                 # and the `spell_damage` and `magic_resistance` effects' as
                                 # `single`
surrender_discount_bp = 4000     # optional: the surrender discount (BAT-FLE-002, at most 10 000)
spell_book = ["synthetic:spark"] # optional: the spell book by spell key (BAT-MAG-001; E04b T2b;
                                 # a derived hero's in spell order, HER-SPL-002)
ballista = { shots = 1, double_damage_chance_bp = 5000 }   # optional: the side commands its
                                 # Ballista (Artillery, BAT-WAR-006)
tent = { heal_bonus_bp = 10000 } # optional: the side commands its First Aid Tent (First Aid,
                                 # BAT-WAR-007; the bonus of its largest heal)
catapult = 2                     # optional: the side commands its Catapult with this Ballistics
                                 # level, 1..=3 (BAT-SIE-011; replay format v27)
masteries = { "synthetic:spark" = 2 }  # optional: the mastery per spell by spell key, 1..=3 (none
                                 # for a spell not listed; BAT-MAG-002); replaces `schools` since
                                 # replay format v20 (E04b T8a, the masteries are derived per
                                 # spell, HER-SPL-003)
effects = [{ kind = "morale", amount = 1 }, { kind = "luck_at_most", value = 0, affects = "enemy" }]
                                 # battle effects as in "Hero effects": so far `morale`, `luck`,
                                 # `morale_at_most`, `luck_at_most` (BAT-HER-003), `no_retreat`
                                 # (BAT-FLE-001), `stack_stat` (BAT-HER-005: `creatures` as in
                                 # "Hero effects" (omitted: all), `stat`, `op` = `add` |
                                 # `percent_bp` (rounded up) | `percent_bp_down`, `amount`),
                                 # `regeneration`, `no_range_penalty`, `shoot_when_adjacent`
                                 # (BAT-HER-006), `alignment_group` (BAT-HER-007; at most 16
                                 # factions), `spell_damage` (`bp`, `school` or `spell` by key),
                                 # `spell_specialty` (`spell`, `bp_per_level`, `level`: the
                                 # hero's level; BAT-MAG-004), `magic_resistance` (`bp`;
                                 # BAT-MAG-008) and `spell_duration` (`rounds`; BAT-MAG-010),
                                 # parameters as in "Hero effects". A morale or luck effect and an
                                 # alignment group may name their `source` (CLT-Q40, replay
                                 # format v32; omitted: temporary): `{ kind = "skill", skill =
                                 # "base:leadership", level = 2 }`, `{ kind = "artifact",
                                 # artifact = "base:clover_of_fortune" }`, `{ kind = "specialty" }`,
                                 # `{ kind = "visit", mark = 0 }`, `{ kind = "building", faction =
                                 # "base:castle", index = 22 }`. A scenario's `[scenario.siege]`
                                 # names its morale and luck by building: `bonuses = [{ building =
                                 # 5, morale = 1 }]` (the index in the faction's town record;
                                 # replaced `morale` and `luck`)

[[attacker]]                     # one entry per stack
slot = 0
creature = "synthetic:spearman"  # full key
count = 30

[[defender]]
slot = 0
creature = "synthetic:brute"
count = 8
```

The battle context validates the setup when the battle starts (slots, counts, obstacle hexes,
war machines, heroes).
