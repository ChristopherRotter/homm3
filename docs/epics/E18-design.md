# E18 design note — the shared core's shape (T3 to T5)

The working detail ADR-0031 leaves to this note: the setup's input, the load order with a
ranking, the hash, the options' file and values, the switches' data and resolution, and who
touches which files. Written 2026-12-01 after the checkpoint Q61, before T3 and T4 ran in
parallel; pruned as the tasks implement it, deleted when the epic closes.

## 1. The setup's input (T3 creates it, T4 extends it)

- `h3-content` gets `src/setup.rs` with `RulesetSetup`: the profile key, the **ranking** (pack ids,
  the later applied last) and, from T4, the **chosen options**. Built with a builder so that
  adding a field breaks no caller: `RulesetSetup::new(profile)`, `.with_ranking(ids)` (T3),
  `.with_options(pairs)` (T4).
- `Ruleset::compile_setup(packs, &setup)` and `compile_setup_with(packs, &setup, &registry)`;
  today's `compile(packs, profile)` and `compile_with` become `RulesetSetup::new(profile)` with
  nothing else, so every caller and every hash stays as it is.
- Errors are `CompileError` variants: T3 adds its three **after** the last variant that exists
  today, T4 its own after T3's (the second branch to merge rebases; the conflict is one list).

## 2. The load order with a ranking (T3)

Today (`ruleset.rs`, `load_order`): repeatedly load the ready pack (every dependency loaded) with
the smallest id. With a ranking: **a ranked pack is ready only once every pack ranked before it is
loaded**; among the ready packs the smallest id still goes first. So:

- an empty ranking is today's order, exactly;
- ranked packs load in their ranking's order; unranked ones keep the tie-break by id;
- a ranking that lists the whole load order reproduces it (one candidate at each step), which is
  how a replay or a saved game replays its order (§4);
- refused at setup: a ranked id not among the enabled packs, an id ranked twice, and a ranking
  that contradicts the dependencies (the loop finds no ready pack: report it as the ranking's
  error, not as a dependency cycle, when the dependencies alone have none).

The ruleset parts (`h3-towns`, `h3-adventure`, `h3-content-battle`, `h3-rmg`) already follow
`core.packs()`, so the ranking reaches them with no change in their crates.

## 3. Overrides by independent packs (T3)

A pack still overrides only entities of its closure (`ReferenceOutsideDependencies`). Two packs
that override the same entity both apply in load order, field by field; a list field is one
field. T3 checks that the core's overrides (creatures, heroes, hero classes, artifact slots)
already behave so and fixes any that do not, then adds **the overlaps**:
`Ruleset::overlaps() -> &[Overlap]`, one row per (entity key, field name) that two or more enabled
packs set, with the packs in load order; sorted by (entity key, field). Not hashed (it follows
from the content). The parts' own overrides list their overlaps when their lanes need it (T6's
inbox note), not in E18.

## 4. The hash and the recording

- **Ranking:** nothing new. The packs are already hashed as `(id, version)` in load order, so a
  ranking that changes the order changes the hash and an empty one keeps it. The replay header
  already stores `packs` in load order; whoever compiles from a header passes those ids as the
  ranking (§1), which reproduces the order (§2).
- **Options (T4):** a trailing section of `Ruleset::hash_into`, written **only when the enabled
  packs declare at least one option**: the declared count, then per option in registry order its
  key, kind, bounds or choices, default, dependencies and the game's value. No pack declares one
  today, so no byte changes and `RULESET_HASH_VERSION` stays (the doc comment names the section
  and the condition).
- **Switches (T5):** the same, a trailing section after the options' only when some enabled pack
  provides a variant: per switch provided, its key and the resolved variant's name.
