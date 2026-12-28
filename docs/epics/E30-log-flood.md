# E30 — log: the balance's floods made cheap

## The floods — a measure at a quarter of its instructions, every time the same (2026-12-22, for increments 4 to 6)

Asked for because increment 4's measure and both searches (`E30-log-obstacles.md`, `E30-log-objects.md`) flood the
map once per start (`Travels`, RMG-AIM-020), and those floods lead the searches since step 13 is cheap
(`E30-log-fill.md`). Two branches: `e30/flood` (from `e30/inc4`) and `e30/joined-flood` (the same in the joined labs).

### What was built

- **The steps of a map once for all starts** (`balance/ways.rs`). The first flood asked the marks of two cells, two corners
  and the edge of the map for every step of every start. Now each cell has two sets of directions, a bit each: the
  steps that cost their price and no more, and those that ask more (a guard, a Border Guard, two steps, the rest of the
  day). They are made 16 cells at a time from the marks, without a branch.
- **A bucket for each of the next 512 times** (`balance/queue.rs`) in place of a heap; what lies further off (a guard, a
  morning) waits in a heap. Cells of one time go on in another order than before. That changes no time: a flood's
  times are the least there are.
- **The price by the cell's land and road**, straight and diagonal, from a small table per start (the home land differs).
- **Which place is visited when** (`Land::visited`) without a division per neighbour.
- **`Crossing`, a map under change** (`balance/crossing.rs`), and **`TravelFrame`** (`balance/frame.rs`): see below.

### Before and after

`BalanceMeasure::new` on the finished custom map (`sod:default`), under callgrind, million instructions. Two players:
means of the three waters, for each the first case both generators make a map of. "Of the original's" is the measure by the
original's whole run, by its cost before step 13 was cheaper and now (the table in `E30-log-fill.md`).

| | before | after | less | custom run | its share before | after | of the original's: old cost | new cost |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| S, one level | 3.4 | **0.75** | 78 % | 370 | 0.93 % | 0.20 % | 0.3 % | 0.7 % |
| S, two levels | 5.6 | **1.19** | 79 % | 538 | 1.04 % | 0.22 % | 0.3 % | 0.5 % |
| M, one level | 12.4 | **2.75** | 78 % | 1 422 | 0.87 % | 0.19 % | 0.2 % | 0.4 % |
| M, two levels | 26.9 | **5.63** | 79 % | 2 008 | 1.34 % | 0.28 % | 0.4 % | 0.6 % |
| L, one level | 28.6 | **6.13** | 79 % | 3 166 | 0.90 % | 0.19 % | 0.2 % | 0.4 % |
| L, two levels | 61.5 | **12.81** | 79 % | 7 238 | 0.85 % | 0.18 % | 0.2 % | 0.3 % |
| XL, one level | 67.9 | **12.31** | 82 % | 10 449 | 0.65 % | 0.12 % | 0.2 % | 0.5 % |
| XL, two levels | 106.0 | **20.72** | 80 % | 12 834 | 0.83 % | 0.16 % | 0.2 % | 0.3 % |

Eight players, one case each with normal water:

| | before | after | less | share of the custom run before | after |
|---|---:|---:|---:|---:|---:|
| S, one / two levels | 10.8 / 19.5 | **2.1 / 3.2** | 80 / 83 % | 3.4 / 3.7 % | 0.7 / 0.6 % |
| M | 82.1 / 94.8 | **9.8 / 15.2** | 88 / 84 % | 7.4 / 5.3 % | 0.9 / 0.9 % |
| L | 165.1 / 257.9 | **20.0 / 32.8** | 88 / 87 % | 7.3 / 5.0 % | 0.9 / 0.6 % |
| XL | 281.9 / 343.9 | **34.1 / 49.9** | 88 / 85 % | 4.3 / 3.6 % | 0.5 / 0.5 % |

A measure of a finished map is under 1 % of a custom run at every size, so a gate that measures each map costs nothing to speak of.

### The attempts

