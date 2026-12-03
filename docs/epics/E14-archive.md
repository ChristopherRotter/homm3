# E14 — archive: closed increments 1 to 7, decisions 9 to 39

Moved out of `E14-original-map-generator.md` on 2026-11-24 at increment 1's checkpoint (RMG-Q2,
T1c3), verbatim, so that the epic file holds what is open and the decisions that apply to the
whole epic (decisions 1 to 8 stay there). Each task's full record is in `E14-log.md` (grep its
id).

On 2026-12-03, at E14's closure (decision 39), the rest moved here too, verbatim: increment 7's
tasks and tasks done, the increments' section (the cut, the exit criteria, the table) and decisions
9 to 39; the epic file keeps the goal, the first look, decisions 1 to 8, the agent decisions, the
closed increments' table and the risks.

## Increment 1 — the reading's map, the oracle, the survey (refined)

| Task | What | Out |
|---|---|---|
| T1a1 | The generator's frame: `random_map_generate`, 0x54BF00, 0x54C090, the constructor and its settings, `GenerateMap`'s phases in order, `WriteMap`'s outline; H3API's `H3RMG` records ported into `structs.toml` and checked against the code | `map.toml` entries; the survey's §1 (phases, records, files read) |
| T1a2 | Every function of the closure inside 0x530EE0–0x54D0F0 named at least `inferred` and placed in a phase; the 250 outside classified (mapped already, table and object helpers, I/O); every `rand` draw site and every float site listed per phase; any clock or iteration limit found (a wall-clock limit would break the oracle) | `map.toml`; the survey's §2 (per phase: reads, draws, floats, size) |
| T1b1 | The oracle (T1b cut by the user, 2026-11-23): the original generating under Wine with `time()` fixed (the capture harness, `clients/capture/`; a fake clock), the choices given (no Random); twice the same seed gives the same bytes, another seed other bytes; whether the memory-dependent draws vary; which archive's `rmg.txt` the game reads; `h3_map`'s reader reads each map; the corpus's spec (sizes, levels, players, teams, water, monsters, seeds) | `docs/lanes/rmg/ORACLE.md`; `clients/capture/h3rmg.py`; the corpus and its hashes (`clients/capture/rmg/`) |
| T1b2 | The phase oracle: every draw of a generation logged with its site and value (`xdd.dll`'s logged sites over survey §2.6's), and the generator's cells dumped after each of the 15 steps (an oracle for increments 3 to 5 before the file is complete); in the same sandbox as T1b1 (its staged set) | ORACLE.md; the harness's logs and dumps |
| T1c1 | The painters outside the range (T1c cut by the user into three, 2026-11-24): the terrain painter (steps 3, 6, 11) and the road and river painter (14, 15) read, their draws in order, checked against the phase oracle; read in thirds, two by worker sub-agents | the survey's §2.7; `map.toml` |
| T1c2 | The survey's §3 (the template format and both tables' differences, each phase's rules, the objects placed against the engine's and the writer's coverage); the quirk ledger `docs/rules/quirks-rmg.md`: every candidate of §1, §2 and ORACLE.md classified with the user, the memory-dependent ones among them | survey §3, the ledger |
| T1c3 | The ADR draft (the crate, the seam to `h3-map`, the `rand`, the floats under `kernel::num`, the pack data, the profiles, the generator's version); the cut of increments 2 to 6 with exit criteria; the checkpoint RMG-Q2 | ADR draft, this file |

**Exit criteria:** (1) every function of the generator's range in the map, at least `inferred`,
with its phase; (2) every draw and float site listed; (3) the oracle generates a map for a given
seed and choices, reproducibly, and the reader reads it; (4) the survey and the ADR draft
written; (5) increments 2 to 6 cut with exit criteria and confirmed at the checkpoint.

### Tasks done (increment 1)

- **T1a1** (2026-11-23): the frame read (`random_map_generate`, the parameters and the run's
  codes, the constructors and the seed, the files read, `rmg_generate_map`'s template draw,
  positions and 15 steps, `rmg_write_map`'s outline with the teams drawn at write time); 46 map
  entries, 12 records in `structs.toml`; the survey's §1.
- **T1a2** (2026-11-23; cut by the user into T1a2a to T1a2e, five worker sub-agents in one
  session): every function of the range placed (254 of its 255 function starts with an entry,
  237 read, the last a false start with a site entry); the steps named from their reading; the
  outside callees classified per part; every draw site entered and ordered (survey §2.6), the
  floats (x87, every conversion truncating) and the limits (no clock but the seed, one retry
  loop in step 10, two memory-dependent draws); the survey's §2.
- **T1b1** (2026-11-23; T1b cut into T1b1 and T1b2 by the user): the oracle (`xdd.dll`'s fixed
  date `H3TIME` for `time()`, `clients/capture/h3rmg.py`, a corpus of 21 cases); every map the
  same from fresh starts, in a second generation in one game and after another history (no
  memory-dependent variation under Wine); SoD's `rmg.txt` is the one read (21 of 21 templates
  predicted, AB's 13); the plain writer as read; `h3_map` reads all 21, 20 import and validate
  (one refused by TWN-SET-001, for T1c). `docs/lanes/rmg/ORACLE.md`.
- **T1b2** (2026-11-24): the phase oracle (`xdd.c` section 10, `H3RMG`: every draw of the
  generation logged with its site, the cells dumped after each step, the hooks on their own
  stack; `h3rmg.py --phases`, `phases`; `rmg/phases.txt`); 21 of 21 reproducible, no map changed
  by the hooks; a third of the stream is the terrain and road painters' draws outside the range
  (not in survey §2.6); 0x532A5B draws in step 2 in 18 of 21; `l1-4p-b`'s second map in one game
  differs by it, moved by the environment's size; cell bits the reset leaves to memory. ORACLE.md,
  "The phase oracle".
- **T1c1** (2026-11-24; T1c cut by the user into T1c1 to T1c3, T1c1 read in thirds: the runner
  one, two worker sub-agents one each): the painters outside the range read (survey §2.7): the
  terrain painter (the frame, the ten picture sets, adding cells to two row-major point sets, the
  pinched cells, the last pass's transition rule over the whole map) and the road and river
  painter (the stroke, the shape by the neighbours, the redraws); 148 map entries (139 new); their draws'
  rows for §2.6 (§2.7.5); checked against the phase oracle (`s1-2p`, `s2-2p`, `m1-4p`): every
  terrain, road and river cell's picture as the rules give. Nothing memory-dependent reaches a
  result (the cell words' fill is never read before a load); nothing ordered by address.
- **T1c2** (2026-11-24; no cut, the user: three worker sub-agents for survey §3's parts, the
  ledger with the user): survey §3: the template format and both tables (AB's a byte prefix of
  SoD's, three templates added), 136 rules by phase with provisional ids, the objects placed
  against `h3_map`'s reader and writer (a census of the corpus, seven writer gaps to the adventure
  and town lanes); the ledger `docs/rules/quirks-rmg.md`, RMG-QUIRK-1 to -23 (the memory-dependent
  draws modelled on the oracle, two flags; the faults fixed; 14 map-content flags and one
  cosmetic flag; 8XM8's ids a data quirk with a flag, the neutral main town as the original); TWN-SET-001's refusal explained.
- **T1c3** (2026-11-24): the ADR draft (`docs/lanes/rmg/adr-drafts/h3-rmg-generator.md`: the
  crates, the seam through `h3_map::writer` with its seven gaps closed, `CrtRand` in the kernel,
  the floats as binary64 and integer square roots, the pack data, the 18 flags in the game's
  profiles, the versions, the trace); increments 2 to 7 cut in the run's order with exit criteria,
  increment 2's tasks refined; the checkpoint RMG-Q2 (the user: the writer's gaps closed, the
  picture names harvested, the game's profiles, six increments). Increment 1 closed.

## Increment 2 — templates, the stream, the start (closed 2026-11-25)

Moved out of `E14-original-map-generator.md` on 2026-11-25 at increment 2's checkpoint (decision
10), verbatim: its row of the increments' table (which stays there, marked closed), the exit
criteria every increment shares (they stay there too), its task table and its tasks done.

| Inc | Scope | Rules (survey §3.2) | Ledger | Not read, read first | Its own exit |
|---|---|---|---|---|---|
| 2 | **Templates, the stream, the start:** the crates, `CrtRand`, the three tables harvested, the rmg part, the settings, the template's choice, the positions | SET-001 to -009, TPL-001 to -008 (17) | -6; -11 (the tables' half); -22 | none | the 21 cases' kept and drawn templates (`kept.txt`'s names) and the draws before step 1 equal; the harvested tables equal the text tables (with the original data) |

**Every increment's exit criteria**, beside the Definition of Done: (a) its rules in the catalog,
implemented, each with a test; (b) on the 21 corpus cases in `faithful`, the port's draws and its
cells after each of its steps equal the phase oracle's (`clients/capture/rmg/phases.txt`'s
digests in CI, the whole logs and dumps beside the oracle; a divergence named by step and draw);
(c) its ledger entries confirmed by (b) or re-read, each flag's `strict-fixed` behaviour tested,
its `exploit-fix` cases typed errors; (d) a property test: arbitrary settings, seeds and the packs'
tables run its steps without a panic; (e) its "not read" items (survey §3.2.15) read first, into
the survey; (f) the checkpoint with the user.

**Increment 2's tasks** (refined with the cut):

| Task | What | Out |
|---|---|---|
| T2a | `shared/`: `h3-rmg` and `h3-pack-rmg` created (`Cargo.toml`, `arch.toml`, `lanes.toml`), `h3_kernel::rng::CrtRand` with test vectors, the context in `docs/03-domain.md`, the catalog context `RMG`, the ADR numbered | the crates, the kernel's generator, the ADR in `docs/adr/` |
| T2b | `cross-lane` (`h3-harvest`): `rmg.txt`, `objects.txt` and `rand_trn.txt` into `packs/ab/rmg.toml` and `packs/sod/rmg.toml`; `h3-pack-rmg`'s parser; the rmg part's compiler and hash; 8XM8's gated override and its flag; `packs/README.md` | the packs' `rmg.toml`, the rmg part |
| T2c | The settings and their checks (RMG-SET-001 to -009, RMG-QUIRK-6), `resolve_random`, the templates kept and drawn and the positions (RMG-TPL-001 to -008, RMG-QUIRK-11's flag), `Trace`; checked on the 21 cases | `h3-rmg`'s start, the increment's exit |

### Tasks done (increment 2)

- **T2a** (2026-11-24, `shared/e14-t2a`, `cross-lane`): `h3-rmg` and `h3-pack-rmg` created empty
  (`h3-game → h3-rmg` forbidden), `h3_kernel::rng::CrtRand` (KER-RNG-004, the code reading's
  vectors), the context *map generation*, the catalog context `RMG`, ADR-0029 numbered.
- **T2b** (2026-11-25, `shared/e14-t2b`, `cross-lane`; no cut, a worker for the re-hash): the rmg
  part (`h3_rmg::RmgRuleset`, `RMG_RULESET_HASH_VERSION` 1), `h3-pack-rmg`'s parser and
  `packs/synthetic/rmg.toml`, the three tables harvested into `packs/ab/rmg.toml` and
  `packs/sod/rmg.toml` (`h3-harvest`'s `rmg`), `quirk.content.rmg_8xm8_zone_ids` (registry 51, the
  profiles) with 8XM8's six gated overrides (RMG-QUIRK-22), `packs/README.md`'s format, the
  `original_data` check (the harvested tables equal the text tables).
- **T2c** (2026-11-25, `shared/e14-t2c`, `cross-lane`; whole, decision 9): the settings and
  `resolve_random`, the templates kept and drawn, the positions, `generate`'s frame (`Trace`,
  `GenerateError`, `RMG_GENERATOR_VERSION` 1; the steps RMG-STUB-1), the executable's constants
  harvested (`[generator]`, `RMG_RULESET_HASH_VERSION` 2), `quirk.rmg.roe_monster_town_byte` (52) and
  `quirk.rmg.unowned_start_seventh` (53, RMG-QUIRK-24), the registry at 128 flags
  (`RULESET_HASH_VERSION` 54), the catalog's first 17 rules; the 21 cases' templates and draws
  before step 1 the original's.
- **The checkpoint** (2026-11-25, decision 10): the exit criteria (a) to (e) held (the record:
  `E14-log.md`, "Increment 2's checkpoint"); RMG-QUIRK-11 and -24 confirmed by two readings, not
  yet by the oracle; increment 3 cut into T3a to T3e. Increment 2 closed.

## Increment 3 — zones and terrain (closed 2026-11-27)

Moved out of `E14-original-map-generator.md` on 2026-11-27 at increment 3's checkpoint (decision
11), verbatim: its row of the increments' table (which stays there, marked closed), its task table
and its tasks done.

