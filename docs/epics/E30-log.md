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

- **The draft** (`docs/adr/0032-objective-map-generator.md` since T2b), ten points on T1c's findings.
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

## T2a — the sea (2026-12-22, increment 2)

- **Built:**
  - **RMG-AIM-012 `sea`** (`crates/h3-rmg/src/objective.rs`): `LayoutMeasure::new(state, sea)`, the
    target in ten-thousandths, none without water; `LayoutObjective::Sea`, the last of twelve;
    `SEA_TARGETS` (2 000, 5 000) and `sea_target(water, targets)`, the one home of the defaults. Every
    cell of water on level 0 counts.
  - **The baseline's column** and tables of the shares of water (`E30-baseline.md`, sections 1.8 and 2
    to 4). The other columns came out digit for digit as before.
  - **The lab:** the model estimates the sea, a layout carries the common factor of its zones' sizes,
    `refine` moves it. New: `--wet`, `--from`, `--tune` names `sea` (the weight, the search's and the
    cost's), `scale`, `least`, `most`, `kinds`, `bare` (question 2 below); tables of the sea and the factor; the cost without the sea.
- **The error's form:** 1 − min / max, the module's `error`: the sea is one more region with a size to
  meet. No sea is the worst, half the target and twice it are equally wrong, and a bound means the same
  for both targets. The distance over the most it could be gives a map without a drop of sea only 25 %
  at the target 20 %, and half of the original's normal maps are such. For the search the form hardly
  matters: on 202 maps, all measured by the chosen form, 7.2 with it, 7.4 with the other (7.1 at twice
  the weight).
- **The original** (baseline): normal water 18 to 22 % of level 0 on average, but over half of the maps
  have under 1 % and a quarter over 40 %; islands about 50 %. Its `sea` error is 78 to 80 % with normal
  water, 28 to 35 % with islands.

### For the port: how the factor enters

- **The layout** holds one `factor` for all zones and both levels. A zone's size word is `max(1,
  round(radius · factor))`, the radius that of the disc of its share of the map (T1c); every use reads it
  through `Layout::size`. Step 2's points stand two sizes off, a point is kept only if ten times its
  distance to every zone is at least 8 · (that zone's base + its size), the jag is bounded by it, and the
  zone generator gets it.
- **The start** is 1, through the whole of stage 1, whose discs do not know the factor. Without water it
  stays 1, no draw is added and nothing differs from T1c.
- **The moves** of `refine`: a zone is drawn, then one `u`. Under 0.1 it swaps with another; under 0.2 it
  changes level, or, where it may not, goes to the middle of its neighbours; under 0.3 it goes there too;
  **with water, under 0.4 the factor moves** (the drawn zone is not used); else the zone's small step.
- **The factor's move:** add `(u1 + u2 − 1) · (0.02 + 0.3 · left²)`, `left` the share of the work still to
  do, and clamp to 0.25..1.25. Both levels are cut again. Accepted as every move is.
- **The score** gains `weight · (1 − min/max)` of the estimated share and the target, weight 1 beside
  `size` 2 and the misses 4.
- **The land on level 0,** per zone, from its Voronoi cell (area, perimeter in cells):
  - normal water: `area + 1.6 · coast`, `coast` the length of its borders with step 2's points;
  - islands: `0.5625 · area + 2.9 · perimeter − 150`, clamped to 0..`area` (step 3 pulls the corners in);
  - level 1, and no water: `area`.
- **Who uses which:** the sea and `levels` the land; `size`, `worst_size`, `no_zone` the area, as before.
  With the land behind `levels` too, two-level islands went from 8.6 to 7.9 (`levels` 32 to 18 %).
- **How good the estimate is:** fitted by least squares on maps of each fourth case; on second seeds it is
  off by 1.6 to 2.3 points of level 0 with normal water and 2.7 to 3.8 with islands (about 6 on S).

### How the factor is best searched

Two players with water, `--wet --every 4` (101 maps), cost at weight 1, before the land formulas were
final; runs differ by 0.1 to 0.2 without a cause:

| the factor | cost |
|---|---:|
| fixed at 0.6 | 9.4 |
| fixed at 1 | 8.2 |
| start 0.6, local moves | 8.2 |
| start 0.8, local moves | 7.9 |
| **start 1, local moves** | **7.6** |
| the same, three in ten of them anywhere in the range | 7.7 |
| the same, a scan of 21 factors first | 7.8 |

On 202 maps (`--every 2`): four fixed factors over the tries 7.8 against 7.2; the factor's share of the
moves 0.05, 0.1, 0.2: 7.2, 7.2, 7.1; level 1 kept at factor 1: 7.4. Two later ideas against maps left dry,
stage 1's discs made smaller by the sea and a slope below the threshold, gave 7.1 each and together
against 7.0, and were dropped.

### The runs

`--variants original`; the same with `--tries 8`; `--variants input,hybrid,warm --work 0.5 --tries 4`; with
`--players 2 --templates`, with `--every 3`, and (without the 8 tries) with `--players 2 --seeds 2 --from 1
--every 4`. The last takes second seeds alone: the constants and the rule were chosen on first seeds.

Two players, every template (592 cases):

| variant | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 15.0 | 13.1 | 64 | 11.3 | 21.2 | 44.1 | 18.1 | 33.0 | 10.1 | 53.5 |
| the original, best of 8 seeds | 11.3 | 9.5 | 41 | 5.3 | 17.4 | 35.8 | 15.8 | 22.4 | 10.4 | 46.4 |
| `input` | 9.2 | 7.4 | 32 | 4.2 | 13.4 | 29.5 | 12.5 | 19.7 | 5.7 | 44.6 |
| `hybrid` | 7.0 | 6.4 | 20 | 2.0 | 11.9 | 25.7 | 13.3 | 12.6 | 9.1 | 20.3 |
| `warm` | 7.7 | 7.2 | 29 | 3.6 | 12.1 | 26.6 | 14.0 | 14.4 | 11.1 | 17.4 |

Every player count, each third case (215):

| variant | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 15.2 | 13.3 | 66 | 10.9 | 22.5 | 45.4 | 18.2 | 32.8 | 10.4 | 53.6 |
| the original, best of 8 seeds | 11.5 | 9.7 | 42 | 5.2 | 18.1 | 36.9 | 15.9 | 21.5 | 11.2 | 46.5 |
| `input` | 9.3 | 7.6 | 30 | 3.6 | 14.3 | 31.3 | 12.5 | 19.7 | 6.3 | 43.5 |
| `hybrid` | 7.1 | 6.5 | 19 | 1.7 | 12.4 | 26.9 | 13.6 | 12.0 | 9.7 | 19.5 |
| `warm` | 7.7 | 7.3 | 27 | 3.2 | 12.6 | 28.0 | 14.3 | 14.1 | 11.1 | 16.9 |

Second seeds, two players, each fourth case (296); the last row is `--tune scale=0,sea=0`:

| variant | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 15.2 | 13.3 | 67 | 11.6 | 21.4 | 44.4 | 17.8 | 33.5 | 10.2 | 52.9 |
| `input` | 9.2 | 7.4 | 33 | 4.2 | 13.5 | 29.1 | 12.7 | 19.5 | 5.8 | 44.8 |
| `hybrid` | 7.2 | 6.5 | 21 | 2.3 | 12.1 | 26.4 | 13.4 | 12.6 | 9.5 | 19.6 |
| `warm` | 7.7 | 7.3 | 29 | 3.5 | 12.6 | 27.2 | 14.1 | 14.6 | 10.7 | 17.3 |
| `hybrid`, no sea in the search | 6.3 | 6.3 | 19 | 1.9 | 12.4 | 26.4 | 14.6 | 13.1 | 6.1 | 49.0 |

By settings, two players, first seeds: `cost` (and the maps with a teleport, in %):

| | original | best of 8 | `input` | `hybrid` | `warm` |
|---|---:|---:|---:|---:|---:|
| none, 1 | 14.6 (70) | 10.8 (45) | 6.7 (19) | 6.4 (16) | 7.2 (21) |
| none, 2 | 15.2 (55) | 11.3 (29) | 8.7 (41) | 7.1 (30) | 7.9 (23) |
| normal, 1 | 17.7 (75) | 14.3 (52) | 11.4 (22) | 8.7 (16) | 9.7 (43) |
| normal, 2 | 17.1 (49) | 13.6 (31) | 11.9 (46) | 8.5 (26) | 9.1 (26) |
| islands, 1 | 12.0 (71) | 8.0 (54) | 6.2 (17) | 4.2 (13) | 5.1 (36) |
| islands, 2 | 14.3 (63) | 10.8 (31) | 11.1 (49) | 8.1 (24) | 7.9 (21) |
| S, 1 | 15.2 (67) | 10.6 (41) | 7.8 (14) | 7.5 (11) | 7.9 (27) |
| S, 2 | 14.1 (34) | 10.2 (16) | 10.0 (42) | 8.3 (27) | 8.5 (13) |
| M, 1 | 14.8 (66) | 10.3 (45) | 7.0 (11) | 5.4 (6) | 6.1 (26) |
| M, 2 | 14.3 (52) | 10.9 (22) | 9.5 (37) | 6.9 (16) | 7.1 (15) |
| L, 1 | 13.6 (75) | 10.5 (52) | 8.6 (27) | 6.3 (19) | 7.3 (40) |
| L, 2 | 17.4 (78) | 13.6 (45) | 12.2 (64) | 8.8 (35) | 9.0 (35) |
| XL, 1 | 14.7 (81) | 11.9 (65) | 8.6 (25) | 6.3 (26) | 7.6 (43) |
| XL, 2 | 19.0 (78) | 15.4 (60) | 12.4 (52) | 8.7 (45) | 10.1 (50) |

`hybrid`'s sea, two players, second seeds (`--wet --seeds 2 --from 1 --every 4`):

| | mean % | least | quarter | median | three quarters | greatest | off the target | maps under 1 % | the others' factor: mean | quarter | median | three quarters |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| normal, 1 | 14.8 | 0.0 | 11.0 | 19.8 | 21.5 | 24.5 | 6.7 | 12 | 0.80 | 0.72 | 0.77 | 0.91 |
| normal, 2 | 18.2 | 0.0 | 17.4 | 19.1 | 20.1 | 23.5 | 2.5 | 1 | 0.88 | 0.79 | 0.86 | 0.93 |
| islands, 1 | 47.9 | 19.7 | 47.0 | 50.0 | 51.9 | 60.0 | 4.1 | 0 | 0.70 | 0.67 | 0.71 | 0.74 |
| islands, 2 | 44.9 | 11.6 | 45.2 | 47.7 | 50.1 | 56.2 | 6.6 | 0 | 0.74 | 0.66 | 0.77 | 0.88 |
| normal, S | 14.6 | 0.1 | 11.4 | 16.7 | 20.0 | 23.5 | 6.3 | 4 | 0.91 | 0.83 | 0.93 | 0.98 |
| normal, M | 18.3 | 0.0 | 17.9 | 20.1 | 21.9 | 23.5 | 3.4 | 3 | 0.80 | 0.71 | 0.79 | 0.89 |
| normal, L | 15.9 | 0.0 | 18.9 | 20.1 | 20.4 | 22.4 | 4.7 | 4 | 0.85 | 0.75 | 0.79 | 0.94 |
| normal, XL | 16.1 | 0.0 | 17.0 | 18.2 | 19.8 | 24.5 | 4.6 | 2 | 0.85 | 0.75 | 0.83 | 0.88 |
| islands, S | 48.2 | 39.2 | 45.2 | 47.6 | 50.5 | 60.0 | 4.5 | 0 | 0.78 | 0.66 | 0.88 | 0.96 |
| islands, M | 46.6 | 17.0 | 45.6 | 49.1 | 51.0 | 55.5 | 4.9 | 0 | 0.71 | 0.67 | 0.71 | 0.75 |
| islands, L | 44.4 | 11.6 | 46.1 | 49.5 | 50.8 | 55.6 | 6.7 | 0 | 0.68 | 0.63 | 0.69 | 0.73 |
| islands, XL | 47.6 | 20.6 | 47.2 | 50.0 | 51.9 | 55.7 | 4.7 | 0 | 0.70 | 0.68 | 0.72 | 0.74 |

- **What they say:**
  - **`hybrid` stays the best variant:** 7.0 against 15.0 for the original and 11.3 for its best of 8; 7.2
    on second seeds (`warm` 7.7, `input` 9.2). It is under the original on each of the 48 templates.
    `warm` is a little better on two-level islands alone (7.9 for 8.1; as good on second seeds); it meets
    the sea a little better and makes more monoliths.
  - **The sea costs the other objectives little:** without it the cost is T1c's 6.4 on first seeds; on
    second seeds 6.5 against 6.3 for a search that ignores it. What pays is the unused land (`no_zone` 6.1
    to 9.5 %), what gains the spread.
  - **Without water nothing changed:** 6.4 (16) and 7.1 (30), T1c's own numbers.
- **Maps no factor gives a sea.** Step 2 keeps a zone's own added points only if its size is at least 2/3
  of its base. Where `radius / base` (one number per map: the template and the map's size) is under 2/3,
  the factor would have to pass 1, and 30 of 32 such normal maps end under 1 %; over it 6 of 156 do (a
  print added to the lab for the count, not committed; first and second seeds). The factor does nothing for
  their sea and drifts, so the lab's factor columns leave them out.
- **The shares' spread:** the original makes two kinds of normal maps, 54 % of them under 1 % of sea and
  38 % over 30 %, 4 % between 10 and 30 (second seeds). `hybrid` makes one kind: 76 to 81 % between 10 and
  30 %, none over 30, nearly all the rest the dry ones above. The original's two kinds follow the same ratio: under 1
  it leaves 39 of 41 maps dry, over 1 11 of 52.

### The sea's weight

`hybrid`, 202 two-player maps with water (`--wet --every 2 --tune sea=W`, the first row `scale=0,sea=0`).
The cost is measured four ways, so the rows can be compared down each column:

| the search's weight | cost at 0 | at 0.5 | at 1 | at 2 | sea | teleports | size | worst_size | spread | levels | no_zone |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0, factor 1 | 6.3 | 7.7 | 9.0 | 11.5 | 46.4 | 2.1 | 11.7 | 25.1 | 13.4 | 14.5 | 7.5 |
| 0.5 | 6.0 | 6.7 | 7.3 | 8.5 | 25.4 | 1.8 | 10.5 | 23.1 | 11.9 | 13.3 | 11.7 |
| **1** | 6.1 | 6.6 | 7.0 | 7.8 | 19.5 | 1.6 | 11.3 | 23.9 | 11.4 | 13.8 | 11.9 |
| 2 | 6.6 | 6.9 | 7.2 | 7.7 | 14.8 | 2.5 | 11.6 | 25.5 | 12.0 | 15.2 | 11.6 |

**Recommendation: 1.** It takes most of the sea's error away (46 to 20 %) at no loss in the others here (0.2
on second seeds). 2 buys five points more for half a point of everything else and more monoliths; 0.5 is as
good for the others and leaves the sea's error at 25 %. Differences under 0.2 are noise.

### Traps

- **The sea jumps with the factor:** none under the threshold, the most just over it, then less and less. A
  search started under it finds no slope and stays dry (start 0.6 above).
- **A mean of the factor over all maps misleads,** since on dry maps it drifts down to 0.25.
- **The model's constants are for these steps 2 and 3.** A border hook that changes the coast needs them
  fitted again.

### Agent decisions (change freely)

The error's form; the constants 1.6 and (0.5625, 2.9, 150); the move's share 0.1, its step and the range; one
factor for both levels; `levels` by the land; under 1 % of water counts as no sea in the lab's tables.

### Open: two questions for the user

- **The factor and the look.** The look was measured beside this task by fixed factor (55 cases with
  normal water, `hybrid`, best of 4; "off": above the 95th percentile of held-out originals; the
  coordinator's numbers, not this task's):

  | factor | 1.0 | 0.9 | 0.8 | 0.7 | 0.6 | the original |
  |---|---:|---:|---:|---:|---:|---:|
  | maps off, % | 56 | 53 | 22 | 2 | 4 | 2 |
  | coast per 1 000 land cells | 32 | 55 | 73 | 107 | 141 | 145 |
  | separate lands | 0.2 | 0.3 | 0.6 | 1.1 | 2.2 | 2.4 |
  | borders in straight runs of 6 and more | 0.16 | 0.20 | 0.20 | 0.17 | 0.12 | 0.08 |

  The search ends at 0.80 on one level and 0.89 on two with normal water (islands 0.70 and 0.73): the
  target of 20 % is met there. A higher weight does not lower it. What does, on the 202 maps, at weight 1:

  | | cost | without the sea | normal maps under 1 % sea, of 95 | factor on the others, 1 level | 2 levels |
  |---|---:|---:|---:|---:|---:|
  | A | 7.0 | 6.1 | 15 | 0.80 | 0.89 |
  | B | 7.3 | 6.1 | 26 | 0.75 | 0.81 |
  | C | 7.9 | 6.2 | 36 | 0.68 | 0.68 |

  - **A, the rule as built** (start 1, up to 1.25): the most maps with a sea, borders and coasts at factors
    where the look breaks.
  - **B, a start of 0.7** (`--tune size=0.7`): about halfway, more dry maps.
  - **C, at most 0.7** (`--tune size=0.7,most=0.7`): the look's range, the other objectives as good, but 36
    of 95 normal maps without a sea, since the ratio above must then reach 0.95.
  - The look of B and C was not measured. **Recommendation:** A for now, as decision 13 asks for the sea;
    decide with phase 2's measure run on A and C. It is two constants.
- **One target for every map?** The original almost never makes the sea the target asks for: of 1 244 of
  its maps with normal water 54 % have under 1 %, 40 % over 30 %, 1.2 % between 15 and 25 (`look`'s count).
  - **A, one target per water setting** (built): the player who asks for normal water gets some, about 20 %.
  - **B, a kind drawn per map from its seed,** tried in the lab (`--tune kinds=0.45`; off by default, and
    then nothing differs): with the chance 45 % the target is 45 % of level 0 (`much`), else the map is
    meant dry. A dry map's error is `min(1, share / 0.2)` (`dry`): 0 without sea, rising evenly, wholly
    wrong from 20 % on; 1 − min/max is 1 for any sea at the target 0. Islands keep their target. The
    factor's rule is A's.

  The 202 maps of the weights' table (95 with normal water: 48 on one level, 47 on two), `--players 2 --wet
  --every 2 --variants hybrid --work 0.5 --tries 4`. The sea's error is against each rule's own target, so
  it does not compare the rules:

  | rule, levels | cost without the sea | the sea's error % | maps under 1 % sea | over 30 % | factor on maps with sea |
  |---|---:|---:|---:|---:|---:|
  | A, 1 | 6.7 | 37.9 | 13 of 48 | 0 | 0.80 |
  | A, 2 | 6.9 | 17.3 | 2 of 47 | 0 | 0.89 |
  | A with the factor at most 0.7, 1 | 6.3 | 55.5 | 23 of 48 | 0 | 0.68 |
  | A with the factor at most 0.7, 2 | 7.1 | 41.2 | 13 of 47 | 5 | 0.68 |
  | B, 1 | 6.4 | 31.4 | 23 of 48 | 7 | 0.83 |
  | B, 2 | 6.9 | 20.5 | 10 of 47 | 12 | 0.93 |

  B by what a map was meant to be:

  | meant, levels | maps | mean sea % | median | greatest | under 1 % | over 30 % | factor on maps with sea |
  |---|---:|---:|---:|---:|---:|---:|---:|
  | a sea, 1 | 18 | 19.3 | 24.4 | 44.5 | 8 | 7 | 0.68 |
  | a sea, 2 | 17 | 32.2 | 32.8 | 47.2 | 1 | 12 | 0.76 |
  | dry, 1 | 30 | 3.2 | 3.0 | 8.8 | 15 | 0 | 0.93 |
  | dry, 2 | 30 | 3.1 | 3.0 | 10.9 | 9 | 0 | 1.05 |

  - **B gets halfway to the original's two kinds, at no cost to the other objectives** (6.0 on all 202
    maps, A 6.1): 35 % of the normal maps under 1 %, 20 % over 30, 45 % between; A 16, 0 and 84 %.
  - **The mean does not stay 20 %:** it is 11.4. The draw fell short here (35 of 95 meant a sea, 43
    expected), nine of the 35 got none, and the others average 34 %. With 45 % of the maps meant a sea it
    would be about 13.
  - **The target 45 % needs no lower start or limit:** its maps end at 0.68 and 0.76, far over 0.25. Of the
    nine without a sea at most five are under the ratio 2/3; the other four are not explained.
  - **Six in ten of the maps meant dry keep 1 to 11 % of sea,** which the original seldom makes. Neither a
    flatter error (`dry=0.45`) nor a higher limit (`most=2`) changed that on each eighth case (23 normal maps).
  - The look of B's maps, by `look`: its dry maps and its large seas pass, 15 of its 20 maps with 1 to 15 %
    of sea are off, for the coast's shape alone: a rim of water one cell wide along the map's edge.
  - **C, B with dry maps that are dry** (`--tune kinds=0.45,bare=1`; below): the rim gone from them.

**The rim** (2026-12-22; the coordinator's question). "Rim": the outermost cells that are water with land on
the next cell inwards, in % of the edge, the mean over maps with 1 % of sea or more; `--wet --every 2` as above,
the original on three seeds a case (564 maps with normal water). The lab prints it now, with the maps of 1 to
15 %. The causes were counted by a print in the lab and a change of step 2, neither committed.

- **Where it comes from: step 2's walk along the map's edge** (RMG-ZON-012, `Level::borders`, the original's
  0x53C390 with the clip 0x53CAC0). Where a zone's cell leaves the map, its border follows the edge to the
  clip of the next side that comes back. The clip lengthens the side's *line* to the edge and never asks
  whether the side itself gets there. Two water points off the map that are neighbours share a side wholly off
  the map: its line meets the edge somewhere between them, and both walk up to there, over the land zone that
  reaches the edge between. The water zones draw after the land, so their line stays; the fill never gets
  past it. Hence one cell exactly, already at step 2's end (88 to 100 % of the rim's cells), whatever the
  points' distance.
- **The counts:** in B's maps of 1 to 15 %, 3 586 of the rim's 6 005 cells lie where a land zone is nearer by
  more than 1.5 cells. The rest are true slivers, a border that falls on the edge or beside it. A cell that
  misses the map altogether draws the whole frame; that made most of the rim on 3 of these 37 maps.
- **No fault of the port or the lab.** The catalog has it from the code ("it clips the line, not the side"),
  and with the side tested instead both oracle tests to the end fail at once (`m1-4p-t2`, `m2-3p-c2-islands`):
  the original's recorded maps hold such walks.
- **Why the original seldom shows it:** its rim is 16 %. Its nearly dry maps (302 of 564) keep no water point
  at all, and its seas come with 8 to 11 points that fill the edge, so little land lies between two of them. B's
  search stops between: 4 points on a map meant dry, land on nearly all of the edge.
- **The search does not seek it as cheap sea.** The model takes 1.6 cells of water off per cell of coast, so a
  strip one cell wide counts as less than nothing; it is blind to the rim (1.2 points too little on B's maps of
  1 to 15 %). The measure counts it in full, but only chooses among four tries.
- **What the layout can do for a dry map: `bare=1`.** On level 0 a size is at most `floor((2 · base − 1) / 3)`,
  under the two thirds from which step 2 keeps a zone's own points: no water point, nothing to search, so the
  factor's move is left out too. Level 1 keeps its sizes.
- **For a map with a sea nothing was found.** A cost on the land's share of the edge (weight 1) left the
  current rule's rim as it was (35 to 36 % on one level, 27 to 32 % on two) and was dropped.

  | rule, levels | under 1 % sea | 1 to 15 % | 15 to 30 % | over 30 % | rim % | cost without the sea |
  |---|---:|---:|---:|---:|---:|---:|
  | A, 1 | 13 of 48 | 5 | 30 | 0 | 35 | 6.7 |
  | A, 2 | 2 of 47 | 5 | 40 | 0 | 27 | 6.9 |
  | B, 1 | 23 of 48 | 15 | 3 | 7 | 42 | 6.4 |
  | B, 2 | 10 of 47 | 22 | 3 | 12 | 28 | 6.9 |
  | C, 1 | 38 of 48 | 0 | 3 | 7 | 17 | 5.8 |
  | C, 2 | 28 of 47 | 4 | 3 | 12 | 15 | 7.1 |

  - Of the 60 maps meant dry 57 are (B: 24). The other three, on two levels, have up to 12 % though the model
    has none; a zone step 2 leaves unfilled (RMG-QUIRK-25) is likely, not traced.
  - C has 69 % of its maps under 1 %, 4 % at 1 to 15, 6 % at 15 to 30, 20 % over 30; the original 54, 4, 4, 38.
    It is too dry since a quarter of the maps meant a sea get none. By arithmetic, not measured, a chance near
    0.6 would give about 54 % dry and 33 % over 30.
  - All 202 maps: cost without the sea 5.9 (A 6.1, B 6.0). On two levels C's teleports are 2.4 % (B 1.1).

- **What a change of step 2 would do** (for objective maps alone, the user's decision: ADR-0032 replaces step 1
  only). The walk ends only at a side that itself reaches the map: about five lines in `Level::borders`, a flag
  through `PartitionInput` beside `edge_walk_chord` (RMG-QUIRK-33's, the same kind of fault in the same
  walk), on for the original's maps, whose output stays; a ledger entry with its class, the catalog's text, two
  tests, a sentence in the ADR. The walk also says which side comes next, so step 2's draws may change on
  objective maps. Tried as the scratch change above: the rim
  of A 31 to 17 %, of B 34 to 18 %, the original's own 16 to 14 %; A's cost without the sea 6.0 for 6.1. B's maps of
  1 to 15 % stay (36 for 37): it cures their edge, not their number.

- **Recommendation on the target:** C over B in any case. Between A and C the user chooses: C has the
  original's two kinds and, by its rim, its edge, but on most maps with normal water no sea; A gives most maps a
  sea and keeps the rim unless step 2 is changed. If A stays, change step 2; with C it can wait. The look of C's
  maps is still to be measured.

## T2b, the shared part — ADR-0032, the stream, the lab in the verify (2026-12-21, increment 2)

- **The pull request** `shared/e30-objective-generator` (allowed at RMG-Q5), label `cross-lane`: the
  draft's move out of `docs/lanes/rmg/adr-drafts/` and its repointed path touch five files of this
  lane, so plain `check-lane` refuses the branch, as it did ADR-0029's (E14 T2a).
- **Built:** ADR-0032 (the draft's ten points unchanged; its index row, ADR-0003's revision history);
  `StreamId::MAP_LAYOUT` (10), in KER-RNG-001's list and the kernel's two distinct-streams tests;
  `packs/{ab,sod,synthetic}/rmg-presets.toml` in `lanes.toml`; E30's rows in the README (1/7), the
  backlog and the global HANDOFF; AGENTS.md's rmg reading list (the current epic file, ADR-0032 while
  E30 runs).
- **The verify's clippy** runs twice where the scope holds `h3-pack-rmg`: the packages as before, then
  `-p h3-rmg -p h3-pack-rmg --all-targets --features h3-pack-rmg/lab` (xtask's `clippy_runs`, its test
  `clippy_builds_the_lab_where_the_scope_holds_it`). The second run rechecks what depends on `h3-rmg`
  (`h3-map`, `h3-game`): 53 s on the shared sandbox. No CI job changes: `clippy` stays one step.
- **The inbox** emptied (branch `e30/inbox`): RMG-QUIRK-32's "Game side" corrected from the survey
  `E09-last-rules.md` §2. Agent decisions, change freely: its "Original behavior" lost the claim that a
  single player's choice reaches the original's generator (the design note `E09-design.md` §163 says
  that holds for `h3 rmg generate` only), and its regression test's name follows E09 T87's rename.
- **Open:** `TRAPS.md`, "E30's lab", still says that no gate builds the lab: false once the pull
  request is merged (the rule never to turn the feature on in a manifest stays). The lane HANDOFF's
  "Owed in T2b's shared" is then done, and its "Owns" lacks the presets' files.

## T2b — the settings and the tries (2026-12-22, increment 2)

- **Built:** an objective map can be asked for, configured, made in several tries and reported; only
  the layout is a stub (RMG-STUB-5).
  - **Selection** (ADR-0032 point 1): `Settings::generator: Generator`, `Original` from
    `resolve_random`, or `Objective(Objectives)`. `Choices` is unchanged and nobody outside the lane
    writes a `Settings` literal, so no other lane's file moved.
  - **One path** (point 2): `generate` picks the generator for step 1 only. `Frame::to_step_6` takes
    zones laid out through steps 2 to 6 for both and leaves a `Laid`; steps 7 to 15 go on from it as
    before. `layout.rs` shares the town types' draw (`zone_generator`) and the terrains' (`terrains`).
  - **The tries** (`tries.rs`, points 3 and 5): the town types drawn once, then per try the original's
    stream set back to that state, a layout, the terrains, steps 2 to 6, the measure. The best try's
    whole state is kept (map, objects, stream), so nothing runs twice. Try k's `Rng` is seeded by the
    k-th draw of `StreamId::MAP_LAYOUT`'s stream of the map's seed.
  - **The cost and the report** (points 7 and 9): `Objectives::cost`, `missed` and `report` are the one
    definition; `GeneratedMap::report: Option<LayoutReport>` holds the kept try's measure, cost, number,
    the tries lost and each missed bound with its score.
  - **The presets** (point 7): `packs/sod/rmg-presets.toml` (`sod:default`) and the synthetic pack's,
    parsed by `h3_pack_rmg::{parse_presets, presets}` (the format in `presets.rs`' head), resolved by
    `h3_rmg::Preset::objectives(size, two_levels)`.
  - **The probe** (`probe.rs`; the coordinator's addition, from T3a's finding that step 2's cells
    already hold a layout's outcome): `place` takes a `Probe` it may call as often as it likes, a
    layout in, `Drawn { cells, zones }` out, none where a step refuses it. Inside, on a copy of the
    original's stream and in buffers of its own: step 1's end, `partition`, then step 3's boxes,
    centroids and coasts without the painter (`terrain::shapes`, split from `paint` as `e30/optimisers`
    split it). It reports nothing and advances nothing.
  - **The sea** (RMG-AIM-012, merged from `e30/sea` at a6c4a3737): each try is measured against
    `Objectives::sea_target`; `sod:default` weighs it 1 until T2a proposes a weight.
  - **The trace:** `Trace::try_begins(number, layout, probe)` before a try's steps,
    `Trace::try_kept(&report)` before step 7. With `stop_after` 1 to 5 the run ends in its first try,
    with 6 once a try is kept, so the census can take the kept report at step 6's price.
- **The settings' checks:** `Objectives::check`, called by `Settings::check`: weights at most
  `MAX_WEIGHT` 1 000 and one above 0, bounds and the sea's targets at most 10 000, the work at most
  `MAX_WORK` 1 000 000 000 site pairs, 1 to `MAX_TRIES` 16 tries. A named template the settings do not
  keep is `GenerateError::TemplateNotKept`.
- **Agent decisions** (change freely):
  - **The template's index lives in `Objectives`** (`template: Option<u16>`): it is the objective
    generator's alone (decision 12), and there the provenance names it with the rest. A preset leaves
    it empty.
  - **A configuration without any weight is refused,** bounds or not: its cost would measure nothing.
  - **The cost's unit is a hundred-millionth** (`COST_WHOLE`), taken from the measures' exact ratios,
    not from the rounded scores.
  - **The excess is the plain sum** of the scores above their bounds, no weights in it. A bound holds
    for an objective without a weight too, and is met where there is nothing to measure.
  - **An error after step 6 ends the run,** though another try might have passed: point 3's "nothing
    runs twice".
  - **The defaults per size** are half of the lab's `ORIGINAL_MS` × `PAIRS_PER_MS` (T1c's `--work 0.5
    --tries 4`): 1.1 to 34.45 million pairs. T2e tunes them.
  - **The presets' format is described in the parser,** not in `packs/README.md`, which is the battle
    lane's file: a row there is a cross-lane line for whoever next edits it.
  - **`Placement`, `Probe` and `Drawn` are public,** because `try_begins` hands them to the trace: the
    test holds the probe to the run through it, and the lab can use the same door.
- **Measured** (the stub's uniform positions, so only where T2d starts from; `cargo run --release -p
  h3-pack-rmg --example objective -- --every 8`): 81 maps made to the end, none refused, no try lost,
  mean cost 27.7 % (S 19.5 and 23.6, M 27.1 and 25.8, L 29.4 and 31.4, XL 34.4 and 31.1 on one level
  and on two). The original's is 13.1 by the lab's weights, without the sea.
- **Tests:** determinism, the tries' independence of their number, the best try by excess, cost and
  number, a bound that changes the choice, a missed one reported, a named template and its refusals,
  each refused setting, one try lost, all lost, stops, a game started on an objective map, 24 random
  configurations a run. **The probe** over 96 tries (S and M, both levels, no water, normal, islands,
  both profiles): its cells and zone generators are the run's after steps 2 and 3, and map and draws are
  the same with and without it; a layout step 2 or a coast refuses has none. `h3-rmg` is covered whole,
  lines and regions. The original's maps: the corpus tests against the phase oracle's
  digests, unchanged.
- **Traps:**
  - `cargo xtask coverage --help` prints no help, it measures every logic crate. For this lane:
    `cargo llvm-cov -p h3-rmg -p h3-pack-rmg --json`, then the region entries that are not gap regions
    (`xtask/src/coverage.rs`); the file summaries count each instantiation of a generic function apart
    and look worse than the gate does.
  - The probe's test is the slowest of `tests/objective.rs` (a minute in debug); another size there
    costs minutes.
- **Open:**
  - `place` is a stub until T2c and T2d.
  - What a probe call costs in site pairs is the search's to say: `work` counts pairs only, and no cap
    bounds the probes but the search's own.
  - The instructions of the original's path were not compared with `master` (the sandbox was shared by
    many builds): the calls moved, no loop did. The bench gate's `rmg/generate-xl` checks it.
  - The lab's `cost` (`examples/lab/main.rs`) keeps its own seven weights, the sea not among them;
    `Objectives::cost` can replace it once the lab's branches are merged.
- **For the user:** nothing to decide.

## T2c — the integer model (2026-12-21/22, increment 2)

- **Built,** `crates/h3-rmg/src/placement/` (pure, `no_std`, no `Real`; T2d below calls it):
  - `problem.rs`: `Problem` (per zone base, demand, disc radius, where it may stand; the links between
    different zones; the sea's target) and `Layout` (positions in 1/256 of a cell, a level per zone, one
    `factor` of the sizes in 1/256). `Layout::write` gives whole cells, no two zones of a level on one.
  - `points.rs`: step 2's added points (RMG-ZON-010, -011). Each remembers a zone that blocks it, so a
    move of one zone tries few of them again.
  - `cut.rs`: the cells. A corner is the exact ratio of two bisectors, and whether a site cuts it off is
    decided on that ratio (`i128`, the only place). So a cell hangs on the set of sites alone, not on
    the order they come in, and a model taken from layout to layout says exactly what a fresh one says
    (true since T2d's two corrections, see there).
    Corners are rounded once to the unit; a level's cells tile the map to the square unit. The bounds
    (side 144, 127 zones, eight points each) are in the module's head, the extremes in its tests.
  - `model.rs`: `Model::go(&layout)` cuts again only the cells a change can touch, `back()` undoes it.
    **`Estimate::new(problem, levels, shapes, meetings, water)`** is the one function of the objectives:
    it takes per zone a `Shape` (cells, land, spread, risk), per connection a `Meeting` and level 0's
    share of water, so step 2's drawn map can feed it as well as the cells. `Aims` (T2d) weighs it
    by `Objectives`: a weight of 0 and an objective with nothing to measure leave the mean.
  - The land step 3 makes of a cell and the sea it leaves (RMG-AIM-012), and `levels` by that land,
    are T2a's fits, taken over with their constants.
- **Beside the lab's float model** (`cargo run --release -p h3-pack-rmg --features lab --example lab --
  --integer`; `examples/lab/integer.rs`): both models on the same layouts, the whole census (645 cases:
  every size, water and level count), the original's layouts and `hybrid`'s as written and as searched.

  | quantity | the original's: mean | greatest | `hybrid`'s: mean | greatest |
  |---|---:|---:|---:|---:|
  | a cell's area (map cells) | 0.030 | 0.38 | 0.032 | 0.32 |
  | a cell's area (% of itself) | 0.005 | 0.034 | 0.004 | 0.031 |
  | a cell's land (map cells) | 0.031 | 0.40 | 0.033 | 0.32 |
  | a cell's box (map cells) | 0.0006 | 0.007 | 0.0006 | 0.004 |
  | a cell's spread | 0.00001 | 0.0001 | 0.00001 | 0.0002 |
  | a cell's risk | 0.00002 | 0.0007 | 0.00002 | 0.0007 |
  | size, worst, spread, levels, no_zone | ≤ 0.00003 | 0.0002 | ≤ 0.00004 | 0.0003 |
  | sea | 0.00002 | 0.0003 | 0.00005 | 0.0004 |
  | connections the models differ on | 1 of 8 869 | | 2 of 8 729 | |
  | the cost, but for those | ≤ 0.00002 | 0.0001 | ≤ 0.00002 | 0.0001 |

  - The connections they differ on are at most 0.034 % from the limit (6 cells of border, 100 of
    common ground). One such connection moves the cost by up to 0.01 on these layouts (0.075 as
    searched, on a map of 8 connections).
  - **Left out of the table: the layouts with a point on a tie,** 17 of the original's 644 and 20 of
    `hybrid`'s 645 as written. Step 2 keeps a point from 0.8 × (base + size) on; there a point stands
    just that far off (base 15 with size 10 puts the diagonal points on it), or its half-way point on
    the map's edge, and one model keeps it alone. On the layouts as written every such point is within
    0.00001 cells of the tie, as searched within 0.0012. The cells around it then differ by a mean of 27
    to 66 map cells, 1 075 at worst. Neither model is right there: step 2 truncates the distance of
    whole cells. The probe shows the real points.
- **The model's word on the connections** against the maps after step 6 (same run):

  | layouts | its word | connections | meet on the map | by monoliths |
  |---|---|---:|---:|---:|
  | the original's | one level, no | 1 026 | 14.9 % | 88.5 % |
  | | one level, yes | 6 064 | 99.9 % | 1.1 % |
  | | two levels, no | 522 | 61.1 % | 56.9 % |
  | | two levels, yes | 1 527 | 99.8 % | 1.2 % |
  | `hybrid`'s | one level, no | 308 | 57.5 % | 44.8 % |
  | | one level, yes | 6 864 | 99.7 % | 1.2 % |
  | | two levels, no | 211 | 81.0 % | 48.8 % |
  | | two levels, yes | 1 765 | 100.0 % | 1.6 % |

  The floats' rows are the same to a tenth of a point (at most 5 connections apart). "Meets" holds.
- **Speed,** callgrind's instructions with overflow checks on (a scratch program over 14 random layouts,
  5 to 36 zones, 36 to 144 cells, one and two levels, with and without water; and in the repo
  `lab --integer-moves 300 --every 60 --variants original` for the integers, `input` for the floats, one
  zone moved at a time on 11 cases of the census, under `valgrind --tool=callgrind
  --toggle-collect='*lab*integer*integers*'`, `*floats*`):

  | | floats | integers |
  |---|---:|---:|
  | one zone moved, a move (scratch) | 97 800 | 43 100 |
  | one zone moved, a cell of the levels it touches (the census's cases) | 7 230 | 3 960 |
  | every zone moved, a cell, everything told | 7 470 (without the estimate) | 7 060 |

  T1d expected the integers to cost 1.5 to 1.7 times the floats. Cutting everything costs no more than
  them, a search's move less than half. What paid, in the order of its gain: only the cells a move can
  touch (5 of 12), the old neighbours first in the ring's order (a sorted half-plane intersection, so
  most other sites fail one comparison with the cell's reach), the points' remembered blockers, a
  32-bit test on the rounded corners before the exact one. Tried and not kept: masks of 128 bits for the
  changed cells (dearer than a `Vec<bool>`).
- **Tests:** hand-checked layouts (halves, strips, a square and a lozenge between points, octagons on two
  levels, the sea with normal water and islands), each objective and guide, the pairs counted, a walk of
  1 200 moves that a fresh model repeats bit for bit, a sweep of 4 000 sites that the filters never pass
  over a cut, centres on the map's corners, 127 zones on one spot. Lines and regions of the new files
  covered whole.
- **Agent decisions** (change freely):
  - **The pairs are counted as the lab counts them,** each cell of a touched level against all its sites,
    though only some cells are cut again: a budget means the same work in both, and does not hang on how
    clever the model is. A pair is so cheaper than in the lab where moves touch few cells.
  - **A connection that does not meet** counts once with the greatest of the weights of `teleports`,
    `unmade` and `shipyards`: the model cannot tell which of them it becomes. `pieces` is not estimated.
  - **Two guides on top of the cost,** the lab's: half a missed connection's weight per map side its
    zones stand apart, a fifth of all weights for the risk of an empty fill.
  - **Zones on one spot** (to the 1/256) get the same cell each instead of a share; a search leaves such
    a layout with its next move, and `write` sets them apart.
  - Base sizes above 1 024 keep every point off, and demands above 24 bits are halved together: no
    template comes near, the arithmetic stays inside its bounds for any.
- **Traps:**
  - A zone that changes only its level keeps its points' positions: they count as gone and new all the
    same, or the other level's cells are never cut by them.
  - A cell is written from the side of its least site id on. Without that two equal cells differ in
    their corners' order, and the common ground's rounding with it.
  - The map's edge as a mirror image fails for a centre on the edge (it is its own image): `edge` gives
    it the way out.
- **Open:**
  - The model knows nothing of the jags (half of what is left of the cost, T3a): the probe's part.
  - Templates with few zones do more of the work outside the pairs; T2e should look at the time a pair
    takes at S before it fixes the budgets.

## T2d — the search (2026-12-22, increment 2)

- **Built,** `crates/h3-rmg/src/placement/`; `place` = `Problem::new`, `search`, `write`. RMG-STUB-5 is
  gone, `RMG_OBJECTIVE_VERSION` stays 1 (no objective map was ever on `master`).
  - `connect.rs`, stage 1: forces, swaps, level moves on the connections alone (the lab's), in integers.
  - `anneal.rs`: the annealing on the model's estimate, the lab's `refine` with T2a's factor moves.
  - `drawn.rs`: `Judge` draws a layout through `Probe` (steps 2 and 3) and counts the drawn cells into
    the same `Estimate::new`. A refused map is the worst worth there is.
  - `search.rs`: the parts and their shares of the work: a quarter for the starts, a quarter for the
    annealing, half for drawn maps. Two starts are drawn, the better goes on; the descent moves one
    zone at a time (steps from 1/10 to 3/100 of a side; with water every tenth move changes the factor)
    and keeps what is no worse. `chance.rs`: the −ln table, computed from integers at build time, a test
    recomputes it in `f64`.
  - `estimate.rs`: `Worth` = excess over the bounds, then cost, as the tries are chosen; the annealing
    takes 8 × excess + cost as one number. The slope and the risk are the annealing's, not the worth's.
- **Beside the lab** (variant `port`: the real generator through `generate`; `cargo run --release -p
  h3-pack-rmg --features lab --example lab -- --work 0.5 --players 2 --templates --tries 1 --variants
  hybrid,port`, then `--tries 4 --variants port`, and both with `--every 3` in place of `--players 2
  --templates`). Mean cost in %, the sea at weight 1; `hybrid`'s four tries and the original's figures
  are T2a's (this log):

  | sample | the original | `hybrid`, 1 try | 4 tries | port, 1 try | 4 tries |
  |---|---:|---:|---:|---:|---:|
  | two players, 592 cases | 15.0 | 8.4 | 7.0 | **6.1** | 6.2 |
  | the same without the sea | 13.1 | 7.6 | 6.4 | 5.5 | 5.6 |
  | all player counts, every third, 215 cases | 15.2 | 8.1 | 7.1 | **6.0** | 6.2 |
  | maps with teleports, 592 cases | 64 % | 29 % | 20 % | 22 % | 19 % |

  No map was refused. By setting, one try each, 592 cases (`hybrid` / port): no water 7.8 / 4.6 on one
  level, 8.6 / 5.7 on two; normal water 9.7 / 7.3 and 9.9 / 7.3; islands 5.4 / 4.3 and 9.5 / 7.6. By
  size, one level and two: S 9.7 / 6.9, 10.2 / 7.0; M 6.6 / 4.0, 8.3 / 5.9; L 7.2 / 5.3, 9.8 / 7.9;
  XL 6.9 / 5.6, 9.8 / 8.0.
  - One try is as good as four at the same total work, and each try pays for steps 2 to 6 again. T2e
    sets the presets' number.
- **Beyond ADR-0032's point 4: the descent on drawn maps.** The lab's `hybrid` ends with the annealing;
  the port spends half its work on maps step 2 and 3 really draw, so it sees the jags the model does not
  know. Against the port without it at equal instructions (`--every 4`, 148 two-player cases; all work to
  the model, 6 % more pairs since they are cheaper; a scratch build with a switch, not in the repo):

  | | one try | four tries |
  |---|---:|---:|
  | starts and annealing only | 8.4 | 7.7 |
  | with the descent on drawn maps | 6.5 | 6.6 |

- **The price** (callgrind, two-player cases of all sizes, `--work 0.1 --tries 1`): the search costs 124
  instructions per pair of `work` (87 to 175, 11 cases). A drawn map is paid with 3 pairs a cell of level
  0 without water, 4 with normal water, 5 with islands, 2 a cell of level 1; it costs 260 to 615
  instructions a cell, step 2's partition 45 % of it, step 3's shapes 45 %. Steps 2 to 6 of one try: 28
  to 69 M on S, 150 to 210 M on M, 330 to 970 M on L, 860 to 2 700 M on XL.
- **Tuned** on `--players 2 --every 4`, half work, four tries (runs differ by 0.1 to 0.2 without a cause):
  1 start 6.5, **2 starts 6.6**, 4 starts 6.9, 6 starts 7.1; 3/8 of the work for drawn maps 6.6, **half
  6.6**, 5/8 6.8; no factor moves in the descent 6.9, twice as many 6.9; half the pushes of stage 1 6.7.
  With one try 2, 4 and 8 starts gave 6.5, 6.6 and 6.6.
- **Two faults of T2c's cutter, found by the large sample and corrected:**
  - A cell cut again from its former neighbours could have two of them almost opposite each other: their
    sides meet up to 2^50 units off the map, and the corner went through an `i32`. One map of about 800
    panicked. T2c's "no overflow by construction" was wrong there.
  - With two zones on one spot, or three sides through one point, the cell hung on the moves before. Now
    the lesser id has the side, and a side of no length goes.
  - Afterwards 1.5 million random moves (375 000 of them compared) and 3.2 million on a coarse grid (all
    compared) gave a fresh model's cells, with overflow checks on (scratch runs; a short one on the grid
    is a test). The corrections cost 1.6 % of the search's instructions.
- **Tests:** each part by itself, a run repeated bit for bit, work 0, no zone, one zone, no links, no level
  allowed, every probe refused, the greatest map. Lines and regions of all files below `placement`
  covered whole.
- **Two tests changed that are not T2d's:** `arbitrary_settings_never_panic` took step 10's piles for step
  8's resources on a map without a mine (the original's path; the case is kept in its regressions), and
  `a_bound_chooses_the_try_and_a_missed_one_is_reported` compares sums over its seeds, no longer each map:
  every map is a search of its own, and two of the eight went the other way by less than 50 of 10 000.
- **Agent decisions** (change freely): two starts rather than one (no measurable difference; one bad start
  has no way back); the shares of the work; 8 for the excess; the prices per cell as whole pairs; a
  refused drawn map never kept; version 1 kept.
- **Traps:**
  - The model's tests compared with a fresh one on random layouts only; ties and far corners are too
    rare there. A change of `cut.rs` wants a long run of `ties_do_not_hang_on_the_way_there` (its count
    of rounds raised) in release, which keeps the overflow checks.
  - The lab's row "the model's word" is 0 for `port`: the engine does not hand its estimate out.
- **Open:**
  - `optimisers`' better stage 1 (`embed`) and a descent one level at a time are increment 3's. `Probe`
    draws all levels; `Judge` counts level by level, so only the probe would have to be split.
  - Step 3's shapes compute centroids and boxes the count does not need without islands.

### Question for the user

**Does the descent on drawn maps stay?** ADR-0032's point 4 (accepted) names the lab's `hybrid`, which has
none; its last sentence leaves how the search works to the code.
- **Keep it** and amend point 4 with a sentence. Cost: a search needs steps 2 and 3 as a callback
  (`Probe`, built in T2b), and a change to either changes objective maps, which it does anyway.
- **Take it out:** the search is then the model alone, simpler by one module, at 8.4 rather than 6.5 with
  one try and the same instructions.
- Recommendation: keep it. Until the answer it is in.

## Review — five faults of the objective generator (2026-12-22, increment 2)

An independent review of increment 2 named five; each was checked before it was fixed, and all five held.

- **1. The 256th zone's fill never ended** (`partition.rs`). A cell keeps its zone's number as a byte and
  0xFF there is no zone's: the fill of the zone 255 marks cells free and finds them free again, until the
  memory is gone (8XM8 on L, normal water, `strict-fixed`, `work` 50 M, seed 18: an allocation of 8.6 GB
  failed). Step 2 now refuses a map of more than 255 zones, the water zones among them
  (`PartitionFault::Crowded`, under RMG-QUIRK-4, no new id). The probe has no map for such a layout: the
  search goes on, the try is not lost. The original's generator gets an error where it hung, and also in
  the rare case where it would have ended because the 256th zone finds no free cell to start in; none of
  the baseline's runs is refused by it.
- **2. The model's points ignored the profile.** Without `quirk.rmg.partition_units` step 2 holds a point
  against the zones' sizes, the model held it against their bases. `Problem` now knows the flag. In
  `strict-fixed` the mean cost falls from 7.1 to **5.8**, maps with teleports from 31 to 24 % (`cargo run
  --release -p h3-pack-rmg --example objective -- --players 2 --every 2 --profile base:strict-fixed --only
  objective --work 0.5 --tries 1`, 296 cases). `faithful` does not change.
  - **The risk guide stays in both profiles.** `strict-fixed`, whose fills find another cell
    (RMG-QUIRK-25), costs 5.8 without it too: better on two-level L and XL (7.7 to 6.7, 7.5 to 6.7), worse
    on S and M (S 5.5 to 6.0, two-level M 5.8 to 6.2), spread 15.0 instead of 12.7.
- **3. A drawn map could cost many times its price.** Two causes, both for many water zones:
  - `connect_water` measured all distances anew per connection. Neither cells nor stream hang on it, so
    the probe leaves it out (`PartitionInput::connects_water`).
  - `strict-fixed`'s `free_start` looked through the whole map, and flooded it, for every zone with its
    centre on a border. A fill takes a whole 4-connected region of what the borders leave, so the regions
    are found once per level (`Regions`) and each call asks which are free and unclaimed.
  - The maps are the same bit for bit: both profiles, S to L, one and two levels, every water, every
    template kept for two players, two seeds, to step 6's end (a scratch program).
  - 8XM8 on L in `strict-fixed` with `work` 100 M: 17.6 s before, 5.0 s with the first, 1.4 s with both.
    In instructions a drawn map costs at most **159 per pair of its price** (that case; 84 to 100 in
    `faithful`, 110 to 156 in the others tried), where a pair is worth about 110 elsewhere: at most 1.45
    times its price, 459 before on the same short search. The prices stay.
- **4. Water zones from the 129th on counted as no zone** in RMG-AIM-011, their bytes read as below 0. Only
  0xFF is none now, in `LayoutMeasure` and in `Judge`; the rule says so. No figure of
  `E30-baseline.md` moves: both of its runs (`--seeds 8 --players 2`, `--seeds 6`) print the same bytes.
- **5. The property test never drew a map above S.** Half of its configurations now have 300 000 to
  2 000 000 pairs, on every size and in both profiles; it takes 7 to 20 s. Once with 600 configurations in
  release: no failure.
- **Also:** the lab did not build after the merge of T2a's rim (`port.rs`); `port` shows the rim now.
- **Traps:**
  - The reviewer's search case for fault 1 meets no such layout any more once fault 2 is fixed (41 seeds
    tried), so the test asks the probe itself (`a_layout_of_256_zones_has_no_map`).
  - A price per cell holds only while no part of step 2 grows with the zones: measure 8XM8 on L in
    `strict-fixed` after any change there, not only `faithful`.
- **Open:** at sizes under 11 cells the model keeps fewer of a zone's points than step 2, which counts
  whole cells (three zones of 5 cells: 12 against 15). The points around a zone stand 1.53 sizes apart
  where 1.6 are asked for, so rounding decides. The drawn maps show the real ones.

## T2e, part 1 — the command line, the census, the budget's tool (2026-12-22, increment 2)

- **Built:**
  - **`h3 rmg generate` and `h3 rmg bench`** take `--preset`, `--template`, `--weight`, `--bound`,
    `--sea`, `--work` and `--tries` (`crates/h3-cli/src/rmg/objective.rs`, the forms in its head). Any of
    them turns the objective generator on; the values given go over the preset's. The provenance gains the
    version (`objective:  1`) and the resolved values written as these options again, so that its lines
    give the same map whatever becomes of the preset (a test runs them); after it the layout's report:
    the kept try, the tries lost, the cost, each score with its weight and bound, a missed bound marked
    `MISSED by`. Without these options every line is the old one.
  - **The census** (`cargo run --release -p h3-pack-rmg --example objective`, its head has the options):
    both generators over the baseline's cases, to step 6 or whole, judged by one preset; the cost and each
    objective by all, size, water and template, a template not beaten marked, exit (c)'s verdict.
    `--baseline FILE` looks the original's rows up in the baseline, `--presets FILE` tries other values
    without a build.
  - **`benches/rmg/budget.sh`:** both generators' whole runs in instructions, map by map, per size and
    levels: the search, a try's steps 2 to 6 and the rest apart, the ratio of the sums and the worst map's,
    and the work at which the sums stand at 1.9 with 1 and 2 tries. It passes over the seeds the original
    refuses, and takes one template or one profile where asked.
  - **Exit (a)'s property test** (`arbitrary_objectives_never_panic`): random choices, configurations,
    seeds and named templates, half of them kept ones; the same end twice, the report equal to a fresh
    measure of the kept try. A game is set up on an objective map of RoE, AB and SoD.
- **Agent decisions** (change freely):
  - **Without a preset `--work` and `--tries` must be given,** weights not named are 0, nothing is
    bounded, the sea's targets are the originals' means. Nothing else could say how long to search.
  - **A template is asked for by its name's words** (the table breaks some over two lines), by `name#k`
    where two share it, or by its index; an ambiguous name is refused with each form. The provenance
    names the index, which needs no quotes.
  - **The budget's tool is a script beside the workloads,** not an `xtask`: the gate stays one count,
    `rmg/objective-xl`; the table is for whoever tunes the work.
