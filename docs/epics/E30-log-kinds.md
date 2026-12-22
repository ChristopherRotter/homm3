# E30 — log: two kinds of maps with normal water (T3c)

## T3c — a sea or none (2026-12-22, increment 3)

Decision 15 (RMG-Q6): with normal water a map has a sea by a chance of 60 %, then 45 % of level 0, else it
is dry; islands keep 50 %. The lab's trial of it is `--tune kinds=0.6,bare=1` (T2a's record, question 2).

- **Built:**
  - **The settings.** `Objectives` and `Preset` have `sea_chance` beside `sea` (normal water, islands),
    both at most 10 000 (`SettingsError::SeaChance`, `Sea`). `packs/sod/rmg-presets.toml`:
    `sea = { chance = 6000, normal = 4500, islands = 5000 }`. The CLI: `--sea [chance:]n` or
    `--sea [chance:]normal,islands`; the provenance's line gives the chance where it is not sure.
  - **The kind** (`crates/h3-rmg/src/sea.rs`, `Objectives::meant`): `best_of_tries` draws it once, the
    first draw of the map's own layout stream (`StreamId::MAP_LAYOUT`), never from the original's
    generator. From there on every step gets the map's own `Objectives`: `sea_target(water)` is `None`
    without water, `Some(0)` for a map meant dry, else the target. `LayoutReport::sea` holds it, the CLI
    prints `meant dry` or `meant 45.00 %`.
  - **A map meant dry** (`placement/problem.rs`, `Problem::size`, `scales`): the factor does not move and
    level 0's sizes stay so small that step 2 leaves no water zone (`bare_size`). The error is min(1,
    share / 20 %) in the model and in `LayoutMeasure` (`DRY_WORST`).
  - **RMG-AIM-012** says both errors, the kinds and the room; its tests are in `objective/tests.rs`,
    `sea/tests.rs` and `h3-pack-rmg`'s `a_map_with_normal_water_is_dry_or_has_a_sea`.
  - **The example `objective`** (the census) got `--water`, `--rows` and a table of the maps by their sea,
    with the cost and the cost without the sea.
- **One definition for the original:** its maps are measured against 20 and 50 % (`SEA_TARGETS`), as in
  the baseline, whose rows stay. Costs *with* the sea no longer compare the generators or an old build with
  a new one; compare the cost without the sea.

### Measured with T3a's repair in (the merge with `claude/funny-mayer-ky65j0`, 82dade45f)

Two players, normal water, one try, the preset's work, after step 6; the same cases in every row. "One
target" is the merged engine with a sea of 20 % for every map, as 82dade45f has it. Shares of maps by level
0's share of water:

| profile, generator | maps | under 1 % | 1 to 15 % | 15 to 30 % | over 30 % | cost without the sea |
|---|---:|---:|---:|---:|---:|---:|
| faithful, original | 1 504 | 54 | 5 | 4 | 38 | 13.5 |
| faithful, one target | 1 504 | 20 | 0 | 80 | 0 | 2.58 |
| **faithful, two kinds** | 1 504 | **55** | **0** | **0** | **45** | **2.90** |
| strict-fixed, one target | 502 | 0 | 0 | 100 | 0 | 2.60 |
| **strict-fixed, two kinds** | 502 | **55** | **0** | **0** | **45** | **3.06** |

- **Dry maps stay dry, sea maps get their sea.** All 824 maps meant dry have at most 0.08 % (strict-fixed:
  all 274). Of 680 meant to have a sea 679 have 36 to 45 %, 42 % in the middle; one has none.
