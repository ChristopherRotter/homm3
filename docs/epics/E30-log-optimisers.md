# E30 — log: the search for a layout, compared (T3a)

## T3a — optimisers and symmetric layouts (2026-12-22, increment 3)

- **Built,** in the lab alone (`crates/h3-pack-rmg/examples/lab/`), two variants and what they need:
  - `drawn` (`search.rs`): several starts by an energy of discs and crossings (`embed.rs`), each
    annealed on the model with its cells kept from move to move (`fast.rs`), then small moves judged by
    the map step 2 draws (`drawn.rs`), the better half kept round by round.
  - `symmetric`: the same among the layouts a motion of the map takes onto themselves, the players'
    start zones onto one another (`symmetry.rs`); how alike the players are served is measured in
    `fair.rs`.
  - `h3-rmg` behind its feature `lab` (`src/lab.rs`): `LabProbe`, step 2 on a layout from a copy of the
    original's stream, with islands step 3's coasts too, and `LabHalf`, the state between its levels.
    For it `partition` runs over `partition_level`, step 1's end is `terrains`, step 3's start `shapes`:
    calls moved, nothing else.
  - New options: `--fast` (stop after step 2 and measure there), `--charge` (the tries after the first
    pay for their steps 3 to 6), `--only`, `--salt`, `--dump`.

- **What the search gains,** two players, every second case (296), `--work 0.5`, one outer try, measured
  after step 2, the sea at weight 1, T2a's final sea (f1f530647); each row run twice with different
  random draws (`--salt 0`, `--salt 1`):

  | search | one level | two levels | all |
  |---|---:|---:|---:|
  | as T2d ported it, in the lab's floats | 4.72, 4.66 | 6.27, 6.17 | 5.46, 5.38 |
  | the same, the starts by `embed` | 4.67, 4.78 | 5.64, 5.60 | 5.13, 5.17 |
  | the same, two levels drawn one at a time, soft misses, no factor moves (`drawn`) | 4.67, 4.77 | 5.26, 5.40 | 4.95, 5.07 |

  `lab --fast --variants drawn --players 2 --every 2 --work 0.5`; the first row adds `--tune
  embed=0,safe_border=6,safe_ground=100,soft=0,above=0,scaled=0.1,scaling=0.1`, the second the same without
  `embed=0`; the third row pays 1.3 times a half draw's price, as it costs. One level gains nothing: the
  runs differ by as much. The rows are the lab's search with T2d's settings, not T2d's integers. An earlier
  message of this worker gave the first two rows as 5.59, 5.53 and 5.27: those runs also gave every zone at
  least 100 cells (`--tune floor` was then two options), and are void.

