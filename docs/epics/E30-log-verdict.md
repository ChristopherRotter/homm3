# E30 — log: the verdict's pilot

## T7a — games on generated maps, before the user's talk (2026-12-23, preparing increment 7)

Decision 7's verdict (games by the fair computer player on every side) is refined with the user. This is what was
measured for that talk; the proposal is at the end. No engine, preset or generator was changed.

**In short**

- **It runs.** 5 716 games of two players on S to XL maps, by the original's and the custom generator, with and
  without water: no crash, no refused map, no endless game. In two games the computer player gave a refused command
  (below).
- **Chance decides most of a game.** The start explains about 7 % of a small game's result with one town type on
  both sides, about 16 % with random towns.
- **Our balance number foretells the winner weakly, and only where it is large.** Up to 10 % unfair the better start
  wins 51 of 100 games, above it 58 (± 3).
- **Not shown: that maps of `sod:default` or `sod:fair` play more evenly than the original's.** Small maps point
  that way without being clear of chance, medium ones point the other way.
- **The lower colour's start wins 55 to 60 of 100 games** by every generator, also with the colours swapped. Our
  measure does not see it and its cause is not known. To be found before a verdict.

### The tool

`h3 rmg games` (`crates/h3-cli/src/rmg/games.rs`). A map's games come in *pairs*, one game seed each: once as made,
once with the two colours swapped in the file, so each start moves first once. Every seat is the fair computer
player (its policy version 43), difficulty Normal, `base:faithful`, SoD format, normal monsters. A game not over by
day 112 is a draw and counts half a win. The seed gives the levels (odd: two) and the water (none, normal, islands
in turn). A generator is `original`, a preset, or a preset with its redraws and recounts (`sod:default/0+0`: none).
`--same-town true` gives both starts one town type, by the seed. A file a pair, resumable; `--rows` prints a line a
game, `--summary` a table.

It needed no `arch.toml` or cross-lane change. The ai lane's runner (`ai::games`) is public and used; its loop over
a game (`sweep::play_out`) is private to that lane, so a short one is written again here.

The samples (maps a generator × games a map; seeds from 0; the result folders are not kept):

| sample | generators | S | M | L | XL |
|---|---|---:|---:|---:|---:|
| random towns | original, `sod:default`, `0+0`, `sod:fair` | 60 × 4 | 60 × 2 | | |
| one town type | original, `sod:default`, `sod:fair` | 200 × 4 | 60 × 2 | | |
| many games a map (random towns) | original, `sod:default` | 10 × 40 | | | |
| first look (random towns) | original, `sod:default`; S also the other two | 6 × 2 | 6 × 2 | 6 × 2 | 6 × 2 |
| to day 224 (random towns) | original, `sod:default` | | | 6 × 2 | |
| Impossible (one town type) | `sod:default` | 40 × 2 | 10 × 2 | | |
| objects in reverse order (one town type) | original, `sod:default`, `sod:fair` | 236 × 2 in all | | | |

"±" is a 95 % interval by maps throughout, unless it says one standard error.

### 1. Does it run?

| | S | M | L | XL |
|---|---:|---:|---:|---:|
| games counted (random towns) | 960 | 480 | 24 | 24 |
| over by day 14, 28, 56 (%) | 19, 45, 81 | 4, 14, 40 | 4, 8, 12 | 0, 4, 17 |
| median end of the decided games (day) | 31 | 58 | 90 | 45 |
| drawn by day 112 (%) | 3 | 17 | 67 | 71 |
| seconds a game, one thread | 1.6 | 10 | 28 | 47 |

L's and XL's median end is of 8 and 7 decided games only.

- **By generator, drawn on M:** original 12 %, `sod:default` 22 %, `0+0` 19 %, `sod:fair` 15 % (random towns); 6, 16
  and 24 % with one town type (original, default, fair). On S all lie between 1.5 and 5 %. The original's M games
  end earlier (median day 50 to 57 against 59 to 68).
