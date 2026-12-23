# E30 — log: the original's look as a limit on finished maps (T4d)

## T4d — the look's measure in `h3-rmg` (2026-12-22, increment 4)

The user's decision of the day: the look is the original generator's (the survey
`docs/rules/surveys/E30-look.md`, T4a), a score of 1 000 is a limit and never an aim, no statistic counts on
one side only.

- **Built:**
  - **The measure** (`crates/h3-rmg/src/look.rs`, RMG-AIM-040 to -046): a finished map read as a scene
    (`look/ground.rs`), 25 statistics of each of its levels in integers, `LOOK_VERSION` 1. The outlines are
    counted corner by corner (`look/course.rs`), so nothing is thinned, followed or rooted.
  - **The table** (`look/table.rs`, RMG-AIM-047, -048): seven quantiles a statistic and group, the
    place among them in thousandths of a deviation, the score from 0 to 10 000 with the three statistics
    farthest out. A table's numbers are bounded when it is made (`LookTable::new`), so nothing overflows.
  - **The pack data** (`packs/sod/rmg-look.toml`, since "The limit under `strict-fixed`" below two tables; the
    format: `crates/h3-pack-rmg/src/look.rs`; the synthetic pack has a tiny one). `compile` attaches the last
    pack's table to the part it builds
    (`PackTexts`, `RmgRuleset::with_look`), **outside the part's content hash**: a table changes which
    attempt is kept, never an attempt.
  - **The gate** (`attempts.rs`, RMG-AIM-049): after the start's. `Objectives.look` and `Preset.look`, at most
    10 000, none: off; 1 000 in `sod:default`. A refused map can still be kept if no attempt is better
    (`Refusal::Look`, its excess the score less the limit). `FinishedReport.look` has the kept map's score.
    A limit on a part without a table is `GenerateError::NoLook` before anything is drawn.
  - **The CLI:** `--look n|none`; the provenance's `look:` line has the score, the limit, the table's digest and
    what is farthest out. A map kept above its limit is marked, no error, as a missed bound is.
- **The table belongs to the statistics:** it names their version and a *witness*, the digest of the
  statistics of five fixed maps of the original's. The test `the_packs_look_belongs_to_the_statistics` makes
  them again: a statistic that changes without a new table fails it. To write it again (the lab's float
  statistics are measured along, the most of its time):

  ```bash
  look="cargo run --release -p h3-pack-rmg --features lab --example look --"
  $look measure --out ref.txt   --seeds 4        # 2 561 maps
  $look measure --out scale.txt --seeds 8 --again 1          # 5 126 of other seeds: the scales
  fixed="--profile base:strict-fixed"
  $look measure --out sref.txt   --seeds 4 $fixed            # 2 580 maps
  $look measure --out sscale.txt --seeds 8 --again 1 $fixed  # 5 160 of other seeds
  $look quantiles ref.txt scale.txt sref.txt sscale.txt packs/sod/rmg-look.toml
  ```

### Against the lab's short form in floats

`$look verdicts ref.txt scale.txt test.txt two.txt damage.txt maze.txt`; `test.txt` as in the survey,
`two.txt` by `--again 9 --players 2 --ways original,custom`, `damage.txt` by `--again 4 --every 4 --ways ...`.

- On 644 held-out originals: above 1 000 are 33 in integers and 32 in floats, but only half of them the same
  maps: **33 verdicts differ**, the scores' rank correlation is 0.60. They hold different statistics (25
  a level for some 120), and who is the unlucky twentieth among ordinary maps is chance.
- **On the damaged maps the integers find more** (survey, section 10): of 45 ways and strengths they find as
  many or more in 42. The rank correlation there is mostly 0.8 to 0.95.
- The rim is in; it changes next to nothing (section 10).

### The numbers, two players, fresh seeds

Above 1 000 of the maps of one attempt (`$look refused two.txt`; 592 cases):