- **The cost without the sea is higher than with one target: +0.31 ± 0.04** (one standard error), in
  strict-fixed +0.46 ± 0.07. Before the repair it was lower (below). It comes from the maps with a sea, most of it on
  two levels: +1.47 ± 0.08, on one +0.27 ± 0.06. A dry map costs 0.21 ± 0.04 less.
  - Over the two-level maps `levels` goes from 14.4 to 18.2 and `no_zone` from 7.1 to 9.5. The likely cause,
    not measured: with 45 % sea level 0 has about half the underground's land, and the zones that may not
    go below stay above.
  - Two cures in the search's estimate, tried on the same 1 504 cases and not kept. Level 0's land counted
    as the repair will leave it: `levels` 15.7, the cost 0.06 ± 0.02 lower (two levels 0.11 ± 0.05), three
    maps without their sea for one. The sea held to a third of its target before the repair: 0.05 ± 0.03
    higher. How much of the rest a search could win back is not known.
- **T3a's rule that zones keep at least half their land** never binds at these targets: a sea of 45 % leaves
  them 55 % of the level, and half of what they have is at most 50 %. No conflict.
- **Islands and no water: the same bytes** as 82dade45f, `sod:default`, S to XL, one and two levels, 1 to 3
  seeds, both profiles: 72 maps, none differs. The original's generator with normal water: 36 maps, none.

- "One target" is this branch without `least_factor`, with a presets file of `chance = 10000, normal =
  2000`: six of its maps made again by 82dade45f's CLI have the same cost to the last digit.

### Measured before the repair (f0ee0017f's engine)

"Today" is the build before this task with the one target of 20 %.

| profile, generator | maps | under 1 % | 1 to 15 % | 15 to 30 % | over 30 % | cost without the sea |
|---|---:|---:|---:|---:|---:|---:|
| faithful, original | 1 504 | 54 | 5 | 4 | 38 | 13.5 |
| faithful, today | 1 504 | 19 | 4 | 77 | 0 | 5.55 |
| **faithful, two kinds** | 1 504 | **55** | **3** | **10** | **32** | **5.14** |
| strict-fixed, today | 502 | 0 | 2 | 97 | 0 | 5.48 |
| **strict-fixed, two kinds** | 502 | **54** | **3** | **8** | **35** | **5.56** |

- Faithful, map by map: −0.41 ± 0.04 (one standard error); one level −0.53, two levels −0.29. Of 824 maps
  meant dry all are under 1 % (at most 0.8 %); of 680 meant to have a sea one has none.
- Strict-fixed: +0.08 ± 0.07, no difference that the sample shows. On one level alone +0.16 ± 0.08. 273 of
  274 maps meant dry are, the other has 5.7 %; none meant to have a sea is without.
- Commands: `cargo run --release -p h3-pack-rmg --example objective -- --players 2 --seeds 8 --water
  normal --rows`, in strict-fixed with `--every 3 --only objective --profile base:strict-fixed`. "Today"
  is a build of the lab's sea options at f0ee0017f's rule with a presets file of `chance = 10000, normal =
  2000`; eight of its maps made again by f0ee0017f's CLI have the same cost to the last digit.
- The same comparison of bytes against f0ee0017f's CLI: 108 maps, none differs.
- **The price: next to none.** `benches/rmg/budget.sh --waters normal`, millions of instructions a map (S and
  M 10 maps, L and XL 2), the whole run and its search, one and two levels:

  | | S | M | L | XL |
  |---|---:|---:|---:|---:|
  | today, whole run | 483, 767 | 1 930, 2 516 | 4 545, 8 167 | 10 601, 13 264 |
  | two kinds, whole run | 493, 761 | 1 895, 2 485 | 4 352, 8 519 | 10 973, 14 261 |
  | today, search | 216, 354 | 706, 841 | 960, 3 297 | 4 425, 5 142 |
  | two kinds, search | 215, 352 | 710, 838 | 955, 3 286 | 4 477, 5 172 |

  The search costs the same; steps 7 to 15 follow the land, more on a dry map, less with a sea.

### The two weak spots, and what was tried

Tried in the engine, since both hang on step 2's whole cells; 188 cases a trial.

