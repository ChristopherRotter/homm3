# E30 — strategic balance: the measures, and the original's maps against them

What E30's phase 2 must beat (E30 increment 4's research, 2026-12-22): seven strategic objectives
(RMG-AIM-020 to -028, `h3_rmg::BalanceMeasure`) on the finished maps the original's generator makes;
what of the imbalance is the template's and what the seed's luck; the travel model against the
game's own pathfinding; what choosing among several maps buys. **The measures stand for
who wins,** and nothing here shows that they predict it; simulated games do (increment 7). The user kept
all seven and their weights on 2026-12-22 (section 10).
Measured on the port alone (E14), so nothing here needs the original data. Every score in per cent of
its worst (0 fair).

## 0. How it was made

```bash
cargo run --release -p h3-pack-rmg --example balance   # sections 3 to 8
cargo run --release -p h3-pack-rmg --example travel    # section 9
```

`base:faithful`, the SoD format, the 53 templates of the packs' merged table (two are both named
6LM10). A **set** is one template with one size, levels, water and number of players: eight maps of
eight seeds, each sought so that the original's own draw takes the template. They differ by luck
alone. One set per template × size × levels × water that keeps it; the players, 2 to 8 as the
template allows, change from set to set. The cases depend on their index alone, so the commands
print these tables again, digit for digit, until the generator, the measures or a template moves.

5 132 maps, 638 whole sets. Refused: 24 cases of 2SM2i(2), which seats two (RMG-QUIRK-24), and four that end
in a typed error (`step 15, the rivers: Outside`, a read off the map).

## 1. What it says

1. **The original's maps are far from fair by these measures.** On the average map the worst-off
   start gets to 56 % of the treasure the best-off gets, 52 % of the mines' income and 60 % of the
   towns' use (scores 44, 48 and 40). The total is 28.5.
2. **A little more than half of it is the seed's luck** (56 % of the total's variance lies between
   the seeds of one set, section 5): of treasure, mines, towns and basics more (60 to 76 %), of
   `rush` and `close` less (44 and 35 %), which follow the template and the size.
3. **Some templates are unfair by nature** (section 4): Dragons, 8XM8, Gauntlet and 2SM2a most, then 4MM2h,
   8XM12, both 6LM10, 5SB0a, South of Hell and 8MM0b. About half of the templates favour no zone.
4. **Choosing the best of eight maps takes the total from 28.5 to 17.0** (section 7): the bar for
   phase 2. It halves treasure, mines and towns nearly, and leaves `close` as it is (37 to 36): how
   near the starts lie is decided before any object is placed. Two maps give 23.2, four 19.7.
5. **The seven objectives say different things.** The closest pairs are mines and towns (rank
   correlation 0.66) and treasure and mines (0.64). Nine more candidates were looked at and dropped
   (section 6).
6. **The verdict leans on one guess, how fast armies grow** (section 8). Armies half or twice as
   strong rank the maps alike but not the same (0.88 and 0.84); the best of eight chosen by the
   default keeps about 70 % of its gain under them. The horizon and the contest matter less (0.91 at
   worst).
7. **Water changes little if heroes buy boats,** and everything if they do not: without boats half of
   the starts on islands are shut in (section 8).
8. **The travel model finds the cheapest ways of the game's rules** (section 9), on land: on maps
   without a teleporter every way is the search's to the point. The sea is not checked.

## 2. The measures

One flood per start from its main town (RMG-AIM-020) gives the time its heroes first stand on each
cell, a day 1 560 points: the game's prices for terrain, roads, diagonals, what is picked up on the
way, monoliths, gates, shipyards' boats. A guard opens when an army beats it: 1 500 of strength (count
times AI value) on the first day, 6 000, 15 000, 30 000 and 50 000 after one to four weeks, evenly in
between. The four weeks are the horizon: a place reached on day *t* counts for the rest of them.

| Id | Name | Weight | What a player says of a map that has it |
|---|---|---:|---|
| 021 | `treasure` | 3 | "they had all the treasure" |
| 022 | `mines` | 2 | "they had twice my income" (gold 1 000 a day, the others 500) |
| 023 | `towns` | 2 | "they had two towns and I one" |
| 024 | `basics` | 2 | "I had no ore for a week" |
| 025 | `rush` | 2 | "the enemy stood at my door first" |
| 026 | `close` | 1 | "we started next to each other" (nearer than a week; on S since decision 22 four days) |
| 027 | `shut` | 4 | "nobody could reach me", or no start at all |

