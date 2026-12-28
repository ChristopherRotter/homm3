# E30 — the look: how far a map is from the original's

A measure for E30's phase 2 (E30 T4a, 2026-12-21; increment 4's first question): one number that says
how far a finished map is from what the original's generator makes, so that an optimiser of obstacles
(increment 5) and objects (increment 6) cannot buy balance with ugliness. Measured on the port alone
(E14, equal to the original map for map), so nothing here needs the original data. The code is
`h3-pack-rmg`'s example `look` (floats, threads; nothing of it in play); play's own short form is
section 10's. Decimal points.

## 0. How it was made

```bash
look="cargo run --release -p h3-pack-rmg --features lab --example look --"
$look measure --out ref.txt   --seeds 4                   # the reference: 2 561 originals
$look measure --out scale.txt --again 1                   # the score's scale: 644 of other seeds
$look measure --out test.txt  --again 5                   # the false alarms: 644 of others again
$look measure --out final.txt --again 4 --every 4  --ways original,noise:1,...       # section 5's ways
$look measure --out lab.txt   --again 4 --every 12 --ways labyrinth:1,labyrinth:0.5,labyrinth:0.25
$look report ref.txt scale.txt test.txt final.txt lab.txt                            # section 5
$look critic ref.txt scale.txt test.txt final.txt lab.txt                            # section 6
$look patches --out - --again 4 --every 6 --ways original,noise:0.1,...              # section 6's ways
$look blind --out DIR --again 8 --maps 32 --ways ...      # pictures without names; then
$look eye ref.txt scale.txt DIR/key.txt MARKS             # section 7
$look measure --out seas.txt  --again 3 --every 4 --water normal \
      --ways original,hybrid:1,hybrid:0.9,hybrid:0.8,hybrid:0.7,hybrid:0.6,sea:1,sea:0.7,kinds:0.45,bare:0.6
$look measure --out isles.txt --again 3 --every 6 --water islands --ways original,sea:1,sea:0.7
$look report ref.txt scale.txt test.txt seas.txt          # section 8
$look seas ref.txt scale.txt seas.txt isles.txt           # section 8
$look table ref.txt scale.txt                             # section 3's quantiles, every group
$look same --out - ; $look cost --out - --every 20        # sections 9 and 12
$look quantiles ref.txt scale.txt sref.txt sscale.txt packs/sod/rmg-look.toml # section 10's tables (E30-log-guise.md)
$look verdicts ref.txt scale.txt test.txt final.txt       # section 10
```

`base:faithful`, the SoD format, the baseline's cases (`E30-baseline.md`: every template × size ×
levels × water that keeps it, one map a seed). `--again n` takes other seeds of the same templates and
settings. Every case and every damage depends on the case alone: the commands print these tables again
until the generator or the statistics move. The score's form was chosen on `--again 2` (80 cases a
way); section 5 is of `--again 4` (161 cases), which nothing was chosen on.

## 1. What it says

- **The score tells damaged maps from the original's.** Half of the walls' plan replaced, thickened, thinned
  or shuffled, half of the objects moved, a quarter of the roads gone or one obstacle kind: 52 to 100 % of
  the maps are off (above 1 000), where 5 % of the original's own are (section 5).
- **It misses small damages:** a tenth of the walls thinned or of the objects moved 4 to 6 %, borders
  smoothed 12 to 29 %. The statistics do hold them: a critic trained on the damage finds them (AUC 0.82
  to 0.96, section 6). So **the score is a gate, and each optimiser needs a critic trained on its own
  maps beside it.**
- **It agrees with the eye** as well as one can ask of 32 pictures: rank correlation 0.59 (section 7).
- **Phase 1's layouts:** on normal water the look breaks between the size factors 0.7 and 0.8; at 0.6 the
  score does not tell the layouts from the original. Of the sea objective's rules the last,
  `bare:0.6`, has the original's mix of dry maps and seas (section 8).
