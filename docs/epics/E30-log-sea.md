# E30 — log: the sea (T2a)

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