The first five compare the starts: 1 − the least / the greatest. A place belongs to who gets there
first; one less than a day behind shares it. The last two are absolute. **Allies:** the sides are
compared, each by its members' mean, so a team pools what it gets and a larger one is not richer
(RMG-AIM-028). Every number above is a field of `Fairness` or `Pace`, for a preset to set.

What the model leaves out, the same for every start: the rest a day's end loses, one hero's many
errands, fog, and what an army loses to a guard. A start's hero counts as at home on its town's
terrain.

## 3. The original's maps

By the starts a map has, its size, its water and levels. More starts give a worse least and a better
greatest by luck alone, so the scores rise with them.

| starts | maps | total | p10 | p90 | treasure | mines | towns | basics | rush | close | shut |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 4 | 12.5 | 12 | 12 | 0 | 0 | 0 | 0 | 0 | 0 | 50 |
| 2 | 2644 | 22.1 | 9 | 39 | 34 | 39 | 36 | 14 | 16 | 28 | 3 |
| 3 | 986 | 32.0 | 21 | 45 | 50 | 54 | 49 | 23 | 35 | 38 | 1 |
| 4 | 804 | 34.7 | 21 | 48 | 55 | 53 | 38 | 28 | 48 | 47 | 2 |
| 5 | 265 | 39.2 | 30 | 50 | 55 | 67 | 55 | 27 | 51 | 56 | 2 |
| 6 | 223 | 40.1 | 30 | 50 | 61 | 60 | 38 | 39 | 61 | 58 | 1 |
| 7 | 86 | 41.5 | 34 | 48 | 55 | 69 | 59 | 21 | 67 | 69 | 0 |
| 8 | 120 | 43.5 | 29 | 58 | 73 | 71 | 26 | 37 | 69 | 50 | 5 |

| size | maps | total | p10 | p90 | treasure | mines | towns | basics | rush | close | shut |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S | 1120 | 22.8 | 10 | 37 | 35 | 34 | 31 | 14 | 22 | 48 | 2 |
| M | 1679 | 27.3 | 11 | 44 | 41 | 47 | 39 | 18 | 30 | 40 | 2 |
| L | 1286 | 31.4 | 13 | 48 | 49 | 54 | 44 | 23 | 35 | 33 | 3 |
| XL | 1047 | 32.9 | 14 | 49 | 52 | 57 | 47 | 26 | 36 | 26 | 3 |

| water, levels | maps | total | p10 | p90 | treasure | mines | towns | basics | rush | close | shut |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none, 1 | 830 | 27.5 | 10 | 45 | 41 | 44 | 38 | 19 | 29 | 38 | 4 |
| none, 2 | 823 | 29.1 | 12 | 47 | 47 | 47 | 38 | 24 | 29 | 32 | 4 |
| normal, 1 | 832 | 27.1 | 11 | 44 | 41 | 44 | 38 | 18 | 28 | 44 | 2 |
| normal, 2 | 815 | 28.7 | 12 | 46 | 44 | 48 | 40 | 20 | 31 | 37 | 3 |
| islands, 1 | 992 | 28.6 | 12 | 45 | 44 | 51 | 42 | 18 | 32 | 36 | 1 |
| islands, 2 | 840 | 29.9 | 12 | 46 | 46 | 51 | 43 | 22 | 34 | 35 | 1 |

`close` falls with the size, everything else rises: larger maps give the starts more to differ in.
Water and levels hardly matter.

What lies behind `rush`, `close` and `basics`, in days:

| size | nearest enemies: median | p10 | p90 | no way | last start's wood and ore: median | p90 | no way |
|---|---:|---:|---:|---:|---:|---:|---:|
| S | 2.9 | 1.2 | 8.7 | 1.0 % | 1.5 | 4.4 | 1.0 % |
| M | 4.0 | 1.6 | 8.7 | 1.1 % | 2.2 | 5.3 | 0.3 % |
| L | 4.8 | 1.9 | 10.7 | 1.2 % | 2.6 | 6.1 | 0.4 % |
| XL | 5.9 | 2.1 | 12.6 | 1.3 % | 3.0 | 6.7 | 0.9 % |