- **L to day 224:** 1 of 24 games drawn, median end day 134 (original) and 157 (default), 77 s a game.
- **Draws are not even games:** in 82 of 137 drawn M games one army is at least twice the other at the end.
- **Four players on M do not end:** 8 maps (`sod:default`, no water, no teams), one game each by `h3 ai sweep`: on
  day 112 all four players were still in, in all eight. 26 s a game, no refusal.
- **Impossible instead of Normal** (the same 40 S maps): median end day 38 for 27, 4.4 s a game for 1.3; ten M maps:
  35 % drawn for 25, 43 s for 16.
- **Two games with refused commands,** both `MoveHero … refused: NotNeighbour { step: 0 }`. The tool then takes the
  system's step, as the server's host does, and the game goes on. The smaller case (15 of them, from day 55):
  `h3 rmg games --out <folder> --generators sod:default --size s --seed 1009 --maps 1 --first-game 12 --games 1`. The
  other: `--size m --seed 1 --maps 1`, day 79. In the ai lane's inbox.

### 2. What does one map tell?

The *spread* is the standard deviation of the starts' true win share around a half, from map to map. Its square is
the mean product of two different games of one map, which chance alone leaves at 0. A game's own variance is 0.25.

| | maps | spread | 95 % |
|---|---:|---:|---|
| S, random towns | 240 | 0.20 | 0.16 to 0.24 |
| S, one town type | 600 | 0.13 | 0.09 to 0.16 |
| M, random towns | 240 | 0.21 | 0.13 to 0.27 |
| M, one town type | 180 | 0.15 | 0 to 0.24 |

- **What a spread means,** if the shares are normally distributed: at 0.10, 0.15, 0.20 a start wins more than 7 of
  10 games on 5, 18, 32 % of the maps.
- **The town type is much of a start.** Points a game on random S maps: Dungeon 0.62, Tower 0.61, Conflux 0.58,
  Necropolis 0.48, Rampart 0.48, Inferno 0.44, Fortress 0.43, Stronghold 0.43, Castle 0.42. On M the same three
  lead. This is how the computer player plays them, not the towns' worth. A map's test needs one type on both sides.
- **One map:** 60:40 is seen with about 96 games (± 0.10), 194 games (± 0.07, found 4 times in 5) or 384 (± 0.05).
  194 games are 5 minutes on S and about 35 on M (one thread).
- **A class of maps:** the spread needs several games a map and many maps (simulated):

| maps × games | seen where the truth is 0.10 | 0.15 | 0.20 | tells 0.16 from 0.10 |
|---|---|---|---|---:|
| 500 × 2 | 0 to 0.18 | 0.03 to 0.21 | 0.13 to 0.25 | 18 % |
| 100 × 10 | 0.03 to 0.14 | 0.11 to 0.19 | 0.16 to 0.23 | 48 % |
| **200 × 10** | 0.06 to 0.13 | 0.12 to 0.18 | 0.17 to 0.23 | 75 % |
| 400 × 10 | 0.07 to 0.12 | 0.13 to 0.17 | 0.18 to 0.22 | 96 % |

- **Who moves first loses more often:** its share is 0.42 ± 0.02 (S, one town type, 2 400 games), 0.45 ± 0.03 (S,
  random), 0.44 ± 0.04 (M, random), 0.45 ± 0.05 (M, one type). Cause unknown (the player, the seat or the engine).
  Colours must be swapped.
- **The start of the lower colour is better:** 0.556 ± 0.021 (S, one town type), 0.55 ± 0.04 (S, random), 0.59 ±
  0.05 and 0.60 ± 0.04 (M). All three generators have it (S, one town type: 0.53, 0.55, 0.58), each start plays both
  colours, and our measure sees no difference (−0.3 ± 0.9 %). With the file's objects in reverse order it stays
  (0.57 ± 0.04; a trial build, not kept). So it lies in the map, or in an order this test did not turn round.

### 3. Does our balance number predict it?

Maps by the measure's lead (the better start's, in %), the share of the games that start wins:

