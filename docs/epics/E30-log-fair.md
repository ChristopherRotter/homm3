# E30 — log: the balance in the generator

## T4c — the balance in the generator, a failed map made again (2026-12-22, increment 4)

- **Built, the attempts** (RMG-AIM-029, `crates/h3-rmg/src/attempts.rs`): a finished objective map is
  judged by gates in a row; one that they refuse is made again, a whole run, up to `Objectives.attempts`
  times (the preset's, at most 8). Template, water and kind of sea stay; everything else comes from a
  stream of the seed and the attempt's number. The first map that every gate passes is taken; if none
  does, the one least above its limits, the earlier of equals. A map without a start for a player, or
  one that a step refused, is never kept: with nothing else left the run ends in `NoStart` or that error.
- **Built, the gates:** the start's (every player has a main town), the balance's (a bound per measure,
  all off by default), the look's (T4d). A gate is a function that adds to the report; the last two add
  up in what is "least above".
- **Built, the settings:** `Fairness` with its `Pace` in `Objectives` and in the presets
  (`[preset.balance]`, the days two enemies should be apart per size), every number in a range that
  `Objectives::check` holds; `h3 rmg generate` takes `--attempts`, `--judge name=n,…` and the measures'
  names in `--weight` and `--bound`.
- **Built, the report** (`GeneratedMap.finished`): the attempts and why each other one was thrown away,
  the scores and the total, each start's shares. The CLI prints it for a player; the provenance has the
  options that make the map again. `--measure balance` measures an original's map too.
- **The original's generator is not gated** and none of its maps moved: `RMG_GENERATOR_VERSION` stays 2.
  `RMG_OBJECTIVE_VERSION` is 3 with increment 4: made again, rougher borders and other seas, the same inputs
  give other objective maps than increment 3's 2 (ADR-0032 point 8).
- **Attempt 0 is the map as it was:** 288 cases (four sizes, one and two levels, three waters, two, four
  and six players, four seeds, the default preset at full work), built before and after: 280 equal
  digests, 8 equal refusals.

### The custom generator beside the original

Pairs of maps of the same case, seed and template, the default preset before the look's gate; per cent of
the worst, 0 fair, ± the standard error of the difference. Two draws of new seeds, each its own run
(`examples/fair.rs --draw 21` and `22`, `--seeds 2 --players 2` and `--seeds 3`). Their differences between
the generators agree within the error (two players +0.1 and −0.1, all counts −0.3 and −0.4), so both are
taken together.

| | pairs | original | custom | difference | treasure | mines | towns | basics | rush | close | shut |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **two players** | 2361 | 22.5 | 22.5 | 0.0 ± 0.3 | 34.9 / 35.2 | 41.0 / 42.0 | 38.8 / 38.3 | 13.7 / 14.4 | 15.0 / 15.3 | 26.8 / 22.5 | 3.1 / 3.1 |
| no water | 749 | 21.9 | 22.0 | 0.0 ± 0.6 | 35.5 / 35.6 | 39.2 / 40.1 | 37.9 / 37.3 | 13.9 / 14.3 | 10.5 / 10.7 | 23.1 / 20.2 | 4.5 / 4.9 |
| normal water | 748 | 21.9 | 21.6 | −0.3 ± 0.6 | 33.4 / 33.9 | 39.5 / 39.3 | 37.1 / 36.3 | 13.3 / 13.3 | 12.2 / 11.8 | 28.8 / 26.7 | 4.1 / 4.0 |
| islands | 864 | 23.7 | 23.8 | +0.2 ± 0.5 | 35.5 / 36.0 | 43.9 / 45.9 | 40.9 / 40.9 | 14.0 / 15.4 | 21.2 / 22.4 | 28.2 / 21.0 | 0.9 / 0.8 |
| S | 558 | 19.9 | 20.2 | +0.4 ± 0.6 | 30.0 / 29.5 | 31.6 / 32.8 | 32.6 / 33.1 | 10.5 / 10.8 | 14.0 / 15.3 | 45.7 / 44.8 | 1.3 / 1.6 |
| M | 827 | 21.6 | 21.1 | −0.5 ± 0.5 | 32.1 / 31.6 | 40.9 / 40.6 | 38.0 / 36.5 | 13.6 / 14.7 | 14.7 / 14.6 | 28.8 / 23.7 | 1.6 / 1.6 |
| L | 542 | 24.3 | 24.1 | −0.2 ± 0.8 | 38.1 / 39.2 | 45.5 / 47.0 | 42.3 / 41.5 | 15.5 / 15.6 | 15.8 / 15.7 | 17.9 / 11.7 | 4.6 / 4.1 |
| XL | 434 | 25.6 | 26.3 | +0.8 ± 0.8 | 42.2 / 44.3 | 47.8 / 50.2 | 43.8 / 44.3 | 16.2 / 16.9 | 15.7 / 16.3 | 9.6 / 5.3 | 6.5 / 6.9 |
| **all counts** | 3800 | 28.1 | 27.8 | −0.4 ± 0.2 | 43.7 / 43.0 | 47.9 / 47.8 | 41.4 / 40.8 | 19.4 / 19.9 | 28.6 / 29.0 | 35.2 / 30.0 | 2.3 / 2.6 |
| no water | 1223 | 27.8 | 27.6 | −0.3 ± 0.4 | 43.7 / 43.5 | 45.9 / 45.9 | 40.7 / 39.6 | 20.7 / 20.5 | 26.1 / 26.5 | 32.2 / 27.5 | 3.8 / 4.5 |
| normal water | 1228 | 27.7 | 27.4 | −0.3 ± 0.4 | 42.8 / 42.6 | 46.4 / 45.6 | 40.3 / 40.1 | 17.8 / 17.9 | 28.4 / 28.3 | 38.5 / 35.6 | 2.7 / 3.0 |
| islands | 1349 | 28.8 | 28.3 | −0.5 ± 0.4 | 44.5 / 42.8 | 51.1 / 51.5 | 42.9 / 42.5 | 19.8 / 21.2 | 31.0 / 32.0 | 35.0 / 27.3 | 0.6 / 0.6 |
| 2 players | 1949 | 22.6 | 22.4 | −0.2 ± 0.4 | 35.2 / 35.0 | 41.6 / 42.1 | 37.9 / 37.0 | 13.8 / 14.4 | 15.5 / 16.0 | 26.5 / 22.0 | 2.9 / 3.0 |
| 3 | 923 | 33.0 | 32.7 | −0.3 ± 0.4 | 50.3 / 49.2 | 54.7 / 54.7 | 50.8 / 50.2 | 21.1 / 23.1 | 37.9 / 38.0 | 40.2 / 34.2 | 1.9 / 2.4 |
| 4 | 842 | 34.4 | 33.6 | −0.8 ± 0.4 | 53.9 / 52.5 | 53.9 / 52.5 | 40.0 / 40.1 | 27.7 / 26.5 | 45.4 / 46.1 | 48.2 / 42.1 | 1.5 / 1.8 |

- **The custom maps are as fair as the original's, not fairer.** The total differs by less than a point,
  so by the brief's rule nothing is gained. The one measure that moves is `close`, 4 to 5 points better:
  the layout holds the starts farther apart. It has the least weight.
- **Where the gap is:** treasure, mines and towns, at 35 to 50 %, which are the objects' (increments 5
  and 6), and with every further player more.