The nearest enemies are closer than a week on most maps of every size, so `close`'s seven days are
strict, on S above all. **All of this survey is by a week on every size.** Since decision 22 a small map
is asked for four days: there `close` falls by 15 to 20 points and the total by about 1.2, for both
generators (811 pairs of all counts: the original's `close` 52.8 to 35.0, its total 23.5 to 22.4), and
nothing changes on the other sizes.

## 4. The templates: nature or luck

Per set the mean share of each start *zone* over the eight maps, and how unequal those means are; then
the same with each map's starts shuffled, which is what luck alone leaves after eight maps. *By
nature* is the difference, averaged over the five objectives by their weights: near 0 the template
favours no zone, high it always favours the same. The columns after it: the mean total, the best of a
set's eight, then per objective *zones / luck*. The mean depends on the players a template allows
(section 3); *by nature* does so less.

| template | sets | by nature | mean | best of the set | treasure | mines | towns | basics | rush | shut |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Dragons | 13 | 26.1 | 37.2 | 14.6 | 72 / 27 | 59 / 24 | 51 / 23 | 21 / 9 | 7 / 5 | 26 |
| 8XM8 | 10 | 19.1 | 50.0 | 42.6 | 65 / 36 | 68 / 39 | 51 / 33 | 15 / 15 | 59 / 43 | 7 |
| Gauntlet | 13 | 17.7 | 45.7 | 35.7 | 56 / 34 | 46 / 30 | 33 / 18 | 13 / 8 | 82 / 53 | 11 |
| 2SM2a | 7 | 17.4 | 23.1 | 13.0 | 31 / 16 | 48 / 18 | 40 / 14 | 5 / 5 | 28 / 11 | 1 |
| 4MM2h | 4 | 14.2 | 34.6 | 28.1 | 34 / 20 | 49 / 27 | 47 / 26 | 12 / 11 | 37 / 24 | 0 |
| 8XM12 | 6 | 13.5 | 43.0 | 36.4 | 24 / 22 | 64 / 37 | 61 / 36 | 9 / 9 | 59 / 39 | 0 |
| 6LM10 | 10 | 12.0 | 39.2 | 30.5 | 35 / 22 | 58 / 36 | 50 / 31 | 11 / 13 | 31 / 25 | 0 |
| 5SB0a | 14 | 11.2 | 27.2 | 15.0 | 25 / 15 | 51 / 27 | 32 / 17 | 12 / 13 | 23 / 13 | 0 |
| South of Hell | 11 | 10.1 | 35.4 | 24.0 | 38 / 29 | 27 / 23 | 52 / 24 | 26 / 22 | 22 / 17 | 0 |
| 6LM10 | 10 | 9.7 | 41.5 | 33.0 | 32 / 23 | 51 / 36 | 39 / 27 | 16 / 14 | 38 / 27 | 0 |
| 8MM0b | 10 | 8.7 | 38.1 | 26.2 | 36 / 29 | 44 / 32 | 34 / 20 | 16 / 14 | 34 / 25 | 0 |
| Newcomers | 13 | 6.2 | 32.0 | 20.2 | 32 / 28 | 47 / 30 | 36 / 21 | 6 / 7 | 10 / 13 | 0 |
| 2SM2i(2) | 11 | 5.5 | 30.3 | 19.9 | 25 / 16 | 24 / 17 | 21 / 14 | 7 / 8 | 11 / 8 | 30 |
| 7SB0c | 13 | 5.5 | 34.8 | 24.9 | 29 / 23 | 34 / 29 | 29 / 21 | 14 / 14 | 33 / 22 | 0 |
| 4SM3i | 13 | 5.1 | 36.4 | 19.5 | 28 / 23 | 35 / 29 | 33 / 26 | 14 / 13 | 38 / 29 | 5 |
| Ring | 17 | 4.5 | 35.1 | 24.2 | 28 / 23 | 36 / 29 | 31 / 25 | 11 / 10 | 29 / 23 | 3 |
| Meeting in Muzgob | 10 | 4.5 | 35.6 | 23.9 | 32 / 28 | 39 / 31 | 30 / 22 | 13 / 12 | 25 / 23 | 8 |
| 8MM6 | 13 | 4.3 | 29.8 | 18.2 | 28 / 21 | 34 / 25 | 30 / 24 | 10 / 11 | 14 / 15 | 0 |
| 2SM2b | 14 | 4.2 | 21.4 | 8.6 | 19 / 15 | 23 / 15 | 15 / 12 | 9 / 9 | 17 / 11 | 0 |
| 3SM3d | 7 | 4.0 | 21.1 | 11.4 | 15 / 14 | 32 / 17 | 19 / 16 | 6 / 6 | 12 / 9 | 4 |
| 7SB0b | 17 | 4.0 | 30.4 | 16.6 | 26 / 21 | 28 / 22 | 26 / 21 | 11 / 11 | 14 / 13 | 0 |
| 6SM0b | 10 | 3.9 | 31.7 | 19.6 | 24 / 21 | 30 / 24 | 27 / 23 | 9 / 8 | 25 / 20 | 0 |
| 8SM0f | 10 | 3.8 | 28.7 | 19.3 | 29 / 26 | 36 / 25 | 22 / 14 | 11 / 15 | 17 / 17 | 0 |
| 2SM4d(2) | 14 | 3.8 | 27.1 | 15.4 | 24 / 20 | 28 / 23 | 27 / 19 | 9 / 10 | 14 / 13 | 0 |
| Small Ring | 7 | 3.6 | 19.3 | 7.5 | 17 / 14 | 22 / 14 | 16 / 12 | 10 / 8 | 8 / 5 | 0 |
| 2SM2i | 14 | 3.6 | 18.6 | 8.8 | 14 / 10 | 26 / 19 | 17 / 13 | 9 / 9 | 10 / 6 | 1 |
| 8SM0c | 10 | 3.1 | 36.2 | 24.7 | 28 / 25 | 27 / 26 | 16 / 14 | 13 / 12 | 45 / 37 | 1 |
| 4SM4e | 13 | 2.8 | 26.3 | 14.4 | 25 / 19 | 25 / 22 | 22 / 20 | 7 / 7 | 14 / 11 | 1 |
| Monk's Retreat | 10 | 2.6 | 40.7 | 29.6 | 39 / 33 | 26 / 25 | 26 / 22 | 27 / 28 | 30 / 29 | 0 |
| 8MM0e | 7 | 2.5 | 32.7 | 22.6 | 27 / 26 | 29 / 25 | 30 / 21 | 10 / 13 | 22 / 20 | 0 |
| 2SM4d(3) | 14 | 2.5 | 22.9 | 11.5 | 18 / 17 | 23 / 18 | 18 / 16 | 14 / 12 | 15 / 12 | 1 |
| 2SM2h(2) | 14 | 2.0 | 25.3 | 15.2 | 24 / 20 | 21 / 20 | 7 / 6 | 11 / 10 | 20 / 18 | 0 |
| 6SM0d | 14 | 1.6 | 34.4 | 24.4 | 26 / 27 | 24 / 23 | 23 / 19 | 12 / 11 | 26 / 22 | 0 |
| Ready or Not | 17 | 1.4 | 27.4 | 11.1 | 26 / 21 | 26 / 26 | 22 / 24 | 6 / 6 | 8 / 8 | 0 |
| Dwarven Tunnels | 13 | 1.4 | 29.3 | 16.3 | 25 / 25 | 25 / 21 | 22 / 17 | 14 / 16 | 16 / 15 | 2 |
| 4SM0g | 11 | 1.0 | 25.3 | 15.0 | 16 / 17 | 22 / 18 | 16 / 16 | 10 / 9 | 16 / 14 | 0 |
| 2SM2f(2) | 17 | 0.8 | 23.3 | 13.7 | 11 / 14 | 19 / 18 | 13 / 11 | 9 / 8 | 20 / 15 | 2 |
| 2SM2h | 14 | 0.7 | 18.0 | 10.0 | 12 / 9 | 11 / 12 | 13 / 13 | 5 / 5 | 8 / 7 | 0 |
| Golems Aplenty | 11 | 0.6 | 30.6 | 20.4 | 30 / 27 | 16 / 16 | 14 / 15 | 23 / 25 | 22 / 21 | 3 |
| 2SM0k | 14 | 0.5 | 20.8 | 8.3 | 18 / 16 | 11 / 12 | 13 / 14 | 13 / 11 | 6 / 7 | 4 |
| 3SB0b | 14 | 0.4 | 19.7 | 9.5 | 10 / 12 | 21 / 20 | 12 / 11 | 10 / 7 | 7 / 8 | 1 |
| 2SM2f | 17 | 0.4 | 17.8 | 7.2 | 10 / 11 | 16 / 13 | 16 / 13 | 5 / 5 | 4 / 6 | 3 |
| 4SM4e(2) | 10 | 0.3 | 34.2 | 20.9 | 24 / 23 | 28 / 28 | 29 / 28 | 8 / 8 | 21 / 22 | 1 |
| 2SM4d | 22 | 0.1 | 20.0 | 9.5 | 12 / 13 | 15 / 13 | 13 / 13 | 9 / 8 | 7 / 7 | 2 |
| 4SM0f | 11 | -0.1 | 22.5 | 10.5 | 15 / 15 | 14 / 15 | 9 / 11 | 7 / 7 | 19 / 15 | 0 |
| Rise of Phoenix | 8 | -0.4 | 30.9 | 13.0 | 28 / 28 | 19 / 20 | 14 / 15 | 25 / 25 | 24 / 23 | 5 |
| 6SM0e | 7 | -0.4 | 28.1 | 19.9 | 13 / 19 | 21 / 20 | 15 / 17 | 8 / 8 | 24 / 18 | 0 |
| 4SM0d | 22 | -0.6 | 22.3 | 11.8 | 12 / 14 | 19 / 19 | 16 / 18 | 8 / 8 | 11 / 10 | 0 |
| 5SB0b | 14 | -1.2 | 21.7 | 11.6 | 12 / 13 | 16 / 17 | 14 / 17 | 13 / 11 | 10 / 11 | 0 |
| 3SB0c | 10 | -1.5 | 19.7 | 8.4 | 14 / 14 | 12 / 18 | 7 / 10 | 5 / 5 | 7 / 7 | 1 |
| Worlds at War | 13 | -1.6 | 29.4 | 11.0 | 19 / 22 | 25 / 26 | 21 / 23 | 8 / 10 | 7 / 6 | 8 |
| 2SM2b(2) | 13 | -2.3 | 22.2 | 10.2 | 11 / 14 | 13 / 16 | 10 / 13 | 6 / 6 | 11 / 12 | 0 |
| 2SM2c | 7 | -2.4 | 18.2 | 9.5 | 9 / 13 | 6 / 9 | 10 / 12 | 4 / 4 | 5 / 7 | 0 |

- The numbers below 0, down to −2.4, show the noise: what is under 3 says nothing.
- **Why, where the template's rows say it:** *2SM2a* guards both ways out of the first start with 3 000
  and the second's with 12 500. *5SB0a* gives its two computer starts all seven mines and treasures of
  10 000 to 30 000, the human ones wood, ore and less treasure. *Dragons*' starts differ in size (12
  to 30) and mines (one has no wood, three no ore), and lie so far apart that 26 % are shut in.