| Inc | Scope | Rules (survey §3.2) | Ledger | Not read, read first | Its own exit |
|---|---|---|---|---|---|
| 3 | **Zones and terrain:** steps 1 to 3, the terrain painter (§2.7.1 to §2.7.3) | ZON-001 to -014, TER-001 to -003, TER-005 to -018 (31) | -1 (the measurement, the model); -3 (its steps' cases); -12; -14; -21 (the painter's) | ZON-009's triangulation, ZON-012's clip corners, ZON-013's fill tail, ZON-014's water test; whether a divide by zero reaches code 1 | first the harness records each step's draw count and digest and RMG-QUIRK-1's bytes (`phases.txt` again); the control word read; the cells after steps 1 to 3 (the terrain layer) equal |

**Increment 3's tasks** (refined at increment 2's checkpoint, decision 10; in this order, each
about one session, the oracle's set staged from the PC for each):

| Task | What | Out |
|---|---|---|
| T3a (done) | The phase oracle again (`clients/capture/`, Wine): per step its draw count and its log's digest in `phases.txt` (a port of steps 1 to k compares its draws without the later ones); RMG-QUIRK-1's bytes, the temporary zone's and each water zone's unwritten fields (+0x40 to +0x49, +0x84, +0x94, +0xC to +0x18, its zone generator's +8) as `rmg_zone_generator_init` 0x5329E0 finds them, per case, and what moves them (T1c2's `m2-4p`: repeated corpus runs, the environment's size); the x87 control word at the generator's start (ADR-0029 point 4); corpus cases drawing 2SM2i(2) with three players and 2SM0k (their seeds found by the port's draw) for RMG-QUIRK-24 | `phases.txt`'s new format (ORACLE.md), the measurement (ORACLE.md, the ledger's -1), the corpus with its new cases (`kept.txt`, the T2c corpus test) |
| T3b (done) | Exit (e), the items not read, into survey §2.2 and §3.2.4: the triangulation's insertion and finish (`triangulation_insert` 0x5FD790, `triangulation_finish` 0x5FDB40: whether Delaunay, what +0x1C and +0x20 hold), the fill's tail 0x53D640, the water zones' distance test and `rmg_zone_graph_distances`' order, the corner cases of `rmg_zone_borders_draw` and `rmg_segment_clip`, whether a division by zero reaches code 1 (RMG-QUIRK-3) | the survey, ZON-009 and -012 to -014 rewritten, `map.toml` |
| T3c (done) | Step 1 (RMG-ZON-001 to -008): the zone generators, the layout tables (`rmg_layout_cos`, `_sin`, the terrain towns), the generator's cell record (the dump's 12 words), the comparison seam (ADR-0029 point 8: the port's cells in dump format 1 and its draws as the log's lines, their digests against `phases.txt` per step in CI); RMG-QUIRK-12, -3's step 1 case (an empty candidate list) a typed error; the increment's four flags registered in one re-hash (`quirk.rmg.zone_memory_model`, `terrain_towns_count`, `partition_units`, `cosmetic`; decision 10, `cross-lane`) | the cells after step 1 and the draws to it equal on the corpus |
| T3d (done) | Step 2 (RMG-ZON-009 to -014): the triangulation, the borders, the fill, the water zones and their connections; RMG-QUIRK-1's oracle model from T3a's measurement (its form decided at the increment's checkpoint, ADR-0029 point 6), -14, -3's step 2 cases; T3b's corner cases (the ledger's open table: the edge walk's chords checked against the oracle's step 2 cells) | the cells after step 2 and the draws to it equal |
| T3e (done) | Step 3 and the terrain painter (RMG-TER-001 to -003, -005 to -018; survey §2.7.1 to §2.7.3): the boxes and centroids, the islands' coasts, the painter's sets, pinches and transitions; RMG-QUIRK-21's painters' half | the cells after step 3 and the draws to it equal; the increment's exit (a) to (e) |

### Tasks done (increment 3)

- T3a (2026-11-25): the phase oracle's memory record (the x87 control word 0x027F, step 2's zone
  bytes at `rmg_zone_generator_init`), `phases.txt`'s per-phase draws and digests, `zones.txt`,
  the oracle's game environment fixed (`H3_FIXED_ENV`), the corpus at 24 (RMG-QUIRK-24's three
  cases, confirmed), what moves RMG-QUIRK-1's bytes (one agent); log `## T3a`.
