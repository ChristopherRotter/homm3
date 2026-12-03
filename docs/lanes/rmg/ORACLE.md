# RMG lane — the oracle

The original's random map generator run as the reference the port is compared with (E14 T1b1,
2026-11-23; decision 1: the same map per seed, byte for byte). The original runs under Wine in the
capture harness (`clients/capture/`, its runbook `README.md`), generates a map for given choices
and a given seed, and the oracle keeps the map's digests. **The maps are the original's output and
are never committed** (ADR-0009): they stay in `clients/out/rmg/`; the corpus's choices
(`clients/capture/rmg/corpus.toml`) and digests (`rmg/kept.txt`) are.

## How it runs

- **The seed.** The generator seeds the C library's `rand` with `time()` in seconds (0x536148);
  `crt_time` (0x6198E0, whose one caller is the generator's) reads KERNEL32's `GetLocalTime` and
  `GetSystemTime`. `xdd.dll` (the harness's DLL, `xdd.c` section 9) points `Heroes3.exe`'s two
  imports at a fixed date when `H3TIME` holds a number of seconds since 1970 UTC: with the runs'
  `TZ=UTC`, `time()` returns `H3TIME`, the seed. The executable's bytes stay as they are; the
  ack's seventeenth field says both imports are hooked. Every generated map prints its seed in its
  description (survey §1.6), and the driver checks it there.
- **The choices.** `h3rmg.py` plays the scenario screen as `h3shell.py`'s recipes do (a fresh
  start, the clock frozen from the game's first read): New Game, Single Scenario, the Random Map
  tab, a press per choice (size, levels, the human-or-computer players, their teams, the
  computer-only players, their teams, water, monsters; never Random, whose draws come from the
  game's earlier `rand` state, survey §1.1), Begin. One human, red (the screen's default seat);
  the towns stay the screen's (Random), drawn by the generator from the seed.
- **The file.** The run directory has a `random_maps/` folder (the shell's runs have none: E27 M3
  T5b recorded "Cannot create Random_Map.H3M in data directory." without it); the generator writes
  `random_map_1.h3m` there (gzip). The driver waits for a whole gzip stream, keeps it, checks the
  description's seed and choices, and stops the game. An OK box and no file means the original
  refused the choices (codes 1 to 3, survey §1.2).
- **Times:** a generation takes 2 to 3 s of real time whatever the size (XL with two levels
  included); a case about 9 s with the game's start; the corpus about 3 minutes.

```
cd clients/capture
python3 h3rmg.py one --seed 1000000000 --size M --levels 2 [--players 2 ...] [--again] [--before "<step>;..."]
python3 h3rmg.py corpus [--only <id>,...] [--twice] [--again] [--record]
python3 h3rmg.py read        # h3_map's reader over the corpus's maps (h3-map's original-data check)
python3 h3rmg.py templates   # each case's template predicted from either rmg.txt, against kept.txt
```

Setup: the client lane's staging set (`clients/capture/README.md`, "Before the first run"), then
`env -u TMPDIR clients/capture/setup.sh`. The tab's points are `adv-random`'s (E27 design §3.16).

## The corpus (32 cases)

`rmg/corpus.toml`: every size (S, M, L, XL), one and two levels (size indices 1 to 32), 2 to 8
players with and without teams, computer-only players with and without their teams, eight players
in all, water none, normal and islands, monsters weak, normal and strong, seeds from 0 to
2 147 483 647 (the last second `time()` gives) with three consecutive seconds for one set of
choices. Since T3a three cases for RMG-QUIRK-24, their seeds found by the port's template draw:
`s1-3p-2sm2i2` (2SM2i(2), whose human starts 3 and 5 have no Ownership, three players),
`s1-2p-2sm0k` and `s1-1p-c1-2sm0k` (2SM0k, whose computer starts 3 to 8 have none; two players, one
of them computer-only in the second). Since T4d1 `m1-2p-ready` (Ready or Not, M, seed 2120000037), whose connections 4-5, 6-5 and 7-5 carry the Border Guard flag: no Border Guard is placed (E14 T4d1, seven such maps tried): not for want of room, as T4d1 read it, but because the Keymaster colour +0xF5C is never initialised and matches no tent (RMG-QUIRK-27, E14 T4d2). Each `kept.txt` line: the seed and template the description names, the format, size,
levels, the decompressed map's length and the first 16 hex digits of the SHA-256 of the map
before its template table (`head=`: the header and the cells, `h3rmg.head_end`; since E14 T7c1),
of the map and of its gzip file. `h3-pack-rmg`'s corpus tests compare the port's written map with
`head=`, `bytes=` and `h3m=` (since E14 T7c2: the whole uncompressed map); `gz=` is never compared
(the game's zlib at level 6, OS 0x0B, against the writer's miniz).

## What it showed (2026-11-23)

- **Reproducible.** Each case from a fresh start in two runs of the corpus (and `m2-2p` in a third
  before them, the first map made): the same bytes, the gzip file's too (21 of 21). A second
  generation in the same game (the adventure map's System Options, Main Menu, the same choices):
  the same bytes (21 of 21) in T1b1's sandbox; not in T1b2's (below, "The phase oracle":
  `l1-4p-b`'s second map differs with that sandbox's environment). After another history before
  the generation (the Load Game menu opened first): the same bytes (3 water cases of 3). Another
  seed gives other bytes: the 21 digests differ, two cases of one seed and several of one
  template among them.
- **The memory-dependent draws** (survey §2.6: step 2's uninitialised town-type bytes, step 15's
  read past the cells) changed nothing in T1b1's runs. Wine's fresh memory is not Windows': the
  oracle cannot say what the bytes hold on Windows. T1b2 showed the draw 0x532A5B in step 2 and a
  second map that it changes (below); T1c classifies the quirk.
- **SoD's `rmg.txt`** (`H3bitmap.lod`'s, 53 templates; AB's `H3ab_bmp.lod` copy has 50) is the
  one the game reads: `h3rmg.py templates` predicts all 21 kept templates from SoD's table and
  misses 8 from AB's. The prediction confirms the reading of the template's draw: the templates
  kept by size index (islands halved) and by the zones' positions for the players and the players
  plus computers (survey §2.1), then the first `rand()` after `srand(seed)` modulo their count
  (0x549975; water not Random draws nothing before it).
- **A template's name holds a line break** as `rmg.txt` quotes it ("Meeting⏎in Muzgob"), and the
  description prints it so: the harvester of increment 2 reads quoted cells.
- **The plain writer as read** (survey §2.5): no 124 trailing zero bytes, every main town's type
  byte 0xFF, red named human in the description. `Untitled.h3m`'s three differences are the HD
  mod's, not the executable's.
- **The reader:** `h3_map` reads all 21 maps (the missing padding is accepted: no inbox item); 20
  import and validate in a game of their players; `l2-2p-c4-islands` is refused by TWN-SET-001
  (a player's main town not a town of its own): for T1c, beside survey §2.5's candidate that the
  generator writes the main town's entrance as its position.
- **The tab:** its first opening shows two levels; after a game it shows two levels again (the
  driver presses every choice anew either way).

## The phase oracle (T1b2, 2026-11-23)

**How it runs.** `h3rmg.py one|corpus --phases` sets `H3RMG`: `xdd.dll` (`xdd.c` section 10)
replaces `rand`'s two instructions after its seed's update (0x617E70) by a jump to its own code,
which logs the draw with its call site (the return address - 5) when it is on the generator's
thread between its `srand` (0x536148) and `rmg_write_map`'s return, and puts 18 calls through two
thunks: that `srand` (the log `rmg<g>.draws` opened in the run's clock folder, `seed <s>`),
`rmg_generate_map`'s (0x54C01C: `generate`; at its return the last dump and `generated <0|1>`),
the 15 steps' calls in `rmg_generate_map` (at a step's first call a `step <k>` line and the cells
as the steps before left them, `rmg<g>-<k>.cells` named by the last step that ran, 0 before step
1) and `rmg_write_map`'s (0x54C05B: `write`; at its return `end <draws> <other threads' draws>`).
Formats: `xdd.c`'s header, section 10; `h3rmg.read_cells` reads a dump. **The hooks run on their
own stack** and enter `rand` after its own call of its thread data: nothing they do writes the
game's stack below a call, whose bytes the generator reads uninitialised (step 2's temporary
zone), so a hooked run's memory is a plain run's. The check: the 21 first maps hooked are
`kept.txt`'s, and `l1-4p-b`'s second map hooked is the plain run's second map. A step that never
runs (7 without a junction zone, 11 with one level) has no dump; steps 9 and 12 draw nothing in
the corpus. About 20 minutes for the corpus with `--again --twice`; the dumps 0.06 to 2 MB each
(about 0.7 GB for the corpus's three runs, in `clients/out/rmg/`, never in git).

**Kept:** `clients/capture/rmg/phases.txt` (`corpus --phases --record`; its format since T3a),
per case: `draws=` and `log=` (the whole log's digest), `cw=` (the x87 control word, below),
`zones=` (the digest of the case's `zones.txt` lines, below; `none` without step 2's zones),
`steps=` per phase of the log (`setup`, `template`, the steps that ran, `generated`, `write`) its
draws and the digest of its draw lines as the log prints them (`<site> <value>\n`, the site in
upper-case hex; an empty phase `e3b0c44298fc`), and `cells=` each step's dump's digest. A port of
steps 1 to k compares its draws per phase (`h3rmg.phase_digests`) without the later ones, and its
cells with the dump of the same step: a divergence found at its step and draw.

**What it showed:**

- **Reproducible:** 21 of 21 logs and dumps the same from a fresh start (`--twice`); the hooks
  change no map (above).
- **The stream:** 21 454 (`s1-2p-dry`) to 500 780 (`xl2-8p-t4-islands`) draws a map, 3.13
  million in the corpus, step 10 the most (0x546154, `rmg_prototype_draw`, 1.43 million).
- **Against survey §2.6** (`h3rmg.py phases`): every draw site of the generator's range that drew
  is in §2.6's row of its step, in its order (step 1 per template zone its town type, then its
  placements, two more passes, then per zone 0x532B00 or none and 0x53BFC0; step 8 per mine
  0x545AA8, 0x54591A, its guard's three, 0x546154, 0x545D0C; ...). **Not in §2.6: a third of the
  stream** (1.03 million draws) comes from callees outside the range: the terrain painter's
  picture draws (`terrain_picture_draw` 0x5B3890 and its three kin of two picture sets: one or
  two per painted cell) in step 3 (21 of 21), step 6 (the islets and sealed shores, 12 of 21) and
  step 11 (8 of 8 two-level cases), and the road and river painter's (`road_river_picture_draw`
  0x4F9F00) in step 14 (21 of 21) and step 15 (the 16 cases with rivers). T1c1 read them
  (survey §2.7).
  Listed and never drawn: 0x537C89 (water Random; none in the corpus), step 4's far town sites
  (0x544DEC, 0x544E22, 0x545174: only in step 5), 0x546154 in steps 6 and 9 (no monolith Border
  Guard, no guard crossed).
- **0x532A5B draws in step 2** in 18 of 21 cases: once per level in most (the temporary zone, on
  the stack), 11 or 17 times with many water zones (operator new), never in `s1-2p-dry`,
  `m1-4p-t2` and `l1-8p-dry`.
- **A second map in one game can differ.** In T1b2's sandbox `l1-4p-b`'s second map is another
  map (132 431 bytes, `h3m=59ff5725…`), with H3RMG and without: its step 2 draws 0x532A5B five
  times, the first map's six, and the stream shifts from there. The environment's size alone
  moves it: a variable of 40 characters added to the game's environment makes the second map the
  first's, one of 2 000 does not (the heap's layout). The first maps stayed `kept.txt`'s in
  every run (with and without H3RMG, both paddings). The other 20 second maps are the first's.
- **Cell bits from memory.** `rmg_map_cell_reset` (0x530F10) keeps +0x14, +0x18, bits 30-31 of
  +0x24, bit 24 of +0x28 and bits 1-31 of +0x2C as the heap held them: 0 in a fresh start's first
  map; in a second map of the same game, for the S and M cases (their cells' memory reused), most
  cells differ there: +0x14, +0x18 and +0x28's bit 24 until step 6 writes them, +0x24's bits
  30-31 and +0x2C's to the end. No map changed by them. The dumps keep them as they are; `corpus
  --again` names them apart (`h3rmg.MEMORY_BITS`) and fails only on other differences.

## The memory record and the fixed environment (T3a, 2026-11-25)

**How it runs.** With `H3RMG` the hooks also write `rmg<g>.memory` beside the log (`xdd.c`'s
header, section 10): the x87 control word (`fnstcw`) at the generator's `srand` and at each step's
first call, and at each call of `rmg_zone_generator_init` 0x5329E0 (step 1's template zones at
0x53BDA1, step 2's temporary zone at 0x53E149 and water zones at 0x53E45C) the zone's 0xD4 bytes
and the zone generator's first 0x44 as memory holds them before the constructor runs (read only;
the temporary zone is the caller's stack). `h3rmg.phase_facts` checks the record against the log:
per step as many zones with a set town type as draws of 0x532A5B. **Kept:**
`clients/capture/rmg/zones.txt`, per case each step 2 zone in the call order with RMG-QUIRK-1's
fields: its kind (`temporary` per level, `water`), `set` (the town-type bytes +0x41..+0x49 not 0:
the constructor draws `rand() % set` when above 0), `towns` (+0x40..+0x49), `limits`
(+0xC..+0x1B), `m84`, `m94` and the zone generator's `g8`, in hex. `h3rmg.py memory [--against
<out>]` summarises a run's records and names the fields that differ from another run's.

**The game's environment is fixed.** The original's heap layout follows its environment block,
and the sandbox's environment differs per session (17 KB; its `PATH` holds a session's folder)
and the clock folder's path with the run (`one`'s `out/one/clock`, `corpus`'s
`out/<id>/run1/clock`). Since T3a `h3rmg.py` sets `H3_FIXED_ENV` (`h3drive.py`'s `FIXED_ENV`):
the game and every Wine command get only `HOME`, `TZ`, `WINEPREFIX`, `WINEDEBUG`, `DISPLAY`,
`ALSA_CONFIG_PATH` and the harness's `H3*` variables, sorted, `PATH` fixed, and `H3CLOCK` through
a link of one length (`original-data/wine/clock`). `--sandbox-env` gives the game the sandbox's
own environment, as every run before T3a. The block's size still follows the clone's folder,
`HOME` and the prefix: `h3rmg.py` refuses a run whose paths are not the record's
(`FIXED_PATHS`: the clone at `/home/claude/homm3`, `/root`, `/root/.wine-h3`); any `H3*` variable
reaches the game. The corpus with `--phases --twice --again --record`: about 32 minutes.

**What it showed** (2026-11-25; the measurement: 31 more starts of `m2-4p`, `l1-4p-b` and
`xl2-8p-t4-islands` by one agent, E14 log, T3a):

- **The control word** is 0x027F (53-bit precision, round to nearest, every exception masked) at
  the generator's `srand` and at every step's first call, in all 72 records of the corpus run (the
  first maps, the second maps, the fresh repeats): ADR-0029 point 4's binary64 holds.
- **Step 2's zones** (`zones.txt`): 73 in 21 cases (`s1-2p-dry`, `m1-4p-t2` and `l1-8p-dry` have
  one level and no water). The 29 temporary zones (one per level that tests positions) all have set
  town types (masks 0BB, 0B9, 09F, 1F9: 5 to 7 set), their zone generator's +8 0x73; of the 44
  water zones 42 have set ones (36 all nine), two none. Every record agrees with its log.
- **Fresh starts under the fixed environment agree:** the 24 first maps (`--twice`: maps, logs,
  cells and `zones.txt`'s form) and the measurement's repeats, whatever the variables outside
  `H3*` (5 000 characters of junk, a longer `PATH`). The bytes' values do not: the temporary
  zone's from +0x14 (the limits), the zone generator's outside +8, a water zone's +8 (`l1-4p-b`'s,
  about half the starts) and `xl2-4p-seed0`'s water town bytes differ between starts; whether a
  town byte is 0 never did.
- **What moves them is the environment block's size.** An `H3*` variable of N characters (`m2-4p`,
  about 60 values of N to 8 000) moves the water zones' bytes at a few sizes only, each flip at
  N ≡ 2 (mod 8), one 16-byte granule of the UTF-16 block: N 1-161 the record's state; 162-225
  and 226-353 other masks, the same map; 354-1002 one water zone with none set and the variant map
  (`45ae078f…`, 113 282 bytes, the one T1c2's and T2c's sandboxes saw); 1010 the record's state
  again; above it the same masks, the zone generators' +8 shifted by one and then two zones.
  `xl2-8p-t4-islands` (two temporary zones, no water zone) never moved; the temporary zone (the
  stack) never changed in any run. A map changed only where a water zone's set count crossed 0
  (one draw fewer): 9 against 8 or 5 set changed none. With `--sandbox-env` (17 KB) `m2-4p` gives
  the variant and `l1-4p-b` the old first map.
- **Against the record of T1b1 and T1b2** (the sandbox's environment then): 19 of the 21 first
  maps are `kept.txt`'s with T1b2's logs and dumps (`m2-4p` among them); `l1-4p-b`'s first map is
  T1b2's second (`59ff5725…`) and its second T1b1's first (`e1d71d2f…`), and `xl2-4p-seed0` gives
  another map (`e8336740…`, 371 991 bytes, 8XM12 still). `kept.txt` and `phases.txt` hold the fixed
  environment's maps since T3a. 23 of the 24 second maps are their first (not `l1-4p-b`'s).
- **RMG-QUIRK-24's cases** all generate; `h3_map` reads the 24 maps, 23 import and validate
  (`l2-2p-c4-islands` refused, as before). `s1-3p-2sm2i2`'s player block has red and blue only
  (its description: three humans): tan, the port's colour on position 7, which no zone has, is
  left out (`h3-pack-rmg`'s `the_corpus_starts_without_ownership_place_the_colours_as_the_original`);
  the 2SM0k cases give both players their main towns.

## The zone generators after each step (T3c, 2026-11-26)

**How it runs.** The memory record also gets, after each step k that ran (beside its dump, at the
next step's first call or at `rmg_generate_map`'s return), `generators <k> <n>` and per zone
generator of the generator's +0x10E0 in order its words +0x4 to +0x2C as signed numbers (town types
+4 and +8, terrain, x, y, z, size, the box; `xdd.c`'s header, section 10). Read only, after the
step: no hooked run changed (24 of 24 maps, logs and dumps as kept). **Kept:**
`clients/capture/rmg/layout.txt` (`corpus --phases --record`; `h3rmg.read_generators`,
`layout_lines`), per case each zone generator after step 1, its `town`, `town2`, `terrain`, `x`,
`y`, `z`, `size`; `corpus --phases` compares a run's with it (`layout ok`, `CHANGED`, `new`).

**What it showed:** 388 zone generators in the 24 cases, every one the port's (`h3-pack-rmg`'s
`the_corpus_lays_the_zones_out_as_the_original`), and the port's step 1 draws and dumps 0 and 1
have `phases.txt`'s digests (`the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_1`). Dumps 0
and 1 are the reset cells (`rmg_map_cell_reset`'s values; step 1 writes no cell), the same digest
per size and levels with the step in the header. Of the 201 zones without a town type, 55 drew -1
and 62 Castle as their second (RMG-QUIRK-12 confirmed).

## Step 2's water zones (T3d, 2026-11-26)

**Kept:** `clients/capture/rmg/water.txt` (`corpus --phases --record`; `h3rmg.water_lines`): per
case the zone generators after step 2 that step 1 did not leave so (the memory record's `generators
2`): the water zones step 2 appends, layout.txt's fields but `town2` (a water zone's +0x8 is the
heap's, its value not the same in two fresh starts); `corpus --phases` compares a run's with it
(`water ok`). The corpus run that recorded it (24 cases, `--phases`) left `kept.txt`, `phases.txt`,
`zones.txt` and `layout.txt` as they were.

**What it showed:** 44 water zones in 4 cases (`m2-4p`, `l1-4p-b`, `l1-4p-c`, `xl2-4p-seed0`; the
islands cases and the other water cases place none), some centred off the map (x = -13, y = 146 on
XL); every one the port's with `zones.txt`'s bytes (`h3-pack-rmg`'s
`the_corpus_appends_the_originals_water_zones`), and the port's step 2 draws and dumps have
`phases.txt`'s digests on all 24 (`the_corpus_draws_and_dumps_as_the_phase_oracle_to_step_2`). The
dumps after step 2 are `rmg1-2.cells` in each case's clock folder (`h3rmg.read_cells`).

## The versions and the town choices (T7e, 2026-12-03)

**How it runs.** The generator's version is the scenario dialog's +0x1898 (`random_map_generate`
0x5860E0: 0 RoE, 1 AB, 2 SoD), the slots' edition: always SoD in single play, RoE or AB only beside
such a network guest. `xdd.dll` (`xdd.c` section 10) sets it past the screen: with
`H3RMGVERSION` (`0`, `1`, `2`) or `H3RMGTOWN` (`<colour>:<town>`, comma-separated; colour 0 red to
7, town -1 Random to 8 Conflux), with or without `H3RMG`, `random_map_generate`'s call of `rmg_run`
(0x586422) goes through `rmg_thunk_jmp`, which writes the version into `rmg_parameters` +0x4C and
each named colour's town into +0x8 + 4 × colour (the caller's frame, above the call) before
`rmg_run` reads them. Only the generator sees them: the dialog, the game's `map_kind` and its
chosen towns stay the screen's (SoD, Random). The ack's eighteenth field counts the hook (22 + 1
with `H3RMG`). A case's `version = "roe" | "ab" | "sod"` and `towns = "<c>:<t>,..."`
(`corpus.toml`'s header; `one --version --towns`) set them; `facts` checks the map's format
(0x0E, 0x15, 0x1C) against the version. **The cases:** `s1-2p-roe` (2SM2a), `m2-4p-roe-dry`
(4SM4e), `l1-3p-c2-roe-islands` (5SB0a), `s2-2p-ab-islands` (2SM2h), `m1-4p-t2-ab` (4SM3i),
`xl1-4p-c2-ab-dry` (6LM10), `m1-2p-roe-conflux` (8MM0e, red's choice Conflux); recorded with
`corpus --only … --phases --record` and `plan --only … --record` (which since T7e keeps the
other cases' lines), the 25 SoD cases' lines unchanged.

**What it showed:**

- **The port equals the original on all seven** (`h3-pack-rmg`'s phase oracle tests): the
  template, every phase's draws and every step's dump, the whole log, the zone generators after
  steps 1 and 2 (18 water zones on the two islands cases), `head=`, `bytes=` and `h3m=` (RoE
  0x0E: 22 573 to 118 918 bytes; AB 0x15: 27 278 to 259 819), and a game set up on each. The
  RoE and AB layouts as T7a read them and T7b wrote them (the extra objects' AB bodies as the
  SoD editor's defaults) needed no change. `h3rmg.py read`: the seven read, imported and valid.
- **`m1-2p-roe-conflux`:** red's main town is class 98 subclass 8 (`avchforx.def`) at (55, 50,
  0), red's allowed towns the byte 0 (Conflux's bit 8 does not fit RoE's u8), as the port's
  `faithful` writes them (RMG-QUIRK-32). The original's game starts on it (a scratch run to the
  adventure map, `h3mem`): `map_kind` SoD, town 0 red's with faction 8, red's chosen faction
  (game +0x1F6B0) **0, Castle**, its hero Christian (6, a Knight) on the town's entrance; the same
  seed and choice in SoD gives chosen faction 8 and Fiur (134). With the slot's choice Random
  (the hook sets only the generator's) the game takes the header's draw
  (`map_header_town_draw` 0x51362A: no bit set, no draw, index 0); a slot's own Conflux choice
  (network play, the panel hidden) would go into the chosen factions as given
  (`scenario_dialog_begin` 0x58863E), not observed. The port's import (`h3_map`'s
  `import/town.rs`) gives such a player Conflux, `Fixed`: the original's slot-choice path, not
  its header path.

## Not yet

- The memory-dependent draws are classified (T1c2, `docs/rules/quirks-rmg.md`): step 2's
  unwritten town-type bytes (RMG-QUIRK-1) and step 15's read past the cells (RMG-QUIRK-2) are
  modelled on a fresh start's first map here, `fixed` zeroing them; the cell bits
  `rmg_map_cell_reset` leaves are not a quirk (the port zeroes them). Step 2's bytes are measured
  (T3a, above; the model's form at increment 3's checkpoint, T3d). Step 15's cell past the array
  is logged since T6d1 (`rmg1.memory`'s `past 15 48 <hex>`: the 0x30 bytes past the cell array at
  step 15's first call): zero on the 10 L and XL cases, a heap header from +0xC to +0x1F on the
  15 S and M ones (its byte +0x10 the size's), +0x24 and +0x28, the words the delta-site test
  reads, zero in all 25: land 0 without an entrance, the port's model (`rivers.rs`' `PAST`).
- **A first map varied** in T1c2's sandbox (2026-11-24: `m2-4p` another map, 113 282 bytes, in
  the corpus, as kept alone) and in T2c's (2026-11-25: the same map in the corpus and alone, step
  2's draws of 0x532A5B differing): the sandbox's environment, whose size moves the water zones'
  heap bytes (T3a, above; the clock folder's path differs between `corpus` and `one`). The fixed
  environment gives `m2-4p` `kept.txt`'s map in both.
- **The port's draws to step 1** (E14 T2c, T3c; 24 of 24): before step 1 one `549975 <the first
  rand() after srand(seed)>` each (`h3-pack-rmg`'s `the_corpus_draws_the_originals_templates`;
  in the phase oracle's two tests since the corpus tests' time, 2026-12-02),
  step 1's as above; the steps after it come with T3d on.
- **The corpus's objects** (T1c2, survey §3.3): 47 458 objects of 115 classes; `h3_map` reads all
  21, 20 import and validate; `l2-2p-c4-islands` is refused because Dragons' zone 32 makes a
  neutral town purple's main town (RMG-QUIRK-23; the original starts it), not by the entrance
  convention, which is the editor's own.
- The oracle covers the choices without Random and one human; a town choice only through the
  parameters' hook (T7e: red's Conflux in RoE), more humans (the advanced options' seats) not yet.
