# E30 — log: the objects placed for balance

## T4d — mines, treasure, towns and guards for balance, a prototype (2026-12-22, increment 6)

Research: feature `lab` only, nothing goes into play's build. Base: `e30/research` 224935008. The bridge's
99 two-player cases and its judge (`E30-log-research.md`); layout `drawn+all --work 0.5 --tries 1`. The
balance: RMG-AIM-020 to -028's total in %, lower is fairer. The look: 0 the originals' median, 1 000 their
95th percentile, the gate.

### What was built

- **`h3-rmg`'s `lab/made.rs`:** the map at step 3's end (`Trace::painted`, `LabPainted`) and a map under
  way (`LabMap`) that goes on with the ported steps 4 to 15, each from any state of the stream, as often as
  asked. From the run's own state it is the run's map: the 10 cases compared (`--every 300`) have the
  bridge's totals to the last digit, and over all 99 `original` and `own` give its 23.3 and 20.6.
- **`lab/aims.rs`:** the candidates below. Integers only, every tie broken by an index.
- **`lab/piles.rs`:** which treasures lie behind which guard; step 10 forgets it.
- **`lab/evened.rs`:** a template's start zones made even (section 4).
- **The lab's `--objects WHAT`** (`examples/lab/objects.rs`): `steps:32` (section 1), `foretold:16`
  (section 2), or ways side by side between semicolons (sections 2 to 5); `--pictures DIR` draws them.
- **`Trace::reseed`:** the hook agreed with `obstacles`; the draws' seeds are the same in both tables.

### 1. How much there is to win, and where

The layout is held; everything after a step is drawn again 32 times, everything before it held. "One map" is
the run's own: 20.6 (treasure 31, mines 37, towns 34, basics 14, rush 19, close 26, shut 1). The draws' own
means lie at 20.1 to 21.5 in every row, so drawing again costs nothing by itself.

| drawn again | total, best of 8 | best of 32 | treasure | mines | towns | basics | rush | close | shut | the total's deviation in a case |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| everything after the layout | 9.4 | **6.5** | 8 | 8 | 8 | 6 | 7 | 22 | 0 | 10.0 |
| the towns held | 8.7 | 6.4 | 6 | 10 | 8 | 5 | 6 | 24 | 0 | 10.3 |
| and the connections | 11.5 | 9.0 | 10 | 14 | 15 | 7 | 10 | 23 | 0 | 8.6 |
| and the mines | 12.4 | 9.1 | 10 | 13 | 14 | 9 | 10 | 23 | 0 | 8.3 |
| and the treasure (obstacles, roads, rivers left) | 14.3 | 12.8 | 17 | 22 | 22 | 10 | 12 | 24 | 0 | 6.1 |
| and the obstacles (roads, rivers left) | 19.5 | 19.5 | 29 | 34 | 33 | 14 | 17 | 24 | 1 | 1.9 |
| only the guards' counts, all places held | 16.0 | 14.9 | 21 | 24 | 24 | 12 | 13 | 25 | 1 | 3.8 |

The seven measures are those of the best of 32. `lab --players 2 --seeds 5 --from 4 --every 30 --work 0.5
--tries 1 --variants drawn+all --objects steps:32`; the row "after the layout" starts after step 3.

- **Nearly all of the unfairness that is left is luck,** and it goes with other draws: 20.6 to 6.5 on the
  same layouts. Treasure, mines and towns fall to a quarter, basics and rush to less than half.
- **`close` stays:** the starts' distance is the layout's (increment 3). At 22 to 26 it is 1.5 points of the
  total, a quarter of what the best maps have left.
- **Where a mine or a town stands matters less than what lies on the way to it.** With all towns and mines held
  their own two measures still halve. The obstacles alone move the total by 6.1 a draw, the guards' counts
  by 3.8, the towns' places by nothing that can be measured.

### 2. A directed search

**On the plan, before the obstacles: it does not work.** The candidates of the first kind choose places
while the map is made, by the ways known then (`Travels::planned`):

| candidate | balance | less `own`, ± standard error |
|---|---:|---:|
| `own`: no choice | 20.6 | |
| `tries=8`: steps 4 to 9 made 8 times, the fairest plan kept | 19.0 | -1.6 ± 1.4 |
| `mines=8`: each zone's mines drawn 8 times, the zones' draws chosen together | 22.1 | +1.5 ± 1.4 |
| `treasures=8`: the same with each zone's treasure | 21.3 | +0.7 ± 1.4 |
| `reach=50`: each pile where it evens the starts most, 50 % of the farthest place's distance or more | 21.7 | +1.0 ± 1.2 |
| `reach=80`: the same, 80 % or more | 20.0 | -0.6 ± 1.1 |
| `tries=8,mines=8,reach=70,swaps,guards`: together | 20.2 | -0.5 ± 1.7 |

The reason: the plan does not foretell the map. Within a case the total on the plan goes with the
finished map's by a correlation of 0.15 after step 9 and 0.30 after step 10 (`--every 90 --objects
foretold:16`, 33 cases); with the loose cells taken as open, -0.07. The treasure's guards and the
obstacles between them decide which way is short.

**On the finished map it works.** Every try is measured on the map itself and kept where it is fairer:

| candidate | tries | balance | other armies |
|---|---|---:|---:|
| `own` | | 20.6 | 20.6 |
| `search=swaps:32`: two treasures of a zone and footprint exchanged, their guards counted for it | 32 cheap | 20.2 | 20.4 |
| `search=counts:32`: a sixth of the guards' counts drawn again | 32 cheap | 15.4 | 17.2 |
| `search=counts:16/swaps:16` | 32 cheap | 16.4 | 17.7 |
| `search=9:32`: treasure and all after it made again | 32 whole | 9.4 | 12.3 |
| `search=3:32`: everything after the layout | 32 whole | 6.4 | 9.5 |
| `search=3:16/counts:16` | 16 whole, 16 cheap | 6.8 | 10.3 |
| the same, `reach=80` | 16 whole, 16 cheap | 7.1 | 10.6 |
| `search=3:8/9:8/12:8/counts:8`: in stages | 24 whole, 8 cheap | 6.8 | 10.0 |
| `search=3:16/counts:16,robust` | 16 whole, 16 cheap | 7.6 | 8.5 |
| `search=3:16/counts:48` | 16 whole, 48 cheap | 6.1 | 10.2 |

- **"Other armies":** the balance of the same map where armies grow to 70, 85, 120 and 140 % of what
  `Fairness` assumes. A search fits the numbers it is given: 6.8 becomes 10.3 there, still half of 20.6.
  `robust` lowers the mean by 60, 100 and 160 % and gets 8.5 there for 0.8 more on the default.
- **Exchanging treasures is not worth it** (-0.4 ± 0.1 for 32 tries), nor is choosing places by travel time.
- **The guards' counts are the cheap lever.** Only the count moves, within the quarter up or down the
  original draws for the same creature and value (RMG-CON-021). A sixth of them at a time is better than a
  24th (14.3 against 15.9 after 100 tries) or a hundredth; after 100 tries little more comes (14.3 at 300
  tries of a 24th).

