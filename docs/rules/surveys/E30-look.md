# E30 — the look: how far a map is from the original's

A measure for E30's phase 2 (E30 T4a, 2026-12-21; increment 4's first question): one number that says
how far a finished map is from what the original's generator makes, so that an optimiser of obstacles
(increment 5) and objects (increment 6) cannot buy balance with ugliness. Measured on the port alone
(E14, equal to the original map for map), so nothing here needs the original data. The code is
`h3-pack-rmg`'s example `look` (floats, threads; nothing of it in play). Decimal points.

## 0. How it was made

```bash
look="cargo run --release -p h3-pack-rmg --features lab --example look --"
$look measure --out ref.txt   --seeds 4                   # the reference: 2 561 originals
$look measure --out scale.txt --again 1                   # the score's scale: 644 of other seeds
$look measure --out test.txt  --again 5                   # the false alarms: 644 of others again
$look measure --out final.txt --again 4 --every 4 --ways original,noise:1,...,hybrid:0.6     # section 5
$look measure --out lab.txt   --again 4 --every 8 --ways labyrinth:1,labyrinth:0.5,labyrinth:0.25
$look report ref.txt scale.txt test.txt final.txt lab.txt                                    # section 5
$look critic ref.txt scale.txt test.txt final.txt lab.txt                                    # section 6
$look patches --out - --again 4 --every 4 --ways original,noise:0.1,...                      # section 6
$look blind --out DIR --again 8 --maps 32 --ways ...      # pictures without names; then
$look eye ref.txt scale.txt DIR/key.txt MARKS             # section 7
$look measure --out factors.txt --again 3 --every 4 --water normal --ways original,hybrid:1,...  # section 8
$look table ref.txt scale.txt                             # section 3's quantiles, every group
$look same --out - ; $look cost --out - --every 20        # sections 9 and 10
```

`base:faithful`, the SoD format, the baseline's cases (`E30-baseline.md`: every template × size ×
levels × water that keeps it, one map a seed). `--again n` takes other seeds of the same templates and
settings. Every case and every damage depends on the case alone: the commands print these tables again
until the generator or the statistics move. The score's form was chosen on `--again 2` (80 cases a
way); section 5 is of `--again 4` (161 cases), which nothing was chosen on.

## 1. What it says

@@SAYS@@

## 2. What the original's maps look like

About 35 maps viewed before anything was measured, all 24 settings (`$look pictures`):

- **Lanes.** About half of the land is blocked (S and islands less, about 0.4). The free ground is a
  net of lanes 2 to 4 cells wide between walls 2 to 5 thick; on one level they run roughly the same
  way, a hatch (step 6 draws one direction per level). Rooms are rare and small.
- **Borders are walls.** Of the cells beside a zone's border 0.8 are blocked, one cell in 0.6, further
  in 0.4. Where three zones meet, and inside some zones, a wall swells to a solid lump of ten cells.
- **Edges are ragged by one cell,** in blocks two or three wide: an obstacle's footprint. Zones'
  borders wander by about two cells over a stretch of twelve and are nowhere straight for long.
- **Objects everywhere, evenly.** Nearly every open cell has one within two cells. They stand in small
  piles with their back to a wall, a guard beside.
- **Roads** are staircases that join the towns; many treasure zones have none.
- **Underground** the same net is cut into black rock, with a thin fringe of obstacles, often in a part
  of the level only.
- **Normal water** is either no sea at all (half of the maps) or one ragged continent with twenty
  small islets round it; **islands** are roundish zones apart, and the islets.

## 3. The statistics

123 on the surface, 109 underground, in seven families. Each is a count or a share of counts on one
level, so all could be taken over in integers. `stats.rs` defines them; the original's quantiles here
are of M, one level, no water (sea: normal water).

| family | statistics | for example, the original's 10 %, median, 90 % |
|---|---|---|
| mask | density; the share of walls at least 2 to 6 thick and of open ground at least 2 to 10 wide (largest square that holds the cell); the thinned open ground's length, ends and forks; the blobs' number and sizes; sides per wall cell; runs along rows and columns; pockets; how alike two cells 2 and 5 apart are, and how much that hangs on the direction; the zones' least and greatest density; density and brokenness over windows of 12 × 12 | density 0.49, 0.52, 0.57; open ground 3 wide 0.75, 0.78, 0.82; walls 4 thick 0.50, 0.59, 0.68; pockets 0.001, 0.003, 0.007 |
| pattern | how far the 3 × 3 patterns of walls, the same on blocks of 2 × 2, and the 2 × 2 patterns of open, wall, object and sea are from the originals' pooled ones (half the sum of the shares' differences) | 3 × 3: 0.08, 0.11, 0.16 |
| border | the zones' and the terrains' outlines: turns, teeth, straight runs of 3, 6 and 12, bend over 12, 24 and 48 edges, the zones' shape; the walls' density by the distance to the zone's border | zones' bend over 12: 1.7, 1.9, 2.0; density at the border 0.78, 0.83, 0.88 |
| object | objects of each kind per 1 000 land cells; the mean distance to the nearest, by kind; the share with another beside, near, or of the same class near; the piles' sizes; guards alone; backs to a wall; the open ground's distance to an object | treasures 26, 31, 38; another beside 0.69, 0.75, 0.81; back to a wall 0.84, 0.87, 0.90 |
| kind | obstacles per 1 000 land cells and their sizes; how often two on a land share the class or the picture; how much oftener two that touch; the classes' mix per land against the pooled one | touching ones share the class 1.5, 1.7, 2.0 times as often |
| road | roads and rivers per 1 000 land cells; bends, forks and ends; the mines' and treasures' distance to a road | roads 25, 38, 50 |
| coast | the sea's share, its parts, the coast's course (as the borders'), the shore's walls, the lands' number and the largest's share; only where the sea is 1 % of the map | lands per 1 000 land cells: median 2.4 |

How much they hang on the settings: size, levels and water move the surface's a good deal (S and
islands most), the underground's hardly. Each group of size, levels and water has its own quantiles.

