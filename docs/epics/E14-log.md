# E14 — log

The record of E14's tasks: what each read, built and decided, beyond the one line in the epic file.

## T1a1 — the generator's frame (2026-11-23, increment 1)

- **Kept whole** (the agent's sizing, the user's rule of 2026-11-23: a couple of small tasks or one
  bigger one per session, a big one cut at a seam with the user): the frame is about 5 kB of
  code to read plus the records.
- **Staged:** `Heroes3.exe` (SHA-256 checked), `h3maped.exe`, `extracted.tar`, `maps.tar`, both
  `Rmg.txt`, the three manuals, `HEROES3.HLP`, the readme files, and the two maps found in
  Complete's `random_maps` (`Untitled.h3m` 144 × 144 × 2 of template 8MM6, `dbg.h3m` 72 × 72 ×
  2 with three templates only, its origin unknown); the repo cloned from GitHub (the PC's
  shell worked this time; read in the cloud sandbox as `docs/exe/README.md` says).
- **Read** (survey `docs/rules/surveys/E14-generator.md` §1): `random_map_generate` whole (the
  five Random draws and their order, the parameters, the codes 1 to 3 and their GENRLTXT rows);
  `rmg_parameters_init`, `rmg_run` (a catch-all returning 1), `rmg_generate_and_write` (the
  monster strength + 3 clamped, the codes); the base constructor (the seed after the map and
  the objects' vectors) and the constructor (water's Random drawn after the seed; the heroes'
  bans; the two limit tables); `rmg_objects_read` (the version filter, the prototypes, the
  monsters' sort); `rmg_generate_map` whole (the template draw, the positions, the 15 steps);
  steps 4, 8 and 15 and step 1 in part; `rmg_write_map` whole, `rmg_teams_draw` whole, the
  header's end.
- **Measured:** each step's closure inside the generator's range (functions, bytes, draw call
  sites) with a scratch script over `scripts/exe.py`'s `Code` (not committed): 44 draw sites in
  the 15 steps, 1 in the writer's header, the template's, water's; the steps' closures and the
  constructor's readers cover about 148 of the 156 functions.
- **Ported:** H3API's `H3RMG` records into `docs/exe/structs.toml` as twelve structs under our
  names (fields read where the frame showed them, H3API's as `guess` otherwise); differences
  from H3API in §1.7.
- **Map:** 46 entries written or rewritten (`random_map_generate` and the frame now `read`;
  0x54BF00 renamed `rmg_parameters_init`; the 15 steps under neutral `rmg_phase_NN` names, for
  T1a2 to rename from their reading; five sites of the dialog's draws, water's and the
  template's; four tables).
- **Found on the way** (survey §1.5, §1.6; quirk candidates for T1c, none classified): the
  computers' teams above the computers become the players; a neutral zone's town type drawn
  among four entries even past the -1 (re-read in T1a2); the writer's 156 hero bytes before the
  rumours' count (the same zero bytes); a 17-byte artifact block where the reader's SoD block
  is 18 (T1b's map shows which); a generated map records its template and seed in its
  description (for T1b's oracle).
- **Agent decisions** (change freely): the steps' names are neutral until read; the structs take
  our names with `h3api` tags; the closures' sizes count a function for the first step that
  reaches it.

## T1a2 — every function placed (2026-11-23, increment 1)

- **The cut** (the user, 2026-11-23): "4 or 5 parts of roughly equal size if sensible", worker
  sub-agents in the same session, then the session finishes up. Five parts of about 22 kB each
  (the range's 255 function starts: 154 in the direct-call closure, 101 reached only through
  vtables, the C runtime's initializer table, the array constructor or unwind funclets):
  T1a2a the setup (§2.1), T1a2b steps 1 to 5 (§2.2), T1a2c step 6 (§2.3), T1a2d steps 7, 8 and
  10 to 13 (§2.4), T1a2e steps 14 and 15 and the writer, then the stream (§2.5, §2.6). One worker
  each, in order, each reading the earlier parts' sections; a common brief (the rules of
  `docs/exe/README.md`, an entries helper applied by script, a site entry per draw, a short
  report). Commits 9ff8d12, 361b758, 06e07c8, ad8f2e4, 826b036.
- **Result:** 254 of the 255 starts with a function entry (237 read, 17 inferred; the last a
  false start inside `rmg_zone_flood_fill`, a site entry); about 340 entries in all with the
  sites and tables (the object generators' 18 and the objects' 13 vtables, the guard tables,
  the layout's cosine and sine tables, the obstacle types); the records read and two added
  (`rmg_obstacle`, `rmg_treasure_pile`); the steps renamed from their reading (survey §1.5):
  `rmg_zones_lay_out`, `rmg_level_zones_partition`, `rmg_terrain_paint`, `rmg_zone_first_town`,
  `rmg_zone_towns_place`, `rmg_paths_and_connections`, `rmg_junction_zone_paths`,
  `rmg_mines_place`, `rmg_zone_paths_connect`, `rmg_zone_treasures_place`,
  `rmg_underground_rock_paint`, `rmg_map_shores_mark`, `rmg_obstacles_fill`, `rmg_roads_lay`,
  `rmg_rivers_lay`.
- **Corrections to T1a1:** the object generators are at +0x10F0 (H3API was right; +0x1100 holds
  the Keymaster's Tents); step 4 places one town per zone, not one of each kind; step 15 lays
  rivers (type 109 is the Water Wheel, not a shipyard); the 17-byte artifact block is AB's (SoD
  writes 18, as the reader expects); the writer writes no 124-byte padding.
- **What T1b and T1c must know** (survey §2.6): one stream, no clock but the seed; x87 only,
  every conversion truncating, with two f64 tables; one retry loop (step 10: six tries per pick,
  three per object), fixed iterations elsewhere, every other give-up silent; **two draws depend
  on memory** (step 2's uninitialised town-type bytes decide whether a zone generator's draw
  happens; step 15 reads one cell past the array at the map's last column); `Untitled.h3m`
  differs from the plain executable's writer in three points (a main town's type byte, 124
  trailing zero bytes, no colour named human in the description), likely the user's HD mod
  patching the game at run time: the oracle generates with the plain executable. Quirk
  candidates (unclassified) are listed per part (§2.1 to §2.5).
- **Agent decisions** (change freely): five equal parts rather than three by theme; each worker
  wrote its own section and entries and committed on the lane branch; the runner kept only the
  reports.

## T1b1 — the oracle (2026-11-23, increment 1)

- **Cut** by the user at the start (AskUserQuestion): T1b1 the oracle, T1b2 the phase oracle (the
  draw log and the step dumps), T1b2 later in the same chat on this sandbox's staged files.
- **Staged** (the PC's shell worked): the client lane's set, 64 files (the four LODs each in its
  own call, `shell-videos.vid` alone, the 19 others, the 40 non-campaign MP3s), the four manuals
  and three help files, and Complete's two generated maps; the LODs' and the executables' SHA-256
  as `docs/formats/installation.md` lists them. The VM restarted once (about 21:07): the setup's
  baseline was lost, CI's green run on `master` (7ad3b1d) stands for it; Wine and the run
  directory were kept.
- **Built:** `xdd.c` section 9 (`H3TIME`: `Heroes3.exe`'s `GetLocalTime` and `GetSystemTime`
  imports return a fixed date; `crt_time`'s one caller is the generator's seeding; the ack's
  seventeenth field, `h3drive.ACK_FIELDS` 17); `clients/capture/h3rmg.py` (`one`, `corpus`,
  `read`, `templates`) on `h3shell.Run`; `rmg/corpus.toml` (21 cases) and `rmg/kept.txt`; the
  runbook's "The random map's oracle" and two coordinates (System Options, Main Menu).
- **Observed** (ORACLE.md, "What it showed"): the seed printed is the date given; 2 to 3 s a
  generation; 21 of 21 the same from fresh starts in two corpus runs, in a second generation in
  one game and (3 of 3) after the Load Game menu first; 21 distinct digests. SoD's `rmg.txt` is
  read (the templates predicted by the survey's rule and the first `rand()` after `srand`: 21 of
  21 from SoD's table, 13 from AB's). One template name holds a line break ("Meeting⏎in Muzgob").
  The plain writer as read (no padding, main town types 0xFF, red human named). `h3_map` reads
  all 21 (the padding's absence accepted: no adventure inbox item); 20 import and validate,
  `l2-2p-c4-islands` refused by TWN-SET-001 (a main town not its player's own town).
- **The tab:** two levels at its first opening and again after a game (CLT's catalogue had not
  said which).
- **Not done (T1b2):** the draw log per site and the step dumps; whether 0x532A5B draws in step 2.

## T1b2 — the phase oracle (2026-11-23 and 24, increment 1)

- **Sandbox:** a new chat (T1b1's sandbox was gone): the client lane's set staged again from the
  PC (60 files: the four LODs, `shell-videos.vid`, the executable and DLLs, sounds, videos,
  `maps.tar`, `extracted.tar`, the saves, the 40 non-campaign MP3s; `Heroes3.exe`'s SHA-256
  checked); stacked on `rmg/e14-t1b1` (#1138, open and green).
- **Built:** `xdd.c` section 10 (`H3RMG`): `rand`'s tail (0x617E70) jumps to `rmg_rand_tail`,
  which logs the generator thread's draws (the call site, the value) between its `srand` and
  `rmg_write_map`'s return; 18 calls through `rmg_thunk_jmp` and `rmg_thunk_call` (the srand,
  `rmg_generate_map`'s call, the 15 steps', `rmg_write_map`'s) mark the phases and dump the
  cells (format 1: per cell the objects' count and first three indices, then its words +0x10 to
  +0x2C; the objects' table: template index, type, subtype, position; the places past the
  third); the ack's eighteenth field (19 hooks; `h3drive.ACK_FIELDS` 18). `h3rmg.py`: `one` and
  `corpus --phases` (the log's end awaited, digests against `rmg/phases.txt`, `--again`'s cell
  differences named and the memory bits told apart), `phases` (the logs per phase against §2.6,
  `--runs`). Five map entries for the painters' draw functions (`inferred`).
- **Agent decisions (change freely):** `rand` hooked at its tail, not at its call sites: every
  draw of the stream is seen, those of callees outside the range too (the call-site table of
  section 3 would have missed them). The hooks run on their own 256 kB stack and read the thread
  id from `fs:0x24`: a first version ran its C code on the game's stack, where step 2 reads
  uninitialised bytes; its first maps and `l1-4p-b`'s draw count were the same, the own stack
  makes it hold by construction.
  The dumps replace each cell's object vector (pointers) by indices; `--phases` is opt-in (the
  plain oracle stays T1b1's).
- **Observed** (ORACLE.md, "The phase oracle"): the corpus with `--phases --again --twice` in
  about 20 minutes; 21 of 21 first maps as `kept.txt`, logs and dumps the same from fresh starts;
  21 454 to 500 780 draws a map; 1.03 of the corpus's 3.13 million draws from the terrain painter
  (steps 3, 6, 11) and the road and river painter (14, 15), outside §2.6; listed sites never
  drawn (water Random, step 4's far sites, 0x546154 in steps 6 and 9); 0x532A5B in step 2 in 18
  of 21. `l1-4p-b`'s second map in one game differs (with and without the hooks; 5 draws of
  0x532A5B instead of 6), the same with a 40-character variable added to the environment,
  different with 2 000. The cell bits `rmg_map_cell_reset` leaves (+0x14, +0x18, +0x24 bits
  30-31, +0x28 bit 24, +0x2C bits 1-31) differ in S and M second maps and change no map.
- **Checks:** the harness's own check (`harness-check.toml`); `check-exe-map`; the scoped verify.
- **Not done (T1c):** the painters' draws read; the memory-dependent quirks classified.

## T1c1 — the painters outside the range (2026-11-24, increment 1)

- **The cut** (the user, at the start; AskUserQuestion): T1c in three, T1c1 the painters, T1c2
  survey §3 and the quirk ledger with the user, T1c3 the ADR draft, the cut of increments 2 to 6
  and RMG-Q2; T1c1 "3 parts, 2 subagents, you read one third and finalize". Measured first: the
  terrain painter about 8 000 instructions (21.6 kB), the road and river painter about 1 000
  (2.5 kB). T1c1a the runner (the terrain painter's frame and picture sets, the road and river
  painter; §2.7.1, §2.7.4), T1c1b a worker (adding cells, the point sets; §2.7.2, about 3 250
  instructions), T1c1c a worker after it (the pinched cells and the last pass; §2.7.3, about
  2 700); a common brief (`docs/exe/README.md`'s rules, entries as a fragment the runner merged
  by address, a section and a short report); the runner sent the frame's facts to T1c1b while it
  read.
- **Sandbox:** a new chat: the client lane's set staged from the PC (61 files with Complete's two
  generated maps; SHA-256 against the PC's); the PC's repo folder was behind GitHub (its HANDOFF
  still at T1a1), so the clone is GitHub's. The VM restarted once (T1c1b's report lost, its files
  kept; the Wine setup run again).
- **Read** (survey §2.7): the painter's record and the handle's loop; ten picture sets by terrain
  (shape and flag tables, the flagged share, rock's variants); two point sets ordered by (y, x),
  unique keys: cells of the painter's terrain pinched west-east or north-south (water and rock:
  a split ring) and foreign neighbours to re-test; the pinched cells resolved by a fixed priority
  and the ring's gaps filled cheapest first; the last pass over the whole map: border classes
  (none, a dirt border, a sand border by the sets' byte +4), ten rule groups under four
  mirrorings, two refinements, slot 5 or 4 per cell; the road and river painter: one-cell
  strokes, a visit draws the cell and its same-type neighbours, the shape by the four orthogonal
  neighbours and the corners' diagonals, rivers without end pieces or diagonal corners.
- **Checks:** three corpus cases run again with `--phases` (digests as kept); the painters' sites
  per step; a script over the step dumps: every terrain cell after steps 3, 6, 11 and 15, every
  road cell after 14 and every river cell after 15 as the rules give (0 exceptions);
  `scripts/exe.py check` and `cited`; the scoped verify.
- **For T1c2** (quirk candidates in §2.7.1 to §2.7.4, unclassified): the cell words' fill takes the
  map's address (never read before a load); `queue_neighbours`' else-if per axis; `set_cell`
  never erasing its own cell from set 1; every painted cell re-drawn; the last pass over the whole
  map per finish; group 3's inverted mirroring; shapes a set lacks (water 24, rock 16 and 24: a
  zero divisor if reached); `road_river_rect_clear`'s short right column; a new road cell of an
  unmirrored shape 4 kept without a draw.
- **Agent decisions** (change freely): the painters' names `terrain_painter_*`,
  `terrain_picture_*`, `rock_picture_*`, `road_river_*`; `terrain_picture_draw_b` and `_kept_b`
  renamed `rock_picture_draw` and `_kept`; the check scripts stay out of the repo (increment 3's
  port compares with the log and dumps itself).

## T1c2 — survey §3 and the quirk ledger (2026-11-24, increment 1)

- **No cut** (the user, at the start: "no cut, use subagents efficiently"). The runner kept the
  ledger with the user; three worker sub-agents wrote §3's parts as fragments the runner merged:
  §3.1 (the tables, small) and §3.2 (the rules, large) at once, §3.3 (the objects, the reader and
  the writer, with the oracle's corpus) after §3.1.
- **Sandbox:** a new chat: the client lane's set staged from the PC (66 files with Complete's two
  generated maps; SHA-256 as `installation.md` lists them); the PC's repo folder 12 commits behind
  GitHub, so the clone is GitHub's. The standalone SoD installation (`D:\Heroes3\HoMM 3 SoD`) has
  another `Heroes3.exe` and `H3bitmap.lod`, but its `rmg.txt`, `objects.txt` and `rand_trn.txt`
  are Complete's byte for byte (extracted into `original-data/sod-install/`).
- **§3.1** (the template format; AB's and SoD's tables): the row kinds and columns as the code
  reads them (all nine connection columns: §1.4's "read in part" corrected), the space rule, what
  a harvester keeps (row order, templates by index: two are named 6LM10); AB's file a byte prefix
  of SoD's (SoD adds Golems Aplenty, Monk's Retreat, Rise of Phoenix; the 50 common templates
  identical); counts (AB 50 templates, 616 zones, 833 connections; SoD 53, 646, 869); six table
  candidates (8XM8's decimal ids, never-kept connections, a self-connection, Ownership 0 starts,
  owned treasure zones, lesser).
- **§3.2** (each phase's rules): 136 rules at one catalog entry each, provisional ids
  `RMG-<AREA>-<NNN>` in 12 areas (SET 9, TPL 8, OBJ 11, ZON 14, TER 18, TWN 5, CON 22, OBS 7, MIN
  6, TRS 12, RDR 14, WRT 10), their draws, the quirk candidates marked; the phases' dependencies,
  the oracle's comparison points and the "not read" list for T1c3. Five stale points of §1 and §2
  corrected (§1.6's template order, §1.8's site count and floats, §2.1's "Not read", §2.6's step 1
  row).
- **The ledger** `docs/rules/quirks-rmg.md` (the user, by AskUserQuestion): about 60 candidates in
  five groups. Memory-dependent: the oracle model in `faithful`, zeroed in `fixed` (RMG-QUIRK-1,
  -2); the cell bits and the cell-word fill not quirks. Faults: `exploit-fix`, a typed failure
  (RMG-QUIRK-3 to -6). Map-content bugs: `fix-optional`, a flag each (RMG-QUIRK-7 to -20; the
  crossed Border Guards' keys too, RMG-QUIRK-7). Cosmetic: one flag for all (RMG-QUIRK-21, the
  user's own option). 8XM8's ids: a data quirk with a flag (RMG-QUIRK-22; the fix 6, 6, 7, 7, 8, 8
  from the table's own pattern). The rest "considered, not quirks"; two open until read (a
  self-connection, Ownership 0 starts).
- **§3.3** (the objects placed, the reader and the writer): the classes the generator places (its
  generators by settings group, the steps' objects, the writers' slots); Wine set up and the
  corpus run again (20 of 21 as kept; `m2-4p` another map once, as kept run alone right after:
  ORACLE.md); a census of the 21 maps (47 458 objects of 115 classes, 69 % obstacles; no Border
  Guard or tent: no corpus template has a border-guard connection); the header, players and
  bodies as written; the import's and the writer's coverage; the writer's seven gaps for
  increment 6 (the adventure lane's inbox; the main town's two, the town lane's). TWN-SET-001's
  refusal of `l2-2p-c4-islands`: the entrance is the format's convention (553 of 553 shipped
  main towns), the cause Dragons' zone 32 (a neutral town as purple's main town), which the
  original starts (observed: the town stays neutral, purple's hero on its entrance):
  RMG-QUIRK-23, no flag (the user), and a question in the town lane's inbox.
- **Checks:** `check-rules`, `check-exe-map` (every cited address mapped), the scoped verify.
- **Agent decisions** (change freely): §3.2's area codes and provisional ids (the increments
  assign the catalog's); the ledger groups the faults by kind (RMG-QUIRK-3 to -6) and the cosmetic
  ones in one entry with the user's one flag; the scratch scripts (table parser, census) stay out
  of the repo.

## T1c3 — the ADR draft, the cut, the checkpoint RMG-Q2 (2026-11-24, increment 1)

- **No cut** (the user: "a couple of small tasks or a bigger one at a time"; this one small, the
  runner alone, no workers). Staged from the PC: both `Heroes3.exe` (Complete's and the standalone
  SoD's, the latter a 345 KB launcher) and the six tables of `original-data/extracted/`
  (`Rmg.txt`, `Objects.txt`, `Rand_trn.txt` of `H3bitmap` and `H3ab_bmp`); no oracle run.
- **Findings for the draft:** AB's `Rand_trn.txt` equals SoD's; SoD's `Objects.txt` holds 1 326
  template lines against AB's 1 221 (105 added, three changed); AB's `Rmg.txt` is a byte prefix of
  SoD's (T1c2). The C runtime's `rand` is already ported twice (`h3_adventure::split::TileRand`,
  `h3_heroes::level_up::OriginalDraws`), so the draft puts the generator's in the kernel
  (`CrtRand`; the epic's agent decision changed). The game's control word is 0x27F (53 bits,
  `docs/formats/installation.md`), so the generator's x87 sites are binary64: `trunc(sqrt(n))` of
  an integer is the integer square root for every `n < 2^52` (the domain's at most 82 944), the
  layout products go through `kernel::num::Real` with the tables as `Real(k) / Real(10 000)`.
  `phases.txt` keeps each step's cells' digest but one digest of the whole draw log: increment 3
  first records each step's draw count and digest.
- **The draft** (`docs/lanes/rmg/adr-drafts/h3-rmg-generator.md`, eight points): the crates
  (`h3-rmg` a domain logic crate on the kernel and the core content, `h3-pack-rmg`, an rmg-lane
  module `h3_map::generated`), the seam (`generate` → `GeneratedMap` in the writer's order;
  `resolve_random` for the dialog's Random choices), the stream, the floats, the pack data (`ab`
  AB's three tables, `sod` SoD's additions and the executable's constants; 8XM8's gated override
  in the rmg part's compiler; the part outside `GameRuleset`; no generator without `sod`), the
  profiles (the 18 flags in the game's registry), the versions (`RMG_GENERATOR_VERSION`,
  `RMG_RULESET_HASH_VERSION`, the provenance) and the trace (draws with their sites, the cells in
  the dump format 1, CI on the digests).
- **The cut** (the epic's table): increments 2 to 7 in the run's order, 17, 31, 31, 27, 21 and 9
  of §3.2's 136 rules; each increment's ledger entries and "not read" items; the shared exit
  criteria (a) to (f) and each increment's own; increment 2's tasks T2a to T2c.
- **The checkpoint RMG-Q2** (one round of four): the seam **the experiment writer with its seven
  gaps closed** (the session recommended a writer of `RawMap`; the draft rewritten to the user's
  choice, the adventure and town lanes' inbox notes updated: their gaps before increment 7, the
  rmg lane `cross-lane` for any left then); the picture names harvested; the game's profiles; six
  increments. Increment 1 closed: its section and tasks moved to `E14-archive.md`.

## T2a — the crates, `CrtRand`, the contexts, ADR-0029 (2026-11-24, increment 2)

- **Kept whole** (a small shared change, the user's "a couple of small tasks or a bigger one").
  Branch `shared/e14-t2a`, `cross-lane` (the rmg lane's crates and docs ride along, as E09 T4b's).
  Staged from the PC: Complete's `Heroes3.exe` alone (the code reading). The PC's repo folder was
  behind GitHub (its `master` at 7b4f02c); the clone is GitHub's.
- **The crates:** `h3-rmg` (domain, logic: the lint header, `no_std`; `arch.toml` allows the kernel
  and the core content, the manifest none yet, as `h3-towns`' skeleton) and `h3-pack-rmg`
  (adapter: the kernel, the core content, `h3-rmg`, `h3-pack`, serde and toml; proptest for exit
  criterion (d)'s property test over the packs' tables, which live there, not in `h3-rmg`). The
  edge `h3-game → h3-rmg` is a `forbidden_edge` (point 2: the game reads the bytes); the edge
  `h3-map → h3-rmg` waits for increment 7. `lanes.toml` gives the rmg lane `crates/h3-pack-rmg/`.
- **`CrtRand`** (`h3_kernel::rng`, KER-RNG-004): `new(seed)` (`srand`), `rand()`, `state()`,
  `MAX`. Read again: `crt_srand` 0x617E4F sets the thread data's +0x14; `crt_rand` 0x617E5C
  multiplies it by 0x343FD, adds 0x269EC3, stores it (0x617E70) and returns bits 16 to 30; the
  thread data (0x61D303, `_getptd`) starts at 1 (0x61D2F0, at 0x61D2FB). The three entries in
  `docs/exe/map.toml`. **The test vectors are the code reading's** (srand of 1, 0, 2^32 − 1 and
  `s1-2p`'s 1 000 000 000, six draws and the state each, computed from the formula): the phase
  oracle's draw logs were never kept (`clients/out/rmg/` lived in an earlier sandbox; the PC has
  none), so the stream is checked against the oracle from T2c on (the draws before step 1) and
  whole at increment 6 (`log=`). ADR-0029 point 3 says so.
- **Docs:** `docs/03-domain.md`'s row *Map generation*; the catalog context `RMG` (`rmg`, xtask's
  `CONTEXTS`, the catalog README, `04-rules-and-sources.md` §3); ADR-0029 (the draft moved, its
  status, the Consequences' edges, a revision history) with its index row, ADR-0003's revision
  history and AGENTS.md's rmg reading list; `02-architecture.md` §3, the README's crate table, the
  work process's rmg lane, the global HANDOFF's row. The adventure lane's inbox: `TileRand` and
  `OriginalDraws` may wrap `CrtRand`.
- **The coverage gate:** a scope whose logic crates are skeletons (no function: `h3-rmg`) has no
  coverage data, and `llvm-cov report` failed the scoped verify; the gate and `runs_tests` skip
  such a scope now (the test step then runs its tests; `docs/05-testing.md`), with a unit test.
- **Checked:** the scoped verify (`--scope rmg`) passes but `check-lane` (a shared branch, by
  design; `check-lane --cross-lane` passes); `cargo check --workspace --all-targets`, the kernel's
  and xtask's tests and clippy, `scripts/exe.py check`.

## T2b — the three tables, the rmg part, 8XM8's flag (2026-11-25, increment 2)

- **No cut** (the user, asked with the three parts T2b1 the part, T2b2 the harvest, T2b3 the flag:
  "No cut, use a subagent for a part"): one branch `shared/e14-t2b`, `cross-lane` (`h3-content`'s
  registry is shared; `h3-harvest`, `packs/README.md`, `packs/base/core.toml` and the fixtures are
  the battle lane's), the golden replays' re-hash given to one worker. Staged from the PC (before
  its link closed): `H3bitmap.lod`, `H3ab_bmp.lod`, `Heroes3.exe`, `extracted.tar` and the six
  tables.
- **The rmg part** (`crates/h3-rmg/src/part.rs`; agent decisions, change freely): the records
  `Template`, `Zone`, `Connection`, `ObjectTemplate`, `Obstacle` hold the values as read (`i32` as
  `c_atoi` gives them, the records' widths in `structs.toml`; marks as bit sets, bit k the k-th
  column or character); `ZoneKind` and `Strength` with the original's numbers (0-3; 0, 2, 3, 4). It
  refers to no core content (the tables index town types, terrains and classes by position, as
  the code does). `RmgRuleset::compile(core, packs)` in the core's load order: a pack's
  `objects.txt` lines first (inserted `before` a line of the earlier packs' table, appended, or
  replacing a `line`; the indices are of the table the earlier packs left, so they do not shift
  each other), then its templates appended, then its connection overrides (by template index in
  the table as it then stands, checked in every profile, applied when `h3_content::override_applies`
  says so), then its obstacles (a whole table, replacing). Every index must be of the pack's
  closure. The hash (FNV over the tables, the core's hash apart, as the town part's) with
  `RMG_RULESET_HASH_VERSION` 1. `RMG_GENERATOR_VERSION` comes with T2c's `generate`.
- **The format** (`packs/README.md`, "The map generator's tables", as ADR-0029 point 7 says):
  top-level `object_templates` and `object_template_overrides` (one inline table per line),
  `[[template]]` with `zones` and `connections` arrays (one inline table per row), `[[connection_override]]`,
  `[[obstacle]]`. `packs/synthetic/rmg.toml` (invented: two templates, three lines, two obstacles)
  exercises every field. `h3-pack-rmg`: `parse_rmg`, `compile`, `ORIGINAL_PACKS` (`base` has no
  file), strict like the other adapters (unknown fields, mark strings' lengths and characters).
- **The harvest** (`crates/h3-harvest/src/rmg.rs`): renders TOML from the cells (no edge to
  `h3-pack-rmg`: `arch.toml` unchanged). AB's pack from `H3ab_bmp.lod`'s tables; SoD's holds what
  `H3bitmap.lod`'s add: the templates after AB's (AB's must be a prefix, block for block), the
  `objects.txt` edits (a SoD line equal to the next AB line keeps it, one with its picture, class
  and subclass replaces it, any other is inserted before it; every AB line kept or replaced), the
  obstacles only if they differ (they do not). Result: AB 50 templates, 1 221 lines, 109
  obstacles; SoD 3 templates, 105 lines added (12 before AB's line 124, 5 each before 1 141, 1 144 and
  1 147, 7 before 1 187, 71 before 1 188, lines from 0 without the count line), 2 changed (1 186, 1 187: AVXcrsd0 and AVXplns0's editor terrains; the count line is derived). Survey §3.1's
  sanity counts hold (zones 616 and 646 by kind, connections 833 and 869, never kept 6 and 7:
  `the_original_tables_are_the_surveys`). `packs/ab/rmg.toml` is 854 kB (1 221 lines with two
  48-character masks, 616 zones of 19 fields, a 109 × 109 score table), `packs/sod/rmg.toml` 49 kB.
- **8XM8** (RMG-QUIRK-22): the gap-fill's `data_quirks.rmg_zone_ids` (template, the fixed first
  zones 6, 6, 7, 7, 8, 8); the harvester finds the template's connection rows whose first zone is
  a decimal (template 43, connections 10 to 15) and writes six `[[connection_override]]` with
  `fixes = "quirk.content.rmg_8xm8_zone_ids"` into `packs/ab/rmg.toml` (zones [6, 37], [6, 38],
  [7, 41], [7, 42], [8, 47], [8, 48]). The flag at registry position 51 (`RMG_8XM8_ZONE_IDS`), in
  the harvested profiles (`faithful` on, `strict-fixed` off): the original packs' core hash moved,
  so the golden replays and the tests pinning it were re-hashed by the worker (only hash lines):
  `base:faithful`'s core hash 0x0ee6066a4c802530 → 0x52a9516f14766fb8 (`strict-fixed`'s, the flag
  off, unchanged; the adventure and town parts' unchanged): the 115 `base:faithful` adventure
  replays' `ruleset_hash` headers (their checkpoints and final hashes reproduce), `h3-server`'s
  `record.rs` expectation, the two bot reports' `engine` line (regenerated in release by the
  runner, the same bytes). `python/records/ceiling/e25-structure-1-side-4.json` keeps the old
  hash (an E25 run's record; no test reads it).
- **The original-data check** (`crates/h3-pack-rmg/examples/original_data.rs`, run by
  `--with-original-data`): its own reader of the six text tables (survey §3.1's rules) against the
  compiled part, AB's (`base`, `ab`) and SoD's: equal in `faithful`; `strict-fixed` differs by
  8XM8's six ids only.
- **The registry's capacity:** 52 of `MAX_QUIRKS` 64 positions are taken; ADR-0029's remaining 17
  flags need 69 (the epic's risks).

## T2c — the settings, the template, the positions, `generate`'s frame (2026-11-25, increment 2)

- **Whole** (decision 9; asked with the cut T2c1 the lane's own paths, T2c2 the hash-moving part:
  "one session, a sub-agent if needed"): one branch `shared/e14-t2c`, `cross-lane` (`h3-content`'s
  registry and hash, `packs/base/core.toml`, `h3-harvest`, `h3-formats`, `h3-pack-battle`'s profile
  test, the replays' headers). Staged from the PC at the start: the client lane's set (the four
  LODs, `shell-videos.vid`, the executable and five DLLs, both `.snd`, `H3ab_ahd.vid`,
  `battle-videos.vid`, both tars, `games/`, SoD's three tables, Complete's two generated maps, the
  40 MP3s), SHA-256 checked against the PC's. The VM restarted once (the setup's baseline lost).
- **Read** (`scripts/exe.py`; survey §1.1 to §1.5, §2.1 confirmed and sharpened): the dialog's
  draws and clamps (0x586103 to 0x58622C: teams 0 or above the players the players, computers
  clamped to 8 less the players, computer teams 0 the computers, none drawn without computers or
  with 8 players); the run (0x54BF60: under two players in all one and one); the constructor
  (0x537B10: water's draw, the templates, the hero bans from the table 0x679DD0's bytes +0x38 to
  +0x3A, the limits from the last pair to the first); the templates (0x537FF0, 0x538480: the
  ranges inclusive, a connection's zones the first kept zone of each id, the kept count of human
  starts then of all starts, RoE's eight town types and its monster towns' +0x9D, Fortress); the
  draw and the positions (0x549930 to 0x549ACD). **New, RMG-QUIRK-24** (the user: fix-optional,
  flag): a start zone without Ownership (position -1; AB's 2SM2i(2), 2SM0k) writes `start[-1]`,
  the human starts' eighth byte, a phantom human start 7; starts running out write past the arrays
  (a ninth player clears the drawn template's index), added to RMG-QUIRK-4 (typed error). A fresh
  agent re-read 0x549930 to 0x549AD0 and 0x5386C4 to 0x538895 without the conclusions and found
  the same (RMG-QUIRK-11's and -24's second look).
- **The port** (`crates/h3-rmg`; agent decisions, change freely): `settings.rs` (`Settings` with
  every choice resolved but water's Random, `Settings::check`'s typed `SettingsError`s, `Choices`
  and `resolve_random` over a caller's `CrtRand`, re-exported by `h3-rmg`); `template.rs` (`Fit`,
  `kept_templates`, `KeptTemplate` with its zones renumbered, its connections as zone indices and
  rows, RoE's masks; `positions` with `PositionError`); `generate.rs` (`generate(core, part,
  settings, seed, trace)`: the part's core hash checked, `NoGenerator` without the generator's
  tables, the run's one and one, `srand`, water, the templates, the bans, the draw, the
  positions, `step_end(0)`; `GeneratedMap` so far the settings as run, the seed, the kept
  template and its name, the positions and the bans; RMG-STUB-1 the steps and the writer's
  content). `Trace` takes each draw's call site and value (the phase log's line) and each step's
  end (0 before step 1, the oracle's dump 0).
- **The executable's constants** (ADR-0029 point 5): `h3-formats`' `RmgTables` and `rmg_data`
  (the limit pairs, types checked below 232) and `hero_data`'s three bytes, harvested into
  `packs/sod/rmg.toml`'s `[generator]` (marks by hero id, pairs in order; `packs/README.md`);
  `GeneratorTables` (`banned_heroes`, `type_limits`) in the part, its hash with them
  (`RMG_RULESET_HASH_VERSION` 2); the synthetic pack's `[generator]` invented.
- **The registry** (`h3_content`): `MAX_QUIRKS` 128, `Quirks` a `u128`, the ruleset's hash
  writing its low and high 64 bits (`RULESET_HASH_VERSION` 54; golden `0xa4a7d9691b62641f`);
  `quirk.rmg.roe_monster_town_byte` (52, RMG-QUIRK-11) and `quirk.rmg.unowned_start_seventh` (53,
  RMG-QUIRK-24) on in `faithful`, off in `strict-fixed` (`h3-harvest`'s profile text and
  `packs/base/core.toml`). Every profile's core hash moved: `base:faithful` 0x52a9516f14766fb8 →
  0x9078e1983efcc013, `base:strict-fixed` 0xb0c378a75ff70a5b → 0xc67d550d834033d8,
  `synthetic:faithful` 0x876dc0d92f71fae2 → 0xa57f7ac71303fa43: the 128 replays' `ruleset_hash`
  headers, `h3-server`'s `record.rs`, the two bot reports' `core` (only those lines; the part
  hashes, checkpoints and final hashes unchanged: `replay_fixtures`, `adventure_replays` pass).
- **Rules** (`docs/rules/catalog/rmg.toml`, the catalog's first): RMG-SET-001 to -009, RMG-TPL-001
  to -008, all implemented; RMG-TPL-001, -002 and -006 marked in the harvest and its tests.
- **Tests:** `h3-rmg`'s unit tests (the settings, the draws from `srand(1)`, the size index, the
  kept templates, RoE's masks, the positions with and without the flag, the bans, the limits);
  `h3-pack-rmg`'s `generate` tests: the 21 corpus cases draw `kept.txt`'s templates with the one
  draw `(0x549975, the first rand())` and `step_end(0)`; water's Random first; one and one; the
  original bans (SoD and AB: 4 and 145 to 155; RoE: 128 to 155); RMG-QUIRK-11 and -24 in both
  profiles (2SM2i(2) with three players: position 7 the third colour; strict-fixed and four players
  run out); every error; a property test over arbitrary choices, seeds and both profiles.
- **The oracle** (`h3rmg.py corpus --phases`, a ballast for the game's disk check): the 21 first
  maps' draws before step 1 are the port's (21 of 21: `549975` and the first `rand()` after
  `srand(seed)`); 20 maps as kept; `m2-4p` the other map T1c2 once saw (113 282 bytes) in the corpus
  and alone, its dumps 0 and 1 as kept and step 2's not (RMG-QUIRK-1's draw 0x532A5B; increment 3).

## Increment 2's checkpoint — the exit, increment 3's cut (2026-11-25, increment 2)

- **Sandbox:** a new chat; staged from the PC the client lane's set (the four LODs,
  `shell-videos.vid`, the executable and five DLLs, both `.snd`, `H3ab_ahd.vid`,
  `battle-videos.vid`, both tars, `games/`, the 40 MP3s: 58 files, SHA-256 equal to the PC's
  `sync/staged-sums-2026-11-25.txt`), SoD's three tables and Complete's two generated maps; the
  clone GitHub's (the PC's repo folder one commit behind). The setup's baseline lost to a VM
  restart in its coverage gate, its test gate passed; CI green on `master` after #1174
  (`529bb617b`) and after #1175 (`8fa27115f`) stood in.
- **The exit, as checked:** (a) the catalog's 17 rules (RMG-SET-001 to -009, RMG-TPL-001 to -008)
  `implemented`, each named by a test (`h3-rmg`'s unit tests, `h3-pack-rmg`'s `generate` tests,
  `h3-harvest`'s `rmg` tests); (b) the 21 cases draw `kept.txt`'s templates with the original's one
  draw before step 1 (`the_corpus_draws_the_originals_templates`, in CI; the phase oracle 21 of 21
  in T2c); (c) RMG-QUIRK-6 a typed error in every profile, -11's and -24's flags tested in both
  profiles and each re-read by a fresh agent, -22 the `original_data` check (run again: AB's and
  SoD's tables equal their text tables, 1262 zones in both parts, `strict-fixed` only 8XM8's ids);
  (d) `arbitrary_settings_never_panic`; (e) none. **Not seen by the oracle:** -11 (Complete's
  generator writes SoD maps only: no RoE case) and -24 (no corpus case draws 2SM2i(2) or 2SM0k).
- **The user** (decision 10): increment 2 closed; increment 3 cut into T3a (the phase oracle's
  per-step record, RMG-QUIRK-1's bytes, the control word, the cases for -24), T3b (the items not
  read), T3c (step 1, the cell record and the comparison seam), T3d (step 2), T3e (step 3 and the
  terrain painter), as proposed; the increment's four flags registered at T3c in one re-hash (the
  other choice, each with its task, three re-hashes); the session docs only.

## T3a — the phase oracle's memory record, the fixed environment, the corpus at 24 (2026-11-25, increment 3)

- **Whole** (asked with a cut, the record and hooks then the measurement; the user: "no cut, use
  subagents efficiently"). Staged from the PC at the start: the client lane's set (58 files,
  SHA-256 checked), `games/`, SoD's three tables, Complete's two generated maps. Baseline green
  (`verify-once: verified (sandbox) code f4dc00b2… on ad1c91a7…`), CI on `master` green.
- **Read** (`scripts/exe.py`): `rmg_zone_generator_init` 0x5329E0 has three callers, each with the
  zone generator as `this` and the zone as its one argument: 0x53BDA1 (step 1, the template
  zones), 0x53E149 (step 2, the temporary zone at the caller's ebp-0x164, whose +0, +4 and +8 alone
  are written, its generator at ebp-0x578) and 0x53E45C (step 2, a water zone from operator new).
  The constructor writes the generator's +4 (the drawn town type) and never its +8.
- **Built** (agent decisions, change freely): `xdd.c` 10. the memory record `rmg<g>.memory` (the
  control word by `fnstcw` at `srand` and each step's first call; per constructor call the zone's
  0xD4 bytes and the generator's first 0x44, read only; 22 hooks); `h3rmg.py`: `phase_digests`
  (per phase its draws and the digest of its lines as logged), `read_memory`, `zone_fields` (the
  form two fresh starts agree on: the set mask of +0x41..+0x49, +0x40, +0x84, +0x94 as 0 or 1; the
  values, the limits and the generator's +8 left in the record after the measurement showed them
  vary), `zones.txt`, `phases.txt`'s `cw=`, `zones=`, `steps=`, the record checked against the
  log's 0x532A5B draws per step, `memory [--against]`, zone differences failing only a fresh start;
  `h3drive.py`'s `H3_FIXED_ENV` (an allowlist of six variables and `H3*`, `PATH` fixed, sorted, the
  clock folder through `original-data/wine/clock`), set by `h3rmg.py` (`--sandbox-env` the old
  way; `FIXED_PATHS` refuses another clone folder, home or prefix); `test_h3rmg.py` +3 tests;
  `corpus.toml` +3 cases (seeds by `drawn_template`: 1 350 000 003 draws 2SM2i(2) of 12 with three
  players, 1 350 000 000 and 1 450 000 002 2SM0k of 21); `h3-pack-rmg`'s corpus at 24 and
  `the_corpus_starts_without_ownership_place_the_colours_as_the_original`.
- **Found and changed course:** the first hooked run gave `m2-4p` the variant map (`45ae078f…`):
  the game got the sandbox's whole environment (17 KB, a session folder in `PATH`) and a clock path
  whose length differs between `one` and `corpus`. With the fixed environment it gave `kept.txt`'s
  map and T1b2's log in both; so the environment was fixed before the record, and the measurement
  ran on it.
- **The record** (`corpus --phases --twice --again --record`, about 32 minutes): the 24 first maps
  reproducible; 19 of the old 21 as kept with T1b2's logs and dumps; `l1-4p-b`'s first and second
  maps swapped against T1b's, `xl2-4p-seed0` another map (both re-kept); the three RMG-QUIRK-24
  cases generate; the control word 0x027F in all 72 records; 73 step 2 zones (ORACLE.md).
  `phases.txt` and `zones.txt` were rewritten twice from the record's first maps with `h3rmg`'s own
  functions after the zone form changed (each line's draws, log, steps and cells asserted equal).
- **The measurement** (one agent, about 50 minutes, 31 starts and about 60 environment sizes; its
  table in ORACLE.md): independent of variables outside `H3*`; the water zones' bytes flip at a few
  block sizes, each at N ≡ 2 (mod 8) characters; the temporary zone never changed; a map moved only
  where a water zone's set count crossed 0; one water zone's +8 (`l1-4p-b`) differs between fresh
  starts about half the time. Not run: another history before the generation (no documented
  `--before` string; T1b1 had found the bytes unmoved by the Load Game menu).
- **RMG-QUIRK-24 confirmed:** `s1-3p-2sm2i2`'s map has two players in its player block (tan, on the
  port's position 7, left out); the 2SM0k maps give both players their main towns. `h3_map` reads
  24 of 24, 23 import and validate.

## T3b — step 2's items not read, and code 1 (2026-11-26, increment 3)

- **Code reading only** (the user: "it is code reading only"): `Heroes3.exe` staged alone from the
  PC (SHA-256 `aac39e8c…` checked by the tool); no oracle run, no build of the lane's crates.
  Started on `master` after #1185 (T3a) merged; CI on `master` running then.
- **Read** (`scripts/exe.py`, about 30 functions and sites): the triangulation 0x5FCEF0 to 0x5FDB40
  (init, find, insert, finish and their helpers), `rmg_level_zones_partition`'s calls (the data
  passed: the zone, the water zone, none on level 1), `rmg_zone_borders_draw` 0x53C390 whole,
  `rmg_segment_clip` 0x53CAC0 whole, `rmg_zone_flood_fill` and its tail 0x53D640,
  `rmg_water_zones_connect` 0x53DAD0 and `rmg_zone_graph_distances` 0x53D8E0 whole, `u16_vector_resize`
  (was `_insert`), `rmg_run`'s, `random_map_generate`'s and its two callers' exception data.
- **Found:** the triangulation is D. Lischinski's incremental Delaunay triangulation step for step
  (Locate, InsertSite with the on-edge case, Lawson flips), in integers (32-bit TriArea, 64-bit
  InCircle, both strict) on half-edges that store their origin; a square frame (-200..400) split by
  a diagonal; a point at an existing vertex is dropped. `triangulation_finish` writes each zone
  triangle's circumcentre (two truncating divisions, from the first record with data in the
  vector's creation order) into its three records' +0x1C, +0x20. The borders walk the zone's
  Voronoi cell; the clip works on a side's line (both ways from its start, never testing the end);
  the edge walk's shortcut (a shared x or y) also fires across the map, so an axis-aligned single
  side gets a straight chord over its jagged line, and as read no fill reaches the cells between.
  The fill is a 4-connected scanline fill (its result order-free). The water connections: new
  neighbours whose side's clip is on the map (wide, created), then each new zone to its earlier
  neighbours unless Z.dist[c] > W.dist[c] + 1 for another zone c (wide, not created). **Code 1 is
  only `TGzFile::TOpenFailure`:** `rmg_run`'s one handler catches that class; no frame up to the
  scenario dialog catches anything else, so the divisions by zero (RMG-QUIRK-3) end the game.
- **Docs:** survey §1.2, §2.2 (four paragraphs, the table, the failures, the not-read list),
  §3.2.4 (ZON-009, -012 to -014), §3.2.15; `map.toml` 12 entries re-read, 9 new; `structs.toml`
  `triangulation`, `triangulation_edge`, the zone generator's +0x3E4 and +0x3F4; the ledger's
  RMG-QUIRK-3 corrected and five open candidates (classified when T3d's cells compare); T3d's scope
  names them.

## T3c — step 1, the generator's map, the comparison seam (2026-11-26, increment 3)

- **Whole** (the user, asked with the cut T3c1 flags and seam, T3c2 step 1: "T3c whole", and "yes"
  to an oracle hook recording the zone generators after step 1, since dumps 0 and 1 are only the
  reset cells). One branch `shared/e14-t3c`, `cross-lane` (`h3-content`'s registry, `core.toml`,
  `h3-harvest`, `h3-formats`, the replays' and bot reports' core hashes). Staged from the PC at the
  start: the oracle's set (58 files, SHA-256 checked), SoD's three tables, Complete's two maps; #1187
  had merged.
- **The flags** (one agent, its own worktree): `quirk.rmg.zone_memory_model` 56,
  `terrain_towns_count` 57, `partition_units` 58, `cosmetic` 59, on in `faithful`, off in
  `strict-fixed`; only `faithful`'s core hash moved (`0x3f1f68842dab4e0c` → `0x7d6081fbb0552a2f`;
  a flag off leaves the bits as they were): 115 adventure replays' `ruleset_hash`, `h3-server`'s
  `record.rs`, the two bot reports' `core`; checkpoints and final hashes unchanged.
- **Read** (`scripts/exe.py`): `rmg_zones_lay_out` 0x53BCB0, `rmg_zone_generator_init`,
  `rmg_zone_place`, `rmg_zone_position_fits`, `rmg_zone_candidates_around`,
  `rmg_zone_candidates_filter`, `rmg_zones_touch`, `rmg_zones_bounds`, `rmg_zone_terrain_draw`,
  `rmg_map_cell_reset`, the connection lists in `rmg_templates_read`; survey §2.2's step 1
  confirmed and sharpened (the tested points written to the zone, the box filter from 32000, the
  32-bit squares).
- **The port** (agent decisions, change freely): `cells.rs` (`Cell` the record's words +0x10 to
  +0x2C, `Cell::RESET`, `Cells::dump` the oracle's format 1); `layout.rs` (`ZoneGenerator`, the
  three passes, `trunc_sqrt` the integer root binary64's gives, the points through `Real` with the
  tables' ten-thousandths as the nearest doubles); `Trace::step_end` takes a `StepState` (the
  cells, the zone generators); `GeneratedMap` holds both; `GenerateError::NoPosition` and
  `LayoutSpan` (RMG-QUIRK-3). The tables (`layout_cos`, `layout_sin`, `terrain_towns`,
  `native_terrains`) read by `h3-formats`' `rmg_data` (a double kept only when its shortest
  decimal has at most four places) into SoD's `[generator]`; the synthetic pack's invented rows.
- **The oracle** (`xdd.c` section 10: the `generators` lines; `h3rmg.py`: `read_generators`,
  `layout.txt`): `corpus --phases --record`, 24 of 24 maps, logs and dumps as kept, `layout.txt`
  new (388 zone generators). The disk ballast set to 1.5 GiB modulo 4 GiB for the game's check.
- **Tests:** the corpus's draws (setup, template, step 1) and dumps 0 and 1 against `phases.txt`
  (a test SHA-256), its layout against `layout.txt`, both 24 of 24 at the first run; RMG-QUIRK-12 in
  both profiles and RoE; the colour's town choice; RMG-QUIRK-3's two cases; the property test's
  layout invariants; the root, the dump's bytes. `RMG_GENERATOR_VERSION` stays 1: no map is
  written before increment 7.

## T3d — step 2, the triangulation, the borders, the fills, the water zones (2026-11-26, increment 3)

- **Whole** (the user, asked with the cut split on water / split on code / whole: "T3d whole").
  Branch `rmg/e14-t3d`, the lane's paths and the capture harness (`h3rmg.py`, `water.txt`).
  Staged from the PC at the start: the oracle's set (58 files, SHA-256 checked), SoD's three
  tables, Complete's two maps; #1196 had merged. The setup's baseline stopped early (no build ran
  during the oracle's corpus); CI on `master` stood in.
- **The oracle:** `corpus --phases --record` once, `water.txt` added (the memory record's zone
  generators after step 2, `town2` left out: a water zone's +0x8 is the heap's); `kept.txt`,
  `phases.txt`, `zones.txt`, `layout.txt` unchanged on 24 of 24.
- **Read** (`scripts/exe.py`): `rmg_level_zones_partition` 0x53E050 whole (the points' f64
  compares, the water zone's written fields, the borders' and fills' loops); `rmg_jagged_line_draw`
  and `rmg_line_draw`; `triangulation_finish` and its helpers 0x5FDCB0 to 0x5FDD40 (32-bit, two
  `idiv`). One agent read `rmg_zone_borders_draw`, `rmg_segment_clip`, `rmg_zone_flood_fill` with
  its tail and `rmg_water_zones_connect` exactly (pseudo-code, survey §2.2 "Step 2 as ported"):
  the fill's start scores the ring's destination vertices and clips once (T3b had each clipped),
  the borders' b and later a are never tested, the corner rule's exclusions.
- **Ported:** `triangulation.rs` (Lischinski's on half-edges, the original's vector order, total:
  a point outside the frame not inserted, a walk capped, a flat triangle -1, none reachable);
  `partition.rs` (the points, the water zones, the clip, both line drawers, the borders, the fill,
  the connections and hop counts); `Cells::get`, the zone byte and land bit; `KeptConnection`'s
  `created`; `GeneratedMap.partition` (polygons, distances); `Trace::zone_memory` (RMG-QUIRK-1's
  measured bytes in place of the model's); `GenerateError::Partition` (RMG-QUIRK-3's jagged limit
  0, -4's straight line off the map and fill start off the map, the level's first fault).
- **Against the oracle:** with `zones.txt`'s bytes the step 2 draws (per phase) and dump 2 equal on
  24 of 24 once the fill's start was corrected (`l1-4p-b`'s zone 14 at (119, 30)); the water zones
  44 of 44; no straight line left the map. The model's own bytes: 22 of 24 (`l1-4p-b`,
  `xl2-4p-seed0`). RMG-QUIRK-14 confirmed: with scaled sizes `s1-2p` would get 12 water zones.
- **T3b's corner cases** (counted in the port, equal to the oracle): the clip of a side wholly off
  the map on the map 104 times in 19 cases; the chord, the whole frame, a dropped point never; 20
  zones (13 water, 7 land) in 6 cases fill nothing. Into the ledger's open table for the user.
- **Tests:** the corpus to step 2, the water zones, the model's 22, `strict-fixed`'s zeroed bytes,
  step 2's jagged limit 0; `h3-rmg`'s triangulation (Delaunay over seeded points, Euler, the edge
  and vertex cases, the circumcentres, the fallbacks) and partition units (the clip, the lines,
  the units flag, the memory choice, the whole frame, the faults, an off-map water side); the
  property test's step 2 invariants. Coverage 100 % after the faults became a per-level record
  (the unreachable `?` paths gone). `RMG_GENERATOR_VERSION` stays 1.

## T3e — step 3, the terrain painter, the picture sets (2026-11-26, increment 3)

- **Whole** (the user, asked with a cut at the islands or at the painter: "Whole"; the harvest
  `cross-lane`: yes). Branch `shared/e14-t3e`, `cross-lane` (`h3-formats`, `h3-harvest`,
  `packs/README.md` beside the lane's paths). Staged from the PC at the start: the oracle's set
  (58 files, SHA-256 checked), SoD's three tables, Complete's two maps; #1199 had merged.
- **The oracle:** `corpus --phases` once (no `--record`: `phases.txt` already held step 3's draws
  and dump digests since T3a); 24 of 24 reproduced; the step 3 dumps kept for a cell diff, never
  needed.
- **Read** (`scripts/exe.py`): `rmg_terrain_paint` 0x53E6A0 whole (rock only with two levels,
  the zones' cells by their signed byte against the index, a painter finished even without
  cells), `rmg_zone_bounds_compute`, `rmg_zone_centre_to_centroid` (the byte against the zone's
  id), `rmg_island_shape` (the corners from the last down, each coast to the one after it),
  `rmg_coast_line_draw` (k = min(limit, L / 2)), **`rmg_island_fill` (inferred until now): a
  4-connected stack flood through E, S, W, N**; the map's slots 1 and 4 (`rmg_map_set_tile`,
  `rmg_map_get_tile`: bits 0-5, 6-13, +0x28 bits 15-16); the painter's `finish` loop, `set_cell`,
  `queue_neighbours` (the diagonals by their own set's byte +5), `ring_split`, `ring_same`'s
  per-axis clamp, the weight, the slots 4 and 5 of both kinds, `border_class`,
  `corner_far_differs`; the sets' static initializers (the arguments are immediates).
- **Harvested:** the ten picture sets (`h3_formats::exe::rmg_data`: each initializer's pushes,
  its set checked against `terrain_picture_sets`, the tables' shapes and flags; rock's 48 by
  variants) into SoD's `[generator]` as runs (`picture_sets`, `rock_pictures`); the synthetic
  pack's invented; `RMG_RULESET_HASH_VERSION` 4; `GeneratorTables` checks nine sets, shares up to
  100, at most 127 pictures of shapes up to 28.
- **Ported:** `painter.rs` (RMG-TER-005 to -018: the sets' ranges as the initializer builds them,
  slots 4 and 5, the weight, the pinch and ring tests, `set_cell`, the queue, the resolution and
  the ring's gaps, the finish loop, the last pass's classes, ten shape groups under four
  mirrorings and the refinements); `terrain.rs` (RMG-TER-001 to -003: boxes, centroids, islands,
  rock, water, each zone); `ZoneGenerator.bounds`; `Cells::clamped`; `GenerateError::Terrain`
  (`TerrainFault::CoastLimit`, `NoPolygon`, `Paint(NoPicture | Stuck)`). The painter reads the map
  itself, not a copy (every write goes to both; nothing else writes while it works). RMG-QUIRK-21's
  painter's half on `quirk.rmg.cosmetic`: off, both neighbours of an axis queued and group 3's 8s
  mirrored as matched.
- **Against the oracle:** the step 3 draws and dump 3 equal `phases.txt`'s on **24 of 24 at the
  first run**, the four islands cases included. The corpus never resolves a pinched water or rock
  cell (water is painted over water, rock in one rectangle): the ring's gaps and the water branch
  of `set_cell` are checked by unit tests until steps 6 and 11 reach them.
- **Tests:** the corpus to step 3; step 3's coast limit 0 (a zone of base 0 with islands); the
  property test's step 3 invariants (a terrain and one of its set's pictures per cell, rock
  unmirrored, a zone centred in its box); `h3-rmg`'s painter units (the ranges, the slots' draws,
  a split water ring mended, water neighbours entering and leaving set 1, the cosmetic flag's two
  halves, the classes and refinements, a missing shape, a cell that cannot be mended) and step 3
  units (boxes, centroids and levels, an island, the faults). `RMG_GENERATOR_VERSION` stays 1.

## Increment 3's checkpoint — the exit, increment 4's cut (2026-11-27, increment 3)

- **The exit, as checked:** (a) the catalog's 31 rules (RMG-ZON-001 to -014, RMG-TER-001 to -003,
  -005 to -018) `implemented`, each named by a test; (b) on the 24 corpus cases in `faithful` the
  draws and dumps after steps 1, 2 and 3 equal `phases.txt`'s (with `zones.txt`'s measured bytes;
  the model's own give step 2 on 22), in CI; (c) RMG-QUIRK-12, -14 confirmed by (b), -21's
  painter's half and -1's flag tested in both profiles, -3's and -4's cases of steps 1 to 3 typed
  errors; (d) `arbitrary_settings_never_panic` over steps 1 to 3; (e) T3b's items and
  `rmg_island_fill` read. #1204 (T3e) open, CI running.
- **The user** (decision 11): increment 3 closed; RMG-QUIRK-1's form left open until increment 4
  (the constants stay provisional); T3b's clip of an off-map side harmless and accepted (the
  ledger's "Considered, not quirks"); a zone that fills nothing fix-optional as RMG-QUIRK-25 (its
  fix and flag in T4b); the three corner cases never seen wait for increment 7's census;
  increment 4 cut into T4a (the items not read), T4b (steps 4 and 5, object placing), T4c (step
  6's obstacle plan), T4d (step 6's connections), T4e (step 7), as proposed. Docs only.

## T4a — the items not read: the masks, the placing tests, the islets, the monoliths (2026-11-27, increment 4)

- **Read** (code only, `Heroes3.exe` staged; survey §2.1 "The template's masks as read", §2.2
  "The placing tests as read", §2.3 "The height map as read" and the monoliths' pairing; §3.2's
  rules rewritten; §3.2.15's list holds no item of increment 4's now):
  - RMG-OBJ-009: `objects.txt`'s masks are `std::bitset<48>`s (character 8r + c is the cell c
    left of, r above the anchor, VCMI alike); the footprint's size and colour mask come from the
    picture's `.msk`; +0x4 = passability OR NOT colour; +0xC = actions AND NOT +0x4 (the
    entrances); placing marks an entrance bit 22 (bit 25 kept), else a blocked cell bit 25 clear.
  - RMG-OBJ-011: the footprint (with its water branch: a blocked cell on water only for a group-0
    template with water in the fourth column), the outline (a right-hand walk from below the
    anchor row's first blocked cell), the ring (its open cells one unbroken arc, or all), the cell
    below the entrance. Tents on water: refused; a water zone's tent fits only on its land.
  - RMG-OBJ-008: the six callers of `rmg_prototype_draw`, two testing a null.
  - RMG-CON-008: the height map's records (rows, columns, corners top-left to bottom-right, the
    amplitude), the first split without a draw (centre a / 2), the quadrants' order.
  - RMG-CON-017: no pairing at write; entrance and exit prototypes share the index, one channel
    per one-way connection with an exit in each zone; the index wraps after n45 + n43.
- **Found:** an empty outline divides by 0 (RMG-QUIRK-3's class, not reached by the shipped
  lines); the seer huts' creates use a null unchecked (RMG-QUIRK-4's class); the one-way
  monoliths' shared channel, a new open candidate for the user; **for T4b** the rmg packs lack
  each picture's `.msk` (width, height, colour mask), which the footprint and +0x4 need, and
  `h3-rmg`'s `ObjectTemplate` names the two terrain columns the other way round from the
  generator's use.
- **Docs:** the survey, `map.toml` (ten entries read again or corrected, seven added),
  `structs.toml` (`rmg_object_template`'s fields, `rmg_prototype`'s outline, `rmg_heightmap_rect`),
  the ledger. No code. The gates: `exe.py check`, `cited`, `check-exe-map`, the light verify.

## T4b — steps 4 and 5, the towns, with the objects' data and model (2026-11-27, increment 4)

- **Whole** (the user, decision 12: "no cut, use subagents efficiently"), three worker sub-agents
  in turn on one branch `shared/e14-t4b`, `cross-lane` (`h3-formats`, `h3-harvest`,
  `packs/README.md`, `h3-content`'s registry and `core.toml`, the replays' and bot reports' core
  hashes). Staged from the PC: the oracle's set, 67 files (the 58 with sums checked).
- **The objects' data** (worker 1): each `objects.txt` line's `.msk` (width, height, colour mask)
  into both rmg packs: all 1 221 AB and 1 326 SoD lines have their own (the sprite search list,
  `H3sprite.lod` then `H3ab_spr.lod`, `sprite_archive_find` 0x55CF50; the 222 in the latter are
  copies); no '0' cell lacks a colour pixel, so on the shipped data +0x4 is the passability text.
  The 232 classes' settings (+0x0, +0x1, +0x2, +0x8) from `object_settings_init` into SoD's
  `[generator]` (`ObjectSettings`, `GeneratorTables::object_settings_of`). The terrain columns
  renamed (column 3 `editor_terrains`, column 4 `terrains`, the generator's). `RMG_RULESET_HASH_VERSION`
  5. The check `h3-harvest`'s `examples/original_data.rs`. Left out: the decoration flag +0xC
  (the writer's, increment 7).
- **The object model** (worker 2, `objects.rs`, RMG-OBJ-009 to -011): the prototypes by class group
  with the format filter and the monsters' exchange sort (equal subtypes can reverse); slot 1 with
  the entrance's flood (the queue's last cell taken, +2 and +3 kept when lower, a lowered cell
  binary-searched in before the first of distance at most its own: nearest first, ties first in,
  first out); `can_place` with the footprint, outline and ring; `ObjectFault`; the dump with
  objects. Read again: the format filter compares signed; the flood reads the current distance;
  the cell below the entrance tested by its row only; the outline's four-refusal fallback
  unreachable; a mask bit past 47 throws (the original's error 1).
- **Steps 4 and 5** (worker 3, `towns.rs`, RMG-TWN-001 to -005). Read again: the town prototype is
  the town type's index in class 98's vector; the first town's cells within squared distance
  32000 of the centre; the further town's search keeps the greatest distance so far from the
  spacing; its type redrawn before the zone's town test; position -1's colour neutral (+0xEE0, -1
  and never written). **The draws and dumps to step 5 equal the phase oracle's on 24 of 24 at the
  first run.**
- **Flags:** `quirk.rmg.least_town_skipped` 60 (RMG-QUIRK-13) and `quirk.rmg.fill_start_on_border`
  61 (RMG-QUIRK-25), on in `faithful`, off in `strict-fixed`. RMG-QUIRK-25's fix: a fill whose
  start and the cell left of it both lie on borders starts from the free cell nearest the centre
  outside the regions where later zones' fills start. `faithful`'s core hash `0x7d6081fbb0552a2f`
  -> `0x810a2c4eb5a0373f`: 123 adventure replays, `h3-server`'s `record.rs`, the two bot reports'
  `core` lines (hash lines only).
- **Found:** the Ownership 0 starts ask for no town of their colour: 2SM2i(2)'s start 3 and
  2SM0k's 3 and 4 get none, 2SM2i(2)'s 5 and 2SM0k's 5 to 8 one neutral village each (the user to
  classify). In `faithful` two human start zones get no town (`xl1-4p-seed1`'s zone 3,
  `xl2-8p-t4-islands`' zone 4): RMG-QUIRK-25's impact, as the oracle. RMG-QUIRK-13 stays
  unconfirmed (no corpus zone tells its sides apart). Pre-existing: step 1 gives no town choice
  for a position of 8 or more, where the original reads past the colours (RMG-QUIRK-4's class; for
  T4e's audit). The synthetic pack gained nine town lines (its part hash moved).
- **Gates:** the scoped verify `--with-original-data` (coverage 100 %, the original data, the exe
  map) passed but `check-lane`, which a cross-lane branch fails by design (`--cross-lane` ok);
  `cargo check --workspace --all-targets`; `h3-server`'s tests, `adventure_replays`, `h3-harvest`'s.

## T4c — step 6's obstacle plan (2026-11-27, increment 4)

- **Whole** (the user, decision 13), three worker sub-agents in turn on `rmg/e14-t4c` (a lane
  branch: no flag, no hash moved). Staged from the PC: the oracle's set, 67 files (58 sums checked).
  One oracle run, `corpus --phases`: 24 of 24 as `phases.txt`.
- **The plan's record** (the harness): `h3rmg.py plan [--record]` cuts each case's step-6 draws at
  the first site not of the plan (`PLAN_SITES`: the lanes', the islets', the painter's five) and
  checks that the next is a connection's first draw (all 24 are); `rmg/plan.txt` keeps the lanes'
  prefix and the plan's, count and digest as `phases.txt`'s. Lanes draw in 24 cases (11 of them the
  lanes alone), islets in 4 (101 islets), sealed shores in 11 (up to 25 149 painter draws).
- **Part 1** (worker 1, `plan.rs`, RMG-CON-001 to -006): the order; the lanes (the segment stack
  popped in pairs, the branches a queue cast once the stack is empty, a finished segment frees only
  its first point's 3×3 on the map); the walls (the first connection of the zone's own list; on
  level 1 any other zone's cell walls); the cells of no zone. A zone byte past the generators is
  left unwalled (no error: unreachable from the port). RMG-QUIRK-9's flag left to T4d.
- **Part 2** (worker 2, `plan/islets.rs`, RMG-CON-007, -008): the distance flood (two vectors
  sorted from the highest, ties first listed first), the islet's box, terrain, height map and
  quadrants, the painter's finish; `PlanInput` gained the pictures and `cosmetic`;
  `GenerateError::Paint { step: 6, .. }` (a picture set without the islet's shape, RMG-QUIRK-3's
  class, never in the corpus). The four islet cases draw as the oracle through their last islet.
  `painter.rs` needed no fix: the islets paint land, so the water and rock branches of `set_cell`
  and the ring's mending still never run in the corpus (TRAPS).
- **Part 3** (worker 3, `plan/join.rs`, `plan/seal.rs`, RMG-CON-009 to -012): the joining, the cost
  flood (`pub(crate)`, for step 7 and the connections), the carve (its pending-guard branch and
  flag-set form left to T4d, RMG-STUB-1), the seal with the painter's flush (`Painter::flush`: the
  finish's loop and last pass shared as `settle`, then a new terrain and weight 4; the seal writes
  its marks before each level's painter, so the painter's map reads hold). **RMG-QUIRK-5** is
  reached by `l1-4p-c` (its ninth zone generator, a water zone off the map, has no cell): the
  original's stale seed is the last seeded zone's and changes nothing, so the port makes no seed
  then and refuses (`GenerateError::NoEmptyCell`) only before any seed; the user confirmed it (RMG-Q3, decision 14).
- **Result:** the plan's draws equal `plan.txt` on 24 of 24 (`h3-pack-rmg`'s
  `the_corpus_draws_step_6s_plan_as_the_original`, in CI); beyond the acceptance, after the plan
  the floods' fields (+0x10 to +0x1C, +0x20 bits 24-31, +0x28 bits 12-14), terrain and pictures
  equal step 6's dump on every cell of all 24 (worker 3's local check). Readings beyond the survey:
  survey §2.3, "Step 6's plan as ported (T4c)".
- **Quirk candidates** (the ledger's "Open", for increment 4's checkpoint): seven, three of the
  lanes and walls (a lane stopping short of the edge, the walls' second pass a no-op, bit 27 lost
  on water of no zone beside a wall), four of the joining and seal (a water zone's flood starting a
  seal, a third zone's land sealing water, cost-1 cells carved again on a re-flood, enclosed free
  pockets left unjoined).
- **Gates:** each worker's scoped verify `--with-original-data` passed every step it ran (exit 2,
  coverage 100 %). CI's first run on #1217 cancelled its coverage job at 60 minutes: every corpus
  test and the property test now pay the seal's flushes (497 whole-level transition passes on
  `xl2-8p-t4-islands`). Two exact shortcuts in the pass (no shape at once among a cell's own
  terrain, a test holding the table to it; a kept plain picture before the weight is read) took
  `h3-pack-rmg`'s tests from 354 s to 102 s in a debug build; the next ways in the lane's inbox.


## T4d1 — step 6's connections but the Border Guards (2026-11-28, increment 4)

- **The cut** (the user, decision 15): T4d in two at the Border Guards, which no corpus template
  reaches (only Gauntlet, Ready or Not and Worlds at War of SoD's 53 have a flagged connection);
  the flags of RMG-QUIRK-7 to -10, -19 and -26 at T4d2 in one re-hash (decision 16, RMG-STUB-2),
  the guard tables' harvest with them (RMG-STUB-3). Three worker sub-agents in turn on
  `rmg/e14-t4d1` (a lane branch: no flag, no hash moved). Staged from the PC: the oracle's set,
  67 files (58 sums checked); #1217 had merged.
- **The oracle:** `corpus --phases`, 24 of 24 as `phases.txt`. Step 6's connections draw in every
  case: land passages and guard monsters in all 24, shipyard prototypes in 20 (a land way refused
  tries a shipyard first, dry maps too), monoliths in 17, gates in 8; no Border Guard.
- **A Border Guard case** (the user: record it now): seeds found with `h3rmg.drawn_template`
  (the port's template choice, equal to the original's), then seven oracle maps (Ready or Not on
  M one level with 2 and 3 players, M two levels and L, Worlds at War on M two levels): none
  places a Border Guard or a Keymaster's Tent. `rmg_border_guard_place` 0x540D60 finds the tent's
  and guard's prototypes of the colour (+0xD8 and +0xC8: the generator's class lists, 0x38 + 16 ×
  class), then the tent's `rmg_object_place_in_zone` finds no position (no draw at 0x542A8F): the
  guard is not placed and the connection goes on unguarded (value 0 in these templates). Kept as
  the corpus's 25th case, `m1-2p-ready` (Ready or Not, M, seed 2120000037; its connections 4-5,
  6-5, 7-5 flagged, all made by land): `corpus --only --phases --record` and `plan --record`
  added its lines; its steps 1 to 5 and step 6's plan equalled the port at once. A seed past
  2³¹ − 1 makes the game's `time()` −1 (the log's `seed 4294967295`): TRAPS.
- **Part 1** (worker 1, `plan/connect.rs`, `guards.rs`; RMG-CON-013, -014, -018, -020, -021):
  the frame's two passes; by land (rock not tested on a crossing's cell back; the end marked on
  the other side is the first list entry naming this zone; a dead least-cost-1 branch makes a
  connection without a passage); the guard value (the four tables as code constants with their
  addresses, RMG-STUB-3, ADR-0029 point 5's harvest left to T4d2); `rmg_guard_monster_create`
  reusable for steps 8 and 10 (AI × ((low + high) / 2), halving first; unused creature ids of
  level −1). The packs' creature order is not the original's ids (`base` puts the war machines
  after 117, `ab`'s after them): a key table from `h3-map`'s import codes maps them, checked
  against the original packs; RMG-QUIRK-10's walk from 144 behind a boolean (RMG-STUB-2).
- **Part 2** (worker 2; RMG-CON-015, -016): the shipyard (prototype first; the site test: the
  block not water, no entrance, passable, not rock, the water side kept free, the cell beyond x+1
  or x−3; its guard on the anchor's row below, in the entrance's column; the row below into the
  zone's +0x404; the boat reach from the first water side), RMG-QUIRK-19 behind a boolean; the
  gates; `PlanInput` gained the road targets; the synthetic pack an invented shipyard and gate
  (`NoShipyard`, `NoGate`: the prototype draw's modulus 0).
- **Part 3** (worker 3; RMG-CON-017): the monoliths (`rmg_object_place_in_zone`, the channel
  index, the lists +0x14C0 and +0x14D0 in `Connected`; the guard below the anchor, a monolith's
  Border Guard after it is placed), RMG-QUIRK-26 and -9 behind booleans, each off half built and
  tested (-26: a one-way connection at channel j takes j + 1 for the other zone's entrance and
  this zone's exit, the index moves by 2; the cycle's last channel keeps one); step 6 ended
  (`step_end(6)`); the synthetic pack invented monoliths. **6LM10's self-connection:** no fault;
  the zone's list holds it twice, pass 2 makes each entry by monoliths with both ends in zone 13
  (`l1-4p-a`: 8 one-way monoliths back into their own zone, channels 2 and 3 used up): the
  ledger's open table, for the checkpoint.
- **Result:** step 6's draws and dump equal `phases.txt` on 25 of 25
  (`the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_6`, steps 5 and 6 in one pass; the
  plan's prefix checks kept); the property test runs steps 0 to 6. Left for T4d2 (RMG-STUB-1):
  `border_guard`, `monolith_border_guard` (with the joining run again and its 0x546154 draws), the
  carve's pending guard; the Keymaster colours +0xF5C and +0x1100 to thread.
- **Gates:** `h3-rmg` 100 % lines and regions; `h3-pack-rmg`'s tests 127 s in a debug build (one
  pass over the corpus 25 s, `xl2-8p-t4-islands` 55 % of it), 577 s under the local coverage.

## T4d2 — step 6's Border Guards, the six flags, the guard tables (2026-11-30, increment 4)

- **Sandbox:** a new chat; staged from the PC the oracle's set (68 files, 58 SHA-256 against
  `sync/staged-sums-2026-11-25.txt`, all equal); the VM restarted once (the setup's baseline lost:
  CI's green `master` stands for it); the session's server stopped once (worker 2 resumed from its
  transcript). Branch `shared/e14-t4d2`, `cross-lane` (decision 16).
- **Why the tents find no room** (the queue's first question): they don't lack room. The generator
  is `rmg_generate_and_write` 0x54BF60's stack object (0x14E0 bytes, ebp − 0x14EC); neither
  `rmg_generator_create` 0x537B10, `rmg_generator_base_init` 0x536070 nor the caller (the eight
  towns into +0xF24, the human flags into +0xED8) writes the Keymaster colour +0xF5C, whose only
  writes follow a placed tent. `rmg_border_guard_place` 0x540D60 seeks the tent prototype of that
  subtype, finds none and returns −1 at 0x540DBF (no object, mark or draw); step 10's
  `rmg_keymaster_generator_value` 0x534FA0 values a tent only while +0xF5C is its colour. Agreeing:
  T4d1's seven flagged oracle maps (no draw at 0x542A8F), the census (no tent nor Border Guard in
  any corpus map), the Heroes wiki's "Random Map" (players never see either). T4d1's "no room"
  reading corrected (ORACLE.md, the map's summary). **The user** (decision 17): RMG-QUIRK-27
  fix-optional (`faithful` no colour, `fixed` colours from 0); T4d2 kept whole, worker sub-agents.
  The monoliths' Border Guard still runs the joining again before its colour test: the one
  behaviour `faithful` reaches (no corpus case has a flagged monolith connection).
- **Worker 1** (`h3-rmg`, lane paths; RMG-CON-019): `border_guard` (the colour in `Objects`,
  `keymaster()` and the marks +0x1100 by tent prototype; a found tent without a guard prototype of
  its colour returns colour 0 with nothing placed, as read), the ring (only the 3×3's cells without
  an object marked, then the guard's cell back unmarked and kept free), the gates' two cells (when
  without an object, inline 0x542603 to 0x5427EE), the monoliths' guard (the joining again first;
  the five cells marked whatever they hold, unchecked), the carve's pending guard
  (`rmg_prototype_draw` 0x546154 over dirt, page 9, the colour: guards of the colour on page 4 or
  5 or allowing dirt). RMG-QUIRK-7's off half also for the monoliths (the same crossed keys).
  **RMG-QUIRK-8 read again:** a shipyard's tent goes to the connection's far zone generator, a
  template zone, never water (`rmg.txt` has no water zone terrain; step 2's water connections carry
  no flag): **the user retired it** (decision 18), no flag.
- **Worker 2** (`cross-lane`): the six flags at registry positions 62 to 67
  (`quirk.rmg.border_guard_both_sides`, `underground_wide_walled`, `roe_guard_walk`,
  `shipyard_sites_repeated`, `monolith_channels_shared`, `keymaster_colour_unset`; on in
  `faithful`, off in `strict-fixed`), RMG-STUB-2 closed; the guard tables (0x6823F0, 0x682408,
  0x682420, 0x682438) harvested into SoD's `[generator]` (`h3_formats::exe::rmg_data`,
  `GuardTables`, a table without six values refused), RMG-STUB-3 closed, `RMG_RULESET_HASH_VERSION`
  6. `faithful`'s core hash `0x810a2c4eb5a0373f` → `0x2f61a695365759ba`: 123 adventure replays
  re-recorded (only `ruleset_hash` moved; the 7 `strict-fixed` unchanged), `h3-server`'s
  `record.rs`, both bot reports regenerated (their `engine` lines: `core`, and `adventure`, stale
  on `master` at `9fc40eb6455ae78a`, now `8fd1f08c87914e35`). Inbox notes to the adventure, ai and
  server lanes.
- **Result:** step 6's draws and cells still equal the phase oracle on 25 of 25 (`m1-2p-ready`'s
  flagged connections unguarded by Border Guards in `faithful`, as the original); the placed guard,
  RMG-QUIRK-7's halves and RMG-QUIRK-27's off half by `h3-rmg`'s unit tests (129).
- **Gates:** the scoped verify `--with-original-data`: every gate but `check-lane` (a cross-lane
  branch; `--cross-lane` passes), coverage 100 % (506 s), original-data 1 804 s; `cargo check
  --workspace --all-targets`; the tests of `h3-content`, `h3-formats`, `h3-harvest`, `h3-pack-rmg`,
  `h3-server`, the adventure replays (release). `h3-pack-rmg`'s tests about 150 s in a debug build.

## T4e — step 7, the junction zones (2026-11-30, increment 4)

- **Sandbox:** a new chat; staged from the PC the oracle's set (67 files, 58 SHA-256 against
  `sync/staged-sums-2026-11-25.txt`, all equal); #1239 (T4d2) had merged. The setup's baseline
  stopped in its coverage gate after its tests passed (the disk at 9 GB free: `llvm-cov-target`
  removed; CI's green `master` stands for it). Branch `rmg/e14-t4e`, the lane's paths. No oracle
  run: `phases.txt` holds step 7 for the 7 cases that run it, and the port equalled it at once.
- **Read** (`scripts/exe.py`): step 7's loop in `rmg_generate_map` 0x549B6A to 0x549BA5 (per zone
  generator, type 3 by the template zone's +0x4, terrain +0xC not 8), `rmg_junction_zone_paths`
  0x5446A0 whole (the box, the reset of the zone's land cells' own cost and previous cell, the
  obstacles; the first passage point's flood; per later point of cost 1 to 30000 (`ja 0x7530`) the
  walk back unchecked to cost 0, the path, the flood), `rmg_junction_path_draw` 0x5443A0 whole (not
  step 6's lanes: one stack of points, the start p moving; M = min(L, size); the mark clamped, its
  3 × 3 clearing bit 26 only), `vector_length_int` 0x5FCEB0. The survey's §2.4 reading held.
- **Ported:** `h3-rmg`'s `junctions.rs` (RMG-OBS-001, -002), reusing step 6's cost flood; step 7
  is reported to the trace whether a junction zone ran or not (the oracle records it only where
  one did: the corpus test checks the other 18 draw nothing). `GenerateError::Junction` with
  `JunctionFault::Size` (`rand() % 0`, RMG-QUIRK-3) and `Outside` (a passage point or a walk back
  off the map, RMG-QUIRK-4: a point on the zone's water, whose cost step 7 does not reset, can lead
  back to a reset cell its flood never reached). Step 7's result is the map's return value
  (`Result::map`): no `?` the corpus cannot reach.
- **Result:** step 7's draws (68 to 492 a case at 0x5444B4) and cells equal the phase oracle on all
  7 corpus cases with a junction zone (`m2-2p`, `l1-4p-a`, `l1-6p-t3`, `l2-4p`, `l2-2p-c4-islands`,
  `xl1-4p-seed1`, `xl2-4p-seed0`) at the first run; 25 of 25 to step 7
  (`the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_7`, 37 s in a debug build).
- **RMG-QUIRK-1's form** (decision 11's question): with the model's own bytes steps 2 to 7 equal
  the oracle's on 23 of 25 (`l1-4p-b`, `xl2-4p-seed0` from step 2, as before); no step to 7 changes
  with a water zone's town type: `m2-4p`'s sixth water zone draws Stronghold for the oracle's Tower
  (the measured mask 187) and its steps 3 to 7 equal. The test pins it
  (`the_oracle_models_own_bytes_give_steps_2_to_7_on_all_but_two`, the same generations as before).
- **T4b's leftover typed** (RMG-QUIRK-4): `rmg_zones_lay_out` 0x53BDBE reads the colour of any zone
  with colour towns or castles by its position (zone +0x1C, skipped below 0), past the eight above
  7; start zones were refused already (T2c), a treasure or junction zone now is too
  (`PositionError::Outside`; `a_towns_colour_outside_the_positions_is_refused` keeps step 4's owner
  fault with a position below -1). RMG-ZON-001 said "a start zone": any zone, corrected.
- **Gates:** the scoped verify `--with-original-data`: the first run's coverage named three `?`s
  never failing (the walk's and the path's in `junction`, step 7's in `generate`): two unit tests
  through `junction`, the third folded into the return. `h3-rmg` 135 tests, `h3-pack-rmg` 40.

## Increment 4's checkpoint — the exit, increment 5's cut (2026-11-30, increment 4)

- **The exit, as checked:** (a) the catalog's 31 rules (RMG-TWN-001 to -005, RMG-OBJ-009 to -011,
  RMG-CON-001 to -021, RMG-OBS-001, -002) `implemented`, each named by a test; (b) on the 25
  corpus cases in `faithful` the draws and dumps after steps 1 to 7 equal `phases.txt`'s (step 7
  in the 7 that run it), in CI; (c) the ledger's entries of steps 4 to 7 confirmed by (b) or
  re-read (RMG-QUIRK-5, -7, -9, -10, -11's guards, -13, -19, -23's towns, -25's fix, -26, -27 on
  their flags, both halves tested; -3's and -4's cases typed; -8 retired); (d)
  `arbitrary_settings_never_panic` through step 7; (e) T4a's items read.
- **The user** (decision 19): increment 4 closed; increment 5 cut into T5a to T5e as proposed;
  RMG-QUIRK-1's form provisional until step 10 (its water treasure guards are the first reader);
  RMG-QUIRK-25's fix kept as designed. The ledger's eight open items, asked one by one with their
  consequences: harmless, no flag — the lane's end short of an off-map point, the walls' no-op
  second pass, the seal from a water zone's flood, the seal's third-zone land, 6LM10's
  self-connection (a template data quirk); deferred — bit 27 lost on water of no zone beside a wall
  (increment 6), the cost-1 cell carved again (T5b, step 9), the enclosed free pockets (increment
  7's census). Docs only.

## T5a — the pile ring, read (2026-12-01, increment 5)

- **Sandbox:** a new chat; staged from the PC the oracle's set (64 files: the 58 of
  `sync/staged-sums-2026-11-25.txt`, all equal, SoD's three tables, Complete's two generated maps,
  the sums file); the PC's repo folder two commits behind GitHub. The user chose T5a, T5b and T5c
  for the session, with worker sub-agents, T5c's harvest `cross-lane`. The VM restarted twice (the
  setup's baseline lost in its tests; CI's green `master` stands for it). One oracle run,
  `corpus --phases`: 25 of 25 as `phases.txt` (one case again after a display error), the whole
  logs kept in `clients/out/rmg/` for the workers. Branch `rmg/e14-t5ab` (T5a and T5b), the lane's
  paths and the ai lane's inbox.
- **Worker 1** (code reading only, beside worker 2): `rmg_pile_bounds_compute` 0x535DF0 and
  `rmg_pile_outline_trace` 0x535EE0 whole, and the ring's users (`rmg_pile_guard_place`,
  `rmg_pile_site_fits`, `rmg_pile_fits_at`, `rmg_pile_build`, `rmg_pile_object_add`). A pile cell
  is free with +0x28 bit 22 clear, bits 25 and 27 set and no rock (the pile's own map only); the
  walk, run once while +0x38 is empty, starts above the first non-free cell (rows), turns right,
  straight, left, back over the orthogonal steps of `rmg_neighbours`, enters free or off-map cells
  and stops back at the start: clockwise round the 8-connected group of that cell, a cell in a
  one-cell notch listed up to 4 times; enclosed pockets and other groups are not listed (a
  simulation of 250 000 groups: no endless loop, no miss). The ring lies in cells 0 to 15 (bodies
  in 3 to 12, the guard's marks 1 to 14); every template's blocked cells are one 8-connected group
  in both `objects.txt`. **`rmg_map_outline_clear` refuses nothing the ring needs** (never empty
  there; an all-open ring passes). TRS-003 (the anchors), -006 (the guard drawn from the ring's
  marked cells, repeats included; the ring traced again; bit 23), -007 (the way in a bit-23 ring
  cell open on the map, OBJ-011's arc test) rewritten; -004, -005, -008 unchanged. Three quirk
  candidates into the ledger's open table (the repeats weigh the guard's draw; the repeats can
  refuse an offset; the way in has no zone test); faults of other data under RMG-QUIRK-3 and -4.
  `map.toml` (six summaries, 0x54D330), `structs.toml` (+0x38).

## T5b — steps 8 and 9, the mines (2026-12-01, increment 5)

- **Worker 2, step 8** (`mines.rs`, RMG-MIN-001 to -006): `rmg_mines_place` 0x545F60,
  `rmg_zone_mines_by_density` 0x545E60, `rmg_mine_place` 0x545990, `rmg_mine_site_place` 0x545580;
  the mine, its guard and resources created inline as the original does (none of T5c's generator
  machinery; `Shape::on_terrain`, `Objects::outline_of`). The guard values 1500, 7000, 3500 are the
  code's immediates and stay code constants (a harvest is `h3-harvest`'s, T5c). Read: no page 4/5
  exception in the mine's terrain test; a failed first try near the town ends that resource; the
  object distance at the anchor; a nearer town distance resets the running bests; 0x5166E0
  `bitset10_test`. **Quirk candidate:** `rmg_mine_place` keeps reading the last mine prototype's
  template (SoD's 3-wide sulfur mine): every case reaches it (with the drawn mine's own width every
  case diverged at its first mine wider than 3). The corpus places 830 mines, 424 guards, 1 167
  resources; step 8's draws and cells equal on 25 of 25.
- **Worker 3, step 9** (RMG-CON-022): the towns counted by zone generator (`TownCounts`, +0xF60
  and +0xF64; read only by step 10's creature, dwelling and seer hut values 0x534310, 0x5347F0,
  0x534AF0; the dumps hold no count, step 10's oracle checks them first), then step 6's joining
  again (`plan::rejoin`; `join` takes the zone generators and objects, step 6 unchanged). Draws
  (none) and cells equal on 25 of 25 to step 9. **The cost-1 cell** (decision 19's deferred item)
  measured: every carve's walk ends at a cost-1 cell beside the joined region, which the new flood
  leaves at 1; reached in every case and in step 6's joining too (242 of 1 341 carves; step 9 489
  of 1 507); a second carve walks that one cell: no cell, object or draw changes, only costs and
  back-links (519 cells left at cost 1 after step 9, which step 14 resets). A fix in step 9 alone:
  the same draws, 18 cells in 4 cases; in every joining: the stream diverges in 6 cases. **Quirk
  candidate:** a zone of town type −1 adds its count to the total twice and to no type (29
  template zones; 4 corpus cases), gameplay-altering for step 10's values. The 0x542B00 re-join and
  step 9 across pending Border Guards: unit and property tests only (no corpus case).
- **Gates:** `h3-rmg` at 100 %; the corpus tests 129.5 s before, 138.4 s after (debug). The scoped
  verify passed every step; its `original-data` step was stopped at `h3-sim`'s example after 59
  minutes (the computer player on 160 maps since E31 T2j: the ai lane's inbox, `TRAPS.md`), the
  lane's own `original_data` check run directly: passed.

## T5c — the object generators (2026-12-01, increment 5)

- **Branch** `shared/e14-t5c`, `cross-lane` (the user's yes, 2026-12-01: `h3-formats`,
  `h3-harvest`, `h3-content`, `packs/`, the adventure replays, `h3-server`'s pin, the bot reports),
  stacked on `rmg/e14-t5ab` (#1268, merged during the task; `master` merged in).
- **Worker 4** (RMG-OBJ-001 to -008): `h3_formats::exe::rmg_generators` harvests the 126 generators
  by running `rmg_object_generators_create` 0x538B10 and its five constructors over their operands
  (every number there is an instruction's immediate; an unexpected instruction, call or record
  shape refused): equal to survey §2.1's table. Into SoD's `[generator]`: the generator list (kind,
  type, subtype, value, density; amount, level or spell levels and schools), `reward_budget`
  (0x6824E0), `reward_rounding` 50, 12, 5 (0x5342A1, 0x5342CB, 0x5342EF), `seer_reward_offset`
  4000 (0x534B70), `reward_creatures` 118 / 145 (0x538BBC, 0x53A4CE), `dwelling_subtypes` 58 / 80
  (0x539786, 0x539790), `prison_heroes` 128 / 145 (0x54B112, 0x54B14A), `dwelling_creatures`
  (0x63D570, 80). No text source holds them: `h3-harvest --check` guards them. `h3-rmg`'s
  `generators.rs`: the generators built after the prototypes (no draw; `GeneratedMap.generators`),
  each kind's value for a zone (the towns' share from step 9's count) and its creation (Pandora's
  Box, the prison's hero, the scroll's spell, the seer hut; `create` unused until step 10).
  RMG-QUIRK-18's flag `quirk.rmg.neutral_town_value` at position 68 (the Troll's reward 15 360 in
  `faithful`, −1 in `strict-fixed`). **Quirk candidate:** a creature reward's count is the
  level's budget over the AI value, 0 for the Azure and Crystal Dragons (27 000 / AI): rewards of
  0 dragons, valued 0 (a seer hut's −1333).
- **The user** (decision 20, asked one by one): the towns' count RMG-QUIRK-28 fix-optional; the
  stale mine template and the cost-1 cell harmless; the 0 dragons deferred to T5d.
- **Worker 5:** RMG-QUIRK-28's flag `quirk.rmg.town_count_by_zone` at position 69 (`strict-fixed`:
  each town placed in steps 4 and 5 once in all and once under its own object's type), both sides
  tested, unconfirmed until step 10's oracle reads the counts; the ledger's rows moved. The one
  re-hash: `RMG_RULESET_HASH_VERSION` 7; `faithful`'s core hash `0x2f61a695365759ba` →
  `0x7cb49b851afd2cea` (`strict-fixed`'s `0x0bd901a144728cc7` unchanged); 138 adventure replays
  re-recorded from their commands (release), 131 changed on their `ruleset_hash` line only;
  `h3-server`'s `record.rs` pin; both bot reports' `core` lines. The branch's diff outside the
  hash strings: the pin alone. Inbox notes to the adventure, ai and server lanes.
- **Gates:** `check-lane --cross-lane`, `cargo check --workspace --all-targets`; the scoped verify
  without `--with-original-data` (`TRAPS.md`): every step but `check-lane` (cross-lane), coverage
  100 %; `h3-harvest`'s and `h3-pack-rmg`'s `original_data` run directly: passed; the tests of
  `h3-content`, `h3-formats`, `h3-harvest`, `h3-pack-rmg` (41), `h3-rmg` (150), `h3-server`,
  `h3-cli` (the golden replays).

## T5d — step 10's piles (2026-12-01, increment 5)

- **Sandbox:** a new chat; staged from the PC the oracle's set (67 files: the 58 of
  `sync/staged-sums-2026-11-25.txt`, all equal, SoD's three tables, `games/` (3), Complete's two
  generated maps, the sums file) and ERA's `CHANGELOG.md`; the PC's repo folder 46 commits behind
  GitHub. The VM restarted once during the setup's baseline (lost; CI's `master` stands for it, red
  on the adventure lane's `h3-map` view property, in its inbox). One oracle run, `corpus --phases`:
  25 of 25 as `phases.txt`, the whole logs kept for the workers. The user chose T5d then T5e with
  workers, the flags at T5e (decision 21). Branch `rmg/e14-t5d`, the lane's paths and the
  adventure lane's inbox.
- **Worker 1** (`choose.rs`, RMG-TRS-004, -005): `rmg_object_choose`; per candidate, in order: the
  object settings (unless any type), the constant test (unless asked), the map then the zone count
  against the harvested limits, the value (below 0 refused whatever the least, then the bounds), the
  prototype draw 0x546154, the footprint (flag 1), the density filter; then the weight draw
  0x546489 and the creation's own draws. The survey's "running best" corrected: B is the density
  that last emptied the list (from 0; a reset when B < 3d/4), a candidate refused when d < 3B/4.
  RMG-QUIRK-3's divisor 0 and modulus 0 and an RMG-QUIRK-4 negative density typed
  (`ObjectFault::Density`, `Weight`).
- **Worker 2** (`pile.rs`, RMG-TRS-002, -003, -006's ring, -012): the pile's 16 × 16 map, the
  target 0x546771 (only when high > low), the fill (the first object placed untested, no position
  draw; each later one 0x535B31 over the sites listed per object, per neighbour of its entrance
  from the last index down; the null counter restarts after a failed addition), the site test
  (bit 22), the box, the ring as T5a read it, the release (a prison frees its hero). The fill's
  endless loop over objects without a cell ends at 256 objects (`ObjectFault::PileFull`,
  RMG-QUIRK-4). A candidate: a pile totalling 0 keeps its objects.
- **Worker 3** (`treasures.rs`, RMG-TRS-006's guard, -007, -008; `rmg_pile_build` whole): the
  monster (0x540C61, 0x540CCE, 0x540CD8), the guard cell 0x5353B9, the offsets (rows outer; the
  centre (least + greatest + 1) / 2; the distance unsigned against the greatest so far from r), the
  fit (footprints, the guard's 3 × 3, the way in, the outline, the box), the farthest offset
  0x5472F0, the commit; tents and quest artifacts report a hook (`Placement.hooks`) without
  drawing. RMG-QUIRK-20 read as changing nothing (both boxes' greatest + 1, 0x53BC40). A candidate:
  the guard's freed cells shifted by the last treasure's entrance (0x535405).
- **Worker 4** (the band loop, RMG-TRS-001, wired after step 9): equal to the phase oracle at the
  first run, no divergence fixed: 6 cases without a hook (`s1-2p`, `s1-2p-c1-islands`, `l1-4p-c`,
  `s1-3p-2sm2i2`, `s1-2p-2sm0k`, `s1-1p-c1-2sm0k`) draws and cells to step 10; the 19 others draws
  up to their first hook, a quest artifact's seer hut each (the oracle's next draw 0x54B511), held
  in CI by the corpus test's `HOOKED` table (count and digest). `Trace::hook` (a default no-op on
  ADR-0029 point 8's seam); `GeneratedMap.treasured`; step 10's prisons' heroes banned; +0xF58 and
  +0x10B4 0 through step 10. **RMG-QUIRK-28 confirmed:** with the towns placed counted 6 cases
  differ before their first hook. RMG-STUB-1 steps 11 to 15, RMG-STUB-4 step 10's hooks.
  `h3-pack-rmg`'s tests 150 s → 198 s (debug), the local coverage step 729 s (577 s at T4d1).
- **Worker 5** (measurement, not committed): each candidate counted on the corpus before each
  case's first hook (1 603 piles, 490 guarded) and 200 port-only runs (10 411, 3 254); the numbers
  in the ledger.
- **The user** (decision 22, one by one): RMG-QUIRK-29 (the guard's shift) and -30 (the way in
  from another zone) fix-optional, flags at T5e; RMG-QUIRK-20 retired; harmless, no flag: the
  ring's repeats in the guard's draw and in the outline test, the 0-dragon rewards, a pile
  totalling 0.

## T5e — step 10's hooks, the flags, the re-hash (2026-12-01, increment 5)

- **Branch** `shared/e14-t5e` (`cross-lane`, decisions 21, 22), stacked on T5d's `rmg/e14-t5d`
  and rebased `--onto origin/master` once #1286 was squash-merged.
- **Worker 6** (RMG-TRS-009 to -011): the quest artifact's seer hut (`rmg_seer_hut_place`: the
  quest drawn 0x54B511; one key per zone generator in order, 0x54B366 one hop away, else 0x54B382,
  the source and unreachable zones too; the pile's offset 0x5472F0 in the first zone by key that
  takes it; junctions, water and keys above 2000 skipped; a pile committed in a hook runs its own
  hooks depth first), the removal (`rmg_generator_remove_object`; `map.toml`'s summary corrected:
  the distance reset on every cell the object was listed on), the Keymaster's Tents' guarded piles
  in `strict-fixed` (unit-tested: success, no Border Guard prototype, a fill of 0, no near zone, a
  tent on a cell of no zone). **25 of 25 equal the phase oracle to step 10**, draws and cells, at
  the first run: 121 quest artifacts in 19 cases, 120 huts placed, one replaced (`xl1-6p-c2`, a
  Shrine of 2 466 to 3 699); the huts blocked in `xl1-6p-c2` and `xl2-8p-t4-islands`. The seer
  state (+0xF58, +0x10B4, +0x1024) moved into `Objects`; `quest_artifacts(core)`; `Treasured`'s
  `seers` and `border_guards`. RMG-STUB-4 closed; `Trace::hook` and `HOOKED` removed. The
  replacements' least v on the corpus 2 466; an ask admits a 0-count reward only at v 0 (a seer hut
  whose creature reward is worth 1 999 to 2 001): none on the corpus. **RMG-QUIRK-1:** with the
  model's own bytes steps 2 to 10 equal on 23 of 25 (`l1-4p-b`, `xl2-4p-seed0` from step 2); step
  10 reads a water zone's +0x8 (creature rewards, dwellings, seer creature values) but no draw
  depends on it (−1 to 8 give the same step 10 on 25 of 25: no prototype of types 6, 17 or 83 on
  water); `the_oracle_models_own_bytes_give_steps_2_to_10_on_all_but_two`. Two candidates (a
  removed quest artifact counted out under 5; a hut that blocks the huts and fails gets no
  replacement).
- **The user** (decision 23): both harmless, no flag.
- **Worker 7** (the flags, the one re-hash): `quirk.rmg.pile_unguarded` 70 (RMG-QUIRK-15:
  `strict-fixed` releases the pile, as one whose guard finds no cell), `quirk.rmg.pile_guard_shift`
  71 (RMG-QUIRK-29: offsets (0, 0); a Keymaster's Border Guard too), `quirk.rmg.pile_way_in_other_zone`
  72 (RMG-QUIRK-30: the way in in the pile's zone); both sides unit-tested; with the three off the
  corpus equals to step 9 and differs at step 10 in 22 cases (one flag at a time: 1, 20, 11;
  `the_corpus_with_the_piles_fixed_differs_from_step_10_on`, about 56 s in a debug build); the
  property test runs the three fixed sides. `RMG_RULESET_HASH_VERSION` stays 7 (the part's hash
  holds no flag). `faithful`'s core hash `0x7cb49b851afd2cea` → `0xcc3e7f05f5f9ac47`
  (`strict-fixed`'s `0x0bd901a144728cc7` unchanged); 138 adventure replays re-recorded from their
  commands (release), 131 changed on their `ruleset_hash` line only; `h3-server`'s `record.rs` pin;
  both bot reports' `core` lines; T5c's inbox notes in the adventure, ai and server lanes replaced.
- **Gates:** `check-lane --cross-lane`, `cargo check --workspace --all-targets`; the tests of
  `h3-rmg` (218), `h3-content`, `h3-pack-rmg` (42), `h3-harvest`, `h3-server`, `h3-cli`;
  `h3-harvest --check` and the `original_data` examples of `h3-harvest` and `h3-pack-rmg`; the
  scoped verify: every step but `check-lane` (cross-lane), coverage 100 % (844 s locally). CI's
  coverage job took 44 min on T5d's #1286 (the cap 60).

## Increment 5's checkpoint (2026-12-01)

- **Exit (a) to (e):** (a) the 27 rules (OBJ-001 to -008, MIN-001 to -006, CON-022, TRS-001 to
  -012) in the catalog, each with a `covers:` test; (b) steps 8 to 10 equal the phase oracle on 25
  of 25 (draws and cells); (c) RMG-QUIRK-3's density cases typed, -15, -18, -28, -29, -30 flagged
  with both sides tested, -20 retired; (d) the property test over arbitrary settings, seeds and the
  packs' tables runs steps 8 to 10 in both profiles; (e) the pile ring read (T5a).
- **The user** (decision 24): increment 5 closed; RMG-QUIRK-1's form final (the model's own
  bytes); RMG-QUIRK-15's fixed side the pile not placed; increment 6 refined in a later session.

## Increment 6's refinement (2026-12-01, decision 25)

- **Sandbox:** a new chat; staged from the PC the oracle's set (67 files: the 58 of
  `sync/staged-sums-2026-11-25.txt`, all equal, SoD's three tables, `games/` (3), Complete's two
  generated maps, the sums file) and ERA's `CHANGELOG.md`; the PC's repo folder 16 commits behind
  GitHub; #1291 (T5e) had merged.
- **The proposal** (from survey §3.2.11, §3.2.12, §3.2.14, §3.2.15, the ledger, `map.toml`'s sizes
  and `phases.txt`'s draws per step): steps 11 to 13 about 6.4 kB of code (11 of the 25 cases run
  step 11, all 25 step 13, 142 to 3 940 draws), the painter and step 14 about 6.7 kB (115 to
  2 998 draws), step 15 and the teams about 5 kB (step 15 draws in 17 cases, up to 224 410 in
  `xl1-4p-seed1`; the `write` phase 4 to 8 in the 7 team cases). Each task ends at a step the
  phase oracle dumps. The depth grid reads the prototypes' passable and visible masks only
  (`map.toml`), no graphics: nothing to harvest from the pictures.
- **The user's answers:** four tasks, T6a to T6d, as proposed; this session the cut, T6a and T6b;
  E18's audit rows in passing, the rest at increment 7. The flags at T6d's one re-hash, as
  decision 21's pattern.

## T6a — the depth grid, the river strokes, bit 27 on walled water, the gates (2026-12-01)

- **Worker 1** (code reading only, `scripts/exe.py`): `rmg_prototype_depth_grid` 0x532E40 read whole
  (per footprint column leftward, rows upward: a running value from the passable mask, reset by a
  passable cell to the left neighbour's depth when that one is blocked; stored for the visible
  cells; the overlay byte +0x28 starts it at 0 and keeps it), `rmg_obstacle_score` 0x536BC0 whole
  (the depths compared only where a visible passable cell of the candidate lies on another object's
  blocked cell; both orders on one object: −5000; **the Overlap column never read**, 0x536D34), the
  river courses' paint-back (`rmg_river_to_source` 0x548500, `rmg_river_to_mouth` 0x548DF0, the
  river view's set 0x532520: one painter per course after its flood's draws, one stroke, the delta's
  extra cell; every river cell bit 31, so a later lower course never ends on an earlier river;
  **a dry flood paints from a refused end**, 0x54887A, 0x5492A7). Survey §2.1, §2.3, §2.4, §2.5,
  §2.7.4, §3.2 (OBS-006, RDR-008, RDR-010, §3.2.15) and `map.toml` (0x532E40 read; three new sites);
  `structs.toml`'s three stale fields corrected.
- **The deferred candidate** (decision 19): step 13's score reads bit 27, so a rock's or reef's
  blocking cell (`rand_trn.txt` rows 147, 161 allow water) may stand on the sea ring a wall took the
  bit from; the step's last pass gives it back to a cell left uncovered. Steps 11 (level 1 only) and
  12 do not read it.
- **The wog lane's check:** SoD's gates draw one prototype for both ends and test neither end's land;
  never with SoD's one gate line; the port as SoD (`plan/connect.rs` `by_gate`); the answer in the wog
  lane's inbox.
- **The user's classes** (decision 26): the Overlap values are RMG-QUIRK-21's sixth item; the bit-27
  ring measured in T6b; the dry flood measured at T6d; four harmless.

## T6b — steps 11 to 13: the rock underground, the shores, the obstacles (2026-12-01)

- **Sandbox:** the VM restarted twice in the session (the setup's baseline lost after its tests had
  passed, before coverage; CI's `master` stands for it, red only on `h3-sim`'s
  `the_env_plays_the_town_map_to_its_end_of_days`, in the ai and battle lanes' inboxes). One oracle
  run, `corpus --phases`, in two parts (the VM cut the first after 16 cases; the other 9 with
  `--only`): 25 of 25 as `phases.txt`, the whole logs and dumps kept for the workers. The main
  clone switched to the branch after T6a (one target dir: the disk).
- **Worker 2** (`rock.rs`; RMG-TER-004, RMG-OBS-003): step 11 (`rmg_underground_rock_paint`
  0x5439E0, two levels only) paints the underground's cells left for obstacles (free, not kept free,
  no entrance, not rock) rock, one rectangle a cell, then per level-1 zone generator its rock cells
  kept free or under an object its terrain, the painter flushed to the first such zone's terrain at
  once; each cell tested on the map as painted so far. Step 12 (`rmg_map_shores_mark` 0x531310)
  marks land beside water (bit 21). Equal at the first run: the 8 two-level cases' step 11 (2 892 to
  45 701 draws), every case's step 12 dump. Survey §1.5's row and §2.4 corrected (the test is free,
  not kept free, no entrance, not rock; the first level-1 zone's flush). `h3-pack-rmg`'s tests 230 s
  before, 244 s after.
- **Worker 3** (`obstacles.rs`; RMG-OBS-004 to -007): step 13 whole (`rmg_obstacles_fill` 0x537970,
  `rmg_obstacle_fill_from` 0x5373A0, `rmg_obstacle_score` 0x536BC0, the depth grid 0x532E40, the
  weight draw 0x5376AA); the 45 types a const table at 0x6408EC; each prototype's row and depth grid
  computed up front. **Equal on 25 of 25 at the first run** (142 to 3 940 draws). A first straight
  port cost 55 s per debug corpus pass; three exact shortcuts (the score's −5000 refusals and the
  lands summed before its flags; prototypes whose +0x14 refuses the popped cell's land dropped; the
  flags as bit sets, pass 2 over the flagged cells only) brought it to 15.8 s: `h3-pack-rmg`'s tests
  238 s before, 302 s after. RMG-QUIRK-21's sixth item: off, the store at 0x536D34 skipped (a
  blocking cell keeps flags 2 and 4: its Overlap value, its depth compared;
  `the_overlap_column_is_read_only_with_the_cosmetic_flag_off`). Survey corrections: with no bit-26
  cell the final pass does not run; the final pass makes cells kept free (27 set, 26 cleared); the
  format tests refuse nothing (`rmg_objects_read` filtered the types before); the start cell and a
  pending guard's keep bit 26; anchors may lie right of or below the map (tens a case, the oracle's
  too: increment 7's writer, `TRAPS.md`).
- **The bit-27 sea ring measured** (decision 26): the corpus 161 of 34 209 obstacles in 9 cases on
  250 of 3 751 ring cells, 3 seas split (`m2-4p` 1 799 cells into 1 613, 169 and 2); 98 port-only
  runs 9 seas split in 7 runs, 3 cutting off 10 cells or more. **The user:** RMG-QUIRK-31,
  fix-optional, its own flag at T6d (decision 27).


## T6c — the road and river painter, step 14 (2026-12-02)

- **Sandbox:** a new chat; staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`;
  58 sums checked) before the PC went offline. The setup's baseline passed every gate through
  `test` (`h3-sim`'s town-map test included) and was stopped in coverage (CI's run on `master`
  stands for it). One oracle run, `corpus --phases` with a 1.6 GB ballast (the 32-bit disk check):
  25 of 25 as `phases.txt`, the whole logs and dumps kept for the workers. Two workers, one at a
  time, on `rmg/e14-t6c`.
- **Worker 1** (`strokes.rs`; RMG-RDR-010 to -014): the game's road and river painter, both sets
  (road 17 pictures 0x6411AC, river 13 0x641140; consts, code), both views (road: type +0x24 bits
  26–29, picture +0x28 bits 0–7, flips 19 and 20; river: type +0x24 bits 14–17, picture bits 18–25,
  flips +0x28 bits 17 and 18, bit 29 with a type, and with a picture written bit 31 on the clipped
  3 × 3 and bit 30 cleared on the clipped 5 × 5's riverless cells). `Stroke::new` visits its start,
  `Stroke::to` walks from the target back; a point off the level is `StrokeFault::OffMap` (the
  original's unsigned line runs about 2³² cells, T6d's dry flood). RMG-QUIRK-21's third item both
  ways (`the_right_column_is_fitted_whole_only_with_the_cosmetic_flag_off`). 12 tests, the file at
  100 %. Checked against the oracle's dumps (a script, not committed): every road cell after steps
  14 and 15 (10 476) and every river cell after step 15 (2 080) of the 25 cases has the shape and
  flips the rule gives; no road or river bit before its step. Survey corrections: the river view's
  marks come only with slot 1 (a picture), slot 2 writes bit 29 alone; the dry flood's stroke from
  (−1, −1) is not a staircase.
- **Worker 2** (`roads.rs`; RMG-RDR-001 to -004): step 14 as read, **equal on 25 of 25 at the first
  run** (115 to 2 998 draws a case). The flood: a cell queued again each time its cost falls, a
  taken entry expanded at the cell's current cost, ties first in first out, the neighbours from
  `rmg_neighbours`' last to its first; the object tests read the cell's first object on entrances
  only; the jumps go to the far monolith's anchor (+8) unrefused. The walk back makes a new
  painter per straight run (not a stroke), so two monoliths of one row or column get one straight
  road between them. No road target: the original reads a null pointer (`RoadFault`, a new
  `GenerateError::Roads`); two synthetic tests whose templates place no town got one
  (`with_town`). The monolith lists' indices (step 6) need no renumbering: step 10 removes only
  objects it placed, all after them. Two exact shortcuts (the cells' refusals once per step; a
  bucket queue with stale entries skipped, the same order and writes) took step 14 from 3.3 s to
  0.95 s of a 69 s debug corpus pass; `h3-pack-rmg`'s tests 339 s on this VM before, 323 to 411 s
  after (±40 s run to run). 10 tests, the file at 100 %.
- **Decision 28** (the user, one by one): the jumps' landing and straight runs join RMG-QUIRK-17;
  the river marks measured at T6d; harmless: the picture read unchecked, the first-object test; no
  road target the port's error.

## The corpus tests' time (2026-12-02)

The inbox's item, due before T6d: CI's coverage job took 55.8 of its 60 minutes on #1311 (T6c).
One session, no worker; no oracle run (the corpus's digests are committed).

- **Where CI's time went** (the coverage job's log, each test binary's `finished in`): `h3_map`
  1 168.8 s on `master` after T6b (5591a0d) and 1 284.3 s on #1311, the job's largest binary
  (its view and play property tests: `town_views_move_as_the_events_say` ends at 1 284 s; the
  adventure lane's inbox); `h3_pack_rmg` 408.6 s and 769.0 s; `h3_cli`, `h3_sim`, `h3_protocol`,
  `h3_battle` 85 to 255 s each. Within `h3_pack_rmg` the tests ran on four threads in name order;
  six of them generated all 25 cases to step 14 whatever they checked (the templates' at step 0,
  the layout's at 1, the water zones' at 2, the piles' to 10, the own bytes' to 13), each about
  385 s under coverage on #1311.
- **One corpus pass alone** (a per-step clock, debug, scratch): 46.2 s; step 6 15.5 s
  (`xl2-8p-t4-islands` 10.2 s), step 13 13.3 s, step 10 7.8 s, step 3 4.7 s, step 8 1.7 s, step 11
  1.0 s, step 14 0.7 s, the rest under 0.5 s each; by case `xl2-8p-t4-islands` 14.7 s, the four
  islands cases 20.6 s, the 21 on land 25.6 s.
- **The change:** `h3-rmg`'s `Trace` gets `stop_after` (none by default: play runs every step) and
  `generate` returns `GenerateError::Stopped { step }` after that step's end (one helper,
  `Stream::end`, after each of the 15); ADR-0029 point 8's seam otherwise as it was. In
  `h3-pack-rmg` the test trace `Phases` stops where asked, keeps the cells and zone generators of
  that step and records the kinds of step 2's zones it was asked for. The layout test stops after
  step 1, the water zones' after 2, the borders test's `faithful` half after 5 (133 and 225 cells,
  no town, as at the end), the piles' after 10. The own-bytes test runs only the 9 cases whose
  measured bytes differ from the model's (`m2-2p`, `m2-4p`, `m2-3p-c2-islands`, `l1-4p-a`,
  `l1-4p-b`, `l1-4p-c`, `l2-2p-c4-islands`, `xl2-4p-seed0`, `m1-2p-ready`), to step 13: the 16
  others get the same answers to the same asks and generate as the phase oracle's test does, which
  now checks the kinds asked against `zones.txt`'s (equal in all 25). The templates' test is gone:
  its checks, the water test's template-zone count and the own-bytes test's prototypes-on-water
  check join the phase oracle's test, which runs as two:
  `the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_14` (the 21 on land: 6 junction zones, 5
  two-level, 89 quest artifacts, 88 seer huts, `xl1-6p-c2` blocked) and
  `the_islands_draw_and_dump_as_the_phase_oracle_to_step_14` (the 4 on islands: 1, 3, 32, 32,
  `xl2-8p-t4-islands`; the sums as before). A new test stops `s1-2p` after
  each of the 15 steps.
- **Result** (debug, two threads, one VM): `h3-pack-rmg`'s tests 242.6 s before, 129.6 s after
  (the piles' test 43.6 s, the land half 35.2 s, the islands' 24.4 s, own bytes 21.0 s, borders
  12.1 s; the property test 51 to 92 s across three runs, its settings drawn anew each run). CI's
  coverage job on #1314: `h3_pack_rmg` 377.6 s (808.2 s on `master` after T6c, cc0f1f0), its last
  test the property test (at 377.6 s; the piles' ended at 284.4 s, the own bytes' at 311.1 s); the
  job 49.0 minutes (`master`'s 50.7), `h3_map` 1 304.5 s (1 102.5 s on `master`: runner variance).
- **Decision 29** (the user): T6d cut after step 15, into T6d1 (step 15 and the two measurements)
  and T6d2 (the teams' draw, the flags and the re-hash, the increment's exit).

## T6d1 — step 15, the rivers (2026-12-02)

- **Sandbox:** a new chat; staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`;
  58 sums checked). The setup's baseline ran the light gates (CI's fingerprint on `master`'s
  code). The harness first: `xdd.c` section 10 logs the 0x30 bytes just past the generator's
  cells at step 15's first call (`rmg1.memory`'s `past 15 <n> <hex>`, `readable`-guarded), the
  cell RMG-QUIRK-2's bound reads. One oracle run, `corpus --phases` (no ballast needed: the free
  bytes 0.96 GiB modulo 4 GiB): 25 of 25 as `kept.txt` and `phases.txt`; the past bytes all zero
  on the 10 L and XL cases (their cell arrays are blocks of their own), a heap header from +0xC to
  +0x1F on the 15 S and M ones (`37310000 4?007500 00000000 FFFFFFFF FFFF0000`, the `?` 3, 4, 6, 9
  by size and levels). One worker on `rmg/e14-t6d1`.
- **The worker** (`rivers.rs`, `rivers/tests.rs`; RMG-RDR-005 to -009): step 15 as read, **equal
  on 25 of 25 at the first run** (15 cases draw in it, 53 to 224 410 draws; 15 deltas placed;
  the brief's "17" counted the `generated`, `write` and `end` lines). The floods' queue a heap on
  (cost, order queued), checked against a literal copy of the original's sorted vectors on 300
  random maps; stale entries expanded with their draws as the original does. Step 15 0.16 s of
  a debug corpus pass (step 14 0.82 s in the same pass). `GenerateError::Rivers(RiverFault)`;
  the delta-site test reads a cell's land (+0x24) and entrance bit (+0x28 bit 22), not its
  objects: the model's cell past the array is `PAST = [0, 0]` (both words zero on all 25).
  RMG-QUIRK-2 measured: past reads 21 on the corpus and 158 in 200 port-only runs, none deciding;
  next-row reads 2 769 and 26 465, deciding no site on the corpus and 4 in 3 port-only runs (an
  extra direction bit on border cells, draws and rivers unchanged); behind `RiverInput::
  delta_bound` (true until T6d2's flag). RMG-QUIRK-21's fourth item: off, a course refuses a cell
  holding an object unless it carries the course's target bit (a source's cell lies under its
  lake or mountain), the wheel's own seeds untested. The two corpus tests renamed `…_to_step_15`,
  the `s1-2p` stop test 0 to 15. 12 tests; the scoped verify passed every step (coverage 457 s,
  `rivers.rs` 100 %). Survey corrections: the delta-site test reads the entrance bit, not the
  objects; the lower course's three seeds are taken third, second, first; the delta-site refusal
  comes after the draw and refuses moving away from the water (a site is entered from inland or
  its sides); stale queue entries draw too.
- **The measurements** (`faithful`, the corpus and 200 port-only runs; the numbers in the
  ledger): the dry flood (upper courses never dry; lower 8 of 65 and 70 of 580, the bit on the
  last cell in 0 and 5: 4 a seed on an earlier river, 1 a refused cell, the original's walk
  before the cells, a crash; e.g. XL, two levels, 1 human and 7 computers, no water, seed
  84 677 005); the river marks (0 of 2 080 and 4 of 16 399 river cells typed without a picture,
  no effect measured). Not classified, noted: deltas placed with no placement test, some
  anchored off the map (passable decorations; increment 7's writer, `TRAPS.md`); rivers start
  under the Water Wheel (RMG-QUIRK-21's fourth item); the floods' 16-bit cost never capped.
- **Decision 30** (the user, one by one): the dry flood joins RMG-QUIRK-4; the river marks join
  RMG-QUIRK-21 as its seventh item (the runner: `strict-fixed`'s `Brush::visit` marks every river
  cell it visits, `the_river_view_marks_its_surroundings` both ways); the left-border delta's
  stroke under RMG-QUIRK-2, a typed error in `faithful`.

## T6d2 — the teams' draw, the flags, the re-hash (2026-12-02)

- **Sandbox:** a new chat; staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`;
  58 sums checked; no oracle run needed). The setup's baseline passed every gate through `test`,
  stopped in coverage (CI's `master` stands for it). The user kept T6d2 whole (asked: cut after the
  draw, or flags first). Branches: `rmg/e14-t6d2` (the draw and the fixed sides, pushed, no PR of
  its own) under `shared/e14-t6d2` (`cross-lane`, the one PR).
- **The teams' draw** (`teams.rs`, RMG-WRT-004; `rmg_write_header` 0x549CB0 and `rmg_teams_draw`
  0x54AB40 read whole): the colours from the zone generators with a town whose zone is a human or
  computer start and whose position has a colour; the human starts beyond the run's players not
  marked human turned computer, colour 7 down; the players and computers recounted; the teams'
  zero counts replaced, with no computers at least 2; both covering their groups: no teams, no
  draw; else clamped, the members spread (the first `n % t` one more) and `rand() %` the teams
  with room per flagged colour (0x54ABA6), the players' group from team 0, the computers' after.
  `GeneratedMap::colours` and `teams`; RMG-STUB-1 narrowed to the writer's content. **Equal at
  the first run:** the write phase on all 25 (6 cases draw, 4 to 8), and the whole stream: the
  draws logged and the log's digest, the harness's log rebuilt from the port's draws
  (`whole_log`), after one fix: `xdd.c` writes it in text mode, **CR LF** (`TRAPS.md`). The
  own-bytes test now runs its 9 cases to the end: the whole stream on 23 of 25. The property test
  checks the teams. Found: a colour with both a human start's and a computer start's towns at its
  position (two start zones of one Ownership; no SoD template) draws in both groups, the last
  computer draw dividing by zero; a treasure or junction zone with a town and a position above 7
  reads the colour past +0xEE4's eight entries for the allowed towns (the writer's, increment 7;
  no SoD zone of those kinds has Ownership).
- **The fixed sides** (behind the steps' inputs first, then the flags): RMG-QUIRK-17 off
  (`roads.rs`): a one-way entrance (43) reaches its subclass's exits (44) only, an exit nothing;
  every jump lands on the far monolith's entrance (the position less its template's entrance
  offsets); the walk back ends the painter at a step longer than one cell. RMG-QUIRK-31 off
  (`plan.rs`): the walls' 3 × 3 leaves bit 27 on water. RMG-QUIRK-2's (`RiverInput::delta_bound`)
  was T6d1's. Unit tests of both sides.
- **The worker** (the flags, the one re-hash): `quirk.rmg.delta_bound` 74,
  `quirk.rmg.roads_one_way_monoliths` 75, `quirk.rmg.walled_sea_unkept` 76; the profiles in
  `packs/base/core.toml`, `h3-harvest` and `h3-pack-rmg`'s synthetic cores (their comment lists
  gained T5e's -15, -29, -30 too). `faithful`'s core hash `0x4d623c166cba313d` →
  `0x9a8d4332e8ea5ca9` (`strict-fixed`'s `0x0bd901a144728cc7` unchanged; the brief's
  `0x0ee6066a4c802530` was stale since T5e and E09 T65); 136 of 143 replays re-recorded from their
  commands, their `ruleset_hash` lines alone, the 7 `strict-fixed` unchanged; `h3-server`'s pin;
  both bot reports' `core` lines; the adventure, ai and server inboxes' notes replaced.
  `RMG_RULESET_HASH_VERSION` stays 7. Measured off, one flag at a time over the corpus to the end:
  `delta_bound` 0 cases; `roads_one_way_monoliths` 6 from step 14 (`m2-3p-c2-islands`, `l1-4p-a`,
  `xl1-6p-c2`, `xl2-4p-seed0`, `xl2-8p-t4-islands`; `xl1-4p-seed1` cells only);
  `walled_sea_unkept` (water of no zone only, as first built) 5 from step 6.
- **RMG-QUIRK-31's ring, measured** after step 6 in `faithful`: water losing bit 27 in 12 of 25
  cases, mostly water zones' (`xl2-8p-t4-islands` 1 165 cells of water zones, none of no zone; the
  four islands cases only water zones'; no-zone water only in `m2-4p`, `l1-4p-c`,
  `xl1-4p-seed1`, `xl2-4p-seed0`, `m1-2p-ready`): decision 27's "water of no zone" left most of the
  ring, T6b's split islands sea among it. **Decision 31** (the user): every water cell keeps bit 27
  off; the teams' crash is RMG-QUIRK-3's. Off, the 12 cases differ from step 6.
- **Gates:** the worker's: `cargo fmt --all --check`, `check-lane --cross-lane`, `cargo check
  --workspace --all-targets`, clippy, the tests of `h3-content` (88), `h3-rmg` (275), `h3-pack-rmg`
  (43, 150 s on two threads), `h3-harvest`, `h3-server`, `h3-cli`, `check-rules`, `check-stubs`,
  `h3-harvest --check`, both `original_data` examples; then the scoped verify.

## Increment 6's checkpoint (2026-12-02)

- **Exit (a) to (e):** (a) the 21 rules (TER-004, OBS-003 to -007, RDR-001 to -014, WRT-004) in the
  catalog, each with a `covers:` test; (b) steps 11 to 15 and the whole stream equal the phase
  oracle on 25 of 25 (draws, cells, `draws=`, `log=`); (c) RMG-QUIRK-2, -17, -31 flagged with both
  sides tested, -21's roads' and rivers' items both ways, -4's dry flood and -3's teams typed; (d)
  the property test over arbitrary settings, seeds and the packs' tables runs every step and the
  teams' draw in both profiles; (e) the depth grid and the river strokes read (T6a).
- **The user** (decision 32): increment 6 closed; increment 7 cut into T7a to T7f as proposed and
  refined now; T7b closes the writer's gaps in `h3_map::writer` and `writer/town.rs`,
  `cross-lane` (RMG-Q2's provision; the adventure and town lanes told).

## T7a — the writer read first (2026-12-02)

- **Sandbox:** a new chat; the PC's repo folder was behind GitHub (T6d2 and increment 6's
  checkpoint had merged, #1327): GitHub's state taken. Staged the oracle's set from the PC (67
  files and ERA's `CHANGELOG.md`, 58 sums checked; no oracle run needed). The setup's baseline
  passed every gate through `test` and was stopped in coverage (CI's run on `master`'s 43dfcc6
  stands for it). Branch `rmg/e14-t7a`, docs only.
- **WRT-007** (exit (e)): `rmg_write_map` 0x54ABF0 read whole. The objects (+0xEC8's vector) whose
  template's own class (object +0x4, prototype +0x0, template +0x1C) has the decoration flag in
  the object settings (+0xC, 0x54AD93) first, then the rest (0x54ADD8), each in placing order;
  the flag is `object_settings_init`'s from `object_classes_decoration` 0x63A854: classes 114-161
  and 165-211 (the corpus's 116-161, 199, 206-211 and 143 agree). The file's last fields: the
  progress report 0x7D0, the events' u32 0, nothing after. The template table: the prototypes
  whose use count +0x8 is above 0 (raised at creation, lowered at an unplaced object's deletion
  and a quest artifact's retype, as `h3-rmg` already counts); their masks the generator's +0x4
  and +0xC, equal to the text on all 1 328 lines of AB's and SoD's tables, none two equal, the
  priority byte the overlay field's 0 or 1.
- **The header's colour loop** (0x54A0A5 to 0x54A39B): the first human start's town per colour
  gives the human bool and the main town (+0x30), the first computer start's the computer bool
  and the main town over it; every zone with a town at a coloured position, any kind, ORs its
  town type into the allowed towns (a treasure or junction zone past position 7 reads past
  +0xEE4: unreachable in the shipped tables). A colour with neither bool writes the unused layout
  after its allowed towns. Per-version fields of the header and the 15 bodies listed (survey
  §3.3.3, gap 6).
- **Field by field against `h3_map::writer`** (as of 43dfcc6): T1c2's seven gaps stand, made
  precise; new: 8 decorations anchored past the right and bottom edges (inside `Extras`' limits,
  outside the typed objects'), 9 an unused colour's allowed towns (unreachable). The port's data:
  the decoration flag is not in the packs (T7c). Not gaps: everything else (the list in §3.3.3).
- **Two scratch measurements** (a test appended to `h3-pack-rmg`'s `generate.rs`, run in release,
  reverted; the corpus with the model's own bytes and 400, then 300, port-only choices of the
  three formats, every fourth `strict-fixed`): 423 and 323 maps. No cell with a river's or road's
  picture or mirror bits without its type (0 of 5 953 824 cells); 11 929 decorations past an edge,
  at most 6 columns right and 3 rows below (lakes 126: 6; mountains 134: 6 217 objects), none
  wholly off the map, no negative position, nothing else past an edge, no river delta past one;
  serials at most 2 860; Pandora's Boxes at most 19 spells; 379 prisons with 0 experience (the SoD
  flag 0); the bans equal the base's and the placed prisons' heroes on 323 of 323 (as
  `without_prisoners` derives them); main towns 1 941 the colour's own, 3 neutral (RMG-QUIRK-23),
  none another's, every one the town's anchor less two columns; Seer's Huts' rewards 600
  experience, 685 creature, 604 gold.
- **Re-read:** RMG-QUIRK-16 (0xEFDF at 0x534141, from AB on), RMG-QUIRK-21's fifth item (the
  description's sprintf takes +0xF48 before the recount; the town's name by the colour's index,
  0x549FBA), RMG-QUIRK-23's writer half (the town at the entrance whatever its owner).
- **E18's rows placed** (the epic, under "Increment 7's tasks"): T7e CT-86 to CT-92, CT-95 and
  CT-96 (the part's compile refuses content past SoD's rows; CT-89's creatures are keyed by
  content key already, `CREATURE_KEYS`); no change CT-93, CT-94, CT-97, CT-98.
- **Decision 33** (the user, one by one): the decorations past the edges are harmless, as read,
  no flag; a treasure or junction zone's town at a coloured position joins the allowed towns as
  read below 8, and the port refuses one past 7 (T4e's refusal extended to neutral towns, T7c).

## T7b — the writer's gaps closed (2026-12-02)

- **Sandbox:** a new chat; the PC's repo folder was behind GitHub (#1329, T7a, had merged):
  GitHub's state taken. Staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`,
  58 sums checked; no oracle run). The setup's baseline ran the light gates (CI's fingerprint on
  `master`'s 86007d4). Branch `rmg/e14-t7b`, `cross-lane` (decision 32: `crates/h3-map/src/writer*`,
  the adventure lane's, and `writer/town.rs`, the town lane's).
- **The cut:** asked with three options (three parts, two, whole); the user kept T7b whole. Two
  workers, one after the other: W1 the SoD gaps (survey §3.3.3 items 1-5, 7-9), W2 the RoE and AB
  layouts (item 6).
- **The seam** (agent decision, change freely): `Map` and `Extras` are struct literals in other
  lanes' code (the adventure lane's TRAPS: `Map`; the map client's `situation.rs` builds `Extras`
  field by field), so nothing is added to them. A new `writer::Layout` carries what the generator
  lays out otherwise, written by a new `write_laid_out(map, extras, layout, format)`; the old
  entry points call it with `Layout::default()`, which writes the old bytes (every earlier test
  unchanged, one test compares the bytes).
- **W1** (`5ff23e2`, `writer/layout.rs` new): `Layout::order` (`Slot { object: ObjectRef, identifier }`,
  `ObjectRef::Placed` by `Map::placed`'s order or `Extra` by `Extras::objects`' index): every object
  once, in that order, a given identifier where the body has one (items 1, 2), the extra objects
  keeping `Extras`' limits wherever they stand (item 8); `templates` written as given, each object
  naming the first equal entry, an object in none refused (item 3); `rewards` by the extra object's
  index, the reader's `model::Reward`, all eleven kinds after the quest, a reward without a quest or
  not a Seer's Hut's refused (item 4); `banned_artifacts: Option<Vec<u16>>` the whole set, refused
  together with `Map::banned_artifacts` (item 5); `main_towns: [Option<GivenMainTown>; 8]`: the
  flag and type byte as given, the referenced town's entrance whatever its owner (RMG-QUIRK-23), a
  colour nobody plays, one with a main town of its own or a reference not a town refused (item 7,
  `writer/town.rs`); `unused_towns` written in an unused colour's layout, refused for a colour that
  plays (item 9). A given order without a given table keeps the writer's own table.
- **W2** (`b0d1db7`): `Format::Ab` (0x15). `Codes::refuse` split into `since_ab` (refused in RoE)
  and `since_sod` (refused in RoE and AB), each check placed by the reader's version branches; the
  header by version (level limit AB on; allowed towns u8 or u16; SoD's town-choice byte; the main
  town's generate-hero and type bytes AB on, RoE always generating its hero; AB on the byte after
  the hero type and the heroes' list; an unused colour's 6, 12 or 13 bytes; allowed heroes 16 or 20
  bytes; AB on the placeholders, SoD's disposed heroes; banned artifacts AB 17 bytes, SoD 18, RoE
  none; SoD's spells, skills and 156 hero bytes); the bodies (AB on the identifiers of heroes,
  prisons, random heroes, monsters and towns; a hero's experience SoD a flag and the u32, AB and
  RoE the u32; AB on the biography flag and sex 0xFF, AB's one spell byte 0xFE, SoD's spells' and
  primary skills' flags; codes one byte in RoE everywhere; a town's required spells AB on, its
  alignment SoD's; a Seer's Hut's RoE artifact byte, AB on its quest; a Witch Hut's mask, a
  garrison's removable flag AB on; a random dwelling's factions 1 or 2 bytes; a timed event's human
  flag SoD's). Lifted in RoE: towns of the eight factions (Conflux refused), the main town (one
  without its hero refused), the extra objects whose bodies the reader reads (RoE's random
  dwelling's one faction byte `0xFF`: no RoE map has one to measure).
- **AB's editor defaults** (measured on the 55 shipped AB maps, a scratch example not committed):
  the allowed heroes as SoD's (35 of 55); banned artifacts 127 and 128 (`AB_BANNED_ARTIFACTS`, 47
  of 55); a Witch Hut's skills as SoD's (316 of 322); an abandoned mine's resources `0x7E` (82 of
  86; RoE 16 of 18); a random dwelling's nine factions (139 of 156); a hero's spell byte 0xFE
  (`AB_TYPE_SPELLS`, 164 of 164).
- **Tests:** W1 nine in `layout.rs` (order and identifiers, an order that misses or repeats, the
  template table, the rewards and their refusals, the banned set, the main towns, an unused
  colour's towns) and the default layout's bytes in `extras.rs`; W2 five (`tests::versions`: an RoE
  and an AB map holding every object they can, read back; AB refusing what only SoD holds; RoE
  refusing a Conflux and a quest it cannot hold). Two earlier tests changed by W2: `rewards.rs`'
  `roe_maps_hold_what_roe_can` refuses a Conflux, not a Castle; W1's
  `an_roe_map_refuses_extra_objects` removed. `cargo test -p h3-map` (252 + 7), `-p h3-experiment`
  (its three RoE refusals unchanged), `cargo check --workspace --all-targets`, the map client's
  `h3-map-view`, `h3-map`'s `original_data` (160 maps): pass.
- **Open, for T7c and T7e:** the extra objects' bodies in AB stay the SoD editor's defaults (a
  town's standard buildings with a fort is not AB's most common body, about 220 of some 480); a
  hero's spell set in AB is refused, not mapped to the one byte; an RoE main town's type byte is
  dropped. T7c's byte comparison (SoD) and T7e's RoE and AB oracle cases show which of these the
  generator reaches.

## T7c1 — the header and the cells (2026-12-03)

- **Sandbox:** a new chat; the PC's repo folder 42 commits behind GitHub (#1331, T7b, had
  merged): GitHub's state taken. Staged the oracle's set from the PC (67 files and ERA's
  `CHANGELOG.md`, 58 sums checked). The setup's baseline ran the light gates (CI's fingerprint).
  The VM restarted once (the Wine setup finished before it). One oracle run, `corpus --record`
  (a 2.2 GB ballast for the game's disk check): every `h3m=` and `gz=` reproduced, `head=` added.
- **The cut** (decision 34, asked with three options): T7c1 the edge and the header and cells,
  T7c2 the objects, T7c3 the fixed sides; the description's texts harvested, not in the code.
- **Shared** (`shared/e14-t7c1`, #1335, `cross-lane`: one line each in the adventure lane's
  `h3-map` `Cargo.toml` and `lib.rs`): `h3-map → h3-rmg`, `h3-pack-rmg`'s dev edge to `h3-map`,
  `crates/h3-map/src/generated*` the rmg lane's. CI failed twice on it: `clients/Cargo.lock`
  without `h3-rmg` (the client workspace builds `h3-map`), then `clients.yml`'s path lists
  without `crates/h3-rmg/**` (`check.sh`'s "ci paths"); both fixed on the branch (`TRAPS.md`).
- **Harvest** (`cross-lane`: `h3-formats`' `rmg_texts` and the decoration table in `RmgTables`,
  `h3-harvest`'s `text_lines`, `packs/README.md`): `[generator]`'s `object_decoration` (classes
  114-161, 165-211) and the nine text keys (the name 0x682900, the format 0x68286C, the suffixes,
  the clauses, the three name tables); the part's `ObjectSettings::decoration` and `WriterTexts`
  (`fit`: eight colours, nine town types, three waters, the conversions `siiiiisi`);
  `RMG_RULESET_HASH_VERSION` 8. The harvest's `--check` before: the packs matched; after, only
  `packs/sod/rmg.toml` moved. Seven string globals in `map.toml`.
- **The colours** (`h3_rmg::Colours`, `teams.rs`, RMG-WRT-002, read again 0x54A0A5 to 0x54A1BE):
  `towns` (any zone with a town at a coloured position ORs `1 << (type & 31)`, the low 16 bits
  written) and `main_towns` (the first human start's +0x30, a computer start's over it; the human
  starts turned computer keep theirs); a zone with a town past position 7 refused
  (`GenerateError::Positions` with `PositionError::Outside`, decision 33; a synthetic treasure
  zone with a neutral town at position 8 generates to the end and is refused).
- **`h3_map::generated`** (`to_writer`, `write`, `GeneratedError`): the writer's `Map` (the name,
  the description by `c_sprintf`'s `%s`, `%i`, `%%`, RMG-QUIRK-21's fifth item as read; the
  players; the teams), `Extras::tiles` (every cell as `rmg_write_cell` 0x532890 cuts +0x24 and
  +0x28; a land past rock, a river or road past its kinds or a picture or mirror bits without
  the type refused), `Layout` (the main towns as `GivenMainTown`s naming the town at the
  entrance, type 0xFF; the unused colours' towns; the banned artifacts: the core's combinations
  of the 144 codes and 127, 128, AB's below 129); the towns (`AnyTown`, a fort for a castle) and
  the prisons (their heroes leave the writer's allowed heroes, equal to the generator's bans) in
  the writer's own order; `template` (`Shape::of`'s masks repacked, the terrain columns
  reversed: equal to `ObjectTemplate::from_objects_txt`).
- **Measured:** the header and the cells equal on 25 of 25 at the first run; `l2-2p-c4-islands`'
  purple names a neutral castle its main town (RMG-QUIRK-23's writer half). The corpus has no
  town choice: the town-choice clause is checked on the synthetic pack only (T7e's census can add
  an oracle case).
- **Tests:** `h3-pack-rmg`'s two whole-run tests (`heads`: 21 and 4), its
  `a_generated_map_is_written_with_its_packs_texts` (written, read back by `h3_map::parse`) and
  the refusal past position 7; `h3-rmg`'s `the_colours_allow_every_zones_town_and_name_the_first_starts_main_town`
  and `the_writers_texts_fit_its_conversions_and_names`; `h3-map`'s `generated::tests` (the
  `sprintf`, a template, the cells' fields and order); `h3-formats`' and `h3-harvest`'s
  extended.
- **Open for T7c2:** the template table as given and the order (the writer's own now), the other
  objects' bodies and identifiers; the towns' and prisons' bodies are T7c1's guess until the
  whole `h3m=` compares; `to_writer`'s `Object` and `MainTown` errors untested (no corpus case
  reaches them).


## T7c2 — the objects (2026-12-03)

- **Sandbox:** a new chat; the PC's repo folder behind GitHub (#1331 and #1337 had merged):
  GitHub's state taken. Staged the oracle's set from the PC (67 files and ERA's `CHANGELOG.md`,
  58 sums checked). The setup's baseline passed every gate through `test`, stopped in coverage
  (CI's `master` run). One oracle run, `corpus` (a 1.9 GB ballast for the game's disk check): the
  25 maps reproduced every kept digest, kept in `clients/out/rmg/` to diff against.
- **Read again** (`rmg_write_map` 0x54ABF0): the numbering loop 0x54AC75 to 0x54ACBB (the
  prototypes in use over the 232 class groups at +0x38, 0x10 bytes each, from 2), the first two
  entries from +0x4A8 and +0x7F8 (groups 71 and 124), the table 0x54ACF2 to 0x54AD33 in the same
  order; the two object passes 0x54AD64 and 0x54ADA9 (the object's +0x4, its prototype's template
  +0x1C, the settings' +0xC). A body is its object's kind's (the vtable), not its class's.
- **`h3_map::generated`** (`objects`, `bodies`, `order`, `template_table`): each placed object's
  kind from the steps' records (the towns; the guards of steps 6, 8 and 10; the mines; step 10's
  treasures by their content, a seer hut's quest artifact an artifact; the seer huts with their
  artifact's reward), else by class (87 a shipyard's owner, 79 step 8's resource, the rest the
  header alone); a record naming an object twice refused. Typed objects where the generator's body
  is not the map editor's default (`AnyTown`, `Monster` with disposition 3 and the count's low
  word, `Prison`, `RewardObject`'s Pandora, scroll and Witch Hut: 0xEFDF from AB on, RMG-QUIRK-16
  as read), extra objects otherwise (`editor_body_fits` checks the default body against the
  kind; the seer huts' quests and rewards as `Extras::quests` and `Layout::rewards`); the serials
  as `Slot` identifiers; the order decorations first, then the rest; the table as read, two equal
  entries or a missing first prototype refused (`GeneratedError::Templates`). RoE's allowed towns
  the mask's low byte (the original's u8).
- **Measured:** the whole uncompressed map equal on 25 of 25 at the first run (`bytes=`, `h3m=`).
  A first scratch dump differed on `l1-4p-b` and `xl2-4p-seed0` from the header on: it ran
  without the measured step-2 bytes (`TRAPS.md`); with them, equal.
- **The property test** writes and reads back every generated map (64 cases, the three formats,
  both profiles): every map writes but **an RoE map with a Conflux** (rough's town row and a
  human's choice place one in RoE too): the original writes the town as it is (class 98, subclass
  8), the writer's RoE layout (eight factions, the town lane's `writer/town.rs`) refuses it. Not
  T7c2's (the corpus is SoD): the test pins the refusal (`WriteError::OutOfRange`, "town in an RoE
  map"), the proptest regression file keeps the case; a candidate for T7e's RoE census, asked
  with the user (survey §3.3.3's T7c2 note).
- **Tests:** `h3-pack-rmg`'s two whole-run tests compare `head=`, `bytes=` and `h3m=` (`maps`: 21
  and 4); `a_generated_map_is_written_with_its_packs_texts` with the random monster's and the
  hole's templates added to the synthetic pack (the table's first two entries, the order; without
  them `GeneratedError::Templates`); the property test above; `h3-map`'s `generated::tests` (the
  treasures' bodies, one record per object, the editor's default bodies by kind, the rewards'
  conversions, a guard's low word).
- **Docs:** RMG-WRT-006 to -009 catalogued (implemented); RMG-STUB-1 closed; RMG-QUIRK-16's
  `faithful` side tested; survey §3.3.3's T7c2 note; ORACLE.md (what the corpus tests compare).
- **Open for T7c3:** RMG-QUIRK-16's flag (the mask a constant of `h3_map::generated` now),
  RMG-QUIRK-21's description. **For T7e:** the RoE Conflux above; the AB and RoE bodies against
  the original's files (the corpus is SoD).

## T7c3 — the fixed sides (2026-12-03)

- **Sandbox:** a new chat; #1342 (T7c2) merged before it began; GitHub's taken. Staged the
  oracle's set from the PC (67 files and ERA's `CHANGELOG.md`, 58 sums checked; no oracle run
  needed). The setup's baseline passed every gate through `test`, stopped in coverage (CI's
  `master` stands for it). T7c3 whole, one branch `shared/e14-t7c3` (`cross-lane`, decision 34's
  re-hash).
- **RMG-QUIRK-16's flag:** `quirk.rmg.witch_hut_mask` at registry position 77 (78 of 128 taken),
  on in `faithful`, off in `strict-fixed`, in `packs/base/core.toml`, `h3-harvest`'s and
  `h3-pack-rmg`'s synthetic cores (the comments' list now RMG-QUIRK-9 to -19). `h3_map::generated`
  reads it from the core: on, the 16-bit mask 0xEFDF as read; off, every skill of the format's 28
  but Navigation and Necromancy (0x0FFFEFDF); RoE's huts carry none either way. The corpus's two
  phase-oracle tests write each map again with the `strict-fixed` core: its **40 generated Witch
  Huts** (29 on land, 11 on the islands) carry 0xEFDF as read, the same huts 0x0FFFEFDF fixed.
- **RMG-QUIRK-21's description** (`quirk.rmg.cosmetic` off; the flag existed, position 59): a town
  choice names the town chosen, not the colour's index; the humans are the colours the setup marks
  human and the computers the rest of the players and the computers (an agent decision, the epic:
  the ledger names only the humans' count; as read the "humans" are the players as run). The
  synthetic pack's description test checks both sides (two players as run, red alone human, its
  choice the fourth town: on "players 2, computers 1 … keep", off "players 1, computers 2 … pit").
- **The re-hash:** `faithful`'s core hash `0x9a8d4332e8ea5ca9` → `0x69e0e2d235178fc9`
  (`strict-fixed`'s `0x0bd901a144728cc7` unchanged); the adventure replays re-recorded from their
  commands (`h3 adventure run … --script <replay> --record`, release): 142 moved their
  `ruleset_hash` line alone, the 7 `strict-fixed` ones unchanged; `h3-server`'s `record.rs` pin;
  both bot reports regenerated (their `core` line alone); the adventure, ai and server inboxes'
  T6d2 notes replaced. `RMG_RULESET_HASH_VERSION` stays 8 (the part's tables unchanged).

## T7d1 — a game on each generated map (2026-12-03)

- **Sandbox:** a new chat; #1347 (T7c3) merged before it began; GitHub's taken. Staged the
  oracle's set from the PC (67 files and ERA's `CHANGELOG.md`, 58 sums checked; no oracle run
  needed). The setup's baseline passed every gate through `test`, stopped in coverage. The user cut
  T7d in two (decision 35: T7d1 the 25 games, T7d2 the CLI) and chose RMG-QUIRK-23's game side as
  the original, if the change stayed small. One branch `shared/e14-t7d1` (`cross-lane`: `arch.toml`
  and the town lane's check).
- **The 25 games:** `h3-pack-rmg`'s two phase-oracle tests gzip each written map
  (`h3_map::writer::gzip`), read and import it as a map file (`h3_map::read`, `h3_map::import`,
  the untrusted input's checks; ADR-0029 point 2) with the original packs' `faithful` rules
  (`tests/game.rs`: the adventure, battle and town parts on one core) and build the game with the
  case's seed (`GameState::new`). `arch.toml` gives the crate's tests `h3-game` and the three
  parts' adapters. A first scratch run: 24 of 25 built at once, `l2-2p-c4-islands` refused
  (`GameSetupError::MainTown(5)`, TWN-SET-001's owner half) and nothing else.
- **RMG-QUIRK-23's game side:** `check_starts` refuses a main town that is none of the setup's or
  another player's; a neutral one passes (`is_none_or` over the owner). Nothing else in the start
  needed a change: `main_town_heroes` puts the player's hero on the entrance (the town's visitor,
  TWN-VIS-002: a neutral town's visitor is any hero there), `at_start` teaches it the town's guild
  (the original's 0x4CA1A2 has no owner test either), the town keeps no owner, GAM-END-002 counts
  the player's days without a town. `h3-game`'s tests: the neutral case of
  `a_main_town_is_its_players_own_or_neutral` now passes, and
  `a_neutral_main_towns_hero_stands_on_its_entrance_as_its_visitor` (blue's town still refused).
- **Measured:** 25 games, **96 main towns** (75 on land, 21 on the islands), each generating its
  player's hero on its entrance as its visitor, 95 the player's own and one neutral
  (`l2-2p-c4-islands`' purple, its hero at (9, 39, 0) as the original's, survey §3.3.4); the
  `Totals` record them (`games`, `main_towns`, `neutral_main_towns`). The two tests in a debug
  build: 42.6 s before, 44.8 to 48.4 s with the games (about 4 s for the 25 imports and builds);
  5.5 s in release.
- **Scratch play:** the written maps of `l2-2p-c4-islands`, `s1-2p` and `xl2-8p-t4-islands` played
  eight days with `h3 adventure run --map … --days 8 --seed 1` (random agents, release): 349, 401
  and 3 834 commands, no failure.
- **For T7d2:** the command in a new `crates/h3-cli/src/rmg/` (the lane's path, `lanes.toml`), one
  dispatch line in `main.rs` (the battle lane's, as `ai`'s), `h3-cli`'s deps `h3-rmg` and
  `h3-pack-rmg` (`arch.toml`); the rmg part from `<packs>/<id>/rmg.toml` beside `h3-files`' core
  (the core's profile the game's); the provenance printed (generator version, part hash, profile,
  settings, seed: ADR-0029 point 7); the file gzipped; `h3 adventure run --map` plays it.

## T7d2 — the CLI's command (2026-12-03)

- **Sandbox:** the same chat as T7d1, after #1350 merged; the user asked for T7d2 in the same
  session. One branch `shared/e14-t7d2` (`cross-lane`: `lanes.toml`, `arch.toml`, and the battle
  lane's `h3-cli` `main.rs`, `lib.rs` and `Cargo.toml` for the dispatch line, the module and the
  two dependencies).
- **`h3 rmg generate`** (`crates/h3-cli/src/rmg/`, given to the lane in `lanes.toml`): reads
  `<packs-dir>/<id>/core.toml` and, where it exists, `rmg.toml` for each of `--packs` (default
  `base,ab,sod`), compiles them with `--profile` (`h3_pack_rmg::compile_with_core`, new: the core
  the part is compiled on, which the generator and the writer take), resolves the tab's Random
  choices from `--choices-seed` (the seed by default), generates with `--seed` (`NoTrace`), writes
  the `.h3m` gzipped (`h3_map::writer::gzip`) to `--out` and prints the provenance (ADR-0029
  point 7): the template, the generator's version, the part's hash and hash version, the core's
  hash, the profile, the settings as the command's options, the seed, the uncompressed length;
  with water Random the drawn water on a line of its own. The options: size, levels, humans by
  colour index, towns by colour, players, teams, computers, computer teams (a count or
  `random`), water, monsters, format.
- **Tests** (`src/rmg/tests.rs`, 4, about 6 s in a debug build): `s1-2p`'s options give the
  oracle's template and uncompressed length (`kept.txt`'s `template=`, `bytes=`: `3SB0b`,
  26 057; the whole bytes are `h3-pack-rmg`'s phase-oracle comparison on the same path), the
  provenance's lines, the settings line with the seed giving the same map again, the command
  writing the file and `h3 adventure run`'s runner playing it two days; Random choices drawn from
  the choices seed (the default the seed; water's draw named); every argument error and refusal a
  message (the choices' `the choices: …`, the generation's with `--packs base`: no generator's
  tables, a missing output directory); the humans and towns by colour.
- **By hand:** `h3 rmg generate --out x.h3m --size s --seed 5` (Small Ring, 7 players and a
  computer as drawn) and `h3 adventure run --map x.h3m --days 3`: 1 454 commands, no failure.

## T7e — the census (2026-12-03)

- **Sandbox:** a new chat; #1351 (T7d2) merged before it began; GitHub's taken. Staged the
  oracle's set from the PC (67 files and ERA's `CHANGELOG.md`, 58 sums checked); the scoped verify
  with the original data passed every step it runs (coverage 522 s). The user: T7e whole, not cut,
  by worker sub-agents one at a time (decision 36); one branch `shared/e14-t7e` (`cross-lane`: the
  re-hash, the town lane's writer and import). The VM restarted once mid-census (files kept).
- **The census tool** `h3-pack-rmg/examples/census.rs` (release; `--per`, `--start`, `--format`,
  `--profile`, `--dump`): case k's choices drawn from k (size, levels, the humans, each colour's
  town 0 to 8 or Random, the counts, water with Random, monsters, the Random choices' draws, a
  seed below 2³¹), the same k in every format and profile; each case resolved, generated,
  written, parsed, imported and a game set up, under `catch_unwind`. Two runs, k 0 to 800: **3 079
  maps generated** in the six pairs, **no panic, no read or import failure**; 285 cases a pair
  refused at the settings (the dialog's own refusals). Times (release, generate / whole case,
  mean ms): S 25 / 30, M 114 / 129, L 293 / 328, XL 545 / 602 (the most 1 408).
- **Its failures, each read** (the worker's code reading): `Rivers(Outside)` in `faithful` (k 45
  SoD, 787 RoE): a Water Wheel's lower course icy and walled in its snow, the flood runs dry and
  the original walks to the cell before the array (0x5492A7) and crashes: RMG-QUIRK-4's typed
  error, as decided. `Positions { Exhausted }` (k 85, both profiles): four humans on 2SM2i(2),
  RMG-QUIRK-4's typed error (the original clears the drawn template's index, 0x549A6B). Two
  `strict-fixed` failures from its own fixed sides, repaired (the epic's agent decisions):
  k 168, two Border Guards on one cell (step 6's monolith guard, 0x542B00, its marks
  0x542C52–0x542CBB taking the guard's own cell; step 9's carve, 0x5408E0, a second guard there),
  the import refused the map; k 446, three players on 2SM2i(2) with no phantom start 7, the
  filter (RMG-TPL-005) counting unowned starts.
- **Content beyond the format** (decision 36): the census's scan of every map (towns, creatures,
  artifacts, heroes, spells, classes, dwellings, monolith channels against the format's limits)
  found exactly one kind, a Conflux town (98/8) in an RoE map, always from a colour's Conflux
  choice (172 and 171 RoE maps of 513, the census choosing Conflux freely; the generator's own
  draws keep RoE's eight: `template.rs` clears Conflux's bit, `towns.rs::far` draws `% 8`).
  **`quirk.rmg.format_content`** at position 78 (RMG-QUIRK-32): on, the choice as given and the
  town written as the original's generator writes it (`writer::Layout::roe_conflux`, the
  generator's layout only); off, an RoE map's Conflux choice Random (`Settings::towns_in_format`,
  the scenario dialog's own rule, 0x58E700) and the writer's RoE layout refuses one. The property
  test writes and reads back every map and scans `strict-fixed`'s (`beyond_format`).
  `RMG_GENERATOR_VERSION` 2.
- **The ledger's open candidates** (increments 3 and 4's, decision 11 and 19; the user one by one,
  decisions 37 and 38): the edge walk's straight chord (survey §2.2 T3b, `rmg_zone_borders_draw`
  0x53C390: the shortcut at 0x53C6F8 / 0x53C70B whenever x or y match, no edge test) seen twice
  in 3 079 maps (k 411 RoE: a strip of 11 × 72 = 792 cells no fill reaches, water on a map
  without water; k 393 AB and SoD: 7 cells without a zone): **`quirk.rmg.edge_walk_chord`** at
  position 79 (RMG-QUIRK-33), off: the shortcut only where the shared x or y lies on the map's
  edge. The pockets (T4c) **harmless-accepted**, RMG-QUIRK-34 (maps with pockets at step 9 13 to
  50 a pair; objects placed in them by steps 10 to 15 26 to 73 a pair; 9 that no hero reaches in
  all, e.g. k 337 AB: a Sea Chest in a closed 246-cell pocket). The whole frame (only a zone
  alone on its level, the intended case) and the dropped point (never between two zones' points)
  to "considered, not quirks". **The ledger has no open candidate.**
- **The inbox's failing property-test case** (`cc 6777fe95…`, `strict-fixed`, 8XM12): the
  original's own code, not a port bug: a shipyard's row below (step 6, 0x541E15, no zone test)
  in a junction zone, whose reset (step 7, 0x5446A0) makes it an obstacle cell. **Not a quirk**
  (decision 37): of about 24 000 shipyards in the census none lost its whole row, 2 to 5 a pair
  lost one of three cells. The property test exempts a junction zone's cells; the case's line
  is in the regression file.
- **The re-hash:** `faithful`'s core hash `0x69e0e2d235178fc9` → `0x6b2b44bcc8ee8b09`
  (`strict-fixed`'s `0x0bd901a144728cc7` unchanged: an off flag moves no hash); 145 replays (142
  and `original/`'s 3) re-recorded from their commands, only the `ruleset_hash` line moved, the 7
  `strict-fixed` ones unchanged; `h3-server`'s `record.rs` pin; both bot reports' `core` line;
  the adventure, ai and server inboxes' T7c3 notes replaced; the town lane's inbox has the
  writer's and import's change to review.
- **The RoE and AB oracle cases:** the harness's hook (`xdd.c` section 10: `H3RMGVERSION`,
  `H3RMGTOWN`, `random_map_generate`'s call of `rmg_run` 0x586422 through a thunk writing
  `rmg_parameters` +0x4C and the colours' towns; the dialog and the game keep SoD), `h3rmg.py`'s
  `version` and `towns`. Seven cases (RoE `s1-2p-roe`, `m2-4p-roe-dry`, `l1-3p-c2-roe-islands`,
  `m1-2p-roe-conflux`; AB `s2-2p-ab-islands`, `m1-4p-t2-ab`, `xl1-4p-c2-ab-dry`): **all equal**
  draw for draw, step by step and byte for byte (`head=`, `bytes=`, `h3m=`) at the first run; no
  port change. The corpus tests take each case's format and town choice (32 cases). The Conflux
  case: the original writes red's main town as 98/8 with red's allowed-towns byte 0, the port's
  bytes identical; the game starts on it (no crash); with red's dialog slot Random the game takes
  the faction from the header, none set: Castle (0x51362A), while a slot's own Conflux choice is
  taken as given (0x58863E, read, not observed): the port's import follows the latter
  (TWN-SET-001, the town lane's inbox).
- **E18's counts-audit rows** (the epic's paragraph; survey `E18-extensions.md` §2 "rmg", each
  row marked there): the part's compile now refuses a core past SoD's rows: more than 9 factions
  (CT-86, -87, `RmgCompileError::Factions`), more than 10 terrains (CT-91, -92, `Terrains`,
  `MAX_TERRAINS`), an `objects.txt` class of 232 or more (CT-96, `ObjectClass`), a monster line's
  subclass 145 or more (CT-89, `Monster`), a template of more than 127 zones (CT-95, `Zones`,
  `MAX_ZONES`); the guards' town of a creature by its faction's content key (CT-90, `FACTION_KEYS`
  Castle 0 to Conflux 8: the faction's handle position had stood for it), so a faction past them
  is unreachable (CT-88); a test each in `h3-pack-rmg`; SoD's tables, hashes and maps unchanged.
  No change: CT-93, -94, -97, -98 (T7a).
- **The bench workload** `benches/rmg/generate-xl` (the lane's first; `benches/rmg/` the lane's in
  `lanes.toml`): `h3 rmg bench` (`generate`'s options without `--out`, `--maps`; packs compiled
  once, map k with the seed plus k, no file) counted inside `h3_cli::rmg::bench::generation`: two
  extra-large two-level maps with water on SoD's packs (seed 1 Newcomers, seed 2 6LM10),
  **12 349 639 133 Ir**, a second check +0.00 %; about 1.0 s in release, 59 s under callgrind;
  a third of it the obstacles' scoring (`obstacles::Fill::score`).
- **Before the PR:** `master` merged (58 commits): its six new `faithful` replays (E10 T10b2,
  T10c) re-recorded, their `ruleset_hash` line alone; the bot reports regenerate unchanged.

## T7f — the closure: increment 7's checkpoint and E14's (2026-12-03)

- **Sandbox:** a new chat; #1370 (T7e) had merged (f177c0d): GitHub's state taken. Docs only:
  nothing staged from the PC, no oracle run; `xtask`'s doc gates run.
- **Increment 7's exit** (the epic's (a) to (f)): (a) RMG-WRT-001 to -010 in the catalog,
  implemented, each with a test (the catalog's 137 RMG rules all `implemented`); (b) the whole
  uncompressed `.h3m` equal to the oracle's on the 25 SoD cases (T7c2) and the 7 RoE and AB cases
  (T7e), the phase oracle's draws and cells unchanged; (c) RMG-QUIRK-16's flag and -21's
  description (T7c3), -23's player block and game side (T7d1), -32's and -33's flags with both
  sides tested and -34 accepted (T7e): the ledger's "Open" empty; (d) the property test writes and
  reads back every map in both profiles (T7c2), the census's 3 079 port-only maps through the whole
  pipeline without a panic (T7e); (e) WRT-007's settings +0xC read (T7a); (f) this checkpoint.
  Beside them: a game set up on each of the 25 (T7d1), `h3 rmg generate` (T7d2), the bench
  workload `generate-xl` (T7e). No RMG question, stub or quirk candidate open.
- **The client lane's inbox** (the shell's Begin with a random map, CLT-STUB-12, whose premise,
  no generator, no longer holds): the engine's path as `h3 rmg generate` runs it
  (`h3_pack_rmg::compile_with_core`, `h3_rmg::resolve_random`, `h3_rmg::generate`,
  `h3_map::generated::write`, `h3_map::writer::gzip`), the original's Begin (survey §1.1 to §1.3:
  the Random choices from the game's own `rand`, the seed `time()`, the format by the edition,
  `random_maps\`, the progress window, codes 1 to 3 as GENRLTXT rows 750 to 752), the typed
  refusals, the time of an extra-large map.
- **The server lane's inbox** (a game offered on a random map; it replaces the rmg lane's note of
  2026-11-21): the same path beside `whole::MapOffer::load`; to settle with the user: how a replay
  names a generated map (its bytes kept as a map file, or its provenance regenerated), who chooses
  the settings, the seed a secret (RMG-WRT-010's description names it, and the seed with the
  settings regenerates the whole map through the fog: `docs/06-security.md`, "Secrets stay on the
  server"), the cost (about 0.3 to 0.7 s for an extra-large two-level map).
- **The user** (decision 39): increment 7 closed and **E14 done**; the rmg lane refines **E30**
  next, the user's existing generator project its input; the server note leaves the replay's form
  to the server lane with the user.
- **The epic file** cut to what a done epic keeps (E08's form): decisions 9 to 39, the increments'
  section and increment 7's tasks moved verbatim to the archive, a closed increments' table added.
- **README, BACKLOG, the global HANDOFF** (`shared/e14-t7f`): E14's row done (I1–I7), `h3-rmg`'s
  line; BACKLOG's E14 done and E30 next, the ordering note; the rmg row.
- **Still with other lanes, not E14's:** the town lane's review of the RoE Conflux import (its
  inbox, T7e); the ai lane's slow `original_data` example (its inbox, 2026-12-01).
