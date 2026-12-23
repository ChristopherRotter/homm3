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

About 40 cells a map get an obstacle and one or two are kept free. It costs 1.6 to 2.6 % of a run (24 maps, all sizes; "under
0.1 %" stood here and was wrong).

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

## Still to do (T5d, the large part)

On the fixed code: three to eight players; armies half and twice as strong; `sod:fair`'s moves; the ways round guards in all of
them.