- **Choosing does not cure nature:** 8XM8, 8XM12 and Gauntlet stay at 36 to 43 even at the best of eight.
  Dragons does come down (37 to 15).
- A high mean without nature (Monk's Retreat, 6SM0d, 4SM4e(2), Rise of Phoenix) is luck, and choice or
  phase 2 can take it away.

## 5. Template or seed

How each score's variance splits between the sets and the eight seeds of one.

| | mean | sd between sets | sd within a set | the seed's share of the variance |
|---|---:|---:|---:|---:|
| total | 28.5 | 8.7 | 9.8 | 56 % |
| treasure | 43.9 | 14.8 | 20.2 | 65 % |
| mines | 47.8 | 15.5 | 21.6 | 66 % |
| towns | 40.2 | 15.4 | 19.0 | 60 % |
| basics | 20.1 | 10.6 | 19.2 | 76 % |
| rush | 30.6 | 19.2 | 16.9 | 44 % |
| close | 37.2 | 24.8 | 18.1 | 35 % |
| shut | 2.5 | 6.5 | 10.7 | 73 % |

## 6. What moves together

Spearman's rank correlation over all maps; below the five kept, the candidates.

| | mean | treasure | mines | towns | basics | rush |
|---|---:|---:|---:|---:|---:|---:|
| treasure | 44 | 1.00 | 0.64 | 0.46 | 0.35 | 0.40 |
| mines | 48 | 0.64 | 1.00 | 0.66 | 0.33 | 0.39 |
| towns | 40 | 0.46 | 0.66 | 1.00 | 0.13 | 0.19 |
| basics | 20 | 0.35 | 0.33 | 0.13 | 1.00 | 0.30 |
| rush | 31 | 0.40 | 0.39 | 0.19 | 0.30 | 1.00 |
| treasure, 1 week | 50 | 0.74 | 0.43 | 0.28 | 0.38 | 0.37 |
| treasure, 2 weeks | 51 | 0.92 | 0.59 | 0.42 | 0.36 | 0.39 |
| mines, 1 week | 44 | 0.46 | 0.71 | 0.44 | 0.47 | 0.38 |
| mines, 2 weeks | 48 | 0.60 | 0.96 | 0.62 | 0.35 | 0.39 |
| land first reached | 53 | 0.81 | 0.76 | 0.55 | 0.33 | 0.41 |
| land in reach | 16 | 0.45 | 0.37 | 0.21 | 0.31 | 0.26 |
| own zone's treasure | 49 | 0.33 | 0.17 | 0.08 | 0.24 | 0.32 |
| own zone's land | 38 | 0.36 | 0.23 | 0.12 | 0.32 | 0.32 |
| breakout | 53 | 0.42 | 0.42 | 0.24 | 0.33 | 0.43 |

Dropped, and why:
- *the shorter horizons:* two weeks rank the maps as four do (0.92 and 0.96);
- *land first reached:* it says what treasure (0.81) and mines (0.76) say, and no player counts cells;
- *land in reach:* small (16) after four weeks, nearly every start reaches nearly everything. What
  tells them apart is who gets there first;
- *the own zone's treasure and land:* they say little of what a start gets to (at most 0.33 and 0.36
  with any of the five), as the neighbours' zones and the guards decide more;
