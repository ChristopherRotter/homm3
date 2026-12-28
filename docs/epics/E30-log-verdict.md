# E30 — log: the verdict's pilot

## T7a — games on generated maps, before the user's talk (2026-12-23, preparing increment 7)

Decision 7's verdict (games by the fair computer player on every side) is refined with the user. This is what was
measured for that talk (its answer: T7c). No engine, preset or generator was changed.

**Corrected by T7b (below):** every map of this pilot was played with the same few game seeds (0 and 1, on M only
0), so the heroes, taverns and mage guilds were the same on all maps of a town type. Two findings that stood here,
the lower colour's better start and the first mover's loss, were those seeds' luck. The spreads of T7a are left out
where they came from two games of one seed. What is said here of the balance number holds: T7b saw it again.

**In short**

- **It runs.** 5 716 games of two players on S to XL maps, by the original's and the custom generator, with and
  without water: no crash, no refused map, no endless game. In two games the computer player gave a refused command
  (below).
- **Chance decides most of a game.** The start explains about 5 % of a small game's result with one town type on
  both sides (T7b), about 14 % with random towns.
- **Our balance number foretells the winner weakly, and only where it is large.** Up to 10 % unfair the better start
  wins 51 of 100 games, above it 58 (± 3).
- **Not shown: that maps of `sod:default` or `sod:fair` play more evenly than the original's** (T7b has the numbers).

### The tool

`h3 rmg games` (`crates/h3-cli/src/rmg/games.rs`). A map's games come in *pairs*, one game seed each: once as made,
once with the two colours swapped in the file, so each start moves first once. (T7a's pairs shared their seeds
between the maps; since T7b each pair has a seed of its own.) Every seat is the fair computer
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
- **Two games with refused commands** (a third in T7b), all `MoveHero … refused: NotNeighbour { step: 0 }`. The tool
  then takes the system's step, as the server's host does, and the game goes on. The smallest case is in the ai
  lane's inbox, for its own `h3 ai sweep`.

### 2. What does one map tell?

The *spread* is the standard deviation of the starts' true win share around a half, from map to map. Its square is
the mean product of two games of one map with different seeds, which chance alone leaves at 0. A game's own
variance is 0.25. The two games of a pair must not be multiplied: the seed's luck goes with the colour, so what it
gives a start in one game it takes in the other, and the product comes out too low (−0.06 on maps that are the
same for both).

| T7a's games | maps | spread | square ± one standard error |
|---|---:|---:|---:|
| S, random towns | 240 | 0.19 | 0.036 ± 0.009 |
| S, one town type | 600 | 0.14 | 0.019 ± 0.005 |

T7b's games, one town type and own seeds, give 0.11 on S and 0.18 on M.

- **What a spread means,** if the shares are normally distributed: at 0.10, 0.15, 0.20 a start wins more than 7 of
  10 games on 5, 18, 32 % of the maps.
- **The town type is much of a start.** Points a game on random S maps: Dungeon 0.62, Tower 0.61, Conflux 0.58,
  Necropolis 0.48, Rampart 0.48, Inferno 0.44, Fortress 0.43, Stronghold 0.43, Castle 0.42. On M the same three
  lead. This is how the computer player plays them, not the towns' worth. A map's test needs one type on both sides.
  (With the shared seeds each type had one or two heroes on all maps; the order of the types is not measured with own
  seeds. The same luck is in the spread of the random towns above.)
- **One map:** 60:40 is seen with about 96 games (± 0.10), 194 games (± 0.07, found 4 times in 5) or 384 (± 0.05).
  194 games are 5 minutes on S and about 35 on M (one thread).
- **A class of maps:** the spread needs several games a map and many maps (simulated):

| maps × games | seen where the truth is 0.10 | 0.15 | 0.20 | tells 0.16 from 0.10 |
|---|---|---|---|---:|
| 500 × 2 | 0 to 0.18 | 0.03 to 0.21 | 0.13 to 0.25 | 18 % |
| 100 × 10 | 0.03 to 0.14 | 0.11 to 0.19 | 0.16 to 0.23 | 48 % |
| **200 × 10** | 0.06 to 0.13 | 0.12 to 0.18 | 0.17 to 0.23 | 75 % |
| 400 × 10 | 0.07 to 0.12 | 0.13 to 0.17 | 0.18 to 0.22 | 96 % |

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

