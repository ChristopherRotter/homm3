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
  24th (14.6 against 16.2 after 100 tries) or a hundredth (16.4 after 300).
- These runs have no sea rule and no gate of the look. Everything below has both.

### 3. The decision numbers

With the user's sea rule (RMG-Q6: `--tune kinds=0.6,bare=1`) and the look as a gate: a map past 1 000 loses to
any within. *Whole* tries make everything after the layout again; *cheap* ones a sixth of the guards' counts.
`robust` as above. "Fresh": 99 cases of other seeds and other settings (`--seeds 6 --from 17 --every 36`),
never used while tuning.

| cases | map | balance | other armies | treasure | mines | towns | basics | rush | close | shut | look: median | 90 % | above 1 000 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the 99 | the original | 23.3 | 23.0 | 38 | 41 | 39 | 13 | 16 | 26 | 3 | 0 | 392 | 2 % |
| | `drawn+all` | 21.3 | 21.1 | 32 | 39 | 33 | 14 | 17 | 25 | 4 | 102 | 851 | 8 % |
| | 30 cheap | 16.6 | 17.9 | 23 | 27 | 26 | 12 | 13 | 24 | 4 | 102 | 851 | 8 % |
| | 100 cheap | 14.6 | 17.1 | 19 | 23 | 23 | 12 | 12 | 23 | 3 | 102 | 851 | 8 % |
| | 1 whole, 30 cheap | 11.4 | 14.3 | 15 | 17 | 19 | 10 | 11 | 24 | 0 | 111 | 801 | 5 % |
| | 3 whole, 100 cheap | 8.2 | 12.0 | 9 | 10 | 13 | 7 | 10 | 25 | 0 | 137 | 730 | 4 % |
| | the same, robust | 9.4 | 10.9 | 11 | 13 | 15 | 8 | 10 | 25 | 0 | 115 | 730 | 4 % |
| | **15 whole, 100 cheap, robust** | **6.6** | 7.9 | 7 | 7 | 9 | 7 | 7 | 24 | 0 | 78 | 686 | 2 % |
| fresh 99 | the original | 23.3 | 23.0 | 37 | 43 | 39 | 13 | 17 | 26 | 3 | 72 | 1 124 | 12 % |
| | `drawn+all` | 21.3 | 21.2 | 33 | 39 | 34 | 12 | 14 | 23 | 5 | 173 | 1 257 | 13 % |
| | 100 cheap | 14.9 | 17.7 | 21 | 26 | 25 | 10 | 9 | 23 | 3 | 173 | 1 257 | 13 % |
| | 3 whole, 100 cheap | 9.6 | 13.0 | 11 | 15 | 16 | 8 | 7 | 21 | 2 | 84 | 976 | 9 % |
| | the same, robust | 10.2 | 11.9 | 11 | 16 | 17 | 8 | 8 | 22 | 2 | 84 | 976 | 9 % |
| | **15 whole, 100 cheap, robust** | **7.7** | 9.1 | 8 | 12 | 11 | 7 | 8 | 21 | 1 | 200 | 848 | 7 % |

- **Less `drawn+all`, case by case:** the best -14.8 ± 1.3 on the 99 and -13.6 ± 1.2 on the fresh ones; 3 whole
  and 100 cheap -13.1 ± 1.2 and -11.7 ± 1.0; 100 cheap alone -6.7 ± 0.6 and -6.4 ± 0.7. Tuning did not
  flatter them much. On the 99 the best is above 10 in 9 cases, `drawn+all` in 78.
- **Water:** islands stay the least fair (the best: 8.0 and 9.0; no water 5.4 and 5.0).
- On the fresh cases 12 % of the original's own maps are past the gate, so 7 % is not a loss of look.

**More players** (seeds and settings as they fall, a small sample: `--players N --seeds 6 --from 5 --every 252`):

| players | cases | the original | `drawn+all` | 100 cheap | 3 whole, 100 cheap | the same, robust |
|---:|---:|---:|---:|---:|---:|---:|
| 3 | 11 | 33.8 | 35.0 | 27.1 | 18.4 | 19.3 |
| 4 | 10 | 29.4 | 36.1 | 28.0 | 21.2 | 21.8 |
| 8 | 3 | 47.0 | 40.5 | 36.3 | 31.8 | 35.0 |

