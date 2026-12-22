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
- **The original's generator is not gated** and none of its maps moved; `RMG_GENERATOR_VERSION` and
  `RMG_OBJECTIVE_VERSION` are still 2.
- **Attempt 0 is the map as it was:** 288 cases (four sizes, one and two levels, three waters, two, four
  and six players, four seeds, the default preset at full work), built before and after: 280 equal
  digests, 8 equal refusals.

### The custom generator beside the original

Pairs of maps of the same case, seed and template, the default preset before the look's gate; per cent of
the worst, 0 fair, ± the standard error of the difference. Two draws of new seeds, each its own run
(`examples/fair.rs --draw 21` and `22`, `--seeds 2 --players 2` and `--seeds 3`); they agree within the
error everywhere, so both are taken together.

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

- **By chance it is rare and the second attempt always mended it.** The original's 12 and ours 3 are single
  maps of ten templates.
- **By design it is one template:** AB's 2SM2i(2) with three players (S and M) seats the third on a
  position no zone has (RMG-QUIRK-24, the faithful profile alone). No attempt can mend it: all four are
  made and the run ends in `NoStart`. With four players the template is refused by both generators. The
  fixed profile never draws it for more than two (question 2).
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
