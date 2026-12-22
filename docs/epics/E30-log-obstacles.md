## T5-research — obstacles for balance, prototyped in the lab (2026-12-22, increment 5)

**In short:** the obstacles alone can win a seventh to a fifth of the balance total without a visible
change: a search closes and opens 20 to 40 cells on a finished map, by the balance's own floods, for a tenth
to two thirds of a run. The objects win far more per draw (increment 6), but the search adds to them.
Reaction–diffusion does not pass the look at a strength that shows, and costs several runs. On the way it
turned out that the original's guards of passages can often be walked round; that can mostly be closed at no
loss of balance.

- **Built, all behind the feature `lab`** (play's build and `RMG_GENERATOR_VERSION` 2 as they were):
  - `h3-rmg`: `Trace::reseed` (other draws after any step), `ObstaclePlan::lanes` (step 6's lanes again),
    `Trace::refine_obstacles` with `ObstacleFill` (obstacles lifted, grown again by step 13's own score,
    undone), `Crossing` (a map whose obstacles change while its travels are watched: whether a change
    stirs any way, and the floods brought up to date with only the times that change).
  - outside the feature one refactor: `Land::arrive` and `TravelFrame` cut out of `Travels::new`, same result.
  - the lab: `--obstacles WAYS --draws N --gaps ... --rd ... --pictures DIR` (`lab/obstacles.rs`,
    `lab/gaps.rs`, `lab/turing.rs`), one line per map: total, seven aims, look, what became of the guards.
- **The cases:** two players, `--seeds 5 --from 4 --every 30`, 99 cases, as the bridge's and as worker
  `objects`' tables. Fresh, never looked at while tuning: `--seeds 6 --from 5 --every 30`, 119 cases.
  All on `drawn+all --work 0.5 --tries 1`. The parts marked *sea rule* also have
  `--tune kinds=0.6,bare=1` (RMG-Q6); the others were made before it was decided. It moves the one map's
  total from 20.6 to 20.9.

### 1 How much is there to win?

The layout fixed, other draws after one step; 95 cases of which no draw was refused. The balance total
(0 fair), the mean over the cases:

| drawn again | one map | best of 8 | best of 32 | spread within a case |
|---|---:|---:|---:|---:|
| nothing | 20.2 | | | |
| the fill (step 13) | 21.1 | 14.5 | 12.3 | 5.3 |
| lanes and fill | 20.7 | 14.3 | 12.0 | 5.7 |
| everything after step 5 | 21.6 | 8.7 | 6.4 | 9.8 |
| everything after step 2 | 21.8 | 9.8 | 6.2 | 9.8 |

- **The lanes add nothing to the fill.** Step 6's plan drawn again round the same objects moves the total
  no further than step 13 alone, and it cuts places off (below). It was dropped.
- **Which measures move** (spread within a case, the fill alone): mines 12, towns 10, treasure 10, rush 6,
  basics 5, close 4, shut 2. All seven a little, the three that count who gets where first the most.
- **Why:** not by longer ways but by guards. Step 13 leaves about 60 % of the cells the plan leaves to
  chance open; whether the one beside a guard is open decides whether a hero fights it or walks round.
- **The look does not notice:** share above 1 000 at 8 to 9 % for one fill or the best of 32.

### 2 The passages' guards do not hold

The share of (start, site) pairs reached past less of the passages' guards than the plan means, by the
travel model with every cell left to chance closed or as it is: **24 % on the original's own maps**, 24 % on
`drawn+all`. One was followed by hand (case 4, 41,20): a passage three cells wide, its guard at one end,
the third cell left to chance and open.

`+tight` marks for obstacles, before step 13, the cells where a way round would meet the plan's own way
(about 34 a map), and keeps free what only chance leads to. Then 3 to 4 % are left, in about one map of
five, dry ones too: landings from the sea, and ways kept free so that nothing is cut off; not taken apart.
The total hardly moves: 20.9 to 21.7 (± 0.9 on the paired difference) on the tuned cases, 22.1 to 21.9 (±
0.8) on the fresh.

**Chance also cuts places off:** of 792 fills drawn again 46 (6 %) lose a site another fill reaches, in 13
of 99 cases; the plan never led there. `+tight` loses none in 218 maps. The price in one case (1384): 449
cells kept free on a map half of which the plan does not reach, and a third of the pairs past less of a
passage's guard than before.

### 3 The candidates

*Sea rule*, 99 tuned cases; "moves" are tried, about 70 % of them valid:

| candidate | total | look median | above 1 000 |
|---|---:|---:|---:|
| `drawn+all` | 20.9 | 167 | 8 % |
| **A** search on the finished obstacles, 300 moves | 17.8 | 166 | 9 % |
| A, 1 000 moves | 16.6 | 181 | 9 % |
| A, 4 000 moves | 14.8 | 186 | 9 % |
| A with `+tight`, 300 / 1 000 / 4 000 | 18.7 / 17.6 / 16.0 | 195 to 204 | 7 % |

Without the sea rule (`drawn+all` 20.6, look 167, 11 %):

| candidate | total | look median | above 1 000 |
|---|---:|---:|---:|
| **B** gaps settled in the plan, guard by guard, 200 floods | 17.4 | 299 | 13 % |
| B, then every cell as the search saw it, 200 / 1 000 | 15.9 / 15.3 | 1 300 | 64 % |
| B, then A | 16.5 | 299 | 13 % |
| the best of 8 fills | 14.7 | 160 | 9 % |
| the best of 8 fills, each followed by A (200) | 12.6 | 161 | 10 % |

- **A** (`plain+search`): a move takes all cells left to chance round one pile's or mine's guard, or one
  cell, or a small window, and opens, walls or refills it; what stood there but for the gap grows again by
  step 13's score. It is kept only when the total falls. Refused when a site is reached no more, a wall
  between zones or round a pile opens, or a passage's guard holds less than before the search. After 1 000 moves
  about 11 were kept: some 20 cells closed and 15 opened.
- **B** (`plain+holes`) foresees less than it does: it judged 14.8 and the map came out at 17.4, as the fill
  still draws the other cells. Fixing those too gives the 15.9 but obstacles of the wrong shapes.
- `+free` (every pile's guard can be passed): 18.9; good, but without a choice who profits.
- **C, reaction–diffusion** (Gray–Scott, 0.055 / 0.062, seeded to cover the whole map, zone by zone as many
  obstacles as step 13 leaves; 50 cases, *sea rule*, `drawn+all` there 19.4, look 10 % above 1 000):

| field | for the cells left to chance: total, above 1 000 | in place of the lanes |
|---|---:|---:|
| full strength | 21.3, 78 % | 23.7, 88 % |
| half of the cells left to chance | 20.2, 30 % | 21.5, 52 % |
| 80 % left to chance | 20.3, 10 % | 19.9, 32 % |
| the same, coarser, fewer | 19.7, 8 % | 17.8, 36 % |

  It passes only where step 13 does the work again, and it wins no balance: it knows nothing of who gets
  where. In place of the lanes it never passed.

**The objects come first, the search on top** (without the sea rule, 200 moves; 98 cases): the best of 8 maps
drawn from step 6 on is 8.7; A on that one map makes it **7.5**. Eight more whole draws give 7.4.

### 4 The numbers for the decision

*Sea rule*, A with 1 000 moves; "±" is the standard error of the paired difference to `drawn+all`:

| | tuned: total | look median, above 1 000 | fresh: total | look median, above 1 000 |
|---|---:|---:|---:|---:|
| original | 23.3 | −32, 2 % | 23.4 | −4, 8 % |
| `drawn+all` | 20.9 | 167, 8 % | 22.1 | 196, 18 % |
| A | **16.6** (−4.3 ± 0.6) | 181, 9 % | **17.0** (−5.0 ± 0.7) | 173, 19 % |
| `+tight` and A | 17.6 (−3.3 ± 0.9) | 195, 7 % | 17.3 (−4.7 ± 0.8) | 205, 18 % |

- A is better on 96 of 99 and 112 of 119, and never worse. With `+tight` the fill is another one, so 23 and 21
  maps come out worse by its luck.
- The share above 1 000 is the layout's and the objects', not the obstacles': the best-looking of 32 fills
  still leaves 8 %. The fresh cases' 18 % is a matter for increments 3 and 6.

### 5 The look, a gate or a term

| | free | gate at 1 000 | term, 1 point of total per 100 of look |
|---|---:|---:|---:|
| A, 1 000 moves (tuned) | 16.6, 9 % | 16.7, 8 % | |
| A, 1 000 moves (fresh) | 17.0, 19 % | 17.1, 17 % | |
| the best of 8 fills | 14.7, 9 % | 14.7, 8 % | 14.7, 9 % |
| the best of 8 after step 5 | 8.7, 8 % | 9.4, 4 % | 8.9, 6 % |

The gate for A: a map it pushes over 1 000 goes back to the one before it. It costs 0.1 and is needed: on
one small map (case 154) a few cells took the look from 419 to over 2 000. A term inside the search would
cost about seven floods per move and has nothing to win.

What kept the look was one rule: **a move that wins nothing is not kept.** While such moves were taken, the
same search ended at a look of 516 and 15 % above 1 000 (13 cases).

### 6 The price

callgrind, *sea rule*; "a run" is the layout's search and one map:

| case | a run | step 13 of it | A, 300 moves | A, 1 000 | `+tight` |
|---|---:|---:|---:|---:|---:|
| 1204 (M, two levels) | 3.2 G | 45 % | 17 % | 57 % | 3 % |
| 1954 (L) | 5.8 G | 41 % | 20 % | 64 % | 2 % |
| 2884 (XL, two levels) | 9.5 G | 14 % | 11 % | 36 % | 6 % |

- **The cheap update pays.** Half of the valid moves change no way and are dropped unflooded; of the
  others 84 % find anew only what changes, on average 2 % of the times. With whole floods 300 moves cost
  46 to 88 %. Now half of A's price on M and L is growing obstacles, the rest mostly the floods by a
  door (a teleporter, a shipyard), which are still whole. `check=1` floods every move whole beside the
  update: equal on 13 cases with 300 moves each.
- Seven more fills cost about 300 % on M and L: the best of 8 is no rival.
- Reaction–diffusion: 1.0 G for 100 steps on case 1204, so about 30 G for the 3 000 of the field at twice
  the map's side, nine runs; at the map's side a quarter.

**What an integer port needs:** nothing new in kind. The total, the floods, the guards and step 13's score
are integers already; the search as recommended uses no heat, so no exponent, and draws from a generator of its
own. To be made: `Crossing` and `ObstacleFill` out of the feature with full tests (the update against the
whole flood as a property test), the search itself (about 300 lines), and for `+tight` one flood with every
cell left to chance closed and one with all open; the lab reads them off a first pass, play need not.

### Pictures

`/home/user/wt/pictures/obstacles/`: cases 184 (S), 814 (M), 1384 (M, two levels), 2104 (L, islands), each
from the left the original's map, `drawn+all`, A, `+tight` and A; cells that changed against `drawn+all` are
framed. `814-reaction-diffusion.png`: `drawn+all`, the field for the cells left to chance, and in place of
the lanes.

What a player would notice (I looked at them): between `drawn+all` and A I find no difference but the
framed cells: a bush or rock more or less beside a guarded pile, now and then a glade opened (184, right of
the middle). `+tight` is
another fill of the same map; what one notices is in play, that the guard between two zones must be fought.
The field's maps have clean-edged, evenly wide ways without single bushes, and in place of the lanes whole
blocks of the rim stand empty.

### Traps met

- **The first explanation was wrong.** I took the fill's swing for obstacles that do not fit and leave holes
  in the walls. Counted: on 156 maps of 13 cases no wall cell marked for an obstacle stays open. The holes
  are in the cells the plan leaves to chance.
- "Every guard on the way" and "the passages' guards" are two questions. Closing every way round every guard
  made the total worse (15.5 to 24.1 on 13 cases): a pile's guard then blocks a way it was never meant for.
- 13 cases say little about a mean: `+free` was worse there and better on 99.
- How many moves change nothing? Leaving out the times within eight cells of the move said 88 %; leaving
  out only the move's own cells it is half. Most changes stay near and small.

### Agent decisions, change freely

- A move must win something; the moves' mix (60 % round a guard, 40 % open, 40 % close, 20 % refill).
- The search runs after the roads, so it never touches one, and before the rivers.
- A landing from the sea is no way round a guard.
- Passages and their guards stay where step 6 puts them: gaps by travel time were tried round piles' and
  mines' guards only.

### Open

- Four and more players, and armies half or twice as strong: not measured here.
- What is left of the ways past passages' guards under `+tight` (one map of five).
- The travel model lets a hero land and walk where the game does; none of the ways round was played.
- Step 13's score takes 41 to 45 % of a run on M and L; cheaper, it would make several fills affordable.

### Recommendation: increment 5's scope

Small, and after increment 6: **the guards hold, then the search once on the finished map**, gated by the look.

- **T5a** — `Crossing` in the crate proper: the update equal to the whole flood (property test, corpus).
- **T5b** — the passages' guards hold and nothing is cut off: `+tight` in the custom plan, rule ids, the
  census's share of pairs before and after.
- **T5c** — the search after step 14 in the custom generator only: integer, its own draws, moves as a knob
  of the preset (300 to start with), every rejected move leaving the map as it was.
- **T5d** — the look's gate on the finished map (needs its integer form), the numbers of section 4 again on
  a fresh set with increment 6's objects, the bench.

Left out: reaction–diffusion, lanes drawn again, gaps settled in the plan, several fills.

### For the user, at increment 5's refinement

1. **Build it, and how far?** (a) The search and the guards: total about −3 to −5 on a map of 21 for a sixth
   to a fifth of a run at 300 moves and up to two thirds at 1 000, nothing to see. (b) The guards alone:
   no balance, 2 to 6 %. (c) Nothing, the time to more object draws. **My pick: (a) with 300 moves**, after
   increment 6: on the best of 8 object draws it wins as much as 8 more draws, at a fraction.
2. **Shall the guards between zones hold in custom maps?** The original's can be walked round for about a
   quarter of the ways. Yes: early rushes past a guard end; a player used to look for the hole finds none.
   No: as the original. **My pick: yes**, with a switch in the preset.
3. **Drop reaction–diffusion as the obstacles' pattern?** It was your idea in the input project. It passes the
   look only when it hardly acts, and wins no balance. Kept as a style of its own, off by default, it would
   need a look of its own to be judged by. **My pick: drop it.**
4. **The look as a gate for this step?** **My pick: yes**, at 1 000, against the map before the search: 0.1 of
   the total.