It helps there too, less with each start: the measure compares the best and the worst start, and
luck has to be even for all of them at once.

**What the template promises holds,** checked on every map (`LabMap::held`, the lab's second table and rows):

- *Towns:* in all 1 436 zones of the 99 cases as many as in `drawn+all`. *Mines:* 7 or 8 zones differ by a
  mine that found no place, as between two draws of the original's.
- *Value:* a zone's piles are worth 0.71 to 1.40 times what `drawn+all`'s are (the tenth and the ninetieth
  percentile), the median 1.00; another plain draw: 0.59 to 1.48. The maps' sums: 0.98 to 1.00.
- *Guards:* each count is within a quarter of its value's middle, each creature within its rule (RMG-CON-021), as
  a check on every guard of every map; the exceptions are the original's own (0.01 a map).
- *Ways:* the whole tries are the original's own steps, which keep the ways free; the cheap ones place nothing. The
  places no start reaches: 15 to 18 of 497 a map, `drawn+all` 20, the original 9 of 407. More of them in the drawn
  layouts than in the original's: not looked into, it is the layout's.

`lab --objects same`: 100 of 100 maps made step by step from the run's own state are the run's (50 cases,
`original` and `drawn+all`).

### 4. Templates unfair by design

The eleven of the balance survey (Dragons, 8XM8, Gauntlet, 2SM2a, 4MM2h, 8XM12, both 6LM10, 5SB0a, South of
Hell, 8MM0b), at their own numbers of players: `--only ... --seeds 6 --from 5 --every 12`, 49 cases. `even` gives the
start zones the mean of what they promise (mines, towns, treasure, strength, the guards on their ways out).

| template | cases | the original | `drawn+all` | 3 whole, 100 cheap | `even` | `even` and the tries |
|---|---:|---:|---:|---:|---:|---:|
| 6LM10, both | 10 | 26.0 | 25.3 | 9.6 | 24.7 | 8.2 |
| 2SM2a | 7 | 22.5 | 24.2 | 11.4 | 22.7 | 9.6 |
| 5SB0a | 2 | 32.2 | 20.0 | 12.5 | 21.2 | 9.5 |
| 4MM2h | 2 | 32.7 | 28.6 | 18.9 | 24.3 | 17.8 |
| Dragons | 11 | 37.6 | 42.2 | 29.8 | 45.3 | 29.9 |
| 8MM0b | 6 | 38.5 | 41.4 | 31.6 | 45.4 | 28.0 |
| 8XM12 | 7 | 43.3 | 46.3 | 33.2 | 42.5 | 33.0 |
| 8XM8 | 2 | 45.7 | 45.3 | 33.1 | 45.3 | 33.1 |
| Gauntlet | 2 | 45.1 | 56.5 | 56.7 | 36.5 | 40.3 |
| all | 49 | 34.2 | 35.9 | 23.8 | 35.3 | 22.0 |

South of Hell had no case among them.

- **Asking for fairness does not change what these templates are.** The tries draw as the original does, so no
  zone gains or loses by rule: over the cases of 6LM10, 8XM12 and Dragons the zones' mean values per cell
  before and after go together by 0.91 to 0.99, the rich ones stay rich. What goes is the bad luck on top: 35.9 to 23.8.
- **They stay less fair than the others** (two players: 11.9 against 5.7 with the best). What is left is the template.
- **Making the start zones even is not worth it:** -1.8 ± 1.0 more, and without the tries -0.6 ± 1.8. In 21 of the 49 cases
  the starts that play are promised the same already; the unfairness is in the web of zones behind them. And it costs
  character: on Dragons with two players the richer start's treasure falls from 16 000 to 12 125 and the poorer one's
  mines rise from 1 to 3; where each start has a mine of another kind, the mean rounds to none and all lose it.

### 5. The look: a gate or a term

16 whole and 16 cheap tries on the 99 cases, no sea rule (`drawn+all`: 20.6, 11 % above):

| the look | balance | look: median | above 1 000 |
|---|---:|---:|---:|
| not asked | 6.8 | 121 | 7 % |
| a gate at 1 000 | 7.6 | 121 | 4 % |
| a term, 5 points of balance for each 1 000 | 6.8 | 90 | 6 % |
| a term, 20 points | 7.0 | 46 | 6 % |

- **The look costs next to nothing,** 0 to 0.8 of 14 points: every try is a map as the original makes it, so
  balance and look are chosen from independent luck. Without the gate the look does not get worse.
- The cheap tries move no object: the look stays as it is, to the point.
- The 4 maps of the 99 past the gate after 3 whole tries were past it before (`drawn+all`: 8); after 15, 2 are left. Their
  fault is mostly the layout's, which the tries hold.

### 6. The price

Callgrind, two players, one case each, in million instructions (`--every 100000`, the differences between
runs with 4 whole or 4 cheap tries more):

| case | the original's whole run | `drawn+all`'s | a whole try | a cheap try | times the original's: now | 30 cheap | 100 cheap | 1 whole, 30 cheap | 3 whole, 100 cheap | 15 whole, 100 cheap, robust |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S, one level | 305 | 438 | 352 | 3.3 | 1.4 | 1.8 | 2.5 | 2.9 | 6.0 | 22.5 |
| M | 1 264 | 1 778 | 1 248 | 12 | 1.4 | 1.7 | 2.4 | 2.7 | 5.4 | 19.6 |
| M, two levels | 1 529 | 3 339 | 2 074 | 18 | 2.2 | 2.5 | 3.4 | 3.9 | 7.5 | 26.6 |
| L | 2 650 | 4 386 | 2 250 | 39 | 1.7 | 2.1 | 3.1 | 3.0 | 5.7 | 19.5 |
| XL | 6 792 | 11 507 | 6 871 | 42 | 1.7 | 1.9 | 2.3 | 2.9 | 5.4 | 19.0 |
| XL, two levels | 7 128 | 15 026 | 9 492 | 110 | 2.1 | 2.6 | 3.7 | 3.9 | 7.7 | 27.4 |

- **A whole try costs the original's whole time again** (22 ms on S to 689 ms on XL with two levels, the lab's
  table), a cheap one about 1 % of it. The user's limit is twice the original's time on average (RMG-Q6): only cheap
  tries come near it.
