# E30 — log: the obstacle fill made cheap

## The fill — step 13 at a fourteenth of its instructions, no map changed (2026-12-22, for increments 5 and 6)

Asked for because step 13's `Fill::score` was 41 to 45 % of a run on M and L (`obstacles`' worker) and 73 % of a
new draw of the objects (`E30-log-objects.md`, section 6). The original's generator runs the same step, so it gets
faster too.

### What was built

- **`h3-rmg`'s `obstacles/around.rs`: the scores of a popped cell at once** (`Fill::weigh`) in place of
  `Fill::score` for every prototype and every position. The step's order, its draws and the catalog's sources are as
  they were. `Fill::score` stays as ported: the step asks it where the short way cannot tell, and it is the tests'
  model.
- **Why the scores are the same:**
  - *Prototypes alike are scored once.* The score reads of a prototype its lands, blocking cells, visible cells and
    depths (the depths follow from the cells and the overlay byte), and its row. On dirt 267 prototypes have 69 such
    forms, 155 with the row.
  - *The map around is read once a cell.* Every position over the popped cell reads the 17 × 13 cells around it. Of
    each: the land, kept free or not, the objects on it, the objects a blocking cell there flags beside it. The
    objects are one bit each in a 64-bit set, so a position is its blocking cells' sets joined.
  - *The order of the objects does not matter*, as their values are added, wrapping. The exception is an object that
    sets the score to −5000 (interleaved with the candidate; with RMG-QUIRK-21's flag off also one without a row
    under it). Then the most that the others can add is compared with 5000: at or below, the position is refused
    whatever the order. Otherwise `Fill::score` is asked. Where a row's values are so great that they could wrap,
    the bound always says "ask".
  - *More than 64 objects around:* every position by `Fill::score`.
  - So `Fill::score` is hardly asked: in 40 of the 48 runs below never, in the most crowded one (L, no water) for 9 % of
    the step.
- **The lines are kept over the step:** per row of the map a bit set of its cells of each land, of those kept free, of
  those with an object. A placed obstacle only adds bits, on its own footprint.
- **Smaller:** a land's candidates are made when its first cell is popped; class groups that no row names are not looked
  at when the prototypes are linked to their rows.

### Dropped

- **Scores kept from one popped cell to the next** (the task's first idea): worthless. 30 % of the scores were asked
  again for a position scored before, and not one of them was the same. A popped cell with a candidate always ends
  blocked, and it lies under every position scored for it.
- **Loops only rearranged** (attempt 3): +1.5 %.

### The attempts

One M map (two players, the original's generator; number 200 of `examples/cases`' two-player list),
`h3_rmg::generate` whole, million instructions:

| | the run | step 13 | step 13 less |
|---|---:|---:|---:|
| before | 1 747.7 | 1 344.8 | |
| 1 forms, sets of 48 objects, lands by bits | 624.5 | 221.7 | 84 % |
| 2 the footprint's 48 cells as one word, 64 objects | 523.1 | 119.8 | 46 % |
| 3 loops rearranged (dropped) | 525.0 | 121.7 | −2 % |
| 4 the lines kept over the step | 517.8 | 114.5 | 4 % on 2 |
| 5 runs of 1, 2 or 4 cells, the depths as sets | 506.0 | 104.1 | 9 % |
| 6 footprints as masks, a land's candidates when first asked | 501.5 | 98.3 | 6 % |
| 7 only the lands on the map, the rare path apart | 496.5 | 93.3 | 5 % |
| as committed (the walk made simpler) | 498.1 | 94.9 | −2 % |

Attempts 6 and 7 win about 1 % of the run each, so I stopped. A map pops about 1 000 cells here and each reads its
surroundings anew: about 90 000 instructions a cell now, 1.3 million before.

### Before and after

`h3 rmg bench` under callgrind (`generation` alone, as `bench-check` counts), two players, for each size, levels and
water the first seed that the original makes a map of; means of the three waters, million instructions a map:

| | original: run | step 13 | after: run | step 13 | share left | custom (`sod:default`): run | step 13 | after: run | step 13 | share left |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S, one level | 251 | 160 | **105** | 14 | 13.1 % | 447 | 128 | **328** | 11 | 3.4 % |
| S, two levels | 391 | 186 | **222** | 17 | 7.7 % | 742 | 196 | **560** | 16 | 2.8 % |
| M, one level | 1 708 | 1 147 | **635** | 75 | 11.7 % | 1 961 | 735 | **1 275** | 54 | 4.3 % |
| M, two levels | 1 565 | 750 | **868** | 54 | 6.2 % | 2 552 | 957 | **1 654** | 62 | 3.8 % |
| L, one level | 3 439 | 1 867 | **1 712** | 141 | 8.2 % | 4 523 | 1 847 | **2 809** | 141 | 5.0 % |
| L, two levels | 5 982 | 2 236 | **3 915** | 171 | 4.4 % | 9 097 | 2 331 | **6 929** | 176 | 2.5 % |
| XL, one level | 5 903 | 3 406 | **2 735** | 240 | 8.8 % | 10 469 | 3 471 | **7 213** | 249 | 3.4 % |
| XL, two levels | 11 059 | 3 903 | **7 432** | 284 | 3.8 % | 15 763 | 4 089 | **11 947** | 296 | 2.5 % |

- **Step 13 costs 85 to 94 % less in every one of the 48 runs.** The whole run costs 20 to 71 % less for the original
  and 9 to 45 % less for a custom map. Least with islands, where there is little land to fill.
- **`rmg/generate-xl`'s settings** (XL, two levels, seeds 1 and 2): 12 357.9 to 7 832.9 million, −37 %; step 13 from 39.6 to
  4.8 % of it.
- **What leads now:** on XL and with islands the steps that are not touched here; for a custom map the layout's search.

### A whole draw of the objects

`objects`' lab (`e30/objects` fe949e1d3) with this fill, its own six cases and its own differences (a try = the run with 4 whole
tries less the one with 4 cheap ones, a quarter). Built with its old fill it gives its rows within 0.1 %, so the two
columns are one measure. With both fills the lab prints the same balances (25 cases, `original;own;search=3:4/counts:8`).