### A player without a start

| | pairs | original: a player without | custom: at the first attempt | made again and kept | an error after all |
|---|---:|---:|---:|---:|---:|
| two players | 2368 | 3 (0.1 %) | 0 | 0 | 0 |
| all counts | 3870 | 40 (1.0 %) | 31 (0.8 %) | 3 | 28 |
| all counts, without 2SM2i(2) | 3786 | 12 (0.3 %) | 3 (0.1 %) | 3 | 0 |

- **By chance it is rare and the second attempt always mended it.** The original's 12 and our 3 are single
  maps, at most two of one template.
- **By design it is one template,** AB's 2SM2i(2) with three players (S and M): it is the template's, not
  ours. Its third and fourth start zones have no Ownership, so the third player gets a position no zone has
  (RMG-QUIRK-24, the faithful profile alone), and the original leaves that player without a town as well. No
  attempt can mend it. The generator now knows it as soon as the template is drawn (`unseated` in
  `attempts.rs`) and ends in `NoStart` before the first attempt; the table's runs still made all four. With
  four players both generators refuse the template (RMG-QUIRK-4). The fixed profiles never draw it for more
  than two (question 3).
- Six of the original's 6 238 maps ended in the rivers' known `Outside` (`E30-log-borders.md`); no custom
  map ended in a step's error.

### What a measure costs

