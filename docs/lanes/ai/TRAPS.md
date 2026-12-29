# AI lane — standing traps

Moved out of the lane's HANDOFF on 2026-10-24 so that session start stays short; verbatim, grouped by area. Read the group for the area your task touches; delete a trap when it stops applying, merge duplicates, add a new one under its area (a trap of every lane goes into `docs/HANDOFF.md` or the topic doc it belongs to, a `shared/` change).

**Ownership**
- The battle lane still writes rules the encodings show: a new observation feature or action entry comes as a `cross-lane` pull request from the battle lane with this lane's version bumps (`docs/08-work-process.md`, "Lanes"). This lane's own changes to `h3-battle` (an engine query the env needs) are `cross-lane` the other way. A new encoding also changes `python/h3env/train/layout.py` (the entity network's; `h3-sim`'s `the_python_layout_is_the_encodings` tests fail otherwise).
- `docs/07-simulation-and-ai.md` is shared: only `--scope ai` checks it (T3a's edit slipped in).
- Since `shared/` #1430 (2026-12-05) coverage runs only the logic crates' tests and the
  `coverage_tests` adapters', so `--scope ai`'s coverage (three logic crates) reports 20 lines of
  other lanes' files that `h3-sim`'s tests used to reach (`state/flags.rs:59`, `rewards.rs:652`,
  `state/cast.rs:161`, `town/capture.rs:61`, `town/hire.rs:464`, `h3-heroes` `spells.rs:325`,
  `:339`), `master`'s scoped run alike; CI's full verify passes. Compare with `master`'s scoped
  run before chasing one (E31 T4d2). At E13 T2 (2026-12-28) they are eight: `state/world_view.rs:244`,
  `town/rows.rs:455`, `h3-game`'s `observe.rs:913` and `:914`.
- `--with-original-data`'s harvest check reads `Data/H3sprite.lod` and `Data/H3ab_spr.lod` too
  (since E14 T4b, the generator's footprints): stage them with the bitmap LODs, each in its own
  call, or the step fails at once (E31 T2i0 ran the crates' `original_data` examples by hand).
- A failing property test writes its case into the crate's `proptest-regressions/` file: never
  commit one of another lane's crate (`git add -A` took h3-adventure's reach case at E31 T2e and
  made every CI run fail); its seed goes into that lane's inbox.
- `h3-cli` is the battle lane's except `src/ai/`; its golden replays (`fixtures/`) and `benches/battle/` stay with battle, and change when the encodings or the replay format change: regenerate them deliberately (`fixtures/README.md`) in the same pull request.

**The computer player (E31)**
- `h3_game::computer`'s coverage must come from `h3-game`'s own tests: the adventure and town
  lanes' scoped verifies cover `h3-game`'s files with its tests alone, so a line only `h3-sim`'s
  tests reach fails their verify. The crate's test cores' creatures are worth 0 (`ai_value`): an
  army-value comparison is tested in `h3-sim` on the original packs. A step that cannot happen
  until a later task is left out, not written: a dead region fails coverage. Coverage counts each
  operand of `&&` and `||` and the early return of a `?` as a region: an early return that
  cannot happen (a town not in the store) goes through `and_then`/`zip`, not `?`.
- `computer-turns-towns-36` is lane-only and counts inside `h3_game::computer::choose`, which
  reads the adventure state and `h3_heroes::primary_skills`: a `POLICY_VERSION` bump or a drift
  from `master` moves it (re-baseline, naming the cause). It names `--variant faithful`: the
  commands' default is the fair variant since E31 T7e (`Variant`'s default), whose `choose_fair`
  never enters `choose`, so a count without it would be 0. `h3 ai computer --checked true` asks
  each command twice: never in the workload. It is lane-only, so CI never runs it: after another
  lane's merge, run it before trusting it (E10 T4's game end broke it unseen until E31 T3). A
  game of `h3_sim::computer::play` is built `.endless()` (E10 decisions 26, 27): an ended game
  leaves `choose` nothing to play and reports `Stalled`.
- AI-QUIRK-1 (`quirk.computer.original_ai_slips`, E31 T4d1a): the crate's test cores' `t:faithful`
  has no quirk, so each computer fixture calls `computer::tests::with_slips` before its compile
  (the flag on in `t:faithful`, a `t:fixed` without it): a new fixture without it tests every
  slip's fixed side (the town fixtures' `rules_with_adventure` too: `artifacts::tests::town_rules`
  calls it, E31 T4d1b; start's `rules_with`, `towns/tests.rs::rules_edited` and
  `computer/tests.rs`' `towns_rules` since T4d1c). A slip's fixed side is tested with `t:fixed`
  (or a fixture compiled with `computer::tests::without_slips` in its edit, `armies/run/tests.rs`'
  `rules_fixed`), its as-read side with the default; `h3-battle`'s estimate tests take the flag
  from `rules_with_slips()` (profile `t:computer_slips`: `t:slips` is the battle AI's); the artifact values read the flag once, `Valued::slips`. A blind re-read (Q30) works on a copy of `scripts/exe.py` and of `docs/exe/map.toml`
  with every `summary` blanked (`summary = "-"`; `refs` dropped): the map's summaries name the
  slips. A §5.5 row's address can name a callee rather than the slip's site (#31: the cited
  `ai_university` 0x524ED0 tests its gold; the slip is the visit's purchase at 0x5256E7, E31
  T4d2): ask the reader what the row claims, and check where the claim happens before building.
- The computer's search inlines its guard test (`entrance_guarded`) into its loop only while the
  test stays small: inlined, the fight answer it asks pushed the test out of the loop (+1 % on
  `computer-turns-towns-36`, E31 T4d1a); `objects::fight_answer` is `#[inline(never)]`.
- A `Memory` is the host's, one per computer player, never the game's: a host that rebuilds a
  game (a load, a replay) starts it empty (its turn restarts; ADR-0030 point 5).
- The turn's start runs one computer search per enemy hero (the threat fold, `start.rs`; since
  E31 T2i0 `h3_adventure::search` in mode 3, about 85 % of `computer-turns-towns-36`, four times
  the human reach it replaced: no fog in mode 3, objects and teleporters passed, the whole map):
  a change to the search moves that workload, and every search the planning adds (T2i) multiplies
  it. The capture estimate before the search costs more than
  it saves (T2d: most enemies on a small map take some town). The start's weights are kept as
  their inputs: read them through `Record::weights`, never recompute them from the state later.
- The computer's search (`h3_adventure::search`, E31 T2i0, AI-Q41) is the ai lane's code in the
  adventure lane's crate: every change is `cross-lane`, its coverage comes from `h3-adventure`'s
  own tests (`search/tests.rs`), and after a change run the adventure reach workloads too
  (`reach-xl-144`), since a module of `h3-adventure` can move the reach's codegen. It must stay
  the original's to the node: the open list's order and its drop at 500, the 16-bit costs stored
  after a 32-bit insert position, the place and pass slots; T2i0's tuning hashed every search of
  the workload against the first build's (a throwaway harness): do the same for a speed change.
  What it cannot compute is the caller's (`SearchAsks`: the danger map, `ai_fight_answer`, the
  boat marks; `SearchJumps`: mode 4's castable jumps and levels, as `pathfinder_run` sets them).
