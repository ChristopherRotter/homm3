# E30 — log: the fairest map of a layout

## T6a, T6b, T6d — whole and cheap tries on a finished layout (2026-12-23, increment 6)

- **Built, the redraws** (T6b, RMG-AIM-030, `crates/h3-rmg/src/redraws.rs`): an attempt goes through steps
  4 to 15 again from the kept state after step 3, `Objectives.redraws` times, each from a stream of its own.
  All are made and the fairest is kept. The order they are compared by: how far the gates' refusals are from
  none, a map not to be kept last; then the layout's excess over its bounds, since step 6 makes the
  connections anew; then the balance's total. Between equals the earlier one wins.
- **Built, the recounts** (T6a, RMG-AIM-031, same file): on that map each guard's count is drawn again with a
  chance of one in six, as the original draws it for the value the guard was made for, `Objectives.recounts`
  times, each time from the fairest counts so far. Creature and place stay, so the look does too.
- **Another redraw comes before another attempt:** all of an attempt's redraws are made before its map is
  judged, and while no map of the layout passes the gates up to two more follow (`RESCUES`), one at a time.
  Counted on 247 cases of two to eight players with ten redraws and one attempt: 20 layouts had their first map
  refused (12 by the look, 8 by `shut`); the next one passed in 10, the third in 4 of the other 10, the fourth in
  3 of 6, later ones in 1 of 9. A redraw costs two fifths of an attempt. A new attempt passes in 44 of 69 such
  cases (`examples/gates.rs`), so two and then a new layout. With no redraws asked for there are none of these: a
  custom map without tries is the one it was.
- **What a redraw can mend:** a refused look nearly always. On 21 refused small maps of one level ten redraws
  brought 20 under the limit, whatever statistic was the farthest (obstacles, roads, open squares, the picture
  repeated): steps 7 to 15 make it, not the layout. So the look's verdict cannot be foretold after step 6.
- **The report is the kept map's:** the layout's report is measured again after the redraw's step 6. The report
  of the finished map says what every redraw got, which was kept, how many recounts were, and the balance
  before and after; the CLI prints a line each (`redraws:`, `recounts:`), the provenance has `--redraws` and
  `--recounts`.
- **Built, the presets:** both numbers by map size and levels and by the ruleset's flag `partition_units`, as the
  work (decision 25). `sod:fair` is a `[[variant]]` of `sod:default`:
  its own redraws and recounts, all else the default's, so the days between two starts, the bound on `shut`,
  the seas and the layout's work can never differ between the two.
- **Built, the cap:** redraws and recounts are part of what a whole run may cost (`Objectives::run_work`), a
  redraw as 1 500 site pairs a cell, a recount as 16, the dearest measured ("The cap", below). `sod:fair` with
  all four attempts takes five sixths of the cap on the largest map, whatever the number of players; a test
  holds it within at every size, by either set of rules.
- **What the tries promise and what not:** they make each attempt's map fairer or leave it as it is. They do not make
  every run's map fairer than the same run's without them: an attempt that passes the gates thanks to a redraw ends the
  run, where without it a later attempt is kept, by chance fairer at times (16 of 434 in the review). A
  preset that bounds a layout's objective puts the bound before the balance (none does; a test pins the order).
- **A preset's list of a wrong length is an error** (`List` in `presets.rs`): serde takes the first two numbers of
  three for an array of two and says nothing. The lists of `rmg.toml` in `lib.rs` still have that.
- **Nothing of a refused redraw stays:** a redraw borrows the painted layout, makes a copy and draws from a
  stream of its own, so the compiler rules a leak out. A property test holds the rest: arbitrary redraws and
  recounts, the kept map's report measured afresh, every guard one the original gives a guard of its value.
- **The streams:** bits 40 to 47 of the layout stream's seed hold the redraw's number, 48 to 63 the
  recount's, so none depends on how many follow. The attempt's number stays in 32 to 39.
- **The original's maps and the custom ones without tries have not moved:** 498 maps (the original's generator
  in all three formats and `sod:default` with 0 and 0; every size, level and water, two and four players)
  were the same byte for byte as `e30/inc4`'s at b1c96c6c2; 6 cases ended in the same error in both. Again at
  the end, `sod:default` with 0 and 0 against `e30/seas` at 50d5e511d: 144 of 144, by both sets of rules, at the same work
  (L with two levels has less of it now).

