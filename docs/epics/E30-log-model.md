# E30 — log: the integer model of a layout (T2c)

## T2c — the integer model (2026-12-21/22, increment 2)

- **Built,** `crates/h3-rmg/src/placement/` (pure, `no_std`, no `Real`, nothing of it called yet: T2d
  brings it in and takes RMG-STUB-5 and the `allow(dead_code)`s out of `placement.rs`):
  - `problem.rs`: `Problem` (per zone base, demand, disc radius, where it may stand; the links between
    different zones; the sea's target) and `Layout` (positions in 1/256 of a cell, a level per zone, one
    `factor` of the sizes in 1/256). `Layout::write` gives whole cells, no two zones of a level on one.
  - `points.rs`: step 2's added points (RMG-ZON-010, -011). Each remembers a zone that blocks it, so a
    move of one zone tries few of them again.
  - `cut.rs`: the cells. A corner is the exact ratio of two bisectors, and whether a site cuts it off is
    decided on that ratio (`i128`, the only place). So a cell hangs on the set of sites alone, not on
    the order they come in, and a model taken from layout to layout says exactly what a fresh one says.
    Corners are rounded once to the unit; a level's cells tile the map to the square unit. The bounds
    (side 144, 127 zones, eight points each) are in the module's head, the extremes in its tests.
  - `model.rs`: `Model::go(&layout)` cuts again only the cells a change can touch, `back()` undoes it.
    **`Estimate::new(problem, levels, shapes, meetings, water)`** is the one function of the objectives:
    it takes per zone a `Shape` (cells, land, spread, risk), per connection a `Meeting` and level 0's
    share of water, so step 2's drawn map can feed it as well as the cells. `Estimate::cost` weighs it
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