- **It is one map's measure.** What a set of maps is like, such as half of them having no sea, needs a
  measure of its own (section 11).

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
5. **The short form,** without a matrix: each place in units of what one original in a hundred reaches;
   the mean of the five farthest out, or of the three farthest of one family, whichever is farther on
   the originals' scale. Of section 5's maps the five alone put 33 % of `scatter:0.5` and 19 % of
   `roads:0.25` above 1 000, with the families it is 50 and 43 %, for up to 3 points less on the walls'
   damages.

Tried and left (on the choosing seeds): the mean of the statistics' excess beyond their quantiles (it
finds 0.43 of the first damages, the distance 0.67); one distance over all statistics without the
families (weak on roads, moved objects and one obstacle kind); the farther level in place of the levels' mean
(finds less on two levels: 0.33 to 0.48 of the damages against 0.51 to 0.59); the sum of the squares,
its root and its logarithm, and the shrinkage from 5 to 50 %, all within a few hundredths.

## 5. Does it tell?

**Originals of other seeds** (644): the score's median is 0, one in ten is above 585, and 5.0 % are above
1 000; by size and levels S 1.6 and 5.2 % (one and two levels), M 7.1 and 3.5, L 4.4 and 4.3, XL 7.4 and
2.0. The short form: 5 %.

**Damaged maps** (161 cases a way): the share scoring above 1 000 (an original does so in 5 %), and the
AUC, the chance that a damaged map scores above an original (0.5 none, 1 always). The strength is the
share of the land damaged, in one disc; of `thick` the rate of the free cells beside a wall, of `thin`,
`shuffle`, `one_kind`, `mix_kinds`, `scatter` and `roads` the share of the things changed, of
`straight` the smoothing's radius in cells, of `size` and `hybrid` a factor on step 2's size words. The
plans (`noise` to `thick`) keep the original's density and are finished by the original's own steps 11
to 15.