- **The ranking,** measured after step 6, `--work 0.5`: `original`, `drawn` and `symmetric` with one try,
  `hybrid` with its four tries, whose steps 3 to 6 come on top. One run each.

  Two players, every template (592 cases):

  | variant | maps | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
  | the original | 591 | 15.0 | 13.1 | 64 | 11.3 | 21.2 | 44.1 | 18.1 | 33.0 | 10.1 | 53.5 |
  | `hybrid` | 592 | 7.0 | 6.4 | 20 | 2.0 | 11.9 | 25.7 | 13.3 | 12.6 | 9.1 | 20.3 |
  | `symmetric` | 592 | 6.1 | 5.6 | 17 | 1.7 | 9.0 | 19.2 | 13.9 | 16.4 | 10.4 | 16.6 |
  | **`drawn`** | 592 | **5.3** | 4.8 | 13 | 1.3 | 8.1 | 17.3 | 12.9 | 9.0 | 9.4 | 14.8 |

  Every player count, each third case (215):

  | variant | maps | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea |
  |---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
  | the original | 214 | 15.2 | 13.3 | 66 | 10.9 | 22.5 | 45.4 | 18.2 | 32.8 | 10.4 | 53.6 |
  | `hybrid` | 215 | 7.1 | 6.5 | 19 | 1.7 | 12.4 | 26.9 | 13.6 | 12.0 | 9.7 | 19.5 |
  | `symmetric` | 215 | 6.2 | 5.6 | 14 | 1.3 | 9.3 | 19.6 | 14.1 | 16.9 | 10.7 | 16.8 |
  | **`drawn`** | 215 | **5.4** | 5.0 | 13 | 1.3 | 8.5 | 18.5 | 13.0 | 9.1 | 9.7 | 14.2 |

  The original loses one map at step 6 (case 141). By settings and by template, two players: `cost`, and
  the maps with a teleport in %. A template's 4 to 22 maps are a guide, no ranking.

  | | original | `hybrid` | `drawn` | `symmetric` |
  |---|---:|---:|---:|---:|
  | none, 1 | 14.6 (70) | 6.4 (16) | 4.6 (14) | 5.3 (17) |
  | none, 2 | 15.2 (55) | 7.1 (30) | 4.6 (6) | 6.3 (15) |
  | normal, 1 | 17.7 (75) | 8.7 (16) | 6.6 (19) | 7.0 (20) |
  | normal, 2 | 17.1 (49) | 8.5 (26) | 5.7 (11) | 7.0 (15) |
  | islands, 1 | 12.0 (71) | 4.2 (13) | 4.0 (15) | 4.2 (14) |
  | islands, 2 | 14.3 (63) | 8.1 (24) | 6.4 (12) | 7.5 (23) |
  | S, 1 | 15.2 (67) | 7.5 (11) | 5.9 (16) | 6.2 (11) |
  | S, 2 | 14.1 (34) | 8.3 (27) | 5.4 (4) | 7.2 (9) |
  | M, 1 | 14.8 (66) | 5.4 (6) | 3.9 (8) | 4.2 (5) |
  | M, 2 | 14.3 (52) | 6.9 (16) | 4.7 (2) | 6.4 (9) |
  | L, 1 | 13.6 (75) | 6.3 (19) | 5.3 (16) | 5.8 (26) |
  | L, 2 | 17.4 (78) | 8.8 (35) | 6.7 (25) | 7.3 (31) |
  | XL, 1 | 14.7 (81) | 6.3 (26) | 5.3 (26) | 6.0 (28) |
  | XL, 2 | 19.0 (78) | 8.7 (45) | 6.8 (20) | 7.6 (40) |

  | template | maps | original | `hybrid` | `drawn` | `symmetric` |
  |---|---:|---:|---:|---:|---:|
  | Small Ring | 7 | 8.3 (14) | 5.4 (0) | 3.2 (0) | 5.4 (0) |
  | Ring | 17 | 8.3 (12) | 3.9 (0) | 2.7 (0) | 3.2 (0) |
  | Dragons | 13 | 18.0 (92) | 14.8 (100) | 12.3 (62) | 12.6 (62) |
  | Ready or Not | 17 | 20.3 (88) | 10.2 (12) | 8.4 (12) | 8.7 (18) |
  | Worlds at War | 13 | 19.6 (100) | 9.1 (23) | 7.4 (15) | 9.7 (54) |
  | Meeting in Muzgob | 10 | 20.1 (70) | 10.0 (10) | 9.3 (0) | 11.0 (40) |
  | Newcomers | 13 | 14.3 (23) | 6.7 (8) | 4.8 (0) | 12.0 (69) |
  | Dwarven Tunnels | 13 | 20.0 (92) | 8.7 (54) | 5.8 (23) | 5.6 (15) |
  | 2SM2a | 7 | 11.0 (0) | 5.1 (0) | 3.4 (0) | 5.0 (14) |
  | 2SM2b | 14 | 9.3 (14) | 5.4 (0) | 3.6 (0) | 4.8 (7) |
  | 2SM2b(2) | 14 | 9.8 (21) | 5.3 (0) | 4.4 (7) | 4.5 (7) |
  | 2SM2c | 7 | 15.1 (71) | 9.6 (57) | 6.5 (43) | 6.9 (57) |
  | 2SM4d | 22 | 13.6 (73) | 6.0 (9) | 5.3 (14) | 5.7 (14) |
  | 2SM4d(2) | 15 | 13.2 (87) | 4.8 (0) | 3.4 (0) | 4.2 (0) |
  | 2SM4d(3) | 15 | 15.1 (93) | 5.3 (13) | 3.6 (7) | 4.3 (7) |
  | 2SM2f | 17 | 12.5 (35) | 4.6 (0) | 3.4 (0) | 3.2 (0) |
  | 2SM2f(2) | 17 | 12.8 (24) | 5.6 (0) | 3.4 (0) | 3.5 (0) |
  | 2SM2h | 14 | 12.0 (64) | 5.3 (7) | 3.8 (0) | 4.7 (0) |
  | 2SM2h(2) | 14 | 10.6 (64) | 6.1 (14) | 4.0 (14) | 5.1 (0) |
  | 2SM2i | 14 | 9.2 (0) | 4.4 (0) | 3.4 (7) | 3.4 (0) |
  | 2SM2i(2) | 14 | 9.9 (14) | 5.0 (0) | 3.4 (0) | 4.4 (0) |
  | 2SM0k | 14 | 14.3 (71) | 7.6 (7) | 5.2 (0) | 9.1 (14) |
  | 4SM0d | 22 | 14.3 (73) | 6.1 (5) | 4.0 (0) | 4.8 (5) |
  | 4SM4e | 13 | 15.2 (85) | 6.2 (23) | 4.0 (0) | 4.3 (0) |
  | 4SM4e(2) | 10 | 17.2 (90) | 6.3 (20) | 4.3 (0) | 5.2 (0) |
  | 4SM0f | 11 | 11.6 (27) | 6.2 (9) | 4.7 (0) | 4.8 (0) |
  | 4SM0g | 11 | 17.0 (91) | 6.2 (9) | 4.6 (9) | 4.5 (0) |
  | 4SM3i | 13 | 14.1 (46) | 5.4 (0) | 3.5 (0) | 3.6 (0) |
  | 6SM0b | 10 | 15.5 (100) | 5.9 (30) | 3.9 (0) | 4.9 (10) |
  | 6SM0d | 14 | 10.7 (21) | 5.6 (0) | 4.3 (0) | 4.4 (0) |
  | 6SM0e | 7 | 16.4 (86) | 6.2 (29) | 4.5 (14) | 4.5 (0) |
  | 8SM0c | 10 | 21.4 (100) | 9.1 (90) | 7.2 (60) | 7.4 (70) |
  | 8SM0f | 10 | 19.4 (70) | 8.3 (10) | 6.4 (10) | 7.2 (10) |
  | 3SM3d | 7 | 18.2 (86) | 7.8 (0) | 7.0 (14) | 6.7 (0) |
  | 8MM6 | 13 | 22.2 (100) | 10.6 (85) | 7.8 (38) | 8.3 (69) |
  | 4MM2h | 4 | 11.5 (25) | 4.0 (0) | 3.2 (0) | 3.3 (0) |
  | 8MM0b | 10 | 17.3 (100) | 6.7 (30) | 4.1 (0) | 7.7 (10) |
  | 8MM0e | 7 | 16.5 (100) | 7.4 (0) | 5.4 (0) | 6.7 (0) |
  | 6LM10 | 10 | 25.7 (100) | 16.5 (100) | 15.5 (100) | 14.3 (100) |
  | 6LM10 | 10 | 25.2 (100) | 14.9 (100) | 13.0 (80) | 12.1 (80) |
  | 8XM12 | 7 | 21.2 (100) | 5.8 (14) | 4.2 (0) | 4.2 (14) |
  | 8XM8 | 10 | 25.2 (100) | 12.8 (90) | 10.5 (90) | 10.7 (100) |
  | 3SB0b | 14 | 14.1 (50) | 5.7 (0) | 4.0 (0) | 4.5 (0) |
  | 3SB0c | 10 | 15.7 (100) | 6.0 (20) | 3.7 (0) | 4.5 (10) |
  | 5SB0a | 14 | 15.1 (71) | 6.6 (14) | 5.7 (14) | 4.9 (7) |
  | 5SB0b | 14 | 14.4 (86) | 8.2 (71) | 5.5 (36) | 9.0 (36) |
  | 7SB0b | 17 | 14.0 (76) | 6.2 (6) | 4.5 (6) | 6.8 (0) |
  | 7SB0c | 13 | 11.5 (46) | 5.2 (0) | 4.0 (0) | 3.9 (0) |

  `lab --players 2 --templates --work 0.5 --variants original,drawn,symmetric`, the same with `--tries 4
  --variants hybrid`; both again with `--every 3` and without `--players` and `--templates`.

