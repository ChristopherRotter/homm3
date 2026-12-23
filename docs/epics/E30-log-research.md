# E30 — log: the research branches joined

## T3a, T3b, T4a, T4b on one branch (2026-12-22, the base for increments 5 and 6)

- **Merged** onto increment 2 with its review's fixes (7971ba92e), a commit each: `e30/optimisers` 3bb152837
  (with `e30/borders`), `e30/look` bf58eab97, `e30/balance` 7c822fdf4. Not `e30/settings` (still at work).
- **By hand:**
  - `partition_level` has the review's parts of step 2: `Crowded`, the free regions, `connects_water`.
  - The lab's `port` keeps the review's rim and the borders' styles.
  - The options of the lab's search moved from `search.rs` to `lab/options.rs`: the example `look` takes the
    lab's `Tuning` without that search.
  - The balance's test map got `GeneratedMap::report`. The catalog has RMG-AIM-012 and -020 to -028.
- **Nothing got lost.** The merged tools and the branches' own binaries on the same cases, map by map:

  | tool | cases | ways | the same |
  |---|---:|---|---|
  | `lab`, `--whole --rows` | 40 | `original`, `port`, `port+all`, `drawn`, `drawn+all`, `hybrid`, `hybrid+all`, `power+power+all`, `symmetric` | 360 of 360 |
  | the same, `--tune seen=1,mend=18` | 40 | `drawn+all` | 40 of 40 |
  | `look measure --every 16` | 40 | `original`, `sea:1`, `hybrid:1`, `noise:0.5` | 160 of 160 |
  | `look measure --every 5 --water normal` | 46 | `kinds:0.6`, `bare:0.6`, `bare` | 138 of 138 |
  | `balance --seeds 2 --players 2 --every 30` | 20 sets | the original | every table |
  | `travel --every 30` | 19 | the original | every table |

  The `lab` rows: `--players 2 --every 15 --work 0.5 --tries 1`. Besides the times only
  one column differs: `port` now tells its rim, which was 0. The review's fixes moved none of these maps.
- **The originals did not move:** the oracle's tests pass with and without the feature `lab`, the digests are
  untouched, `RMG_GENERATOR_VERSION` is 2.
- **Mended in `E30-log-optimisers.md`:** the table "By settings" had the heads of `port` and `port+all` swapped.

### The bridge: one map, three measures

`lab --judge REFERENCE,SCALE` (`lab/judge.rs`) finishes every variant's map to step 15 and gives its look's
score and its balance beside its layout's cost; then each variant less the first one, case by case, and
how the three differences go together (Spearman). With `--rows` the look and the balance of every map.

```bash
lab="cargo run --release -p h3-pack-rmg --features lab --example lab --"
look="cargo run --release -p h3-pack-rmg --features lab --example look --"
$look measure --out ref.txt --seeds 4; $look measure --out scale.txt --again 1
$lab --players 2 --seeds 5 --from 4 --every 30 --work 0.5 --tries 1 --judge ref.txt,scale.txt \
     --variants original,port,port+all,drawn,drawn+all
```

A prototype of increment 5 or 6 becomes a variant of the lab, or a hook in its trace, and is judged at once.
On the same 40 maps of the original the bridge prints what `look report` and `balance` print.

**99 cases, two players, seeds the reference has not.** The look: 0 the originals' median, 1 000 their 95th
percentile. The balance: the total in %, lower is fairer.

| water | variant | maps | cost | look: median | 90 % | above 1 000 | balance |
|---|---|---:|---:|---:|---:|---:|---:|
| all | the original | 99 | 15.4 | 0 | 392 | 2 % | 23.3 |
| all | `port` | 99 | 5.9 | 99 | 845 | 8 % | 21.3 |
| all | `port+all` | 99 | 3.8 | 170 | 1 141 | 15 % | 21.8 |
| all | `drawn` | 99 | 5.1 | 137 | 1 173 | 14 % | 20.4 |
| all | **`drawn+all`** | 99 | 3.4 | 167 | 1 010 | 11 % | 20.6 |
| none | the original | 32 | 15.1 | 0 | 355 | 0 % | 21.9 |
| none | `drawn+all` | 32 | 2.1 | 0 | 427 | 3 % | 18.6 |
| normal | the original | 29 | 17.9 | 0 | 340 | 7 % | 23.0 |
| normal | `drawn+all` | 29 | 3.5 | 495 | 1 267 | 21 % | 18.6 |
| islands | the original | 38 | 13.9 | 82 | 392 | 0 % | 24.7 |
| islands | `drawn+all` | 38 | 4.3 | 158 | 687 | 11 % | 23.8 |

`drawn+all` less the original, case by case, the mean and its standard error:

| water | maps | cost | look | balance | cost and look | cost and balance | look and balance |
|---|---:|---:|---:|---:|---:|---:|---:|
| all | 99 | −12.1 ± 0.6 | +302 ± 65 | −2.7 ± 1.5 | −0.07 | −0.05 | +0.10 |
| none | 32 | −13.0 ± 0.7 | +142 ± 85 | −3.3 ± 2.4 | −0.03 | +0.06 | +0.16 |
| normal | 29 | −14.4 ± 1.1 | +535 ± 124 | −4.4 ± 1.8 | +0.06 | −0.01 | +0.04 |
| islands | 38 | −9.5 ± 0.9 | +260 ± 117 | −0.8 ± 3.1 | −0.13 | −0.22 | +0.10 |

- **The better layout costs a little look:** 11 of its 99 maps are above the limit, of the originals here 2 (5 %
  by the score's making). Six of the eleven have normal water, four of these are off by their coast; without
  water it is one map of 32. The engine's `port` moves the look less (8 %), the repair on it more (+101 ± 44);
  `drawn+all` and `port+all` do not differ (+3 ± 62).
- **The coast's part is the sea's rule, not the search's:** with the look's two kinds of maps (`--tune
  kinds=0.6,bare=1`, a second run of the same cases, `original` and `drawn+all`) none is above by the coast,
  10 % with normal water, 8 % in all; the look +218 ± 60, the balance −1.9 ± 1.7. `shut` is 10 % with normal
  water there, 3 % on the originals: too few maps to tell.
- **The balance hardly moves:** −2.7 ± 1.5 of 23.3, better on 58 maps and worse on 41. A fair map has to come
  from increment 6's objects.
- **No measure's gain is the other's loss:** the three correlations of `drawn+all` lie within ±0.10, what chance
  alone gives. The greatest of the other variants, +0.24 for `port`'s look and balance, is no trade either:
  they get worse together. So the layout's cost foretells neither, and a prototype has to be judged by all
  three.

**Agent decisions** (change freely): the bridge is an option of the lab, not a tool of its own, so every variant
has it; the look's score counts below 0 and is cut at 10 000 in the differences; the balance is `Fairness`'s
default total.

**Traps:**

- **The look's reference holds the baseline's own first four seeds.** A map of `--seeds 1` is compared with
  itself there; the lab warns. Take the fifth seeds, as above.
- **`balance` draws its own seeds** (`Case::again`), so its means are of other maps than `lab`'s or `layouts`'.
- **The borders' repair reads step 2's connections of the water zones.** The engine's probe leaves them out
  since the review (`connects_water`), the lab's `LabProbe` makes them. A repair inside the engine's probe
  needs them back, and with many water zones they take longer than all the rest.

**Open:** 99 cases, one run, two players; the rows by water are of 29 to 38 maps. No question for the user.