| maps made | score, median | above 1 000 | AUC | none / normal / islands | short form: above | AUC | critic, AUC | found by |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| `original` | 48 | 5 % | 0.53 | 6 / 4 / 5 | 6 % | 0.56 | 0.53 | – |
| `noise:1` | 6004 | 100 % | 1.00 | 100 / 100 / 100 | 100 % | 1.00 | 1.00 | mask, kind, pattern |
| `noise:0.5` | 3715 | 100 % | 1.00 | 100 / 100 / 100 | 100 % | 0.99 | 1.00 | mask, kind, pattern |
| `noise:0.25` | 2082 | 89 % | 0.97 | 94 / 96 / 77 | 93 % | 0.98 | 1.00 | mask, kind |
| `noise:0.1` | 674 | 34 % | 0.85 | 63 / 27 / 14 | 50 % | 0.90 | 0.99 | mask |
| `blobs:1` | 4414 | 98 % | 0.99 | 100 / 100 / 95 | 98 % | 0.99 | 1.00 | mask, object |
| `blobs:0.5` | 3049 | 81 % | 0.96 | 90 / 80 / 74 | 81 % | 0.96 | 0.99 | mask |
| `blobs:0.25` | 1330 | 58 % | 0.87 | 73 / 62 / 42 | 56 % | 0.86 | 0.95 | mask |
| `smooth:1` | 2513 | 86 % | 0.98 | 86 / 95 / 79 | 89 % | 0.98 | 1.00 | mask |
| `smooth:0.5` | 1129 | 52 % | 0.85 | 73 / 49 / 35 | 50 % | 0.88 | 0.99 | mask |
| `smooth:0.25` | 315 | 29 % | 0.71 | 33 / 40 / 16 | 30 % | 0.73 | 0.94 | mask |
| `hole:0.1` | 3602 | 86 % | 0.96 | 92 / 89 / 79 | 86 % | 0.97 | 0.98 | mask |
| `hole:0.25` | 4605 | 98 % | 0.99 | 100 / 100 / 93 | 98 % | 0.99 | 1.00 | mask |
| `solid:0.1` | 393 | 24 % | 0.75 | 39 / 22 / 12 | 20 % | 0.77 | 0.96 | mask |
| `solid:0.25` | 1082 | 55 % | 0.93 | 61 / 62 / 42 | 63 % | 0.95 | 1.00 | mask |
| `thick:0.15` | 463 | 19 % | 0.77 | 24 / 22 / 11 | 22 % | 0.81 | 0.99 | – |
| `thick:0.3` | 721 | 40 % | 0.85 | 61 / 42 / 19 | 42 % | 0.88 | 1.00 | mask, road |
| `thick:0.6` | 1355 | 69 % | 0.94 | 88 / 75 / 47 | 78 % | 0.96 | 1.00 | mask |
| `thin:0.1` | 118 | 6 % | 0.61 | 8 / 7 / 4 | 7 % | 0.66 | 0.96 | – |
| `thin:0.25` | 556 | 29 % | 0.83 | 33 / 29 / 26 | 39 % | 0.83 | 1.00 | mask |
| `thin:0.5` | 1959 | 78 % | 0.96 | 92 / 78 / 67 | 77 % | 0.95 | 1.00 | mask, kind, pattern |
| `shuffle:0.1` | 883 | 44 % | 0.89 | 57 / 45 / 32 | 62 % | 0.95 | 1.00 | mask |
| `shuffle:0.25` | 1904 | 85 % | 0.98 | 92 / 89 / 75 | 98 % | 0.98 | 1.00 | mask |
| `shuffle:0.5` | 2590 | 98 % | 0.99 | 96 / 100 / 98 | 99 % | 0.99 | 1.00 | mask, pattern |
| `shuffle:1` | 3241 | 99 % | 0.99 | 98 / 100 / 100 | 100 % | 1.00 | 1.00 | mask, pattern |
| `one_kind:0.25` | 5138 | 100 % | 1.00 | 100 / 100 / 100 | 97 % | 0.98 | 1.00 | kind |
| `one_kind:0.5` | 5867 | 100 % | 1.00 | 100 / 100 / 100 | 100 % | 1.00 | 1.00 | kind |
| `one_kind:1` | 6052 | 100 % | 1.00 | 100 / 100 / 100 | 100 % | 1.00 | 1.00 | kind |
| `mix_kinds:1` | 59 | 6 % | 0.57 | 8 / 4 / 5 | 6 % | 0.58 | 0.86 | – |
| `scatter:0.1` | 138 | 4 % | 0.61 | 6 / 2 / 5 | 7 % | 0.62 | 0.92 | – |
| `scatter:0.25` | 687 | 29 % | 0.88 | 31 / 7 / 49 | 19 % | 0.79 | 0.99 | object |
| `scatter:0.5` | 1669 | 82 % | 0.97 | 88 / 65 / 93 | 50 % | 0.91 | 1.00 | object |
| `scatter:1` | 2605 | 99 % | 0.99 | 100 / 100 / 98 | 80 % | 0.96 | 1.00 | object |
| `roads:0.25` | 1529 | 67 % | 0.92 | 67 / 75 / 60 | 43 % | 0.88 | 0.94 | road |
| `roads:0.5` | 3841 | 95 % | 0.99 | 96 / 96 / 93 | 89 % | 0.97 | 1.00 | road |
| `roads:1` | 2421 | 88 % | 0.98 | 86 / 87 / 91 | 63 % | 0.93 | 1.00 | road |
| `straight:1` | 225 | 12 % | 0.67 | 24 / 7 / 5 | 16 % | 0.72 | 0.82 | – |
| `straight:2` | 357 | 20 % | 0.72 | 37 / 20 / 5 | 23 % | 0.75 | 0.84 | border |
| `straight:4` | 470 | 29 % | 0.76 | 49 / 36 / 5 | 29 % | 0.79 | 0.83 | border |
| `rough:0.3` | 804 | 42 % | 0.84 | 59 / 58 / 12 | 47 % | 0.87 | 0.93 | border |
| `rough:0.6` | 1239 | 54 % | 0.88 | 82 / 62 / 23 | 53 % | 0.91 | 0.95 | border |
| `size:0.6` | 162 | 17 % | 0.62 | 4 / 20 / 25 | 14 % | 0.67 | 0.82 | – |
| `size:0.3` | 463 | 27 % | 0.77 | 8 / 11 / 58 | 24 % | 0.81 | 0.96 | coast |
| `size:0.1` | 2042 | 86 % | 0.97 | 79 / 88 / 100 | 85 % | 0.97 | 1.00 | border |
| `hybrid:1` | 213 | 24 % | 0.69 | 4 / 62 / 4 | 22 % | 0.70 | 0.90 | coast |
| `hybrid:0.6` | 4 | 5 % | 0.50 | 2 / 4 / 9 | 4 % | 0.52 | 0.71 | – |
| `labyrinth:1` | 5516 | 98 % | 0.99 | 100 / 100 / 94 | 98 % | 0.99 | 1.00 | mask, object, pattern |
| `labyrinth:0.5` | 3732 | 74 % | 0.95 | 80 / 73 / 67 | 77 % | 0.95 | 0.99 | mask |
| `labyrinth:0.25` | 2759 | 62 % | 0.89 | 70 / 67 / 50 | 66 % | 0.89 | 0.94 | mask |