- **The outer tries at equal whole cost** (`--charge`; two players, measured after step 6: `--every 2` with
  `--salt 0` and `1`; one and two tries once more on all 592 cases with `--salt 2`, the third number). Steps
  3 to 6 of every try after the first are paid out of the same `--work 0.5`. Counted in instructions
  (callgrind, two cases a setting, 135 of them a pair), they take of that budget 11 to 24 % without water,
  14 to 32 % with normal water, and with islands 24 to 37 % on S to L, 83 % on one-level XL and 49 % on
  two-level XL.

  | size, levels | maps | 1 try | 2 tries | 4 tries | 2 less 1, 592 cases |
  |---|---:|---:|---:|---:|---:|
  | S, 1 | 32; 63 | 5.8, 6.1; 5.8 | 5.2, 5.3; 5.7 | 8.4, 8.0 | −0.06 ± 0.37 |
  | S, 2 | 38; 77 | 5.7, 5.8; 5.5 | 5.8, 6.0; 5.7 | 8.3, 8.2 | +0.24 ± 0.14 |
  | M, 1 | 49; 98 | 3.7, 3.7; 3.8 | 3.8, 3.7; 3.9 | 8.3, 8.2 | +0.06 ± 0.07 |
  | M, 2 | 55; 109 | 4.7, 5.0; 4.9 | 5.2, 5.0; 5.1 | 6.2, 6.1 | +0.19 ± 0.09 |
  | L, 1 | 40; 81 | 5.7, 5.6; 5.4 | 6.1, 5.9; 5.6 | 11.6, 11.5 | +0.16 ± 0.16 |
  | L, 2 | 28; 55 | 6.4, 6.2; 6.6 | 6.7, 7.0; 7.3 | 16.5, 15.2 | +0.69 ± 0.17 |
  | XL, 1 | 34; 69 | 5.6, 5.7; 5.5 | 6.7, 6.9; 6.2 | 17.0, 17.6 | +0.72 ± 0.24 |
  | XL, 2 | 20; 40 | 6.4, 6.5; 6.8 | 6.8, 6.8; 7.3 | 16.5, 16.8 | +0.54 ± 0.22 |
  | all | 296; 592 | 5.3, 5.4; 5.3 | 5.6, 5.6; 5.6 | 10.7, 10.6 | +0.27 ± 0.06 |

  The last column is the mean of the differences case by case and its standard error. On the half sample
  two tries looked better on one-level S (by 0.7 ± 0.3, the one size of eight); on all cases with other
  draws that was gone. With four tries some islands have no budget left for the search at all (three times
  37 % on one-level M, 83 % on XL); without islands four cost 7.2 against 5.4 and 5.6 with one.
  **One split for every map size: one outer try.** The inner starts stay four, half of the work for the
  drawn maps. Not measured: tries at a larger budget than 0.5.

- **How far from the best:** the same search with 10 and 50 times the work (`--fast --every 6`, 99 cases,
  two players, one run each). It is no proof of the best, so what is left at 50 times is the most that the
  template, the model of the start and step 2 can be to blame for.

  | group | maps | `--work 0.5` | 5 | 25 |
  |---|---:|---:|---:|---:|
  | all | 99 | 4.9 | 3.9 | 3.4 |
  | one level | 52 | 4.5 | 3.5 | 3.1 |
  | two levels | 47 | 5.3 | 4.2 | 3.7 |
  | equal bases | 82 | 4.1 | 3.3 | 2.9 |
  | unequal bases | 17 | 8.6 | 6.8 | 5.7 |
  | dense templates, one level | 28 | 12.3 | 9.6 | 8.8 |
  | dense templates, two levels | 38 | 9.3 | 6.6 | 5.7 |

  The dense templates (Dragons, 8SM0c, both 6LM10, 8XM8, 8MM6) are a run of their own, all their 66 cases.
  - About a third of the cost is the search's (28 to 39 %) in every group; the curve still falls at 50
    times, so it is a third at least. The other templates reach 2.4 on one level and 3.3 on two.
  - `size` and `worst_size` carry it: together 2.3 of the 4.9, 1.2 of the 3.4. `spread` and `no_zone` hardly
    move (1.55 to 1.44): the shape of Voronoi cells and the ground step 2 gives no zone. That is 40 % of
    what is left, and longer search does not get at it.
  - 8SM0c on one level does not get rid of its teleports: `teleports` (as drawn, a border too short counted
    in part) is 15.2, 15.4 and 14.2 at the three works, and all its six maps have one after step 6. Every
    template's graph is planar, so it is no crossing; a guess is that some of its zones would have to be
    long and thin. The other dense ones get there with work: 6LM10 on two levels 3.5 to 0.4, 8XM8 on one 9.6
    to 0.5.

