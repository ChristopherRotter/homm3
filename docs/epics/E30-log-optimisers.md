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
  | the same, two levels drawn one at a time, soft misses, no factor moves (`drawn`) | 4.67, 4.77 | 5.19, 5.18 | 4.92, 4.97 |

  `lab --fast --variants drawn --players 2 --every 2 --work 0.5`; the first row adds `--tune
  embed=0,safe_border=6,safe_ground=100,soft=0,above=0,scaled=0.1,scaling=0.1`, the second the same
  without `embed=0`. One level gains nothing: the runs differ by as much. The rows are the lab's
  search with T2d's settings, not T2d's integers.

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
   drawn, 3.5 with islands. All four are drawn once; then rounds: half of the draws left, shared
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

**Tried without gain,** one run each on 296 maps, where runs differ by about 0.05 to 0.1: 2, 8 and 16
starts for 4 and other numbers kept (5.22 to 5.37 against 5.24); 25 and 75 % of the work for the draws
(5.59, 5.57 against 5.43), 65 % (5.27 against 5.18); 30 % of the model's part for the starts (5.35 against
5.18); 5 and 20 looks of the model per draw (5.30, 5.36 against 5.24); a warm descent (5.27); level 1's
zones alone in the last half at a whole draw's price (5.27); six other step ranges (5.11 to 5.46); two or three
zones drawn and the one with the greatest part in the cost moved (5.02, 5.03 against 5.04). The rows
compare with the run beside them, not across: the lab changed in between.

