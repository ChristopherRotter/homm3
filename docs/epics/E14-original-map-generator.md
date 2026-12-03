# E14 — The original's random map generator

Status: **done** (2026-12-03, T7f; decision 39). Increments 1 to 7 are closed (2026-11-24, RMG-Q2;
2026-11-25, decision 10; 2026-11-27, decision 11; 2026-11-30, decision 19; 2026-12-01, decision 24;
2026-12-02, decision 32; 2026-12-03, decision 39): the original's generator ported, the whole `.h3m`
equal to the original's per template table, choices and seed on the oracle's 32 cases (25 SoD, 7 RoE
and AB), a game set up on a generated map, `h3 rmg generate`. The rmg lane refines E30 next
(decision 39). The record of every done task: `E14-log.md`. The closed increments' scopes, task
lists and exit criteria, and decisions 9 to 39: `E14-archive.md`. · Lane: **rmg** (opened at this
refinement) · Prerequisite of E30 (the custom generator) · Consumers: the client lane (the shell's
Begin, CLT-STUB-12) and the server lane (a game offered on a random map), both in their inboxes
since T7f; the adventure lane (the import of a generated map, the writer)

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
   (`faithful` on, `strict-fixed` off); six increments, 2 to 7, in the run's order (the archive's
   "Increments 2 to 7").

Decisions 9 to 39 (the user's calls at each increment's checkpoint and between them) are in
`E14-archive.md`, "Decisions 9 to 39".

**Agent decisions** (change freely):

- E14 T7e's census is an example of `h3-pack-rmg` (`examples/census.rs`, release): port-only cases
  drawn from their index, each taken through generation, the writer, the reader, the import and a
  game's setup in all three formats and both profiles; its findings go into the log, never into a
  gate (the property test is the gate).
- The census's two `strict-fixed` failures repaired inside their flags' off sides (E14 T7e):
  RMG-QUIRK-27's (the Border Guards exist): a two-way monolith's guard marks no cell that holds an
  object, as the gates' and the land ring's marks already do (a second Border Guard on the first's
  cell made the import refuse the map); RMG-QUIRK-24's (no phantom start 7): the template filter
  counts owned start zones only (a kept template could not seat the humans: `Exhausted`).
- An RoE map's player whose main town is a Conflux town gets Conflux in its factions (TWN-SET-001's
  import, E14 T7e; the town lane's inbox to review). `RMG_GENERATOR_VERSION` 2: `strict-fixed`'s
  maps changed for some seeds (E14 T7e).

- `h3 rmg generate` (E14 T7d2): the tab's Random choices are drawn from `--choices-seed`, the
  generator's seed by default (RMG-SET-001: the original's stream is the game's state); the
  provenance prints the resolved settings as the command's own options, water's Random kept (the
  generation draws it, its result on a line of its own), so a run with them and the seed gives
  the same map; the defaults: size M, one level, red human, the towns, players and computers
  random, no teams, normal water and monsters, SoD.

- RMG-QUIRK-21's description fixed (`quirk.rmg.cosmetic` off, E14 T7c3): the humans are the
  colours the setup marks human and the computers the rest of the players and the computers, so
  the two add up to the players and computers as run (the ledger names only the humans' count).

- The banned artifacts 127 and 128 that `rmg_write_header` sets besides the combinations
  (0x54A78D, 0x54A790) are a constant of `h3_map::generated`, as `h3_map::writer`'s format
  defaults are (E14 T7c1); the combinations come from the core's artifacts (their parts).
- The header's allowed towns and main towns per colour are `h3_rmg::Colours`' (the teams' code,
  which already walks the same zone generators), the writer's input `h3_map::generated`'s (E14
  T7c1).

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

## Closed increments

Their scope, task lists and exit criteria are in `E14-archive.md`, with decisions 9 to 39 (cited as
"E14 decision N"; `git grep -n '^39\. ' docs/epics/E14-archive.md`). Decisions 1 to 8 and the agent
decisions stay here. What still binds later work (E30, the other lanes' use of the generator) is in
ADR-0029, the catalog `docs/rules/catalog/rmg.toml` and the ledger `docs/rules/quirks-rmg.md`.

| Increment | Closed | Tasks | Decisions | Content |
|---|---|---|---|---|
| 1 | 2026-11-24 | T1a1–T1c3 | 1–8 | the reading's map (the generator's call closure), the oracle under Wine and the phase oracle, the survey, the quirk ledger, the ADR draft (ADR-0029) |
| 2 | 2026-11-25 | T2a–T2c | 9–10 | templates, the stream, the start: `h3-rmg` and `h3-pack-rmg`, `CrtRand`, the three tables harvested, the rmg part, the settings, the template's choice, the positions |
| 3 | 2026-11-27 | T3a–T3e | 11 | zones and terrain: steps 1 to 3 and the terrain painter |
| 4 | 2026-11-30 | T4a–T4e | 12–19 | towns and connections: steps 4 to 7 (the guards, the gates, monoliths, shipyards and Border Guards) |
| 5 | 2026-12-01 | T5a–T5e | 20–24 | mines and treasures: steps 8 to 10, the object generators |
| 6 | 2026-12-02 | T6a–T6d2 | 25–32 | rock, shores, obstacles, roads, rivers: steps 11 to 15, the road and river painter, the teams' draw (the whole stream equal to the phase oracle on 25 of 25) |
| 7 | 2026-12-03 | T7a–T7f | 33–39 | the file and the game: `h3_map::generated` (the whole `.h3m` equal on the 25 SoD cases and 7 RoE and AB cases), a game set up on each, `h3 rmg generate`, the census (3 079 maps, three formats, both profiles), the bench workload `generate-xl`; the client's and server's inboxes |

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
- **The writer's coverage:** survey §3.3.3's nine gaps, closed by T7b (`cross-lane`, decision 32)
  through `writer::Layout` and `write_laid_out`; what is left shows at T7c's byte comparison
  (SoD) and T7e's RoE and AB cases (the extra objects' AB bodies are the SoD editor's defaults).
- **The oracle model** (RMG-QUIRK-1): measured by T3a (ORACLE.md, "The memory record and the
  fixed environment"): the temporary zone's stack bytes are stable, the water zones' heap bytes
  follow the game's environment block's size (fixed for the oracle since); the model's form left open at
  increment 3's checkpoint (decision 11), and at increment 4's until step 10 (decision 19).
- **The registry's flags** (`h3_content::MAX_QUIRKS`): widened from 64 to 128 by T2c (decision 9);
  80 positions are taken since T7e (the rmg lane's 52, 53, 56 to 72 and 74 to 79); the ledger
  has no open candidate since T7e (ADR-0029 point 6).