- *breakout* (the time until a start leaves its zone): partly in all five (0.24 to 0.43), and not
  what a player names.

## 7. The best of several

The bar for phase 2: the best by the total of the first *k* maps of each set, and what each objective
is then.

| the best of | total | treasure | mines | towns | basics | rush | close | shut |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 28.5 | 43.9 | 47.8 | 40.2 | 20.1 | 30.6 | 37.2 | 2.5 |
| 2 | 23.2 | 34.5 | 38.0 | 32.6 | 15.4 | 26.3 | 37.2 | 1.3 |
| 4 | 19.7 | 28.4 | 31.4 | 26.3 | 13.9 | 23.4 | 36.7 | 0.8 |
| 8 | 17.0 | 24.0 | 25.9 | 21.1 | 12.6 | 20.9 | 35.7 | 0.8 |

- **The gain is luck,** so it comes from what luck decides: treasure, mines and towns.
- **What it costs:** eight generations. One measure takes 1.3 to 3.4 % of an original's generation with two
  players (`docs/epics/E30-log-fair.md`), more with more starts, so an optimiser that moves objects has
  some 250 to 600 measures in the time of eight maps. It should reach less than 17.0 with them, or
  choosing is the better optimiser.
- **What it is worth under another judge** says section 8: some of any optimiser's gain is only the
  judge's own error.