- **73 % of a whole try is step 13's fill** (case M: `Fill::score` 70 %), the treasure 15 %. A cheaper fill for
  custom maps (increment 5) would make a try cost about a third.
- A measure costs 1 700 to 3 300 instructions a cell with two starts, a flood a start; `robust` three times that.
- **`robust` is not worth its price where there are few tries.** For it a map with 3 whole and 100 cheap tries pays what two more
  whole ones cost. In the exploring run (a 24th of the guards at a time) 7 whole tries by one pace had 7.5 and by other
  armies 10.9, 3 robust ones 10.2 and 11.4, 3 by one pace 9.2 and 12.4. With 30 cheap tries alone it is 17.5 and 17.4
  against 16.6 and 17.9. With 15 whole tries it adds an eighth to the price.

**An integer port needs little:** the search, the draws and the balance are integers already, in `h3-rmg` behind `lab`.

- The steps 4 to 15 called again from a kept state: `Frame`'s second half as a function of the map at step 3.
- The tries' seeds from the map's own seed (splitmix's mixing, as here), the count of tries a setting, never a clock.
- Memory: one more map while a try runs. Coverage and property tests as for the rest.
- A faster cheap try: only a guard that a start waits for matters, and its change moves only the ways behind it.
  Not tried; my guess is a third of the price or less.
- The look's judge stays in the lab: it needs the reference's floats, and section 5 says it isn't missed.

### 7. The pictures

`/home/user/wt/pictures/objects/{64,814,2134}.png` (S, M, L with islands). From the top: the original, `drawn+all`,
100 cheap, the best. Left the map; right who stands where first: a colour a start, white both within a day.

- **The left column gives nothing away.** Another draw of the same layout: towns, terrains and zone borders stay,
  roads, thickets and piles lie elsewhere, as between two of the original's maps. In row 3 only numbers changed.
- **The right column is what a player feels.** *2134* (59.2 to 8.9): in `drawn+all` one side holds the sea and six islands
  while the other sits on its own; in the best both sail at the same time. *64* (34.2 to 2.2): the starts could not reach
  each other, now they can. *814* (28.7 to 3.5): one side had two thirds, now the middle is open to both.
- *814*'s row 3 shows the cheap tries' limit: 7.7 by the measure, 18.7 by other armies. One guard's count decides when
  both may enter the south. The best with `robust` has 3.5 and 4.0.

### What was checked

- `cargo fmt`, clippy with and without `lab`, `check-arch`, `check-rules`, `check-stubs`, `check-docs`; the tests of `h3-rmg`
  (367, with and without `lab`) and `h3-pack-rmg` (67, the oracle's corpus among them). `RMG_GENERATOR_VERSION` stays 2, no digest
  moved. Not run: the coverage, the full verify.
- The commands behind sections 3 to 6, each with `--players 2 --seeds 5 --from 4 --every 30 --work 0.5 --tries 1
  --variants drawn+all --tune kinds=0.6,bare=1 --judge ref.txt,scale.txt` where nothing else is said:
  `--objects "original;own;search=counts:100;search=3:3/counts:100,gate;search=3:3/counts:100,gate,robust;search=3:15/counts:100,gate,robust"`,
  and `"own;search=counts:30;search=3:1/counts:30,gate"`. The reference and the scale are the bridge's.

### Agent decisions (change freely)

- The seeds of the tries, a sixth of the guards at a time, 100 cheap tries, the gate's form (a map past it loses to
  any within), the armies' paces of `robust` (60, 100, 160 %) and of the check (70, 85, 120, 140 %).
- The draws are the original's own (`rand % s - rand % s` for a count), not picked at its range's ends.
- The exploring runs stay without the sea rule, which came later; sections 3, 4 and the counts' curve have it.
- `balance.rs`: one place's gains are a function of their own now (`gains`), the results unchanged.

### Traps

- **The plan does not foretell the finished map** (section 2). Whoever judges before step 13 judges something else.
- A search wins on the numbers it is given: always print the balance by other armies too.
- Step 13 draws its obstacles in one stream over the map: any change before it, however small, moves all of them. A
  local change of the piles cannot be judged by itself.
- With both starts waiting for one guard, the measure calls all behind it even. It is, but who wins the guard takes all.

### Open points

- Only three cases at eight players. The measure compares the best start with the worst, which many starts make hard. Not tried:
  another measure there.
- Whether the search for a layout (increment 3) could take the balance's `close` in; no try here changes it.
- The price of a try with increment 5's fill.

### Recommendation: increment 6's scope and tasks

**Build tries on the finished map, not a placement by rules.** The original's placing stays as it is; the map that
is fairest of a few is kept.

1. **T6a, the cheap tries:** steps 4 to 15 callable from a kept state, the balance measure out of the lab's seam into
   a custom run, 30 tries of the guards' counts, the balance before and after in the map's report. Expected: 21 to 17.
2. **T6b, the whole tries:** a setting "fairness" with its number of whole tries: 0, 1 or 3, later up to 15.
   Expected with 3: 8 to 10.
3. **T6c, the cheap tries' speed:** only the guards that count, the ways behind them. Then 100 instead of 30.
4. **T6d, the checks:** what the template promises as a property test (`held`'s rules), the two-player sets again.

Not to build: places by travel time, draws by zone, tries of the plan, exchanged treasures, even start zones. After
increment 5, because its fill sets the price of a whole try.

### Questions for the user

1. **How much time may fairness take?** (balance; time in the original's run, now 1.4 to 2.2)
   - A: 30 cheap tries for every map: about 17; 1.7 to 2.6 times.
   - B: and one whole try: about 11; 2.7 to 3.9 times.
   - C: 3 whole and 100 cheap: 8 to 10; 5.4 to 7.7 times, a small map takes 0.1 s more, an XL one with two levels 4 s.
   - My pick: **A for every map, C as the setting "fair" the player can switch on.** A keeps close to the limit; C is where most of the gain is.
2. **Which armies count?** One pace of growth as in `Fairness`, or the mean of three (`robust`)? At equal tries one pace is 1 point
   better by its own numbers and 1 worse by all others, but three cost what two whole tries do. My pick: **one**, and three only
   if the setting goes to 15 tries.
3. **Templates unfair by design:** leave their rows alone and only take away the bad luck, or give their start zones the
   same? My pick: **leave them**; making them even wins 2 points and costs them their character. The map's report can say that the
   template itself is unfair.