| | maps | rank correlation | lowest third | middle | highest third |
|---|---:|---:|---:|---:|---:|
| S, random towns | 240 | −0.02 (−0.16 to 0.12) | 0.53 | 0.47 | 0.51 ± 0.07 |
| S, one town type | 600 | +0.17 (0.08 to 0.25) | 0.50 | 0.53 | 0.58 ± 0.04 |
| M, random towns | 240 | +0.22 (0.10 to 0.34) | 0.52 | 0.50 | 0.63 ± 0.07 |
| M, one town type | 180 | +0.16 (0.01 to 0.30) | 0.46 | 0.57 | 0.58 ± 0.08 |
| **all** | 1 260 | **+0.14 (0.08 to 0.19)** | 0.52 | 0.50 | **0.57 ± 0.03** |

- The thirds' mean leads over all maps: 1.0, 4.7 and 19.5 %. By fixed bands: under 5 % 0.51 ± 0.02, 5 to 10 % 0.52 ±
  0.04, over 10 % 0.58 ± 0.03, over 20 % 0.60 ± 0.05. The line at 10 % was drawn after seeing the games.
- With so few games a map even a perfect measure would reach only about 0.5 on S and M; so 0.17 is a third of what
  can be seen.
- **The parts** (rank correlation alone; one town type S, then all M maps): towns +0.18, +0.15; mines +0.11, +0.18;
  rush +0.13, +0.08; treasure +0.09, +0.17; basics +0.02, +0.17. Each is ± 0.08 to 0.10. A fit on S leaves towns and
  treasure clear of 0, one on M basics alone: no part carries it in both sizes. `close` and `shut` say nothing on
  who wins: they are the map's, not a start's.
- **Weights fitted to the games are no better** (cross-validated, against the present ones: S with one town type
  0.15 against 0.17, M with random towns 0.26 against 0.22, M with one type 0.17 both).
- **`close` does foretell the length:** rank correlation of the days to the first enemy at a door with the end day
  +0.55 (S), +0.53 (M). S maps with an enemy there within 2 days: 45 % over by day 14; after 7 to 14 days: 1 %.
- **The judge's armies come too early:** it takes 6 000, 15 000, 30 000, 50 000 after 1 to 4 weeks. The games'
  medians, all of a player's troops together: S 6 900, 11 000, 15 600, 22 000; M 8 000, 13 900, 20 100, 31 600.
- **What a player holds tells more than the map:** on S the larger army on day 29 wins 79 % of the games at 1.5 to 2
  times the other, 93 % at 2 to 4 times.

**Are the custom maps' games more even?** One town type on both sides:

| | maps, games | unfair (our measure) | spread | spread² ± one standard error | the better start wins |
|---|---:|---:|---:|---:|---:|
| S original | 200, 800 | 18.6 % | 0.16 | 0.027 ± 0.008 | 0.58 ± 0.04 |
| S `sod:default` | 200, 800 | 10.3 % | 0.12 | 0.015 ± 0.008 | 0.49 ± 0.04 |
| S `sod:fair` | 200, 800 | 5.4 % | 0.10 | 0.010 ± 0.008 | 0.54 ± 0.04 |
| M original | 60, 120 | 21.3 % | 0 | −0.038 ± 0.031 | 0.57 ± 0.08 |
| M `sod:default` | 60, 120 | 9.8 % | 0.18 | 0.033 ± 0.028 | 0.50 ± 0.09 |
| M `sod:fair` | 60, 120 | 5.3 % | 0.27 | 0.075 ± 0.024 | 0.55 ± 0.09 |

- S: original against `sod:fair` 0.017 (−0.005 to 0.039): the expected order, not shown.
- M: the reverse, 0.11 (0.04 to 0.19) in the original's favour. A true spread² cannot be below 0, so at least the
  original's value is a low draw, and the random towns (60 maps each) have 0.21, 0.21, 0.18 in the expected order.
  Two games a map are too few for this question. **M must be measured again before anyone relies on it.**
- `sod:default/0+0` was played with random towns only: S 0.21 (original 0.23, default 0.20, fair 0.16), M 0.23.
- **What is clearer:** on the original's maps the measure foretells the winner (+0.27, 0.16 to 0.36, all sizes and
  towns); on `sod:default`'s (+0.03) and `sod:fair`'s (+0.10) that is not clear of 0. The custom generator took away
  most of what the measure sees. What is left is what it does not see.