- **Symmetric layouts.** An exact search finds the automorphisms of the kept graph that keep base sizes and
  move every player's start zone, in cycles of two or four; each is paired with the motions of the map
  that can carry it (half turn, mirror along an axis or a diagonal, quarter turn, change of levels, and
  two of them together). A zone then moves with its images.
  - **Where it applies** (the graph and base sizes; in brackets with the same contents and guards too): 34
    of the 48 templates kept for two players (11), 20 of 32 for four (7), 10 of 19 for six (4), 7 of 10 for
    eight (4); none for an odd number. On a map it takes a level both starts may stand on: levels are
    exchanged only where a start's town may be underground. In the 592 cases 446 had one.
  - **What it gives and costs** (step 2's cells; the spread between the players is 1 − least / greatest;
    `--fast --players 2 --every 2`, 296 cases, `--tune fair=N`):

    | variant | `fair` | cost | start zone's land | with its neighbours' | the way to them |
    |---|---:|---:|---:|---:|---:|
    | `drawn` | 0 | 5.0 | 10.3 % | 9.1 % | 15.3 % |
    | `drawn` | 1 | 5.0 | 7.3 % | 7.6 % | 12.1 % |
    | `drawn` | 4 | 5.4 | 4.0 % | 6.2 % | 7.6 % |
    | `symmetric` | 0 | 5.7 | 9.9 % | 8.9 % | 9.3 % |
    | `symmetric` | 1 | 5.8 | 6.8 % | 7.6 % | 7.5 % |
    | `symmetric` | 4 | 6.1 | 4.2 % | 6.1 % | 5.5 % |

    The original's maps: 27, 19 and 21 % (all 592 cases). `fair` is the weight of the spreads' mean in the
    score of a drawn map; `cost` is without it. One run a row; the two at weight 0 were run again and
    moved by 0.4 points and 0.1 of cost at most. The maps without a symmetry are in the rows of
    `symmetric`, laid out as `drawn` does.
  - By motion, all 592 cases after step 6, `drawn` then `symmetric`:

    | motion | maps | cost | start zone's land | with its neighbours' | the way to them |
    |---|---:|---:|---:|---:|---:|
    | mirror on an axis | 171 | 4.4, 5.4 | 9.4, 8.5 % | 4.9, 4.0 % | 12.1, 4.7 % |
    | mirror on a diagonal | 166 | 5.1, 6.6 | 10.5, 7.6 % | 5.8, 3.6 % | 16.0, 4.7 % |
    | half turn | 95 | 4.2, 4.9 | 7.4, 8.3 % | 3.0, 2.6 % | 8.8, 3.5 % |
    | with a change of levels | 14 | 3.6, 4.2 | 11.5, 17.8 % | 5.0, 7.7 % | 11.8, 4.1 % |

  - **So equal by construction is not equal:** the layout is symmetric, step 2 jags its borders by its own
    draws, and the start zones differ nearly as much as before. A weight of 1 on the drawn maps does more
    for the start zones than a symmetry does (7.3 % against 9.9 %), costs nothing that shows (5.0; a
    symmetry 0.7), and needs no automorphism, so it works on every template and any number of players.
    A symmetry gives the ways between the zones, and maps that look mirrored.
  - Two levels pay most for it (7.0 against 5.6, two players): pairs of zones balance the levels worse.

## The search and the borders' repair together (2026-12-22, increment 3's research)

- **Where it is now:** the variants with `+all` or another prototype's name run on `e30/research` alone.
- **The question:** `drawn` (5.3) and the borders' repair `all` (`E30-log-borders.md`; `hybrid+all` 3.3 with four
  tries) had only been measured apart.
- **The answer:** the engine's search of today has 6.1. With the repair on its result alone it has 3.8, with the
  new search on top 3.3, and 3.2 where that search sees the repair. All with one try.
- **The gains do not add up:** the repair is worth 2.2, the new search after it 0.5 (0.8 before it), and most
  of that on two levels.
