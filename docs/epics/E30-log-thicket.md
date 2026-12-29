# E30 — log: obstacles that hold the passages and make a map fairer

Increment 5 (E30 decision 24), branch `e30/thicket` from `e30/inc4` (7138bf980). What was tried before is in
`E30-log-obstacles.md` (the lab), `E30-log-fill.md` and `E30-log-flood.md` (what made it cheap). Both parts are in the custom
generator only. The original's maps are the same to the bit.

## T5b — the guards between zones hold (2026-12-22, -23; RMG-AIM-060)

Step 6 guards every passage between two zones and leaves the cells beside its ways to chance. Where step 13 leaves
those open, a hero walks round the guard. `thicket::hold` settles the plan before step 13 draws (`passages_hold` in the
preset, `--passages hold|chance`; on in `sod:default`):

1. A place the plan's ways do not lead to, but could over cells left to chance, gets the best such way kept free: the one
   that leads round the fewest guards, then the shortest.
2. The plan's ways fall into realms: within one, all is reached past no guard. A step from one into another stays only if
   the plan's own ways lead there too past no other guard. Else one of its two cells gets an obstacle.

### What it does

93 cases (all numbers of players, every 31st), the same seeds:

| | total | maps with a way round a guard | ways round, of all ways to a place | cut off | look: median | above 1,000 |
|---|---:|---:|---:|---:|---:|---:|
| original | 26.5 | 80.6 % | 18.2 % | 0 | 12 | 3.2 % |
| custom, before | 23.2 | 75.3 % | 14.9 % | 0 | 12 | 1.1 % |
| custom, held | 22.7 | **0 %** | **0 %** | 0 | 89 | 1.1 % |

