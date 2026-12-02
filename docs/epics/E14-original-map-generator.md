# E14 — The original's random map generator

Status: **in progress** since 2026-11-23; increments 1 to 5 **closed** (2026-11-24, RMG-Q2;
2026-11-25, decision 10; 2026-11-27, decision 11; 2026-11-30, decision 19; 2026-12-01, decision 24;
`E14-archive.md`); increment 6 refined (decision 25: T6a to T6d); increment 7 cut · Lane: **rmg** (opened
at this refinement) · Prerequisite of E30 (the custom generator) · Consumers: the client lane (the shell's Begin, CLT-STUB-12), the server lane (a game offered on a
random map), the adventure lane (the import of a generated map, the writer)

## Goal

A port of the random map generator the original added with AB (the scenario screen's Random Map
tab; GOG Complete's `Heroes3.exe`, SoD's code), so that the same template table, choices and
seed give **the same map as the original, byte for byte**. It is the base the custom,
objective-driven generator (E30) builds on: the template model, the zone placement, the
objects' values and the guards' strengths read from the original rather than guessed.

## What the first look found (2026-11-21, the refinement; `scripts/exe.py`, H3API's port)

- **Entry:** `scenario_begin` 0x58BCE0 → `random_map_generate` 0x5860E0 (its Random choices
  drawn with `crt_rand` at 0x586168 before the generation; a worker thread and a progress
  window) → 0x54BF00 and 0x54C090 (unnamed). H3API names the generator's record
  `H3RmgRandomMapGenerator`: its constructor 0x537B10 (12 arguments: width, height,
  underground, the humans, their teams, the computers, …), `GenerateMap` 0x549930,
  `WriteMap` 0x54ABF0, `H3RmgMap::GetMapItem` 0x5378E0 (H3API's `H3RMG/` headers hold the
  records; pointers where to read, never a rule's source).
- **The seed:** the generator's base constructor 0x536070 calls the C runtime's `time()`
  (0x6198E0, `GetLocalTime`/`GetSystemTime`), keeps it at +4 and seeds `srand` with it
  (0x536148): one seed per generated map, in seconds. The generation then draws from the C
  runtime's `rand` (MSVC's linear congruential generator).
- **Size:** the call closure of 0x54BF00 and 0x54C090 is 704 functions: **156 in
  0x530EE0–0x54D0F0 (about 98 KB of code)**, the generator's own; 250 other game functions
  (about 60 KB: text tables, `template_file_read`, `msk_load`, object tables, the archives);
  298 of the C runtime and library. 76 x87 instructions in the generator's range, with
  `crt_sqrt` and `crt_ftol`.
- **Its data:** `rmg.txt` in both bitmap archives (`H3ab_bmp.lod` the AB copy, `H3bitmap.lod`
  the SoD copy; `docs/formats/installation.md` lists it among the 23 tables that differ), the
  objects' table, masks.

## Decisions at the refinement (the user, 2026-11-21, RMG-Q1)

1. **Same map per seed.** The port reproduces the original's output for the same template
   table, choices and seed: the C runtime's `rand` ported, every draw in the original's
   order, the floats as the original computes them. The oracle is the original generating
   under Wine with its clock fixed, compared `.h3m` byte for byte. This amends the vision's
   non-goal (`docs/01-vision.md`) for the generator only; the game's own generator stays
   logic-equivalent (ADR-0003).
2. **A lane of its own**, `rmg` (code `RMG`), in parallel with the adventure lane, owning a new
   pure crate `h3-rmg` (created at increment 2, a shared change) and the packs' `rmg.toml`. The
   generator writes no file: it returns a map the adventure lane's writer (`h3_map::writer`)
   serialises; the exact seam is ADR-0029 (T1c3's draft).
3. **Scope:** SoD's generator with both template tables harvested (`ab` from `H3ab_bmp`, `sod`
   from `H3bitmap`); what AB's executable does differently is E11's. The epic ends at a game set
   up on a generated map in the engine (the CLI too); the shell's Begin (CLT-STUB-12 lifted) and
   the server's game offer go to those lanes' inboxes.