- T3b (2026-11-26): step 2's items not read, read (code reading only): the triangulation is
  Lischinski's incremental Delaunay one in integers, +0x1C/+0x20 the left triangle's circumcentre;
  the borders' walk and edge walk, the clip (a side's line), the fill (4-connected), the water
  connections and their distance test; code 1 is only the file's open failure (RMG-QUIRK-3 corrected);
  five corner cases into the ledger's open table; log `## T3b`.
- T3c (2026-11-26, whole at the user's choice): step 1 ported (RMG-ZON-001 to -008, `layout.rs`),
  the generator's map (`Cells`, RMG-SET-010) and the comparison seam (dump format 1, the draws'
  digests against `phases.txt` per phase in CI); the oracle's zone generators after each step
  (`layout.txt`, the user's addition): 388 of 388 the port's on the corpus; the layout tables
  harvested (`RMG_RULESET_HASH_VERSION` 3); the four flags at 56 to 59 (one agent; `faithful`'s
  core hash re-pinned, `cross-lane`); RMG-QUIRK-12 confirmed, -3's step 1 cases typed; log
  `## T3c`.
- T3d (2026-11-26, whole at the user's choice): step 2 ported (RMG-ZON-009 to -014,
  `triangulation.rs`, `partition.rs`): the step's draws and cells equal the oracle's on 24 of 24
  with `zones.txt`'s bytes (22 with the provisional model's own), the water zones `water.txt`'s
  (the oracle's new record, 44 in 4 cases); RMG-QUIRK-1's provisional form, -14 confirmed, -3's and
  -4's step 2 cases typed; T3b's five corner cases counted on the corpus (the ledger's open
  table); log `## T3d`.
- T3e (2026-11-26, whole at the user's choice; the harvest `cross-lane`): step 3 and the game's
  terrain painter ported (RMG-TER-001 to -003, -005 to -018, `painter.rs`, `terrain.rs`), the
  picture sets harvested (`RMG_RULESET_HASH_VERSION` 4), `rmg_island_fill` read: the step's draws
  and cells equal the oracle's on 24 of 24 at the first run; RMG-QUIRK-21's painter's half on its
  flag, -3's and -4's step 3 cases typed; increment 3's exit (a) to (e) met; log `## T3e`.

## Increment 4 — towns and connections (closed 2026-11-30)

Moved out of `E14-original-map-generator.md` on 2026-11-30 at increment 4's checkpoint (decision
19), verbatim: its row of the increments' table (which stays there, marked closed), its task table
and its tasks done.

| Inc | Scope | Rules (survey §3.2) | Ledger | Not read, read first | Its own exit |
|---|---|---|---|---|---|
| 4 | **Towns and connections:** steps 4 to 7 (the guards' creation, the gates, monoliths, shipyards and Border Guards) | TWN-001 to -005, OBJ-009 to -011, CON-001 to -021, OBS-001, -002 (31) | -1 (the form, decision 11); -3, -4, -5 (their cases); -7; -8; -9; -10; -11 (the guards' half); -13; -19; -23 (the towns' half); -25 (the fix); -26 (decision 12); the ledger's two open items (6LM10's self-connection, Ownership 0 starts) | OBJ-011's `rmg_map_can_place` branches (tents on water), CON-008's heightmap quadrants, CON-017's one-way monolith pairing, OBJ-008's null prototype, OBJ-009's masks | the cells after steps 4 to 7 equal |

**Increment 4's tasks** (refined at increment 3's checkpoint, decision 11; in this order, each
about one session, the oracle's set staged from the PC for each):

| Task | What | Out |
|---|---|---|
| T4a (done) | Exit (e), the items not read, into the survey (code reading only): `rmg_map_can_place`'s outline, ring and water branches (OBJ-011; tents on water), the islets' heightmap quadrants (CON-008), the one-way monoliths' pairing (CON-017), the null prototype (OBJ-008), the objects' masks (OBJ-009) | the survey, the rules rewritten, `map.toml` |
| T4b (done) | Steps 4 and 5, the towns (RMG-TWN-001 to -005), with the object placing they need (RMG-OBJ-009 to -011: `rmg_map_place_object`, `rmg_map_can_place`, the town prototypes); RMG-QUIRK-13, -23's towns' half, the open table's Ownership 0 starts; RMG-QUIRK-25's fix designed and its flag registered (`cross-lane`, a re-hash) | the cells after steps 4 and 5 and the draws to them equal |
| T4c (done) | Step 6's obstacle plan (RMG-CON-001 to -012): the lanes, the jagged segments and branches, the walls, the cells of no zone, the islets (the terrain painter's flush: its water and rock branches against the oracle), the joining, the cost flood, the carving, the shores sealed; RMG-QUIRK-5 | its draws equal the oracle log's prefix of step 6 (an oracle run; step 6 has one dump, its cells checked with T4d's) |
| T4d1 (done) | Step 6's connections but the Border Guards (RMG-CON-013 to -018, -020, -021): by land, by shipyard, by gates, by monoliths, the guards' values and monsters; RMG-QUIRK-9, -10, -11's guards' half, -19, -26 (their flags at T4d2, decision 16); the open table's 6LM10 self-connection (decision 15) | the cells after step 6 and the draws to it equal |
| T4d2 (done) | The Border Guards (RMG-CON-019): `rmg_border_guard_place` and its ring, the monoliths' guard, the carve's pending guard; RMG-QUIRK-7, -27 (decision 17: the colour never initialised), -8 retired (decision 18); the six flags registered and the guard tables harvested (decisions 16 to 18, `cross-lane`) | the flagged connections as the oracle's (`m1-2p-ready`); the flags' off halves and the placed guard (RMG-QUIRK-27 off) tested |
| T4e (done) | Step 7, the junction zones (RMG-OBS-001, -002); RMG-QUIRK-1's form (decision 11); the increment's exit (a) to (e) | the cells after step 7 and the draws to it equal |

### Tasks done (increment 4)

- Increment 3's checkpoint (2026-11-27, decision 11): increment 3 closed, increment 4 cut into T4a
  to T4e; log `## Increment 3's checkpoint`.
- T4a (2026-11-27): the items not read, read (the masks, the placing tests, the islets' height map,
  the monoliths' pairing, the null prototype); log `## T4a`.
- T4b (2026-11-27, whole, decision 12): steps 4 and 5, the towns, with the objects' data and
  model; RMG-QUIRK-13's and -25's flags; the corpus to step 5 equal, 24 of 24; log `## T4b`.
- T4c (2026-11-27, whole, decision 13): step 6's obstacle plan (RMG-CON-001 to -012), the
  painter's flush; RMG-QUIRK-5 narrowed (RMG-Q3, decision 14); the plan's draws equal, 24 of 24
  (`rmg/plan.txt`), the cells after it too; log `## T4c`.
- T4d1 (2026-11-28, decision 15): step 6's connections but the Border Guards (RMG-CON-013 to
  -018, -020, -021); the corpus's 25th case (`m1-2p-ready`, Ready or Not); step 6's draws and
  cells equal, 25 of 25; log `## T4d1`.
- T4d2 (2026-11-30, decisions 17, 18): step 6's Border Guards (RMG-CON-019); the Keymaster
  colour never initialised (RMG-QUIRK-27: no Border Guard nor tent in `faithful`); RMG-QUIRK-8
  retired; six flags (62 to 67) and the guard tables harvested (`cross-lane`); step 6 still equal,
  25 of 25; log `## T4d2`.
- T4e (2026-11-30): step 7, the junction zones (RMG-OBS-001, -002, `junctions.rs`): equal to the
  phase oracle on the 7 corpus cases with a junction zone at the first run, 25 of 25 to step 7;
  step 7's faults typed (RMG-QUIRK-3, -4), a colour-town zone's position past 7 refused (RMG-QUIRK-4);
  RMG-QUIRK-1's model through step 7 (23 of 25); the increment's exit (a) to (e) met; log `## T4e`.

## Increment 5 — mines and treasures (closed 2026-12-01)

Moved out of `E14-original-map-generator.md` on 2026-12-01 at increment 5's checkpoint (decision
24), verbatim: its row of the increments' table (which stays there, marked closed), its task table
and its tasks done.

| Inc | Scope | Rules (survey §3.2) | Ledger | Not read, read first | Its own exit |
|---|---|---|---|---|---|
| 5 (closed) | **Mines and treasures:** steps 8 to 10, the object generators | OBJ-001 to -008, MIN-001 to -006, CON-022, TRS-001 to -012 (27) | -3 (the density filter); -15; -18; -20 | the pile ring (§2.4) | the cells after steps 8 to 10 equal; the generators' constants in `packs/sod/rmg.toml` |

**Increment 5's tasks** (refined at increment 4's checkpoint, decision 19; in this order, each
about one session, the oracle's set staged from the PC for each):