- **What a planning keeps** (E31 T7c6, `Valued`'s `fights`, `answers`, `reaches`, each a `fight::Once`):
  a fight by the ground and the army, a search's fight answer by the kept destination and the tile,
  a colleague's reach by its search's start and whether the hero stands shown; the rest they read
  is the hero's own in one state. An estimate that comes to read something else puts it into the key, and a
  builder that changes a read (`Valued::paying`, `under`) empties what depends on it; else the
  second question gets the first one's answer, and no refusal shows it. Check: the state hashes of
  a dozen `h3 ai sweep` games before and after. Measure by instructions: the sandbox's wall clock
  reads the same games up to 40 % apart from run to run.
- The search's town travel (E31 T6c1, `search/gate.rs`, CPU-PTH-008, -009) asks
  `SearchAsks::castle_gate` at every passage through a town of the hero's team from mode 3 (the
  threat fold's searches too) and once per other own town of each such passage: the answers are
  one table a search (T6c2a: `plan::Gates::of`, read at the first ask through the `Asks`'
  `OnceCell`; the threat fold's `Gates::built` once a fold or danger map, its asks `plan::Threat`),
  never the town state per ask. **A free jump** (the fixed side: the engine's Castle Gate costs no
  points without AI-QUIRK-1, priced 0 by the search) can repeat without end: the walk records the
  town it leaves (`Turn::gated`, E31 T6g, AI-Q93) and the hero's `Gates::of` reads it closed for
  the turn (`Gates::closing`); a new free move (a jump) needs the same bound. **A teleporter with
  one exit** has it since AI-Q102 (CPU-PLN-012, `plan/ways.rs`): the walk keeps the tiles its hero
  came out at (`Turn::crossed`), and one at both of whose ends it came out is closed in its searches
  (`SearchAsks::teleporter_closed`): a value that reads the hero's own tile (the caster's ground)
  sent it through a gate 581 times in a turn. A teleporter with several exits stays open: its
  re-rolls (Hold the middle) end with the points alone. The
  threat searches' asks are no longer `NoAsks`, whose constant
  `None` let the compiler drop the search's team test before the ask: that test now costs about
  47 M Ir on `computer-turns-towns-36` (+0.2 %), on any map. A gate's marks live in the cells only:
  the pop clears them before the expansion, so the walk reads them off the path's nodes. Town
  Portal's answer (T6c2b, `plan/portal.rs`; E09 T92c): with AI-QUIRK-1 the original computer's
  jump (TWN-TPT-004, `town::travel::computer_portal`), so a change of TWN-TPT-004 must move
  `portal::answer` and `portal::destination` with it; without it (the fixed side alone) the
  engine's cast's, the human's: a change to TWN-TPT-001 or -002 (the ground, the destination below
  Advanced) must move `portal::refused` and `portal::destination` with it, or the walk zeroes
  heroes the plan sent there (no refusal, but a hero that waits every day). The fair variant goes by
  `refused` in every profile (AI-Q101; `Valued::under` tells the plan, the walk asks `answer` again).
- **A computer's own move that is too dear is refused with a human's reason** (E12 T38, T47):
  `AdventureState::plan_of_a_computer` answers `Blocked` or the fog's, never `TooFewPoints`. Test a
  price for `Ok`, not for `TooFewPoints`; `MovePoints::is_a_computer_s_alone` tells such a move.
- **The fair variant's own points** (AI-Q101): its Dimension Door is paid on `Turn::spent`, never in the
  state, so a new read of a hero's points in the policy goes through `Turn::points` (the planner's
  `on_map` has them already) and never through `HeroOnMap::movement`, or the fair player walks on
  points it has paid away. The rules' tests cannot see it: the command is legal.
- The walk (E31 T2j, `computer::walk`) issues `MoveHero` (a flyer's where it goes on: `FlyTo`, E12
  T39; `Walk::stretch` picks it by `ending`) over stretches that end only where the
  engine stands a hero (`ADV-MOV-009`; since F4 and E31 T5b every place of the search, a flight's
  up off an object not visited from above too), and a move the engine
  would refuse is never issued (`apply` refuses it whole: the property tests fail). A new
  mismatch between the search's places and the engine's stops is settled in `Walk::stretch`
  from the engine's public reads, never by applying a command on a copy. A walking hero's
  `h3-sim` scenario walls its heroes in (rock) when it needs them still.
- Test fixtures of the walk: `Record::default()` has the rate's row 0, which the memory's decode
  refuses (a round trip sets it to 1); `plan::tests::jump_rules` takes maps up to 12 a side; in
  the crate's test cores the wood is the gold (resource 0) and the town fixture's Shipyard costs
  nothing.
- The simulated combat is `h3_battle::estimate` (AI-Q34), the battle lane's crate: a change
  there is `cross-lane`, its coverage comes from `h3-battle`'s own tests (`src/estimate/tests.rs`,
  on `tests::support`'s ruleset with Fight Values and AI kinds patched in), and its inputs are
  contracts (`BattleHero` and the available spells; `h3-battle` never depends on `h3-heroes`).
  The fight estimate's tests (`computer/fight/tests.rs`) can set Fight and AI values only on a
  core built from `crate::tests::core_pack`; the town fixtures' cores are worth 0.
- The spell values (`h3_battle::estimate`'s `caster.rs`, E31 T2e) are the battle AI's odds' too
  (`aim.rs`, BAT-AI-008): a change there moves the battle's choices and needs `h3-battle-ai`'s
  tests and the battle benches. The skill value's switch is one for the level-up's setup path
  and the computer's (`h3_heroes::choice`, the adventure lane's): a change moves HER-LVL-006.
  `h3_heroes::derive_battle_hero` leaves `max_mana` 0 (the game sets it): `fight::battle_hero`
  sets it, which the caster record's mana is.
