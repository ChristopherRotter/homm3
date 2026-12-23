# E30 — log: the borders after a layout is chosen (increment 3's research)

## Borders — step 2's borders moved toward the objectives (2026-12-22, increment 3's research)

- **The question:** does changing step 2's borders, once a layout is chosen, win on the layout
  objectives, and what of it should increment 3 port.
- **The answer:** yes. A repair of the finished fills, cell by cell and in integers, takes the zones' sizes
  from 11.9 % off to 1.5 %, the worst zone from 25.7 % to 3.8 %, the maps with a teleport from 20 % to 15 %
  and the cost from 7.0 to 3.3 on the lab's 592 cases. It costs 2.0 to 2.5 % of the
  instructions of a run of one try up to step 6. Biased borders win little; the weighted diagram is no better
  than the repair and dearer.
- **Where it is now:** on `e30/borders` and `e30/research` alone, the hooks, the names after a `+` and the variant
  `power` that the commands below run; the working branch has the port (`E30-log-repair.md`), its lab `+repaired`.
- **Built,** all of it behind `h3-rmg`'s feature `lab`:
  - **The hooks:** `Trace::redraw` (after step 2's fills and after step 3's coasts: every cell's zone and
    land, to be changed), `Trace::bend` (a border's middle pushed aside before its jags) and
    `Trace::sites` (a weight per site of the triangulation). `partition/lab.rs` holds them; without the
    feature step 2, step 3 and the triangulation are the code they were.
  - **`examples/lab/repair.rs`:** the repair, integers only, as a port would have it.
  - **`examples/lab/borders.rs`:** the styles a variant takes after a `+`: `input`, `bias`, `repair`,
    `meet`, `gate`, `coast`, `level`, `sea`, `power`, and `all` = `repair+gate+coast+sea`, what
    increment 3 is to port.
  - **`examples/lab/aimed.rs`, `power.rs`:** the searches `aimed` (sizes weigh little, since the repair
    mends them) and `power` (annealing over power diagrams), and the weights of a diagram whose cells have
    given areas.
  - **`--rows`** (`main.rs`): a line per map on the standard error as soon as it is done. The lab prints its
    tables at the end, and a stopped run of an hour left nothing.
  - **`examples/lab/outline.rs`:** the borders' look beside the original's, with T4a's statistics
    (`examples/look/borders.rs`, `shape.rs`, copied unchanged from `e30/look`).

### The repair, as it is

1. **Regions.** Per level the zones by zone generator and one region for the cells of no zone (step 2's
   points; with normal water, the sea). What a fill left in pieces is made whole first (`tidy`): each piece
   but the zone's largest goes to the neighbour with the longest border.
2. **Targets.** The level's land shared out by the zones' base sizes, as `size` measures it
   (RMG-AIM's shares). The cells of no zone keep their number, or get the sea's target.
3. **A flow.** How many cells each border hands over: least squares over the graph of touching regions, the
   depth taken along each border weighed by its length (potentials in 1/256 of a layer, Gauss–Seidel, at
   most 200 rounds over at most 40 regions). A zone short of land so draws on zones that are not its
   neighbours, through those between.
4. **The cells.** Each border gives its cells from the line it has, layer by layer, from a heap keyed by
   layer, a smooth noise (up to 5 layers, drawn at every fifth cell), a grain per cell (up to 1 layer: the
   teeth) and a small pull toward cells the taker surrounds. The line it had therefore stays the pattern
   of the line it gets. Flow and cells run at most four times, until every zone is within 1 %.
5. **What a cell may not do:** cut its zone in two (the eight cells around it decide), take a border under
   the length its connection needs (6 cell sides between zones, 12 to a junction's), or leave a gate's
   common ground.
6. **The gates' ground (`gate`).** Two zones joined across the levels get about 60 cells that are theirs on
   both levels, where they are within 8 cells of it; refused where it would cut a zone or take an eighth
   of one. Then the flow once more.
7. **The islands (`coast`).** Their zones on level 0 stay as step 2 leaves them; after step 3 islets go to
   the sea and each island grows or is worn down to its share, two cells or more from the next zone.

### The closing table

Commit `102ee68d8`, on the lab of `e30/sea` `f1f530647` (the search's factor of the sizes, the sea at weight
1). Two players, every case, every map taken through all the steps:

`lab --players 2 --tries 4 --work 0.5 --whole --templates --rows --variants
original,hybrid,hybrid+repair,hybrid+all`

| variant | maps | refused | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea | towns | mines | objects |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original, best of 4 | 592 | 0 | 12.1 | 10.3 | 46 | 6.4 | 18.5 | 37.8 | 16.3 | 25.2 | 10.4 | 48.3 | 7.1 | 28.7 | 1 773 |
| `hybrid` | 592 | 0 | 7.0 | 6.4 | 20 | 2.0 | 11.9 | 25.7 | 13.3 | 12.6 | 9.1 | 20.3 | 7.2 | 28.8 | 1 931 |
| `hybrid+repair` | 591 | 1 | 4.1 | 3.2 | 19 | 1.8 | 2.3 | 6.1 | 14.4 | 14.8 | 4.1 | 22.5 | 7.3 | 28.7 | 1 960 |
| `hybrid+all` | 592 | 0 | 3.3 | 2.8 | 15 | 1.3 | 1.5 | 3.8 | 14.7 | 13.6 | 4.3 | 15.1 | 7.3 | 28.8 | 1 942 |

- **Map by map** (`hybrid+all` less `hybrid`): −3.71 ± 0.10, better on 578 of 592; 34 maps lose their
  teleports, 3 gain one. Both repairs beat `hybrid` on every template.
- **What gets worse:** `spread` by 1.4 points (a zone that takes cells is less round) and `levels` by 1.0.
- **By settings,** cost and the maps with a teleport in %:

| | original | `hybrid` | `hybrid+repair` | `hybrid+all` |
|---|---:|---:|---:|---:|
| none, 1 | 11.6 (52) | 6.4 (16) | 1.7 (16) | 1.7 (16) |
| none, 2 | 12.2 (39) | 7.1 (30) | 2.8 (19) | 2.4 (12) |
| normal, 1 | 15.1 (58) | 8.7 (16) | 4.7 (17) | 3.5 (15) |
| normal, 2 | 14.5 (33) | 8.5 (26) | 5.0 (28) | 3.7 (16) |
| islands, 1 | 8.7 (57) | 4.2 (13) | 3.7 (14) | 3.0 (14) |
| islands, 2 | 11.6 (37) | 8.1 (24) | 6.8 (24) | 5.5 (19) |
| L, 2 | 14.5 (55) | 8.8 (35) | 5.3 (35) | 4.0 (29) |
| XL, 2 | 16.5 (68) | 8.7 (45) | 5.2 (48) | 3.9 (32) |

- **The dense templates** T1c named, cost and maps with a teleport in % (10 to 13 maps each): 6LM10 14.9
  (100) → 7.1 (100) and 16.5 (100) → 6.6 (90), Dragons 14.8 (100) → 6.4 (100), 8XM8 12.8 (90) → 6.2 (90),
  8MM6 10.6 (85) → 4.6 (69), 8SM0c 9.1 (90) → 5.8 (80). Their cost halves, but **nearly every one of their
  maps still has a teleport**: they have more connections than the plane has room for borders. Borders do
  not mend that; which zones meet is the search's to find.
- **Two-level islands** stay the dearest (5.5): `levels` 20.9 and `no_zone` 16.6. The zones are bounded by
  their sea there.

### The ideas ranked

Every fourth case (148), `--tries 4 --work 0.25`, commit `1d0d4fdbc`: **the lab without the sea, and the
islands' zones still moved** (see "Which figures are older"). Good for the order, not for the levels:

| variant | cost | with teleports % | size | worst_size | levels | no_zone |
|---|---:|---:|---:|---:|---:|---:|
| `hybrid` | 7.0 | 25 | 13.3 | 27.3 | 16.8 | 5.8 |
| + `input` (idea 1, the input's bias) | 6.9 | 27 | 12.3 | 26.4 | 16.7 | 5.9 |
| + `bias` (idea 1, by the flow) | 6.7 | 26 | 11.9 | 25.2 | 15.2 | 6.0 |
| + `repair` (idea 2) | 3.6 | 25 | 2.2 | 5.8 | 20.0 | 1.7 |
| + `repair+meet` | 3.6 | 25 | 2.2 | 5.7 | 20.4 | 1.7 |
| + `repair+gate` | 3.4 | 19 | 2.4 | 5.9 | 18.8 | 1.6 |
| + `repair+gate+coast` | 2.9 | 18 | 1.2 | 3.3 | 18.7 | 1.8 |
| + `repair+gate+coast+level` | 3.0 | 18 | 1.2 | 3.3 | 20.6 | 1.4 |

1. **The repair:** nearly all of the gain.
2. **The coasts,** which touch islands alone: 0.5 over all the maps.
3. **The gates' ground:** maps with a teleport on two levels without water 19 → 12 %.
4. **The sea's target:** 0.4 over all the maps (3.7 to 3.3 on the sea's lab, commit `08daf6120`), 1.1 on
   normal water at one level.
5. **Not worth it:** the biased borders (0.1 to 0.3), `meet` (a common border made for zones that nearly
   touch: a few more zones meet, as many maps have a teleport), `level` (the underground's rock at 25 %).

### The weighted diagram (idea 3)

As step 2's cells alone (`hybrid+power`) it wins nothing (7.0 against 6.9, 74 cases of the lab without the
sea). As the search's model (`power`) it was 0.2 better than the repair on the lab without the sea. **That does not
hold any more.** On every fourth case with the closing table's command and commit:

| variant | cost | with teleports % | teleports | size | spread | levels | sea |
|---|---:|---:|---:|---:|---:|---:|---:|
| `hybrid` | 7.4 | 24 | 2.3 | 12.9 | 13.7 | 12.5 | 22.9 |
| `hybrid+all` | 3.5 | 18 | 1.4 | 1.5 | 15.1 | 13.5 | 17.6 |
| `power+power+all` | 3.7 | 18 | 2.0 | 1.4 | 15.7 | 21.1 | 14.0 |

Map by map it is 0.23 ± 0.15 dearer: even on one level (−0.15 ± 0.15), worse on two (+0.66 ± 0.25). What it
loses is `levels`: it weighs them by an estimate of its own (`aimed.rs`, `levels`), older than the sea's lab,
where `hybrid`'s learnt the land of each zone. With that it may draw level: not tried. It would need the lifted circle test in `i128`, power centres, another start for
the fills and a second model of the cells.

### The price

Millions of instructions (callgrind), steps 1 to 6 with one try, `--tries 1 --work 0.25 --svg DIR --case N`,
commit `102ee68d8`:

| case | the repair, per try | the run, `hybrid` | `hybrid+all` | `power+power+all` | the search, `hybrid` | the search, `power` |
|---|---:|---:|---:|---:|---:|---:|
| 40, S, 1 level, normal | 2.1 | 102 | 103 | 118 | 70 | 76 |
| 312, M, 2 levels, islands | 19.8 | 762 | 795 | 837 | 517 | 581 |
| 420, L, 1 level, islands | 32.7 | 1 190 | 1 308 | 1 448 | 783 | 864 |
| 576, XL, 2 levels, islands | 85.6 | 3 302 | 3 690 | 4 373 | 2 221 | 2 453 |

- The repair is 2.0 to 2.5 % of the run. It runs once per try: with four tries at half the work, as in the
  tables, each try searches half as long, and it comes to 3 to 4 % (reckoned, not measured). The rest of the
  difference to `hybrid` is the later steps on another map.
- On average it looks at 65 000 cells and moves 2 400 (`hybrid+repair` 30 000 and 1 900).
- The power search is 9 to 12 % dearer than `hybrid`'s, its run 5 to 19 % dearer than `hybrid+all`'s.
- The prototype is not tuned for speed: it copies the level for each gate it tries and scans it whole for
  each round's borders.

### The look

T4a's statistics on the closing table's maps: the mean, and in brackets its distance to the original's in
the original's standard deviations. `teeth` is not validated, the underground is not checked against step 15.

| level | variant | turns | teeth | straight ≥ 6 | bend 24 | coast turns | coast straight ≥ 6 | thin % | strands % |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| none | `hybrid` | +0.2 | +0.4 | −0.2 | +1.1 | – | – | +0.2 | +0.4 |
| none | `hybrid+all` | +0.4 | −0.9 | −0.3 | +1.1 | – | – | −0.1 | 0.0 |
| normal | `hybrid` | −0.7 | +0.3 | +0.7 | +0.5 | −0.6 | +0.7 | 0.0 | 0.0 |
| normal | `hybrid+all` | −0.1 | −0.7 | +0.1 | +1.0 | −0.5 | +0.7 | −0.1 | 0.0 |
| islands | `hybrid` | −0.5 | +0.1 | +0.5 | +0.8 | +0.1 | +0.5 | +0.1 | +0.1 |
| islands | `hybrid+all` | −0.4 | +0.4 | +0.4 | +1.3 | +0.2 | +0.2 | −0.1 | −0.2 |
| underground | `hybrid` | +0.2 | +0.1 | −0.1 | +0.6 | – | – | −0.1 | +0.1 |
| underground | `hybrid+all` | +0.2 | −0.8 | −0.2 | +0.9 | – | – | −0.6 | −0.2 |

- **Nothing leaves the original's range by more than 1.3 deviations.** With normal water the repair takes
  out the straight runs `hybrid` has. What it adds: fewer teeth (0.15 of the border against 0.17; a grain
  of 0, 32 and 64 gave 0.14, 0.20 and 0.28, so about 24 should meet it: not measured) and a little more bulge
  over 24 cells.
- **Ten pictures seen before and after** (cases 40, 112, 239, 276, 312, 336, 420, 456, 520, 576; `--svg`):
  - Ordinary maps look as before: jagged borders, no staircase, no straight line; the pockets of no zone are
    gone, small seas stand in the corners.
  - **The gates' ground shows on dense two-level maps** (Dragons, 6LM10): round lobes of one zone inside
    another, on a thin neck. The zones are whole (`pieces` 0.00 there), but the original draws nothing like
    it, and the statistics do not see it.

### The sea (RMG-AIM-012), and how a repair aims at it

- **Without a target the repair drains the sea:** normal water, one level, from 14.2 to 11.8 % of the
  level. The pockets of no zone on level 0 are water, and `tidy` gives them to their neighbours.
- **With the target** (`sea`: the flow's land is the level less the target, 20 % and 50 %) the middle half
  of the maps lies at 17.7 to 19.3 % on one level, 18.1 to 19.3 % on two, against 0.1 to 21.0 and 16.9 to
  21.1 before. The `sea` error falls from 20.3 to 15.1, on normal water, one level, from 35.8 to 26.7.
- **It cannot make a sea:** the water zones are one region whose cells the flow moves; without one there is
  nothing to grow. 25 of 95 one-level maps have under 1 % before, 22 after. Placing one is the search's work
  (its factor).
- **On islands** the target sets the land the coasts share out: a median of 46 % at the end on one
  level, 45 % on two, a little under the 50 % aimed at; why was not looked into.

### The refused map

- **Two maps in the whole research were refused, both `hybrid+repair` on islands,** both by step 15, the
  rivers: `Outside { at: [-1, -1, -1] }`.
  - Case 422 (3SB0b, L, one level, seed 925157336), on commits `da18b10bb` and `1d0d4fdbc`, the lab without
    the sea.
  - Case 463 (Worlds at War, L, two levels, seed 1606300832), in the closing table: `--case 463 --variants hybrid+repair --whole
    --tries 4 --work 0.5`.
- **The cause** is a known gap of the original's (`RiverFault::Outside`; survey §2.7.4), not a fault of the
  repair's. A river's lower course floods from its source to a cell with the river-end bit. When the flood
  runs dry, the original goes on from the last cell *examined* if that has the bit, though the flood never
  entered it: it has no cell before it, and the original reads outside its map. Every cell entered has one,
  so `[-1, -1, -1]` can come from nowhere else. In case 422 the flood was shut in: nine cells of coast at the
  map's upper edge, behind rivers laid before, the last cell examined water with the bit.
- **Not told apart:** whether the repair makes it likelier. 2 of about 3 500 different repaired maps
  against 0 of about 2 000 others (chance alone gives that four times in ten). Case 422 passes on the sea's lab, on another layout.
- **The rule a port needs:** the tries are judged after step 6, so a refusal at step 15 comes after the
  choice and loses the map, not the try. See question 1.

### Which figures are older

The closing table, the power sample, the price and the look are all of `102ee68d8`. Older, and not carried
into them:

- **The ranking** (`1d0d4fdbc`): before the sea's lab, before the islands' zones were left alone.
- **The teeth by grain, and every size of a parameter** (noise 80, tension 2, ground 60): the lab without the
  sea, 74 cases each.
- **The first full table** (`da18b10bb`: `hybrid` 6.4, `hybrid+repair` 3.3, `hybrid+all` 2.8, `power` 2.6): before
  the grain, the drowned islets, the sea and the islands' rule. Nothing here rests on it.

### What to build in increment 3

In this order, each a task of its own, each switched on by the objective generator alone (a field of
`PartitionInput` and of `TerrainInput`), so the original's maps cannot move:

1. **The repair of the sizes, with the sea's target.** A new module `partition/repair.rs`, called at the end
   of `partition()` over each level's zone bytes; the tries get it with nothing else changed. Cost 7.0 →
   4.1, about 3.7 with the sea's target. Rules:
   - a level's land is shared out by the squares of the base sizes; with normal water it is the level less
     the sea's target; level 0 of islands is left alone;
   - pieces of a zone but the largest, and cells of no zone without a point of step 2's, go to the neighbour
     with the longest border;
   - the flow's potentials in 1/256 of a layer, at most 200 rounds; borders served from the largest flow, ties
     by the zones' numbers; cells by key, then by number;
   - a cell never cuts its zone, nor takes a connection's border under 6 sides (12 to a junction).
   - *In integers:* `repair.rs` is already. The shares of the sea are floats in `borders.rs`: take
     `SEA_TARGETS`. The noise is a hash of (seed, cell): the seed is one draw of the try's own `Rng`, never of
     the original's stream.
2. **The islands' coasts,** in `terrain.rs` after the islands' fill and before the painting, with the same
   module: 0.7 on islands of one level, 1.3 on two (the gates' ground included).
3. **The rivers' rule** (question 1), before or with 1.
4. **The gates' ground** (`overlap`), behind a value of the presets (question 2).

**The price** of 1, 2 and 4 together: 2 to 86 million instructions a try. **The search's
probe** (`StepTwo`) runs `partition()` on candidates: with the repair in it the search sees the true map but pays
the price per candidate; start with it off there and measure. **Not to port:** the bias, `meet`, `level`, the
power diagram.

### Checked

- Formatting, clippy with and without the feature, the tests with and without it (the oracle's digests hold with
  the hooks compiled in and unanswered), `check-arch`, `check-rules`, `check-stubs`, `check-docs`: green on
  `102ee68d8`; only this record changed after it.
- Coverage of the play build: `partition.rs`, `terrain.rs` and `triangulation.rs` at 100 %. The one file with
  uncovered lines is `placement.rs` (44 to 69), increment 2's stub at the merged commit; `generate.rs` and
  `towns.rs` miss regions, in code this branch did not change.

### Agent decisions (change freely)

- `all` holds the sea's target, since RMG-AIM-012 is an objective now.
- The islands' zones are left alone. With them moved, 24 island maps gained a teleport and 8 lost theirs
  (one level: 13 → 26 % of the maps): step 3 draws the islands from step 2's *polygons*, so the coasts no
  longer faced each other and shipyards found no site. Now 3 gain and 7 lose one. Keeping the land contacts of
  joined islands was tried too and changed nothing; it is out again.
- The grain 16, though the teeth would take about 24: it was chosen before the sea's lab.
- No thickness rule: one that kept necks of 2 or 3 cells made more thin parts (5.5 %) and straight steps.

### Traps

- Step 3's islands come from step 2's polygons, not from the zones' cells: change the cells and the two
  disagree.
- An average hid that: `hybrid+all` was better overall while one-level islands doubled their teleports. Look at
  the table by settings, and map by map (`--rows`).
- The cells of no zone on level 0 are sea: whoever fills them drains it.
- A ranking holds for the lab it was made on: the power search's lead went with the sea's lab.

### Open

- The lobes of the gates' ground on dense two-level maps.
- The teleports of the dense templates: which zones meet, the search's to find.
- Two-level islands' `levels` and `no_zone`.
- The power search with `hybrid`'s estimate of the land per level.

### Questions for the user

1. **A river that cannot be finished** (2 of about 3 500 repaired maps): the original reads outside its map there,
   the port refuses the whole map.
   - (a) The objective generator lays no river there and goes on. The map lacks one river; one line, no retry.
   - (b) The map is made again from the next best try. Nothing odd in the map, but the layouts of all the tries
     must be kept, and a refused map costs up to twice the time.
   - (c) As now: refused, the caller takes another seed.
   - *Recommendation:* (a), for the objective generator alone; the original's stays as it is. Until answered:
     (c), nothing is changed.
2. **The gates' ground:** two zones joined across the levels get room for a gate, at the price of odd lobes on
   dense two-level maps.
   - (a) On: maps with a teleport on two levels without water 19 → 12 %, lobes on templates such as Dragons.
   - (b) Off: no lobes, more teleports.
   - (c) A value of the presets.
   - *Recommendation:* (c), on by default, and looked at again when phase 2 has its measure of the look.