### Traps

- Two games of a pair share the seed and swap who moves first: count maps, not games, for an error.
- The spread from two games a map is almost only noise. It can come out below 0 and must be printed so.
- A generated header's town type is 0xFF: the type is read from the town the player owns.
- A run's seconds are wall time on a shared machine (load 4 to 5 on four processors). Compare them roughly. Two M
  files hold a paused game (over 480 s) and are left out of the table.
- Our "unfair" is a weighted share of the seven parts, not a share of wins: in these games over 20 % unfair was
  about 60:40.
- S has 25 templates in 60 maps, one to four maps each. Nothing here is a statement on a template.

### Not checked

- A cause for the lower colour's better start, and for the first mover's loss. The same maps under other templates'
  or zones' order.
- XL to an end; L and XL evenness (48 games in all to day 112); two teams; three to eight players' evenness.
- Weak and strong monsters, `strict-fixed`, RoE and AB formats, presets other than the three.
- Whether human players find the same starts better. The computer player is one way to play.
- Increment 5's obstacles: the maps are of increment 6's generator. What obstacles change in the games is not known;
  the numbers are to be taken again.

## The draft for the user (increment 7's refinement)

Costs: one thread's time by the pilot; two threads halve the wait.

1. **What is judged.** Recommended: a generator's maps by size (S, M), one town type on both sides, colours swapped.
   Alternative: by template, at about 2 000 games each; S's 25 templates are 25 hours a generator.
2. **Evenness.** Recommended: the spread at most 0.15 and not clearly above the original's on the same seeds.
   Alternative: the first start's mean win share within 45 to 55 %. Easier to say, but lopsided maps cancel out in
   it, and today no generator meets it for sure (0.53 to 0.62).
3. **Draws by day 112.** Recommended: at most 5 % on S, 25 % on M. Alternative: M to day 224, at most 10 %; not
   measured on M.
4. **Length.** Recommended: at most 25 % of S and 5 % of M games over by day 14. Alternative: only reported.
5. **How many games.** Recommended: 200 maps × 10 games a generator and size. Alternative: 100 × 10 at half the
   cost, which tells 0.16 from 0.10 only every second time.
6. **L and XL.** Recommended: a report of 20 maps × 2 games to day 224, no limit. Alternative: leave them out.
7. **How it runs.** Recommended: by hand (`h3 rmg games`), the table in the log; CI keeps the tool's small test.
   Alternative: also a sample of 50 S games in CI every night. It finds crashes and says nothing on evenness.
8. **When it fails.** Recommended: reported, the cause sought in the maps, then the preset changed; the balance's
   weights stay. Alternative: weights fitted to the games; the pilot's fit was no better than today's.
9. **More than two players.** Recommended: not in this increment. Alternative: four players on S, not measured; on M
   no game of eight lost even one player by day 112.

**Reachable by the pilot, `sod:default`:** S spread 0.12 (1 standard error: 0.08 to 0.15), draws 2 %, 20 % over by
day 14; M draws 16 to 22 %, 2 to 4 % by day 14, spread unknown (0.18 with an error as large as itself). `sod:fair`
on M drew 24 % with one town type: at the limit.

**Costs of 1 to 6** for the original's, `sod:default` and `sod:fair`: S 6 000 games, 3 hours; M 6 000 games, about
23 hours; L 120 games, 2.5 hours; XL not measured to day 224, a guess of 4 hours or more. Together about 33 hours,
17 on two threads; S alone 1.5 hours on two.

**First, before the verdict** (small, in this order): why the lower colour's start wins (the rmg lane); the first
mover's loss and the refused `MoveHero` (the ai lane). A verdict on evenness is not worth its day of machine time
while 5 to 10 points have an unknown cause.

**What the user decides:** whether 2 is the right meaning of "fair", its number 0.15, and whether M's day of machine
time is worth it, or S alone with M as a report.
