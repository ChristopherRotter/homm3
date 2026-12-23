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
  redraw as 1 500 site pairs a cell, a recount as 16, the dearest measured. `sod:fair` with all four attempts
  takes about 70 % of the cap on the largest map, whatever the number of players.
- **Nothing of a refused redraw stays:** a redraw borrows the painted layout, makes a copy and draws from a
  stream of its own, so the compiler rules a leak out. A property test holds the rest: arbitrary redraws and
  recounts, the kept map's report measured afresh, every guard one the original gives a guard of its value.
- **The streams:** bits 40 to 47 of the layout stream's seed hold the redraw's number, 48 to 63 the
  recount's, so none depends on how many follow. The attempt's number stays in 32 to 39.
- **The original's maps and the custom ones without tries have not moved:** 498 maps (the original's generator
  in all three formats and `sod:default` with 0 and 0; every size, level and water, two and four players)
  were the same byte for byte as `e30/inc4`'s at b1c96c6c2; 6 cases ended in the same error in both.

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

### What the tries win

`examples/fairest.rs --ways 0+0,sod:default,sod:fair`, the presets as they are, every map with all its
attempts. "0+0" is the same preset without redraws and recounts, so `e30/inc4`'s map. The balance in per cent,
0 fair, by the preset's armies and as the mean by four others; the scores in their order.

| | | maps | balance | other armies | treasure mines towns basics rush close shut | runs a map |
|---|---|---:|---:|---:|---|---:|
| two players, tuned | 0+0 | 99 | 23.0 | 23.1 | 36 46 41 20 17 14 0 | 1.08 |
| (`--seeds 5 --from 4 --every 30`) | `sod:default` | 99 | 11.3 | 14.0 | 15 20 21 11 8 16 0 | 1.02 |
| | `sod:fair` | 99 | 6.1 | 9.6 | 6 9 11 6 6 16 0 | 1.01 |
| two players, fresh | 0+0 | 99 | 20.8 | 21.0 | 32 41 39 15 16 13 0 | 1.14 |
| (`--seeds 6 --from 17 --every 36`) | `sod:default` | 99 | 11.6 | 13.9 | 15 21 23 9 10 15 0 | 1.03 |
| | `sod:fair` | 99 | 6.9 | 10.5 | 7 12 12 6 7 16 0 | 1.00 |
| three | 0+0, default, fair | 11 | 32.8, 23.5, 16.0 | 33.8, 27.4, 21.9 | | 1.09, 1.00, 1.00 |
| four | | 10 | 34.8, 24.5, 18.5 | 33.8, 27.3, 22.3 | | 1.00, 1.00, 1.00 |
| five | | 5 | 39.1, 30.5, 23.0 | 38.9, 32.4, 26.7 | | 1.00, 1.00, 1.00 |
| six | | 5 | 39.0, 31.8, 24.3 | 39.2, 33.5, 28.2 | | 1.00, 1.00, 1.00 |
| seven | | 3 | 39.3, 32.3, 26.3 | 38.5, 34.5, 27.8 | | 1.33, 1.33, 1.00 |
| eight | | 3 | 42.8, 33.5, 30.6 | 42.4, 35.0, 35.0 | | 2.00, 1.00, 1.00 |
| **three to eight** | 0+0 | 37 | 36.4 | 36.3 | 53 61 44 31 50 49 0 | 1.14 |
| (`--seeds 6 --from 5 --every 252`) | `sod:default` | 37 | 27.4 | 30.1 | 42 43 35 18 36 49 0 | 1.03 |
| | `sod:fair` | 37 | 20.8 | 25.0 | 27 28 29 14 31 46 0 | 1.00 |

- **Beside the lab** (its own drawings of the same cases, on another base): 1 redraw and 30 recounts 11.4 and
  13.6, 10 and 30 about 7.1 and 8.3, both without the obstacles' moves. The presets reach the first and pass the second.
- **By other armies than the preset's the gain is smaller** (23 to 14 and 9.6): some of it is fitted to the
  assumed armies. More so by recounts: from 100 to 300 of them won 0.7 points by the preset's armies and 0.2 by
  others, at one redraw. So there are never more than 100.
- **`close` does not get better** (14 to 16 with two players, 49 to 46 with more): the layout says how far apart
  two starts are, and no try moves them. That is the search's business.
- **The look** refuses less, not more: above its limit are 1 of 198 two-player maps without tries and none with.
  A refused map has the attempt's other redraws to be replaced by.
- **Attempts:** two players 14 of 198 maps are made again without tries, 4 by the default and 1 by `sod:fair`.
- **Shut in for good:** of the five cases of decision 22's record that stayed shut on all four attempts, two
  still are without tries on this base; the default opens one (8XM8, XL). With ten more seeds each: 8XM8 with
  eight players on L keeps 5 shut maps of 10 without tries and 3 by the default, on XL with two levels 8 and 8.
  There the template with so many players is the cause, not luck; tries hardly help.

### What the template promises

On the same 235 cases, zone by zone against the map without tries where both have the same layout (3 249 and
3 185 zones):

| | `sod:default` | `sod:fair` |
|---|---:|---:|
| guards that are none of the original's for their value, of 34 000 | 0 | 0 |
| zones with another number of towns | 1 | 1 |
| zones with another number of mines (by more than one) | 4 (0) | 7 (1) |
| treasure's worth, all zones, to that without tries | 1.005 | 0.997 |
| places nobody can reach, a map, more than without | 3.0 ± 2.3 | 0.5 ± 2.4 |

The treasure of a single zone differs by the draw, as from seed to seed (nine of ten zones between 0.5 and 1.9
times). Whole zones cut off for every player come in 12 of 235 maps without tries and 11 with, by either preset: no
measure counts what nobody reaches, and no gate asks for it.