| case | the original's whole run: before | after | `drawn+all`'s: before | after | a whole try: before | after | less | step 13 in it |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| S, one level | 305 | 76 | 438 | 209 | 352 | **86** | 75 % | 21 % |
| M | 1 264 | 477 | 1 778 | 1 090 | 1 248 | **389** | 69 % | 17 % |
| M, two levels | 1 529 | 653 | 3 339 | 1 967 | 2 074 | **743** | 64 % | 12 % |
| L | 2 650 | 1 119 | 4 386 | 3 159 | 2 250 | **992** | 56 % | 10 % |
| XL | 6 792 | 2 133 | 11 507 | 6 466 | 6 871 | **2 273** | 67 % | 13 % |
| XL, two levels | 7 128 | 3 829 | 15 026 | 11 482 | 9 492 | **6 150** | 35 % | 4 % |

- **A whole try costs 35 to 75 % less,** and step 13 is 4 to 21 % of it (it was 73 % on M). On XL with two levels 96 %
  of a try is other steps and the measure.

### For the coordinator

- **The rule "at most twice the original's instructions" (decisions 6 and 14, RMG-Q6) no longer describes the presets.** Their
  search work was set against the original's old cost (`packs/sod/rmg-presets.toml`, `benches/rmg/budget.sh`).
  The original has become cheaper than the custom map has, which spends its work on the search, so over my sweep
  the ratio of the sums is now 1.6 to 3.1 instead of 1.2 to 1.9:

  | custom's sum by the original's | before | after | custom after by the original before |
  |---|---:|---:|---:|
  | S, one level | 1.78 | **3.13** | 1.31 |
  | S, two levels | 1.90 | **2.53** | 1.43 |
  | M, one level | 1.15 | **2.01** | 0.75 |
  | M, two levels | 1.63 | **1.91** | 1.06 |
  | L, one level | 1.32 | **1.64** | 0.82 |
  | L, two levels | 1.52 | **1.77** | 1.16 |
  | XL, one level | 1.77 | **2.64** | 1.22 |
  | XL, two levels | 1.43 | **1.61** | 1.08 |

  In instructions every custom map is cheaper than before. Measured against the original's old cost it is 0.75 to 1.43
  times. I changed neither the presets nor the comment in their file, as the limit is the user's. The ways: keep the
  work and tie the limit to the original's cost before this change (my pick: nobody waits longer than was agreed, and the
  search keeps its quality); or fit the work again with `budget.sh`, at the price of worse layouts.
- **The bench baselines** `rmg/generate-xl` and `rmg/objective-xl` are left as they were, as asked. `bench-check` fails on
  both until they are set (a drop past the threshold is a failure too), so they go in before the pull request.
- **The lab's branches** are joined with it on `e30/joined-fill` (below).

### Checked

- **The same maps:** digests of the draws, of the cells after steps 12 to 15 and of the end, old code against new, in 656 runs
  (cases `--every 9 --from 3` and `--every 7 --from 2`, both generators, `base:faithful` and
  `base:strict-fixed`): all equal.
- **Tests** (`obstacles/around/tests.rs`): on 48 random maps the scores at every free cell and the choice of random draws
  against `Fill::score` one by one; on 40 random maps the whole step against one that reads everything anew for each
  popped cell and scores one by one: the same draws, cells, objects and refusal. Both of the flag's values, a third
  of the maps with values that wrap. Fixed cases for the crowd, the bound and the wrapping bound. Seven of eight faults
  put into the code were caught; the eighth (the wrapping bound) got its own case, and is caught too.