`h3 rmg bench` under callgrind (`generation` alone; the balance's part by its inclusive cost), as
`E30-log-fill.md`: the mean of the three waters, two players, million instructions.

| | custom: the run | the balance | of it | of the original's run now | of its run before the fill | eight players: the balance | of the run |
|---|---:|---:|---:|---:|---:|---:|---:|
| S, one level | 344 | **3.6** | 1.0 % | 3.4 % | 1.4 % | 10.5 | 2.9 % |
| S, two levels | 579 | **6.4** | 1.1 % | 2.9 % | 1.6 % | 21.3 | 3.5 % |
| M, one level | 1 256 | **14.5** | 1.2 % | 2.3 % | 0.8 % | 45.1 | 3.5 % |
| M, two levels | 1 754 | **21.7** | 1.2 % | 2.5 % | 1.4 % | 77.0 | 4.3 % |
| L, one level | 2 647 | **32.7** | 1.2 % | 1.9 % | 1.0 % | 92.7 | 3.2 % |
| L, two levels | 6 463 | **58.0** | 0.9 % | 1.5 % | 1.0 % | 210.7 | 3.6 % |
| XL, one level | 8 825 | **56.1** | 0.6 % | 2.1 % | 1.0 % | 161.1 | 2.3 % |
| XL, two levels | 11 036 | **94.6** | 0.9 % | 1.3 % | 0.9 % | 378.6 | 3.6 % |

- **It is the floods:** one for each start, nine tenths of the cost and more. On islands a map costs up to
  twice as much, as heroes sail.
- **An attempt thrown away costs a whole run.** The start's gate asks before the balance is measured.
- The bench's `rmg/objective-*` rows rise by the measure, so their baselines are due with the fill's.

### Both gates, and what bounds on the balance would add

The start's gate and the look's, which are on by default: T4d's tables (`E30-log-guise.md`, "The numbers"):
8.4 % of the maps are made again, 1.13 to 1.15 runs on average. The balance's bounds are off, so this
table says what turning them on would do. `examples/gates.rs` makes all four attempts of a case and puts
any gates before them afterwards: two players, `--every 2`, draws 31 and 32, the second stopped shortly
before its end (581 cases); three and four players, `--every 3`, draw 33, stopped by the clock (250 cases
without 2SM2i(2)). The share of
cases whose first map within the limits is attempt 1 to 4, or none; the runs made; the total of the map kept.

| gates | players | 1 | 2 | 3 | 4 | none | runs | the total |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| start | 2 | 100.0 % | 0 | 0 | 0 | 0 | 1.00 | 22.2 |
| | 3, 4 | 100.0 % | 0 | 0 | 0 | 0 | 1.00 | 32.3 |
| **start, look** (the default) | 2 | 92.3 % | 4.1 % | 1.7 % | 0.7 % | 1.2 % | 1.13 | 22.3 |
| | 3, 4 | 91.6 % | 5.2 % | 1.6 % | 0.4 % | 1.2 % | 1.13 | 32.0 |
| start, look, `shut` 0 | 2 | 89.8 % | 4.6 % | 2.2 % | 1.0 % | 2.2 % | 1.19 | 21.7 |
| | 3, 4 | 88.0 % | 8.0 % | 2.0 % | 0.8 % | 1.2 % | 1.18 | 31.6 |
| start, look, one in twenty | 2 | 80.0 % | 10.7 % | 3.4 % | 2.1 % | 3.8 % | 1.35 | 20.0 |
| | 3, 4 | 70.4 % | 16.8 % | 6.8 % | 2.8 % | 3.2 % | 1.48 | 29.8 |
| start, one in twenty | 2 | 86.7 % | 8.6 % | 2.1 % | 0.9 % | 1.7 % | 1.20 | 19.9 |
| | 3, 4 | 75.2 % | 15.6 % | 4.8 % | 2.0 % | 2.4 % | 1.38 | 29.9 |
| start, look, every bound 0 | 2 | 0 | 0 | 0 | 0 | 100 % | 4.00 | 12.9 |
| | 3, 4 | 0 | 0 | 0 | 0 | 100 % | 4.00 | 24.6 |

- "One in twenty" is the look's rule for the balance: per measure what one in twenty of the original's maps
  is beyond (all counts, the pairs above): treasure 84, mines 88, towns 77, basics 59, rush 76, close 83 %,
  shut 0. The seven refuse 13 % of the two-player maps and 25 % of the others.
- **The two gates are nearly independent:** the balance's refuses 13 %, the look's 8 %, both together 20 % of
  the two-player maps. Together they leave 3.8 % without a map within all limits, which then keep the least bad.
- **Bounds of 0 make the attempts a choice of the best of four** (the least sum of the seven, unweighted): 22.2
  to 12.9 with two players, 32.3 to 24.6 with three and four, at four times the price. It is what increments
  5 and 6 have to beat per instruction.
- The draws agree: with all gates 79.7 and 80.4 % pass at once, the totals are 19.7 and 20.3.

### `close`: is a week right on S?

`close` counts how much nearer than `apart` days two enemies are. The pairs above, by the days between the
nearest two: the score `apart` would give.

| | nearest enemies, median days | at 7 | at 5 | at 4 | at 3 |
|---|---|---:|---:|---:|---:|
| S, two players, original / custom | 3.3 / 3.4 | 44 / 43 | 33 / 31 | 26 / 23 | 17 / 14 |
| M | 5.3 / 6.1 | 28 / 23 | 16 / 13 | 10 / 8 | 5 / 4 |
| L | 6.8 / over 7 | 18 / 12 | 9 / 5 | 5 / 2 | 2 / 1 |
| XL | over 7 / over 7 | 10 / 5 | 4 / 2 | 1 / 1 | 0 / 0 |
| S, three and more | 1.5 / 1.8 | 68 / 67 | 58 / 56 | 51 / 48 | 41 / 37 |
| M | 2.8 / 3.2 | 51 / 47 | 38 / 33 | 29 / 25 | 18 / 15 |
| L | 4.3 / 5.0 | 37 / 30 | 23 / 18 | 16 / 11 | 8 / 6 |
| XL | 5.3 / 6.3 | 28 / 20 | 16 / 10 | 10 / 6 | 6 / 2 |

By a week 80 % of the two-player S maps are too near, which is what S is. Four days on S score as a week
does on M. The value stays a week everywhere; the format takes one per size.

### Traps met

- **A copy of the sources built into the same target directory** makes cargo take the other tree's build for
  its own: the paths in the fingerprints are relative and the files older. The "new" binary was the old one.
  Give the copy its own target directory.
- **A binary kept from before a merge reads the packs of after it:** the new key `look` was an unknown one,
  every run was refused, and a script that only looks for the first seed that works says "none". Keep the
  packs with the binary.
- A made table's maps have no look to compare with: a test on one needs `look: None`.

### Agent decisions (change freely)

- `attempts = 4`: the start's gate never needed more than two, and T4d's table bears four out. At most 8.
- The excess of a map is the plain sum of what it is above each limit, balance and look alike, no weights:
  both are in ten-thousandths, but a point of the one is not worth a point of the other.
- The balance is measured on every custom map, bounds or not, as the report shows it. 1 % of the run.
- A run without a preset has one attempt, no look and the default judge.
- `apart`, armies, prices and horizon are capped where a flood or a sum could go wrong, not where they stop
  making sense.
- The numbers above were made before increment 3 was merged into `e30/inc4` and, but for the table of
  gates, before the look's gate. Neither the pairs nor the prices were repeated for it.

### Questions for the user (the increment's checkpoint; answered: all three as recommended, below)

1. **`close` on S.** (a) A week on every size: S maps stay "too near" in four of five cases, which moves the
   total by about one point. (b) Four days on S, a week elsewhere: S is judged as M is. *Recommended: (b);*
   it is one number in the preset, and no map changes while no bound is set.
2. **Should a map be made again on which two sides can never meet** (`shut` above 0: 2.4 % of the two-player
   maps, 4 % with three and four)? (a) No: it is in the report. (b) A bound of 0 on `shut` in the default
   preset: 1.19 runs a map in place of 1.13. (c) All seven measures, "one in twenty": 1.35 runs, the total
   from 22.3 to 20.0. *Recommended: (b);* such a map has no winner, much as one without a start. (c)
   buys with whole runs what increments 5 and 6 should do cheaper.
3. **2SM2i(2) with three players in the faithful profile.** (a) The error at once, as built. With a random
   template it comes often: one of the 12 to 18 templates that fit three players on S, of the 18 to 29 on M; and
   as often with four players, where the template is refused already. (b) The custom generator never draws a
   template that cannot seat everybody (RMG-QUIRK-24 fixed for it alone): no such error, but three and four
   players on S and M then get other templates for the same seeds. *Recommended: (b),* with increment 5,
   whose maps move anyway.

## T4c, second part — the three answers built (2026-12-22, E30 decision 22)

- **`close` asks for four days on S,** a week elsewhere: `apart` in `sod:default`, and `Fairness::of(size)`
  for whoever judges without a preset (`--measure balance`, a run without `--preset`, the example `fair`).
- **`shut` has the bound 0** in `sod:default`; no other measure has one. A map on which a side meets nobody
  is made again. If no attempt passes, the least bad is kept and its report names it, as before.
- **A template that cannot seat every player is not drawn** by the custom generator (`generate`): the kept
  templates are asked for their positions first (`positions`, `unseated`), then one is drawn. It is one draw
  whether or not some were left out. Both kinds are out: a position no zone has (RMG-QUIRK-24, 2SM2i(2)
  with three) and too few positions (RMG-QUIRK-4, the same with four). None left is `NoTemplate`. One asked
  for by name ends as before in `NoStart` or `Positions`, before any map is made. The original draws as it did.

**Which custom maps change** against `5defc7f39`: 288 cases (four sizes, one and two levels, three waters, 2,
3, 4 and 8 players, three seeds; `--work 20000`), each made by the old binary with the old packs, by the new
one with the old packs (the template's draw alone) and with the new ones.

| | cases | another template | another attempt, for `shut` | the same map |
|---|---:|---:|---:|---:|
| 2 players | 72 | 0 | 2 | 70 |
| 3 and 4, S and M | 72 | 63 | 5 | 7 |
| 3 and 4, L and XL | 72 | 12 | 7 | 53 |
| 8 | 72 | 0 | 11 | 61 |

- **The template's draw** changes the maps of three and four players where 2SM2i(2) fits: S, M, and one level
  of islands on L and XL. The list is one shorter, so the same number names another template. Eight of
  these cases were an error before and are maps now; no case is an error any more.
- **`shut`** changes the maps that were shut and nothing else (three of them have another template too). One
  more was made four times and kept its first map.
- **The four days** change no map: `close` has a weight and no bound, and the attempts look at bounds alone.
- No layout, no step and none of the original's maps moved.

**The attempts with these defaults** (start, look, `shut` 0), a small fresh sample, draw 41 (`examples/gates.rs
--draw 41 --players 2 --every 3`, 3 and 4 with `--every 4`, 5 to 8 with `--every 6`; read with `--bounds
10000,10000,10000,10000,10000,10000,0`); in brackets without the bound on `shut`:

| | cases | made again | none of four passes | runs a map | shut at first | shut and kept |
|---|---:|---:|---:|---:|---:|---:|
| 2 players | 198 | 12.1 % (8.6) | 3.0 % (2.0) | 1.19 (1.13) | 8 | 1 |
| 3 to 8 | 308 | 14.0 % (10.1) | 3.9 % (2.6) | 1.27 (1.19) | 13 | 4 |
| S, all counts | 98 | 20.4 % (18.4) | 10.2 % (10.2) | 1.48 (1.46) | 2 | 0 |
| M | 173 | 5.2 % (5.2) | 0.6 % (0.6) | 1.08 (1.08) | 1 | 0 |
| L | 130 | 11.5 % (4.6) | 0.8 % (0) | 1.15 (1.05) | 10 | 1 |
| XL | 105 | 21.9 % (14.3) | 5.7 % (1.0) | 1.40 (1.21) | 8 | 4 |

- **Three in four of the shut maps are mended:** 21 at first, 5 kept, all five on L and XL and of
  three templates: Meeting in Muzgob (2), 8XM8 (2), 8XM12 (1). Each was shut on all four attempts, by the
  same number of players: that is the template with these players, not luck, and more attempts would not help.
- No player was without a start in any of the 506 cases, and no template refused.

### Agent decisions of this part (change freely)

- The survey stays by a week on every size and says so; only its section 3 has what four days change on S.
- With four players a template asked for by name keeps its own error, `Positions`: it says more than `NoStart`.

## T4c, third part — what the independent review found (2026-12-22)

- **A player needs a town of its own** (RMG-AIM-029). "Dragons" (AB) gives its sixth position a start zone
  with neutral towns alone; the header names one of them that player's main town, and the start gate took it.
  The gate now asks whose the main town is. A start zone seats its player only if the first town it asks for
  is the player's (`asks_for_own_town`: the kinds in RMG-TWN-001's order, the least counts, then the
  densities); a template without such a zone for everybody is not drawn, and asked for by name it is `NoStart`
  before anything is made.
- **All templates by that rule:** the packs' 53 templates are kept for 753 pairs of (template, players and
  computers) in all; 9 cannot seat everybody. Dragons for six (1 + 5 and 2 + 4 of players + computers), new;
  2SM2i(2) for three and four (seven pairs), out since decision 22. In `strict-fixed` 2SM2i(2) is not kept for
  more than two anyway (RMG-QUIRK-24 fixed): 2 of 746. No other start zone with a position is
  without a town of its player's. `the_templates_that_cannot_seat_every_player` holds the list.