| Task | What | Out |
|---|---|---|
| T5a (done) | Exit (e), the item not read, into the survey (code reading only): the pile ring (`rmg_pile_outline_trace` 0x535EE0, `rmg_pile_bounds_compute` 0x535DF0; §2.4) | the survey, TRS-003 to -008 rewritten where it moves them, `map.toml` |
| T5b (done) | Steps 8 and 9, the mines (RMG-MIN-001 to -006, RMG-CON-022: the towns counted, step 9's joining again with the carves' pending Border Guards); the ledger's deferred cost-1 cell carved again (decision 19) | the cells after steps 8 and 9 and the draws to them equal |
| T5c (done) | The object generators (RMG-OBJ-001 to -008): their 29 groups and constants harvested into `packs/sod/rmg.toml` (likely `cross-lane`, as T4d2's harvest), the creature rewards, the values by zone, creating (Pandora's Box, the prison's hero, the scroll's spell); RMG-QUIRK-18 | the generators' constants in `packs/sod/rmg.toml`; their values and creations unit-tested |
| T5d (done) | Step 10's piles (RMG-TRS-001 to -008, -012): the bands, the pile's target and fill, `rmg_object_choose`, the guard, the placing and the commit; RMG-QUIRK-3's density filter, -15, -20 | the cells after step 10 and the draws to it equal on the cases without a hook's object |
| T5e (done) | Step 10's hooks (RMG-TRS-009 to -011): the Keymaster's Tents (none in `faithful`, RMG-QUIRK-27), the seer huts and quest artifacts, the near zones; RMG-QUIRK-15's, -29's and -30's flags and increment 5's one re-hash (decisions 21, 22); RMG-QUIRK-1's form (decision 19); the increment's exit (a) to (e) | the cells after step 10 and the draws to it equal on the corpus |

### Tasks done (increment 5)

- Increment 4's checkpoint (2026-11-30, decision 19): increment 4 closed, increment 5 cut into T5a
  to T5e; RMG-QUIRK-1's form until step 10; the ledger's eight open items classified or deferred;
  log `## Increment 4's checkpoint`.
- T5a (2026-12-01): the pile ring read (`rmg_pile_outline_trace`, `rmg_pile_bounds_compute`, their
  users; `rmg_map_outline_clear` refuses nothing the ring needs) into survey §2.4, TRS-003, -006,
  -007 rewritten; three quirk candidates; log `## T5a`.
- T5b (2026-12-01): steps 8 and 9 (RMG-MIN-001 to -006, RMG-CON-022; `mines.rs`, the towns'
  count, step 9's joining again): draws and cells equal the phase oracle on 25 of 25 to step 9;
  the cost-1 cell measured; two quirk candidates; log `## T5b`.
- T5c (2026-12-01): the object generators (RMG-OBJ-001 to -008; `h3-rmg`'s `generators.rs`):
  126 generators and their constants harvested from the executable into SoD's `[generator]`
  (`h3_formats::exe::rmg_generators`), values and creations unit-tested; RMG-QUIRK-18 and -28's
  flags (68, 69), `RMG_RULESET_HASH_VERSION` 7, `faithful`'s core hash `0x7cb49b851afd2cea`
  (131 replays re-recorded); decision 20; log `## T5c`.
- T5d (2026-12-01): step 10's piles (RMG-TRS-001 to -008, -012; `choose.rs`, `pile.rs`,
  `treasures.rs`, the band loop after step 9): draws and cells equal the phase oracle on the 6
  corpus cases without a hook, the 19 others' draws up to their first seer hut (`HOOKED`);
  RMG-QUIRK-28 confirmed; RMG-STUB-4 step 10's hooks; the candidates measured and classified
  (decision 22); log `## T5d`.
- T5e (2026-12-01): step 10's placed hooks (RMG-TRS-009 to -011: the seer huts and quest
  artifacts, the near zones, the Keymaster's Tents in `strict-fixed`): **25 of 25 to step 10**,
  draws and cells; RMG-STUB-4 closed; RMG-QUIRK-15's, -29's and -30's flags (70 to 72), the one
  re-hash (`faithful`'s core hash `0xcc3e7f05f5f9ac47`, 131 replays); RMG-QUIRK-1 measured to
  step 10; decision 23; log `## T5e`.


## Increment 6 — rock, shores, obstacles, roads, rivers (closed 2026-12-02)

Moved out of `E14-original-map-generator.md` on 2026-12-02 at increment 6's checkpoint (decision
32), verbatim: its row of the increments' table (which stays there, marked closed), its task table
and its tasks done.

| Inc | Scope | Rules (survey §3.2) | Ledger | Not read, read first | Its own exit |
|---|---|---|---|---|---|
| 6 (closed) | **Rock, shores, obstacles, roads, rivers:** steps 11 to 15, the road and river painter (§2.7.4), the teams' draw | TER-004, OBS-003 to -007, RDR-001 to -014, WRT-004 (21) | -2; -17; -21 (the roads' and rivers') | OBS-006's depth grid, RDR-010's river strokes | the cells after steps 11 to 15 and the whole stream (`draws=`, `log=`) equal |

**Increment 6's tasks** (refined 2026-12-01, decision 25; in this order, each
about one session, the oracle's set staged from the PC for each):

| Task | What | Out |
|---|---|---|
| T6a (done) | Exit (e), the items not read, into the survey (code reading only): `rmg_prototype_depth_grid` 0x532E40's values (OBS-006; §2.4), the river walks' calls into the road and river painter (RDR-010; §2.7.4); the deferred candidate (decision 19: water of no zone beside a wall losing bit 27, whether steps 11 to 13 read it there); the wog lane's inbox check (the Subterranean Gate between terrains: which land's gate prototype each end takes, against ERA 2.150's fix) | the survey, OBS-006 and RDR-010 rewritten where it moves them, `map.toml`; candidates for the user |
| T6b (done) | Steps 11 to 13 (RMG-TER-004, RMG-OBS-003 to -007): the rock underground through the terrain painter's level view, the shores' bit 21, the obstacles (the fill stack, the 45 types over `rand_trn.txt`'s rows, the score with the depth grid, the weight draw, the final freeing) | the cells after steps 11 to 13 and the draws to them equal on the corpus |
| T6c (done) | The road and river painter (RMG-RDR-010 to -014: the strokes, the visit, the picture and shape, the sets) and step 14, the roads (RMG-RDR-001 to -004: the type draw, the cost flood with the teleports, the trace, the re-floods); RMG-QUIRK-17's and -21's third item as read (`faithful`) | the cells after step 14 and the draws to it equal on the corpus |
| T6d1 (done) | Step 15, the rivers (RMG-RDR-005 to -009: sources, ends and delta sites, the two courses per Water Wheel, the delta placed), RMG-QUIRK-2's past-the-end byte (the oracle model) and -21's fourth item; the river-marks candidate measured with the dry flood (decision 28), then classified (decision 29) | the cells after step 15 and the draws to it equal on the corpus (25 of 25 with the measured zone bytes) |
| T6d2 (done) | The teams' draw (RMG-WRT-004, the `write` phase's draws); RMG-QUIRK-2's, -17's (widened, decision 28) and -31's flags (decision 27) and increment 6's one re-hash; the increment's exit (a) to (e) (decision 29) | the whole stream (`draws=`, `log=`) equal on the corpus (25 of 25 with the measured zone bytes, the model's own on 23, RMG-QUIRK-1) |

### Tasks done (increment 6)

- Increment 5's checkpoint (2026-12-01, decision 24): increment 5 closed; RMG-QUIRK-1's form final;
  increment 6 to be refined with the user; log `## Increment 5's checkpoint`.
- Increment 6's refinement (2026-12-01, decision 25): cut into T6a to T6d; the flags at T6d;
  E18's audit rows in passing, the rest at increment 7; log `## Increment 6's refinement`.
- T6a (2026-12-01): the depth grid, the obstacle score whole and the river strokes read into survey
  §2.4, §2.5, §2.7.4 (three corrections: the Overlap column never read, a dry flood painting from
  a refused end, a lower course never ending on an earlier river); the bit-27 sea ring read by
  step 13; the gates as SoD; candidates classified (decision 26); log `## T6a`.
- T6b (2026-12-01): steps 11 to 13 (`rock.rs`, `obstacles.rs`; RMG-TER-004, RMG-OBS-003 to -007):
  **draws and cells equal the phase oracle on 25 of 25 to step 13**, each at its first run;
  RMG-QUIRK-21's sixth item both ways; the bit-27 sea ring measured, RMG-QUIRK-31 (decision 27);
  log `## T6b`.
