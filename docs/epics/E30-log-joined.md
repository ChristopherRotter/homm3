# E30 — log: the tries and the obstacles' search on the same maps

## E30 joined — time against fairness, one table (2026-12-22, increments 5 and 6)

Research: feature `lab` only, nothing goes into play's build. `e30/objects` (`E30-log-objects.md`), `e30/obstacles`
(`E30-log-obstacles.md`) and the cheap step 13 (`E30-log-fill.md`, `e30/joined-fill` 113b2199f) in one branch. The words:

- a **whole try**: steps 4 to 15 made again on the same layout, from the best map so far;
- a **cheap try**: a sixth of the guards' counts drawn again;
- **moves**: the obstacles' search on the kept map, after the roads and before the rivers;
- *held*: no way leads round a passage's guard (`+tight` in the obstacles' record).

The balance is the total of RMG-AIM-020 to -028 in %, lower is fairer. All with the sea rule of RMG-Q6 (`kinds=0.6,bare=1`);
the look (0 the originals' median, 1 000 their 95th percentile) is a gate at 1 000.

### What was built

- **`h3-rmg`'s `LabSearch`** (`lab/aims.rs`) in place of `LabMap::searched`: the best map with its snapshots after steps 3, 10
  and 14. A new stage `LabStage::Moves` starts from the map after the roads, with the guards' counts as they are then, and makes
  the rivers after it. `LabHooks` is what a search asks of its caller: the cost, the look, the marks of *held*, the moves.
- **The lab:** `--objects "own;search=3:1/moves:300/counts:30,gate,tight"`. A way that goes on from another way's
  stages starts from that one's map, so the 24 cells of the first table cost little more than the dearest.
- **The join is right:** on 11 cases the maps of `moves:300` and `tight` have the totals and looks of `--obstacles`' `plain+search`,
  `plain+tight` and both, 44 of 44. The tries' rows are `e30/objects`' to the last digit (297 of 297). With the cheap step 13
  the rows of the finished sweeps are the same, 68 of 68.

### The table

99 tuned cases (`--players 2 --seeds 5 --from 4 --every 30`) / 99 fresh ones (`--seeds 6 --from 17 --every 36`), each with
`--work 0.5 --tries 1 --variants drawn+all --tune kinds=0.6,bare=1 --judge ref.txt,scale.txt`. The parts of a mix are in the order they
run. *Other armies*: the mean total where armies grow by 70, 85, 120 and 140 % of `Fairness`' pace.

**The price** is the whole custom run in the original's, the mean of six cases (S, M, M two levels, L, XL, XL two levels),
callgrind. *Before*: both with the old step 13, then with a whole draw's fill at a half and a quarter, as asked before
`e30/fill` was done. *Now*: with `e30/fill`, by the original's old cost (the range over the six cases) and by its new one.

| the mix | balance | other armies | look: median, above 1 000 | before | ½ | ¼ | **now, by the old cost** | now, by the new |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 23.3 / 23.3 | 23.0 / 23.0 | 0, 2 % / 72, 12 % | 1.0 | | | 0.4 | 1.0 |
| `drawn+all` | 21.3 / 21.3 | 21.1 / 21.2 | 102, 8 % / 173, 13 % | 1.8 | 1.4 | 1.2 | 1.1 (0.7–1.6) | 2.8 |
| 10 cheap | 18.7 / 18.6 | 19.0 / 19.7 | the same | 1.9 | 1.5 | 1.3 | 1.2 (0.8–1.8) | 3.1 |
| 30 cheap | 16.6 / 16.6 | 17.9 / 18.6 | the same | 2.2 | 1.8 | 1.6 | 1.5 (1.1–2.2) | 3.9 |
| 100 cheap | 14.6 / 14.9 | 17.1 / 17.7 | the same | 3.1 | 2.7 | 2.6 | 2.5 (1.8–3.6) | 6.6 |
| 300 moves | 17.8 / 19.3 | 18.1 / 19.8 | 107, 8 % / 213, 13 % | 2.8 | 2.5 | 2.3 | 1.4 (1.1–1.8) | 3.8 |
| 100 moves, 30 cheap | 14.3 / 16.7 | 16.7 / 18.6 | 103, 8 % / 173, 13 % | 2.5 | 2.1 | 2.0 | 1.6 (1.2–2.3) | 4.3 |
| 300 moves, 30 cheap | 13.5 / 15.7 | 15.8 / 17.8 | 107, 8 % / 213, 13 % | 3.2 | 2.9 | 2.7 | 1.9 (1.3–2.4) | 5.0 |
| 30 cheap, 300 moves | 14.2 / 14.9 | 15.9 / 17.2 | 96, 8 % / 213, 13 % | 3.2 | 2.9 | 2.7 | 1.9 (1.3–2.4) | 5.0 |
| 300 moves, 100 cheap | 12.0 / 14.2 | 15.1 / 16.6 | 107, 8 % / 213, 13 % | 4.2 | 3.8 | 3.6 | 2.9 (1.9–3.8) | 7.7 |
| 100 cheap, 300 moves | 12.8 / | 15.3 / | 96, 8 % / | 4.2 | 3.8 | 3.6 | 2.9 (1.9–3.8) | 7.7 |
| 1 whole | 16.2 / | 16.5 / | 111, 5 % / | 2.9 | 2.2 | 1.8 | 1.5 (1.0–2.5) | 3.9 |
| 1 whole, 10 cheap | 13.3 / 15.3 | 15.1 / 16.9 | 111, 5 % / 116, 11 % | 3.0 | 2.3 | 1.9 | 1.7 (1.1–2.7) | 4.3 |
| **1 whole, 30 cheap** | **11.4 / 13.6** | 14.3 / 15.8 | 111, 5 % / 116, 11 % | 3.3 | 2.6 | 2.2 | **2.0** (1.4–3.1) | 5.1 |
| 1 whole, 100 cheap | 10.4 / | 13.7 / | 111, 5 % / | 4.3 | 3.5 | 3.2 | 3.0 (2.2–4.5) | 7.8 |
| 1 whole, 300 moves | 13.3 / | 14.3 / | 88, 5 % / | 4.0 | 3.2 | 2.9 | 1.9 (1.4–2.7) | 4.9 |
| 1 whole, 100 moves, 30 cheap | 10.8 / 12.9 | 13.7 / 15.0 | 93, 5 % / 121, 11 % | 3.7 | 2.9 | 2.6 | 2.1 (1.6–3.2) | 5.4 |
| **1 whole, 300 moves, 30 cheap** | **9.9 / 11.7** | 13.0 / 14.1 | 88, 5 % / 178, 11 % | 4.4 | 3.6 | 3.3 | **2.3** (1.7–3.3) | 6.1 |
| 1 whole, 30 cheap, 300 moves | 10.0 / | 13.2 / | 88, 5 % / | 4.4 | 3.6 | 3.3 | 2.3 (1.7–3.3) | 6.1 |
| 1 whole, 300 moves, 100 cheap | 9.2 / 10.5 | 12.6 / 13.9 | 88, 5 % / 178, 11 % | 5.3 | 4.6 | 4.2 | 3.3 (2.3–4.7) | 8.8 |
| 1 whole, 100 cheap, 300 moves | 9.3 / | 12.7 / | 120, 5 % / | 5.3 | 4.6 | 4.2 | 3.3 (2.3–4.7) | 8.8 |
| 3 whole | 12.4 / | 13.9 / | 137, 4 % / | 5.2 | 3.7 | 3.0 | 2.4 (1.6–4.3) | 6.2 |
| 3 whole, 10 cheap | 10.4 / 12.0 | 12.9 / 14.3 | 137, 4 % / 84, 9 % | 5.3 | 3.9 | 3.2 | 2.6 (1.7–4.5) | 6.6 |
| 3 whole, 30 cheap | 9.3 / 10.6 | 12.4 / 13.5 | 137, 4 % / 84, 9 % | 5.6 | 4.2 | 3.4 | 2.9 (2.1–4.9) | 7.4 |
| 3 whole, 100 cheap | 8.2 / 9.6 | 12.0 / 13.0 | 137, 4 % / 84, 9 % | 6.6 | 5.1 | 4.4 | 3.9 (2.8–6.3) | 10.1 |
| 3 whole, 300 moves | 10.8 / | 12.9 / | 137, 3 % / | 6.3 | 4.8 | 4.1 | 2.8 (2.1–4.5) | 7.2 |
| **3 whole, 300 moves, 30 cheap** | **8.4 / 9.5** | 12.1 / 12.5 | 137, 3 % / 95, 9 % | 6.7 | 5.2 | 4.5 | **3.2** (2.3–5.1) | 8.4 |
| 3 whole, 30 cheap, 300 moves | 8.5 / | 11.9 / | 137, 3 % / | 6.7 | 5.2 | 4.5 | 3.2 (2.3–5.1) | 8.4 |
| 3 whole, 300 moves, 100 cheap | 7.6 / 8.6 | 11.3 / 12.5 | 137, 3 % / 95, 9 % | 7.6 | 6.2 | 5.4 | 4.2 (2.9–6.5) | 11.1 |
| 3 whole, 100 cheap, 300 moves | 7.7 / | 11.6 / | 145, 3 % / | 7.6 | 6.2 | 5.4 | 4.2 (2.9–6.5) | 11.1 |
| 5 whole, 30 cheap | 8.3 / 10.2 | 11.4 / 12.9 | 158, 3 % / 116, 9 % | 7.9 | 5.7 | 4.6 | 3.8 (2.7–6.6) | 9.7 |
| 5 whole, 300 moves, 30 cheap | 7.6 / 8.9 | 11.2 / 12.1 | 137, 3 % / 133, 9 % | 9.0 | 6.8 | 5.7 | 4.1 (3.0–6.8) | 10.7 |
| 10 whole, 30 cheap | 7.1 / 8.3 | 10.0 / 11.4 | 132, 3 % / 160, 7 % | 13.7 | 9.7 | 7.6 | 6.1 (4.2–11.1) | 15.4 |
| **10 whole, 300 moves, 30 cheap** | **6.7 / 7.5** | 10.0 / 10.8 | 117, 3 % / 164, 7 % | 14.7 | 10.7 | 8.7 | **6.4** (4.8–11.3) | 16.5 |
| `drawn+all`, *held* | 21.7 / 21.9 | 21.4 / 21.5 | 107, 7 % / 199, 14 % | 1.8 | 1.4 | 1.3 | 1.1 (0.7–1.7) | 2.9 |
| 1 whole, 30 cheap, *held* | 11.9 / 14.2 | 14.5 / 16.1 | 88, 4 % / 179, 11 % | 3.4 | 2.7 | 2.3 | 2.1 (1.5–3.3) | 5.3 |
| 1 whole, 100 moves, 30 cheap, *held* | / 13.6 | / 15.1 | / 125, 11 % | 3.8 | 3.0 | 2.7 | 2.2 (1.7–3.3) | 5.7 |
| 1 whole, 300 moves, 30 cheap, *held* | 10.8 / | 13.3 / | 88, 4 % / | 4.5 | 3.7 | 3.4 | 2.4 (1.7–3.4) | 6.4 |
| 3 whole, 100 cheap, *held* | 8.2 / 9.8 | 11.7 / 12.5 | 88, 3 % / 111, 7 % | 6.8 | 5.3 | 4.6 | 4.1 (3.0–6.6) | 10.6 |
| 3 whole, 300 moves, 100 cheap, *held* | 7.7 / 8.9 | 11.0 / 12.1 | 88, 3 % / 114, 7 % | 7.8 | 6.4 | 5.6 | 4.4 (3.1–6.8) | 11.7 |

### What the numbers say

The paired differences, tuned / fresh, 99 maps each:

| step | balance | by other armies | in the original's old cost, now |
|---|---:|---:|---:|
| 30 cheap tries on the one map | −4.7 ± 0.5 / −4.6 ± 0.6 | −3.2 / −2.6 | 0.4 |
| 1 whole try more | −5.2 ± 1.1 / −3.1 ± 0.8 | −3.6 / −2.8 | 0.5 |
| then 300 moves | −1.5 ± 0.5 / −1.9 ± 0.4 | −1.3 / −1.7 | 0.3 |
| 100 moves in place of the 300 | −0.6 ± 0.4 / −0.7 ± 0.2 | −0.7 / −0.8 | 0.1 |
| or 2 whole tries more | −2.1 ± 0.6 / −2.9 ± 0.6 | −2.0 / −2.3 | 0.9 |
| 300 moves after 3 whole, 30 cheap | −0.8 ± 0.3 / −1.2 ± 0.2 | −0.2 / −1.1 | 0.3 |
| 300 moves after 10 whole, 30 cheap | −0.5 ± 0.1 / −0.9 ± 0.2 | 0.0 / −0.6 | 0.3 |

- **The two add up, the search less the more tries there were:** 3.6 (fresh 2.0) alone, 1.5 to 1.9 after one whole try, about 1
  after three. It never gets worthless.
- **Now the search is the cheaper point** once one whole try and the 30 cheap ones are there: about 5 points for the
  original's old cost, two more whole tries about 3. Before `e30/fill` it was not: growing obstacles was
  23 to 85 % of it, most on S, where 300 moves cost 3.8 of the original's runs.
- **The order does not matter.** Moves before or after the cheap tries differ by −0.7 ± 0.5 on the tuned and +0.8 ± 0.4 on
  the fresh cases without a whole try, by 0.0 to 0.2 (tuned) with some. The moves first is as good and lets the
  cheap tries judge the final ways.
- **More than 30 cheap tries are a bad buy now:** 70 more win 1 point for a whole run of the original's old cost.
- **Holding the passages' guards costs no balance** (−0.0 to +0.8, every one within twice its error) and 0.1 to 0.2 of a run. It is a
  question of play, not of time.
- **The look** stays the original's: whole tries under the gate lower the share above 1 000 from 8 to 3 % (fresh 13 to
  7 %), the moves do not raise it.