- **One cap on a whole run** (ADR-0008). `Objectives::run_work(cells)` counts a run in site pairs: the attempts
  times the work and, a cell of the map, 1 000 pairs for each try's steps 2 to 6 and 1 000 for what comes after
  them. `check` knows the map's cells and refuses more than `MAX_WORK`, now 4 000 000 000, as
  `SettingsError::Work`. The most tries at the most attempts were a minute and more on XL with two levels and are
  refused there; on XL with one level they are not. `sod:default` asks for a seventh of the cap at most, four
  attempts of six times an original's run each for half of it.
- **Two Border Guards on one cell** ask for both their tents (RMG-AIM-020; `strict-fixed` alone, 1 of some 490
  maps). The travels kept the colour of the Guard placed last. The search's travels (`TravelFrame`, `Crossing`)
  read the same doors.

**Where the prices come from** (`benches/rmg/budget.sh --maps 1 --each`: callgrind, one map a water, S to XL, one
and two levels, two players). A pair is about 90 to 125 instructions. A try's steps 2 to 6 are 20 000 to 68 000
instructions a cell, on islands 24 000 to 100 000 and 196 000 on one map; steps 7 to 15 with the gates 48 000 to
101 000. By the clock on XL with two levels, islands, eight players, two seeds: a pair 10 ns, a try 0.28 to
0.36 s (680 to 860 pairs a cell), the rest of an attempt 0.33 s (780). So the cap is about 40 s of CPU.