Case 200 (M, one level, two starts), million instructions a measure:

| | | |
|---|---:|---:|
| before | 9.06 | |
| 1. the steps once for all starts, a bit per cell and row; buckets by time | 3.31 | −63 % |
| 2. marks and ground in one pass; only doors are looked for among the objects | 2.95 | −11 % |
| 3. visits without divisions; a door looked up only where one is marked; the queue's room at once | 2.59 | −12 % |
| 4. bytes, 16 cells at a time, in place of the rows of bits; the queue inlined | 2.49 | −4 % |
| 5. the inner loop by the set bits, no overflow checks in it | 2.33 | −6 % |
| 6. tables for the marks, three rows read at once | 2.26 | −3 %, dropped |
| as it stands, with what `Crossing` needs | 2.35 | |

Attempt 4 is under the 5 % by itself. It stays because it is the simpler code (150 lines for 198). Stopped at 6.

### A map under change: what increments 5 and 6 can build on

The obstacle lab's form (cells closed or opened, the times that hung on them found anew) can be what `h3-rmg` offers, and it is
built, as both labs' use of it is clear. It is an ordinary part of the crate, not behind `lab`; nothing in play calls it yet.

- **`TravelFrame::new(map, pace)`**: the starts, guards and places. `guarded_by` keeps some of the guards: both labs flood with the
  passages' alone. `flood(cells, objects, pace)` gives the `Travels` of any cells and objects.
- **`Crossing::new(&frame, cells, objects, pace)`**, then
  - `close(cell, closed)`: an obstacle closes a cell, or no longer;
  - `guard(object, beaten)`: a guard is beaten at another time (`Pace::beaten` of its strength);
  - `prize(object, prize)`: a place gives something else;
  - `refresh()`: the travels follow; it says whether anything the balance reads moved, a start's time at a place or at a
    start, or a prize. If not, the score is the one before, and nothing needs reckoning;
  - `travels()`; `mark()` and `undo()`: everything back to the mark, as `ObstacleFill` has it.
- **How:** first the times that hung on a changed cell are given up, in their order, then they are flooded from what is left.
  The start floods the whole map where that could be wrong: a changed or given-up cell beside a teleporter, its exit, a
  tent, a Border Guard or within three of a shipyard; a pace with a step that costs nothing (two cells could then hold each
  other up). Either way the times are `Travels::new`'s of the changed map.
- **Not built, as only one lab asks it or its shape is open:**
  - *A plan before its obstacles are built* (`Travels::planned`, the objects' lab): cells kept free are walked, nothing else. One more
    parameter of `Land::new` (`e30/joined-flood` has it, behind `lab`); increment 6 decides whether it needs it.
  - *Objects that move, come or go* (a pile put elsewhere, a mine): a new `Crossing`. The objects' lab prices those by the way to the place and
    the guard's time, without a flood, and floods once at the end.
  - *Refreshing near doors.* On L, 134 whole floods by doors are 262 of the 499 million of 300 moves; on M there were
    none. That is the next thing to win if increment 5 is to run on L.

### The search's moves again

`gaps::Search::run`, one call, inclusive, the six cases of `E30-log-fill.md`'s last table (`--objects "own;search=moves:N"`), million
instructions. "× original" is by the original's whole run on that case at its new cost:

| case | 300 moves: before | after | less | × original | 1 000 moves: before | after | less | × original |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| S, one level | 239 | **139** | 42 % | 1.83 | 841 | **435** | 48 % | 5.73 |
| M | 435 | **219** | 50 % | 0.46 | 1 245 | **677** | 46 % | 1.42 |
| M, two levels | 519 | **243** | 53 % | 0.37 | 1 298 | **611** | 53 % | 0.94 |
| L | 1 604 | **499** | 69 % | 0.45 | 5 201 | **1 472** | 72 % | 1.32 |
| XL | 665 | **309** | 54 % | 0.14 | 2 150 | **959** | 55 % | 0.45 |
| XL, two levels | 1 264 | **347** | 73 % | 0.09 | 3 773 | **1 087** | 71 % | 0.28 |

- **The lab's search now asks `Crossing`,** its own `stirs` and `update` are gone. It decides a little differently: a move that shifts only
  times the balance does not read is dropped at once; before, it was reckoned. So the maps are not the same ones.
  On 50 cases (`--seeds 5 --from 4 --every 60`) they are as fair: 300 moves 16.46 before and 16.19 now (difference −0.27,
  standard error 0.35), 1 000 moves 14.76 and 14.89 (+0.13, 0.28), from 19.53 without a search. The look's median is 116 and 116, and
  112 and 118. 98 and 62 moves of 300 were reckoned.
- **Growing is 9 to 41 % of the search now.** The rest is spread: refreshing, the floods that hold the passages' guards (a
  pace without prices, so always whole), looking round a move.