- **`rmg/generate-xl`** after T2b's restructuring: 12 344 706 310 instructions against the recorded
  12 349 639 133 (-0.04 %; `cargo xtask bench-check --workload generate-xl`).
- **The original's rows** of the census are the baseline's: 102 of 102 (`--players 2 --seeds 8 --only
  original --baseline docs/rules/surveys/E30-baseline.md`).
- **Traps:**
  - The property test costs two minutes of CPU in debug for 16 cases: a whole map of a large size is
    most of it, so those make one try.
  - A generation asked for random water draws it itself: a trace that measures the sea needs the map's
    water, not the settings'.
  - The provenance's `template:` line breaks where the table's name does ("Ready or Not"); it did so for
    the original's maps and is left alone.

## T2e, part 2 — the budget (2026-12-22, increment 2)

- **The rule** (decision 6 and exit (d), "per map size"): over the maps of a size and level count, the sum
  of the whole runs' instructions within twice the original's sum, five per cent of room left (1.9). The
  sums, not the mean of the ratios: they are what someone who makes many maps of a size waits for. The worst
  map's ratio stands beside it.
- **The cost against the work,** 592 cases (`--players 2 --seeds 8 --every 8`), the same cases throughout,
  before the last fixes of the search, so only to compare with each other; in brackets the million pairs:

  | size, levels | maps | original | half | T1c's work | full room | full room, 2 tries |
  |---|---:|---:|---:|---:|---:|---:|
  | S, 1 | 63 | 15.2 | 6.9 (0.55) | 6.9 (1.1) | 6.0 (2.0) | 5.7 (1.8) |
  | S, 2 | 77 | 14.1 | 7.4 (0.9) | 7.0 (1.8) | 6.3 (3.0) | 6.3 (2.6) |
  | M, 1 | 98 | 14.8 | 4.5 (3.1) | 4.0 (6.25) | 4.0 (9.5) | 3.8 (7.75) |
  | M, 2 | 109 | 14.3 | 6.6 (4.0) | 5.9 (7.95) | 5.7 (11.5) | 5.9 (8.75) |
  | L, 1 | 81 | 13.6 | 5.9 (6.6) | 5.3 (13.25) | 5.1 (25.5) | 5.1 (20.5) |
  | L, 2 | 55 | 17.4 | 9.2 (9.5) | 7.9 (19.0) | 7.1 (35.0) | 7.9 (21.5) |
  | XL, 1 | 69 | 14.7 | 6.2 (12.9) | 5.6 (25.75) | 5.2 (57.5) | 5.3 (41.5) |
  | XL, 2 | 40 | 19.0 | 9.0 (17.2) | 8.0 (34.45) | 7.6 (59.5) | 8.2 (39.5) |
  | all | 592 | 15.0 | 6.6 | 6.1 | 5.6 | 5.7 |

  The first doubling wins 0.5 points, the step to the full room 0.5 more, all of it on S, XL and L with
  two levels; on M and on L with one level it wins at most 0.2.