## 8. Other judges, water, allies

The total under other guesses: its mean, its rank correlation with the default's, what the default's
best of each set is worth under it, and its own best.

| judge | mean | rank correlation | the default's best of the set | its own best |
|---|---:|---:|---:|---:|
| armies half as strong | 30.6 | 0.88 | 21.1 | 17.7 |
| armies twice as strong | 27.0 | 0.84 | 20.0 | 16.7 |
| horizon 2 weeks | 30.9 | 0.91 | 19.9 | 18.8 |
| horizon 8 weeks | 27.7 | 0.99 | 16.4 | 16.4 |
| contest half a day | 29.2 | 0.99 | 18.0 | 17.7 |
| contest 3 days | 25.5 | 0.95 | 15.6 | 14.5 |

The total and `shut` with shipyards' boats and without, and the mines, treasures and towns no start
ever visits:

| water | maps | total | without boats | shut | shut without boats | places nobody reaches |
|---|---:|---:|---:|---:|---:|---:|
| none | 1653 | 28.3 | 28.3 | 4.0 | 4.0 | 4.21 % |
| normal | 1647 | 27.9 | 27.6 | 2.6 | 3.7 | 2.08 % |
| islands | 1832 | 29.2 | 38.6 | 1.2 | 48.7 | 0.73 % |