**Are the custom maps' games more even?** See T7b. Here: S, random towns, spread 0.23 (original), 0.21 (`0+0`), 0.18
(`sod:default`), 0.11 (`sod:fair`), each square ± 0.02. On the original's maps the measure foretells the winner
(+0.27, 0.16 to 0.36, all sizes and towns), on `sod:default`'s (+0.03) and `sod:fair`'s (+0.10) that is not clear
of 0. The custom generator took away most of what the measure sees. What is left is what it does not see.

### Traps

- Two games of a pair share the seed and swap who moves first: count maps, not games, for an error.
- **A game's seed must not be shared between maps.** The seed alone gives each colour its first hero and tavern and
  each town its guild; one seed on 200 maps is one draw of that luck, not 200, and no error by maps shows it.
- The spread needs two pairs of different seeds. It can come out below 0 and must be printed so.
- A generated header's town type is 0xFF: the type is read from the town the player owns.
- A run's seconds are wall time on a shared machine (load 4 to 5 on four processors). Compare them roughly. Two M
  files hold a paused game (over 480 s) and are left out of the table.
- Our "unfair" is a weighted share of the seven parts, not a share of wins: in these games over 20 % unfair was
  about 60:40.
- S has 25 templates in 60 maps, one to four maps each. Nothing here is a statement on a template.

### Not checked

- XL to an end; L and XL evenness (48 games in all to day 112); two teams; three to eight players' evenness.
- Weak and strong monsters, `strict-fixed`, RoE and AB formats, presets other than the three.
- Whether human players find the same starts better. The computer player is one way to play.
- Increment 5's obstacles: the maps are of increment 6's generator. What obstacles change in the games is not known;
  the numbers are to be taken again.

## T7b — the lower colour's start and the first mover (2026-12-28)

**The answer: both were the tool's error,** the game seeds shared by all maps. With own seeds neither is left beyond
the error (what could still hide: "Not checked"). The seed alone gives a colour its first hero and its tavern and a
town its mage guild. With seed 0 the lower colour had the same hero on nearly every map of a town type, and its start
the same guild. That was one draw of luck, counted 600 times. With a seed of its own for every pair:

| | games | the lower colour's start wins | who moves first wins |
|---|---:|---:|---:|
| S, one town type, seed 0 of T7a | 1 200 | 0.611 ± 0.027 | 0.400 ± 0.027 |
| the same maps, seed 1 | 1 200 | 0.502 ± 0.028 | 0.444 ± 0.028 |
| **the same maps, own seeds** | 2 400 | **0.514 ± 0.022** | **0.512 ± 0.023** |
| M, one town type, seed 0 of T7a | 360 | 0.593 ± 0.047 | 0.454 ± 0.046 |
| **M, one town type, own seeds** | 2 022 | **0.520 ± 0.030** | **0.504 ± 0.020** |

### 1. The control: a map that is the same for both

`h3 rmg games --twin first|last` (`crates/h3-cli/src/rmg/twin.rs`): level 0 is a generated map of one level, level 1
its copy. One start is kept, the lower colour's on level 0 and the other's on level 1. A two-way monolith in place of
the pile nearest to the middle joins the levels. With the levels exchanged and the colours swapped it is the same map
again (a test holds that). A turn by 180° would not do: an object is entered from below.

- **Seed 0 on twins:** who moves first won 0.29 ± 0.07 (87 maps, no water, S). It fell behind on day 1: 1.6 heroes
  against 1.8 on day 2, and seed 0 gave each colour the same tavern on nearly every map of a town type.
- **Own seeds on twins:** who moves first won 0.505 ± 0.055, the lower colour's start 0.500 ± 0.044 (200 maps, 400
  games). So neither the seat, the engine nor the computer player favours a side by more than about 6 points; the real
  maps above narrow that to 3 or 4.
- **The swap is complete.** The game's set-up before and after differs in eight values only: both players' town types
  (twice each) and main towns, both towns' owners. All else is equal. A test holds that too.
- What each start gets by the seed, 54 maps: with a shared seed one hero a colour and town type (15 of 18 cases, two
  in the rest) and one guild a start (18 of 18); with own seeds 3 to 6 heroes and 6 guilds on 6 maps.

### 2. The two starts without games

`crates/h3-pack-rmg/examples/starts.rs` counts about 140 things at both starts and on how many maps the lower colour's
has more: the place, the zone's land, roads, ground and objects by class, guards, mines by kind, treasures and towns
in reach after 2, 7 and 14 days, the balance's parts. S: 3 000 maps a generator in two halves; M: 1 000. What stands
out in both halves (z over about 3.5, where 140 things by chance reach 3.5 once in 15 tries):