| generator, water | S | M | L | XL | all |
|---|---:|---:|---:|---:|---:|
| original, none | 2 / 49 | 1 / 72 | 2 / 39 | 3 / 28 | 8 / 188 |
| original, normal | 2 / 49 | 5 / 72 | 5 / 39 | 2 / 28 | 14 / 188 |
| original, islands | 5 / 42 | 2 / 63 | 6 / 58 | 5 / 53 | 18 / 216 |
| **original, all** | 9 / 140 | 8 / 207 | 13 / 136 | 10 / 109 | **40 / 592, 6.8 %** |
| custom, none | 6 / 49 | 1 / 72 | 2 / 39 | 8 / 28 | 17 / 188 |
| custom, normal | **10 / 49** | 4 / 72 | 2 / 39 | 1 / 28 | 17 / 188 |
| custom, islands | 11 / 42 | 1 / 63 | 4 / 58 | 0 / 53 | 16 / 216 |
| **custom, all** | 27 / 140 | 6 / 207 | 8 / 136 | 9 / 109 | **50 / 592, 8.4 %** |

The attempts by `sod:default` with both gates (`$look attempts --again 9 --players 2`, and `--again 11`; `$look
missed`), 1 184 maps. "After n": no attempt of the first n passed.

| maps | of them | after 1 | after 2 | after 3 | after 4 | attempts, mean |
|---|---:|---:|---:|---:|---:|---:|
| S | 280 | 19.6 % | 10.0 % | 8.2 % | 6.1 % | 1.38 |
| M | 414 | 3.1 % | 0.7 % | 0.5 % | 0.5 % | 1.04 |
| L | 272 | 5.1 % | 0.4 % | 0 | 0 | 1.06 |
| XL | 218 | 7.8 % | 0.9 % | 0.9 % | 0 | 1.10 |
| no water | 376 | 7.7 % | 1.9 % | 1.3 % | 0.5 % | 1.11 |
| normal water | 376 | 10.4 % | 5.3 % | 4.5 % | 4.0 % | 1.20 |
| islands | 432 | 7.2 % | 1.6 % | 1.2 % | 0.5 % | 1.10 |
| **all** | 1 184 | **8.4 %** | **2.9 %** | **2.3 %** | **1.6 %** | **1.135** |

- The two draws agree: 8.6 and 8.1 % after one attempt, 1.4 and 1.9 % after four.
- **The start's gate** refused 1 of the 1 184 first attempts; all the rest is the look's.
- **13 of the 19 that fail four times are small maps with normal water** (98 of the 1 184): the first fault
  below. The attempts keep the draw of the sea, so another attempt cannot mend it. Three to eight players
  (`$look attempts --again 12 --players 3` to 8, and `--again 13` for 3 to 6 and a part of 7), 2 644 maps:

| maps | of them | after 1 | after 2 | after 3 | after 4 | attempts, mean |
|---|---:|---:|---:|---:|---:|---:|
| S | 405 | 24.4 % | 15.1 % | 13.1 % | 11.4 % | 1.53 |
| M | 870 | 3.1 % | 1.1 % | 0.6 % | 0.6 % | 1.05 |
| L | 761 | 6.3 % | 2.0 % | 0.8 % | 0.3 % | 1.09 |
| XL | 608 | 7.7 % | 3.6 % | 1.8 % | 1.2 % | 1.13 |
| **all** | 2 644 | **8.4 %** | **4.1 %** | **2.8 %** | **2.3 %** | **1.153** |

- The original beside it, a small sample (four players, `--again 12 --every 4`, 92 maps): 4 above the limit,
  the custom generator's one attempt 8.
- By players: 9.4, 8.6, 7.6, 8.2, 5.3 and 5.9 % after one attempt with 3 to 8; the start's gate refused 4 maps
  of the 2 644.