About 40 cells a map get an obstacle and one or two are kept free. What it costs is in T5e, 4 ("under 0.1 %" and "1.6 to 2.6 % of a
run" stood here and were wrong).

### What is left, and why

- **Two of 746 fresh maps** (0.3 %; all numbers of players, and all sizes with eight once more; steps 4 to 15 once per map):
  570 of 2 093 ways on an XL map on two levels, 1 960 of 8 548 on an L map on two levels with eight players. There every way to a
  part of the map that the plan leaves to chance joins two realms, whichever cells are kept free. Closing it would cut the part
  off.
- The lab's "one map in five" was its own form (`+tight`): it closed cells beside a guard, not whole ways round.
- The first build left five maps of 323, and 6 of 36 small ones. Three errors, all mended:
  - *Teleporters and boats.* Who comes out of a teleporter or boards a boat has passed none of the guards that hold the
    cell. The two sides of a teleporter are two places.
  - *Places seen from beside.* A mine or a town may be visited from a cell of another realm.
  - *Step 11 makes ground of some rock underground.* The plan is settled after step 12 now; before, it was after step 10.

## T5c — the search (2026-12-23; RMG-AIM-061)

`thicket::search::seek` runs once, on the map the run keeps. A move opens, closes or grows anew what stands near a guard;
six moves in ten are made at a guard of a passage. It stays if the balance is fairer and every start still gets where it
got. Every other move leaves the map as it was, to the bit. It has draws of its own. `[preset.moves]` has the number of
moves per size and level (300 everywhere for now), `--moves` overrides it, 0 gives the map without it.

- **It runs after the rivers, not before them.** The task had it before. The balance needs the teams, which are drawn after
  the rivers from the same numbers, so that before them every map would change. Roads, rivers and what a river
  touches are left as they are.
- **Only cells the plan leaves to chance change.** So the passages still hold and no guard has to be checked again.
- **The look's limit holds:** a map that would be farther beyond it is given as it was before the search.

### First numbers

43 cases of two players (every 14th). The big measurement (T5d) comes later.

| | total | against 0 moves | moves kept | cells opened / closed | look above 1,000 |
|---|---:|---:|---:|---:|---:|
| 0 moves | 21.99 | | | | 0 % |
| 300 moves | 19.49 | **−2.50 ± 0.65** | 5.4 | 8.4 / 11.8 | 0 % |

- Two builds before, with other draws, gave −1.47 ± 0.42 and −1.83 ± 0.48; 1 000 moves gave −2.85 ± 0.63 in the second.
- Mines (40.5 to 35.1), treasure (34.4 to 29.8) and towns (40.7 to 36.7) win most. How close enemies start hardly moves.
- S, XL and XL on two levels win under 1 point, M and L 2 to 6. That is 3 to 8 cases a size: a hint, no result.
- Holding the passages takes some of the room: without it 300 moves won 2.6 where they won 1.5 with it.

Price of 300 moves, one case a size with normal water, million instructions, the measures after it included. "Old
cost": the original's run before step 13 got cheaper (`E30-log-fill.md`).

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| custom run | 346 | 560 | 1 218 | 1 848 | 2 770 | 4 919 | 8 338 | 9 899 |
| the search | 74 | 89 | 156 | 195 | 320 | 256 | 452 | 440 |
| of the old cost | 29 % | 23 % | 9 % | 12 % | 9 % | 4 % | 8 % | 4 % |

L asks for less than in the lab (499), so doors still flood it whole. That is left as it is.

### Dropped

- Opening obstacles the plan asks for, far from objects and borders: −1.15 ± 0.26 on the cases where the search as it is had −1.47.
- The same, and closing cells the plan keeps free: −1.45 ± 0.42. No gain, and the guards would have to be checked at every move.

## Checked

- **The original's maps, and custom maps with both switches off:** 432 maps (every 6th case, both rule profiles), every
  step's state and draws the same as before the branch.
- **34 planted errors** in both parts and in what takes a move back: all found by a test. Nine were not at first; that gave two
  more tests and a wider one, and two lines that did nothing are gone.
- 542 tests of `h3-rmg` and `h3-pack-rmg`; every line and region of the new files is run; clippy (with `lab` too), `check-arch`,
  `check-rules`, `check-stubs`, `check-docs`.
- **An error of T5b's found on the way:** a monster on one cell with a Border Guard held that cell alone in the balance's floods.
  No generated map has that; the flood's test on random maps does.

## Traps

- What a hero does without a step (a teleporter, a boat) passes no guard. Whatever reasons about guards has to ask
  `Passages::landings`.
- Obstacles may overlap. Taking one off frees only the cells nothing else stands on.
- After step 13 every free cell is marked as kept. `Refill` rests on it.
- `examples/thicket.rs` measures all of this: `--rows FILE --sets original,open:-+-+0,-+-+0,-+-+300` (redraws, recounts, moves; `-` the
  preset's), then `--read FILE` with the same `--sets`.

## Merged with increment 6 (`e30/fairest`, 351c9a90d; 2026-12-23)

- **The search runs once, on the map the run keeps,** after all redraws, recounts and attempts. It draws by attempt number 255
  (`SEARCH`), which nothing else has.
- **Moves are part of the one cap** (`Objectives::run_work`): 16 site pairs a cell each, once a run. Measured: up to 2 with two
  players, up to 6 with eight. A cap of their own (4 000) is gone.
- **Two gaps in T5b,** found by the random test on the worlds of the merged code, where Border Guards of two colours stand:
  a place beside a Border Guard was counted as reachable from the guard's own cell, though its tent was nowhere; and ground
  behind a teleporter that a hero comes out of but cannot step back onto was given up. Both left a place cut off. 12 000 random
  worlds hold now.
- **The same maps:** with both switches off 432 maps are `e30/fairest`'s to the byte, counts and reports too; the
  original's are as before.

## The review of 2026-12-23 (at 40312868c)

It read both parts and brought nine failing cases. What held when checked, and what was done:

1. **Held: ways kept free led round guards**, on 5 of the reviewer's 215 maps. This log said "one of 323", because the test and
   the tool compared with the plan *after* `hold`; both take step 12's now. Three changes in `hold`:
   - A way is opened for one place at a time, not for all at once. Of all ways to a lost place it takes the one that joins the
     fewest realms the plan's ways do not join past the same guards.
   - A way of the plan that no start gets to, but that leads on to where one does, counts as left to chance. An example is a sea
     whose boats land behind a guard. It may be closed.
   - The search for that way stops at the first place it gets to, so the whole costs no more than before.
2. **Held: a start in a guard's 3 x 3 walked round him.** Its hero has passed nobody, like one who comes out of a teleporter.
   That cell is two places now.
3. **Held: `Ways::of` asked each guard alone.** It asks all of them together as well: where two ways lead past one guard each,
   neither has to be passed, but one of them has.
4. **Moves in the cap: settled by the merge**, in the form the review proposes: moves x cells x 16 site pairs once, outside the
   attempts' product. The review's worst case (4 000 moves, XL, two levels, eight players, 18.7 s) is about 11 pairs a cell.
5. **Held, no loss seen: the search protected the balance's places alone.** It asks for every entrance that stood before step 13
   now, so for teleporters and Border Guards' tents too. On seven maps the search
   costs no more than before.

Eight errors planted in these changes were all found by a test; four were not at first, which gave two more tests and other
draws for the random one.

The clashes the review asked to look at after the merge: the look is judged with the rules profile's figures in the search as in
the attempts; a player without a town is left out of the starts here and in the balance; two Border Guards on one cell ask for
both tents, and a test says so now.

## T5d — what the moves are worth beside recounts and redraws (2026-12-23), the small part

296 maps of two players (every 2nd case), `sod:default`, on the merged code before the review's fixes. (a) is the preset as it
stands without moves; the others are against it, on the same cases (± is the standard error). The balance's total:

| | S | S2 | M | M2 | L | L2 | XL | XL2 | all |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| (a) the preset, no moves | 13.27 | 9.78 | 7.92 | 10.13 | 8.00 | 14.64 | 11.94 | 15.90 | 10.79 |
| (b) and 300 moves | −0.75 | −0.92 | −1.03 | −1.13 | −1.31 | −0.91 | −0.73 | −1.10 | **−1.00 ± 0.14** |
| and 100 moves | −0.60 | −0.59 | −0.37 | −0.52 | −0.33 | −0.34 | −0.40 | −0.65 | −0.46 ± 0.08 |
| (c) moves for all recounts, same price | +4.03 | +3.49 | +1.46 | +3.15 | +2.98 | +3.50 | +1.59 | +2.50 | +2.80 ± 0.34 |
| (c) moves for half the recounts, same price | +0.49 | +1.01 | −0.38 | −0.28 | −1.04 | +1.00 | +0.51 | −0.93 | +0.02 ± 0.17 |
| (c) moves for one redraw, same price | +0.68 | +0.27 | −1.19 | +0.22 | +0.13 | −0.04 | −0.68 | −2.48 | −0.28 ± 0.42 |
| (d) more recounts at the price of 300 moves | −1.24 | −1.15 | −0.22 | −0.50 | −0.19 | −2.13 | −0.94 | −1.44 | −0.84 ± 0.11 |
| price of 300 moves, of the old cost | 0.33 | 0.26 | 0.09 | 0.12 | 0.08 | 0.05 | 0.05 | 0.04 | |
| (a), of the old cost (24 maps) | 1.59 | 2.16 | 1.28 | 1.82 | 2.45 | 1.24 | 2.33 | 1.43 | |
| (b), of the old cost | 1.92 | 2.42 | 1.37 | 1.94 | 2.53 | 1.29 | 2.38 | 1.48 | |

(a) to (b) by measure: treasure 14.5 to 12.7, mines 17.9 to 15.8, towns 19.5 to 17.4, basics 8.8 to 8.1, rush 10.0 to 9.6, close
15.3 to 15.4, shut 0.3 both. No map is above the look's limit in either.

- **Moves come on top of recounts, not in their place.** Without recounts the map is 1.5 to 4 points less fair.
- **Where 60 to 100 recounts are made (M, M2, L), 300 moves buy two to seven times what more recounts would.** Where only 10 to 30
  are made (S, S2, L2, XL, XL2), more recounts buy more than moves for the same time.
- **Proposal:** 300 moves on all sizes but S and S2, where they cost a quarter to a third of the old run for under a point: 0
  there. Nothing is changed in the presets yet. More recounts on S, S2, L2, XL and XL2 are the other way to spend the time; they
  are increment 6's figures, and beyond 100 they partly fit the armies the balance assumes.

## T5d — the large part (2026-12-23, on 89f3dcb2a)

`examples/thicket.rs` asks the finished map's total by other armies now: half and twice as strong as the preset has them, and the
mean of the four `E30-log-fairest.md` uses (70, 85, 120 and 140 %). It takes any preset and rules profile (`--preset`,
`--profile`).

### 1. By other armies

The 296 maps of two players again. (a), (b) and (d) as above. The balance's total, all sizes:

| | the preset's armies | half | twice | the four others |
|---|---:|---:|---:|---:|
| (a) the preset, no moves | 10.78 | 16.63 | 15.34 | 13.59 |
| (b) and 300 moves | −0.97 ± 0.14 | −0.85 ± 0.16 | −0.61 ± 0.15 | **−0.85 ± 0.13** |
| (d) recounts at the same price | −0.75 ± 0.08 | −0.10 ± 0.19 | −0.08 ± 0.11 | **−0.31 ± 0.08** |
| (c) moves for half the recounts, (a)'s price | +0.03 ± 0.17 | −0.17 ± 0.25 | −0.42 ± 0.20 | −0.19 ± 0.17 |
| (c) moves for all recounts, (a)'s price | +2.85 ± 0.34 | +1.13 ± 0.42 | +0.01 ± 0.28 | +1.23 ± 0.30 |
| no recounts, no moves | +4.97 ± 0.31 | +2.56 ± 0.39 | +0.96 ± 0.22 | +2.78 ± 0.25 |

By the four others, per size:

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| (b) against (a) | −0.78 | −0.72 | −0.94 | −0.89 | −1.22 | −0.40 | −0.69 | −0.96 |
| (d) against (a) | −0.72 | −0.41 | +0.05 | +0.09 | −0.05 | −0.96 | −0.51 | −0.73 |
| (b) against (d) | −0.06 ± 0.34 | −0.31 ± 0.37 | **−0.99 ± 0.27** | **−0.98 ± 0.26** | **−1.17 ± 0.61** | +0.56 ± 0.50 | −0.17 ± 0.34 | −0.23 ± 0.87 |
| moves for half the recounts | +0.16 ± 0.27 | +0.63 ± 0.66 | **−0.67 ± 0.27** | −0.35 ± 0.32 | **−1.27 ± 0.60** | +0.89 ± 0.54 | +0.29 ± 0.35 | −0.92 ± 0.97 |

- **What moves win holds for other armies, what more recounts win hardly does.** Of the moves' gain nine tenths are left with the
  four others and two thirds with armies twice as strong; of the recounts' four tenths, and nothing with half or twice.
- **M, M2 and L: moves beat recounts** of the same price clearly, even in place of half of those there are. **S, S2, XL and XL2:
  a draw.** L2 has 10 recounts; there more of them come first, if anything (not sure).
- The first recounts are worth their price by any armies: without them a map is 2.8 points less fair by the four others.
- S and S2 had looked better with recounts by the preset's armies alone. By others that was a part of the fit.

### 2. Three to eight players

76 maps, 12 or 13 for each number of players, spread over the sizes (`--players 3 --every 36 --from 5`, 4: 32 and 3, 5: 16 and 1, 6: 17
and 2, 7: 8 and 0, 8: 8 and 4). "Many": M, M2 and L, where the preset makes 60 to 100 recounts; "few": the others, with 10 to 30.

| | maps | the preset's armies | half | twice | the four others |
|---|---:|---:|---:|---:|---:|
| (a) the preset, no moves | 76 | 26.94 | | | |
| (b) and 300 moves | 76 | −0.94 ± 0.15 | −0.94 ± 0.32 | −0.62 ± 0.24 | **−0.79 ± 0.18** |
| (d) recounts at the same price | 76 | −1.07 ± 0.15 | −0.91 ± 0.25 | −0.05 ± 0.12 | **−0.60 ± 0.11** |
| (b) against (d), many | 36 | −0.47 ± 0.21 | −0.30 ± 0.38 | −1.00 ± 0.46 | **−0.79 ± 0.27** |
| (b) against (d), few | 40 | +0.68 ± 0.34 | +0.21 ± 0.72 | −0.17 ± 0.30 | +0.34 ± 0.31 |

- **The moves win as much as with two players,** with any number of them (0.6 to 1.2 points each, 12 or 13 maps). By share it is less,
  as such maps are less fair to begin with.
- The same split: after many recounts moves, after few a draw or recounts. Both player counts together (372 maps), by the four
  others: more recounts win +0.02 ± 0.07 where there are many and −0.74 ± 0.12 where there are few; 300 moves −0.97 ± 0.18 and
  −0.71 ± 0.13.
- **So about 50 recounts are worth making before any move, and beyond that only moves are.**
- No map is above the look's limit, none has a place cut off.

### 3. `strict-fixed`

99 maps of two players (`--profile base:strict-fixed --players 2 --every 6 --from 1`; one template of the hundred has no place for a
start). (b) against (a):

| | maps | the preset's armies | half | twice | the four others |
|---|---:|---:|---:|---:|---:|
| all | 99 | −1.06 ± 0.21 | −1.02 ± 0.32 | −0.28 ± 0.17 | **−0.86 ± 0.20** |
| without water and islands | 67 | −1.20 ± 0.29 | −1.27 ± 0.40 | −0.36 ± 0.24 | **−1.10 ± 0.28** |
| normal water | 32 | −0.76 ± 0.21 | −0.51 ± 0.52 | −0.12 ± 0.14 | −0.37 ± 0.18 |

- **The moves win there what they win in `faithful`** (−0.97 and −0.85 on its 296).
- **The normal water's row is not the generator as it will be.** This branch gives `strict-fixed` the seas of `faithful`; the seas by
  the rules (decision 25) are in increment 4 on `e30/inc4` and not merged here. 18 of the 32 are above the look's limit for
  it, with and without moves alike, against 1 of the 67 others and 3 of 50 of the original's own. To be measured again after the merge.

### 4. `sod:fair`

148 maps of two players (`--preset sod:fair --players 2 --every 4`). Without moves its total is 5.51 by the preset's armies, 11.59 by
half, 11.83 by twice and 8.65 by the four others.

| against no moves | the preset's armies | half | twice | the four others |
|---|---:|---:|---:|---:|
| 300 moves, as the preset has now | −0.34 ± 0.04 | −0.23 ± 0.12 | −0.18 ± 0.14 | **−0.21 ± 0.04** |
| 1 000 moves | −0.59 ± 0.08 | −0.23 ± 0.16 | −0.37 ± 0.18 | −0.31 ± 0.08 |
| 2 500 moves (1 700 on XL with two levels) | −0.71 ± 0.09 | −0.37 ± 0.16 | −0.42 ± 0.18 | −0.34 ± 0.10 |
| **against 300 moves, at the same price** | | | | |
| a redraw less, moves for it (613 to 3 105) | −0.24 ± 0.10 | +0.44 ± 0.36 | +0.10 ± 0.25 | +0.17 ± 0.18 |
| 50 recounts for 100, moves for them (430 to 1 230) | +0.10 ± 0.08 | +0.05 ± 0.18 | −0.08 ± 0.18 | +0.04 ± 0.11 |

- **Beside so many redraws the moves win a third or a quarter of what they win in the default.** 300 pay: they cost 0.04 to 0.33 times
  the old run. **More do not:** from 300 to 1 000 the four others see −0.09 ± 0.06, from there to 2 500 −0.04 ± 0.06.
- On S 300 moves cost as much as a redraw and win 0.10; from 300 on they find nothing more there (−0.02).
- A redraw is not worth giving up for moves. Whether 100 recounts are better than 50 cannot be seen by any armies but the preset's.
- The cap on a run's work (`MAX_WORK`) refuses about 1 770 moves and more on XL with two levels beside the preset's eight redraws
  (since T5e, 8 about 970).

The price, callgrind, one map a size with normal water, no moves (times the old cost of the size's mean map; the moves of the
section above added):

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| fair against the default, same map | 3.44 | 2.76 | 3.34 | 3.44 | 3.13 | 2.46 | 2.49 | 3.21 |
| fair with 300 moves, times the old | 5.8 | 6.2 | 4.4 | 6.4 | 7.8 | 3.1 | 5.8 | 4.6 |
| a redraw | 0.37 | 0.49 | 0.25 | 0.54 | 0.51 | 0.32 | 0.55 | 0.43 |
| 50 recounts | 0.15 | 0.21 | 0.09 | 0.19 | 0.18 | 0.10 | 0.15 | 0.10 |

### 5. Ways round guards

Of all the maps above, each counted once with the preset as it is: **5 of 619** have a way round a guard (1 of 296, 2 of 76, 1 of 99, 1
of 148); none has a place cut off. The moves change none of them.

| | ways round, of the planned | |
|---|---:|---|
| S islands, 2 players, template 27, seed 962588449 | 6 of 100 | forced, a way of 4 cells |
| S islands, 2 players, template 17, seed 2061888320 (`fair`) | 67 of 152 | forced, a way of 3 cells |
| L2 normal, 5 players, template 7, seed 1942188967 | 75 of 2 810 | forced, three ways of 1, 22 and 39 cells |
| M2 normal, 2 players, template 4, seed 1623037278 (`strict-fixed`) | 521 of 948 | **a fault of `hold`** (mended: T5e) |
| XL normal, 8 players, template 36, seed 1041395906 | 4 of 7 248 | **a fault of `hold`** (mended: T5e) |

- **Forced**, as the two known ones of the 746 with no redraws and recounts: a place the plan leaves to chance has no way that does not
  join two realms; the best is kept. Those two: XL2 normal, 2 players, template 43, seed 112789433: 570 of 2 093, two ways equally bad
  exist; L2 normal, 8 players, template 36, seed 2020715439: 1 960 of 8 548, one opened cell (8664) lies beside two realms.
- **The fault.** `way` asks what a cell joins amiss (`Realms::amiss`) only of the cells it opens. An object's entrance no start gets
  to by the plan is not opened, as it is free already, and not closed either, as nothing may be built on it. It has no realm, so what lies
  behind it is not seen: the way kept free counts as joining nothing, and does.
  On M2 it leads to a subterranean gate (7383) whose other side comes out beside the ways behind the guard (2199, 2271), and there
  a Keymaster's Tent is reached past nobody: so 521 ways at once. On XL the sea is opened to an entrance (11809) that leads on ashore
  behind the guards.
- The fair line tried in 6 made one more on the same 148 maps: XL2 normal, 2 players, template 42, seed 561947441, 200 of 1 178, by
  way of a shipyard no start gets to by the plan. It is forced (T5e).

### 6. One line a size, proposed (superseded by T5e, 4)

Measured as whole lines on the same maps as 1 and 4. The work and tries stay the preset's. The presets are not changed: increment 6
joins this with its own work.

**The default,** at most twice the old cost. The price is reckoned from the parts' prices (three maps a size, all attempts counted), not
measured for these lines:

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| redraws | 1 | 0 | 4 | 1 | 1 | 2 | 0 | 2 |
| recounts | 50 | 50 | 50 | 50 | 30 | 50 | 30 | 50 |
| moves | 200 | 100 | 300 | 300 | 300 | 300 | 300 | 300 |
| times the old cost, about | 1.87 | 1.86 | 1.75 | 1.90 | 1.93 | 1.69 | 1.88 | 1.92 |
| the four others, against the preset without moves | −0.99 ± 0.42 | +0.81 ± 0.82 | −1.91 ± 0.55 | −0.83 ± 0.29 | +0.43 ± 0.87 | −4.62 ± 1.35 | +1.21 ± 1.22 | −2.99 ± 1.20 |
| the four others, against recounts for the moves | −0.25 | −0.35 | −0.44 | −0.86 | −1.50 | −0.61 | −1.63 | −0.23 |

- **At the same price the line with moves beats the one with recounts in their place on every size,** by the four others −0.77 ± 0.19 in
  all (half the armies −0.43 ± 0.21, twice −0.64 ± 0.20, the preset's −0.60 ± 0.15). Most single sizes are within the noise.
- Against the preset as it is, without moves: −0.92 ± 0.30 by the four others, −1.07 ± 0.29 by the preset's armies. The gain comes from
  M, L2 and XL2, where there was room for redraws. **S2, L and XL lose a redraw to get under twice the old cost;** each looks less fair
  for it (none for certain).
- **"No moves on S and S2" is no longer what the numbers say:** it rested on the preset's armies alone. By others it is a draw there.

**`sod:fair`,** about six times. The line tried (redraws 12, 8, 20, 8, 9, 15, 7, 11; 50 recounts; 300 moves, none on S; 5.7 to 6.0 times the
old by the same reckoning) **is no better than the preset as it is**: −0.01 ± 0.22 by the four others, +0.30 ± 0.12 by the preset's
armies. More redraws on M and L2 won nothing sure, those on XL2 did (−3.56 ± 1.51 on 10 maps); one to three fewer on M2 and L
look worse (+0.86 ± 0.53, +0.61 ± 0.70), but the preset is above six there. So what is proposed is the preset with three sizes moved, put together from the parts and not run as a whole:

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| redraws | 11 | 8 | 14 | 8 | 9 | 6 | 7 | 11 |
| recounts | 100 | 100 | 100 | 100 | 100 | 100 | 100 | 100 |
| moves | 300 | 300 | 300 | 300 | 300 | 300 | 300 | 300 |
| times the old cost, about | 5.8 | 6.2 | 4.4 | 5.9 | 6.2 | 3.1 | 5.8 | 5.9 |

## T5e — the passages hold wherever they can, and the table (2026-12-23 to -28)

The promise is: a guard between two zones holds wherever the map can be finished at all.

### 1. The fault, and four more

A way kept free is judged now by whom it lets a start get past, not by the realms it touches. `hold/spared.rs` keeps for each realm
the guards each start gets there without. A way leads round a guard if it gets a start past him to where every way of the plan
passes him. What no start gets to by the plan (an entrance, a gate, a sea) counts by where it leads on to. Of all ways the one round
the fewest guards is kept, then the one that joins the fewest realms, then the shortest. The two maps of T5d, 5 are tests.

Found and mended on the way:

- **Boats.** The cell of a shipyard's boat was always kept free and nobody asked where it led. It is closed now if it leads round a
  guard and every start gets everywhere without it.
- **The order of the starts.** A way kept for one start could leave the next none but round a guard. If guards are walked round, each
  start it was for is taken first once, and the order with the fewest stays.
- **Needless ways.** What one way opened a later one could make needless. Such are given up again.
- **A panic** where no player has a start (settings only, no preset map).

### 2. What stays is forced

`why` (the lab's; `examples/thicket.rs` prints it) proves it for a map: it tries every boat's cell both ways, opens what no choice
does without, and looks whether a guard is walked round then or some place is left without a clean way. It never says "forced"
of a map on which a better choice exists: on 250 000 small random maps every choice was tried. There about 1 map in 120 keeps a way
round a guard, and about 1 in 10 000 one that another choice would have spared (the search opens one way at a time).

| maps | before: a way round | after | cut off |
|---|---:|---:|---:|
| the 619 of T5d | 5 | **0** | 0 |
| the 746 fresh ones | 2 | **1, forced** | 0 |
| 4 238 on layouts not searched (S and M, 2 to 6 players) | | 14, all forced | 0 |

"After" is with increment 6 and the seas by the rules, so the maps are not all the same ones; on the old ones the same 5 and 2 stay,
all forced. The one left is XL2 normal, 2 players, template 43, seed 112789433: 9 guards. The "sixth map" (XL2 normal, template 42,
seed 561947441, `sod:fair`) was forced. **Forced** is a place that boats, gates or one-way ways lead a start to, but no clean way.

**The same maps:** with both switches off 432 maps are as before the change, the original's always.

### 3. What was joined

`e30/inc4` as #1823 has it. With `hold` off and no moves 120 custom maps, all sizes, are its own to the byte, 120 of the
original's too.
`RMG_OBJECTIVE_VERSION` is 5.

**`strict-fixed` with normal water:** with the seas by the rules none of 32 maps is above the look's limit (18 were), 1 of all 99. The
moves win there now, too (300: −0.86 by the preset's armies, −0.38 ± 0.30 by the four others).

### 4. The final table

Counted as in `E30-log-fairest.md`, "The price": times the original's old cost by the same rules, DynamoRIO, 15, 9, 7 and 6 maps a
water, the attempts from 120, 60, 51 to 153 and 108 to 216 more seeds a size. All that a run does is in it.

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **`base:faithful`:** redraws, recounts, moves | 1, 50, 0 | 1, 20, 0 | 2, 30, 100 | 1, 30, 80 | 2, 30, 70 | 0, 40, 110 | 0, 30, 60 | 0, 50, 300 |
| `sod:default` | **1.93** | **1.97** | **1.96** | **1.97** | **1.98** | **1.98** | **1.97** | **1.94** |
| the same, put right by callgrind (part 10) | 2.04 | 2.02 | 2.00 | 1.99 | 2.00 | 2.01 | 1.98 | 1.92 |
| `sod:fair` | 9, 100, 100 | 7, 100, 100 | 12, 100, 300 | 7, 100, 300 | 12, 100, 300 | 6, 100, 300 | 8, 100, 300 | 8, 100, 300 |
| | **5.92** | **5.55** | **5.83** | **5.97** | **5.92** | **5.80** | **5.78** | **5.96** |
| **`base:strict-fixed`:** the same | 1, 10, 0 | 0, 13, 0 | 1, 30, 60 | 0, 30, 130 | 1, 30, 60 | 0, 47, 0 | 1, 45, 0 | 0, 40, 90 |
| `sod:default` | **2.03** | **1.90** | **1.98** | **1.98** | **1.98** | **1.97** | **1.91** | **1.98** |
| put right by callgrind | 2.15 | 1.99 | 2.01 | 2.02 | 2.00 | 2.00 | 1.93 | 1.97 |
| `sod:fair` | 6, 100, 100 | 4, 100, 100 | 9, 100, 300 | 5, 100, 300 | 9, 100, 300 | 4, 100, 300 | 7, 100, 300 | 4, 50, 300 |
| | **5.40** | **5.61** | **5.90** | **5.99** | **5.52** | **5.56** | **5.50** | **5.94** |

`sod:fair` is counted on 6, 4, 3 and 3 maps a water, on L2, XL and XL2 with the attempts of 45 more. What the parts take, times the old cost,
`base:faithful`:

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| the passages held, all redraws (6 maps) | 0.04 | 0.06 | 0.13 | 0.07 | 0.06 | 0.04 | 0.01 | 0.04 |
| 300 moves | 0.80 | 0.66 | 0.32 | 0.35 | 0.26 | 0.28 | 0.20 | 0.19 |
| 10 recounts | 0.06 | 0.07 | 0.05 | 0.07 | 0.05 | 0.06 | 0.04 | 0.05 |

By `strict-fixed` each is up to a third more, as the old cost is less there.

- **`hold` floods once for all starts now** where no tent parts them: 5 to 40 % less for it, the same maps (288).
- **On L2 by `strict-fixed` holding costs attempts:** 1.16 for 1.07 on 105 maps, 6 more and none fewer. A start is found shut in there
  that got out round a guard before, or the look is past its limit. That left 15 recounts of 50, and cost 2.8 ± 1.0 points of
  the balance (1.3 ± 0.4 by the four others). Part 7 gives them back out of the search for the layout.
- **S by `strict-fixed` keeps decision 27's 10 recounts at its 2.15 times.** 25 were set for a day, as DynamoRIO's count said they
  fit: −1.4 ± 0.1 points by the preset's armies, −0.75 ± 0.12 by the four others (315 maps). By callgrind they take 2.27 (part 10).

### 5. What the table wins

The balance's total, 0 fair; the four others as before.

| | maps | without the moves | by others | the moves | by others | against increment 6's table | by others |
|---|---:|---:|---:|---:|---:|---:|---:|
| `sod:default`, two players | 592 | 12.71 | 15.25 | **−0.47 ± 0.09** | **−0.44 ± 0.10** | −0.11 ± 0.10 | −0.21 ± 0.12 |
| three to eight | 76 | 28.83 | 30.49 | **−0.52 ± 0.14** | **−0.45 ± 0.14** | −0.04 ± 0.18 | −0.27 ± 0.15 |
| `strict-fixed`, two | 197 | 16.23 | 18.22 | **−0.60 ± 0.15** | **−0.50 ± 0.15** | +0.12 ± 0.21 | −0.24 ± 0.17 |
| `sod:fair`, two | 74 | 5.87 | 8.75 | **−0.44 ± 0.07** | **−0.30 ± 0.07** | −0.25 ± 0.14 | −0.15 ± 0.17 |

None of these 939 maps has a place cut off, one a way round a guard (the forced one), three are above the look's limit, with moves as
without.

- **At the same price moves win no more than recounts, and no less.** Increment 6's table had no moves and did not pay for `hold`. The
  new one pays for both out of the recounts and is as fair. Tried on 592 maps as whole tables before: recounts only against half
  moves +0.07 ± 0.11 (others −0.13 ± 0.12), against mostly moves worse, without recounts 3.2 worse.
- **So the moves are no gain of the default as long as two times is the cap.** Above it they add what recounts beyond 50 no longer
  do (T5d). One could leave them out and give their price to recounts: as fair, and a step less in a run.

### 6. Checked

- The tests of `h3-rmg`, `h3-pack-rmg` (with `lab` too) and `h3-cli`; clippy with and without `lab`; `check-arch`, `check-rules`,
  `check-stubs`, `check-docs`; every line and region of `thicket/` is run. Nine rare small maps are named by their seeds, each asking for
  what hardly one in 8 000 does (another order of the starts, a boat no choice does without, a tent or a teleporter reached
  by kept ways alone).
- **`benches/rmg/objective-xl.toml` is not updated:** the gate asks for it. Its two maps (XL, two levels, normal water) take
  27 512 148 925 instructions for 24 029 375 884, +14.5 %: the 300 moves there and the passages held. `generate-xl` is as it was.

### 7. Less search for the layout (2026-12-29)

On L2 and XL by `strict-fixed` 15 recounts were left. The search for the layout took 24 and 38 million site pairs, over a third of the price.
Given to recounts or to a map made again, how much fairer are the maps? `--example fairest` with `@PAIRS` in a way; two players,
`base:strict-fixed`, all waters, the same cases in each row, four attempts at most; what is won against the row above it all:

| | work, millions | redraws, recounts | maps | the balance | by the four others | layout's cost | times the old cost |
|---|---:|---:|---:|---:|---:|---:|---:|
| **L2** | 24 | 0, 15 | | 20.98 | 22.85 | 5.14 | 1.96 |
| | 20 | 0, 34 | 440 | −1.86 ± 0.74 | −1.11 ± 0.71 | +0.15 | |
| **taken** | **17** | **0, 47** | 660 | **−2.41 ± 0.63** | **−1.45 ± 0.60** | **+0.24** | **1.97** |
| | 13 | 0, 50 | 660 | −3.24 ± 0.59 | −2.11 ± 0.56 | +0.31 | |
| | 9 | 1, 15 | 440 | −4.45 ± 0.67 | −4.47 ± 0.64 | +0.54 | 2.1 |
| | 7 | 1, 11 | 220 | −4.19 ± 0.96 | −4.15 ± 0.93 | +0.72 | 2.00 |
| | 5.5 | 1, 30 | 440 | −6.67 ± 0.64 | −5.33 ± 0.60 | +1.12 | 2.08 |
| **XL** | 38 | 0, 15 | | 20.15 | 21.69 | 3.04 | 1.99 |
| | 32 | 0, 34 | 552 | −1.43 ± 0.65 | −0.98 ± 0.60 | +0.10 | |
| | 21 | 0, 50 | 552 | −2.23 ± 0.65 | −1.23 ± 0.60 | +0.28 | |
| | 18 | 1, 15 | 552 | −3.70 ± 0.59 | −3.47 ± 0.57 | +0.20 | |
| **taken** | **14** | **1, 45** | 276 | **−6.88 ± 0.84** | **−5.24 ± 0.81** | **+0.49** | **1.91** |
| | 12 | 1, 45 | 276 | −6.64 ± 0.89 | −5.17 ± 0.81 | +0.39 | 1.91 |

- **A map made again wins most:** on either size more than all the recounts its price would buy.
- **What stops it is phase 1's threshold,** a census cost of at most 4 % (decision 17). `--example objective -- --players 2 --seeds 4
  --profile base:strict-fixed`, 2 368 cases of all sizes:

  | L2, XL | the cost | without the sea |
  |---|---:|---:|
  | 24, 38 (before) | 3.93 | 3.79 |
  | **17, 14** | **3.99** | **3.85** |
  | 15, 14 | 4.00, a hair above | 3.86 |
  | 7, 12 | 4.06 | 3.92 |

  The original's cost is 14.1 on these cases, and higher on each of the 48 templates in all four rows. So L2 keeps its one map: what a
  redraw would win there (about 4 points) needs 0.07 more of the cost than is allowed.
- **It reaches `sod:fair`,** which takes its work from the default. XL has 7 redraws for 5 with the time saved, L2 keeps 4. With one
  redraw more for the search the maps were as fair as before (L2, 7 million pairs: −0.30 ± 0.97 on 110; XL, 12: +0.04 ± 0.60 on 305).
- **`faithful`'s tables are not touched.** L2, XL and XL2 make no map again there either and search with 29, 52 and 59.5
  million pairs, so the same trade is likely to win there, and on XL2 by `strict-fixed`. Not tried.

### 8. The cap

`REDRAW`, what `Objectives::run_work` reckons for a redraw, was measured before the passages were held (1 330 site pairs a cell, reckoned
1 500). With them the review found up to 1 930 (`strict-fixed`, L, seed 2299811156, a layout searched with 20 000 pairs). It is 2 000 now and
`MAX_WORK` 4 800 million for 4 000: `sod:fair` on XL2 asks for nine tenths of it as before. No map changes, only what is refused.

**Not in it:** on a layout hardly searched holding takes long on the first map too, 7 000 pairs a cell there (8.2 of 10.1 thousand
million instructions, against 0.3 of 3.4 with 13 million pairs of search). An attempt's rest is reckoned at 1 000. With the most attempts, 8, on
the largest map that is half the cap more at worst, so it is written down at `FINISH` and not priced.

### 9. The review's other finds

- **A boat's cell that nobody needs** (mended): the cell of a boat whose shipyard no start gets to was kept free even where it leads round
  a guard and was to be closed. On none of about 11 300 maps. The review's test
  `the_boat_of_a_shipyard_nobody_reaches_leads_round_no_guard`.
- **XL, `strict-fixed`, normal water, six players and one computer, template Meeting, seed 1112599242: 1 956 of 4 836 places round a guard.
  Forced:** `why` proves it, in a second. One way kept is what leads round (31 guards, summed over the seven starts). It is the settings:
  with seven players and a sea a way round stays on 6 of 18 such maps by `strict-fixed` and on 2 of 18 by `faithful`, at the preset's
  search as well as with next to none; without water on none of 36, with two or four players on none of 48.
  **So "one map in 939" holds for two players,** as 863 of those had; with seven on this template it is up to one in three.
- **One of these is not proved:** `faithful`, the same settings, seed 1112599344, 3 guards. 40 other orders of the starts find
  nothing better.
- **`Outside` at step 6** (L2, islands, AB, one player and four computers, template 6, `faithful`, 20 000 pairs of search, seed 202782336) is the
  original's own refusal (`E30-log-close3.md`: 2 of some 8 600 of its maps, 1 of 11 000 of ours). On such settings it comes to 8 of 400 maps
  with that little search, 0 of 250 with the preset's. So it comes with layouts hardly
  searched, no preset's.

### 10. `budget.sh` with callgrind (2026-12-29)

`sod:default` as it is now, `benches/rmg/budget.sh --each`, and the same with `-- --profile base:strict-fixed`, divided by
that rule's own old cost (`E30-log-kinds.md`). Millions of instructions a map, means over 15, 9, 7 and 6 maps a water:

| | S | S2 | M | M2 | L | L2 | XL | XL2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **`base:faithful`:** the original, old | 242 | 396 | 1 244 | 1 587 | 2 984 | 4 315 | 5 846 | 8 260 |
| the original today | 106 | 209 | 437 | 780 | 1 173 | 2 118 | 2 355 | 4 174 |
| ours | 494 | 780 | 2 464 | 3 153 | 6 155 | 9 264 | 11 452 | 18 781 |
| of it the search for the layout | 195 | 308 | 697 | 783 | 1 563 | 3 884 | 7 024 | 7 752 |
| **times the old cost, callgrind** | **2.04** | **1.97** | **1.98** | **1.99** | **2.06** | **2.15** | **1.96** | **2.27** |
| DynamoRIO's count of the same maps | 1.93 | 1.92 | 1.94 | 1.97 | 2.04 | 2.12 | 1.95 | 2.29 |
| with all seeds' attempts (the final table, put right) | 2.04 | 2.02 | 2.00 | 1.99 | 2.00 | 2.01 | 1.98 | 1.92 |
| **`base:strict-fixed`:** the original, old | 226 | 297 | 1 044 | 1 249 | 2 749 | 3 412 | 5 433 | 6 202 |
| the original today | 129 | 174 | 432 | 606 | 1 164 | 1 663 | 2 427 | 3 144 |
| ours | 472 | 591 | 2 103 | 2 557 | 5 698 | 8 049 | 13 070 | 11 371 |
| of it the search for the layout | 179 | 311 | 832 | 885 | 1 938 | 2 474 | 2 538 | 4 053 |
| **times the old cost, callgrind** | **2.09** | **1.99** | **2.01** | **2.05** | **2.07** | **2.36** | **2.41** | **1.83** |
| DynamoRIO's count of the same maps | 1.97 | 1.90 | 1.98 | 2.01 | 2.05 | 2.33 | 2.38 | 1.84 |
| with all seeds' attempts (the final table, put right) | 2.15 | 1.99 | 2.01 | 2.02 | 2.00 | 2.00 | 1.93 | 1.97 |

(S2's 1.90 by `strict-fixed` is reckoned from the count with 20 recounts.)

**Where the two differ, and why.**

- **On L2 and XL2 by `faithful`, on L2 and XL by `strict-fixed`** the script says 2.15 to 2.41. That is the few maps: 18 or 21 a size, and one
  made two or three times costs as much as three to six others. On these maps XL by `strict-fixed` takes 1.33 attempts, on 234 it takes 1.17. The table takes
  the attempts from all seeds, so it is what counts.
- **On S the table was wrong.** DynamoRIO counts the whole process, and 599 million of it were taken for the start; on S it is 570 to
  575 now. That is 0.1 times the old cost of S and 0.01 of XL's. Recounts are a little dearer by callgrind as well. So `faithful`'s S takes
  2.04, its S2 2.02, and they stay, as its table is final. By `strict-fixed` S keeps 10 recounts and S2 has 13 for 20 (20: 2.06). `sod:fair`'s
  prices on S and S2 are 0.1 to 0.2 too low in the table for the same reason, about six times at most.
- **One map is refused:** L by `strict-fixed`, normal water, seed 1: no start for one of the players on any of four attempts, before this
  part's changes too. The original makes it, so the script ends there; L was run a water at a time, normal water from seed 2.

### Still open

- The trade of part 7 for `faithful`'s L2, XL and XL2, and for XL2 by `strict-fixed`: a map made again out of the search for the layout.
- A few made-up small worlds (11 of 267 000 in the review, e.g. its 1274307) keep a way beside a place that the plan reaches only past
  a guard: `why` counts cells, not places.
- `benches/rmg/budget.sh` ends where a preset is refused a map the original makes (part 10). It could take the next seed and say so.
- A redraw without a forced way round a guard could be kept before a fairer one with one. One map in 939 asks for it. Not built.