| S, maps where the lower colour's start has more : less | original | `sod:default` | `sod:fair` |
|---|---:|---:|---:|
| a mercury mine in 2 days | 678 : 305 | 643 : 276 | 635 : 256 |
| a sulfur mine in 2 days | 344 : 685 | 279 : 652 | 274 : 614 |
| treasure's worth in 2 days | 1 565 : 1 223 | by chance | by chance |
| the zone's land | 1 643 : 1 325 | by chance | by chance |
| neutral towns in 14 days | 184 : 84 | 89 : 45 | 42 : 10 |

- **The mines are the templates':** 15 of the 48 templates for two players give their two start zones different mines,
  most a mercury mine to the first and a sulfur mine to the second (`4SM0d`, `2SM2b(2)`); `7SB0b` gives the second
  crystals, gems and gold. The original's data, kept by every generator.
- **The original's own bias:** its first start zone gets more land and so more treasure in reach. The custom generator
  does not have it. Its own differences are smaller: the lower colour's start lies further right (1 545 : 1 311 by
  `sod:default`, the same by `sod:fair`), and by `sod:default` its zone's guards are weaker (1 396 : 1 602).
- In the balance's own numbers the two starts are alike by every generator: the lower colour's leads by −0.4 ± 2.4 %
  (original), −0.8 ± 1.3 % and 0.3 ± 0.5 % (the 200 S maps played).
- **M:** the same mines stand out by every generator, and nothing else does. The original's bias in land and treasure
  is not clear there (treasures in 2 days 526 : 439).
- **Is the custom maps' advantage another than the original's? No.** The lower colour's start won, in the order of the
  table: S 0.48, 0.53, 0.53 (± 0.04), M 0.54, 0.48, 0.54 (± 0.05). The order changes with the size. `sod:fair`'s on M
  is just clear of a half (0.543 ± 0.042), one of six numbers. T7a's 0.53, 0.55 and 0.58 were mostly seed 0's.

### 3. What the new games say of the balance and of the custom maps

One town type, own seeds, the same maps as T7a's:

| | maps × games | drawn | the better start wins | rank correlation | spread | square ± one standard error |
|---|---:|---:|---:|---:|---:|---:|
| S original | 200 × 4 | 3 % | 0.58 ± 0.04 | +0.28 | 0.13 | 0.017 ± 0.010 |
| S `sod:default` | 200 × 4 | 1 % | 0.50 ± 0.04 | +0.06 | 0.09 | 0.008 ± 0.008 |
| S `sod:fair` | 200 × 4 | 2 % | 0.51 ± 0.04 | +0.02 | 0.10 | 0.009 ± 0.009 |
| M original | 100 × 6.7 | 14 % | 0.55 ± 0.05 | +0.33 | 0.18 | 0.032 ± 0.008 |
| M `sod:default` | 100 × 6.7 | 20 % | 0.53 ± 0.05 | +0.17 | 0.20 | 0.041 ± 0.009 |
| M `sod:fair` | 100 × 6.7 | 24 % | 0.54 ± 0.04 | +0.13 | 0.15 | 0.023 ± 0.007 |

- **The balance number holds up on new seeds.** S +0.14 (0.06 to 0.22), thirds 0.50, 0.52, 0.57; M +0.19 (0.07 to
  0.31), thirds 0.52, 0.49, 0.60. S and M together: under 5 % unfair the better start wins 0.51 ± 0.02, 5 to 10 % 0.53
  ± 0.04, over 10 % 0.59 ± 0.03, over 20 % 0.64 ± 0.05. The maps are T7a's (M: 60 of 100), so only the games are new.
- By generator the correlation is clear of 0 on the original's maps alone (S and M).
- **Are the custom maps more even in play? Not shown.** S, T7a's and T7b's games together: the original's spread 0.16,
  `sod:default` 0.11, `sod:fair` 0.09; the original's square is above `sod:fair`'s by 0.017 ± 0.009 (one standard
  error). M: above `sod:fair`'s by 0.010 (−0.011 to 0.029), below `sod:default`'s by 0.009 (−0.014 to 0.032).
  `sod:fair` is the lowest or next to it everywhere, `sod:default` on M is not better than the original.
- **M's starts matter more than S's:** 0.18 (0.15 to 0.20) over all three generators against 0.11 (0.03 to 0.15).

### The mend

