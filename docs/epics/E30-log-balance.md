## T4b — the strategic balance measured (2026-12-22, increment 4's research)

- **Built:** `h3_rmg::BalanceMeasure` (`crates/h3-rmg/src/balance.rs`): seven objectives on a finished
  `GeneratedMap`, scores in ten-thousandths as phase 1's (0 fair, `WORST` the worst), per start what it
  gets (`StartMeasure`), a weighted total. Under it `Travels` (`balance/travel.rs`): one flood per start
  over the cells with the game's prices, guards that open as armies grow, teleporters, gates, boats,
  Border Guards. Integers only, no draw, nothing of the generation touched: `RMG_GENERATOR_VERSION`
  still 2. The lab and the census reach it as they reach `LayoutMeasure`; `Travels` is public, so one
  flood serves many judgements.
- **The ids:** RMG-AIM-020 (the travel times), 021 `treasure`, 022 `mines`, 023 `towns`, 024 `basics`,
  025 `rush`, 026 `close`, 027 `shut`, 028 (the sides and the total). `kind = "design"`, confidence
  medium, "to be confirmed at increment 4's refinement".
- **The knobs:** `Fairness` (horizon, contest, the days `basics` and `close` ask, the mines' worth, the
  weights) and in it `Pace` (a day's points, prices, boats, home terrains, how fast armies grow).
- **The examples** of `h3-pack-rmg`: `balance` (the baseline's tables) and `travel` (the check against
  the game's search; it fails on a difference it does not expect). For it `h3-adventure` became a
  dev-dependency (`arch.toml`, a shared path).
- **The numbers** (`docs/rules/surveys/E30-balance.md`, 5 132 maps, 638 sets of eight seeds):
  - the original's mean total 28.5; the best of 2, 4, 8 maps 23.2, 19.7, **17.0**: phase 2's bar;
  - 56 % of the total's variance is the seed's, the rest the template's and the settings';
  - the best of eight by the default judge keeps about 70 % of its gain when armies are half or twice
    as strong.
- **The travel model against the game's search** (546 two-player maps, 309 202 places reached): on the 84
  maps without a teleporter equal everywhere; on the others the search's way is dearer at 1.3 % of the
  places and missing at 2. Both are the search's: it orders by a second cost and holds one way per
  tile. A scratch flood that does the same gave its second cost at every place.

### Traps met

- **A plausible reason is not the reason.** "The search's second cost" looked like the whole answer on 26
  maps; on all 591 a scratch flood ordered by it still left 2 613 of 6 428 differences, and the rest
  were three other things (one way per tile, a Sanctuary, heroes at home elsewhere). Change the model
  to do what the search is said to do and compare exactly.
- **A sample hides the rare template.** Only Newcomers gives a player zones with towns of different types;
  its first hero may be of another town than the main town's, so of another home terrain.
- A prison (62) is the one class that is removed when visited and yet not entered from above: the test on
  "removable" alone let heroes in from the north.
- `generate` succeeds without a town for a player where the start zone finds no place for it:
  `Travels::starts` may be shorter than the players asked for.
- Template names hold line breaks ("Ready or Not"): split and join them before printing.
- The computer's search in the threat mode enters no Sanctuary, buys no boat, steps on nothing picked up.

### Agent decisions (change freely)

- A place goes to who reaches it first, shared by who is less than a day behind; a mine's or a treasure's
  worth falls evenly to 0 over four weeks.
- `beats`, the strongest guard an army beats (1 500 at the start, 6 000, 15 000, 30 000, 50 000 after one
  to four weeks), is my estimate, not measured.
- A treasure without a generator's value counts its creatures' AI value, a dwelling one week's.
- Nine candidates measured and dropped (the survey's section 6); `close` and `shut` absolute.
- The check leaves out what the threat mode cannot do rather than bending the model to it.

### Open

- Whether the measures predict a win: increment 7.
- Boats are checked by hand-made maps only, not against the game's search.
- One measure takes about 3 % of a generation (timed under load, so roughly). It is not tuned; an
  optimiser that moves few objects need not flood the whole map again.

### Questions for the user (increment 4's refinement)

1. **Which measures?** (a) all seven; (b) the least set, `treasure`, `mines`, `rush`, `shut`. Fewer are
   easier to explain and optimise, but (b) no longer sees a missing second town or ore mine.
   *Recommended: (a);* no pair moves together past 0.66.
2. **The weights** 3, 2, 2, 2, 2, 1, 4? (a) as proposed; (b) all equal. *Recommended: (a) until
   increment 7 fits them to games.*
3. **How fast armies grow,** the one guess the ranking depends on. (a) keep the estimate until increment
   7; (b) first measure on games of the computer players which guards an army beats when, a task of its
   own. *Recommended: (a);* phase 2 can be built on it, and a preset can change it.
4. **Templates unfair by nature** (8XM8, Gauntlet and others). (a) always ask for equality: phase 2 then
   works against such a template; (b) ask only for what the template promises each zone; (c) a preset's
   switch. *Recommended: (a) as the default and (c) later:* a custom map is asked to be fair, and who
   wants the template's own shape turns the weights down.
5. **Allies.** (a) sides by their members' mean, now built; (b) also the members of a side against each
   other, at a small weight, so that no ally starves. *Recommended: (a) now, (b) if games show it.*
6. **Water.** (a) heroes buy boats; (b) a map must be fair without. By (b) half of the starts on islands
   are shut in. *Recommended: (a).*
7. **`close`.** Objects do not move it. (a) leave it to phase 1 as a layout objective and only report it
   here; (b) keep it in phase 2's total. And is a week right on S, where the median is 2.9 days?
   *Recommended: (a), with the days set by the size.*
8. **A player without a start.** (a) counts in `shut`; (b) the map is thrown away. *Recommended: (b) in
   the generator, (a) in the measure:* no weight makes such a map playable for that player.