- T6c (2026-12-02): the road and river painter (`strokes.rs`; RMG-RDR-010 to -014) and step 14, the
  roads (`roads.rs`; RMG-RDR-001 to -004): **draws and cells equal the phase oracle on 25 of 25 to
  step 14**, at the first run; every road and river picture of the oracle's dumps as the shape rule
  gives (10 476 and 2 080 cells); RMG-QUIRK-21's third item both ways, RMG-QUIRK-17 as read and
  widened (decision 28); log `## T6c`.
- The corpus tests' time (2026-12-02, T6c's inbox, before T6d): `Trace::stop_after` and
  `GenerateError::Stopped`; each corpus test stops after the last step it checks, the own-bytes
  test runs only the 9 cases whose measured bytes differ, the templates' checks join the phase
  oracle's test, split into its land and islands cases; no draw or cell changes; `h3-pack-rmg`'s
  debug tests 242.6 s to 129.6 s on two threads; log `## The corpus tests' time`.
- T6d1 (2026-12-02): step 15, the rivers (`rivers.rs`; RMG-RDR-005 to -009): **draws and cells equal
  the phase oracle on 25 of 25 to step 15** at the first run (15 cases draw in it, 53 to 224 410);
  RMG-QUIRK-2's cell past the array logged by the harness and kept as the model's data (`PAST`);
  RMG-QUIRK-21's fourth and seventh items both ways; the dry flood and the river marks measured
  and classified (decision 30); log `## T6d1`.
- T6d2 (2026-12-02): the teams' draw (`teams.rs`; RMG-WRT-004: the header's colours from the start
  zones with towns, the teams clamped, a draw per flagged colour): **the whole stream, `draws=` and
  `log=`, equal the phase oracle on 25 of 25** (6 cases draw in the write phase, 4 to 8 draws; the
  harness's log rebuilt with CR LF), the model's own bytes on 23; a colour in both groups is
  RMG-QUIRK-3's (`GenerateError::Teams`); RMG-QUIRK-2's, -17's and -31's flags at positions 74 to
  76 with both sides tested, increment 6's one re-hash (`faithful` `0x4d623c166cba313d` to
  `0x9a8d4332e8ea5ca9`, 136 replays' hash lines); decision 31; log `## T6d2`.

## Increment 7 — the file and the game (closed 2026-12-03)

Moved out of `E14-original-map-generator.md` on 2026-12-03 at E14's closure (decision 39), verbatim:
its row of the increments' table, its task table, E18's counts-audit rows and its tasks done.

| Inc | Scope | Rules (survey §3.2) | Ledger | Not read, read first | Its own exit |
|---|---|---|---|---|---|
| 7 (closed) | **The file and the game:** the writer (`h3_map::generated`), the census, `strict-fixed`, a game on a generated map | WRT-001 to -003, WRT-005 to -010 (9) | -16; -21 (the description); -23 (the player block) | WRT-007's settings +0xC types | the uncompressed `.h3m` equal on 21 of 21 (`kept.txt`) through `h3_map::writer` (survey §3.3.3's seven gaps closed), the game from the bytes read and imported; a census over more seeds and choices (RoE and AB formats among them); `strict-fixed` over the census without a failure; a game set up on a generated map (CLI, `GameSetup`); the benchmark; the client's and server's inboxes; the closure |

**Increment 7's tasks** (refined at increment 6's checkpoint, decision 32; in this order, each
about one session; the oracle's set staged from the PC where a task runs or compares with it):

| Task | What | Out |
|---|---|---|
| T7a (done) | Exit (e) and the writer read first (code reading, docs only): WRT-007's object settings +0xC (which types are written first), the file's last fields not read; `rmg_write_map` and its bodies compared field by field with `h3_map::writer`: the final gap list (survey §3.3.3's seven, the obstacles and deltas anchored off the map, anything new); RMG-QUIRK-16, -21's description and -23's player block re-read; E18's counts-audit rows (CT-86 to CT-98) placed | the survey (§2.5, §3.3.3), WRT-001 to -010 rewritten where it moves them, `map.toml`; candidates for the user |
| T7b (done) | The writer's gaps closed in `h3_map::writer` and the town lane's `writer/town.rs` (`cross-lane`, decision 32): one object list in the caller's order, identifiers as given, the template table as given, a Seer's Hut's reward, the banned artifacts as a set, the AB and RoE layouts, the main town's type byte and owner, and T7a's additions (survey §3.3.3's final list: 8 the decorations past the edges in the list, 9 an unused colour's allowed towns); the adventure and town lanes' inbox notes closed | the writer's tests; nothing generated yet |
| T7c1 (done) | The `shared/` edge `h3-map → h3-rmg` and the paths (#1335); `h3_map::generated::to_writer`: the header (RMG-WRT-001 to -003, -010; the colours' allowed and main towns, past position 7 refused, decision 33) and the cells (RMG-WRT-005), with the towns and prisons it names; the description's texts and the decoration flag +0xC harvested (decision 34) | the header and cells equal on 25 of 25 (`kept.txt`'s `head=`) |
| T7c2 (done) | The objects (RMG-WRT-006 to -009): the template table as given (the first prototypes of 71 and 124, then those in use by settings group), the order (decorations first), every body with its identifier (survey §2.5 "The file" 3, §3.3.3's table) | the uncompressed `.h3m` equal on 25 of 25 (`kept.txt`'s `bytes`, `h3m`); RMG-STUB-1 closed |
| T7c3 (done) | The fixed sides: RMG-QUIRK-16 (`quirk.rmg.witch_hut_mask`: a registry position, the re-hash, the replays), RMG-QUIRK-21's description (`quirk.rmg.cosmetic` off: the chosen town's name, the humans counted) | both sides tested |
| T7d1 (done) | A game on each of the 25: the bytes read and imported (`h3_map::read`, the import), the game built; RMG-QUIRK-23 (the neutral main town, decision 35) | the 25 games set up, tested |
| T7d2 (done) | The CLI's command: a map generated with its provenance printed (ADR-0029 point 7) and its `.h3m` written, a game on it through `h3 adventure run` (decision 35) | the command; a test of it |
| T7e (done) | The census: RoE and AB oracle cases (the format's layouts against the original's files; an RoE map with a Conflux, which the original writes and the writer's RoE layout refuses: a candidate for the user, survey §3.3.3's T7c2 note), port-only runs over more seeds and choices in both profiles without a failure (`strict-fixed` among them), E18's counts-audit rows as T7a placed them (below), the benchmark (the generation's workload, `homm3-bench-regression`) | the census's cases in `kept.txt`, its runs' record, the bench workload |
| T7f (done) | The closure: the client lane's (the shell's Begin, CLT-STUB-12) and the server lane's (a game offered on a random map) inboxes, README and BACKLOG, increment 7's checkpoint and E14's | E14 done with the user |

**E18's counts-audit rows** (`docs/rules/surveys/E18-extensions.md` §2 "rmg"; placed at T7a; O1:
the port keeps SoD's tables, keyed by content key, and refuses content it has no row for). **T7e:**
CT-86, CT-87, CT-91, CT-92 and CT-96 (the part's compile refuses a ruleset of more factions,
terrains or classes than SoD's rows, a test each; no resizing), CT-88 and CT-89 (the guards'
factions and creatures: unreachable once refused at the compile, the creatures keyed by content key
as `CREATURE_KEYS` already are, a monster prototype past them refused), CT-90 (a faction through
the pack's number), CT-95 (zones at most 127, asserted in the part's validation). **No change:**
CT-93, CT-94 (the sizes and formats: HotA's generator is a port of its own, HT-62, HT-66; T7c
writes the three formats), CT-97, CT-98 (the pictures' widths and the templates' fields: SoD's,
HotA's at HT-62).

### Tasks done (increment 7)

- Increment 6's checkpoint (2026-12-02, decision 32): increment 6 closed (its exit (a) to (e) met
  at T6d2); increment 7 cut into T7a to T7f; T7b closes the writer's gaps `cross-lane`; log
  `## Increment 6's checkpoint`.
- T7a (2026-12-02, docs only): the writer read whole and compared field by field with
  `h3_map::writer`; WRT-007's order (decorations first: classes 114-161, 165-211 by the
  template's own class); the header's colour loop (main towns and allowed towns); the final gap
  list (survey §3.3.3: the seven made precise, 8 the decorations past the edges, 9 an unused
  colour's allowed towns; the decoration flag the port's data); E18's rows placed; two candidates
  classified (decision 33); log `## T7a`.