- Coverage counts the implicit else of an `if let` and of a `let … else` as a region: a case
  that cannot happen (a chosen spell's target) goes through `Option::into_iter().for_each` or
  `unwrap_or`, not a branch.
- The crate's test cores refuse content keys outside their pack's namespace (`KeyOutsidePack`):
  a lookup of a `base:` or `sod:` key cannot be tested in `h3-game`. The computer reads the
  original packs' content by handle where the handles are the original's ids (the artifacts 0 to
  140, the base pack's creatures 0 to 117, the skills, the resources, the schools in the base
  pack's order) and its tests pad the core to those ids (E31 T2f); a spell past 56 is not (SoD
  appends Titan's Lightning Bolt): read it from the content that names it.
- `h3_heroes::first_position` re-derives the worn combinations' locks at each call: asked per
  artifact and hero it cost the turn start's mean 62 M Ir (E31 T2f); `artifacts::Valued` asks it
  once a slot for the artifacts that are not combinations. The mean values 134 artifacts per hero
  at every turn start: a change to an effect's value or to `Valued`'s reads moves
  `computer-turns-towns-36`.
- The town fixtures (`crate::town::tests`) start each player with the adventure pack's 2 000
  gold and give the creatures fight values of 0, so every fight estimate on them is lost; a
  second core resource needs a mine of it in the adventure pack. `towns/tests.rs` (E31 T2g)
  clears the starting resources, sets the fight values and adds the mine. A special goal the
  build drops (E10's settle: a hero or town goal whose owner's team holds a human, a loss whose
  side holds none) reads as the standard one: a test of a value under a condition first checks
  `state.victory()` or `state.loss()` (E31 T5a).
- The object value switches on the original's class, which `objects::Class::of` reads from the
  engine's `ObjectKind` and its parameters (CPU-OBJ-001, E31 T2h): a new kind, or a new parameter
  that tells two classes apart (a bonus visitable's days, a gift's price), needs its arm there,
  else the object is worth 0. In `objects/tests.rs` a visit marks a free object (pin the value
  before it), a hero starts at full mana (the Magic Well refuses it) and the Black Market's stock
  is drawn at the setup (set the drawn artifacts' costs).
- **The errands** (E31 T3a, `computer/errand.rs`, CPU-TRN-006): `choose` resumes an errand
  before an open decision, since its own market and hire dialogs are decisions: an errand that
  opens one answers and closes it itself. Its army steps (`Move`, `Split`, `Dismiss`) are asked
  of `legal_management`/`legal_town_management` before they are given; one the engine would
  refuse ends the errand (AI-STUB-28), never a command `apply` refuses. A caller starts one as
  `Errand::of(routine)` in `Turn::errand` and gives its first `resume`'s command.
- **The reach folds** (E31 T3b, `computer/defence.rs`, CPU-TWN-006): `Pass::Start` and
  `Pass::Middle` run the defence fold before the threat fold, on one set of searches kept in the
  memory's `Fold` (the recruits change nothing a search reads). Until the start's fold ends,
  `Turn::record` is the last turn's (an empty memory's: zeros, the rate's row 1), which the runs'
  trades read and write as the original's record; `start::recorded` replaces it after. The middle
  searches again: a change to the search counts twice a turn. `start::record` is the tests' (no
  recruit). A fold test needs a threatened town whose run gains (the start records' fixture: the
  imp worth 70 000); the town fixtures' creatures are worth 0, so their runs buy nothing.
- **The join without room** (E31 T3b, `computer/armies/join.rs`, CPU-ARM-008): `choose` asks
  `turn::join` before the default answer for an open army dialog that is not a Leave Guards one;
  its errand's last step is the dialog's `Close` (an errand refused falls back to the default).
  The computer's `Army` has the original's seven slots: test a join on a seven-slot fixture
  (`objects::tests::rules`), never the town fixtures' two (their slots 2 to 6 look free).
- **The builds** (E31 T3c, `computer/build.rs`, CPU-TWN-007 to -011): every read is keyed on the
  town pack's `original_id`; a building without one is never valued nor in a chain, and the crate's
  town fixtures have none (`build/tests.rs`'s fixture sets them, its core's fourth creature keyed
  `t:elf` for the battle part's row; a second faction's record cannot join the town fixtures: the
  Grail's cost test compiles a `TownRuleset` alone). The fixtures' setup builds every town's
  Village Hall. After each build the weights are recomputed, so a test's next choice is the
  reweighed record's (`start::reweigh`). The day's marks the policy keeps (CPU-TWN-011) reach the
  readers through `build::marked` and `errand::Ctx::kept`: a new reader of a town's day's mark (the
  visit's dwelling, T3e) reads both. A game whose players share one team ends at its first command
  (GAM-END): test such a team's reads directly, not through a turn.
- **The hires and the gifts** (E31 T3d, `computer/hire.rs`, `computer/shares.rs`, CPU-TWN-012 to
  -015): the middle's rest is two passes, `Pass::Hire` and `Pass::Shares`, each starting an errand
  the next waits for. The prospects search from a hero the map does not hold
  (`Planner::placed_search`, `AdventureState::computer_search_as`); `Planner::search` still gives
  none for a hero off the map. The values read the treasury through `Asked::treasury` (the
  prospects' overlay, `Valued::paying`): a new read of the treasury in a value goes through it,
  never `state.treasury`. A tavern hero's army and points come from `GameState::away_hero`.
  Tests: `hire::tests::rules` (the build fixture with a Tavern and both tavern classes; a second
  offer needs a cleric free, so added heroes take the last knight types); a hired hero walks in the
  second pass and its battle leaves the turn without a command (loop until `choose` gives none).
  The test adventure pack allows three players, and a team of all of them ends the game at its
  first command: a gift is applied only with the third on its own team, holding a hero.
- **The town visit** (E31 T3e, `computer/visit.rs`, `armies/exchange.rs`, CPU-TWN-016 to -021,
  CPU-ARM-009): every hero picked on its own town's entrance visits first (the original's at each
  `ai_hero_turn`), so a frame test with a hero on T0's entrance now sees the visit's commands (its
  formation's move, the `Open`) before the garrison step; `Turn::visit` keeps the hero whose turn
  goes on after it. A walk's move into its own town returns `Resumed::Visit` and keeps the walk at
  `Phase::Visited` for the step's bookkeeping after the errand. A visit's sub-routines (exchange,
  formation, runs, payments) live in its `Stage`: an errand is one routine. The exchange cannot
  move a hero's last stack out first: a transfer lands in a free slot first. The engine gives a
  step's visit of the buildings at the entry (TWN-ONC-001), the original at the visit's end. Tests:
  `visit/tests.rs` on the build fixture with a Blacksmith and the skills padded to eight (Wisdom),
  driving each visit with its errand's encoding and every prefix read back; the trades need a
  Marketplace and the record's means above its demand to sell anything. The victory town's hold
  (E31 T5b, `visit/hold.rs`, CPU-TWN-024) is decided in `turn::visit` before the errand starts:
  an errand's `Ctx` has no points overlay, so a routine that must set or read a hero's points
  decides it there. Its fixture `visit::tests::holding` (red a computer: the build drops a capture
  goal of a human's team; a test checks `state.victory()` first). Since E31 T6b the visit buys the
  record's building a hero visits once, else its University (by role): the fixture's `t:town` has
  a free University (map slot 22), bought where it is missing and worth above 0 (`t:wits` is worth
  0 to the fixture's hero, the core's third skill `t:dark` 104); the visit's dwelling built first
  marks the town (a test of a later purchase runs on Easy, where a computer-only team builds none),
  and an experience building's build opens a level-up the test's `drive` does not answer.
- **The arrangement and the merchants** (E31 T3f, `computer/equip.rs`, the visit's `merchants` and
  `stock`, CPU-ART-012, -013, CPU-TWN-022, -023): the original puts artifacts on and off to value
  them; the port values a copy of the hero's details (`Valued::with` and a caster record per copy:
  a whole equipped value each, so an offer costs a value per position) and gives only the human's
  moves that end where the original's do, each asked of `legal_management` before it is given. The
  walk is the original's positions 0 to 16: every slot's first four positions but the spell book's
  (SoD's fifth misc never). The merchants' prices are the human's (`MarketParams::artifact_price`
  at the trader's count), the original's choice of resource kept. Tests: `equip/tests.rs` on the
  artifact values' fixture (`artifacts::tests::rules_and_battle`: 141 artifacts, the battle part's
  least morale and luck; Attack and Defense 0 make the factor 1); `visit/tests.rs`' `tower_rules`
  inserts two factions so `t:town` is the Tower (the original's 2), its building 11 the merchants.
  What follows a gain (CPU-ART-015, `equip::Held`) is found by comparison: `Walk::held` before each
  move, taken at the next `go`, dropped by a meeting; `Turn::held` at the turn's end, with the
  experience: an ally's computer gives artifacts in its turn too (`ADV-QUIRK-90`), without any, and
  builds nothing. A new way a hero gains artifacts
  inside a step needs its class in `walk::arranges` (built only, or arranged too), one outside a
  step its own snapshot; a combination locks its parts' positions, so a fixture with two ring
  positions has none free after a build of two rings.
- **A trace against the original** (E31 T2k; runbook `clients/capture/README.md`, "The computer's
  trace (E31 T2k)"): the computer's turn runs without the clock while no human sees its heroes,
  so only `xdd.c` section 12's hooks see inside it; a hook reads its stack arguments before the
  call (the callee overwrites them). Seed the original's generator (`run`'s default) and force its
  destination noise to the engine's draws (`--noise`), else the sides part at the first close
  choice. Since E31 T7d each hero's fight factor (+0x47A, CPU-SIM-014) is drawn on both sides too
  and not yet written into the original: a close guard's or danger's value differs until `sync`
  writes the engine's. Placed heroes with experience level up at the game's start (GAM-SET-002), drawing
  skills on both sides: give them eight Expert skills, and let the harness write the engine's
  primary skills, spell points and chest words into the original. What an increment does not port
  must stay idle on the trace's map (T-A's drain). A towns' trace (T-C, E31 T3g, `--trace c`) also
  writes the treasury, the tavern offers with their heroes, the guilds' slots and the stock, and
  the offers again before each computer turn; the humans need a town (none: they lose on day 7,
  and the game ends); the original logs its towns in the player's list order and every hero wears
  a Catapult; tune a map on the engine's side (`h3 ai trace`, under a second) before a run.
  Fights (T4e2): a battle with no human side is the original's quick battle (the simulated combat
  and its draws, hooked at 0x4AD5EE; the engine's too under `faithful` since E31's quick battle, GAM-BAT-018,
  but from its own stream, and fought under `strict-fixed`), so keep the guards
  one-sided (each too weak to kill one of the hero's creatures, savage, never fleeing: the spec's
  defaults) and the experience under the next level; the engine numbers AB's creatures after the
  base's 123 (`diff` maps them to the original's ids).
- **A level-up inside an errand** (E31 T3g): a build, a hire or the opening can give a visit-once
  building's experience (TWN-ONC-001) and open a level-up, which the engine holds every other
  command behind: `choose` answers it before resuming the errand, so a new routine whose commands
  can give experience needs nothing more.
- **The answers** (E31 T4a, `computer/answer.rs`, CPU-ANS-001 to -005): `choose` asks
  `answer::answer` after the join without room and before the default, for an open offer or
  choice only, and only while the memory holds the day's turn (the record's weights); a hire question
  goes to `shop::question` (T4b). The engine's `Offer` and `Choice` carry no visited tile: `answer::visited`
  finds it from the type and anchor (the hero's own tile, else one of the eight around it). A hero
  standing on the tile is valued with the object under it (`objects::visit_answer`), never
  `fight_answer`, which finds the hero itself there. Tests: `answer/tests.rs` on the object values'
  `Case`, the hero moved beside the shared game's object (`beside`); the plumbing through `choose`
  on `objects::tests::game` with the object at (1, 0).
- **The purchases and the exchanges** (E31 T4b, `computer/shop.rs`, `computer/meeting.rs`,
  CPU-ANS-006 to -010, CPU-ART-014, CPU-SKL-004): `choose`'s order for a decision is the join, the
  meeting's errand (`turn::meet`), the offers and choices (`answer::answer`), the windows
  (`turn::shop`), the default; a level-up comes before all and reads the memory's last record,
  whatever its day. The purchases are stateless (each call the routine's next on the state as it
  stands): a new window answer must keep that true (nothing skipped becomes worth buying later in
  the visit), or become an errand. While a hire question or dialog is open the engine takes no
  market window and no army move: the dwelling's merges, trades and displaced stack come before
  the step that visits (`shop/ahead.rs`, CPU-ARM-010, the walk's `Phase::Armed`); a stack is
  dismissed only for a certain purchase, so never in the fair variant (its world shows a full
  week's stock whatever was bought), and what is left is `AI-STUB-38`. A test that loops `choose` to a meeting's end stops at the decision's
  close: the errand's last resume runs into the frame (an `EndTurn`). Tests: the objects fixture
  has no town part, so `Asked::gold` (the town params' gold) is 0 there and a University buys
  nothing: test it on `towns::tests::game` with `build::tests::rules_with`; the fixture's gog is
  level 1 (a dwelling's free level), a garrison's one stack gives all but one creature.
- **A dropped errand loops** (E31 T4e1): an errand's step the engine's listings refuse drops the
  errand silently (`AI-STUB-28`) and the default closes the dialog, so a value that keeps promising
  that step brings the hero back while its points last (T4e1: the exchange took a hero's single
  stack whole by a move into a free slot, which ADV-ARM-002 refuses; 872 defaulted closes on the
  shipped maps, a colleague met about 19 times a day under `strict-fixed`). A new errand step is
  tested against the engine with the hero's last stack in play. The decisions left to the default
  (by kind) and the drops are counted by `h3 ai sweep` (the census, E31 T5e1, below); a loop of
  meetings needs a throwaway copy counting meetings per hero and day (never committed).
- **The sweep** (E31 T5e1, `h3 ai sweep`; the fair variant unless `--variant faithful` is named,
  since T7e: every command in `E31-log.md` before it means the faithful one where it names none):
  build it in release (`cargo build --release -p
  h3-cli`), run it under `nohup` on `original-data/install/Maps` with `--out` outside `target/`
  if the results must survive a `cargo clean`; it resumes from its result files (`<out>/<profile>/
  d<n>/<map>.toml`), so a VM's restart or a background job lost while the session waits on the
  user costs only the games in play (their markers count a start; two starts without a result:
  `lost`). A hang inside one `choose` (a loop no turn bound sees) is written `hung` and ends the
  run: rerun to go on, the hung game skipped; a battle still fought past `--battle-rounds` (100)
  ends only its game, `endless` (E31 T5f1). Since T5f1 every colour of its games is a computer
  (`sweep::computers`, AI-Q66: the import counts a colour a human may play as human), so its
  battles are hidden (GAM-BAT-016) and end by the simulation past round 30 (BAT-END-004, counted
  as `simulated`); since E31's quick battle only `strict-fixed` fights them: under `faithful` they are decided
  at their start (GAM-BAT-018, AI-QUIRK-7), told by `BattleStarted` and `BattleEnded` alone, never
  open and never given to `Sink::battle_ended`, so `simulated` counts none there; T5e2's games, with
  the maps' human flags, are not comparable with later ones.
  A profile to day 28 takes about 40 minutes on two CPUs (E31 T5e2; the longest game 63 s), so
  `--hang-s 300` loses less than the default 1800 s; a hang left: `gdb -p` on the hung process
  shows where (`thread apply all bt`). Its census (`h3_game::computer::Census`) is never a
  choice's input: a new count goes beside `Memory::defaulted` (the memory's `Trace`) or
  `trace::Dropped` (the turn's record, carried over the start's new record in `turn::fold`, as the
  heroes' fight factors are), and
  a `Record` literal in a test needs `..Record::default()`. Its fallbacks (the system's answer or
  turn's end) make a game with a problem differ from `play`'s from there on: read the first
  problem, not the counts after it. Its longest turns are faithful's by design (E31 T5f2: §5.5
  #86 and #87, colleagues meeting while their points last, up to 377 frame commands; strict-fixed
  164): a long turn is read with a throwaway dump of its frame commands (never committed), each
  with the mover's points and the armies an army move touches.
  **Its times are the budget's measure** (ADR-0030 point 13, AI-Q76: each game's mean turn at most
  50, 160, 200, 300 ms on S, M, L, XL, no turn over 1 s): run both profiles, five difficulties, to
  day 28 with `--threads 2` and nothing else on the CPUs (the setup's baseline stopped, no bench,
  no build; 83 minutes at E31 T5i); a game's mean is its result file's `turn_ms_total` over
  `timed_turns` (the summary's map row averages ten games), its worst `turn_ms_worst`.
- **The duel** (E31 T7b2, `h3 ai duel`): built and run as the sweep, `cargo build --release -p
  h3-cli`, then `h3 ai duel original-data/install/Maps --maps 100 --out <folder>` from the
  repository's root (it reads `packs/`): about 5 minutes to day 112 on two CPUs. A generated
  map's seed is its whole identity (profile, difficulty, levels, the game's seed), so more maps
  extend a folder; another `--days` or `POLICY_VERSION` needs a new one. To replay one map:
  `h3 rmg generate --size s --humans none --players 2 --computers 0 --water random --monsters
  random --levels <1, or 2 for an odd tens digit> --seed <n>`. Its turn times count only with
  nothing else on the CPUs. The sweep and the duel share `ai/games.rs` (the runner) and
  `sweep::play_out` (the driver): a change there is both commands'.
- **The fights** (E31 T4c, `computer/battle.rs`, CPU-ANS-011, -012, GAM-BAT-015): `start_battle`
  computes a computer side's retreat facts through `computer::retreat_facts`, whose artifacts'
  worth builds the player's record from the state (`start::valued`: the weights' inputs and every
  hero's values, `players_heroes`): a battle of a non-human hero costs that, and a change to the
  artifact values moves those battles. The facts and the leave question are hashed battle state:
  a test that builds a battle's expected setup (`tests/battles.rs`' and `town/tests/siege.rs`'
  `expected_setup`) adds them for the computer's sides. The adventure env answers a handed
  Ballista turn after every step (`AdventureEnv::play`): a recorder takes `step_journaled`, never
  `step_decoded`, or its replay misses the env's own commands. The split is the walk's errand
  before the stretch's move (`Phase::Armed`, then the move without the split): a test of a walk onto
  a human's hero sees `Resumed::Errand` first. An errand that gives nothing must let the walk go
  on at once (`turn::step`'s `continue`): falling through to the next hero replans and replaces the
  walk, an endless loop inside one `choose` that no turn bound sees (the sweep found it on
  `Dead and Buried.h3m`; `walk/tests.rs` hangs without it). Its tests on pure armies use the artifact values'
  rules (the cart a shooter worth 50); a creature past the core's is worth 0 and does not shoot.
  A computer's **defending** hero with the better Tactics is split by `start_battle` itself against
  a human's attack (`computer::defending_split`, E31 increment 7): the battle's setup then differs
  from the map's army until the battle ends, and an expected setup of such a battle takes the split
  army by hand (`expected_setup` leaves the map's).
- The traces (E31 T5h): every setup draw of the engine must be written into the original by
  `h3trace.py`'s `sync` before the first computer turn, or the trace parts from day 1 (T-B parted
  on the computer's kind, player +0x34, and the day's points it gives; `--no-ai-bonus` is only a
  diagnostic). The computer's Grail grid is not the human puzzle view: it is built from the
  pieces' harvested `covers` (TWN-HBL-002, `puzzle_mask_piece` 0x52C8B0), the view's rectangles
  give other near-ties. A computer hero's planning reads the map with the hero lifted off its
  tile, or on it after a stop that shows it (CPU-WLK-015, `Planner::shown`): a new read of a
  hero's own tile, or a search another hero runs during its planning, asks which.
- The fair variant's world (E31 T6d, `E31-design.md` §5, ADR-0030 point 14): the port runs on a
  copy in which the objects are numbered anew and the towns stop at the highest `TownId` its
  player sees, the heroes' store at the highest `HeroId` the world keeps. A command or a memory
  field never holds an object, boat or monster index (name an object by its tile, type and
  anchor), and no value may count on the map's last town or hero (placeholders below the highest
  kept); a hero the world keeps always has details. A new read of something the player may not
  know is a new row of the survey's §5.2 with its replacement in the world. The parts:
  `h3_adventure`'s `state/world.rs` and `world/contents.rs` (T6e1, T6e2, the adventure lane's
  since), `h3_towns`' `world.rs` (T6e3, the town lane's), `h3_game`'s `state/world.rs` (T6e4a, the
  adventure lane's; its `HeroPool::world` the town lane's): `GameState::world` builds what the
  parts are given (`WorldShown`, `TownShown`) from the game's own observation, so a new thing the
  game shows changes the world in the same change (the viewer's open offer too, `WorldShown::offer`
  since T6e4b1, the Grail `WorldShown::grail` since T6e4b2: its place from the viewer's puzzle and
  observation, its presence from the heroes and towns the viewer is shown as its own; a new
  reader of the Grail in the world reads that guess, never the game's place). The world's static
  map numbers only the Obelisks it keeps but counts the others (`obelisk_count`, the puzzle's n,
  public): `obelisks()` lists the kept ones alone. A pair of
  the property of one projection, one world moves only what the world replaces. Another player's
  heroes' points are recomputed on the world (`start_turn`), so a pair may move their points spent
  or week marks, and another computer's kind (row 46, 0 in a world). Property 1's stated gaps
  are the tests' `comparable` and the head of `h3-game`'s `state/world.rs`: another player's
  garrison hero is never in a world, so the popup's top-level mark of one reads false (T6e3; the
  open garrison exchange's object index is gone with E12 T44). A question's guards are told by the object's kind
  (`question_guards(part, offer)`), since a world's artifacts carry none. `h3-sim`'s
  `computer/tests.rs` checks properties 1 and 3 on five played fixture maps; `h3-game`'s coverage
  counts only its own tests. **Its cost** (E31 T6g: a world a fair command, so the fair variant's
  turn is about half the world's on XL): the adventure part reads what the viewer sees from
  `state/world.rs`' `Sight`, two planes built once a world, a footprint's tiles a row of eight
  columns at a time (`world_sight.rs` holds them to the tile-by-tile reads); a new reader there
  uses them, never `on_fringe` or a mask's 48 offsets per object. Measure a world with `h3 ai
  computer --worlds true --variant faithful` (its games T6e4b2's and T6g's; the default's
  `choose_fair` builds a second world a command) on Myth and Legend at Impossible (XL) and callgrind's
  `<h3_game::state::GameState>::world`; the slowest game's mean (that map, faithful profile,
  Impossible) held 280 ms of XL's 300 in T6g's sweep. Since T7c6 `GameState::world` asks the
  observation's parts one by one, never `observe` (XL 12.5 M to 2.0 M Ir a world): a fact a player is
  shown that `observe` alone adds does not reach the world. The next cut is the host's cache
  (`E31-design.md` §5). **The
  world against the game** (T6g's sweep): a command names no object by its index (since E12 T44 a map
  garrison's is the open exchange's, `ArmyRef::MapGarrison`), so `choose_fair` maps nothing back; a
  command field that held one would name another object of the game; a world's derived structure that a rule
  computes from the whole map (the Subterranean Gates' pairs) keeps the game's result restricted
  to what the world keeps, never the rule run anew on the kept part (`Channels::with_gate_pairs`:
  re-paired gates sent a hero through one gate 771 times). The sweep finds both: read its
  `longest_turn` and refusals first.
- The goal question (E13 T2, `goals.rs`, ADR-0034): it opens after the planning's draws and its plan, with
  the port's own walk kept in it, so the first row costs nothing and changes nothing. A change of
  `turn::hero_turn` keeps that order: anything drawn, planned or written to the memory after the
  question for the own choice alone breaks the identity (`h3-sim`'s
  `an_agent_that_takes_the_first_row_plays_the_fair_player_s_game`). A new way for a walk to end or
  replan (`walk.rs`) is asked for a chosen one too (`Walk::chosen`): one that ends with the points
  unspent and the hero where it stood asks again without end. A new kind of place the port goes to
  outside `Planner::candidates` (as the Grail target) goes into `plan/goals.rs` too, or only the first
  row can choose it.
- The fair variant (E31 T6f1, `choose_fair`): the port is `play`, `choose` and `choose_fair` its two
  entries. The variant's fog is the planner's (`Planner::fog`, the faithful's default in
  `Planner::new`): a new search of the planning passes `self.fog`, and a new path to a planner
  (beside the turn's frame, the hire's `Hiring`, the walk's `Ctx`) carries the fog from the call,
  or the fair variant plans with the computer's fog unseen (a mode-3 threat search has no fog
  test). What the original gives an unexplored tile the fair variant gives the explored tile
  beside it, and a gate or monolith whose exit its world does not hold (`plan::frontier`, E31
  T7c): a new read of an unexplored tile in the planning asks that too, or the variant stops
  exploring there. `plays` repeats `play`'s gates on the game so that a world is built only for a player
  that plays: a new gate of `play` goes into `plays` too. A `Memory` carries no variant: a host
  plays each seat in one `Variant` for its life (T7b1: `Host::seated`'s, `Host::new` one for every
  seat, kept by `restarted`; the server session's from `GameSession::computer`, the offer's
  `Computer`), a player's battle sides by its own variant's seat (`h3_sim::computer::fight`), an
  unowned side by its foe's (the neutral seat's own only against an outside seat or nobody); a
  new host or seat takes the variant from its caller, never a default. The two battle seats chose
  alike for every neutral command of the E08 duel and the town maps (T7b1's probe): a test of
  the neutral's routing compares the variant chosen, not the games. `h3-sim`'s `fair_days` plays a game with every player fair on a fair host (the
  properties at each answer and every 7th command). The world has no history: what the player
  learned by its own visit and the game no longer shows (an emptied Windmill, a dwelling's
  creatures) is full again in the next call's world, so the variant remembers it itself
  (`computer::left`, E31 T7c) or walks back to it all day; a new object whose emptied state
  `GameState::world` hides joins `left::forgotten`, a stock that is never drawn anew goes to
  `stock::Seen` (kept for the whole game).
- A guess in the fair world is unbiased, never the safest-looking bound: the least count of a
  count's word read as caution and was the opposite, since the port attacks what it takes for weak
  (E31 T7c: 0.18 of the score by day 28 lay in the monsters' word alone). A count known by its word
  is `MonsterParams::count_middle`; it must stay a count of its word, or the world's observation and
  the world of a world change (`state/tests/world_contents.rs`).
- Nothing shown is not nothing there: what the fair world leaves empty the port walks into (E31 T7c:
  the map garrisons of Fort Noxis, 0.2 of that map's score). Where the game shows a player nothing, the
  world holds what usually stands there, by a public statistic, and holds it for the empty one too.

**Environment**
- An agent sees the projected observation only (AI-Q1 decision 10); `fork` and `state_hash` read the full state, for tools and training (the C ABI is for trusted local consumers, ADR-0011; never forward the hash to a client).
- `BattleSetup.human` and `.difficulty` change the computer's automatic choices (the turrets, the automatic Ballista, the moat avoidance; ADR-0023 point 7): the batch sets `human = [true, true]` for every episode (ADR-0025 point 6) and masks Retreat and Surrender out (point 7); `BattleEnv` and the single-env C functions stay as they are (replays and the battle benchmarks use escapes).
- `verify --scope ai` skips the golden replays (their crate `h3-cli` is the battle lane's) and the battle benchmarks: after a change to `h3-sim` run `cargo xtask determinism` and `cargo xtask bench-check --workload random-rollouts-full` too.
- `verify --scope ai`'s clippy lints only the crates the lane owns whole (`h3-sim`, `h3-ffi`), not `h3-cli` (its `src/ai/` is ours) nor `h3-game`: after a change there run `cargo clippy -p h3-cli -p h3-game --all-targets -- -D warnings` before the PR (E31 T4e2: a collapsible `if` in `ai/trace.rs` failed CI's gates).
- **The goals' env** (E13 T3, `h3_sim::goals::GoalEnv`) plays on `Host::next_or_ask`, whose order of
  seats `Host::next` shares: change the one and both change, or the first row is no longer the fair
  player's game. A difficulty is a number from 0: **Hard is 2**, 3 is Expert, where the computer has
  more gold, movement and starting goods, so the same policy scores 0.19 there and 0.57 at Hard; name
  the difficulty beside every score.
- **A second clone of `GameState` compiled in `h3-sim`** takes the first out of
  `AdventureEnv::fork`'s body: +3 to +5 % on the adventure lane's `fork-*` workloads with nothing of
  theirs changed (E13 T4; seen only once another module had moved the code units). `GoalEnv::fork` is
  `#[inline]` for it, so its callers' crates hold that copy; keep any other clone of a game in this
  crate the same way, and run `fork-rewards-36` after adding one.
- **The goal observation** (E13 T4, `goals/observation.rs`) reads the player's observation, never the
  state: a new column from anywhere else fails `two_games_alike_to_a_player_are_seen_alike` at best
  and leaks at worst. The fair player's numbers hold sentinels (a lost fight is about −1 000 000 000):
  a new one of them gets a flag, not the raw number. A changed column raises
  `GOAL_OBSERVATION_VERSION`.
- **The env's computer seats** (E31 T5c, `AdventureEnv::with_computers`): the env plays them
  inside `step`, `reset` and its build (`settle`), so a step can span a computer's whole turn and
  a reset its start: their commands are the step's events and journal (a recorder of a game's start
  takes `reset_journaled`; `with_computers`' own start is unjournaled). `to_move` never names them
  and their step is `StepError::Hosted`; the env answers a handed Ballista turn only for an outside
  player (a computer seat's is its battle AI's, as in `play`). `StepError::Computer` is the one
  error after which the env changed (the step's command applied, then a refusal or a stall of the
  env's own: `fault`, the episode over). The host's streams are drawn from the game's seed
  (`StreamId::seat`, the neutral seat's `AGENT`, as `play`'s): a caller's agent of `AGENT` under the
  same seed draws the same numbers as the hosted neutral seat. A `while let` over `to_move()` holds
  its borrow through the body (a step inside fails to borrow): take the seat in a `let … else`.
  A field of `AdventureEnv` costs every fork (the adventure lane's `fork-*` workloads, gated at
  2 %): T5c's first three fields cost +5 % (the env built in a temporary and copied), a boxed
  one the same; what a fork copies stays one `Option<Arc<_>>` per concern (`computers`, cannot
  fail) and the rules and the setup one `Arc<Shared>` (E31-log T5c).
- `legal_commands` lists no casts: the cast heads come from `cast_targets` × `second_targets` (the battle lane's trap; `h3_sim::action`).
- The batch (`h3_sim::batch`) skips an episode that ends before an external seat could act and gives up after 64 in a row (no side to move until a reset): a scenario whose internal seat always acts first and ends it (a step limit of one) does that. Its per-env values come back as `EnvReport`s, which `h3-ffi` converts for the C arrays.
- `batch::pool` holds this lane's only `unsafe` outside `h3-ffi`: `Pool::run` erases a job's lifetime and is sound only because it blocks until every worker is done (a worker's panic too). Keep any new call through `run`, never a stored job.
- `BattleBatch::choice` (`h3_batch_choice`, C ABI v37, E25 T16) draws from the acting side's seat
  stream, as that seat inside the call would: one call per decision, then the step; a second
  call before it draws again (a random policy's choice changes, and the replay of the seat's
  episodes is lost). The all-seeing seat's choice reads the whole state: a teacher's labels for
  trusted tooling, never an agent's input.
- `batch-system-neutral-v1` moves with `h3_battle_ai` (lane-only): re-baseline it at a `POLICY_VERSION` bump, or a change of `h3-battle`'s `world.rs` or `observe_as`'s list (its defender is the fair system actor since E25 T14).
- `batch-random-encounters-v1` (lane-only) counts the battle engine inside `BattleBatch::step`: the battle lane's merges move it unseen by CI (+2.10 % found at E31 T3a after #1288's fixes); a branch that does not touch `h3-battle` or `h3-sim` re-baselines it naming the merges.
- **Two system actors** (E25 T14, AI-Q14, C ABI v36): `system` (`Policy::System`, seat 4) is the fair one (`h3_battle_ai::choose_fair`), the neutral kinds' defender, and may train; `system-all-seeing` (`Policy::SystemAllSeeing`, seat 5) is `choose`, E25's target, never in training. A record's or a bots' table's `system` before C ABI v36 (bots' table schema 2) is the all-seeing one.
- The batch workloads count inside `*BattleBatch>::step` (v0 symbol names; `BattleBatch::step` is `#[inline(never)]`) with `--threads 0`: callgrind toggles per thread, and a pattern ending in `*` also matches the closures nested in `step` and turns the count off inside them.
- The census counts through `h3_map::import_map`, a `GameState` and `battle_ground`: a change to
  them changes it; rerun `h3 ai census original-data/install/Maps --out
  crates/h3-sim/data/census-v1.toml` (`CENSUS_VERSION` when a number changes meaning); a changed
  file fails `encounter::tests::the_shipped_data_are_their_version` until `ENCOUNTERS_VERSION`
  is decided (a run's record names the version, not the files; E06 T9b).
- A batch scenario's sides play with no retreat facts (`Scenario::new`, E06 T9b): the system
  actor's retreat test needs a Tavern, so no seat escapes (ADR-0025 point 7).
- A batch entry is a fixed battle or the encounter distribution (`Scenario::encounters`): its
  `setup()` and `seats()` are `None`, each episode's come from `Scenario::episode` (stream
  `ENCOUNTER` of the episode's seed, never `SETUP`, which draws the entry).
- The encounter sampler (`h3_sim::encounter`) uses the engine's rules (ADV-MON-003, -004, -009,
  `derive_battle_hero`): a change to them changes the encounters (`encounter::tests`: 5 σ). The
  neutral kinds weigh 0 by default (the held-out sets; a run's `[env] kinds` draws them, T7);
  tests use `with_shares`. Their defender is the (fair) system actor (`Policy::System`): a
  `POLICY_VERSION` bump moves their battles (records name `system_policy`; design §12), and the
  trainer gives their episodes no league member (`evaluate.NEUTRAL_KINDS`). The fair actor reads
  the attacker's hero through its world: a change of `h3-battle`'s `world.rs` moves them too.
- Scenario texts are parsed and packs compiled in `h3-ffi` (`src/scenario.rs`), never in `h3-sim`: `arch.toml` gives `h3-sim` `h3-pack-battle` for tests only. Each `h3_env_create_scenario` compiles its packs (about 18 ms for `base`, `ab`, `sod` in release, ten times that in debug).

- The bots (`h3_sim::bots`) read the engine's preview (`h3_battle::preview`, BAT-DMG-011): a
  change to the strike stages (or any rule), or a `POLICY_VERSION` bump (the system actor is a
  bot of both tables since T7c), moves them and the bots' tables
  `python/records/bots-report-v1.json`, `bots-neutral-v1.json`: regenerate both
  (`python/records/README.md`; a test catches stale ruleset hashes and policy versions, not
  moved code; the battle lane's inbox says so). The held-out sets' seeds live in `evaluate.py`
  and `src/ai/eval.rs`, pinned by an `h3-cli` test.
- Reward v1 reads the war machines from the outcome's records (what the battle placed: a
  siege's Catapult in, a Ballista BAT-QUIRK-23 leaves out not), never `setup.war_machines`.
- A world (`BattleBatch::determinize`, C ABI v34, ADR-0025 point 12a) is a search agent's: its
  battle holds nothing its side may not know (`h3-battle`'s `world.rs`) and its setup none
  either (`BattleEnv::world`); a new hidden field or setup value changes both. The true env's
  fork and hash stay trusted tooling. Gap: AI-STUB-1. A world scores a decided battle by its
  batch's reward v1 (C ABI v35, E25 T1a), every other single env ±1: a comparison of their
  rewards compares two scales. `BattleBatch::true_world` (`h3_batch_true_world`, T1b) reads the
  whole state: a diagnostic's, reached only by `h3env.search --true-worlds`, never an agent's.
- The batch's `potential` (C ABI v35, E25 T2a; `reward::potential`) mirrors reward v1's
  accounting from the stacks' current counts: a change to reward v1 (what K counts, the war
  machines, the mana) changes `Balance::standing` too, or shaping no longer sums to reward v1
  (`reward::tests::the_potential_is_the_balance_so_far_and_reward_v1s_at_the_end`).
  `ppo.resume` refuses a run started before C ABI v36 whose mix had a system seat (`run.trainable`,
  E25 T14: its opponent was the all-seeing one); a new run trains against the fair one.
- Observation v22 appends the turn order after v21's layout (`layout.ORDER`, v21's length): a
  network reads it only with `[network] order` (else the prefix, as every network saved before
  v22); slices of the stack slots end at `ORDER` (`entity.py`, `inspect.py`), never at the end.
  The block places every turn, the automatic ones too (a war machine whose skill its hero
  lacks, a turret, the Catapult: no decision); in the tactics phase it tells round 1's order
  (the active stack is not at place 1). A probe that labels by decisions sees those as misses
  (E06-log T6g).
- Observation v23 appends the reach block after v22's layout (`layout.REACH`, v22's length; E25
  T38a, AI-Q19): a network reads it only with `[network] reach` (T38b; else v22's prefix, as
  every network saved before v23); slices of the turn order end at `REACH`, never at the end.
  **The block is read from the state, not the `Observation`** (`ReachBlock::of`, in
  `BattleEnv::encode_observation`): every input of a state-read feature must be one the viewer may
  know, through a viewer-safe engine query (`h3_battle::reach_seen_by`: the pits both a stack's
  controller and the viewer see; `computer::shoots`), never the controller's own view
  (`pathfinder::stops`, `computer::reach_map`) or anything `observe_as` hides. The test
  `a_viewers_worlds_encode_as_its_battle` (two worlds of a battle encode alike for their viewer)
  catches a leak; a reach with the controller's pits fails it. `observation::encode` takes the
  block (`ReachBlock::EMPTY` where no state is at hand: zeros).
- `h3env.BattleBatch`'s output arrays are read-only attributes (the engine holds their
  addresses): copy or write into them, never rebind; its head arrays must be N long.
- The agent's tactics bound (E25 T4a, `[network] tactics_rounds`) lives in Python: the binding
  counts a phase's turns after each `reset` and `step` (`tactics_round`, `tactics_turns`; no
  observation shows them) and `Policy.act` bounds the entry mask. Code that draws the network's
  entries itself bounds them too (`policy.bounded`; single envs count with
  `count_tactics_turns`, as the search's nodes), and a training sample keeps the mask drawn
  from, `Choice.entry_mask`, never `batch.entry_mask`.

**Python**
- A hex network's activations (E25 T7a, `hexnet`) grow with the minibatch's rows: at PPO's (a
  rollout's samples over `[ppo] minibatches` 8, about 3 000) `hexconv` 64 × 6 or `hexformer`
  64 × 4 need several GB each (the sandbox's 15 GB ran out with six students, T7b): a run of
  one on the user's 8 GB GPU sums each minibatch's gradient over chunks (`[ppo] accumulate`,
  E25 T28: 8, 512 rows, `hexconv` 96 × 6's 3 076 MB at T27) and keeps `minibatches`, which
  would change PPO's steps; the bench uses `minibatch` 512.
- **cuDNN's speed** (E25 T31, `E25-log.md` T31): a convolution's cost depends on its rows'
  shape, not smoothly (`hexconv` 96 × 6 on the GTX 1070: 814 rows cost more a row than 508);
  the update runs with cuDNN's autotuner (`[device] cudnn_autotune`), which caches each shape's
  kernels once a process, so a `hexconv` run keeps the shapes few (`[ppo] chunk_align = 32`,
  `accumulate = 4`). cuDNN's cache key holds the shapes and some flags (TF32), not the
  autotuner's: a timing with the autotuner after one without it at the same shapes reuses the
  heuristics' kernels and measures nothing (`speed.cudnn_mode` separates them). Time with
  `python -m h3env.train.speed` (its `--sweep` by rows), in one run per question: the card
  warms by about 4 % over minutes and the autotuner's pick varies by about 10 % between runs.
- **The GPU's memory** (E25 T28; the user, 2026-11-10: a run never fills more than 90 % of the
  card): every CUDA entry point caps PyTorch's caching allocator by `gpu.cap` (the trainer,
  `distill.bench_device`, `evaluate.load`); a new one does too (torch's call takes the card's
  index, which a plain `cuda` lacks: E25 T31). Uncapped on Windows, the
  driver's sysmem fallback puts a growing cache into shared system memory instead of failing an
  allocation: no error, the update ten times slower (`e25-structure-1` from 14.9 M samples on:
  100 s to 1 950 s, its rollouts unchanged). The trainer's update records hold
  `gpu_reserved_mb`, `gpu_peak_mb`, `gpu_card`; an out-of-memory error under the cap means the
  live tensors need more (`[ppo] accumulate`).
- The trainer (`h3env.train`, ADR-0026): its tests are in the lane command (`uv run --group
  train pytest`); a run is a TOML config (`python/configs/`, `--set`), its budget and cadences in
  samples; its files go into `python/runs/` (ignored). A piece of training state goes into
  `Trainer.state` and `restore` together, and into `test_a_stopped_run_resumes_to_its_budget`'s
  comparisons (checkpoint format 3, T4a; the promoted networks and the league's stay in their
  files, which a resume reads: a file the checkpoint names is deleted only after the next one); `resume` checks before `Run(…, resume=…)` cuts the metrics (a refused resume
  changes nothing). The benches' likewise (E25 T26a): a piece of a bench's state goes into
  `distill.go`'s `checkpoint` and its restore together, and into
  `test_a_stopped_bench_resumes_to_its_budget`'s comparisons (`BENCH_FORMAT`); a new `Bench`
  key that changes the training stays out of `distill.RESUMABLE`. `h3env.train.run` stays free of torch
  (the package loads its torch modules lazily); `tests/test_run.py` runs without torch
  (to block it: a `torch.py` raising `ModuleNotFoundError` first on `PYTHONPATH`; pytest 9). In a background shell `cd`
  may not hold: run `uv --directory python run …` (a plain `uv run` from the root takes the
  system Python). A run in the sandbox competes with a verify for the 4 cores: run one at a time.
- `h3env.search` imports torch (a search needs a network); `h3env` itself stays free of it.
- `python/` is a uv project (`uv sync`, `uv run pytest`, `uv run python -m h3env.bench`); its
  tests are a lane command, not a gate (the user, 2026-10-18), and need the release library
  (`cargo build --release -p h3-ffi`, else `$H3_LIBRARY`). A C ABI bump changes `h3env`'s
  `ABI_VERSION` and its layouts (`_ffi.py`) in the same change: the binding refuses any other
  version. Its action constants (Retreat, Surrender, the casts) are action encoding v13's.
- PyTorch 2.14 (CUDA 12.6 build) is the last prebuilt release for the user's GTX 1070: pinned in
  the opt-in group `train` (`uv sync --group train`), torch from `download.pytorch.org/whl/cu126`
  only. PyPI's torch 2.14 is not it (Linux: CUDA 13; Windows: CPU only). The user works with
  Anaconda (system Python older than 3.11): uv in a conda env, `UV_PYTHON` on its Python
  (`python/README.md`); runs on the user's machine are given as those commands.
- A network is made only by `policy.build` from a config (a saved file's: without `kind` an
  MLP); `Mlp`'s parameter names stay, so older files load. A new `[network]` key defaults to the
  network before it and is read with `config.get` (a saved file lacks it; E25 T24's `norm`,
  `feed_forward`; T25's `mask_input`, `order`, `attack_hex`), with a test that the defaults build
  and compute what the older code did. Every caller of `encode` and `values` hands the rows' entry
  mask, the one the logits are masked with there (`act`'s bounded one; E25 T25): a network that
  reads it refuses none; a melee entry's attack hex is `geometry.attack_hexes`, never a copy. Time
  a kind with `python -m h3env.train.network --time` (the sandbox's CPU is noisy: `--repeats
  30`), a bench's students side by side with `--bench`.
- **A bench's students share one torch stream** (`distill.go`): in order, so two students that
  differ by a key start from different weights. An A/B of a key on the bench sets `same_start`
  (E25 T38b: each student from the bench's seed; a key's modules are made after the others, so
  the arm starts with the control's weights). A student that reads the kill preview is the
  clone mode's only (its rows hold the batch's preview; the distillation bench refuses it).
- **A long run stops early** (the user, 2026-11-18, E25 T36: once its goal can evidently not
  be met): its config sets `[gate] futility` (at least 1: the run ends `futile` after so many
  gates in a row without a promotion) and `gate_every` at most a quarter of its `samples`, and
  the rule stated before it runs names the check. A resume past it: `--set gate.futility=0`.
- **A user's CPU run takes at most 16 threads** (the user, 2026-11-20, E25 T43): its commands
  name them (`h3 ai ceiling --threads 16`; the tool's default is every core).
- **`h3 ai ceiling`'s last game can look stuck** (E25 T43): progress is printed per finished
  game, so the slowest game ends the run alone on one thread with no line (the neutral set's
  heaviest at budget 4: about 4 minutes). A game whose rollouts stall (the fair actor's refused
  cast, the battle lane's inbox of 2026-11-21) takes hours: find its key in the games file
  (the plan's game missing), replay it alone on a copy, and stack-sample it (`gdb -p <pid>
  -batch -ex "thread apply all bt"` on a `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` build in
  its own `CARGO_TARGET_DIR`). Then `--leave-out kind:env:side` takes it out (E25 T44; the
  record names it, the run continues from its games file).
- **A recording replays on its engine only** (E25 T44, `h3 ai ceiling --commands`): the replay
  refuses a game that does not end as recorded; record and value on one build, and a later
  engine change (the identity) also breaks the pairing with T43's records.
- **A user's run over 2 hours must resume** (the user, 2026-11-05; no overnight runs): the
  trainer's `--resume`, the benches' since E25 T26a; a run that cannot resume is split into parts
  under 2 hours or not handed over.
- A user's run: they upload `record.json`, `metrics.jsonl`, `best.pt`; `evaluate.load` builds
  a network on the CPU. The upload takes at most 30 MB: a network file is 4 bytes a parameter
  (2 × 512 about 24 MB, 2 × 1 024 49.5 MB), so a larger network's scripts (`battles.py`, a
  gate, `inspect`) run on the user's machine and their output is uploaded (E25 T7d).
- The sandbox reaches PyTorch's index only while the environment's network access allows
  `*.pytorch.org` (**Custom**; **Trusted** ignores the Allowed domains). `uv --directory python
  sync --group train`: 3 to 25 minutes. A wheel that crawls (E25 T21: cuDNN at about 70 KB/s for
  an hour, its `.tmp*` folder under `~/.cache/uv` barely growing, while a fresh `curl` of the
  index ran at 20 MB/s) is a stalled connection: stop uv by its pid and sync again; the finished
  wheels are cached (the rerun took 9 s).

- **Procedures as skills:** for a speed or replay question use the skills `homm3-bench-regression`; measure right after the first build (`AGENTS.md`, "Measure before you polish").