- **Made, in the tool alone:** own seeds (the map's seed × 1 000 + the pair), a folder with shared seeds is refused,
  the spread from different pairs only. Price: none.
- **None proposed** for the engine, the computer player, the generator, the presets or the balance measure. The
  measure need not see the start's number; the original's bias in land and treasure is in its treasure part.
- Left open, the user's if at all: whether a preset evens out the templates' mines (mercury against sulfur). They are
  worth the same and no game shows a loss, so: leave them.

### Not checked in T7b

- An advantage of less than about 4 points on S and 5 on M (by generator 7 to 9); L and XL; more than two players.
- Twins on M, with water, and with the higher level first in the file (`--twin last` is built, not measured).
- Which of the seed's gifts (hero, tavern, guild) made the difference with seed 0.
- M was stopped in its fourth pair: 100 maps × 3 pairs and 37 more, all counted.

## T7c — the judgement by the user's goals (2026-12-28)

The draft that stood here is answered: decision 28 has the goals, the epic's "The verdict (refined 2026-12-28)" how they
are read. None of the verdict's games is played yet; they wait for increment 5.

### The commands

- **A run:** `h3 rmg games --out <folder> --generators original,sod:default,sod:fair --same-town true --size s
  --seed 10000 --maps 200 --games 5 --threads 2`; M the same into the same folder with `--size m`; L and XL into another
  one with `--maps 20 --games 1 --days 224`. Every run can be stopped and started again.
- **The judgement:** `h3 rmg games --judge <folder>,<folder>` (`crates/h3-cli/src/rmg/verdict.rs`): per size and custom
  generator each goal with its number, standard error, limit, met or missed; whether "more even than the original's"
  may be said; how large a difference the sample shows four times in five; L and XL reported.
- A script that does all of it, S first, is the session's (`verdict.sh`, not in the repository). It plays with a copy of
  the program and the packs, so that a later build cannot mix in.

### What it takes for the goals' sample

- **It refuses** map seeds below 10 000, fewer than 200 maps or 5 pairs, a gap, game seeds that maps share, two builds, a
  file without its build, other settings than the goals' (levels and water by the seed, one town type on both sides,
  `base:faithful`, Normal, the day limit), other generators, a pair that is there twice.
- **A build** is a hash of the program's file and of the packs' texts, in every result since T7c. A run into a folder of
  another build is refused too; the pilots' folders have none and cannot be gone on with.
- **More games** than the goals' are counted beside the sample and never judged: always the first 200 maps and the pairs
  0 to 4.
- **Seeds without a map for two are left out for all three generators** and the next seed taken. The reading does not
  say this. The original's generator gave no map for two on 14 of 3 000 S seeds and 2 of 1 000 M seeds in T7b's
  comparison of starts (looked at: two of them, one player only), the custom one always did. So 200 seeds give about
  199 maps on S. The judgement names what it leaves out.
- **A game that does not play out** (stuck, hung, panicked) has no score, and the goals do not say how to count it: the
  judgement stops and names it. None of 10 000 pilot games was one. Games with a refused command count, and are named.

### What 200 maps × 10 games can tell

Simulated with T7b's noise (a pair's variance 0.118 on S, 0.084 on M), the errors by the maps' differences:

| | the original's true spread | "more even" is said 4 times in 5 | M's goal is missed 4 times in 5 |
|---|---:|---|---|
| S | 0.13 | from 0.05 down | (no goal) |
| S | 0.16 | from 0.09 down | (no goal) |
| M | 0.18 | from 0.12 down | from 0.24 up |

- **M's goal is mild:** a custom generator of a true 0.22 against the original's 0.18 meets it every second time, one of
  0.20 five times in six.
- **S's 0.15 is held by the estimate alone:** a true 0.15 meets it every second time, 0.12 in 98 of 100, 0.17 in 12.
- T7b stood at S 0.09 and 0.10 (`sod:default`, `sod:fair`; the original 0.13), M 0.20 and 0.15 (0.18); undecided S 1 and
  2 %, M 20 and 24 %; over by day 14 S 23 %, M 3 %. Close to a limit: `sod:fair`'s undecided games on M, both on S by day
  14.

### Costs

One thread, by T7b's games: S 2.3 hours, M 15, L 2.6 (T7a's 77 s a game), XL about 4 (a guess, never played to day 224).
Together about 24 hours, 12 on two threads with the processors free. Increment 5 may change the maps' share of it
(now 0.4 s an S map and 1.3 s an M map by `sod:fair`).

### Not taken, should a goal be missed

- The balance's weights fitted to the games: not better on both sizes (T7b, cross-validated: S 0.12 against today's 0.14,
  M 0.24 against 0.19).
- By template: about 2 000 games each; S's 25 templates are 25 hours a generator.
- More than two players: four on S are not measured; on M no game of eight lost even one player by day 112.