- T7b (2026-12-02, `cross-lane`, decision 32): survey §3.3.3's nine gaps closed in
  `h3_map::writer`: `Layout` and `write_laid_out` (one object list in the given order with the
  given identifiers, the template table as given, a Seer's Hut's reward, the banned artifacts as a
  set, a colour's main town whatever its owner, an unused colour's allowed towns; no field added to
  `Map` or `Extras`, the default layout byte for byte the old writer), `Format::Ab` and the RoE and
  AB layouts (header and bodies by version; towns, main towns and extra objects in RoE; AB's
  editor defaults measured on the 55 shipped AB maps); two workers; log `## T7b`.
- T7c1 (2026-12-03, `cross-lane`, decision 34): the `shared/` edge and paths (#1335);
  `h3_map::generated::to_writer` and `write`: the header and the cells equal the oracle's on 25
  of 25 at the first run (`kept.txt`'s new `head=`, every `h3m=` and `gz=` reproduced); the
  description's texts and the decoration flag harvested (`RMG_RULESET_HASH_VERSION` 8);
  `h3_rmg::Colours`' allowed and main towns; RMG-WRT-001, -002, -003, -005, -010 catalogued;
  RMG-STUB-1 moved to `h3_map::generated`; log `## T7c1`.
- T7c2 (2026-12-03): `h3_map::generated`'s template table, the objects' order with the serials and
  every body by its object's kind: **the whole uncompressed map equal on 25 of 25** at the first
  run (`kept.txt`'s `bytes=`, `h3m=`); RMG-WRT-006 to -009 catalogued; RMG-STUB-1 closed; the
  property test writes and reads back every map, an RoE map with a Conflux refused by the
  writer's RoE layout (for T7e); log `## T7c2`.
- T7c3 (2026-12-03, `cross-lane`, decision 34): `quirk.rmg.witch_hut_mask` at position 77
  (RMG-QUIRK-16; off, 0x0FFFEFDF), `faithful`'s core hash `0x69e0e2d235178fc9` (142 replays'
  `ruleset_hash` lines, `h3-server`'s pin, both bot reports' `core`); RMG-QUIRK-21's description
  fixed with `quirk.rmg.cosmetic` off (the town chosen, the humans counted); both sides tested;
  log `## T7c3`.
- T7d1 (2026-12-03, `cross-lane`, decision 35): a game set up on each of the 25 written maps
  (gzipped, read and imported as a map file, built with the case's seed): 96 main towns, each
  with its player's hero on its entrance as its visitor; TWN-SET-001 accepts a neutral main town
  (RMG-QUIRK-23: `l2-2p-c4-islands`' purple); log `## T7d1`.
- T7d2 (2026-12-03, `cross-lane`, decision 35): `h3 rmg generate` (`h3-cli/src/rmg/`, the lane's
  since this task): the packs' core and rmg parts compiled, the Random choices resolved, the map
  generated and written gzipped, its provenance printed (the settings as the command's options);
  `s1-2p`'s options give the oracle's template and length, the settings line gives the same map
  again, `h3 adventure run` plays the file; log `## T7d2`.
- T7e (2026-12-03, `cross-lane`, decisions 36 to 38): the census (`examples/census.rs`: 3 079
  port-only maps through generation, writer, reader, import and a game's setup in three formats and
  both profiles, no panic); `quirk.rmg.format_content` (78, RMG-QUIRK-32) and
  `quirk.rmg.edge_walk_chord` (79, RMG-QUIRK-33), RMG-QUIRK-34 harmless; the ledger's open
  candidates closed; two `strict-fixed` repairs; `faithful`'s core hash `0x6b2b44bcc8ee8b09` (145
  replays); seven RoE and AB oracle cases equal byte for byte; E18's audit rows; the bench
  workload; log `## T7e`.
- T7f (2026-12-03, docs only, decision 39): the closure. The client lane's inbox (the shell's Begin
  with a random map, CLT-STUB-12: the engine's path as `h3 rmg generate` runs it, the original's
  Begin) and the server lane's (a game offered on a random map: how a replay names a generated map,
  the seed a secret, the choices, the cost; it replaces the rmg lane's note of 2026-11-21); README's
  row done (I1–I7), BACKLOG's E14 done and E30 next; increment 7's checkpoint and E14's with the
  user: E14 done, the rmg lane refines E30 next; decisions 9 to 39, the increments' section and
  increment 7 moved here; log `## T7f`.

## Increments 2 to 7 (cut at T1c3, 2026-11-24; RMG-Q2, decision 8)

Moved out of `E14-original-map-generator.md` on 2026-12-03 at E14's closure (decision 39), verbatim
(increment 7's row marked closed); each increment's row is also in its own section above.

Cut in the run's own order (decision 7): a missed draw shifts every later one and the phase
oracle compares after each step, so each increment ports the next steps of the run whole (the
sketch's "connections before objects" would port step 6 before the towns of steps 4 and 5 it
reads). Rule ids are survey §3.2's (provisional until an increment writes them); ledger entries
`docs/rules/quirks-rmg.md`; the design in ADR-0029 (`docs/adr/0029-original-map-generator.md`).
Every increment needs the oracle's set staged from the PC (the client lane's, ORACLE.md).

**Every increment's exit criteria**, beside the Definition of Done: (a) its rules in the catalog,
implemented, each with a test; (b) on the corpus's cases (24 since T3a, 25 since T4d1) in `faithful`, the port's draws and its
cells after each of its steps equal the phase oracle's (`clients/capture/rmg/phases.txt`'s
digests in CI, the whole logs and dumps beside the oracle; a divergence named by step and draw);
(c) its ledger entries confirmed by (b) or re-read, each flag's `strict-fixed` behaviour tested,
its `exploit-fix` cases typed errors; (d) a property test: arbitrary settings, seeds and the packs'
tables run its steps without a panic; (e) its "not read" items (survey §3.2.15) read first, into
the survey; (f) the checkpoint with the user.

| Inc | Scope | Rules (survey §3.2) | Ledger | Not read, read first | Its own exit |
|---|---|---|---|---|---|
| 2 (closed) | **Templates, the stream, the start:** the crates, `CrtRand`, the three tables harvested, the rmg part, the settings, the template's choice, the positions | SET-001 to -009, TPL-001 to -008 (17) | -6; -11 (the tables' half); -22 | none | the 21 cases' kept and drawn templates (`kept.txt`'s names) and the draws before step 1 equal; the harvested tables equal the text tables (with the original data) |
| 3 (closed) | **Zones and terrain:** steps 1 to 3, the terrain painter (§2.7.1 to §2.7.3) | ZON-001 to -014, TER-001 to -003, TER-005 to -018 (31) | -1 (the measurement, the model); -3 (its steps' cases); -12; -14; -21 (the painter's) | ZON-009's triangulation, ZON-012's clip corners, ZON-013's fill tail, ZON-014's water test; whether a divide by zero reaches code 1 | first the harness records each step's draw count and digest and RMG-QUIRK-1's bytes (`phases.txt` again); the control word read; the cells after steps 1 to 3 (the terrain layer) equal |
| 4 (closed) | **Towns and connections:** steps 4 to 7 (the guards' creation, the gates, monoliths, shipyards and Border Guards) | TWN-001 to -005, OBJ-009 to -011, CON-001 to -021, OBS-001, -002 (31) | -1 (the form, decision 11); -3, -4, -5 (their cases); -7; -8; -9; -10; -11 (the guards' half); -13; -19; -23 (the towns' half); -25 (the fix); -26 (decision 12); the ledger's two open items (6LM10's self-connection, Ownership 0 starts) | OBJ-011's `rmg_map_can_place` branches (tents on water), CON-008's heightmap quadrants, CON-017's one-way monolith pairing, OBJ-008's null prototype, OBJ-009's masks | the cells after steps 4 to 7 equal |
| 5 (closed) | **Mines and treasures:** steps 8 to 10, the object generators | OBJ-001 to -008, MIN-001 to -006, CON-022, TRS-001 to -012 (27) | -3 (the density filter); -15; -18; -20 | the pile ring (§2.4) | the cells after steps 8 to 10 equal; the generators' constants in `packs/sod/rmg.toml` |
| 6 (closed) | **Rock, shores, obstacles, roads, rivers:** steps 11 to 15, the road and river painter (§2.7.4), the teams' draw | TER-004, OBS-003 to -007, RDR-001 to -014, WRT-004 (21) | -2; -17; -21 (the roads' and rivers') | OBS-006's depth grid, RDR-010's river strokes | the cells after steps 11 to 15 and the whole stream (`draws=`, `log=`) equal |
| 7 (closed) | **The file and the game:** the writer (`h3_map::generated`), the census, `strict-fixed`, a game on a generated map | WRT-001 to -003, WRT-005 to -010 (9) | -16; -21 (the description); -23 (the player block) | WRT-007's settings +0xC types | the uncompressed `.h3m` equal on 21 of 21 (`kept.txt`) through `h3_map::writer` (survey §3.3.3's seven gaps closed), the game from the bytes read and imported; a census over more seeds and choices (RoE and AB formats among them); `strict-fixed` over the census without a failure; a game set up on a generated map (CLI, `GameSetup`); the benchmark; the client's and server's inboxes; the closure |

## Decisions 9 to 39 (moved 2026-12-03)

Moved out of `E14-original-map-generator.md` on 2026-12-03 at E14's closure, verbatim; decision 39,
the closure's, written here. Decisions 1 to 8 (the refinement's and the checkpoint after increment
1) and the agent decisions stay in the epic file.

