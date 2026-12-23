# E30 — log: two kinds of maps with normal water (T3c)

## T3c — a sea or none (2026-12-22, increment 3)

Decision 15 (RMG-Q6): with normal water a map has a sea by a chance of 60 %, then 45 % of level 0, else it
is dry; islands keep 50 %. The lab's trial of it is `--tune kinds=0.6,bare=1` (T2a's record, question 2).

- **Built:**
  - **The settings** (T3c's; by size since "The seas by map size" below). `Objectives` and `Preset` have `sea_chance` beside `sea` (normal water, islands),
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
  the middle half of them 34 to 53 %. A target drawn from a range would vary them
  (built and switched on since: "The seas by map size").
- One map of 680 meant to have a sea still has none (traced since: "Meant to have a sea, without one" below).

### For the user

**The room rule narrows "a chance of 60 %".** 60 % holds for maps with room for a sea; over all, 45 % of the
two-player maps get one.

- *(a, built)* As it is: 55 % dry and 45 % with a sea, the original's 54 and 46 (5 of these under 15 % sea).
- *(b)* The chance for every map that can have a sea at all (r from 2/3 on, 84 % of them): about half dry,
  half with a sea; the repair would make those small seas whole. Not measured with the repair in.
- *(c)* A higher chance beside the room rule, say 70 %: 48 % dry, 52 % with a sea.

Recommendation: (a). It gives what the user saw and chose in `look`'s trial (30 of 55 maps dry).

## The seas by map size (2026-12-22, increment 4)

T4d's limit on finished maps found small maps with normal water odd: a third have a sea, always about
43 %, where nine of ten of the original's are dry. This is the choice prepared, with decision 15 as the
default; the user took (c) (decision 23), "Switched on" below.

- **Built:** the preset's `[preset.sea]` gives the chance by map size and levels and the target by size, the
  least and the greatest (`Preset::sea_chance`, `sea`, `islands`; new `Objectives::sea_least`). A map meant
  to have a sea draws its own target evenly between them, one more draw of the layout's stream before the
  first attempt; with both the same nothing is drawn. The CLI: `--sea [chance:][least-]n|normal,islands`. A
  least one above the greatest is refused in a preset; in `Objectives` it counts as the target itself.
- **The same maps as before** with today's values: the .h3m files of b1c96c6c2 and of this version are byte for
  byte the same, 132 runs of `sod:default` (every size, one and two levels, three waters, two profiles, one of
  them refused by both alike) and 16 of the original's.
- **The example `seas`** measures the original's maps or a presets file's by size: dry, the seas' sizes, the
  look's limit, the cost without the sea, the balance; `--draw k` for fresh cases, `--attempts` as a run has.

### The original's maps with normal water

2 896 maps, all player counts, after step 6 (`--example objective -- --seeds 14 --water normal --rows
--only original`). "Room" is T3c's rule; the chance is the share with a sea over the share with room.

| size, levels | maps | under 1 % | 1 to 15 % | 15 to 30 % | over 30 % | a sea's tenth, median, nine tenths | room | chance |
|---|---:|---:|---:|---:|---:|---|---:|---:|
| S, 1 | 290 | 91 | 9 | 1 | 0 | 3, 8, 14 | 26 | 36 |
| S, 2 | 388 | 87 | 5 | 3 | 4 | 5, 27, 45 | 78 | 16 |
| M, 1 | 486 | 48 | 4 | 5 | 42 | 21, 40, 53 | 86 | 60 |
| M, 2 | 556 | 38 | 2 | 5 | 56 | 30, 44, 59 | 87 | 71 |
| L, 1 | 392 | 40 | 4 | 5 | 51 | 26, 44, 56 | 71 | 84 |
| L, 2 | 294 | 46 | 4 | 2 | 49 | 30, 49, 64 | 86 | 63 |
| XL, 1 | 294 | 44 | 3 | 1 | 52 | 31, 45, 60 | 76 | 74 |
| XL, 2 | 196 | 40 | 2 | 0 | 58 | 37, 54, 68 | 93 | 64 |

**Small maps are a kind of their own:** nine of ten are dry. On one level their seas are small, 17 % at the
most of 290 maps; on two the few seas are of every size, 30 of 49 over 15 %. From M on the sizes are alike:
four to five of ten dry, a sea 21 to 68 %.

### Three rules

- **(a)** Today's: 60 %, 45 %.
- **(b)** The original's chances by size (the last column), 45 %.
- **(c)** These chances and a range by size: M 25 to 57 %, L 27 to 59, XL 33 to 65, and on S 3 to 15 %; **(c')**
  is (c) with 5 to 30 % on S.

(c') came first. I took 3 to 15 % after seeing its first maps (draw 3), so S was run again on fresh cases
(draw 5) with every rule, and the table has both draws together.

All player counts (`--example seas -- --draw 3`, S also `--draw 5`; S `--seeds 7`, M `--seeds 7 --every 2`, L
and XL one seed), the first attempt. "After four": S again on other cases (`--draw 4 --attempts 4`), the maps
that no attempt brought under the limit.

| | | over the look's limit | of the dry | of those with a sea | after four | dry | a sea's tenth, median, nine tenths | cost without the sea | balance |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|
| S, 670 maps | original | 5 % | 4 % | 16 % | | 89 % | 4, 10, 35 | 13.2 | 22.8 |
| | (a) | 22 % | 8 % | 51 % | 9 % | 67 % | 41, 43, 44 | 3.6 | 22.3 |
| | (b) | 13 % | 8 % | 61 % | 4 % | 89 % | 41, 43, 44 | 3.0 | 22.4 |
| | (c') | 9 % | 8 % | 22 % | 1 % | 89 % | 8, 20, 27 | 2.8 | 22.3 |
| | **(c)** | 7 % | 8 % | 4 % | 1 % | 89 % | 4, 10, 13 | 2.8 | 22.3 |
| M, 259 maps | original | 3 % | 2 % | 3 % | | 44 % | 28, 44, 59 | 14.0 | 26.5 |
| | (a) | 5 % | 2 % | 8 % | | 49 % | 40, 42, 44 | 2.8 | 25.1 |
| | (b) | 5 % | 2 % | 7 % | | 44 % | 40, 42, 44 | 2.9 | 25.3 |
| | (c) | 5 % | 2 % | 8 % | | 44 % | 27, 38, 50 | 2.9 | 25.4 |
| L and XL, 84 maps | original | 8 % | 8 % | 9 % | | 45 % | 28, 48, 62 | 16.1 | 28.5 |
| | (a) | 10 % | 8 % | 11 % | | 45 % | 39, 41, 43 | 2.9 | 27.1 |
| | (c) | 7 % | 6 % | 8 % | | 39 % | 27, 44, 53 | 3.1 | 25.3 |

(b) was not run on L and XL. M's, L's and XL's rows are one draw each.

- **On S the rule matters**, in both draws alike (over the limit (a) 22 and 22 %, (b) 15 and 12, (c') 10 and
  8, (c) 8 and 7). On one level 41 of (a)'s 42 maps with a sea are over it, and all 14 of draw 4 are after four
  attempts, for the kind of sea is kept.
- **(c) and (c') are hardly apart:** 48 and 61 of 670 at the first attempt, 3 of 335 each after four. (c) has
  the seas of the original's small maps on one level, (c') is nearer to those on two, which (c) makes too
  small. One range for each level as well gives both (built since, "Switched on"); 47 of 384 such maps have
  a sea.
- **From M on a range only varies the seas.** The differences of the look, the cost and the balance there are
  within what samples of this size leave open.
- The greatest seas come out smaller than drawn: nine tenths 50 % for 54 drawn on M, 55 for 62 on XL.
- The dry small maps are over the limit twice as often as the original's (8 % for 4), 13 % on one level:
  no matter of the sea, and what is left on S under (c). Not looked into.

### Meant to have a sea, without one

The review found 2 of 1 145 maps meant to have a sea with none, both S on two levels, template 0 ("Small
Ring", eight equal starts and no other zone). **The cause:** a start stands underground only with an
underground town (RMG-ZON-004), and the room rule counts both levels for every zone. The one looked at (8
players, seed 90) has seven of its eight starts on level 0, where they get 70 % of their sizes, not the 92 %
the rule reckons with; so has the one more that seeds 101 to 140 gave. The other of the two was
not looked at. The towns were set by hand to see it, 24 seeds each, every map meant to have a sea, one
attempt:

| starts bound to level 0 | their sizes there | 45 % sea: refused, a player without a start | made without a sea | 3 to 15 % sea: refused | made without a sea |
|---:|---:|---:|---:|---:|---:|
| 8 | 65 % | 19 | 4 of 5 | 0 | 0 |
| 7 | 70 % | 10 | 0 | 0 | 0 |
| 6 | 75 % | 4 | 0 | 0 | 0 |

- **(c) does not make these maps dry, but its small seas fit on them:** none of 72 was refused or without a
  sea. Under (a) and (b) the fault stays. More attempts hide the refusals, for each draws its towns
  anew: with random towns 4 of the 40 seeds were refused after one attempt, none after four.
- **The room rule stays as it is.** It cannot ask for the towns: the kind is drawn once for the map, the
  towns by each attempt after it. Tried and taken out: counting every start as bound to level 0. It also dries
  the maps whose towns leave room, 53 of 686 small ones and 6 of 263 medium ones under (a). There it brings the
  small maps over the look's limit from 22 to 18 %; under (c) it changes nothing (7 %).
- If (a) or (b) stays, the exact cure is an attempt that turns dry when its own towns leave no room. Not built.

### Switched on (decision 23, 2026-12-22)

`sod:default` has (c)'s chances and ranges, and small maps on two levels a range of their own.

- **A range by level:** `[preset.sea.normal]` gives each size two, on one level and on two (`Preset::sea`); on
  M, L and XL both are (c)'s. **Small maps on two levels draw 5 to 45 %** where (c) had 3 to 15, the original's
  middle eight of ten. Set before it was measured, then run once on the table's cases (draws 3 and 5), 384
  maps on two levels; "after four" on draw 4:

  | S, two levels | over the look's limit | of those with a sea | after four | a sea's tenth, median, nine tenths | cost without the sea |
  |---|---:|---:|---:|---|---:|
  | original | 4 % | 14 % | | 5, 19, 38 | 13.5 |
  | 3 to 15 % | 4 % | 4 % | 0 | 4, 10, 14 | 3.4 |
  | **5 to 45 %** | 5 % | 15 % | 0 | 9, 28, 41 | 3.6 |

- **It brings a part of the fault back** ("Meant to have a sea, without one"): with all eight starts bound to
  level 0 and every map meant to have a sea, 1 of 24 is refused and 7 are made without one, after four
  attempts; with seven or six bound none. The default means 16 % of such maps to have a sea, and random towns
  bind all eight on about 4 %.
- **Tests:** five hold other values than before. The default's own and the CLI's printed line follow the
  preset. Two of the sea at 45 % set it themselves, since the default draws one. The attempts' test asked for
  two kinds of sea over its seeds; it asks now for dry maps and seas of several sizes.

**What has to hold,** on fresh cases, normal water, all player counts (`--example seas -- --draw 6`; S `--seeds
3`, M `2`, L and XL `1`), the same cases in each row:

| | maps | over the look's limit | dry | a sea's tenth, median, nine tenths | cost without the sea |
|---|---:|---:|---:|---|---:|
| original | 378 | 8 % | 61 % | 18, 42, 60 | 13.9 |
| 60 %, 45 % (before) | 375 | 12 % | 58 % | 40, 42, 44 | 3.0 |
| **now, the first attempt** | 375 | 9 % | 61 % | 26, 40, 52 | 2.8 |
| **now, up to four** (what a player gets) | 375 | 3 maps | 61 % | 26, 40, 51 | 2.7 |

- **The cost is under increment 3's 3.1.** All of the gain is on S, −0.82 ± 0.14 (paired, one standard error);
  M has +0.09 ± 0.11, L and XL +0.05 ± 0.10.
- **The look gets better on S alone:** 29 to 10 of 143 over the limit at the first attempt. From M on it is 24
  of 232 for 17 before and the original's 18 of 233: not told apart by so few.

**The price,** normal water, seeds from 1: `sod:default`'s whole run, all its attempts, by the original's before
step 13 got cheaper (decision 20). That was counted for the very same maps with a build of ea39c23fa, as
`budget.sh` counts; millions of instructions a map, the ratio of the sums:

| size, levels | maps | original, old | now | ratio | worst map |
|---|---:|---:|---:|---:|---:|
| S, 1 | 32 | 273 | 499 | 1.83 | 5.31 |
| S, 2 | 8 | 457 | 515 | 1.13 | 1.52 |
| M, 1 | 6 | 1 294 | 1 774 | 1.37 | 3.56 |
| M, 2 | 6 | 1 496 | 1 685 | 1.13 | 2.28 |
| L, 1 | 4 | 3 639 | 3 845 | 1.06 | 1.79 |
| L, 2 | 16 | 4 382 | 6 988 | 1.59 | 7.50 |
| XL, 1 | 3 | 5 482 | 7 983 | 1.46 | 1.83 |
| XL, 2 | 3 | 7 065 | 10 110 | 1.43 | 2.29 |

- **Every size is within twice.** S with one level is the nearest, by the attempts: 10 of its 32 maps were
  made two to four times. Before the switch it was 1.93 on the same maps.
- L with two levels stood at 2.06 on its first four maps, one of them made three times; hence twelve more.
  M, L with one level and XL are few maps and leave more open.
- `rmg/objective-xl`'s baseline moves with the preset; not set here.

### The seas by the rules (decision 25, 2026-12-23)

Decision 23's chances are the original's by `base:faithful`. By `base:strict-fixed` it leaves no map with
normal water dry (`E30-log-guise.md`), so custom maps there were unlike it on every attempt. Now they follow
it.

- **What decides is one flag,** `quirk.rmg.partition_units` (RMG-QUIRK-14), read from the ruleset, never the
  profile's name: `Preset::objectives` takes the ruleset's `Quirks`. By rules with only one of the look's two
  flags on, the sea goes by this one alone (such rules have no look's table, so they need `look: None`).
- **The form:** `[preset.sea.normal.partition_units_on]` and `..._off`, a line a size: `small = { chance =
  [...], share = [...] }`, on one level and on two; both tables are required. In code `Preset::seas`, two
  `NormalSeas` (`Seas` since decision 26). The values off are the look's (`FIXED_SEAS` of
  `examples/look/guise.rs`, gone from there with `--seas fixed`): every map has a sea, of the original's
  middle eight of ten.
- **The work by the same flag,** `[preset.work.partition_units_on]` and `..._off`: with more sea the original
  is done sooner, and our maps took over twice as long (below). `faithful`'s work could not go down with it.
- **The provenance** prints the values resolved, as before: `--sea 2100-4100,5000` for a small map of one
  level by `strict-fixed` (`2100-4100,5500-7400` since decision 26).
- **`faithful`'s maps are the same bytes,** as are their reports: 128 maps of every size, level and water (16
  of them the original's), written by the builds before (763538176) and after. By `strict-fixed` the
  original's are too (16); custom ones without water or with islands are where the work stayed.
- **Tests:** `the_default_preset_is_the_labs` (both sets),
  `the_seas_with_normal_water_go_by_partition_units_alone` (both profiles, each with either flag of the look
  turned; twelve maps by `strict-fixed`, all with a sea of the range),
  `a_preset_is_resolved_for_the_maps_size`, `the_synthetic_presets_are_as_written`,
  `malformed_presets_are_refused` (a set missing, a range the wrong way round, a chance and a share over a
  whole), the CLI's printed line by both profiles.

**Measured,** `strict-fixed`, normal water, all player counts, the preset as it is now, fresh cases
(`--example seas -- --profile base:strict-fixed --draw 12`; S `--seeds 3`, M `2`, L and XL `1`), the same
cases in each row:

| | maps | refused | over the look's limit | dry | a sea's tenth, median, nine tenths | cost without the sea |
|---|---:|---:|---:|---:|---|---:|
| original | 381 | 0 | 5.8 % | 0 | 27, 43, 63 | 11.7 |
| `faithful`'s seas and work (before) | 381 | 0 | 64 % | 63 % | 27, 39, 51 | 2.9 |
| **now, the first attempt** | 380 | 1 | 3.9 % | 0 | 30, 40, 54 | 3.8 |
| **now, up to four** (what a player gets) | 381 | 0 | 2 maps | 0 | 30, 40, 54 | 3.8 |

- Two players alone (248 cases): 64 to 4 % at the first attempt, one map after four. Draws 7, 10 and 11, 1 143
  more cases while the work was tuned: 4.9 % at the first attempt (the original's 5.2), 4 maps after four.
- **The cost goes up by 0.9 ± 0.1 points** (paired): by 0.2 ± 0.1 on one level, by 1.6 ± 0.2 on two, where a
  sea leaves level 0 little ground for its zones. It stays a third of the original's.
- S on one level is over the limit most at the first attempt (6 of 63), never after four.

**The price,** by decision 20's rule: a whole run, all attempts, at most twice the original's before step 13
got cheaper, the ratio of the sums over a size's maps without water, with normal water and with islands
(`benches/rmg/budget.sh`'s sample; S and L on two levels with more seeds). The tool's fixed numbers are
`faithful`'s, so the original was counted anew by `strict-fixed` with a build of ea39c23fa. Millions of
instructions a map:

| size, levels | maps | original, old | at `faithful`'s work | now | ratio now | normal water alone | work, million pairs |
|---|---:|---:|---:|---:|---:|---:|---:|
| S, 1 | 132 | 226 | 2.31 | 421 | 1.87 | 1.91 | 1.7 → **1.2** |
| S, 2 | 83 | 297 | 2.09 | 559 | 1.88 | 1.90 | 3.0 → **2.5** |
| M, 1 | 27 | 1 044 | 1.47 | 1 538 | 1.47 | 2.15 | 6.25 |
| M, 2 | 27 | 1 249 | 1.56 | 1 948 | 1.56 | 1.76 | 7.95 |
| L, 1 | 20 | 2 749 | 1.35 | 3 714 | 1.35 | 1.60 | 13.25 |
| L, 2 | 26 | 3 412 | 2.19 | 6 162 | 1.81 | 2.14 | 35 → **24** |
| XL, 1 | 17 | 5 433 | 2.34 | 10 325 | 1.90 | 2.74 | 52 → **38** |
| XL, 2 | 18 | 6 202 | 2.35 | 11 844 | 1.91 | 1.96 | 59.5 → **38** |

- **Put together from parts,** as T2e's: the search's price a pair and the rest's an attempt from the counted
  maps, the attempts from 30 to 60 maps a size and water. Six to seven maps a water are too few for the
  attempts: one made four times moves L and XL by some tenths.
- **Five sizes missed the limit and got less work;** with normal water alone M on one level, L on two and XL
  on one are still above two, without water every size is under 1.5. The rule is the mean over the three;
  holding it for normal water alone would leave XL on one level about half of what it has now.
- **What the smaller work costs:** S on one level −0.11 ± 0.10 (at 1.3 million pairs), S on two +0.14 ± 0.17
  (2.5 for 2.7), L on two +0.32 ± 0.20 (at 20), XL +0.00 ± 0.14 and +0.21 ± 0.27 (at 38 and 40), paired,
  normal water.
- `faithful`'s own price is not counted here again. Small maps of many players take two to four attempts by
  its rules too (five seeds looked at), so it is worth a look with every water and count of players.

**Open:**

- **"Dragons" on L with one level refuses maps** (*answered: (b), below*): of 30 seeds with two players and
  normal water 10 end without a start for a player at the first attempt, 3 after four; by `faithful` none do.
  With the target set to 29, 35, 45, 50 and 58 % the first attempt fails for 0, 1, 5, 12 and 23 of 30. In the
  1 524 cases of the draws above it is the only one refused after four attempts (once).
- **Islands stay at 50 %** (decision 13). *Answered: they follow the original's range, below.*
- **`rmg/objective-xl`** is `faithful`'s and does not move.

### No more sea than the starts leave room for (2026-12-23, for increment 6)

A sea's target is held to what the players' starts leave room for: at it the smallest zone one of them starts
in has **84 cells** (`most_sea` in `sea.rs`, RMG-AIM-012). The zones share out what the sea leaves by the
squares of their base sizes (RMG-ZON-015), so the most is 1 − 84 × squares ÷ (cells × the start's square).
Nothing more is drawn, and a target under it stays: every map changed below had a greater one.

- **Why it fails:** beside a wide sea a small start becomes a shore two or three cells thin round it, with no
  place for a town. "Dragons" on L, one level, a first attempt without a start, of 100 seeds a target: 9, 15,
  18, 21, 35 and 43 at 38, 41, 44, 46, 48 and 50 %. "2SM4d" on S, one level: 0 at 35 %, 7 at 41 %.
- **Which maps it touches:** of the 53 templates on every size that takes them, with every count of players and
  computers, three, all by `strict-fixed`. By `faithful` none: a template with such small starts has
  no room for a sea there. No other template's starts get under 84 cells.

  | template | size, levels | the preset's range | the most now | targets held |
  |---|---|---:|---:|---:|
  | Dragons | L, 1 | 29 to 58 % | 47.9 % | 35 % |
  | Dragons | M, 2 | 32 to 64 % | 41.4 % | 71 % |
  | 2SM4d | S, 1 | 21 to 41 % | 35.2 % | 29 % |
  | Gauntlet, one player and computers | M, 2 | 32 to 64 % | 60.9 % | 10 % |

- **Before and after,** two players, up to four attempts (`h3 rmg generate --template n`), the same seeds:

  | | seeds | refused | attempts a map | over the look's limit | mean look | cost without the sea |
  |---|---:|---|---|---|---|---|
  | Dragons L, 1: seeds 1 to 30 | 30 | 3 → **0** | 2.00 → 1.90 | 3 → 1 | 342 → 313 | 6.0 → 5.9 |
  | Dragons L, 1: seeds 31 to 80 | 50 | 1 → **1** | 1.84 → 1.57 | 1 → 0 | 268 → 240 | 6.5 → 6.0 |
  | Dragons M, 2 | 30 | 1 → **0** | 1.55 → 1.50 | 0 → 0 | 265 → 149 | 11.3 → 9.0 |
  | 2SM4d S, 1 | 40 | 0 → 0 | 1.10 → 1.00 | 0 → 0 | 329 → 275 | 2.2 → 2.0 |
  | Gauntlet M, 2, one player, two computers | 40 | 0 → 0 | 1.27 → 1.38 | 1 → 1 | 284 → 261 | 7.5 → 7.4 |

  Measured before T4d gave the look a scale by size, which moves the look's columns and the attempts a little.
  At the first attempt alone 10 → 7 of Dragons' seeds 1 to 30 are refused. So it is rarer, not gone: 4 → 1 of
  80 after four attempts.
- **84, not 80 or 88:** with 80 seed 23 stayed refused (1 of 30; 10 at the first attempt); from 85 on "4SM0d"
  and "5SB0a" on S would be held too; "4SM0d" fails for none of 30 at the most it is asked for.
- **`faithful`'s maps are the same bytes,** as are their reports: the 128 of the check above, and 48 by
  `strict-fixed` (the original's, without water, with islands); 40 more by `strict-fixed` with normal water,
  whose draws met neither template. Counted before the version below.
- **`RMG_OBJECTIVE_VERSION` 4** (ADR-0032 point 8): by `strict-fixed` the same inputs can give another map.
- **Tests:** `a_sea_leaves_the_starts_their_land`.

### How much sea islands should get (decision 26, 2026-12-23)

*Answered: (c), the range (the user, 2026-12-23). What was built stands at the end.* Until then every map with
islands was meant to have 50 % sea (decision 13), whatever its size and rules. The original's
islands differ by both, level 0's share of water, 686 maps by each profile (`--water islands --original`, draws
7, 13 and 14, all player counts); one of them is dry:

| | S, 1 | S, 2 | M, 1 | M, 2 | L, 1 | L, 2 | XL, 1 | XL, 2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `faithful`, mean | 36 | 33 | 49 | 52 | 58 | 50 | 57 | 55 |
| middle eight of ten | 29 to 41 | 20 to 56 | 21 to 71 | 18 to 74 | 24 to 76 | 15 to 73 | 24 to 74 | 22 to 76 |
| `strict-fixed`, mean | 63 | 69 | 67 | 68 | 65 | 64 | 63 | 66 |
| middle eight of ten | 55 to 74 | 60 to 79 | 54 to 78 | 55 to 80 | 55 to 79 | 52 to 77 | 52 to 76 | 55 to 78 |

**Three ways,** the chance of a sea always 100 %:

- *(a)* 50 % everywhere, as now.
- *(b)* The original's mean by size, levels and `partition_units`, the first and the third line.
- *(c)* Its middle eight of ten, the second and the fourth line, drawn evenly for each map: the form of
  decisions 23 and 25.

**Measured** with the look's scale by size (T4d), up to four attempts, the same cases for each way (draws 13
and 14, on S 13 to 18): `--example seas -- --water islands --as-normal --attempts 4 --presets FILE`, FILE the
default preset with these lines in the place of normal water's; without `--as-normal` and FILE it is (a). (The
option was for this trial and is gone: the format has the lines now.) Each
cell: per cent refused by the look at the first attempt (the original's: over the limit), the layout's cost
without the sea, the attempts a map.

| rules, size, levels | maps | original | (a) 50 % | (b) the mean | (c) the range |
|---|---:|---|---|---|---|
| `faithful`, S, 1 | 126 | 8, 13.9 | 20, 5.2, 1.30 | 6, 5.6, 1.09 | 10, 5.8, 1.13 |
| `faithful`, S, 2 | 126 | 12, 12.7 | 8, 6.6, 1.13 | 7, 5.5, 1.10 | 7, 6.1, 1.09 |
| `faithful`, M, 1 | 56 | 2, 11.7 | 0, 3.3, 1.00 | 2, 3.1, 1.02 | 2, 3.4, 1.05 |
| `faithful`, M, 2 | 70 | 6, 12.3 | 0, 4.8, 1.00 | 0, 5.3, 1.00 | 0, 5.4, 1.00 |
| `faithful`, L, 1 | 70 | 4, 10.6 | 3, 2.6, 1.03 | 3, 2.8, 1.03 | 3, 2.8, 1.07 |
| `faithful`, L, 2 | 56 | 11, 14.9 | 0, 5.4, 1.00 | 0, 5.4, 1.00 | 2, 5.2, 1.05 |
| `faithful`, XL, 1 | 80 | 8, 10.7 | 1, 3.0, 1.04 | 1, 2.9, 1.04 | 2, 3.0, 1.04 |
| `faithful`, XL, 2 | 42 | 5, 16.4 | 2, 5.0, 1.07 | 0, 5.4, 1.07 | 0, 5.8, 1.07 |
| `faithful`, all | 458 | 6, 12.5 | 3, 4.2, 1.07 | 3, 4.3, 1.04 | 3, 4.4, 1.05 |
| `strict-fixed`, S, 1 | 126 | 2, 11.1 | 24, 5.7, 1.32 | 13, 6.0, 1.17 | 12, 6.9, 1.23 |
| `strict-fixed`, S, 2 | 126 | 2, 15.0 | 30, 7.0, 1.49 | 3, 9.2, 1.04 | 2, 9.8, 1.03 |
| `strict-fixed`, M, 1 | 56 | 12, 9.3 | 2, 2.7, 1.02 | 2, 3.0, 1.04 | 2, 3.1, 1.04 |
| `strict-fixed`, M, 2 | 70 | 6, 11.9 | 6, 4.7, 1.06 | 4, 6.8, 1.06 | 3, 6.7, 1.06 |
| `strict-fixed`, L, 1 | 70 | 9, 8.6 | 1, 2.4, 1.01 | 1, 2.8, 1.04 | 6, 2.8, 1.10 |
| `strict-fixed`, L, 2 | 56 | 5, 14.6 | 2, 5.3, 1.02 | 4, 6.0, 1.04 | 2, 6.5, 1.05 |
| `strict-fixed`, XL, 1 | 80 | 4, 8.9 | 12, 2.8, 1.19 | 4, 3.1, 1.04 | 4, 2.9, 1.09 |
| `strict-fixed`, XL, 2 | 42 | 5, 14.9 | 14, 5.0, 1.40 | 2, 6.3, 1.05 | 7, 6.2, 1.10 |
| `strict-fixed`, all | 458 | 6, 11.5 | 8, 4.2, 1.14 | 4, 5.0, 1.05 | 5, 5.4, 1.10 |

| all sizes, draws 13 and 14, 458 maps | `faithful` (a) | (b) | (c) | `strict-fixed` (a) | (b) | (c) |
|---|---:|---:|---:|---:|---:|---:|
| sea made: tenth, median, nine tenths | 40, 46, 50 | 32, 48, 54 | 25, 42, 62 | 42, 47, 51 | 55, 59, 65 | 52, 61, 70 |
| still over the look's limit after four | 1 | 0 | 0 | 6 | 0 | 4 |
| no map after four | 0 | 0 | 0 | 0 | 0 | 0 |
| first attempt without a start or with starts shut in | 4 | 5 | 11 | 3 | 3 | 15 |
| starts too close (`close`; the original 23 and 29) | 16.8 | 16.7 | 16.4 | 16.6 | 19.7 | 18.9 |
| cost against (a), paired | | +0.1 ± 0.1 | +0.1 ± 0.1 | | +0.9 ± 0.1 | +1.3 ± 0.2 |

- **S is what 50 % is wrong for:** by `faithful` it is too much there on one level, by `strict-fixed` too little
  on both. On larger maps the look hardly sees the amount, but a player does: by `strict-fixed` our islands have
  half as much land again as the original's (53 % for 35).
- **The price goes down where it is near its limit.** A try costs the same at either sea: 0 to 3 % apart in the
  sums on S (22 seeds, both rules) and on XL with one level (3), callgrind, one attempt. So the price goes by the
  attempts. With (c) islands on S take 4 to 31 % fewer, on XL by `strict-fixed` 8 and 21 %, elsewhere up to 9 %
  more, on L with one level by `strict-fixed`. That is at most some 3 % over the three waters, and no size it
  happens on has less than 5 % of room: none passes twice the old cost.
- **(c) needs the starts' land too,** as normal water has it now: by `strict-fixed` the four maps of S on one level
  still over the limit are on "2SM4d", "4SM0d" and "5SB0a" at 64 to 71 %, where a start has some 40 to 50 cells.
  How many an island's start needs is not measured; it is less than 84, as an island is round.

**Recommended: (c),** with the starts' land. It is the form chosen for normal water twice, and the only one of the
three whose islands are as unlike each other as the original's. By `strict-fixed` the look refuses 5 % of the
first attempts for 8, on S 7 for 27; by `faithful` on S 8 for 14. **What gets worse,** by `strict-fixed`: the
layouts cost 1.3 points more, most on S with two levels (7.0 to 9.8; the original 15.0), as less land is left for
the zones; enemies start a little closer; more first attempts end without a start or with starts shut in (15 for 3
of 458). By `faithful` that last one alone (11 for 4). (b) costs less and wins the same on the look, but its maps
of a size all have about the same sea.

**Built** (for increment 6), (c)'s lines as they are:

- **The form is normal water's:** `[preset.sea.islands.partition_units_on]` and `..._off` in
  `packs/*/rmg-presets.toml`, both required, in place of `islands = 5000`; in code `Preset::islands` beside
  `Preset::seas`, two `Seas` each (once `NormalSeas`). `Objectives::sea_chance` and `sea_least` are pairs now, as
  `sea` is: normal water's, islands'.
- **The draw is normal water's too** (`meant` in `sea.rs`): a chance, then a target evenly from the least to the
  greatest. Two differences: islands are not asked whether they have room for a sea, and one meant dry gets no
  smaller zones. The default's chance is 100 % everywhere, so neither happens with it.
- **The CLI:** `--sea [chance:][least-]n`, one for both waters or two with a comma between. One of its own for each
  is new: a chance and a least target before a single value now hold with islands too.
- **The starts' land with islands: 48 cells** (`START_LAND`; normal water keeps 84). Maps with a start without a town
  at the first attempt, `strict-fixed`, S with one level, two players, 200 seeds a template, the target set so that
  the smallest start gets N cells:

  | N | 2SM4d | 4SM0d | 5SB0a | 4SM0f | all 800 |
  |---:|---:|---:|---:|---:|---:|
  | 42 | 26 | 43 | 42 | 31 | 18 % |
  | 45 | 9 | 20 | 24 | 21 | 9 % |
  | **48** | 1 | 6 | 9 | 6 | 2.8 % |
  | 50 | 0 | 7 | 9 | 5 | 2.6 % |

  From 48 on nothing is gained. It holds templates by `strict-fixed` on S with one level alone: 2SM4d to at most
  63.0 % (58 % of its targets), 4SM0d and 5SB0a to 66.7 % (39 %), 3SB0b, 4SM0f, 4SM0g and Small Ring to 70.4 %
  (19 %).
- **`RMG_OBJECTIVE_VERSION` stays 4:** increment 6 goes out as one.
- **Without water and with normal water the maps are the same bytes,** as are their reports but for the options'
  line: 128 by the default preset (every size and level, both rules, four seeds each). With islands so are 16 of
  the original's and 16 with `--sea 2000,5000`, the old target.

**Measured** as (a) to (c) above, the same cases:

| islands, up to four attempts | maps | look at the first attempt | cost without the sea | attempts | refused after four | first attempt: no start, shut in |
|---|---:|---:|---:|---:|---:|---:|
| `faithful`, S, 50 % | 252 | 14 % | 5.9 | 1.21 | 0 | 0, 1 |
| `faithful`, S, **built** | 252 | 9 % | 5.9 | 1.12 | 0 | 0, 1 |
| `faithful`, all sizes, 50 % | 458 | 3 % | 4.2 | 1.07 | 0 | 0, 4 |
| `faithful`, all sizes, **built** | 458 | 3 % | 4.5 | 1.05 | 0 | 0, 6 |
| `strict-fixed`, S, 50 % | 252 | 27 % | 6.4 | 1.40 | 0 | 0, 1 |
| `strict-fixed`, S, **built** | 252 | 8 % | 7.6 | 1.12 | 0 | 0, 2 |
| `strict-fixed`, all sizes, 50 % | 458 | 8 % | 4.2 | 1.14 | 0 | 0, 3 |
| `strict-fixed`, all sizes, **built** | 458 | 2 % | 5.1 | 1.05 | 0 | 0, 8 |

- S is draws 13 to 18, all sizes 13 and 14. The cost against 50 %, paired, all sizes: +0.2 ± 0.1 and +1.0 ± 0.1.
  The draws are not the trial's, so its (c) differs by chance as well as by the starts' land.
- **The starts are mended:** no first attempt ends without one (the trial: 4 of 458 by `strict-fixed`).
  Still over the look's limit after four: by `strict-fixed` 2 of 458 (50 %: 6; the trial: 4), by `faithful` 0
  (1; 0). Both are 2SM4d's, at 10.0 and 10.2 % for a limit of 10. On 8, 24 and 16 more maps of 2SM4d, 4SM0d and
  5SB0a 1, 0 and 0 are over; with 50 % the same. So 2SM4d's rest is not the starts'.
- **The price,** `strict-fixed`, times the original's old cost, callgrind, whole runs, seeds from 1 (7 a water on L,
  6 on XL):

  | one level | none | normal | islands | the three | the three, by the wide samples' attempts |
  |---|---:|---:|---:|---:|---:|
  | L | 0.99 | 1.59 | 2.01 | **1.38** | 1.21 |
  | XL | 1.39 | 3.54 | 1.80 | **2.06** | 1.78 |

  The last column puts each water's attempts over 21 to 80 maps in the place of these few seeds'. XL's 2.06 is normal
  water's, which this does not move: one of its six seeds takes four attempts, 1.67 a map for 1.14 over 21 maps.
  Islands on XL take 1.06 attempts for 1.19 with 50 %, on L 1.04 for 1.01: about -0.07 and +0.01 on the three.
- **Open, not from here:** L, one level, normal water, `strict-fixed`, seed 1 with the CLI's default players has no
  map after four attempts ("no start for 1 of the players"), before this change as after it. It is left out of L's
  row.
- **Tests:** `a_map_with_water_draws_its_kind`, `a_sea_is_drawn_from_its_range`,
  `a_sea_leaves_the_starts_their_land`, `the_seas_go_by_partition_units_alone`.

### For the user

*Answered: (c), decision 23.* How much sea should small maps get?

- *(a)* As today, one rule for every size: a third of the small maps get a sea of 43 %, a tenth of all
  small maps stay over the look's limit.
- *(b)* The original's chance for each size, a sea always 45 %: a tenth of the small maps get a sea, 4 %
  stay over.
- *(c)* The original's chance and a range of seas for each map size: a tenth of the small maps get a small sea,
  1 % stay over; larger maps' seas differ, 27 to 53 % for the middle eight of ten.

Recommendation: (c). It moves the maps of every size. The lines as they were proposed:

```toml
chance = { small = [3600, 1600], medium = [6000, 7100], large = [8400, 6300], extra_large = [7400, 6400] }
normal = { small = [300, 1500], medium = [2500, 5700], large = [2700, 5900], extra_large = [3300, 6500] }
```