(`labyrinth`, the reaction and diffusion of `E30-design.md` §5, on 53 cases, `size:0.1` on the 108 that
the generator can still make. The critic is section 6's; "found by" names the families that alone put
10 % and more of the maps above 1 000, the strongest first. `report` prints every family's share.)

**The labyrinth is not a full test of that candidate.** With the seeds and steps of `E30-design.md` §5 the
pattern does not reach all of a larger map: the pictures show whole zones left open and others walled
nearly shut, which the score finds by density and blobs alone. Whether a labyrinth that covers the map
would pass is open; increment 5 has to measure it if it takes the candidate up.

By the family that finds it: the walls' damages by `mask` (and by `pattern` and all together when
strong), moved objects by `object`, `one_kind` by `kind`, roads by `road`, borders by `border`,
layouts by `border` and `coast`.

## 6. What the statistics know and the score does not

A **critic** learned per way (a linear discriminant on the same places, each map judged by one trained on
the other templates), and one that knows no statistics (*patches*: 144 random filters of 5 × 5 on the
map as drawn, at three scales). A control way, originals against originals, shows what is chance.

The critic on the statistics is section 5's last column but one. The control stands at 0.53. It tells a
tenth of the walls thinned at 0.96 where the score stands at 0.61, a tenth of the objects moved at 0.92
against 0.61, the exchanged pictures at 0.86 against 0.57. So **the statistics hold the small damages; a
score that looks in all directions at once cannot, and one that knows the direction can.** It also
tells `hybrid:0.6` at 0.71 and `hybrid:1` at 0.90, among the first by their fewer monoliths, gates and
boats.

The patches' critic (107 cases a way), beside the statistics' one:

| maps made | patches | statistics |
|---|---:|---:|
| `original` (control) | 0.50 | 0.53 |
| `noise:0.1` | 0.73 | 0.99 |
| `smooth:0.25` | 0.68 | 0.94 |
| `solid:0.1` | 0.61 | 0.96 |
| `thin:0.1` | 0.61 | 0.96 |
| `shuffle:0.1` | 0.82 | 1.00 |
| `one_kind:0.25` | 0.61 | 1.00 |
| `mix_kinds:1` | 0.56 | 0.86 |
| `scatter:0.25` | 0.50 | 0.99 |
| `straight:2` | 0.50 | 0.84 |
| `hybrid:1` | 0.63 | 0.90 |
| `hybrid:0.6` | 0.58 | 0.71 |

It is behind everywhere, so it shows nothing that the statistics miss. That is weak proof: random filters
and some hundred maps make a poor critic, and a trained network was not tried.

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
55 cases of fresh seeds, the lab as of `e30/sea` d5312e39e; medians, the coast's over the 26 cases where the
original has a sea; the *rim* is the share of the map's outermost cells that are water while the next one
inwards is land, a mean (it is noted beside the score, not in it):