- **20.9 / 22.1 against 21.3 / 21.3:** not only the fresh sets' difference. `--obstacles` wrote the layout of a map meant dry without
  the sea rule's smaller zones, so 17 of the 99 tuned maps (all with normal water) kept a sea they should not have. The other 82 were
  equal. Mended here (`obstacles.rs`, `Maker::sea`); its record's sea-rule rows have the fault, its gains hold.

**By size** (tuned / fresh; now, by the old cost):

| | S | M | L | XL |
|---|---:|---:|---:|---:|
| `drawn+all` | 21.2 / 16.2 | 21.0 / 21.3 | 20.4 / 24.9 | 23.3 / 23.1 |
| 1 whole, 300 moves, 30 cheap | 11.1 / 9.9 | 7.4 / 10.2 | 9.0 / 12.8 | 14.4 / 15.3 |
| 3 whole, 300 moves, 30 cheap | 10.1 / 8.2 | 6.8 / 8.0 | 7.2 / 11.2 | 10.8 / 11.7 |

### The price in parts

Million instructions, before / now; the cases `--players 2 --seeds 5 --every 100000 --from` 4, 844, 1204, 1894, 2434, 2764:

| | S | M | M, two levels | L | XL | XL, two levels |
|---|---:|---:|---:|---:|---:|---:|
| the original's run | 305 / 76 | 1 264 / 477 | 1 529 / 653 | 2 650 / 1 119 | 6 792 / 2 133 | 7 128 / 3 829 |
| `drawn+all`'s run | 438 / 209 | 1 778 / 1 090 | 3 339 / 1 967 | 4 495 / 2 763 | 11 507 / 6 466 | 15 026 / 11 482 |
| a whole try | 356 / 93 | 1 263 / 410 | 2 096 / 775 | 2 660 / 981 | 6 924 / 2 349 | 9 629 / 6 320 |
| 300 moves | 1 164 / 240 | 1 132 / 439 | 1 041 / 526 | 1 420 / 801 | 1 577 / 681 | 1 644 / 1 296 |
| a cheap try | 4 / 5 | 15 / 17 | 22 / 24 | 37 / 37 | 52 / 58 | 137 / 144 |
| *held*, a map | 15 | 58 | 83 | 130 | 213 | 563 |