### T6c — the recounts keep whole floods

The interface for a map under change (`TravelFrame`, `Crossing`; `E30-log-flood.md`) was built into the
recounts and compared: guards changed one by one, `refresh`, `undo` where the counts do not win. The same maps
and reports to the byte in 12 of 12 cases with 200 recounts. Its price, callgrind, millions of instructions
for 30 recounts, one map a line:

| starts | | S, 1 | S, 2 | M, 1 | M, 2 | L, 1 | L, 2 | XL, 1 | XL, 2 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| two | a whole flood each | 22 | 35 | 78 | 141 | 143 | 353 | 331 | 566 |
| | `Crossing` | 17 | 32 | 87 | 158 | 187 | 739 | 843 | 912 |
| eight | a whole flood each | 61 | | 235 | | 435 | | 739 | |
| | `Crossing` | 78 | | 158 | | 574 | | 1153 | |

A recount touches one guard in six all over the map, so most of it is flooded again anyway, and the refused
ones are undone. It wins on small maps with two starts and on the medium one with eight, where a recount is
cheap already, and loses up to one and a half times elsewhere. The recounts stay with a whole flood each: one way,
less code. A search that moves one thing at a time (increment 5) is what `Crossing` is for.

### The cap, and the seal's painter

The review found a map whose redraws cost three times what the cap reckons: XL, one level, islands, RoE's format, two
humans and six computers, template 36, seed 1 704 624 861: 9 803 million instructions a redraw, 4 730 site pairs a
cell for 1 500. Three quarters were one step: step 6 seals the coasts of zones that are not connected
(RMG-CON-012) with one painter, flushes it at each change of land, here 363 times, and each flush ends in a pass over
the whole level.

- **Built** (`painter.rs`): a painter's later passes look only at the cells that see one painted since the last
  pass, two steps away at most, and at those whose picture is none of their shape's (RMG-QUIRK-3). Any other cell has the
  shape it had and a picture of it, so the original neither draws there nor changes anything.
- **The same maps, the original's too:** a test paints patches at random with whole and with lacking picture sets, by one
  painter flushed and by painters made anew, and compares cells, draws and faults; the corpus against the phase oracle is
  unchanged; 646 of the original's maps (323 cases of every template, size, level, water and number of players,
  by `base:faithful` and `base:strict-fixed`) are the same with every step's draws, and 144 maps of three
  presets and generators byte for byte with their reports. `RMG_GENERATOR_VERSION` stays 2.
- **What it saves:** that redraw takes 2 181 million now. The original's `rmg/generate-xl` 7 824 to 7 687
  million (new baseline). With islands a custom map of a small size takes 1 to 3 % less, of the larger ones 10 to 20 %: room for more tries.
- **The price of a redraw stays at 1 500:** the dearest found takes 1 330 pairs a cell. Tried: every template a size
  keeps, with islands and without water, in two formats, by the time of three redraws (over 300 settings);
  then the two dozen dearest with 12 seeds more each; the top ones counted in instructions.
- **In seconds:** the review's run with 120 redraws, just under the cap, takes 53 s on the loaded machine of these
  measurements; the search alone at the same price would take 82 (21 ns a pair). So what the cap calls 40 seconds
  is up to twice that on such a machine, by the search, not by the redraws.
- **A first idea was dearer than what it mended:** the touched cells kept in an ordered set made the rock's painter, which
  paints thousands of cells between two flushes, a tenth of the whole run slower. A flag per cell does not.

### The price