`borders.rs` stands alone and gives the same numbers after step 6 as after step 15 (all of 80 maps'
surfaces, `$look borders --out - --every 8`), so a layout can be judged without its steps 7 to 15.

## 4. The distance

1. **A place.** A statistic's value becomes its normal score among the group's originals: by seven
   quantiles (2.5 to 97.5 %), beyond them on with the group's own spread, at most 12 deviations. One
   that every original of the group has and the map lacks counts as 3.
2. **The long form.** Places are weighed against each other by the inverse of the originals'
   correlations (drawn 5 % towards none): a Mahalanobis distance. Two statistics that always move
   together and now do not are as telling as one far out. Taken over each family and over all.
3. **A scale.** Each distance is measured from the originals' median in ways to their 95th percentile,
   averaged over the map's levels; the farthest of the eight counts. The score is that again from
   its median in ways to its 95th percentile, times 1 000, from 0 to 10 000. So half of the originals
   score 0, one in twenty above 1 000.
4. **What it is made of:** each family's own score, and each statistic's part of its family's
   (`$look parts`).
5. **The short form,** without a matrix: each place in units of what one original in a hundred reaches,
   the mean of the five farthest out, on the same scale.

Tried and left (on the choosing seeds): the mean of the statistics' excess beyond their quantiles (it
finds 0.43 of the first damages, the distance 0.67); one distance over all statistics without the
families (weak on roads, moved objects and one obstacle kind); the farther level in place of the levels' mean
(finds less on two levels: 0.33 to 0.48 of the damages against 0.51 to 0.59); the sum of the squares,
its root and its logarithm, and the shrinkage from 5 to 50 %, all within a few hundredths.

## 5. Does it tell?

**Originals of other seeds** (644): @@FALSE@@

**Damaged maps** (@@N@@ cases a way): the share scoring above 1 000 (an original does so in 5 %), and the
AUC, the chance that a damaged map scores above an original (0.5 none, 1 always). The strength is the
share of the land damaged, in one disc; of `thick` the rate of the free cells beside a wall, of `thin`,
`shuffle`, `one_kind`, `mix_kinds`, `scatter` and `roads` the share of the things changed, of
`straight` the smoothing's radius in cells, of `size` and `hybrid` a factor on step 2's size words. The
plans (`noise` to `thick`) keep the original's density and are finished by the original's own steps 11
to 15.

@@TABLE@@

By the family that finds it: the walls' damages by `mask` (and by `pattern` and all together when
strong), moved objects by `object`, `one_kind` by `kind`, roads by `road`, borders by `border`,
layouts by `border` and `coast`.

## 6. What the statistics know and the score does not

A **critic** learned per way (a linear discriminant on the same places, each map judged by one trained on
the other templates), and one that knows no statistics (*patches*: 144 random filters of 5 × 5 on the
map as drawn, at three scales). A control way, originals against originals, shows what is chance.

@@CRITIC@@

## 7. The eye against the score

32 pictures of a mix of ways, numbered in a mixed order and marked from 0 to 10 before their key was
opened; twice, by the agent, not by a player.

| mix | score's form | rank correlation | the eye tells the originals (AUC) | the score |
|---|---|---:|---:|---:|
| first (`--again 7`) | chosen after it | 0.34 | 0.77 | 0.90 |
| second (`--again 8`) | settled before it | 0.59 | 0.88 | 0.89 |

The first mix changed the form (the farthest place from 6 to 12 deviations, the root), so only the second
is a test. Where they differ:

- **The eye is harder** on a spoiled patch of a two-level map (`blobs:0.25`, `noise:0.25`, scores 840 to
  860, marks 8 and 9): the score averages the levels, and a patch is a small part of a statistic.
- **The score is harder** on what a picture hardly shows: borders smoothed (`straight:4`, 1 899, mark
  2), objects moved (2 649, mark 4), one obstacle kind (not in the pictures at all).

## 8. Phase 1's layouts (T1c's open question)

