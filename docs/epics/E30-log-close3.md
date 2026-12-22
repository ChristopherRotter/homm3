# E30 — log: increment 3 measured to its close (T3d)

## T3d — the budget with the fill, the baselines, the census (2026-12-22, increment 3)

Measured at 89296c3ef (T3a, T3b, T3c and step 13's fill together), the preset `sod:default` as it stands. No
engine file changed here. The review's fixes to T3a (a48f8f58d) came after and are merged; with `sod:default` they
change 16 of 5 000 maps with two levels (0.3 %), none with one (`E30-log-repair.md`, "The review"). So the census
and the budget's table were not run again; the bench baselines are of the merged build.

### Decision 17, line by line

| | asked | measured | |
|---|---|---|---|
| the census cost, 4 736 two-player cases | at most 4 % | 3.3 (without the sea 3.1; the original 14.0) | met |
| every template | under the original's | 48 of 48, with and without the sea; all counts 53 of 53 | met |
| teleports | under 11.5 | 1.6 | met |
| unmade | under 0.26 | 0.00 | met |
| size | under 21.6 | 1.6 | met |
| worst size | under 44.8 | 4.2 | met |
| spread | under 18.2 | 14.7 | met |
| levels | under 34.2 | 15.1 | met |
| no zone | under 10.1 | 4.9 | met |
| sea | under 20.8 (the nearer kind; 53.3 by the old targets) | 6.6 | met |
| equal starts | under 24.1 | 5.7 | met |
| the budget (decision 20: the original's cost before the fill) | at most 2 per size | 0.94 to 1.48 | met |

Nothing fails, so phase 1 can close. The equal starts are asked for here because the preset gives them a weight since
T3b. Not measured: how a map looks and how fair it is (increment 4).

### The budget

`benches/rmg/budget.sh --each`, the same 222 maps as increment 2's table: every number of players, the three waters, the
first 15, 9, 7 and 6 seeds of a size that the original makes. Millions of instructions a map; *worst* is the
worst map's ratio to its own old cost.

| size, levels | maps | original before | today | ours, increment 2 | ours | search | a try | rest | a pair | to before | worst | to today's | work, million pairs | work at 1.9 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| S, 1 | 45 | 242 | 109 | 453 | 300 | 192 | 32 | 75 | 113 | **1.24** | 2.28 | 2.75 | 1.7 | 3.1 |
| S, 2 | 45 | 396 | 211 | 728 | 508 | 311 | 58 | 139 | 104 | **1.28** | 2.08 | 2.40 | 3.0 | 5.4 |
| M, 1 | 27 | 1 244 | 482 | 2 049 | 1 187 | 684 | 200 | 303 | 109 | **0.95** | 2.47 | 2.46 | 6.25 | 17.0 |
| M, 2 | 27 | 1 587 | 808 | 2 560 | 1 671 | 779 | 290 | 602 | 98 | **1.05** | 2.35 | 2.07 | 7.95 | 21.7 |
| L, 1 | 21 | 2 984 | 1 231 | 4 462 | 2 802 | 1 487 | 534 | 781 | 112 | **0.94** | 2.32 | 2.28 | 13.25 | 38.8 |
| L, 2 | 21 | 4 315 | 2 521 | 8 173 | 6 322 | 3 501 | 1 091 | 1 730 | 100 | **1.47** | 2.97 | 2.51 | 35.0 | 53.8 |
| XL, 1 | 18 | 5 846 | 2 986 | 11 060 | 8 659 | 5 753 | 1 462 | 1 445 | 111 | **1.48** | 2.77 | 2.90 | 52.0 | 74.1 |
| XL, 2 | 18 | 8 260 | 5 107 | 13 948 | 11 352 | 5 752 | 2 555 | 3 046 | 97 | **1.37** | 2.69 | 2.22 | 59.5 | 104.4 |

- **Against the old cost** (decision 20, RMG-Q7) every size has 0.94 to 1.48 of the 2 it may take. Before the fill it was
  1.49 to 1.89.
- **Against today's cost** it is 2.07 to 2.90. That judges nothing any more.
- **The map alone** passes twice its own old cost on 31 of 222 (26 with islands, 5 with normal water, none without
  water); L with two levels has the worst, 2.97.
- **The room left** (last column, the five per cent kept): 1.4 times the work on XL with one level, 1.5 on L with two, 1.8 on S
  and on XL with two, 2.7 to 2.9 on M and on L with one. The presets' work stays as it is; increment 6 spends
  that room on several finished maps (decision 21).
- **The script** now takes the old costs as fixed numbers per size, judges by them (**over** and exit 1 above 2) and
  prints today's ratio beside it. Its default sample is the one those numbers come from; with another it judges nothing.
  They are the per-map counts of increment 2's runs, not a new build of the old commit: seeds, templates and players are
  the same, and the fill changed no map.

### The bench baselines

Set with `cargo xtask bench-check --update --workload <name>` on the build with the review's fixes merged; their
descriptions say the same.

| workload | before | now | |
|---|---:|---:|---|
| `rmg/generate-xl` | 12 349 639 133 | 7 823 669 819 | −36.7 %, the fill |
| `rmg/objective-xl` | 26 530 505 251 | 20 328 082 746 | −23.4 %: T3a, T3b and T3c +16.1 % (30 807 632 433, T3b's record), then the fill −34.0 % |

The review's fixes and the merged `master` do not show in them: the budget's runs of the same two maps at 89296c3ef
sum to 7 822 and 20 327 million.

### The census

The tables: `docs/rules/surveys/E30-baseline.md`, section 6. The original's rows are the baseline's, 102 of 102.

- **Which comparison holds.** The preset's cost has the sea in it, and since T3c the two generators' seas are
  measured against different targets: the original's against 20 % with normal water, ours against the drawn one.
  So the cost with the sea is each generator by its own aim, no comparison; the cost **without the sea** is
  one. To let the sea into it all the same, the example now also measures the original's sea against the
  nearer of what the preset asks for (dry or 45 %), the most lenient count for the original:

  | | original | ours |
  |---|---:|---:|
  | the cost, each by its own targets | 15.8 | 3.3 |
  | **the cost without the sea** | **14.0** | **3.1** |
  | the cost, the original's sea by the nearer kind | 14.4 | 3.3 |
  | all counts, the same three | 16.9, 15.1, 15.4 | 3.5, 3.4, 3.5 |

  Every one of the three is under the original's on every template.
- **The equal starts are in the cost,** which they were not when decision 17 named 4 %. They score 5.7, above the
  mean, so without them the cost would be lower still.
- **What stays above 4 %** (decision 17 asks it over all, so none of it fails): S with two levels 4.6 (its
  `levels` 24.6, its `no_zone` 7.7 for the original's 4.6), the islands with two levels 5.6, and nine templates of 48,
  from 8SM0c (5.9) to 8XM8 (4.6).

### The refusal at step 6 (`Outside`)

| | the original's | ours |
|---|---:|---:|
| the census, 4 736 two-player cases | 1 | 0 |
| all counts, 484 of the baseline's cases (481 with a layout) | 0 | 0 |
| all of the baseline's all-counts cases, 3 869 | 1 | – |
| T3b's runs (`E30-log-search.md`), some 6 000 | – | 1 |
| together | 2 in some 8 600 | 1 in some 11 000 |

About one map in 5 000 to 10 000 for either; two and one are too few to tell them apart. A river the original
cannot finish (step 15, two of the all-counts run) is left out of ours (T3a), so this is the one refusal known
that an objective map can still meet.