- **A quarter of the maps meant to have a sea got none** (29 of 115). r is the radius of a zone's share of
  the map over its base size, one number a map.
  - 17 of them had r under 2/3: at no factor up to 1 does a zone's own added point stand far enough off
    (RMG-ZON-010 with RMG-QUIRK-14), so no sea is possible.
  - The others stood at a factor too small for a sea, where the error is 100 % whichever way the factor
    moves. **`Problem::least_factor`** now ends the search's range where the first zone's size passes
    `bare_size`; that left 18 without, all with r under 2/3.
  - Between 2/3 and 4/5 a sea comes out, but small: 1 to 15 % rose to 13 of 188 maps. **The room rule**
    (`has_room`): only a map with r of at least 4/5 can be meant to have a sea. A quarter of the maps have
    less (25.5 %); 40 % + 60 % · 25.5 % = 55 % are then dry, the original's 54 %.
- **`bare`'s bound in strict-fixed: it does not hold,** as suspected. There a zone's own point is compared
  with twice its scaled size, two sizes ≥ 0.8 · 2 sizes, which is always so.
  - Leaving it to the search: 81 to 85 % of the maps meant dry had 1 to 15 % sea.
  - **Level 0's sizes at factor 4** (`MOST_FACTOR`): every added point is off the map or too near to
    another zone. 102 of 104 dry. Factor 2.5 was no cheaper, a searched factor of 1 to 4 no better.
  - Such maps cost no less than with today's sea (+0.17 ± 0.11): greater sizes jag the borders more.
- **`bare`'s bound in faithful was one too great for some bases.** Step 2 cuts a point's place to whole
  cells, which moves one towards 0 out by up to a cell: at base 8, size 5 the zone keeps its own diagonal
  point. 29 of 100 random layouts had a water zone by floor((2 · base − 1) / 3), none by `bare_size`, which
  takes one off there.

### Agent decisions (change freely)

- The room rule asks the settings, the template and the map's size alone, so both profiles draw the same
  kind for a seed, though strict-fixed has room everywhere.
- A chance of 10 000 draws nothing and asks for no room: every map is meant to have the sea, as before. It
  gives today's *rule* back, not its bytes: `least_factor` holds for it too (the one target of 20 % then
  costs 6.8 for 7.0 in faithful).
- `--sea n` without a chance is a sure sea, also over a preset with a chance: who names a target wants it.
  Without a preset the targets are the original's means, 20 and 50 %, and sure.
- A target of 0 may be asked for with islands too. The dry sizes are normal water's alone: with islands the
  factor is searched towards no sea, and step 3 gives every zone its shallows whatever the layout.

### Traps

- `Problem::size` asks for the zone's level. A new caller that passes the wrong one makes a dry map wet.
- After `best_of_tries` use the `Objectives` it hands on, not the settings': those do not know the kind.
- T3b's search starts anew by its own moves: whatever it does with the factor must ask `scales()` and
  `least_factor()`.

### Open

- **The cost without the sea on two levels with a sea** (above). T3b's search is the place for it; measure
  the shares and the cost again once it is merged.
- **Every sea is alike now:** the repair brings each to 36 to 45 %, where the original's run from 1 to 74 %,
  the middle half of them 34 to 53 %. A target drawn from a range would vary them.
- One map of 680 meant to have a sea still has none.

### For the user

**The room rule narrows "a chance of 60 %".** 60 % holds for maps with room for a sea; over all, 45 % of the
two-player maps get one.

- *(a, built)* As it is: 55 % dry and 45 % with a sea, the original's 54 and 46 (5 of these under 15 % sea).
- *(b)* The chance for every map that can have a sea at all (r from 2/3 on, 84 % of them): about half dry,
  half with a sea; the repair would make those small seas whole. Not measured with the repair in.
- *(c)* A higher chance beside the room rule, say 70 %: 48 % dry, 52 % with a sea.

Recommendation: (a). It gives what the user saw and chose in `look`'s trial (30 of 55 maps dry).
