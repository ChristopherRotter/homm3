# E30 — log: obstacles that hold the passages and make a map fairer

Increment 5 (E30 decision 24), branch `e30/thicket` from `e30/inc4` (7138bf980). What was tried before is in
`E30-log-obstacles.md` (the lab), `E30-log-fill.md` and `E30-log-flood.md` (what made it cheap). Both parts are in the custom
generator only. The original's maps are the same to the bit.

## T5b — the guards between zones hold (2026-12-22, -23; RMG-AIM-060)

Step 6 guards every passage between two zones and leaves the cells beside its ways to chance. Where step 13 leaves
those open, a hero walks round the guard. `thicket::hold` settles the plan before step 13 draws (`passages_hold` in the
preset, `--passages hold|chance`; on in `sod:default`):

1. A place the plan's ways do not lead to, but could over cells left to chance, gets the shortest such way kept free.
2. The plan's ways fall into realms: within one, all is reached past no guard. A step from one into another stays only if
   the plan's own ways lead there too past no other guard. Else one of its two cells gets an obstacle.

### What it does

93 cases (all numbers of players, every 31st), the same seeds:

| | total | maps with a way round a guard | ways round, of all ways to a place | cut off | look: median | above 1,000 |
|---|---:|---:|---:|---:|---:|---:|
| original | 26.5 | 80.6 % | 18.2 % | 0 | 12 | 3.2 % |
| custom, before | 23.2 | 75.3 % | 14.9 % | 0 | 12 | 1.1 % |
| custom, held | 22.7 | **0 %** | **0 %** | 0 | 89 | 1.1 % |

About 40 cells a map get an obstacle and one or two are kept free. It costs under 0.1 % of a run.

### What is left, and why

- **One of 323 fresh maps** (0.3 %), one of 72 small maps without a layout search. There the plan itself leaves a part of the
  map to chance. The way kept free to it joins two realms. Closing it would cut the part off.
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

## Still to do (T5d)

The numbers with the tries merged: two players, then three to eight; armies half and twice as strong; how many moves each
size is worth beside more tries.