4. **The original's bugs: a quirk profile now.** `faithful` (the default; the one the oracle
   checks) reproduces them; `fixed` corrects them. Each bug is an entry `RMG-QUIRK-<n>` in the
   lane's ledger with its classification asked; a crash, a hang or a corrupt map is fixed in
   both profiles (AGENTS.md).
5. **Two epics.** E14 is the port; E30, the custom objective-driven generator (zone balance, few
   teleports, …), is refined after E14's reading and built on `h3-rmg`. The user's existing
   generator project is E30's input, named at its refinement.
6. **A checkpoint with the user per increment** (the domain lanes' way): the cut, the seams and
   the ADR drafts confirmed at each.
7. **The increments** as below; only increment 1 is refined. The reading may re-cut 2 to 6 to the
   original's own phase order (done: decision 8).
8. **The checkpoint after increment 1** (the user, 2026-11-24, RMG-Q2): the ADR draft (now
   ADR-0029, `docs/adr/0029-original-map-generator.md`) confirmed, with its seam the experiment writer
   `h3_map::writer` (its seven gaps closed by their owners before increment 7, the game reading
   the written bytes; not the session's recommended writer of `RawMap`); `objects.txt`'s picture
   names harvested with the tables (Q13's names); the 18 flags in the game's profiles
   (`faithful` on, `strict-fixed` off); six increments, 2 to 7, in the run's order (below).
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

**Agent decisions** (change freely):

- The corpus tests generate only the steps they check (2026-12-02, the corpus tests' time): a test's
  trace stops the run after its last step (`Trace::stop_after`, `GenerateError::Stopped`), a test
  seam only, `None` in play (ADR-0029 point 8 unchanged).

- The generator's `rand` lives in `h3-kernel` (`CrtRand`, KER-RNG-004), not in `h3-rmg` (ADR-0029
  point 3: the third use after `h3-adventure`'s and `h3-heroes`' copies).
- The oracle's maps are never committed (original output, ADR-0009); their hashes and the
  choices that made them are.
- Sources, in order: the code reading (primary); the oracle (observation); `rmg.txt` (original
  data, harvested under Q13); H3API (names and record layouts, a pointer only); HotA's template
  documentation for the fields' meanings and its list of the original's bugs (pointers, never a
  rule's source); VCMI's generator is a different design and is not ported (its `rmg.txt`
  converter only for the fields' names).

## Increments 2 to 7 (cut at T1c3, 2026-11-24; RMG-Q2, decision 8)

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
| 6 | **Rock, shores, obstacles, roads, rivers:** steps 11 to 15, the road and river painter (§2.7.4), the teams' draw | TER-004, OBS-003 to -007, RDR-001 to -014, WRT-004 (21) | -2; -17; -21 (the roads' and rivers') | OBS-006's depth grid, RDR-010's river strokes | the cells after steps 11 to 15 and the whole stream (`draws=`, `log=`) equal |
| 7 | **The file and the game:** the writer (`h3_map::generated`), the census, `strict-fixed`, a game on a generated map | WRT-001 to -003, WRT-005 to -010 (9) | -16; -21 (the description); -23 (the player block) | WRT-007's settings +0xC types | the uncompressed `.h3m` equal on 21 of 21 (`kept.txt`) through `h3_map::writer` (survey §3.3.3's seven gaps closed), the game from the bytes read and imported; a census over more seeds and choices (RoE and AB formats among them); `strict-fixed` over the census without a failure; a game set up on a generated map (CLI, `GameSetup`); the benchmark; the client's and server's inboxes; the closure |

**Increment 6's tasks** (refined 2026-12-01, decision 25; in this order, each
about one session, the oracle's set staged from the PC for each):

| Task | What | Out |
|---|---|---|
| T6a (done) | Exit (e), the items not read, into the survey (code reading only): `rmg_prototype_depth_grid` 0x532E40's values (OBS-006; §2.4), the river walks' calls into the road and river painter (RDR-010; §2.7.4); the deferred candidate (decision 19: water of no zone beside a wall losing bit 27, whether steps 11 to 13 read it there); the wog lane's inbox check (the Subterranean Gate between terrains: which land's gate prototype each end takes, against ERA 2.150's fix) | the survey, OBS-006 and RDR-010 rewritten where it moves them, `map.toml`; candidates for the user |
| T6b (done) | Steps 11 to 13 (RMG-TER-004, RMG-OBS-003 to -007): the rock underground through the terrain painter's level view, the shores' bit 21, the obstacles (the fill stack, the 45 types over `rand_trn.txt`'s rows, the score with the depth grid, the weight draw, the final freeing) | the cells after steps 11 to 13 and the draws to them equal on the corpus |
| T6c (done) | The road and river painter (RMG-RDR-010 to -014: the strokes, the visit, the picture and shape, the sets) and step 14, the roads (RMG-RDR-001 to -004: the type draw, the cost flood with the teleports, the trace, the re-floods); RMG-QUIRK-17's and -21's third item as read (`faithful`) | the cells after step 14 and the draws to it equal on the corpus |
| T6d1 (done) | Step 15, the rivers (RMG-RDR-005 to -009: sources, ends and delta sites, the two courses per Water Wheel, the delta placed), RMG-QUIRK-2's past-the-end byte (the oracle model) and -21's fourth item; the river-marks candidate measured with the dry flood (decision 28), then classified (decision 29) | the cells after step 15 and the draws to it equal on the corpus (25 of 25 with the measured zone bytes) |
| T6d2 | The teams' draw (RMG-WRT-004, the `write` phase's draws); RMG-QUIRK-2's, -17's (widened, decision 28) and -31's flags (decision 27) and increment 6's one re-hash; the increment's exit (a) to (e) (decision 29) | the whole stream (`draws=`, `log=`) equal on the corpus (25 of 25 with the measured zone bytes, the model's own on 23, RMG-QUIRK-1) |

## Risks

- **Size:** about 160 KB of code to read and port draw for draw; a missed draw shifts every
  later one. Mitigation: the phase oracle (T1b) and comparing phase by phase.
- **The oracle:** the harness must run the original's generation (E27 M3 T5b recorded its
  failure without a `random_maps` folder) with its clock fixed; T1b finds the way or says
  what the fallback is (a debugger-set seed).
- **Floats:** x87 at the thread's 53-bit control word, so binary64 (ADR-0029 point 4);
  confirmed by T3a's memory record: 0x027F at the generator's start and at every step.
- **Time limits or retries** in the generation would make the output depend on the machine;
  T1a2 looks for them.
- **The writer's coverage:** seven gaps (survey §3.3.3) the adventure and town lanes close
  from their inboxes before increment 7 (RMG-Q2); one still open then is the rmg lane's,
  `cross-lane` with the user's consent.
- **The oracle model** (RMG-QUIRK-1): measured by T3a (ORACLE.md, "The memory record and the
  fixed environment"): the temporary zone's stack bytes are stable, the water zones' heap bytes
  follow the game's environment block's size (fixed for the oracle since); the model's form left open at
  increment 3's checkpoint (decision 11), and at increment 4's until step 10 (decision 19).
- **The registry's flags** (`h3_content::MAX_QUIRKS`): widened from 64 to 128 by T2c (decision 9);
  68 positions are taken (the rmg lane's 52, 53, 56 to 67); the ledger's other flags come with
  their steps (ADR-0029 point 6).

## Tasks done

The full records: `E14-log.md`. Increment 1's tasks (T1a1 to T1c3), increment 2's (T2a to T2c,
its checkpoint), increment 3's (T3a to T3e, its checkpoint), increment 4's (T4a to T4e) and
increment 5's (T5a to T5e): `E14-archive.md`.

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