- **Recording (T4, cross-lane by the user's consent, Q61):** the replay header (`h3-sim`'s
  `ReplayHeader`, the adventure's in `h3-sim/src/adventure/replay.rs`), the replay and scenario
  files (`h3-files`, its `adventure/` part) get the chosen options that differ from their
  defaults, as `(key, OptionValue)` in key order (typed: TOML bool, integer, string). Absent means none: every file written
  today reads unchanged and every golden replay stays byte-identical (no format bump, no
  re-record). Loading passes the header's pack ids as the ranking and its options to
  `RulesetSetup`. The server's manifest and lobby (`h3-protocol`) are the server lane's: an inbox
  note.

## 5. Game options (T4)

- **File:** `options.toml` beside `core.toml`, optional (absent: no options). Parsed by `h3-pack`
  (`parse_options`) into `ContentPack.options`; the pack directories' loaders read it when it is
  there.

  ```toml
  [[option]]
  name = "stack_experience"        # the key is option.<pack>.<name>
  kind = "bool"                    # bool | choice | int
  default = false
  requires = [{ option = "option.wog.commanders", is = true }]

  [[option]]
  name = "neutral_growth"
  kind = "choice"
  choices = ["none", "weekly", "daily"]
  default = "weekly"

  [[option]]
  name = "bank_guard_percent"
  kind = "int"
  min = 50
  max = 200
  default = 100
  ```

- **Declarations are checked at compile:** a duplicate key, a default out of range or not among
  the choices, an empty choice list, `min > max`, a `requires` naming an option outside the
  pack's closure or an unknown one, a requirement whose value does not fit that option's kind.
- **Choices are checked at setup:** an unknown key, an option of a pack not enabled, a value of
  the wrong kind or out of range, the same key twice, and a broken dependency: an option set
  away from its default while one of its `requires` does not hold (with the other options'
  chosen or default values) is refused.
- **Compiled:** a registry in load order, then declaration order; each option a dense
  `OptionHandle`, its value an `i32` (bool 0 or 1, the choice's index, the integer). A rule binds
  once, at its part's compile: `Ruleset::option(key) -> Option<OptionHandle>` (`None` when the
  pack is not enabled: the rule's absence), and reads `Ruleset::option_value(handle)` at the
  decision point. `Ruleset::options_differing()` gives the recording's list (§4).
- Profiles set no options (ADR-0007, Q60 decision 2): nothing in `profiles` changes.

## 6. Switches (T5, on T3 and T4)

- **The registries are code, one per context:** a `SwitchRegistry` type in `h3-content` like the
  `QuirkRegistry` (index = position, never reordered), each entry a key `<context>.<name>`, its
  variants by source name (`base`, `ab`, `sod`, `hota`, `era`, `wog`, …; the first is the default,
  the engine's plain rule) and, per variant, the quirk flags it subsumes. `h3-content` holds the
  core's registry (empty until a lane adds a switch); each context crate holds its own, added by
  its lane with its first switch.
- **The packs' data:** `[[switch]]` rows in `core.toml` for every context (the core reads them
  all, so resolution is one place): `switch = "battle.luck_without_hero"`, `variant = "hota"`,
  optional `toggle = "option.hota.<name>"` (a bool option of the same pack). A pack provides at
  most one variant per switch.
- **Resolution in the core's compile, by name:** of the enabled packs providing a variant, the
  last in load order whose toggle is on (or that has none) wins; otherwise the switch keeps its
  default. The core stores the resolved `(switch key, variant name)` list; the core's own switches
  map to dense ids through its registry. A part maps the rows of its prefix through its registry
  at its compile and refuses an unknown switch or variant: `h3-content` gives the generic helper
  (`ResolvedSwitches::for_registry(&registry) -> Result<dense, error>`), the parts call it when
  their lanes add a switch.
- **Subsumed flags:** a resolved variant's subsumed flags read as off through the helper's
  `effective_quirks(core.quirks())` for that registry; the profile's bits themselves stay as they
  are (they are hashed already).
- **Editions:** `base`, `ab`, `sod` are variants like any other, provided by those packs without a
  toggle; E11's lane adds the rows to `packs/` (the battle lane's paths) with its rules. T5 tests
  them on synthetic registries and packs only.

## 7. Who touches what

| Task | Branch | Files | Lanes reached |
|---|---|---|---|
| T3 | `shared/e18-t3` | `h3-content` (`setup.rs`, `ruleset.rs`, `error.rs`, tests), docs | shared only |
| T4 | `shared/e18-t4` | `h3-content` (`options.rs`, `pack.rs`, `ruleset.rs`'s hash, `setup.rs`), `h3-pack`, `h3-sim`'s replay headers, `h3-files` | ai, battle, adventure: `cross-lane` |
| T5 | `shared/e18-t5` | `h3-content` (`switches.rs`, `pack.rs`), `h3-pack` | shared only |

- The synthetic packs `ext-a` and `ext-b` are **test fixtures inside the shared crates** (inline
  TOML in `h3-pack`'s tests, or `ContentPack` values in `h3-content`'s), on the synthetic base:
  `packs/` is the battle lane's.
- T4 builds its self-contained part (the file, the registry, the checks, the hash section) beside
  T3, then rebases on T3's branch for `RulesetSetup` and the recording. T5 branches from both.