- **Merged:** 628f59912 (T2a to T2d) and `e30/borders` 6d2e26226. Compared map by map with the rows their
  authors left: `original`, `hybrid`, `hybrid+repair` and `hybrid+all` 148 of 148, `power+power+all` 37 of 37 (look
  and whole maps too), `original`, `drawn` and `symmetric` of T3a 384 of 384. `port` has the means of T2d's
  record. `input`, `warm`, `aimed`, `power` and `--integer` run; they were not compared. The lab did not compile
  at 628f59912 (`port.rs` against T2a's last `Sea`); it does here.
- **New: `port` takes a style** (`port+all`) and `--whole`. Its search is the engine's and sees no repair; the
  repair is the lab's, in floats. The engine is that of 628f59912, before the review's fixes to its search.
- **`LabProbe` and `LabHalf` stay:** the engine's `Probe` has no state between the levels, no input for the
  lab's `lay_out`, and does not ask the trace for borders.

Two players, 592 cases, `--work 0.5`, one try, after step 6; steps 7 to 15 run too (`--whole`), but not for
plain `port`:

| variant | maps | refused | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 591 | 1 (step 6) | 15.0 | 13.1 | 64 | 11.3 | 21.2 | 44.1 | 18.1 | 33.0 | 10.1 | 53.5 |
| the engine today (`port`) | 592 | 0 | 6.1 | 5.5 | 22 | 2.5 | 8.8 | 19.2 | 12.9 | 11.8 | 8.8 | 17.9 |
| `port+all`, the result repaired | 592 | 0 | 3.8 | 3.2 | 23 | 2.5 | 1.6 | 4.2 | 14.8 | 15.7 | 4.1 | 16.7 |
| `drawn` | 592 | 0 | 5.3 | 4.8 | 13 | 1.3 | 8.1 | 17.3 | 12.9 | 9.0 | 9.4 | 14.8 |
| `hybrid+all` | 592 | 0 | 4.2 | 3.5 | 25 | 2.8 | 1.8 | 5.0 | 15.4 | 16.5 | 4.2 | 18.9 |
| `drawn+all`, the result repaired | 592 | 0 | 3.3 | 2.8 | 14 | 1.4 | 1.6 | 4.1 | 14.7 | 13.0 | 4.6 | 13.6 |
| **`drawn+all`, every drawn map repaired** | 591 | 1 (step 15) | **3.2** | 2.7 | 13 | 1.5 | 1.5 | 3.8 | 13.5 | 10.9 | 4.8 | 13.6 |

Every player count, each third case (215):

| variant | maps | refused | cost | without the sea | with teleports % | teleports | size | worst_size | spread | levels | no_zone | sea |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original | 214 | 1 (step 6) | 15.2 | 13.3 | 66 | 10.9 | 22.5 | 45.4 | 18.2 | 32.8 | 10.4 | 53.6 |
| the engine today (`port`) | 215 | 0 | 6.0 | 5.5 | 19 | 1.8 | 9.2 | 20.6 | 12.7 | 11.9 | 9.4 | 16.9 |
| `port+all`, the result repaired | 215 | 0 | 3.6 | 3.0 | 20 | 1.7 | 1.5 | 4.2 | 14.7 | 15.4 | 4.5 | 16.7 |
| `drawn` | 215 | 0 | 5.4 | 5.0 | 13 | 1.3 | 8.5 | 18.5 | 13.0 | 9.1 | 9.7 | 14.2 |
| `hybrid+all` | 215 | 0 | 4.0 | 3.3 | 21 | 2.0 | 1.8 | 5.1 | 15.4 | 16.5 | 4.7 | 18.9 |
| `drawn+all`, the result repaired | 215 | 0 | 3.2 | 2.8 | 12 | 1.0 | 1.5 | 3.8 | 15.0 | 14.0 | 4.9 | 13.2 |
| **`drawn+all`, every drawn map repaired** | 215 | 0 | **3.1** | 2.6 | 14 | 1.3 | 1.4 | 3.6 | 13.5 | 11.7 | 5.1 | 13.1 |

`lab --players 2 --templates --work 0.5 --tries 1 --whole --rows --variants
original,drawn,drawn+all,hybrid+all,port`; on their own `--variants port+all`, and the last row `--variants
drawn+all --tune seen=1,mend=18`; all with `--every 3` in place of `--players 2 --templates`.

Map by map, the mean difference and its standard error, two players:

| | all | one level | two levels | maps losing, gaining a teleport |
|---|---:|---:|---:|---:|
| the repair on `port` | −2.22 ± 0.10 | −2.15 ± 0.15 | −2.31 ± 0.14 | 21, 28 |
| the repair on `drawn` | −1.97 ± 0.09 | −2.07 ± 0.14 | −1.86 ± 0.12 | 12, 18 |
| **`drawn+all` less `port+all`** | −0.52 ± 0.08 | −0.24 ± 0.10 | −0.84 ± 0.11 | 70, 16 |
| the same, every drawn map repaired | −0.66 ± 0.08 | −0.31 ± 0.10 | −1.06 ± 0.12 | 69, 12 |
| `drawn+all` less `hybrid+all`, one try each | −0.89 ± 0.09 | −0.71 ± 0.12 | −1.09 ± 0.12 | 80, 14 |
| `drawn+all`, one try, less `hybrid+all`, four | −0.01 ± 0.06 | +0.14 ± 0.09 | −0.18 ± 0.06 | |

On all player counts (215) the repair on `port` gives −2.39 ± 0.17, the new search on top −0.38 ± 0.12, with every
drawn map repaired −0.51 ± 0.12.

- **What the new search still gives** is fewer teleports (maps with one 23 → 14 %) and closer levels. The sizes
  are the repair's. On one level without water nothing is left of it (−0.10 ± 0.11, and +0.32 ± 0.11 on all
  player counts).