| maps | above 1 000 | AUC | coast per 1 000 land cells | lands per 1 000 | coast in runs of 6+ | zones' borders in runs of 6+ | rim, % of the edge |
|---|---:|---:|---:|---:|---:|---:|---:|
| the original | 2 % | 0.48 | 145 | 2.4 | 0.10 | 0.08 | 7 |
| `hybrid` at 1.0 | 64 % | 0.86 | 35 | 0.2 | 0.45 | 0.16 | 28 |
| 0.9 | 51 % | 0.84 | 55 | 0.2 | 0.42 | 0.20 | 38 |
| 0.8 | 20 % | 0.72 | 72 | 0.7 | 0.27 | 0.20 | 29 |
| 0.7 | 4 % | 0.58 | 107 | 1.1 | 0.19 | 0.17 | 19 |
| 0.6 | 4 % | 0.47 | 137 | 2.5 | 0.12 | 0.11 | 10 |

- **At 1 the look is lost on normal water:** the land fills the map to its edge, the islets are gone, the
  sea is a rim. **It breaks between 0.7 and 0.8.** At 0.7 the score lets the maps pass, but their coast is
  still shorter and straighter and has half the islets (each p < 0.001 against the same cases); at 0.6
  none of these three differs (p 0.17 to 0.38).
- **Without water and on islands** the score accepts 1 and 0.6 (section 5: 4 and 2 % of 49 cases above, 4
  and 9 % of 57). What differed there on the choosing seeds: without water the zones' borders bend more
  over 48 edges at both factors; on islands they are straighter, at 0.6 too.
- **The share of maps without a sea** is not in this measure: the original leaves 29 of these 55 with
  next to none, `hybrid` 7 at 1 and 21 at 0.6. That is a property of a set of maps, not of one.

**With the sea an objective** (T2a, `E30-log-sea.md`), the same 55 cases, and 36 on islands for the first
two rules:

- `sea:1`: the factor searched from 1, up to 1.25; `sea:0.7`: from 0.7 and no higher.
- `kinds:0.45`: a map draws whether it is meant to have a large sea (45 %) or none.
- `bare:0.6`: the same with the chance 0.6, and a map meant dry has its sizes held so small that the
  original's step 2 keeps no water point (`e30/sea` a920856f0).

"Off" is above 1 000; coast and lands are medians, the factor a mean.

| maps with 1 % of sea or more | water, levels | maps | off | sea % | coast per 1 000 land cells | lands per 1 000 | separate lands | factor |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| the original | normal, 1 | 14 | 0 | 47 | 143 | 2.4 | 16 | – |
| `sea:1` | normal, 1 | 22 | 1 | 21 | 73 | 0.3 | 2 | 0.79 |
| `sea:0.7` | normal, 1 | 19 | 2 | 22 | 80 | 0.3 | 2 | 0.67 |
| `kinds:0.45` | normal, 1 | 19 | 8 | 20 | 109 | 1.0 | 2 | 0.74 |
| `bare:0.6` | normal, 1 | 13 | 1 | 42 | 135 | 1.4 | 6 | 0.62 |
| `hybrid:0.6` | normal, 1 | 17 | 0 | 39 | 126 | 1.8 | 8 | 0.6 |
| the original | normal, 2 | 12 | 1 | 49 | 182 | 3.2 | 14 | – |
| `sea:1` | normal, 2 | 24 | 7 | 19 | 66 | 0.7 | 2 | 0.86 |
| `sea:0.7` | normal, 2 | 17 | 0 | 23 | 98 | 0.6 | 3 | 0.68 |
| `kinds:0.45` | normal, 2 | 20 | 8 | 9 | 44 | 0.8 | 1 | 0.91 |
| `bare:0.6` | normal, 2 | 12 | 0 | 38 | 115 | 1.1 | 7 | 0.74 |
| `hybrid:0.6` | normal, 2 | 17 | 1 | 44 | 138 | 2.4 | 8 | 0.6 |
| the original | islands, 1 | 19 | 0 | 56 | 278 | 4.6 | 24 | – |
| `sea:1` | islands, 1 | 19 | 1 | 50 | 193 | 2.1 | 10 | 0.72 |
| `sea:0.7` | islands, 1 | 19 | 0 | 50 | 201 | 1.9 | 8 | 0.61 |
| the original | islands, 2 | 17 | 0 | 54 | 271 | 3.3 | 7 | – |
| `sea:1` | islands, 2 | 17 | 0 | 48 | 191 | 1.8 | 5 | 0.69 |
| `sea:0.7` | islands, 2 | 17 | 0 | 49 | 191 | 1.9 | 5 | 0.53 |

