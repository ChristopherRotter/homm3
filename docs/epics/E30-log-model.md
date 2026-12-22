# E30 — log: the integer model of a layout (T2c) and the search (T2d)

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
  are T2a's (`E30-log-sea.md`):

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