- **Gates:** fmt, clippy with and without `h3-pack-rmg/lab`, the tests of `h3-rmg` (375) and `h3-pack-rmg` (71, the oracle's
  digests and the corpus among them), `check-arch`, `check-rules`, `check-stubs`, `check-docs`. `obstacles.rs` and
  `obstacles/around.rs` have 100 % lines and regions from `h3-rmg`'s own tests. Not run: the scoped verify and
  `bench-check` (the baselines above).

### Traps

- **Values right of the map and below it:** a position's anchor may lie off the map, and a blocking cell there flags nothing.
  The map's first column and row flag nothing beside them either (as read, `Fill::score`'s pass 2).
- **The flag of RMG-QUIRK-21 changes what is compared,** so a change here is checked with `base:strict-fixed` too.
- **glibc's `memset` over 2 048 bytes** counts byte by byte under callgrind (`rep stosb`): a cleared array of that size looks
  dearer than it is.

### Agent decisions (change freely)

- 64 objects a set, one machine word, and `Fill::score` beyond. With 48 the map above had 56 cells beyond.
- The tests' random maps come from fixed seeds and not from proptest, which `h3-rmg` does not depend on. So what they
  cover never changes.

## The joined lab with the fill (2026-12-22, for increments 5 and 6)

`e30/fill` merged into `e30/joined` (955c8680c, the obstacles' and the objects' labs) on `e30/joined-fill`. The increment 3
repair comes with it.

- **What had to change:** the step itself only fills the map, so `Around` only added to its lines. The lab also lifts
  obstacles, marks cells and takes both back. `Around::again` (feature `lab`) reads one cell anew, and `ObstacleFill` calls it
  for every cell it changes. `Fill::score`, `Fill::weigh` and the rest of step 13 that play builds are `e30/fill`'s,
  line for line.
  The search got cheaper by that alone; no move was rewritten.
- **`LabMap`'s rivers** keep `leaves_out: false`: an unfinished river still ends the lab's map, as before, where play's custom
  map now leaves it out.
- **Nothing moved,** against `e30/joined`'s own build: 13 cases (`--players 2 --seeds 5 --from 4 --every 240 --work 0.5
  --tries 1 --variants drawn+all`, judged), `--objects` in five ways (`--rows`; `moves:300` and `gate,tight` among them) and
  `--obstacles plain,original,plain+search,plain+tight+search,after:12 --gaps moves=1000`, 65 and 78 lines, one a map: all
  equal, the search's counters too.
- **Tests:** on 30 random maps with 12 rounds of lifting, growing and taking back each, the lines are those of the map read
  afresh, and the scores those of `Fill::score`. Without any one of the four calls it fails.

### What the search on the obstacles costs now

`gaps::Search::run`, one call, inclusive, on the six cases of `objects`' price table (`--objects "own;search=moves:N"`), million
instructions. "× original" is the search alone by the original's whole run on that case, before the fill was cheaper
and after:

| case | 300 moves: before | after | growing in it | × original before | × original after | 1 000 moves: before | after | growing in it | × original before | × original after |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S, one level | 1 163 | **239** | 26 % | 0.78 | 3.15 | 4 078 | **841** | 25 % | 2.76 | 11.10 |
| M | 1 128 | **435** | 15 % | 0.34 | 0.91 | 3 280 | **1 245** | 15 % | 0.99 | 2.61 |
| M, two levels | 1 035 | **519** | 12 % | 0.34 | 0.79 | 2 847 | **1 298** | 15 % | 0.85 | 1.99 |
| L | 2 253 | **1 604** | 4 % | 0.61 | 1.43 | 7 462 | **5 201** | 4 % | 1.96 | 4.65 |
| XL | 1 561 | **665** | 11 % | 0.10 | 0.31 | 5 226 | **2 150** | 12 % | 0.32 | 1.01 |
| XL, two levels | 1 613 | **1 264** | 3 % | 0.18 | 0.33 | 5 109 | **3 773** | 3 % | 0.53 | 0.99 |

- **The search costs 22 to 79 % less.** Growing obstacles costs 89 to 94 % less and is 3 to 26 % of the search (24 to 85 %
  before). What is left are the floods, so a cheaper move is now a cheaper flood. L is the dear one,
  probably for whole floods by a door (`E30-log-obstacles.md`, section 6); not counted on this case.
- **Around the search** a stage has its frames, one map's rivers and the judging: about 10 to 330 million, from S to XL on two
  levels (the difference of whole runs, not counted by itself).
- **300 moves beside a whole new draw of the objects** (above): 2.8 of one on S, 1.1 on M (two levels 0.7), 1.6 on L,
  0.3 on XL (two levels 0.2).
- One case a size: L with 1 604 and M with 435 show how much the case matters. For a budget count more of them.
- **Gates:** fmt, clippy with and without `h3-pack-rmg/lab`, the tests of `h3-rmg` (388, with the lab 389) and `h3-pack-rmg` (71,
  the oracle's digests among them), `check-arch`, `check-rules`, `check-stubs`, `check-docs`. Coverage was not run again.