| maps under 1 % of sea (normal water) | one level, of 27 | two levels, of 28 | off |
|---|---:|---:|---:|
| the original | 13 | 16 | 0 |
| `sea:1` | 5 | 4 | 0 |
| `sea:0.7` | 8 | 11 | 0 |
| `kinds:0.45` | 8 | 8 | 0 |
| `bare:0.6` | 14 | 16 | 4 |
| `hybrid:0.6` | 10 | 11 | 1 |

| maps by their sea, off / all | under 1 % | 1 to 15 % | 15 to 30 % | over 30 % | all 55 | AUC | rim, % of the edge | rim over a quarter of it |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 0 / 29 | – | 0 / 1 | 1 / 25 | 1 | 0.48 | 7 | 2 |
| `sea:1` | 0 / 9 | 2 / 3 | 6 / 43 | – | 8 | 0.75 | 28 | 35 |
| `sea:0.7` | 0 / 19 | 1 / 1 | 1 / 32 | 0 / 3 | 2 | 0.67 | 24 | 33 |
| `kinds:0.45` | 0 / 16 | 15 / 20 | 1 / 4 | 0 / 15 | 16 | 0.71 | 24 | 19 |
| `bare:0.6` | 4 / 30 | – | 1 / 7 | 0 / 18 | 5 | 0.59 | 9 | 6 |
| `hybrid:0.6` | 1 / 21 | – | 0 / 5 | 1 / 29 | 2 | 0.47 | 10 | 4 |

- **What the original makes of normal water** (1 244 maps, `ref.txt`, `scale.txt` and `test.txt`): the sea is
  under 1 % in 54 % of them, 1 to 15 % in 3 %, 15 to 25 % in 1 %, 25 to 30 % in 2 %, over 30 % in 40 %; the
  mean is 20 %. So a target of 20 % is the mean of two kinds of map and hardly ever a map.
- **`sea:0.7` passes for the original more often than `sea:1`** (its scores are lower on the same cases,
  p 0.03; the counts, 8 only there against 2 only here, p 0.11, do not settle it), but neither has the
  original's coast: 2 or 3 lands for 15, and half its length.
- **Two kinds alone fail on the leftover:** 15 of the 20 `kinds:0.45` maps with 1 to 15 % of sea are off, 1
  of all others. With the coast's statistics left out none of the 20 is, so nothing else in them looks
  wrong. The original's own small seas (40 of the 1 244) are as small but not so straight: 0.15 of their
  coast in runs of 12 and more, against 0.54. Held-out originals with 1 to 15 % are off in 2 of 6, so the
  score may be hard on that band as such; too few to say how much.
- **The leftover is mostly a rim** along the map's edge (its cause: `E30-log-sea.md`): of the `kinds:0.45`
  maps whose rim is over a quarter of the edge 14 of 19 are off, of the other 20 with a sea 2. Under
  `sea:1` it does not tell (6 of 35 against 2 of 11): beside a larger sea the score lets a rim pass, although
  the original seldom has one.
- **`bare:0.6` mends that.** No map keeps 1 to 15 %, the shares of the four bands are nearly the original's
  (30, 0, 7 and 18 maps for 29, 0, 1 and 25), so is the rim, and 11 maps fewer are off than under `kinds:0.45`
  (12 only there, 1 only here, p 0.003). Its seas are nearly as large as the
  original's; their coast is as long on one level and a third shorter on two, with half the islets.
- **What is left of `bare:0.6`:** 4 of its 30 dry maps are off, all on one level (held-out originals: 6 of 117;
  p 0.12, not settled), three of them by mines and treasures far from the roads, one S map by an open
  room. Worth a look when phase 2 places objects.