- One case a size, as before.

### Checked

- **The same times:** digests of every start's times, every place's and the scores, under five paces (the game's; no boats and a
  pick-up of 1 000 steps; odd prices; prices of 0 and a day of 7; prices near the end of the numbers), old code
  against new on 396 finished maps (every 13th case from the 3rd and from the 9th, both generators, `base:faithful` and
  `base:strict-fixed`): all equal.
- **Tests** (`balance/tests/`): the first flood is kept word for word as the tests' model. On 300 random maps (5 to 40 cells a side, one or two levels, all lands,
  water, roads, guards, doors on every other one), three starts each, every cell's time and visit is the model's. The queue is tested against
  a plain list, at the ends of its span. On 250 random maps with 12 rounds of changes each, `Crossing`'s travels are
  those of the changed map made anew, after marks and undoing too. Maps by hand for the boat that moves and the way back out of a monolith.
- **Faults put in:** 31, of which 26 were caught at once. For the other five the tests were widened, and they are caught.
- **In the lab:** 16 cases with 300 moves each and `check=1`: after every move that was not dropped before anything grew, the travels are the
  whole flood's.
- **The example `travel`** against the game's search (`--every 3`): no difference on 26 maps without teleporters; on 155 with some
  only those they explain.
- **Gates:** fmt, clippy with and without `h3-pack-rmg/lab`, the tests of `h3-rmg` and `h3-pack-rmg` (the oracle's digests
  among them), `check-arch`, `check-rules`, `check-stubs`, `check-docs`. The balance's six files have 100 % lines and regions
  from `h3-rmg`'s own tests. Not run: the scoped verify and `bench-check`.

### Traps

- **A day of no length** (`Pace::day` 0, which nothing refuses on this branch) sent a boat back to time 0, which a queue by time cannot follow. It now
  takes no rest instead. This is the one input whose times are others than before. `e30/fair` refuses it.
- **A closed cell is one no other object stands on.** `Crossing::close` opens it as bare ground; a place that is not entered would become one that is.
- **Whether the queue's `pop` is inlined decides about 5 %** of a measure. Count after a change with `lto = "thin"`, as play is built.
- **A step that costs nothing** makes every refresh a whole flood. `guarded_pace` in the lab is such a pace.

### For the coordinator

- `e30/flood` changes in `balance.rs` the module list, the imports and `Travels::new`, whose body went to `frame.rs`. With
  `e30/fair` (5defc7f39) one conflict: the names `lib.rs` exports from `balance`; keep both sides'. Tried and thrown away: that merge
  builds, clippy is clean and `h3-rmg`'s tests pass.
- `e30/joined-flood` is `e30/joined-fill` with `e30/flood` merged in; the lab's own `Crossing` and `TravelFrame` gave way to these. The same
  gates pass there (the example `travel` was not run again).
- No version moves: no map and no score is another.

### Agent decisions (change freely)

- 512 buckets: the game's dearest step off a guard is well under it. More would only be cleared for nothing.
- `Crossing` holds its own travels and undoes by a list of what it overwrote; a search needs no copy of the times.
- Random maps from fixed seeds and not from proptest, which `h3-rmg` does not depend on.