- **Left out: template 22** (index in the part's table). With 3 players no attempt ever has a start for
  one of them, in all 28 cases (`NoStart`); with 4 it has too few start positions, as in the original (28
  more). The first is T4c's to know.
- **It is a few templates that fail four times,** S above all: 21 of the 60 maps are of template 48 on S,
  12 of 31, 8 of 0 and 20. Another attempt helps where a map was unlucky, not where its template is unlike the
  others of its size: **the table's groups do not know the template.** The original's own false alarms
  are as uneven: of its maps of template 8 on L and XL half are above the limit (18 of 33), of 42 on XL 7 of 15.
- **How many attempts:** the fifth to eighth would find few more. From the second on what is left falls slowly:
  two attempts take 65 % (two players) of what one leaves, the third 21 % of the rest, the fourth 30 %. Three
  or four are both fair; the price is in the mean only 1.13 to 1.15 runs either way.

### The price

In millions of instructions, one map each, seed 1, two players (`h3 rmg bench` under callgrind as
`benches/rmg/budget.sh` runs it, `--attempts 1 --look 10000`); normal water / islands. "The original" is the
fast fill's (`E30-log-fill.md`, "after"); its cost before is that times 1.9 to 4.0.

| size, levels | the gate | of the custom run | of the original's run now | of it before the fast fill, at most |
|---|---:|---:|---:|---:|
| S, 1 | 2.0 / 2.0 | 0.64 / 0.65 % | 1.8 / 2.1 % | 0.5 % |
| S, 2 | 3.6 / 3.6 | 0.64 / 0.68 % | 1.5 / 2.0 % | - |
| M, 1 | 8.3 / 8.5 | 0.74 / 0.59 % | 1.7 / 0.9 % | 0.6 % |
| M, 2 | 14.0 / 13.9 | 0.85 / 0.79 % | 1.5 / 1.9 % | 0.8 % |
| L, 1 | 18.9 / 18.1 | 0.72 / 0.60 % | 1.1 / 1.0 % | 0.5 % |
| L, 2 | 32.5 / 33.9 | 0.58 / 0.36 % | 1.2 / 0.5 % | - |
| XL, 1 | 33.8 / 32.7 | 0.54 / 0.39 % | 1.2 / 1.3 % | 0.4 % |
| XL, 2 | 58.4 / 59.6 | 0.61 / 0.37 % | 1.2 / 0.5 % | 0.6 % |

The repeated attempts cost more than the measure: whole runs. With `E30-log-fill.md`'s ratios of the custom
run to the original's and the mean attempts above (two players, by levels), if a refused run costs what another does:

| size, levels | attempts, mean | custom / original now, before and with the gates | custom / the original before the fast fill |
|---|---:|---:|---:|
| S, 1 | 1.61 | 3.13 -> 5.0 | 1.31 -> 2.1 |
| S, 2 | 1.19 | 2.53 -> 3.0 | 1.43 -> 1.7 |
| M, 1 | 1.09 | 2.01 -> 2.2 | 0.75 -> 0.8 |
| M, 2 | 1.00 | 1.91 -> 1.9 | 1.06 -> 1.1 |
| L, 1 | 1.08 | 1.64 -> 1.8 | 0.82 -> 0.9 |
| L, 2 | 1.02 | 1.77 -> 1.8 | 1.16 -> 1.2 |
| XL, 1 | 1.14 | 2.64 -> 3.0 | 1.22 -> 1.4 |
| XL, 2 | 1.03 | 1.61 -> 1.7 | 1.08 -> 1.1 |

The mean is not the worst case: `attempts = 4` lets one map cost four runs.

### What refuses the custom maps, and whether it is a fault

A list for whoever has the generator next; nothing of it is changed here. From `two.txt`: the medians in
deviations of the original's group, and how many maps are beyond the statistic's own limit, which one in a
hundred of the original's is.

1. **The sea of small maps with normal water: a fault, worth mending first.** The original gives them next to
   none: of 146 with one level 7 % have over 1 % of water and none over 16 %; of 195 with two levels 12 % have
   some, 4 % over 30 %. The custom ones are meant to have 45 % by a chance of 60 % where the zones have room,
   as on every size: 15 of 49 have it, 9 of those are refused at once, and some templates' on every attempt
   (0, 10, 19 to 22, 48, 49; `sea` +3.5, with it `roads` +3 and `backed` -3.5: what stands on the land is
   squeezed). *Without these 15 maps the custom generator is at 6.4 % and the original without its 6 at 7.2
   %.* The chance and the share would have to go by size, as the work does: on S a chance near 7 % (one level)
   and 12 % (two), a share near 9 and 27 %; or no sea on S at all.
   **Islands on S are the same fault, milder:** the sea is 47 % of the surface for the original's 34, and with one
   level 15 of 42 maps are refused at the first attempt (one-celled obstacles, pockets), 1.6 attempts in the
   mean. On M to XL it is 46 to 47 % for the original's 60, which the gate lets pass.
2. **The zones' borders are too smooth on M to XL.** `zones_teeth` lies at -0.5 (M, L) and -0.7 (XL) on the
   surface, at -0.9, -1.4 and -2.4 underground (the original's at 0), 39 of 452 surfaces beyond the limit
   for the original's 7. It is behind most of the refusals of XL without a sea. T3a's repair of the borders
   is the likely cause; I have not proved it. Worth a look, not urgent: one statistic alone refuses no map.
3. **The coast runs straight too long:** `coast_straight` at +0.5 (M) to +0.9 (XL), 27 of 290 beyond the limit for
   3 of 322. The same cause is likely (the coast is a border too).
4. **No fault, but the spread of small maps:** guards alone, roads, one-celled obstacles are far out on single
   maps (S: `roads` 13 of 140 beyond, for 2), with their medians at the original's. Another attempt mends
   those.

### Agent decisions (change freely)

- **The statistics are not the lab's:** 25 of its 120, without the patterns, the skeleton and the bends, picked
  by what the damaged maps lose without them, because all together find fewer damages than these.
- **Coarser groups:** the surface by size and water, not by the number of levels; the underground by size.
- **A statistic that a map lacks and all originals have** (no road at all) counts one and a half limits. In a
  trial without that only 14 % of the maps without their roads were found, for 74 %.
- **The limit is in the preset's file only as a number;** the table is not named there. The provenance names
  the table's digest where a map was judged.
- **The look is measured for a kept map even if it passes,** once an attempt, after the start's gate.

### Traps

- **A new statistic, a changed one or a changed step 1 to 15 of the original's** needs the table written again
  and, for the first two, `LOOK_VERSION` raised. The witness test says so for the maps it makes.
- **Two-level maps are seldom refused** (1.2 % of M to XL with two levels, 7.9 % with one): a map's score is
  its levels' mean, so a fault on one level counts half.
- `compile` takes a plain `(core, rmg)` pair still; such a part has no table, and `sod:default` on it is
  refused with `NoLook`. A test on a made table asks for `look: None` (`by_default` does).
- **An object's further entrances** (some prototypes have two) belong to its body for the lab's canvas now
  too; before, `backed` differed between the canvas and the engine on 2 of 16 maps.

- **`benches/rmg/budget.sh` and the workload `rmg/objective-xl`** run `sod:default`, so they count the gates and
  the maps made again too; `-- ` options go to both generators, so `--look none --attempts 1` cannot be
  given there. The workload's baseline is old since the fast fill anyway.

### Open

- **`lanes.toml`** (shared) does not have `packs/sod/rmg-look.toml` and `packs/synthetic/rmg-look.toml` yet;
  `check-lane` fails until they are in the rmg lane.
- **T3b's search** changes the layouts; the last two tables are to be made once more with it.
- **Checked:** the tests of `h3-rmg` and `h3-pack-rmg` whole, `h3-cli`'s before the last two changes in tests;
  coverage 100 % of lines and regions in `look*`, `attempts.rs` and `objectives.rs`.
- **Other formats:** the tables are of the original's maps in SoD. RoE's and AB's are judged by them as they are; I
  have not measured how many of their originals they would refuse. (The profiles: below.)

### For the user

1. **Small maps with normal water** (fault 1). (a) *A chance and a share by size*, the original's on S: hardly ever
   a sea there; S with normal water then looks like S without. (b) Keep decision 15 on S: one in
   eight of those maps (13 of 98) stays above the limit after four attempts. (c) Keep it and lift the limit
   on S with normal water. *Recommended: (a),* since the look decided on is the original's.

## T4d — the limit under `strict-fixed` (2026-12-22)

The review of increment 4: the table held `faithful`'s maps only, and by it most of the original's own small
maps under `strict-fixed` are unlike the original's.

- **Which flags move the look** (`$look moved --out - --again 3 --every 8`, 80 maps, `faithful` with one flag of
  the 25 off at a time; above 1 000 are 6 of 80 with none off):
  - `quirk.rmg.cosmetic` (RMG-QUIRK-21): 25 of 80. The suspicion was right: with the Overlap column read
    step 13 sets many more one-celled obstacles (`small_obstacles` at AUC 0.96).
  - `quirk.rmg.partition_units` (RMG-QUIRK-14): 7 of 15 on S, as before on M to XL. Nobody suspected it: with
    the zones' sizes in one unit the water zones find room on every size, so **with normal water every map of
    the original has a sea** (1 664 of 1 664; by `faithful` one in ten on S, 52 to 64 % on M to XL).
  - The other 23 leave the number above 1 000 between 5 and 8. Some shift a statistic under ground
    (`terrain_towns_count`, `pile_guard_shift`: AUC 0.3 to 0.7), none of them refuses maps.
- **These two are enough:** 645 fresh maps a row (`--again 21`), above 1 000 by the table of

  | the original's maps under | `faithful` | `strict-fixed` |
  |---|---:|---:|
  | `faithful` | 46 | 259 |
  | `strict-fixed` | **332** | 38 |
  | `faithful`, the two flags off | - | 40 |
  | `strict-fixed`, the two flags on | 42 | - |

- **Built:** `rmg-look.toml` has a list of tables, each with the `rules` its maps were made by: the values of the
  two flags. `compile` attaches the one that suits the core's quirks (`PackLook::suits`); `h3-rmg` still knows
  one table, that of its part. Other quantiles for one or two statistics would not
  do: the two flags move the obstacles' numbers and pictures, the sea, the roads and what stands at a wall,
  and with them the scales. The numbers of `faithful`'s table are the same as before,
  so no verdict there moved.
- **Rules between the profiles** (one of the two flags on, the other off) have no table: a limit on the look
  is then `NoLook` before anything is drawn, `look: None` (`--look none`) goes on as ever. No limit instead
  would let every map pass without a word; the nearest table refuses the original's own maps. No
  profile of the packs is such a one. The other 23 flags may be as they like.
- **The scales of `strict-fixed` are from four times the maps:** from 645 (`--again 1`) they gave 54, 51 and 45 of
  645 fresh maps above 1 000, 7.8 %; what one in twenty reaches is badly known from so few. From 2 580: 38, 36
  and 35. `faithful`'s stay as they are (46, 39 and 40 of 645, 6.5 %).
- **Tests** (`h3-pack-rmg`, `tests/look.rs`): `the_originals_maps_are_ordinary_by_either_profile` (the review's; with
  `faithful`'s table for both 2 and 19 of 20 maps are above 1 000, with `strict-fixed`'s for both 20 and 0),
  `the_packs_look_belongs_to_the_statistics` (a witness a profile), `rules_no_table_is_of_have_none`.

### The numbers

The original's maps, held out, above 1 000 (`--again 21` to `23`, all player counts; `$look refused [$fixed]`):

| profile | S | M | L | XL | all |
|---|---:|---:|---:|---:|---:|
| `faithful` | 31 / 420 | 35 / 639 | 29 / 483 | 30 / 393 | **125 / 1 935, 6.5 %** |
| `strict-fixed` | 15 / 420 | 41 / 639 | 25 / 483 | 28 / 393 | **109 / 1 935, 5.6 %** |

Two players, fresh (`--again 24 --players 2`, 592 cases), with the seas by map size (decision 23) and the rougher
borders in. The look at the first attempt above 1 000, the original's beside it:

| profile, generator | S | M | L | XL | all |
|---|---:|---:|---:|---:|---:|
| `faithful`, original | 12 / 140 | 5 / 207 | 10 / 136 | 7 / 109 | 34 / 592, 5.7 % |
| `faithful`, custom | 14 / 140 | 7 / 207 | 4 / 136 | 5 / 109 | **30 / 592, 5.1 %** |
| `strict-fixed`, original | 7 / 140 | 6 / 207 | 8 / 136 | 5 / 109 | 26 / 592, 4.4 % |
| `strict-fixed`, custom | 58 / 140 | 36 / 207 | 24 / 136 | 19 / 109 | **137 / 592, 23.1 %** |
| - its maps without water | 3 / 49 | 2 / 72 | 1 / 39 | 0 / 28 | 6 / 188 |
| - with normal water | **44 / 49** | **32 / 72** | **21 / 39** | **13 / 28** | **110 / 188** |
| - with islands | 11 / 42 | 2 / 63 | 2 / 58 | 6 / 53 | 21 / 216 |

No attempt of the first n passed all gates (`$look attempts`, `$look missed`; the balance's gate, shut starts,
refuses some 3 % of the first attempts in both profiles):

| profile, maps | after 1 | after 2 | after 3 | after 4 | attempts, mean |
|---|---:|---:|---:|---:|---:|
| `faithful`, S | 10.0 % | 3.6 % | 1.4 % | 0 | 1.15 |
| `faithful`, M | 5.8 % | 1.0 % | 1.0 % | 0.5 % | 1.08 |
| `faithful`, L | 8.1 % | 2.2 % | 1.5 % | 1.5 % | 1.12 |
| `faithful`, XL | 10.1 % | 3.7 % | 2.8 % | 2.8 % | 1.17 |
| **`faithful`, all** | 8.1 % | 2.4 % | 1.5 % | 1.0 % | **1.12** |
| `strict-fixed`, S | 41.4 % | 34.3 % | 31.4 % | 31.4 % | 2.07 |
| `strict-fixed`, M | 18.4 % | 15.9 % | 15.5 % | 15.5 % | 1.50 |
| `strict-fixed`, L | 19.9 % | 16.2 % | 16.2 % | 16.2 % | 1.52 |
| `strict-fixed`, XL | 22.0 % | 14.7 % | 11.9 % | 11.9 % | 1.49 |
| **`strict-fixed`, all** | 24.8 % | 20.1 % | 18.8 % | 18.8 % | **1.64** |
| - without the maps with normal water | 9.2 % | 2.7 % | 1.0 % | 1.0 % | 1.13 |

- **What is left under `strict-fixed` is no fault of the measure but the preset's dry maps.** The chances of a
  sea with normal water (decision 23) are the original's by `faithful`. By `strict-fixed` the original never
  leaves such a map dry, so a map meant dry is unlike it, on every attempt.
  **Tried in the lab** (`$look attempts ... --water normal --seas fixed`): with a sea on every map, as large as
  the original's middle eight of ten there, the same 188 cases are above 1 000 at the first attempt 6 times for
  110, none fails four times for 107, 1.09 attempts for 2.73.
- **Decided** (decision 25): the preset's seas follow the rules as the table does; built, with these numbers, in
  `E30-log-kinds.md`, "The seas by the rules". What was asked (decision 23 was taken on `faithful`'s maps): shall
  they? The numbers, by size and levels, were `FIXED_SEAS` in `examples/look/guise.rs`. Else
  `strict-fixed` keeps its dry maps, and they should not be held to this limit. Not changed here: it is the
  presets' format and the user's decision.
- **Islands are the same, milder:** the original's sea there is 62 to 70 % of the surface, the preset's 50; 11 of 42
  small maps are refused at first, none after four attempts.

### Traps

- **A new quirk flag of the rmg context, or a changed one,** may move the look: `$look moved` says so. If
  it does, it joins `MOVERS` (`examples/look/rules.rs`), and the tables are written again. A table knows
  only the flags it names; the witness test catches a change of what the two profiles do.
- **A test or a tool with a ruleset between the profiles** and `sod:default` gets `NoLook` if it is one of the two
  flags that differs.

## T4d — small maps of many zones, and a scale for each size (2026-12-23)

The question: S with one level took 1.9 attempts a map in `budget.sh`, nearly always on 7SB0b, 5SB0b, Small Ring
and 4SM0d. A fault of ours, or a limit that does not fit these templates? **Both,** and the first half of it is
mended.

The original's own maps and ours of S with one level, `faithful`, all player counts, above 1 000 in per cent by
the table as it was (`$look scores`; 180 and 72 maps a template, 60 and 24 for each water):

| template | zones | original | no water | normal | islands | custom, first attempt | no water | normal | islands |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 5SB0b | 7 | **38** | 28 | 37 | 48 | 38 | 29 | 25 | 58 |
| 6SM0d | 6 | **36** | 37 | 30 | 42 | 49 | 42 | 38 | 67 |
| 7SB0b | 7 | **24** | 18 | 18 | 36 | 51 | 38 | 58 | 58 |
| 2SM4d | 10 | 12 | 7 | 7 | 23 | 31 | 4 | 0 | 88 |
| 5SB0a | 9 | 11 | 7 | 5 | 20 | 21 | 8 | 17 | 38 |
| Small Ring | 8 | 10 | 7 | 7 | 17 | 32 | 33 | 21 | 42 |
| 4SM0d | 9 | 8 | 12 | 2 | 10 | 31 | 21 | 25 | 46 |
| the other 14 | | 2 to 8 | | | | 3 to 22 | | | |
| **all 21** | | **10** | 8 | 8 | 13 | **20** | 13 | 14 | 32 |

- **The limit misjudged the size:** the score's last scale was one for all sizes, and the original's small maps
  of one level differ more from each other than its others: 10 % of them were above 1 000, of M with
  two levels 3 %.
- **It still judges the template a little:** three templates are refused more often than others whoever makes the
  map (many zones close together: few walls to stand against, one-celled obstacles, open squares). On larger
  maps Newcomers and 8XM12 are such (39 to 67 % and 28 to 58 % by the old scale, 12 to 18 maps each). Zones
  by the map's area do not explain it: only the class of 170 to 250 cells a zone stands out (13 %), the others
  are at 5 to 6 %.
- **Ours are the other half,** by the old scale, in per cent of 504 maps a water:

  | S, one level | original | our layout alone | with the repair (the custom map) | the islands' sea at 35 % |
  |---|---:|---:|---:|---:|
  | no water | 7 | 11 | 13 | 13 |
  | normal water | 7 | 8 | 14 | 14 |
  | islands | 12 | **33** | 32 | **13** |

  The islands' sea is meant to be 50 % on every size (decision 13); the original's on S is 35. With that
  the islands are the original's again.

**Built: the last scale by the map's size** (`LookScales::sizes`, `sizes` in `rmg-look.toml`; RMG-AIM-048): the median
and the way to the 95th percentile of the original's maps of the same size and number of levels, 8 pairs of numbers
for 2 a table. "Farther than all but one in twenty of the original's maps" now holds on every size. The scales are
learnt from 5 126 and 5 160 maps (`--seeds 8 --again 1`), the quantiles and the limits of the statistics are unchanged.
Every scale by size, not the last alone, gave the same shares, so that was left out.

- **Held out** (`--again 9`, 21 to 23, and 24 with two players), the original's maps above 1 000, before and after:

  | rules | S | M | L | XL | all |
  |---|---:|---:|---:|---:|---:|
  | `faithful`, 3 171 maps, before | 7.3 | 4.4 | 6.0 | 7.1 | 6.0 |
  | after | 6.0 | 5.8 | 4.5 | 5.9 | **5.5** |
  | `strict-fixed`, 2 527 maps, after | 5.7 | 5.3 | 4.4 | 7.2 | **5.5** |

- **Custom maps, the first attempt above 1 000, and the attempts a map** (`$look attempts`, fresh cases):

  | rules, maps | above 1 000 | attempts, mean | never passed |
  |---|---:|---:|---:|
  | `faithful`, S one level, all player counts, 378 (before: 20 % of 1 512) | 7.4 % | 1.13 | 0 |
  | `strict-fixed`, the same, 189 | 13.2 % | 1.22 | 2 |
  | `faithful`, two players, S, 140 | 7.9 % | 1.11 | 0 |
  | M, 207 | 3.4 % | 1.05 | 2 |
  | L, 136 | 2.9 % | 1.07 | 1 |
  | XL, 109 | 1.8 % | 1.12 | 3 |

  M to XL under `strict-fixed` were not made again. Of the six that never
  pass three end on shut starts and three on the look.
- **`budget.sh`'s 45 maps of S with one level:** by their old scores 1.87 attempts a map before and about 1.18 after; 2
  never passed in four before, none after. Not run again: the price is to be read with `budget.sh`.
- **What it finds less:** of the damaged maps of the survey's section 5 (161 a way) 0 to 6 points fewer are above
  1 000, on S up to 11 (roads removed by a quarter 36 to 25 %).
- **Test:** `small_maps_have_a_scale_of_their_own`: 80 of the original's maps for five and six players; by the old
  table 12 above 1 000, by this one none.

**Not built, for the user or later:**

1. **The islands' sea by size** (decision 13 says 50 % on all): 35 % on S, 50 to 58 above. By the scores of the 1 512 maps above,
   put to the new scale, S with one level goes from 11 to 6 % at the first attempt with it. It needs the
   preset's `islands` by size, and with more land to fill it costs more a map. *Recommended.*
2. **A limit for each template:** three on S would have one of their own (1.4 to 2.4 times), more on L and XL. It
   gains 2 more points on S, needs 200 maps a template and size to know it, and a template of a player's own has
   none. *Not recommended:* four attempts mend it.
