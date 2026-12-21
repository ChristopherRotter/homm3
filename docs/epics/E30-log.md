# E30 — log

The record of E30's tasks (`docs/epics/E30-custom-map-generator.md`): what each built, measured and
decided, beyond the one line in the epic file. Newest last; grep the task id (`## T1a`), never read
whole.

## T1a — the layout's objectives measured (2026-12-21, increment 1)

- **Built:** `h3_rmg::LayoutMeasure` (`crates/h3-rmg/src/objective.rs`): `LayoutMeasure::new` over a
  `StepState` at step 6's end gives each `LayoutObjective` as a ratio `Measured { value, of }` with a
  `score` in ten-thousandths (0 the best, `WORST` 10 000 the worst, 0 with nothing to measure), and
  per template zone a `ZoneMeasure` (land, target, the errors) for the lab's drawings and T1b's worst
  zones, and per connection a `ConnectionMeasure` (its levels, whether its zones meet, its ways; added
  with T1b). Integers only; one pass over the cells and one flood.
- **The seam:** `StepState` carries the kept template and, from step 6 on, `Connected`, which now
  records per connection the `Way`s step 6 made for it (land, shipyard, gates, monoliths, broken
  monoliths). The original keeps no such record; nothing it does reads it, so no draw or cell moved
  (the phase oracle's digests and the kept maps unchanged, `RMG_GENERATOR_VERSION` still 2).
- **The ids:** `RMG-AIM-001` to `-011` (an *aim*; `OBJ` is the objects' prefix), `kind = "design"`.

  | Id | Name | Unit |
  |---|---|---|
  | 001 | `teleports` | connections made by monoliths |
  | 002 | `shipyards` | connections made by a shipyard |
  | 003 | `unmade` | connections without a whole way |
  | 004 | `apart` | same-level connections without a common border |
  | 005 | `ungated` | cross-level connections whose boxes do not overlap |
  | 006, 007 | `size`, `worst_size` | the zones' mean and worst error against their target |
  | 008 | `spread` | the zones' mean spread (0 a disc) |
  | 009 | `pieces` | land outside its zone's largest piece |
  | 010 | `levels` | the two levels' land per demand |
  | 011 | `no_zone` | cells of no zone |

- **Agent decisions** (change freely):
  - **Shipyards apart from monoliths** (the epic had both as one "fallback ways" objective): on a map
    with water a crossing by sea can be what the user wants, so each has its own weight.
  - **`unmade` added:** RMG-CON-017 skips a monolith that finds no position and still counts the
    connection as made, so a template connection can silently not exist; the natural hard bound (0).
  - **The target share goes with the base size's square, per level.** The original reads a base size
    as a length: it places two zones their bases' sum apart (RMG-ZON-003, -004) and scales a base as
    it scales a position (RMG-ZON-006), so a zone is a disc of that radius and its area goes with the
    square. The input does the same. The share is of the land of the zone's own level; `levels` holds
    the split between them, so the two do not count one fault twice.
  - **The spread by the second moment,** not by the perimeter (the input's Polsby–Popper): step 2's
    jagged borders lengthen every perimeter by their draws, whatever the layout.
  - **A common border by the zone byte,** water included, so the objective says something on islands
    too.
  - A zone's connection to itself (6LM10's zone 13) and step 2's water connections are left out: no
    layout changes them.
- **First numbers** (the oracle's cases, pinned in `the_originals_layouts_are_measured`): on
  `m1-4p-t2` exactly the connections without a common border became teleports; the mean size error
  is 14 to 39 %, the worst zone's up to 81 % (`m2-2p`).

## T1b — the baseline (2026-12-21, increment 1)

- **Built:** `h3-pack-rmg`'s example `layouts` (port-only, threads): every template the original keeps
  × size × levels × water × seeds, stopped after step 6, scored by T1a's measure; and, apart, the time
  of whole generations. The tables, the commands and what they say:
  `docs/rules/surveys/E30-baseline.md` (4 736 cases with two players, 3 870 with every count).
- **The findings the next tasks build on** (the survey's section 1): teleports come almost only from
  zones that do not meet, so `apart` and `ungated` stand in for them during the optimisation; the
  original's zones follow the template's sizes weakly (land with about the base's square root), and
  miss even equal targets by a fifth; the optimiser's budget is about 20 ms on S to 0.7 s on two-level
  XL.
- **Agent decisions** (change freely):
  - **A seed sought per template,** not the original's draw over random settings (the census of E14
    T7e): the draw favours the templates kept for many settings, and a template's row would rest on a
    few maps.
  - **Computer-only players only where a template needs them** (Gauntlet, South of Hell): they change
    which templates are kept, not how a layout is made.
  - **Means, the share of maps with a teleport and the worst zone,** not quantiles: a score is itself
    a ratio over a map's zones or connections. The lab compares on the same seeds, map by map.

## T1c — the lab (2026-12-21, increment 1)

- **Built:** `h3-pack-rmg`'s example `lab` (`examples/lab/`; its head has the options): a variant lays
  the zones out, the ported steps 2 to 6 run on that layout, T1a's objectives score the map beside the
  original's own on the baseline's cases (shared with `layouts` through `examples/cases/`). No new
  dependency.
- **The entry** (decision 4): `Trace::lay_out` and `LabInput` in `h3-rmg` behind its feature `lab`,
  called once step 1 has scaled the zones to the map and before it draws their terrains, so a zone's
  terrain and all of steps 2 to 15 follow the new positions, levels and sizes. Only the example turns
  the feature on; without it the code is the same but for one loop split in two.
- **The model** (`model.rs`): the zones' Voronoi cells cut as polygons in floats, step 2's added points
  (RMG-ZON-010, -011) included, and from them an estimate of the objectives. Its unit of work is the
  *pair of sites* looked at, about 100 000 a ms here: a count for decision 6's budget.
- **The variants,** each writing a position, a level and a size per zone:
  - `input`: the user's project's two-stage annealing (`E30-design.md` §2) with a proper Metropolis
    rule and the compactness its stage 2 meant; the forces' scale is the lab's choice.
  - `hybrid`: the input's stage 1 for half of the work, then an annealing on the model's estimate of
    the objectives themselves (`refine.rs`), one zone moved at a time.
  - `warm`: that second annealing from the original's own layout.
- **One number to compare by,** `cost`: the objectives' mean in %, weighted 4 `teleports` and
  `unmade`, 2 `size`, 1 `worst_size`, `spread`, `levels`, `no_zone`. Provisional: the weights are the
  presets' business (decision 1).
- **The runs:** `--variants original`; the same with `--tries 8`; `--variants input,hybrid,warm --work
  0.5 --tries 4`; once with `--players 2 --templates`, once with `--every 3` over every player count.
  *Tries* are whole layouts, each taken through steps 2 to 6 and measured there, the least cost kept.
  Four tries at half the work take about the budget (the median per map 20 ms on S to 540 ms on
  two-level XL), eight seeds of the original too, a little over it on XL.

Two players, every template kept for them (592 cases; one map of the original's fails at step 6):

| variant | maps | cost | with teleports % | teleports | size | worst_size | spread | levels | no_zone |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 591 | 13.1 | 64 | 11.3 | 21.2 | 44.1 | 18.1 | 33.0 | 10.1 |
| the original, best of 8 seeds | 592 | 9.4 | 41 | 5.2 | 17.5 | 35.8 | 16.0 | 21.7 | 9.7 |
| `input` | 592 | 7.4 | 31 | 4.2 | 13.4 | 29.3 | 12.5 | 19.5 | 5.7 |
| `hybrid` | 592 | 6.4 | 22 | 2.1 | 11.9 | 26.0 | 14.5 | 15.6 | 5.8 |
| `warm` | 592 | 7.1 | 24 | 3.2 | 12.5 | 27.1 | 15.4 | 17.7 | 7.2 |

Every player count, each third case (215):

| variant | maps | cost | with teleports % | teleports | size | worst_size | spread | levels | no_zone |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 214 | 13.3 | 66 | 10.9 | 22.5 | 45.4 | 18.2 | 32.8 | 10.4 |
| the original, best of 8 seeds | 215 | 9.6 | 42 | 5.1 | 18.1 | 36.9 | 16.1 | 20.7 | 10.3 |
| `input` | 215 | 7.5 | 29 | 3.5 | 14.2 | 31.3 | 12.4 | 19.6 | 6.2 |
| `hybrid` | 215 | 6.5 | 19 | 1.6 | 12.6 | 27.1 | 14.7 | 15.8 | 6.6 |
| `warm` | 215 | 7.0 | 21 | 2.6 | 12.9 | 27.8 | 15.4 | 17.5 | 7.0 |

By settings, two players: `cost` (and the maps with a teleport, in %):

| | original | best of 8 | `input` | `hybrid` | `warm` |
|---|---:|---:|---:|---:|---:|
| none, 1 | 14.6 (70) | 10.8 (45) | 6.7 (19) | 6.4 (16) | 7.2 (21) |
| none, 2 | 15.2 (55) | 11.3 (29) | 8.7 (41) | 7.1 (30) | 7.9 (23) |
| normal, 1 | 13.1 (75) | 9.6 (52) | 7.1 (22) | 6.5 (18) | 7.8 (32) |
| normal, 2 | 12.7 (49) | 9.2 (32) | 8.7 (44) | 7.0 (27) | 7.8 (23) |
| islands, 1 | 10.7 (71) | 7.0 (54) | 4.5 (17) | 4.1 (17) | 4.6 (26) |
| islands, 2 | 12.8 (63) | 9.5 (32) | 9.5 (48) | 7.7 (26) | 8.0 (21) |
| S, 1 | 12.8 (67) | 8.1 (41) | 5.9 (14) | 6.2 (19) | 6.3 (19) |
| S, 2 | 11.5 (34) | 7.7 (18) | 8.5 (42) | 7.0 (25) | 7.5 (12) |
| M, 1 | 12.6 (66) | 8.4 (44) | 5.0 (11) | 4.8 (7) | 5.6 (24) |
| M, 2 | 12.6 (52) | 9.3 (24) | 7.8 (36) | 6.4 (19) | 7.0 (16) |
| L, 1 | 12.1 (75) | 9.1 (52) | 6.5 (27) | 5.7 (22) | 6.6 (28) |
| L, 2 | 15.5 (78) | 11.9 (44) | 10.5 (62) | 8.4 (36) | 8.9 (31) |
| XL, 1 | 13.1 (81) | 10.3 (67) | 6.7 (25) | 5.7 (23) | 7.1 (33) |
| XL, 2 | 17.3 (78) | 13.8 (58) | 11.1 (50) | 8.7 (45) | 9.8 (48) |

By template, two players, the same two numbers (7 cases or more each but one: a guide, no ranking):

| template | maps | original | `input` | `hybrid` | `warm` |
|---|---:|---:|---:|---:|---:|
| Small Ring | 7 | 6.7 (14) | 5.4 (0) | 4.6 (0) | 4.5 (0) |
| Ring | 17 | 7.2 (12) | 4.8 (0) | 4.1 (0) | 5.3 (6) |
| Dragons | 13 | 15.8 (92) | 15.2 (85) | 13.7 (100) | 13.7 (77) |
| Ready or Not | 17 | 19.5 (88) | 14.5 (47) | 10.0 (12) | 10.5 (18) |
| Worlds at War | 13 | 17.6 (100) | 11.5 (38) | 8.9 (38) | 9.4 (62) |
| Meeting in Muzgob | 10 | 17.7 (70) | 12.7 (20) | 9.7 (10) | 10.5 (10) |
| Newcomers | 13 | 12.3 (23) | 7.5 (0) | 6.3 (0) | 6.6 (0) |
| Dwarven Tunnels | 13 | 17.3 (92) | 8.5 (77) | 6.5 (54) | 8.5 (77) |
| 2SM2a | 7 | 8.4 (0) | 4.4 (0) | 4.3 (0) | 3.8 (0) |
| 2SM2b | 14 | 7.2 (14) | 4.9 (0) | 4.5 (0) | 4.4 (0) |
| 2SM2b(2) | 14 | 7.9 (21) | 5.1 (0) | 4.8 (0) | 4.8 (0) |
| 2SM2c | 7 | 12.7 (71) | 9.0 (71) | 8.8 (57) | 8.7 (57) |
| 2SM4d | 22 | 11.9 (73) | 6.6 (27) | 5.6 (14) | 6.0 (9) |
| 2SM4d(2) | 15 | 11.6 (87) | 5.2 (20) | 4.7 (0) | 5.0 (0) |
| 2SM4d(3) | 15 | 13.7 (93) | 6.3 (27) | 5.3 (13) | 6.1 (13) |
| 2SM2f | 17 | 10.3 (35) | 4.6 (0) | 4.4 (0) | 4.9 (0) |
| 2SM2f(2) | 17 | 10.6 (24) | 4.8 (0) | 4.4 (0) | 5.0 (0) |
| 2SM2h | 14 | 10.4 (64) | 4.7 (14) | 5.0 (14) | 5.8 (21) |
| 2SM2h(2) | 14 | 9.3 (64) | 5.7 (29) | 5.5 (21) | 6.4 (21) |
| 2SM2i | 14 | 7.1 (0) | 4.6 (0) | 3.9 (0) | 4.5 (0) |
| 2SM2i(2) | 14 | 7.9 (14) | 5.6 (21) | 4.6 (0) | 4.6 (0) |
| 2SM0k | 14 | 12.4 (71) | 7.0 (0) | 6.9 (7) | 7.3 (7) |
| 4SM0d | 22 | 13.0 (73) | 6.4 (23) | 5.6 (9) | 5.8 (5) |
| 4SM4e | 13 | 13.2 (85) | 6.1 (38) | 6.0 (31) | 6.9 (46) |
| 4SM4e(2) | 10 | 14.6 (90) | 6.2 (40) | 4.9 (20) | 6.3 (30) |
| 4SM0f | 11 | 9.4 (27) | 5.4 (9) | 5.4 (18) | 5.4 (9) |
| 4SM0g | 11 | 14.6 (91) | 5.5 (27) | 5.4 (9) | 5.9 (9) |
| 4SM3i | 13 | 12.1 (46) | 4.9 (0) | 5.1 (8) | 5.5 (0) |
| 6SM0b | 10 | 14.0 (100) | 7.1 (50) | 5.6 (20) | 7.1 (40) |
| 6SM0d | 14 | 9.1 (21) | 5.8 (0) | 5.4 (7) | 5.2 (0) |
| 6SM0e | 7 | 14.8 (86) | 6.7 (43) | 5.6 (14) | 7.4 (43) |
| 8SM0c | 10 | 19.6 (100) | 10.9 (100) | 9.3 (100) | 10.6 (100) |
| 8SM0f | 10 | 16.5 (70) | 6.3 (10) | 5.8 (10) | 6.4 (10) |
| 3SM3d | 7 | 15.2 (86) | 5.5 (29) | 5.1 (29) | 6.6 (57) |
| 8MM6 | 13 | 19.7 (100) | 11.1 (85) | 9.2 (85) | 12.4 (100) |
| 4MM2h | 4 | 9.6 (25) | 5.0 (0) | 4.1 (0) | 3.9 (0) |
| 8MM0b | 10 | 15.8 (100) | 9.1 (100) | 5.5 (20) | 5.7 (10) |
| 8MM0e | 7 | 14.4 (100) | 9.1 (71) | 5.7 (14) | 7.6 (43) |
| 6LM10 | 10 | 23.0 (100) | 17.2 (100) | 15.0 (100) | 17.3 (100) |
| 6LM10 | 10 | 22.5 (100) | 16.6 (100) | 13.1 (100) | 14.6 (100) |
| 8XM12 | 7 | 18.7 (100) | 6.2 (14) | 5.9 (0) | 5.9 (0) |
| 8XM8 | 10 | 22.4 (100) | 10.9 (100) | 11.2 (90) | 16.7 (100) |
| 3SB0b | 14 | 11.9 (50) | 5.5 (14) | 4.6 (7) | 5.5 (7) |
| 3SB0c | 10 | 13.6 (100) | 6.7 (40) | 5.2 (10) | 6.0 (30) |
| 5SB0a | 14 | 13.1 (71) | 7.1 (36) | 5.9 (7) | 6.8 (14) |
| 5SB0b | 14 | 12.5 (86) | 8.0 (79) | 7.5 (79) | 7.4 (57) |
| 7SB0b | 17 | 12.6 (76) | 6.5 (12) | 5.7 (12) | 5.4 (0) |
| 7SB0c | 13 | 9.8 (46) | 6.3 (8) | 5.0 (0) | 5.6 (8) |

- **What they say:**
  - **`hybrid` halves the original's cost** (6.4 against 13.1) and is under it on every one of the 48
    templates, the connections made by monoliths from 11.3 % to 2.1 %, the size errors from 21 to 12 %.
    It is the lab's best variant and the candidate for increment 2.
  - **Rerolling the original alone gets about halfway** (9.4): the comparison any optimiser must win.
  - **Tries measured on the real map are worth more than a longer search:** on each fourth case
    `hybrid` scores 6.7 with four tries at half the work and 7.8 with one at the whole. The model misses
    what step 2's jagged borders do, so its best layout is not always the map's.
  - **The model's word on a connection holds where it says "meets"** (0.3 % teleports on one level,
    0.7 % on two); where it says not, half still get a land way or a gate.
  - **What stays:** two-level maps from L on (8.4, 8.7), and templates whose graph is dense for their
    zones (Dragons, 8SM0c, both 6LM10, 8XM8, 8MM6: nearly every map keeps a teleport).
- **The least zones need no floor** (T1b's open point). On the 14 templates with unequal base sizes
  (`--mixed --whole`, 165 cases taken through every step) no map of `hybrid`'s is refused, and it holds
  as many towns and mines as the original's (12.0 and 47.5 a map, the original's 12.0 and 47.6; the
  objects 3 956 against 3 507) although its least zone is nearer its target. Only Dragons (24.0 towns
  for 24.4, 30.9 mines for 31.0) and Meeting in Muzgob (10.0 towns for 10.1) lose anything. A floor of
  250 cells (`--tune floor=250`) brings back Dragons's mines, no towns, and costs 0.1 overall. An option at most, no default.
- **For T1d and the checkpoint:**
  - **The size word shapes the look,** and no objective measures the look. Step 2 takes from it how far a
    border may jag and how far its added points stand off. At 0.6 of the disc's radius (`--tune
    size=0.6`) the sizes get better (11.3 % for 12.9) but the borders straighter, and the unused land
    grows (9.3 % for 5.6). Phase 1 keeps the factor 1 and leaves the look to phase 2's measure.
  - **Water:** the added points become water zones, so a layout also decides how much sea a map with
    normal water gets; nothing measures that either. An objective for it, or left free?
  - `apart` and `ungated` are not what to optimise: a gate needs common ground (about 100 cells do,
    `ground`), a passage a border of about 6 (`border`), more than T1a's measures ask for.
- **Agent decisions** (change freely): the features stop at the example, so no gate builds it (TRAPS,
  "E30's lab"); `EDGE_ROOM` and `risk` in the model keep a zone's centre off the borders, since step 2
  leaves a zone empty whose centre lies on one (RMG-QUIRK-25); a variant of the plain annealing from
  random positions was dropped (`--tune split=0` gives it, `hybrid` was better).

## T1d — the ADR draft and the checkpoint (2026-12-21, increment 1)

- **The draft:** `docs/lanes/rmg/adr-drafts/objective-map-generator.md`, ten points on T1c's findings.
- **Integers or floats** (its point 6), measured for the draft. The lab's cell cutting written three ways
  in a scratch program (`rustc -O`, overflow checks on, random sites, the least of 12 runs):

  | side, sites a level | plain `f64` | checked `f64` (`Real`'s form) | `i64`, 1/256 cell |
  |---|---:|---:|---:|
  | 36, 10 | 346 ns a cell | 511 | 567 |
  | 72, 20 | 569 | 787 | 913 |
  | 144, 40 | 949 | 1 329 | 1 390 |

  The integers' areas differ from the floats' by 0.02 to 0.04 of a map cell on average (0.23 at worst),
  their spread by 0.001 to 0.002 (0.012 at worst), their corners' number in 0.1 % of the cells or fewer.
- **What less work costs,** `hybrid` with four tries on each fourth two-player case (148): `--work 0.5`
  6.7, `0.25` 7.0, `0.12` 7.4. The integers' slower cutting costs less than the step from the first to
  the second.
- **No transcendental is needed:** the acceptance by a table of 1 024 logarithms, the temperature in 64
  steps and half a square root for the logarithm in the input's pull across the levels give the same
  scores within the runs' noise (`input` 7.6 as before, `hybrid` 6.8 for 6.7, `warm` 7.1 for 7.3).
- **The sea,** counted in the lab for the checkpoint (level 0's share of water after step 6, two
  players; `hybrid` on each second case, four tries, `--work 0.5`):

  | water, levels | the original: mean (median) | `hybrid` | `hybrid`, `size=0.6` (each fourth) |
  |---|---:|---:|---:|
  | normal, 1 | 18.0 % (0.1) | 5.7 % (5.1) | 21.0 % (29.3) |
  | normal, 2 | 19.5 % (0.1) | 8.9 % (7.1) | 20.4 % (22.6) |
  | islands, 1 | 49.7 % (57.2) | 35.1 % (34.3) | 47.9 % (54.8) |
  | islands, 2 | 48.1 % (55.0) | 32.7 % (31.6) | 44.6 % (55.2) |

  Half of the original's normal maps have next to no sea, others over 60 %. T1c's `hybrid` makes less
  sea than the original on average, which its cost does not show; the size word's factor steers it.
- **The checkpoint** (RMG-Q5; the epic's decisions 9 to 13): the draft, the default weights and the
  target's square confirmed; the template by name and the sea added; increment 2 cut into T2a to T2e
  with the sea first.