In a sample traced by hand (each 12th set) those on maps without water were mostly Newcomers' and
Gauntlet's: with few players the connections Newcomers keeps leave whole zones without a way to any
start. The rest were single places enclosed by obstacles.

**Allies:** with the starts of the 1 498 maps of four and more in two teams by turns, the total is 17.1
against 37.4 with each alone. Members even out within a side, so a team map is judged milder: totals
of different team settings do not compare.

**A player without a start:** 94 maps. 80 are 2SM2i(2)'s, which seats two whoever asks (RMG-QUIRK-24); the
other 14 come one or two each from twelve templates: the generator placed one player no main town.

## 9. The travel model against the game's pathfinding

Two-player maps written, read and set up as games; then the computer's search (`h3-adventure`'s
`computer_search_as`, the threat mode) from each start's first hero against the model, at every mine,
treasure and town: once without the monsters, once with them unbeatable. The search steps onto nothing
that is picked up and buys no boat, and the model is asked the same.

| maps | monsters | equal | reached by neither | the search's dearer | on average | at most | by the model alone | otherwise |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 84 with no teleporter | taken away | 23340 | 19120 | 0 | 0 | 0 | 0 | 0 |
| 84 with no teleporter | unbeaten | 4380 | 25522 | 0 | 0 | 0 | 0 | 0 |
| 462 with teleporters | taken away | 253594 | 100996 | 3717 | 104 | 5220 | 2 | 0 |
| 462 with teleporters | unbeaten | 24168 | 213248 | 3 | 36 | 83 | 0 | 0 |

- **What the check found:** a prison is visited from below or beside alone; the model had let heroes in
  from above. Fixed. Nothing else in the model was wrong.
- **What still differs is the search's.** (a) It keeps, per place, the way with the least *second* cost,
  100 dearer per teleporter for each tile of its channel past the first (CPU-PTH-006), not the
  cheapest. (b) It holds one way per tile: a monolith it has walked onto carries heroes off, and that
  one may also arrive there and walk on is lost, so what lies behind is reached the long way round or
  not at all.
- **The proof:** the model's flood, changed for a test to order by that second cost and to hold one
  way per tile, gave the search's second cost at every one of the 309 202 places compared
  (not kept in the code).
- **Left out:** maps with a Sanctuary, which the threat mode never enters; starts whose hero is not at
  home on its town's terrain (all Newcomers, which gives a player zones with towns of different types);
  places inside a monster's zone.
- **Not checked against the game:** boats and landings (hand-made maps in the unit tests alone), the
  time a guard opens (a guess by design), Border Guards (no map here has one).

## 10. What the user decided (2026-12-22, E30 decisions 18 to 20 and 22)

All seven measures with the weights 3, 2, 2, 2, 2, 1, 4; the armies' growth stays the estimate until
increment 7; a template unfair by nature is still asked for equal starts; allies count as one side, by
their mean; heroes may buy boats. `close` asks for four days on S and for a week elsewhere. A map on which
a player has no usable start is thrown away and made again, one on which two sides never meet (`shut`) as
well, and the custom generator draws no template that cannot seat every player.

The generator measures every custom map since E30 T4c (`docs/epics/E30-log-fair.md`, with the custom
generator's maps beside the original's, the price and what the gates do).