**Which custom maps change** against `585da1019` (`--work 20000 --preset sod:default`; four sizes, one and two
levels, three waters, 2 to 8 players, all of them players or one with computers, and 2 + 4; a seed per count):

| | cases | another map | the same map |
|---|---:|---:|---:|
| six players, 1 + 5 or 2 + 4, where Dragons fits (M with two levels but for islands, L but for one level of islands, XL) | 52 | 52 | 0 |
| the other custom maps | 668 | 0 | 668 |
| the original generator's maps, 3 and 6 players | 240 | 0 | 240 |

- One reason for all 52: the list the template is drawn from is one shorter, so the same number names another
  template (a list whose number still names the same would leave the map alone). Dragons itself was drawn in 12
  of them. Half the cases are `faithful`, half `strict-fixed`.
- The cap and the Border Guards change no map here: no preset comes near the cap, and the travels count only
  through the bound on `shut` with these settings.
- One custom case is an error before and after: Dragons for 1 + 4 on M with two levels, seed 905, no place for a
  start's town on any of four attempts at this small work. The preset's own work makes the map.

### Agent decisions of this part (change freely)

- The cap is on what a run can cost at most, all its attempts made. Most runs make one.
- `unseated` is public: a setup screen can ask it which templates to offer for a number of players.
- A start zone whose first town would be neutral is out even if it asks for the player's later: the header would
  name the neutral one. No template of the packs has such a zone.

## T4c, fourth part — shut in twice running ends the run (2026-12-23)

- **Built** (RMG-AIM-029): two maps running refused for the same share of starts shut in end the run; the least bad is
  kept, and the report says why it stopped early. Found while increment 6's price was counted: templates that shut
  a player in by their nature (above, "Three in four of the shut maps are mended") cost four runs for nothing.
- **What it saves and loses:** 812 cases of two to eight players with all four attempts made and judged. Seven
  had the same share on their first two maps; one of these would have passed on its third or fourth.
- **The price of increment 4 as it goes out,** `faithful`, no redraws, times the original's old cost (decision 20's limit
  is 2). An estimate: the attempts counted on each of `budget.sh`'s 222 maps, times the counted price of one
  attempt (`E30-log-close3.md`).

  | | S, 1 | S, 2 | M, 1 | M, 2 | L, 1 | L, 2 | XL, 1 | XL, 2 |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|
  | before | 2.4 | 1.4 | 1.1 | 1.1 | 1.2 | 2.2 | 2.3 | 1.9 |
  | with it | 2.4 | 1.4 | 1.1 | 1.1 | 1.2 | 2.0 | 1.8 | 1.8 |

  S on one level stays above the limit: there it is the look that refuses, on small templates of many zones.