9. **T2c's start** (the user, 2026-11-25): T2c whole in one session, a sub-agent where useful; the
   registry's set widened (64 to 128 flags) in T2c's shared change, so the replays are re-hashed
   once for it and the flags; RMG-QUIRK-24 (a start zone without Ownership marks a phantom human
   start 7, found by T2c's reading) `fix-optional` with a flag.
10. **The checkpoint after increment 2** (the user, 2026-11-25): increment 2 closed; RMG-QUIRK-11
   and -24 stand on two readings (Complete's generator writes SoD maps only, so no oracle case can
   show -11; T3a adds corpus cases drawing 2SM2i(2) and 2SM0k for -24); increment 3 cut into T3a to
   T3e (below); its four flags (-1 `quirk.rmg.zone_memory_model`, -12 `terrain_towns_count`, -14
   `partition_units`, -21 `cosmetic`) registered at T3c in one re-hash, each read by the task that
   ports its step.
11. **The checkpoint after increment 3** (the user, 2026-11-27): increment 3 closed; RMG-QUIRK-1's
   form left open (the constants stay provisional until increment 4, where the water zones' town
   types reach their guards); T3b's clip of an off-map side harmless and accepted (no flag); a zone
   that fills nothing (7 land zones in the corpus) fix-optional, RMG-QUIRK-25, its fix designed in
   increment 4; increment 4 cut into T4a to T4e (below), as proposed.
12. **T4b and T4a's monoliths** (the user, 2026-11-27): T4b kept whole, worker sub-agents for its
   parts; the objects' `.msk` harvest a `cross-lane` change in its branch, as T3e's; the one-way
   monoliths' shared channel (T4a) fix-optional, **RMG-QUIRK-26**, its flag registered when T4d
   ports RMG-CON-017.
13. **T4c and the Ownership 0 starts** (the user, 2026-11-27): T4c kept whole, worker sub-agents
   in turn; the start zones with Ownership 0 (no town of their colour; T4b) accepted for now, every
   profile as the original, no flag, to be compared with VCMI's and HotA's generators later (the
   ledger's "Considered, not quirks").
14. **RMG-QUIRK-5 narrowed** (the user, 2026-11-27, RMG-Q3): the shipped data reach it
   (`l1-4p-c`, a water zone without a cell); the port refuses only when no zone generator before
   had a seed, and makes no seed otherwise (the original's no-op).
15. **T4d cut in two** (the user, 2026-11-28): **T4d1** step 6's connections the corpus reaches
   (RMG-CON-013 to -018, -020, -021: by land, shipyard, gates, monoliths, the guards; RMG-QUIRK-9,
   -10, -11's guards' half, -19, -26; 6LM10's self-connection), three worker sub-agents in turn;
   **T4d2** the Border Guards (RMG-CON-019, RMG-QUIRK-7, -8, the carve's pending guard), which no
   corpus template reaches; a Ready or Not case (`m1-2p-ready`) recorded at T4d1 for it.
16. **The flags at T4d2** (the user, 2026-11-28): RMG-QUIRK-7, -8, -9, -10 and -26's flags (and
   -19's, the same case, joined by the runner) registered together at T4d2 in one re-hash
   (`cross-lane`), with the guard tables' harvest
   (RMG-STUB-3); until then T4d1 runs the original's behaviour behind plain booleans (RMG-STUB-2).
17. **The Keymaster colour and T4d2 whole** (the user, 2026-11-30): T4d2's first question
   answered: the tents do not lack room, the Keymaster colour +0xF5C is never initialised (the
   generator is a stack object), so no tent prototype matches and the original places no Border
   Guard nor, in step 10, any Keymaster's Tent. **RMG-QUIRK-27** fix-optional: `faithful` no colour,
   `fixed` colours from 0; its flag joins the six in T4d2's one re-hash (seven). T4d2 kept whole,
   worker sub-agents as needed; the placed guard (and RMG-QUIRK-7's and -8's halves) is reached only
   with RMG-QUIRK-27's fix, so unit tests check it.
18. **RMG-QUIRK-8 retired** (the user, 2026-11-30): read again at T4d2, a shipyard's Border Guard
   tent goes to the far template zone, never water (`rmg.txt` has no water zone terrain): not a
   quirk, no flag. T4d2 registers six flags (RMG-QUIRK-7, -9, -10, -19, -26, -27).
19. **The checkpoint after increment 4** (the user, 2026-11-30): increment 4 closed (its exit (a) to
   (e) met at T4e: step 7 equal on the 7 corpus cases with a junction zone, 25 of 25 to step 7);
   increment 5 cut into T5a to T5e (below), as proposed; RMG-QUIRK-1's form left provisional until
   step 10 (increment 5's checkpoint): the model's own bytes give steps 2 to 7 on 23 of 25 and no
   step to 7 changes with a water zone's town type; RMG-QUIRK-25's fix kept as designed (T4b); the
   ledger's open items, one by one: harmless, no flag, the lanes' end short of an off-map point, the
   walls' no-op second pass, the seal from a water zone's flood, the seal's third-zone land and
   6LM10's self-connection (a template data quirk, as RMG-QUIRK-22); deferred, bit 27 lost on water
   of no zone beside a wall (increment 6), the cost-1 cell carved again (T5b, step 9), the enclosed
   free pockets (increment 7's census).
20. **Increment 5's quirk candidates, one by one** (the user, 2026-12-01, T5b and T5c): the towns'
   count by a zone's town type is **RMG-QUIRK-28**, fix-optional (`quirk.rmg.town_count_by_zone`,
   position 69; `strict-fixed` counts each placed town once, under its own type), in T5c's one
   re-hash with RMG-QUIRK-18's flag; harmless, no flag: `rmg_mine_place`'s last mine template and
   the cost-1 cell carved again (it changes no cell, object or draw); deferred to T5d, which
   measures their reach: the creature rewards of 0 Azure or Crystal Dragons and T5a's three ring
   candidates (asked with recommendations, not yet answered). T5a to T5c in one session with
   worker sub-agents; T5c's harvest `cross-lane`.
21. **T5d then T5e, the flags at T5e** (the user, 2026-12-01): T5d and T5e in one session with
   worker sub-agents (the building workers one at a time). RMG-QUIRK-15's and -20's flags, and any
   T5d's measurements add, are registered at T5e in increment 5's one re-hash: T5d ports
   `faithful`'s behaviour (the lane's branch `rmg/e14-t5d`), T5e the flags, their `strict-fixed`
   behaviour and the re-hash.
22. **Step 10's quirk candidates, one by one** (the user, 2026-12-01, T5d; measured on the corpus
   before each case's first hook and over 200 port-only runs): the guard's freed cells shifted by
   the last treasure's entrance (0x535405; a treasure reached round its guard in a fifth of them) is
   **RMG-QUIRK-29** and a pile's way in from another zone **RMG-QUIRK-30**, both fix-optional, their
   flags at T5e with RMG-QUIRK-15's; **RMG-QUIRK-20 retired** (both boxes' greatest are + 1: never
   past the zone's, 0 of 52 432); harmless, no flag: the ring's repeats weighing the guard's draw
   and refusing an offset, the creature rewards of 0 dragons (never kept; T5e checks the
   replacements) and a pile totalling 0 (no shipped band reaches it).
23. **T5e's two candidates** (the user, 2026-12-01): harmless, no flag: a removed quest artifact
   counted out under class 5 where it was counted in under 65 (no shipped limit reads either), and
   a seer hut that blocks the huts and then fails getting no replacement (not in the corpus).
24. **The checkpoint after increment 5** (the user, 2026-12-01): increment 5 closed (its exit (a) to
   (e) met at T5e: steps 8 to 10 equal on 25 of 25; its 27 rules catalogued and tested; RMG-QUIRK-15,
   -28, -29 and -30 flagged with both sides tested, -20 retired; RMG-QUIRK-3's cases typed);
   **RMG-QUIRK-1's form final**: the model's own bytes (23 of 25 to step 10, the two cases its
   limit); RMG-QUIRK-15's fixed side the pile not placed; increment 6 refined with the user in a
   later session.
25. **Increment 6 refined** (the user, 2026-12-01): cut into four tasks, T6a to T6d (below), each
   ending at a step the phase oracle dumps, as proposed. RMG-QUIRK-2's and -17's flags are
   registered at T6d in increment 6's one re-hash (as decision 21): T6c and T6d port `faithful`'s
   behaviour first. E18's counts-audit rows (the inbox, Q60 decision 4): a row whose file
   increment 6 touches is fixed in passing; the rest, CT-88 and CT-89 (`guards.rs`) among them, at
   increment 7. T6a and T6b in this session, with worker sub-agents one at a time.
26. **T6a's quirk candidates, one by one** (the user, 2026-12-01): the obstacle score's Overlap
   never read (0x536D34) is **RMG-QUIRK-21's sixth item** (cosmetic, its one flag, position 59:
   `strict-fixed` reads the Overlap values); bit 27 lost on water beside a wall, which step 13's
   score reads, is measured in T6b, then classified; a dry river flood painting from a refused end
   (memory before the cells read and written) is measured at T6d, then classified; harmless, no
   flag: the beside marks clipped at row and column 0, a delta site without a delta prototype, a
   lower course's unused bit 30, and the gates' one prototype for both ends (the wog lane's check:
   the port does as SoD; a flag only when ERA's data reach the generator).
27. **The bit-27 sea ring, measured** (the user, 2026-12-01): **RMG-QUIRK-31**, fix-optional, its own
   flag (`quirk.rmg.walled_sea_unkept`) registered at T6d with RMG-QUIRK-2's and -17's in the one
   re-hash; `strict-fixed` leaves bit 27 on water of no zone beside a wall. T6b measured rocks and
   reefs on that ring splitting a sea in 3 of 25 corpus maps and 7 of 98 port-only runs (one sea of
   2 002 cells into 1 002, 967 and 15).
28. **T6c's quirk candidates, one by one** (the user, 2026-12-02): the road flood's monolith jumps
   landing on the far monolith's anchor and painted as one straight road between aligned monoliths
   (the oracle's too: 5 of 25 corpus maps) **join RMG-QUIRK-17** (fix-optional; its T6d flag, off,
   also lands a jump on the entrance and paints no road across it); the river view marking only
   with a picture written is measured at T6d with the dry flood, then classified; harmless, no flag:
   the stored picture read unchecked, the entrance test reading the cell's first object only; no road
   target (the original crashes on a null pointer) is the port's error in every profile.
29. **T6d cut after step 15** (the user, 2026-12-02): T6d1 is step 15 and the two measurements
   (equal to the phase oracle to step 15; the dry flood and the river marks measured, then
   classified); T6d2 is the teams' draw (the whole stream), the three flags with the one re-hash
   and the increment's exit.
30. **T6d1's candidates, one by one** (the user, 2026-12-02): the dry river flood painting from a
   refused last cell (memory before the cells written, a stroke of about 2³² cells: the original
   crashes; 1 of 200 port-only runs, none in the corpus) **joins RMG-QUIRK-4** (exploit-fix, a
   typed error in every profile; a seed on an earlier river, painted alone, stays as read); the
   river view marking only with a picture written (4 of 16 399 port-only river cells, no effect
   measured) **joins RMG-QUIRK-21** as its seventh item (`strict-fixed` marks every river cell it
   visits); the left-border delta whose stroke leaves the map (reached only through RMG-QUIRK-2's
   next-row read, never measured) is recorded under RMG-QUIRK-2, a typed error in `faithful`.
31. **T6d2's two questions** (the user, 2026-12-02): RMG-QUIRK-31's fixed side keeps bit 27 on
   every water cell beside a wall, water zones' and no zone's alike (decision 27 named only water
   of no zone, which holds little of the ring: 12 corpus cases lose bit 27 on water, the islands
   maps only on water zones'); the teams' draw for a colour playing both human and computer only
   (its second group's draws one past the room, a division by zero) is **RMG-QUIRK-3**'s, a typed
   error in every profile (`GenerateError::Teams`), no flag.
32. **The checkpoint after increment 6** (the user, 2026-12-02): increment 6 closed (its exit (a)
   to (e) met at T6d2: steps 11 to 15 and the whole stream, `draws=` and `log=`, equal the phase
   oracle on 25 of 25, the model's own bytes on 23; its 21 rules catalogued and tested;
   RMG-QUIRK-2, -17 and -31 flagged at positions 74 to 76 with both sides tested; the property
   test in both profiles; T6a read the items not read); increment 7 cut into T7a to T7f (below),
   as proposed, and refined in the same session; the writer's gaps still open in the adventure and
   town lanes' inboxes are closed by this lane at T7b, `cross-lane` with the user's consent
   (RMG-Q2's provision).
33. **T7a's candidates, one by one** (the user, 2026-12-02): the decorations anchored past the
   right and bottom edges (step 13's obstacles, by the code step 15's deltas; up to 6 columns and
   3 rows, never wholly off the map, the oracle's maps too) are **harmless, as read, no flag**
   (written as the original writes them); a treasure or junction zone with a town at a coloured
   position joins that colour's allowed towns **as read below position 8, no flag**, and past 7
   the port refuses it (T4e's `PositionError::Outside` extended to a zone with neutral towns only,
   a typed error in every profile; T7c).
34. **T7c's cut and the description's texts** (the user, 2026-12-03): T7c in three parts, T7c1
   (the `shared/` edge and paths; the header and the cells, compared with the oracle's maps up to
   the template table: `kept.txt`'s `head=`), T7c2 (the template table, the order and every body:
   the whole `.h3m` on 25 of 25), T7c3 (the fixed sides: RMG-QUIRK-16's flag with its re-hash
   and re-record, -21's description). The description's texts (its `c_sprintf` format, the
   version suffixes, the clauses, the colours', town types' and water settings' names) are
   **harvested from the executable into `packs/sod/rmg.toml`'s `[generator]`**, none in the code.
35. **T7d's cut and the neutral main town** (the user, 2026-12-03): T7d in two parts, T7d1 (the
   25 corpus maps read and imported as map files and a game set up on each, in `h3-pack-rmg`'s
   tests) and T7d2 (the CLI's command). RMG-QUIRK-23's game side **as the original**:
   `GameSetup::validate` accepts a neutral main town (TWN-SET-001, the town lane's check,
   `cross-lane`; another player's still refused), the player's hero generated on its entrance as
   its visitor, the town neutral, the player without a town.
36. **T7e whole, and the extensions' content in an older format** (the user, 2026-12-03): T7e not
   cut, done in one session by worker sub-agents one at a time. A new flag,
   `quirk.rmg.format_content` (position 78, RMG-QUIRK-32), whose scope is every case where an
   extension's content is generated for a map format that cannot hold it: on (`faithful`) the
   generator's output written as the original's (the census found exactly one such content, a
   Conflux town in an RoE map from a colour's Conflux choice), off (`strict-fixed`) none (an RoE
   map's Conflux choice is Random, the scenario dialog's own rule, 0x58E700).
37. **The census's quirk candidates** (the user, 2026-12-03, one by one): the borders' edge walk's
   straight chord between points on different edges of the map (survey §2.2's T3b candidate) a
   fix-optional flag, `quirk.rmg.edge_walk_chord` (position 79, RMG-QUIRK-33); a junction zone's
   reset taking a cell of a neighbouring zone's shipyard row (the inbox's failing property-test
   case) not a quirk, harmless.
38. **The pockets** (the user, 2026-12-03): step 9's closed pockets of free cells, and the objects
   later steps place there that no hero reaches, harmless-accepted with no flag (RMG-QUIRK-34;
   survey §2.3's T4c candidate).
39. **The checkpoint after increment 7 and E14's closure** (the user, 2026-12-03, T7f): increment 7
   closed (its exit (a) to (f) met: RMG-WRT-001 to -010 catalogued, each with a test; the whole
   uncompressed `.h3m` equal to the oracle's on the 25 SoD cases and the 7 RoE and AB cases, byte
   for byte; RMG-QUIRK-16's flag, -21's description and -23's player block settled, the ledger with
   no open candidate; the property test writing and reading back every map, the census of 3 079
   port-only maps in three formats and both profiles without a panic; WRT-007 read at T7a; a game
   set up on each of the 25 and through `h3 rmg generate`; the benchmark workload `generate-xl`) and
   **E14 done**. The client lane's work (the shell's Begin with a random map, CLT-STUB-12) and the
   server lane's (a game offered on a random map) are in their inboxes; the server's note sets out
   both ways a replay can name a generated map (its bytes kept as a map file, or its provenance
   regenerated) and leaves the choice to the server lane with the user. **The rmg lane refines E30
   next**, the user's existing generator project its input.