- **Much of it can be had by tries:** `hybrid+all` with four is even with `drawn+all` with one. Those three tries
  run steps 3 to 6 again (11 to 83 % of the search's budget each), which that comparison does not count.
  `port+all` with more than one try was not measured.
- **By settings,** cost and the maps with a teleport in %:

  | | `port` | `port+all` | `drawn` | `hybrid+all` | `drawn+all` | every map repaired |
  |---|---:|---:|---:|---:|---:|---:|
  | none, 1 | 1.9 (17) | 4.6 (14) | 4.6 (14) | 2.0 (18) | 1.8 (13) | 1.7 (15) |
  | none, 2 | 2.9 (20) | 5.7 (19) | 4.6 (6) | 2.9 (18) | 2.5 (9) | 2.2 (8) |
  | normal, 1 | 3.8 (18) | 7.3 (19) | 6.6 (19) | 4.4 (21) | 3.6 (20) | 3.1 (16) |
  | normal, 2 | 4.4 (19) | 7.3 (27) | 5.7 (11) | 4.7 (20) | 3.5 (10) | 3.2 (6) |
  | islands, 1 | 3.6 (22) | 4.3 (20) | 4.0 (15) | 4.4 (31) | 3.3 (18) | 3.6 (20) |
  | islands, 2 | 6.4 (41) | 7.6 (33) | 6.4 (12) | 6.8 (40) | 5.2 (13) | 5.1 (14) |
  | S, 1 | 4.4 (21) | 6.9 (21) | 5.9 (16) | 5.7 (25) | 3.9 (17) | 4.2 (19) |
  | S, 2 | 4.7 (17) | 7.0 (26) | 5.4 (4) | 5.3 (13) | 4.0 (1) | 3.9 (3) |
  | M, 1 | 2.3 (9) | 4.0 (8) | 3.9 (8) | 2.8 (13) | 2.2 (8) | 1.9 (7) |
  | M, 2 | 4.4 (20) | 5.9 (18) | 4.7 (2) | 4.4 (17) | 3.5 (3) | 3.2 (3) |
  | L, 1 | 3.2 (25) | 5.3 (20) | 5.3 (16) | 3.4 (28) | 3.0 (20) | 2.9 (22) |
  | L, 2 | 4.8 (42) | 7.9 (35) | 6.7 (25) | 5.0 (42) | 3.9 (27) | 3.6 (22) |
  | XL, 1 | 3.1 (26) | 5.6 (26) | 5.3 (26) | 3.3 (32) | 3.0 (26) | 2.8 (23) |
  | XL, 2 | 4.6 (45) | 8.0 (38) | 6.8 (20) | 4.8 (55) | 3.7 (25) | 3.4 (22) |

- **The dense templates,** `port+all` → `drawn+all`: Dragons 7.3 → 5.7, 6LM10 8.0 → 7.0, 8XM8 6.9 → 5.9, 8MM6 5.5
  → 4.3, 8SM0c 6.8 → 5.2. 46 to 90 % of their maps keep a teleport, with `port+all` 69 to 100 %.

### Where the repair sits

- **On the result alone** it costs once per try what the borders' record says (2.0 to 2.5 % of a run).
- **In every drawn map** (`--tune seen=1`) a draw is charged eight times as much: 18 site pairs a cell for the
  repair (`mend`) beside 2.5. At the same work a search has 17 to 30 draws for its four starts instead of 140
  to 250. On two levels it draws both at once, since the repair looks at both.
- **The gain at equal work is small and not certain:** −0.11 ± 0.08 on the 295 cases it was not chosen on,
  −0.17 ± 0.08 on the 296 it was, out of eleven settings; −0.13 ± 0.08 on all player counts, which share cases
  with both. It is `spread` and `levels`, which a repair makes worse where nobody looks; teleports stay as
  many. One-level S (+0.4 ± 0.4) and one-level islands (+0.3 ± 0.2) show none.
- **The price is met:** with `mend=18` the search takes 155, 953, 1 855 and 4 164 million instructions on the cases
  40, 312, 420 and 576, against 167, 1 010, 1 887 and 4 057 with the repair on the result alone.
- **Tried on the 296 even cases,** less the repair on the result alone: half of the draws repaired −0.14 ± 0.05;
  the same with two finalists −0.13 ± 0.07, with 70 % −0.14 ± 0.07; every draw repaired, from two starts −0.04 ±
  0.09, with 75 % of the work −0.11 ± 0.09. The sizes at a quarter of their weight in the search, as the repair
  mends them: +0.07 ± 0.08 (−0.06 ± 0.08 with half of the draws repaired, −0.19 ± 0.09 with all); at none,
  3.9 for 3.4.
- **A repair five times cheaper** (`mend=3`: more draws, not equal work) would give −0.26 ± 0.08. The
  prototype copies and scans whole levels, so part of that is there to be had.
- **Recommendation:** the repair on the result first. It has nearly all of the gain, and the search does not
  change. The repair in every drawn map after it, when the ported repair is measured: it is a switch of the
  probe, and the descent a level at a time then falls away.

### Whole maps

- **Refused at step 15:** 2 of the 4 412 repaired maps run to the end here. None with the result repaired, of
  `port+all`, `hybrid+all` and `drawn+all` (807 each), and none of `drawn` without it (807). One with every
  drawn map repaired (case 387), of 807. With `fair=1` one of 592 with the result repaired (case 449), none of
  592 with every map repaired. Too few to tell the ways apart.
- Both are the rivers' `Outside { at: [-1, -1, -1] }` of the borders' record, whose question 1 stands.
- Towns, mines and objects are as before (7.3, 28.8, 1 939 a map; `hybrid+all` 1 955).

### Fairness on both

The spread between the two players after step 2 and the repair; the weight 1 on the drawn maps (`fair=1`):

| variant | `fair` | cost | start zone's land | with its neighbours' | the way to them |
|---|---:|---:|---:|---:|---:|
| the original | | 15.0 | 26.8 % | 18.6 % | 21.2 % |
| `drawn` | 0 | 5.3 | 11.1 % | 9.4 % | 15.3 % |
| `drawn+all`, the result repaired | 0 | 3.3 | 4.2 % | 6.5 % | 15.6 % |
| the same | 1 | 3.3 | 3.9 % | 6.4 % | 13.4 % |
| `drawn+all`, every drawn map repaired | 0 | 3.2 | 3.5 % | 6.5 % | 16.4 % |
| **the same** | 1 | 3.2 | 3.1 % | 6.2 % | 10.8 % |

The repair alone makes the start zones alike. The weight is left with the ways to the neighbours, a third
shorter apart where the search sees the repair, for +0.03 ± 0.03 of cost.

### The outer tries on both

At equal whole cost (`--charge`, the result repaired, 592 cases): one try 3.3, two 3.2 (−0.09 ± 0.06), four 7.1.
Without the repair two tries lost 0.27 ± 0.06; with it one and two are even. Four lose on islands, where
steps 3 to 6 eat the budget (+12.1 on one level, +7.2 on two), and gain nowhere for certain (without water +0.2
to +0.3, normal water −0.4 ± 0.2 and +0.7 ± 0.3).

### The look

T4a's statistics as the lab prints them, distance to the original's in its standard deviations: with normal water
the coasts of `drawn` turn less (−1.8) and run straighter (+2.1); with the repair −1.2 and +1.5. Everything else
lies within 1.3. No picture was looked at for this section.

### For the port

The search as `drawn` does it, `work` site pairs in all. `left` is the share of a part's work or draws
still to do, 1 to 0; a *triangular* step of size s is `(u1 + u2 − 1) · s`, u uniform in 0..1.

1. **Four starts by `embed`,** a sixteenth of the work each (together a quarter; `connected`'s today).
   An annealing from uniform positions, on two levels each zone on a drawn level it may stand on. No
   cell is cut; products and comparisons only, but for the acceptance. The energy, r a zone's disc
   radius at factor 1, d a distance between centres:
   - per pair of zones of one level: `(1 − d² / (0.9 (r1 + r2))²)²` where that is above 0;
   - per zone and axis: `(1 − v / (0.8 r))²` where above 0, v the distance to the nearer edge;
   - per connection: `0.3 · max(0, d² / (k (r1 + r2))² − 1)`, k 0.95 on one level, 0.5 across two;
   - 0.5 per pair of connections of one level that cross and share no zone;
   - on two levels: `4 · (2 q − 1)²`, q level 1's share of the demand.

   Several connections between two zones count once, those from a zone to itself never. Temperature
   from 0.5 to 0.01, geometric in the work done. A move draws a zone, then: 15 % it swaps place and
   level with another (not where one may not stand on the other's level); 15 % it changes level, if it
   may; 15 % it goes beside a zone it is connected with, `±(r1 + r2)` uniform per axis; else a triangular
   step of `side · (0.03 + 0.4 · left²)`. Centres stay 3 cells off the map's edge. Metropolis' rule. The
   last layout is the result, not the best: it ends cold. Only the moved zones' terms are summed again,
   before and after.
2. **Each start annealed on the model,** a sixteenth of the work each: T2d's `anneal`, unchanged.
   Optional: a missed connection as a slope, `(1 − length / 12)²` on one level, `(1 − ground / 150)²`
   across, + 0.5 · distance / side where they do not touch at all: 5.26 without, 5.22 with the model's
   limits (6 and 100), 5.18 with these, 5.27 with 20 and 200; one run each, inside the noise.
3. **Drawn maps for the other half of the work.** A draw costs 2.5 site pairs a cell of the levels
   drawn, 3.5 with islands (instructions, one level). The lab's draws a level at a time cost 1.3 times their
   half, as it copies both levels and measures them whole; a port that keeps level 0's cells and tallies
   should come nearer to the half. All four are drawn once; then rounds: half of the draws left, shared
   evenly, a descent each, the better half kept; the last layout gets all that is left (so a half, a
   quarter and a quarter). A descent moves one zone by a triangular step per axis, from `side · 0.1` to
   `side · 0.03` geometric within the round, and keeps what is no worse.
4. **On two levels a round goes level by level,** each draw half the price, so twice as many:
   - the first half of the round's draws moves zones of level 0 alone and draws level 0 alone, from the
     stream's state at step 1's end. It is scored with level 1's cells as they were drawn last. They
     are only near: level 0's jags take draws of the stream, so level 1's change with it;
   - then level 1 is drawn once below the level 0 found, and the score taken anew;
   - the rest moves zones of level 1 alone, each drawn from the state after level 0: the exact map;
   - a round that ends worse than it began gives back the layout it began with.

   No zone changes level in the descent. Shares of 35, 50 and 65 % for level 0 came out equal.
5. **What a draw needs.** For level 0: the stream where step 2 starts, the zone generators with their
   terrains (step 1's end draws those by a zone's level, so it runs again for every layout). For level 1
   `LabHalf`: the stream after level 0, the cells, the zones and connections with level 0's water zones
   added, the zone generators, the polygons (the islands' coasts are drawn from them after level 1,
   and take draws, so with islands level 0's coast changes too) and the number of water zones made.
   Per layout kept, the levels' zone and land per cell. `partition_level` is step 2 for one level;
   `partition` calls it per level and does nothing else. The lab draws a round's start again; a port
   keeps it.
6. **`SCALES` can go:** moves of the sizes' factor in the drawn descent bring nothing (5.43 without,
   5.47 and 5.46 with three in ten, by at most 0.1 and 0.3; one run each). The annealing keeps its own.
7. **The misses.** A drawn connection counts `(1 − common / safe)²` below `safe`, common the pairs of
   neighbouring cells of its two zones (across levels: cells that are land of both), safe 8 on one level,
   40 among islands, 60 across levels. With a hard limit the descent settles on borders that later
   turn out too short: 1.8 % of the connections missed as drawn, 3.7 % on the map.

**Tried without gain,** one run each on 296 maps, where runs differ by about 0.05 to 0.1: 2, 8 and 16 starts
for 4 and other numbers kept (5.22 to 5.37 against 5.24); 25 and 75 % of the work for the draws (5.59, 5.57
against 5.43), 65 % (5.27 against 5.18); 30 % of the model's part for the starts (5.35 against 5.18); 5 and
20 looks of the model per draw (5.30, 5.36 against 5.24); a warm descent (5.27); level 1's zones alone in
the last half at a whole draw's price (5.27); six other step ranges (5.11 to 5.46); two or three zones drawn
and the one with the greatest part in the cost moved (5.02, 5.03 against 5.04). The rows compare with the
run beside them, not across: the lab changed in between.

**In which order.** Each step stands alone and is judged on the census within the budget (ADR-0032 point 4):

0. The borders' repair on the result, as `E30-log-borders.md` orders it. It is worth more than all of the
   below (−2.2 on the engine's search of today), and what follows is worth 0.5 to 0.7 after it, on two levels
   0.8 to 1.1. The gains named in the steps below were measured without the repair.
1. `embed` for `connected` (point 1): two levels 6.2 to 5.6, one level nothing. The least code, as `anneal`
   and the descent stay; `connected` goes.
2. A level at a time (points 4 and 5): two levels 5.6 to 5.3. Not if the repair goes into every drawn map: then
   both levels are drawn at once. Needs `LabHalf`'s state in `h3-rmg`; steps 1
   and 2 of the original's path do not change.
3. Out with the factor's moves in the drawn descent (point 6), with 2: less code, nothing lost.
4. The weight for fairness on the drawn maps, if the user wants it (question 2): `fair.rs` in integers, a
   few lookups per draw. It needs a rule id and a place among the objectives.
5. The soft misses in the annealing (point 2) last, or never: inside the noise.
6. `symmetric` not, unless the user wants mirrored maps.

### Agent decisions (change freely)

- `--work` pays for the search, and with `--charge` for steps 3 to 6 of the later tries; the first try's
  are left out for every variant alike.
- 135 instructions a site pair for every part of the search; the parts lie between 98 and 205.
- Symmetries keep base sizes and the graph; contents, guards and terrains may differ between images.
- One symmetry a start, the motions in turn; the drawn map decides between them.
- The spread between players: 1 − least / greatest of the start zone's land, of it with its neighbours', of
  the way to them and of the way to the other players (0 with two); `fair` weighs the mean of the four.

### Traps

- **A tuning name taken twice is silent.** `--tune floor=` set two options and spoiled a table that was
  already reported. The new limits are `safe_border` and `safe_ground`; look a name up in `Tuning` first.
- **A gain on one group of a half sample** is to be run again with other draws before it is believed: two
  tries on one-level S above.
- **`--fast` counts a border too short in part,** so its "with teleports" (35 %) is not that of a finished
  map (13 %). Compare fast runs with fast runs.
- **`fast.rs` and the full model** differ in 34 of some 24 000 scores of `symmetric`, where two zones fall
  on one point or a corner on a bisector; for `drawn` all 12 774 compared are the same.
- `LabHalf` and `LabProbe` stand beside T2d's own `Probe` and `Drawn`; one of the two goes with the port.
- **The order of a sum of floats** changes maps: a weight of 1 multiplied into another place of the score moved
  5 of 111. After a merge compare map by map (`--dump`, `--rows`), not the means.

### Open

- **The rest is `size` on unequal bases and dense graphs, `spread` and `no_zone`.** The last two are step
  2's and the shape of the cells': weights on the bisectors (power diagrams), which step 2 does not know.
- A third of the cost still falls to more work. A cheaper draw buys it: only the cells near a moved zone
  drawn again fails on the stream's order; not tried.
- Step 2's jags mirrored with the layout would make symmetric maps equal to the cell. Not built.
- The instructions of the original's path after the calls moved (`partition_level`, `terrains`, `shapes`) were
  not compared with `master`; its oracle digests are unchanged.
- Fairness was measured on step 2's cells, not on contents or guards, and not judged by a player.
- The tables above "The search and the borders' repair together" ran on `e30/sea` f1f530647. On the merged
  lab the maps are the same (384 of 384 compared).

### Questions for the user

1. **The outer tries** (ADR-0032 point 3: several whole maps, the best kept). The search now draws the real
   map itself, so a try more takes work from it. At the same whole cost, without and with the repair:
   - **A, one try as the default at every size,** the setting `tries` kept: 5.3, 3.3. No map was lost before
     step 15 in the 807 made with one try. Who gives more work can still ask for more tries.
   - **B, two tries:** 5.6, 3.2 (even with A). A second chance for what a layout cannot see.
   - **C, four tries as today:** either twice the cost and more on the worst maps (steps 3 to 6 are up to 83 %
     of the search's budget a time), or 10.7, 7.1.
   - **D, the tries out of the generator:** less code, but no second chance at all.
   - **Recommendation:** A.
2. **Shall maps be fair to the players by their layout?** The original's start zones differ by 27 % in land, the
   ways to the neighbour zones by 21 %; `drawn` 11 and 15 %. The borders' repair alone brings the land to 4 %.
   With the repair:
   - **A, no weight:** 4 and 16 %.
   - **B, a weight of 1 on the drawn maps' spread:** 4 and 13 %; 3 and 11 % where every drawn map is repaired. No
     cost that shows; every template, any number of players.
   - **C, a weight of 4:** measured without the repair alone: 4 and 8 %, the cost up by 0.4.
   - **D, symmetric layouts:** measured without the repair alone: 10 and 9 %, the cost up by 0.7 to 0.9; 34 of 48
     templates with two players and none with an odd number; maps look mirrored.
   - **Recommendation:** B. It is now about the ways alone, so it can wait until the repair is ported. D only
     if mirrored maps are wanted for their look.
3. **The search and the repair, in which order?** Both within the budget, one try, against the engine's 6.1:
   - **A, the repair first,** then the search's steps, each measured on top of it: 3.8, then 3.3 to 3.2.
   - **B, the repair alone:** 3.8. Two levels stay at 4.6 (3.7 with the search), and 23 % of the maps keep a
     teleport (14 %).
   - **C, the search alone:** 5.3; the zones' sizes stay 8 % off, the worst zone 17 %.
   - **Recommendation:** A. After the repair the search is worth its port for two levels; whoever stops after
     the repair has four fifths of the gain.