- One case a size, so a size's own multiple is rough. A second case each had 300 moves at 983, 1 471, 1 556, 1 975, 2 808 and
  1 564 before.
- The runs' first lines are `E30-log-fill.md`'s, checked by the differences of the runs here. L alone is other: the earlier tables had that
  map without the sea rule, which makes it dry.
- `E30-log-obstacles.md` has 17 % of a run for 300 moves on case 1204; with its own driver I measure 1.0 G before, 30 %.
- *½* and *¼* scale the fill of whole draws only. The search grows by the same score, so it gained as well.
- The look's judge is not in the price: it needs the reference's floats and stays in the lab.
- The layout's search is the lab's (`work 0.5`), 136 to 3 956 M; the port's work is set apart from it (RMG-Q6).

### Three and four players

21 cases (`--players 3`, 11, and `--players 4`, 10, `--seeds 6 --from 5 --every 252`), balance (other armies), look above 1 000:

| the mix | 3 players | 4 players | both | other armies | above 1 000 |
|---|---:|---:|---:|---:|---:|
| `drawn+all` | 35.0 | 36.1 | 35.5 | 34.8 | 14 % |
| 30 cheap | 29.6 | 30.5 | 30.0 | 30.7 | 14 % |
| 1 whole, 30 cheap | 25.3 | 25.8 | 25.5 | 27.0 | 10 % |
| 3 whole, 30 cheap | 19.8 | 22.5 | 21.1 | 23.3 | 0 % |
| **3 whole, 300 moves, 30 cheap** | 20.0 | 21.1 | 20.5 | 22.9 | 0 % |
| 3 whole, 300 moves, 100 cheap | 17.8 | 20.1 | 18.9 | 22.1 | 0 % |
| 5 whole, 300 moves, 30 cheap | 19.2 | 16.8 | 18.1 | 21.1 | 0 % |
| **10 whole, 300 moves, 30 cheap** | 15.9 | 16.0 | 16.0 | 19.7 | 0 % |