- **One try or two:** the same at the same instructions (5.6 and 5.7), one better where a try is dear (L and
  XL with two levels). No try was lost in any of these runs (2 960 tries).
- **Without any search** our maps already cost more on the large sizes: with one try and no work the sums
  stand at 0.87 to 1.19 of the original's, the worst map at 2.00 (L with two levels, 2SM4d(3), normal
  water: 4 427 of 2 214 million instructions, 3 852 of them steps 7 to 15). The reason is land: on that map
  the original leaves 6 801 cells of land on both levels, ours 13 523 (level 0: 5 421 and 9 340 of 11 664),
  and the later steps fill every cell of it.
- **Judged by the worst map instead** (nine maps per size) nothing would be left for L with two levels and
  2 to 10 million pairs for M and XL with two levels. Read off the curve above (partly past its end) that
  costs 0.7 to 2.2 points there, and on L with two levels nearly the whole gain.
- **The preset's work,** `sod:default`, one try. Instructions in millions a map over the maps measured (every
  number of players, the three waters, seeds from 1; the search's price from the reviewed search):

  | size, levels | maps | original | ours | search | a try | rest | a pair | work, million pairs | ratio | worst map | work at 1.9 |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
  | S, 1 | 45 | 242 | 453 | 234 | 29 | 190 | 138 | 1.7 | 1.87 | 2.75 | 1.75 |
  | S, 2 | 45 | 396 | 728 | 368 | 50 | 309 | 123 | 3.0 | 1.84 | 2.63 | 3.21 |
  | M, 1 | 27 | 1244 | 2049 | 789 | 196 | 1064 | 126 | 6.25 | 1.65 | 3.28 | 8.74 |
  | M, 2 | 27 | 1587 | 2560 | 897 | 261 | 1402 | 113 | 7.95 | 1.61 | 3.54 | 11.99 |
  | L, 1 | 21 | 2984 | 4462 | 1504 | 438 | 2519 | 114 | 13.25 | 1.49 | 2.83 | 23.90 |
  | L, 2 | 21 | 4315 | 8173 | 3383 | 1082 | 3708 | 97 | 35.0 | 1.89 | 4.16 | 35.26 |
  | XL, 1 | 18 | 5846 | 11060 | 5059 | 1417 | 4583 | 97 | 52.0 | 1.89 | 3.52 | 52.48 |
  | XL, 2 | 18 | 8260 | 13948 | 5065 | 2106 | 6777 | 85 | 59.5 | 1.69 | 2.94 | 80.01 |

  "Ours", "search" and both ratios are put together from the parts (the original, a try and the rest over all
  maps, a pair's price over the 9 to 12 a row of the build of e2227d923, where the probe stopped connecting
  the water). M and L
  with one level keep T1c's work, where more wins at most 0.2 points; XL with two levels keeps the largest
  work whose gain was measured. The seeds are `benches/rmg/budget.sh --each --maps 3` and, with `--seed 4`,
  `--maps 12` (S), `6` (M), `4` (L), `3` (XL).