- **`bare:0.6`, `sea:0.7` and the fixed factor 0.6 are not told apart** by their counts (5, 2 and 2 of 55). The
  fixed 0.6 has the coast nearest to the original's, `bare:0.6` its mix of dry maps and seas. The score
  says nothing of the layout's other objectives; `E30-log-sea.md` has them for the sea's rules.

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

## 10. The form in `h3-rmg`

Built in E30 T4d (`crates/h3-rmg/src/look.rs`, RMG-AIM-040 to -049; its record: `docs/epics/E30-log-guise.md`),
a short form of its own, in integers throughout:

- **25 statistics** in six families, version 1 (`LookStatistic`): nine of the walls (density, pockets, the
  open squares of 2, 3 and 7 cells, the greatest one, the least dense window and the least and the most
  broken one), three of the borders (the zones' teeth, the lands' turns and teeth), three of the
  obstacles (their number, the one-celled ones' cells, two of one picture), two of the objects (against a
  wall, guards alone), four of the roads (cells, ends, bends, a goal's way there) and four of the sea
  (share, the coast's teeth and long straight runs, the rim). No pattern histograms, no thinning, no
  square root: an outline's course is counted corner by corner.
- **Why so few:** they were left when statistics were taken away one by one as long as the damages were
  found no worse. All 232 columns together find 61 % of the damaged maps, these 25 (48 columns with the
  underground's) 76 %: a statistic that says nothing only adds chance to the farthest few.
- **The tables** (`packs/sod/rmg-look.toml`, 21 kB each, `$look quantiles`): seven quantiles a
  statistic and group, on the surface by size and water, underground by size alone: 748 rows instead of
  1 668, and 5 of 644 verdicts differ. One table for each of the game's profiles: two quirk flags move the
  look (`cosmetic`, the obstacles' scores; `partition_units`, the sea), and by the other profile's table half of
  the original's own maps are unlike the original's. All numbers of this survey are `faithful`'s; those
  of `strict-fixed` are in the record.
- **The score** as section 4's short form, on it: 0 to 10 000, 1 000 what one in twenty is beyond;
  since 2026-12-23 one in twenty of the maps of the same size and levels (the record's last part). The numbers
  below are from before, by one scale for all sizes.

Both short forms, each at 1 000 (`$look verdicts`; the damages of section 5, 161 maps a way, fresh seeds):

| maps | in integers | in floats | AUC, integers | AUC, floats |
|---|---:|---:|---:|---:|
| the original, 644 held out | 5.1 % | 5.0 % | | |
| the original, 592 for two players, fresh | 6.8 % | 5.2 % | 0.50 | 0.51 |
| walls thinned, 0.1 / 0.25 / 0.5 | 17 / 45 / 88 % | 7 / 39 / 77 % | 0.65 / 0.85 / 0.97 | 0.66 / 0.83 / 0.95 |
| walls thickened, 0.15 / 0.3 / 0.6 | 57 / 77 / 95 % | 22 / 42 / 78 % | 0.87 / 0.93 / 0.99 | 0.81 / 0.88 / 0.96 |
| noise, 0.1 / 0.25 | 70 / 98 % | 50 / 93 % | 0.92 / 0.99 | 0.90 / 0.98 |
| blobs, 0.25 / 0.5 | 73 / 93 % | 56 / 81 % | 0.89 / 0.98 | 0.86 / 0.96 |
| objects moved, 0.1 / 0.25 / 0.5 | 19 / 58 / 80 % | 7 / 19 / 50 % | 0.66 / 0.88 / 0.96 | 0.62 / 0.79 / 0.91 |
| roads removed, 0.25 / 0.5 / 1 | 66 / 96 / 100 % | 43 / 89 / 63 % | 0.92 / 0.99 / 0.98 | 0.88 / 0.98 / 0.93 |
| borders straightened, 1 / 2 / 4 | 40 / 47 / 49 % | 16 / 23 / 29 % | 0.79 / 0.81 / 0.81 | 0.72 / 0.75 / 0.79 |
| one obstacle kind, 0.25 | 100 % | 97 % | 1.00 | 0.98 |
| obstacles' pictures mixed | 8 % | 6 % | 0.54 | 0.59 |

- **They are two measures:** their scores' rank correlation is 0.6 on originals (where nothing but chance
  ranks), 0.8 to 0.9 on most damages; of the originals 33 of 644 are above 1 000 in one form alone. The
  form in integers is not a rounding of the other: it finds more of nearly every damage that the other
  does not find in full. By the AUC the floats keep the zones' sizes at 0.3 and 0.6 (0.81 and 0.67 for
  0.75 and 0.63) and the walls thinned by a tenth; the obstacles' pictures neither sees.
- **The false alarms** on all fresh originals so far: 86 of 1 397, 6.2 %, a little more than the 5 % the
  scale was set to.
- **The rim** changes next to nothing today (a trial outside the repository: 76.1 % of the damaged maps
  with it, 76.2 % without; of 592 custom maps 7.8 and 8.4 %). It stays as the one statistic that knows the fault it was asked for (a custom sea along the
  map's edge, section 8), which the dry maps' rule has removed.
- **The cost:** a measure and its score take 0.4 to 0.9 % of a custom map's run in instructions.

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

*Decided on 2026-12-22: the original generator's look, 1 000 as a limit and never an aim, no one-sided
statistics, two kinds of maps with normal water. Section 10 is what was built of it. What follows is the
proposal as it stood.*

**Proposed:**

- **The form:** the *short* form, in integers, in `h3-rmg`: over section 5's 43 damages it puts 60 %
  of the maps above 1 000 on the average, the long one 61 %, and it needs no matrix, only
  quantiles. The long form stays in the lab for its weak places (moved objects, roads). **The patches do
  not go into play:** they must be trained on examples of what is wrong, cost more and find less (section
  6).
- **Its cost a map:** the statistics take 7 to 9 % of the generation's time (`$look cost`), the distance next to
  nothing. By the baseline's times that is about 2 to 3 ms on S, 9 to 11 on M, 19 to 27 on L and 41 to 55
  on XL. The patches' answers would take 38 to 48 %. So once per finished try, not inside a search.
- **Its threshold: 1 000,** the originals' 95th percentile: a map above it is thrown away or taken again,
  which costs one ordinary map in twenty. A bound, not an aim: below 1 000 a lower score says nothing
  (half of the originals are at 0), and an optimiser paid for it would make average maps.
- **For a set of maps** of an optimiser, on some 160 cases: at most 10 % above 1 000, and a critic trained on
  that set against the originals every round. Where its AUC is over about 0.7 its first statistics must be
  read and either mended or accepted: `hybrid:0.6` stands at 0.71, partly for its fewer monoliths, gates
  and boats, which are meant.
- **What it cannot see:** a set's variety and its share of dry maps; damages of a tenth; which of two
  like-sized pictures stands where; a spoiled patch of a two-level map, half of it; the rim, unless it is
  most of the sea (add it to the statistics); whether a map plays well; and a map that is better than the
  original's, which it takes for a worse one.

**To decide with the user:**

1. **Whose look?** (a) The original generator's, as here. (b) The shipped hand-made maps' (section 9). (c)
   Both, a map passes if it is near either. With (b) or (c) somebody must run `look files` where the
   maps are, and Q13's rule must cover a table of their statistics. *Recommended: (a) now, (b) measured
   beside it before increment 6 closes.*
2. **A gate or an aim?** (a) Maps above 1 000 are refused, balance decides below. (b) The score is one of the
   objectives, with a weight the player may set. *Recommended: (a);* (b) pulls every map to the
   average.
3. **The set's sea.** The original's normal water is dry in 54 % of the maps and over 30 % of sea in 40 %.
   (a) Keep that share: a map draws which it is (`bare:0.6`). (b) Always some sea, near 20 %, which the
   original hardly makes, as a look of our own (`sea:0.7`). *Recommended: (a);* the player who chose water
   and gets none may see it otherwise, so it is the user's.
4. **One-sided statistics?** (a) Every departure counts, as here. (b) More variety, fewer pockets, longer
   roads count as nothing. *Recommended: (a) until an optimiser is seen to be held back by it.*