The lab's `hybrid` (best of four tries at half the work) finished by the original's steps, normal water,
55 cases of fresh seeds; medians, the coast's over the 26 cases where the original has a sea:

| maps | above 1 000 | AUC | coast per 1 000 land cells | lands per 1 000 | coast in runs of 6+ | zones' borders in runs of 6+ |
|---|---:|---:|---:|---:|---:|---:|
| the original | 2 % | 0.46 | 145 | 2.4 | 0.11 | 0.08 |
| `hybrid` at 1.0 | 56 % | 0.83 | 32 | 0.2 | 0.45 | 0.16 |
| 0.9 | 53 % | 0.84 | 55 | 0.3 | 0.42 | 0.20 |
| 0.8 | 22 % | 0.72 | 73 | 0.6 | 0.27 | 0.20 |
| 0.7 | 2 % | 0.57 | 107 | 1.1 | 0.19 | 0.17 |
| 0.6 | 4 % | 0.45 | 141 | 2.2 | 0.12 | 0.12 |

- **At 1 the look is lost on normal water:** the land fills the map to its edge, the islets are gone, the
  sea is a rim. **It breaks between 0.7 and 0.8.** At 0.7 the score lets the maps pass, but their coast is
  still shorter and straighter and has half the islets (each p < 0.001 against the same cases); at 0.6
  none of these differs.
- **Without water and on islands** the score accepts 1 and 0.6 (`--again 2`, 29 and 25 cases: 8 to 10 %
  and 7 to 8 % above). What differs there: without water the zones' borders bend more over 48 edges at
  both factors; on islands they are straighter, at 0.6 too.
- **The share of maps without a sea** is not in this measure: the original leaves 29 of these 55 with
  next to none, `hybrid` 7 at 1 and 21 at 0.6. That is a property of a set of maps, not of one.
@@SEA@@

## 9. A second corpus: the shipped maps

`Canvas::file` reads a map file (`h3_map::read`) into the same form as a generated map, and
`$look files --out shipped.txt --maps DIR` measures a folder of `.h3m` files into the same format, each
in its size's, levels' and water's group (the sea's share says which). A generated map written as a file
and read again gives the same statistics to the last digit, but for the 17 that need the zones, which a
file does not hold (`$look same --out -`, 16 maps). What is still to decide and to do:

- a reference of its own, not mixed in: hand-made maps are another look, and the user may want either;
- the groups are too small for quantiles by size and water: pool them;
- the 17 zone statistics dropped, or the zones guessed from the terrain and the walls;
- the shipped maps' statistics are numbers, not content, but whether a table of them may go into
  `packs/` belongs with Q13's rule for harvested data.

No map file was available here: only the round trip is tested.

## 10. The form for `h3-rmg`

Proposed for increments 5 and 6, in integers throughout; nothing of it is built:

- **The statistics** as counts and shares in ten-thousandths; largest squares, distances, thinning
  and components are integer already. The bend needs one integer root a stretch.
- **A table in the packs** (`rmg/look.toml` or a binary beside it): per group, level and statistic seven
  quantiles, per statistic its limit; per group the scale's median and way. With one underground group
  for all, about 24 × 123 + 109 rows of 7 numbers, 21 000 in all.
- **The place** in thousandths of a deviation by linear steps between the quantiles; **the short form**
  is then five maxima and a mean. **The long form** adds the symmetric matrices, about 20 000 numbers in
  16.16 fixed point, sums in `i64`, and an integer root per family.
- **The cost:** all statistics take 7 to 8 % of the generation's time (`$look cost`), so a whole measure
  a candidate is too dear for a search, one a finished try is not. A search needs a few statistics it
  can update by the cell: density, sides, thickness 2, the 3 × 3 patterns.

Recommended: the short form in `h3-rmg`, the long form and the critic in the lab as its judges.

## 11. Limits

- **It says *like the original's generator*,** not beautiful: a map better than the original's scores as
  badly as a worse one, and the quantiles know no direction. Whether some statistics should count on one
  side only (more variety, fewer pockets) is the user's.
- **Small damages pass.** A tenth of the walls thinned, a tenth of the objects moved, borders smoothed:
  AUC 0.6 to 0.7 (section 5). An optimiser that finds such a way can go far along it; a low score is no
  proof of the look.
- **An optimiser is not a random damage.** It will push where the measure is blind. The validation says
  nothing about that; only the critic trained on the optimiser's own maps does.
- **One map at a time:** variety over a set, such as the share of maps without a sea, is not seen.
- **The eye was an agent's,** on pictures of coloured cells, not a player's in the client.
- **The damages were chosen by who made the measure,** and the statistics with some of them in mind. The
  form was settled on other seeds of the same ways, so section 5 tests the seeds, not new ways.
- `mix_kinds` (the obstacles' pictures exchanged) is nearly invisible to the score; the original's
  clusters of one class are weak, and the pictures here do not show kinds.

## 12. For increment 4's refinement

@@ASK@@