- **Strict-fixed** (the review's case; L, one level, normal water, 8XM8, eight players, T1c's work): 5.22
  times the original's before the review's fixes, 897 instructions a pair; after them 1.76 and 108.
  Faithful's same map: 1.21 and 71 (`--sizes l --levels 1 --waters normal --maps 1 --template 8XM8 -- --players
  8`, for the first with `--profile base:strict-fixed`).
- **The review's last three commits leave faithful's maps alone:** 27 maps (S, M, L, each water, three seeds)
  written by the builds before and after them are the same bytes.
- **Traps:**
  - Nine maps a size are too few for five per cent of room: S with one level and 2.0 million
    pairs stood at 1.9 by seeds 1 to 3 and at 2.1 on the next 36 maps.
  - A test of several tries must set them: with the default's one the bounds' test still passed, but chose
    among nothing.
  - `h3 rmg bench` ends at the first seed the generator refuses, for example one whose template has fewer
    starts than the players drawn; the budget's tool passes such seeds over.
- **The census** (exit (c)), the default preset on every one of the baseline's 4 736 two-player cases (`cargo run
  --release -p h3-pack-rmg --example objective -- --players 2 --seeds 8 --baseline
  docs/rules/surveys/E30-baseline.md`), the original → ours, in per cent:

  | group | maps | cost | teleports | size | worst size | spread | levels | no zone | sea |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
  | all | 4736 | 15.2 → 5.8 | 11.5 → 2.1 | 21.6 → 8.3 | 44.8 → 18.0 | 18.2 → 12.9 | 34.2 → 11.5 | 10.1 → 8.9 | 53.3 → 17.8 |
  | S, 1 | 504 | 14.8 → 6.1 | 14.4 → 3.3 | 20.0 → 7.9 | 40.7 → 15.4 | 22.0 → 15.2 | – → – | 0.8 → 2.0 | 61.4 → 33.5 |
  | S, 2 | 616 | 14.8 → 6.5 | 5.9 → 2.1 | 18.7 → 6.2 | 39.7 → 13.0 | 22.6 → 14.1 | 42.0 → 19.8 | 4.6 → 12.7 | 70.2 → 23.0 |
  | M, 1 | 784 | 14.6 → 4.1 | 11.9 → 1.4 | 22.7 → 6.3 | 46.5 → 13.6 | 20.4 → 12.3 | – → – | 2.9 → 4.5 | 54.9 → 12.5 |
  | M, 2 | 872 | 14.9 → 5.8 | 8.0 → 1.6 | 17.2 → 6.8 | 39.0 → 15.0 | 16.5 → 12.7 | 34.6 → 10.8 | 26.1 → 17.1 | 51.9 → 14.9 |
  | L, 1 | 648 | 14.6 → 5.5 | 14.8 → 2.1 | 22.6 → 9.4 | 44.9 → 20.3 | 15.8 → 11.4 | – → – | 3.2 → 4.6 | 44.1 → 15.7 |
  | L, 2 | 440 | 17.0 → 7.2 | 11.4 → 2.8 | 25.3 → 11.2 | 52.5 → 25.4 | 16.3 → 13.8 | 25.8 → 5.8 | 20.6 → 12.5 | 53.1 → 21.5 |
  | XL, 1 | 552 | 14.8 → 5.2 | 15.7 → 1.9 | 22.9 → 9.2 | 45.4 → 20.9 | 14.2 → 10.9 | – → – | 2.9 → 4.8 | 42.3 → 12.4 |
  | XL, 2 | 320 | 18.6 → 7.5 | 12.3 → 2.7 | 29.4 → 13.9 | 61.5 → 30.7 | 17.4 → 14.3 | 29.4 → 5.2 | 20.4 → 11.7 | 51.7 → 13.9 |
  | none, 1 | 760 | 14.5 → 4.5 | 12.2 → 1.3 | 28.5 → 8.8 | 57.0 → 19.2 | 24.6 → 16.3 | – → – | 0.6 → 0.2 | – → – |
  | none, 2 | 744 | 15.4 → 5.4 | 7.9 → 1.6 | 24.4 → 8.6 | 52.4 → 18.8 | 22.2 → 16.7 | 43.8 → 9.3 | 15.4 → 7.6 | – → – |
  | normal, 1 | 760 | 18.4 → 6.9 | 14.1 → 1.6 | 24.4 → 10.0 | 49.5 → 21.1 | 19.6 → 13.8 | – → – | 3.0 → 5.0 | 78.2 → 30.2 |
  | normal, 2 | 744 | 17.6 → 7.1 | 8.2 → 2.2 | 21.6 → 9.6 | 46.7 → 21.1 | 19.1 → 14.0 | 25.0 → 7.6 | 16.2 → 13.5 | 79.7 → 22.3 |
  | islands, 1 | 968 | 11.9 → 4.2 | 15.3 → 3.0 | 15.4 → 6.0 | 31.2 → 12.9 | 11.9 → 8.1 | – → – | 3.8 → 6.4 | 28.2 → 7.3 |
  | islands, 2 | 760 | 14.4 → 7.0 | 10.0 → 2.6 | 16.9 → 7.3 | 36.3 → 16.3 | 13.7 → 10.0 | 33.8 → 17.4 | 23.3 → 21.5 | 34.5 → 14.3 |

  - **The cost is under the original's for all 48 templates,** with no water and normal water as with islands.
    The least is won on Dragons (18.8 → 13.7), 6LM10#1 (26.0 → 15.6) and 6LM10#2 (24.5 → 13.3); everywhere else
    the cost is at most half. On those the zones' sizes stay far off (worst size 60 to 64 % on Dragons and
    6LM10#1). Over all the unwanted teleports, the sizes and the sea are nearer their aims.
  - **Worse than the original's:** `no_zone` on S (4.6 → 12.7 with two levels) and on every one-level size;
    the shipyards (16.8 → 20.3), which have no weight; on Dragons the connections between levels whose zones do
    not meet (`ungated`, 2.7 → 8.8 without islands), no weight either.
  - None of our maps was refused and no try lost; the original loses one (step 6, `Outside`), as in the
    baseline. Its rows are the baseline's, 102 of 102.
- **Whole maps of every number of players** (`--seeds 6 --every 8 --whole`, 484 cases): cost 15.7 → 6.0, under the
  original's for all 53 templates; none of ours is refused after step 6, two of the original's are (step 15,
  the rivers, `Outside`). Three cases end for both before a layout (fewer starts than players). Ours have 7.4
  towns, 30.2 mines and 2 082 objects a map for 7.3, 30.0 and 1 881.
- **The workload** `rmg/objective-xl`: 26 530 505 251 instructions, 2.15 times `rmg/generate-xl`'s 12 351 933 802
  (+0.02 % on its record after the review's fixes). Two maps are no measure of the budget: their size stands at
  1.69 over 18.
- **For the user** (at the checkpoint):
  - **More work than the budget's room?** S, L with two levels and XL with one take nearly all of it; the
    others leave room (up to 80 million pairs on XL with two levels) for at most 0.2 points on M and L, not
    measured beyond 59.5 on XL. Recommended: leave it, a map done sooner is worth more.
  - **The worst map** takes up to 4.2 times the original's instructions (L with two levels), because the original
    floods such maps and has little to fill. The rule holds over a size, not for each map. Holding it for
    each map would leave no search on L with two levels. Recommended: the rule as it is.