**How it was counted.** The rule (decisions 6, 20 and 21): a whole run, all its attempts, by the original's cost before
step 13 got cheaper, the ratio of the sums over 15 maps a water on S, 9 on M, 7 on L and 6 on XL.
`benches/rmg/budget.sh` with callgrind stays the reference. On a loaded machine it takes most of a day, so
these tables were counted with DynamoRIO 11.3.0 (its release archive from GitHub, unpacked outside the repository;
its sample client `inscount`, on `h3 rmg bench --maps 1` with the script's seeds and options). It counts the whole
process, 599 million instructions of it the start; on 50 maps counted both ways the rest was callgrind's number less
0.7 % on one level and 2.3 % on two, and is corrected by that.

| | S | S, 2 | M | M, 2 | L | L, 2 | XL | XL, 2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **`base:faithful`:** redraws, recounts | 1, 40 | 1, 20 | 2, 50 | 1, 50 | 2, 50 | 0, 50 | 0, 40 | 0, 50 |
| `sod:default`, `budget.sh`'s maps | 1.94 | 1.91 | 1.84 | 1.92 | 2.10 | 2.09 | 1.83 | 1.95 |
| **`sod:default`, with all seeds' attempts** | **1.96** | **2.00** | **1.87** | **1.93** | **1.93** | **1.88** | **1.96** | **1.80** |
| `sod:fair`: redraws (100 recounts) | 10 | 8 | 14 | 8 | 12 | 6 | 10 | 8 |
| **`sod:fair`** | **5.96** | **5.66** | **5.80** | **5.89** | **5.41** | **4.90** | **5.36** | **5.48** |
| **`base:strict-fixed`:** redraws, recounts | 1, 0 | 0, 15 | 1, 40 | 0, 50 | 1, 50 | 0, 50 | 0, 40 | 0, 50 |
| `sod:default`, `budget.sh`'s maps | 1.99 | 1.92 | 1.88 | 1.89 | 2.40 | 2.16 | 2.20 | 1.72 |
| **`sod:default`, with all seeds' attempts** | **2.08** | **1.97** | **1.90** | **1.87** | **1.79** | **1.97** | **1.97** | **1.92** |
| `sod:fair`: redraws (100 recounts) | 7 | 5 | 9 | 5 | 7 | 4 | 6 | 5 |
| **`sod:fair`** | **5.43** | **5.79** | **5.14** | **5.27** | **5.80** | **5.49** | **5.96** | **5.08** |

- **"With all seeds' attempts":** few maps say little about how often a layout is thrown away, and one made four
  times moves a large size by three tenths. So the attempts were counted on 240, 120, 105 and 72 more seeds a size, and the
  second row is what a map passed at once costs, plus as many attempts more as a map takes over all seeds, each at what
  one cost on the counted maps. Measured are both parts; the sum is reckoned. `sod:fair` is counted on 6, 4, 3
  and 3 maps a water, as it is.
- **Increment 5's tenth:** M on one level has 0.13 left under two, M on two and L on one 0.07.
- **S on one level by `strict-fixed` does not get under two** with a redraw, and hardly without: a small map there is
  refused by its look so often (1.74 attempts without water) that what a redraw costs is won back in attempts. What each
  choice makes (189 maps of two players, the balance by the preset's armies and by four others):

  | redraws, recounts | `budget.sh`'s maps | all seeds' attempts | balance | other armies |
  |---|---:|---:|---:|---:|
  | 1, 10 | 2.07 | 2.15 | 14.2 | 15.7 |
  | **1, 0** (taken) | 1.99 | 2.08 | 16.9 | 16.9 |
  | 0, 50 | 2.08 | 2.24 | 13.8 | 16.5 |
  | 0, 20 | 1.78 | 2.03 | 15.3 | 17.3 |

- **Why not more redraws on the large sizes:** one costs 0.4 to 0.6 of the old cost there and a refused layout makes three maps more
  (its redraws and the two after them). L and XL on two levels and XL on one would stand at 2.3 to 2.7 with one. The
  thicket's proposal of two each for L and XL on two levels reckoned with three maps a size.
- **Compared at about the same price,** paired, by the preset's armies and by others: on S with two levels a redraw and
  10 recounts beat 50 recounts (0.9 ± 0.7 and 1.6 ± 0.7 points, 154 maps); on L with one level two redraws and 30 beat one
  and 50 (1.3 ± 0.5, 1.0 ± 0.4, 122 maps); on M the two are even (0.0 ± 0.3, 0.3 ± 0.3, 196 maps). From 50 recounts
  to 100 on M: 0.8 ± 0.1 by the preset's armies, 0.3 ± 0.1 by others. So 50 at most.
- **L with two levels searches less** (29 of 35 million pairs by `faithful`) and spends it on recounts. The layout's
  cost over 90 seeds, the first attempt: 4.73 at 35 million, 4.70 at 29 (−0.03 ± 0.13), 5.16 at 22, 5.55 at 15. On XL
  with two levels 50 million were no worse than 59.5 either (−0.39 ± 0.23, 48 seeds); not changed.
- **As many starts shut in twice running end the run** (RMG-AIM-029, built here, in increment 4 since;
  `E30-log-fair.md`): without tries XL on one level took 1.81 times the old cost with it and 2.30 before.

### What the tries win

`examples/fairest.rs --ways 0+0,sod:default,sod:fair`, every map with all its attempts, by `base:faithful` if not
said otherwise. "0+0" is the same preset without redraws and recounts, so increment 4's map. The balance in per cent, 0
fair, by the preset's armies and as the mean by four others (70, 85, 120 and 140 % as strong); the scores in their
order.

| | | maps | balance | other armies | treasure mines towns basics rush close shut | runs a map |
|---|---|---:|---:|---:|---|---:|
| two players, tuned | 0+0 | 99 | 22.8 | 23.1 | 38 46 40 16 15 16 0 | 1.13 |
| (`--seeds 5 --from 4 --every 30`) | `sod:default` | 99 | **12.5** | **15.3** | 19 23 22 10 9 16 0 | 1.08 |
| | `sod:fair` | 99 | **5.8** | **9.0** | 6 8 9 6 7 15 0 | 1.01 |
| two players, fresh | 0+0 | 99 | 22.9 | 22.4 | 36 44 42 16 16 15 2 | 1.09 |
| (`--seeds 6 --from 17 --every 36`) | `sod:default` | 99 | **13.4** | **15.9** | 19 24 24 10 9 14 2 | 1.04 |
| | `sod:fair` | 99 | **6.8** | **10.5** | 8 11 12 6 6 16 0 | 1.01 |
| two players, `strict-fixed` | 0+0 | 99 | 21.7 | 21.4 | 33 42 42 14 16 20 0 | 1.06 |
| (the tuned cases) | `sod:default` | 99 | **15.7** | **17.7** | 21 30 31 12 12 21 0 | 1.03 |
| | `sod:fair` | 99 | **8.1** | **11.7** | 9 12 14 7 8 20 0 | 1.00 |
| three | 0+0, default, fair | 11 | 29.9, 20.4, 12.7 | 30.2, 24.7, 19.3 | | |
| four | | 10 | 32.6, 22.7, 18.2 | 30.2, 26.2, 21.3 | | |
| five | | 5 | 36.2, 29.3, 22.1 | 35.5, 30.5, 26.0 | | |
| six | | 5 | 42.2, 35.0, 25.2 | 41.1, 36.7, 27.6 | | |
| seven | | 3 | 42.3, 36.6, 30.1 | 41.1, 36.7, 31.4 | | |
| eight | | 3 | 36.5, 32.0, 30.7 | 37.6, 33.5, 32.9 | | |
| **three to eight** | 0+0 | 37 | 34.7 | 33.9 | 52 59 43 26 47 48 0 | 1.05 |
| (`--seeds 6 --from 5 --every 252`) | `sod:default` | 37 | **26.4** | **29.2** | 38 39 33 20 37 50 0 | 1.00 |
| | `sod:fair` | 37 | **20.0** | **23.9** | 26 26 25 16 32 44 0 | 1.00 |

- **Beside the lab** (its own drawings of the same cases, on another base): 1 redraw and 30 recounts 11.4 and
  13.6, 10 and 30 about 7.1 and 8.3, both without the obstacles' moves. The default stays about a point and a half behind the
  first, as it has no redraw where one does not fit in twice the cost; `sod:fair` passes the second.
- **By `strict-fixed` the default wins less** (6 points for 10): the original is done sooner by those rules, so twice
  its time holds fewer tries.
- **By other armies than the preset's the gain is smaller:** some of it is fitted to the assumed armies.
- **`close` does not get better** (16 and 15 to 16 and 14 with two players, 48 to 50 with more; `sod:fair` 15, 16 and 44):
  the layout says how far apart two starts are, and no try moves them. That is the search's business.
- **`shut`** is 0 but for one of the fresh maps, which has a start shut in after every attempt without tries and by
  the default; `sod:fair` opens it.
- **The look:** no kept map of the 334 is over its limit, with or without tries. The first map is over it less
  often with them, as a refused one has the attempt's redraws to be replaced by.
- **Refused:** of the 235 cases by `faithful` 16 are made again without tries (24 maps thrown away), 8 by the
  default (12) and 2 by `sod:fair` (2); of the 99 by `strict-fixed` 6, 3 and 0. Every case has a map.
- **No start on any map, L with one level, normal water, `strict-fixed`:** "Dragons" with two players, seeds 1 to
  80: 1 case (seed 60) without tries, by the default and by `sod:fair` alike; kept though refused 6, 2 and 1.
  **Seed 1 with the CLI's default players is 8XM8** (two humans, a computer), and the same cause, not one the redraws
  open: the sea it is meant to have is 56 % of the level. With the sea set to 30, 40, 45, 50 and 58 % the first map has no
  start on 0, 1, 3, 6 and 13 of 30 seeds, at 40 % seed 1 gets a map. Over seeds 1 to 40 it is that one, by each way. A town
  is placed in step 4, which a redraw does again, but in a zone the layout has left too small. RMG-AIM-012's 84 cells for the
  smallest start do not catch 8XM8; that is the seas' to answer (T3c).

### What the template promises

On the 235 cases of `faithful`, zone by zone against the map without tries where both have the same layout (3 354 and
3 207 zones):

| | `sod:default` | `sod:fair` |
|---|---:|---:|
| guards that are none of the original's for their value, of 33 500 | 0 | 0 |
| zones with another number of towns | 0 | 2 |
| zones with another number of mines (by more than one) | 3 (1) | 8 (0) |
| treasure's worth, all zones, to that without tries | 1.005 | 1.003 |
| places nobody can reach, a map, more than without | 2.2 ± 2.8 | 1.3 ± 2.6 |

A single zone's treasure differs by the draw, as from seed to seed (nine of ten zones between 0.4 and 1.9 times). By
`strict-fixed` the same: no wrong guard of 12 000, 0 and 1 zones with other towns, 6 and 13 with other mines.

### Decided by the agent (change freely)

- **A redraw before a new attempt, two more while all are refused** (`RESCUES`); none in a run without redraws, so that such a
  run stays increment 4's.
- **Recounts only on the kept map,** one guard in six at a time, by whole floods.
- **50 recounts at most in the default,** 100 in `sod:fair`.
- **The numbers by the flag `partition_units`,** as the seas and the work.
- **S by `strict-fixed` a redraw and no recounts.**

### Traps

- **A refused attempt is dearer with redraws:** it makes all of them and two more. A size that is refused often gets
  dearer by a redraw twice over; small maps get cheaper, as the redraw mends their look.
- **A sample of 20 maps says little about a large size's cost.** Count what a map passed at once takes on few, the
  attempts on many: they need no instruction count.
- **`rmg/objective-xl` moves with the preset's tries;** its new baseline is this change's.
- **The lists of `rmg.toml`'s part (`lib.rs`) are still cut short in silence** when they are too long.
- **RMG-AIM-030's first map is the attempt's own:** whoever changes what steps 4 to 15 draw moves every redraw.

### Open

- **The large sizes have no redraw in the default.** On XL with two levels 50 million pairs did as well as 59.5
  (48 seeds); the 0.1 it saves pays no redraw (0.5).
- **T6c** (cheaper recounts) and **increment 5**'s moves, which take the 0.07 to 0.13 left on M and L.
- **8XM8 and "Dragons"** by `strict-fixed` with a wide sea, above.

### Question for the user

**Should the default let S on one level go a little over two times by `strict-fixed`?** It is the one size that does not fit
(the table above): a small map takes about a tenth of a second either way.

- **(a) As built: a redraw, no recounts.** 2.0 times on `budget.sh`'s maps, 2.1 over many; balance 16.9.
- **(b) A redraw and 10 recounts:** 2.1 and 2.15; balance 14.2, by other armies 15.7 for 16.9.
- **(c) No redraw, 50 recounts:** 2.1 and 2.24; balance 13.8 and 16.5, and one small map in a hundred stays over the look's
  limit.

**Recommended: (b).** It costs 16 million instructions a map, some milliseconds, and wins one to three points.

### Gates

Passed: fmt, clippy (`h3-rmg`, `h3-pack-rmg`, `h3-cli`, with and without the lab), `h3-rmg` with the lab, `h3-cli`'s
`rmg` tests, check-arch, -rules, -stubs and -docs; `cargo xtask coverage` over the logic crates with all their tests, no
exclusion, `h3-rmg` whole. No new file under `packs/`.
