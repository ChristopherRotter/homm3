# E14 — archive: closed increments 1 to 4

Moved out of `E14-original-map-generator.md` on 2026-11-24 at increment 1's checkpoint (RMG-Q2,
T1c3), verbatim, so that the epic file holds what is open and the decisions that apply to the
whole epic (decisions 1 to 8 stay there). Each task's full record is in `E14-log.md` (grep its
id).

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