The order of the mixes is the two players'. The search wins less (0.6 to 1.4), whole tries more. The measure compares the best start with the
worst, so more starts stand higher at the same quality.

### What was checked

- `cargo fmt`, clippy with and without `lab`, `check-arch`, `check-rules`, `check-stubs`, `check-docs`; the tests of `h3-rmg` (@@A@@,
  with `lab` @@B@@) and `h3-pack-rmg` (@@C@@, the oracle's digests among them). `RMG_GENERATOR_VERSION` stays 2.
- Not run: the coverage, the scoped verify, `bench-check` (its baselines wait for `e30/fill`'s change).

### Agent decisions (change freely)

- The search draws by `--obstacles`' seed, 300 moves with its own defaults (no heat, half of the moves by a guard).
- A stage's seeds follow its place in the way, as in `E30-log-objects.md`, so its rows stay. Two orders therefore draw other cheap tries.
- 5 and 10 whole tries were added when `e30/fill` made them payable, 100 moves because 300 were dear on S.
- *Held* is read off a finished first map and the steps from 11 on are made again; the price counts the reading alone, as a port reads the
  plan (`E30-log-obstacles.md`, section 6).
- `Travels::planned` and `unguarded` go by `TravelFrame`; `Land::new` takes what is walked over.

### Traps

- **A search on the kept map starts from the map before the rivers.** The guards' counts were drawn on the finished one: carry them back
  (`LabMap::count_as`), or the cheap tries before it are lost.
- A layout is written with its problem's sea: without it a map meant dry gets the zones of a wet one, and no check says so.
- `sed` with a way's name in it breaks on its slashes, and callgrind's rows of that way go missing without a word.

### Open points

- Moves by the map's size: 300 cost 0.8 of the original's old run on S and 0.1 on XL. 100 on S and 600 on XL is my guess, not measured.
- A cheaper cheap try (only guards somebody waits for, only the ways behind them; `E30-log-objects.md`, section 6): 30 of them now cost nearly
  as much as a whole try.
- The search inside every whole try, before its map is judged: not tried, 0.3 a try.

### Recommendation

**Increment 6 first, increment 5 right after it,** with step 13's cheap fill before both. By the original's old cost:

| about | the mix | balance, 21.3 / 21.3 without |
|---|---|---:|
| 2 times | 1 whole, 300 moves, 30 cheap (2.3; without the moves 2.0 and 11.4 / 13.6) | 9.9 / 11.7 |
| 3 times | 3 whole, 300 moves, 30 cheap (3.2) | 8.4 / 9.5 |
| 6 times | 10 whole, 300 moves, 30 cheap (6.4) | 6.7 / 7.5 |

- The tries bring 8 to 10 of the 10 to 11 points at two times and are the smaller port: the steps called again from a kept state, all
  integers, already in `h3-rmg`. The search alone brings 2 to 4 and needs `Crossing`, `ObstacleFill` and 300 lines out of the lab.
- The search needs the tries' machinery (the kept map after step 14), not the other way round.
- `obstacles` was right to ask for the second place. My reason for the other order was the fill's price, which `e30/fill` has
  settled.
- The passages' guards held (`+tight`) goes with increment 5: free, and hardly a way round one is left.

### The question for the user

**How much time may fairness take?** A custom map now costs 1.1 times what the original's cost before step 13 got cheaper, and has 21 %
unfairness (the original 23 %). Times below are by that old cost; by the original's new one they are 2.6 times as high.

- **A: twice the time** (2.3; small maps to XL 1.7 to 3.3): about 11.
- **B: three times** (3.2; 2.3 to 5.1): about 9.
- **C: six times** (6.4; 4.8 to 11.3): about 7.
- No tries: 1.1 times, 21.

**My pick: A for every custom map, and C as a setting "fair" that a player switches on.** A stays near the limit that was agreed and takes
half of the unfairness away; from A to C the time goes up by four of the original's runs for 3 to 4 points. If the limit is tied to the original's
new cost instead (E30-log-fill.md), today's custom map is past it already (2.8), and no try fits.
