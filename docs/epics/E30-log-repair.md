# E30 — log: the borders' repair in the engine (increment 3, T3a)

## T3a — the repair ported (2026-12-22, increment 3)

- **Built** (decision 16; the research: `E30-log-borders.md`, `E30-log-optimisers.md`):
  - **`h3-rmg`'s `repair.rs`** (rules RMG-ZON-015 to -017): `Repair` holds a try's noise seed, the sea's target
    and the gates' room. `Repair::zones` runs after step 2, `Repair::coasts` in step 3 with islands, between the
    coasts and the painting. `repair/regions.rs` holds a level's zones as cells, sizes and borders and moves
    cells between them: the flow, the layers, the simple-point test, the borders held, the ground locked.
    Integers only; the level's bounds are reckoned in the module's doc.
  - **Who gets it:** each try of the objective generator, once, from `best_of_tries`. The original's run hands
    `to_step_6` none. The search's probe does not repair (T3a's recommendation), so the search is the reviewed
    one, draw for draw. `connect_water` runs in the real step 2 before the repair, which holds its coasts.
  - **The seed** is one draw of the try's own `Rng` after the search. The original's stream sees nothing of it.
  - **The rivers' rule** (RMG-RDR-015): `RiverInput::leaves_out` is set on objective maps alone. A course that
    would end in `RiverFault::Outside` is recognised before anything of it is painted (`finishes`), so nothing
    half-drawn can stay; its flood's draws are made. The original's run ends there as before.
  - **`Objectives::gate_room`** (0 to `MAX_GATE_ROOM` = 400, `SettingsError::GateRoom`), required in the presets'
    file (`gate_room`), 60 in `sod:default`; the CLI's `--gate-room N` and the provenance's line. Without a preset
    0, as every weight.
  - **`RMG_OBJECTIVE_VERSION` 2.** `RMG_GENERATOR_VERSION` stays 2, the oracle's digests as they were.
  - **`Trace::before_repair`:** the map as the search saw it, for the test that holds the probe to step 2 and for
    whoever measures the repair.
  - **The lab's `port`** is the engine whole, its own repair with it, and takes no style any more; it now records
    the look, the strays and the picture. `port+all` is refused with a message.
  - **The prototype** (`+all` and the like below) has since left the working branch: run it on `e30/borders` or
    `e30/research`. The lab's `drawn+repaired` has this repair.
- **The same cells as the prototype.** A copy of the tree with one noise seed for both ran the lab's repair
  beside the engine's on all 645 cases of two players (work 0.03): 874 steps compared, no cell apart. Two
  differences were taken out of the copy first, both the port's own: the shares of water and rock are rounded
  half up, not down, and the coasts leave the water zones' land bits alone.

### Acceptance

`lab --players 2 --templates --work 0.5 --tries 1 --whole --rows --variants port` (592 cases) and `--every 3` in
place of `--players 2 --templates` (215 cases of all counts). `port+all` is the lab at `f0ee0017f`, run anew:
the engine's search with the prototype's repair.

| | cost | without the sea | maps with a teleport % | teleports | size | worst size | spread | levels | no zone | sea | towns | mines | refused |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 592, `port+all` | 3.8 | 3.2 | 23 | 2.5 | 1.6 | 4.2 | 14.8 | 15.7 | 4.1 | 16.7 | 7.2 | 28.8 | 0 |
| 592, the engine | 3.9 | 3.2 | 22 | 2.5 | 1.6 | 4.3 | 14.7 | 15.8 | 4.1 | 16.7 | 7.2 | 28.8 | 0 |
| 592, the engine, other seeds | 4.0 | 3.3 | 22 | 2.4 | 1.8 | 4.7 | 15.0 | 16.3 | 4.1 | 18.2 | 7.3 | 29.2 | 0 |
| 215, `port+all` | 3.6 | 3.0 | 20 | 1.7 | 1.5 | 4.2 | 14.7 | 15.4 | 4.5 | 16.7 | 7.1 | 29.2 | 0 |
| 215, the engine | 3.6 | 3.0 | 18 | 1.7 | 1.6 | 4.1 | 14.7 | 15.5 | 4.5 | 16.6 | 7.1 | 29.2 | 0 |

- **Map by map** the engine less `port+all` is +0.02 ± 0.04 on the 592 and −0.03 ± 0.07 on the 215: the
  noise's seed is another, nothing else. Teleports gone on 15 maps, new on 11.
- **Other seeds** (`--salt 1`: other maps of the same cases) +0.13 ± 0.17 against the first run.
- **Both profiles,** the census with the preset's own values (`objective --players 2 --seeds 1 --every 3 --whole
  --only objective --work 0.5 --profile …`, 198 cases): `base:faithful` 3.7, `base:strict-fixed` 3.4; sizes 1.6 and
  1.7; towns 7.6 and 7.6, mines 29.4 and 29.4; no map refused, no try lost.
- **The price,** millions of instructions (callgrind), steps 1 to 6 with one try, `--players 2 --variants port
  --tries 1 --work 0.25 --svg DIR --case N`, beside the prototype's in the borders' record:

  | case | the repair | the prototype's | the run | share |
  |---|---:|---:|---:|---:|
  | 40, S, 1 level, normal | 2.2 | 2.1 | 104 | 2.1 % |
  | 312, M, 2 levels, islands | 28.0 | 19.8 | 813 | 3.4 % |
  | 420, L, 1 level, islands | 27.3 | 32.7 | 1 284 | 2.1 % |
  | 576, XL, 2 levels, islands | 91.9 | 85.6 | 3 659 | 2.5 % |

  The layouts are not the record's, so the cells moved differ. At the preset's work the share is smaller.
- **The bench workloads** (`cargo xtask bench-check --lane rmg`): `rmg/generate-xl` +0.07 % (the original's
  maps are the same: the oracle's digests hold), `rmg/objective-xl` 27 581 525 343 Ir, **+3.96 %** over its
  baseline, the later steps on other maps with it. That is past the workload's 2 %: `bench-check` fails until the
  baseline is recorded anew, which is left to the merge, since T3b and T3c move it too. The budget (at most twice
  the original's over the maps of a size, `benches/rmg/budget.sh`) was not counted anew.

### The look

Distance to the original's in its standard deviations, 296 maps each (`--every 2 --variants original,port`):

| level | turns | teeth | straight ≥ 6 | bend 24 | bend 48 | coast turns | coast straight ≥ 6 | thin % | strands % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| none | +0.3 | −0.6 | −0.4 | +0.9 | +1.4 | – | – | −0.2 | −0.1 |
| normal | −0.1 | −0.6 | +0.1 | +0.8 | +0.5 | −0.9 | +1.3 | −0.2 | −0.3 |
| islands | −0.4 | +0.5 | +0.4 | +0.7 | +0.7 | 0.0 | +0.5 | −0.1 | −0.4 |
| underground | +0.2 | −0.7 | −0.1 | +0.7 | 0.0 | – | – | −0.5 | −0.3 |

As the lab's: its worst were 1.3 (`hybrid+all`) and 1.5 (`drawn+all`'s coasts); `bend 48` its tables left out. Six
pictures seen (cases 40, 112, 239, 312, 420, 456): jagged borders, no staircase; the gates' ground shows as lobes on
dense two-level maps (456, 6LM10), as the borders' record says.

### Agent decisions (change freely)

- **The zones keep at least half of what they have,** whatever sea is asked for, reckoned once per level. At the
  usual targets it does nothing; it keeps a target of 10 000 from leaving zones without room.
- **A sea's target of 0** gives a level's zones all of it but the coast a held water zone needs. On islands the
  two cells between a coast and the next zone keep a sea of a quarter to a half whatever is asked for: the reason why
  the lab's islands stood at 44 to 46 % land for 50.
- **`gate_room` is required in the presets' file,** as every value there is, and 0 without a preset.
- **At most 400 cells** for a gate's room: a square of 20, as much as a zone of a small map has.
- **The sea's target is read from the `Objectives` handed to `best_of_tries`,** by `sea_target(water)`; T3c hands
  it the resolved copy. `Some(0)` has its tests.
- **The fence of the coasts** by rows, then by columns: a third of the coasts' instructions less, the same cells.

### Traps

- **With the repair a dirt zone's islets are gone,** which `a_refused_try_is_lost_and_all_refused_end_the_run`
  lived on. The test sets its own sea (4 500) and four tries; at the preset's 2 000 tries were lost only all
  together.
- **The probe's map is the map before the repair:** compare at `Trace::before_repair`, not at step 2's end.
- **`--svg --case N` counts within the filter:** the records' case numbers need `--players 2`.
- **A baseline is built from `git archive`,** not from a tree that is being edited.

### Open

- **The repair in every drawn map** (`drawn+all` with every map repaired, −0.11 ± 0.08) is a switch of the probe:
  `Repair::zones` after `partition` there. Its price was reckoned with the prototype's 18 site pairs a cell; the
  port's is not measured per draw.
- **The room is refused** where the two zones lie more than 8 steps apart or a third one would be cut:
  of 49 connections between levels on eight M maps 40 have 60 cells in common, 32 without it.

## The review (2026-12-22, increment 3)

An independent review found three rules that did not hold. Mended before the pull request merges:

- **A gate's ground left a zone in pieces** (RMG-ZON-017): `settled` looked at zones whose size had changed, and one
  can win from a cut-off piece what it lost. Now every zone that lost a cell is looked at. In 12 000 maps on two
  levels without a search (every size, water, format, both profiles) the old rule left 5 with a zone in pieces, the
  new one none; the review's case (template 43, seed 1771040068) is whole too.
- **A later gate gave an earlier gate's ground away:** a cut-off piece that holds a gate's ground is no longer handed
  on; the later gate goes without its room.
- **What it changes:** maps on two levels alone. Without a search 5 of 12 000 by the first point and 308 (2.6 %) by
  the second; with `sod:default` and its search 0 and 16 of 5 000 (0.3 %), compared by step 2's zones on the same
  layouts with a harness that was thrown away. One-level maps have no gates.
- **"Two islands never touch" was too much said** (RMG-ZON-016): the fence holds for the land an island takes, not for
  coasts step 3 draws too near. The rule now says that the repair makes none touch, and a test holds it to that on
  maps where step 3 did. No map changes.
- **The probe's half** is copied with its `rock`, which had grown with every draw of level 1. Nothing read it there.
- **The annealing's bound:** neither 1/8 nor 1/6 held but by the seed. Over 400 seeds at the test's work the cost of
  one level with a sea ends at 0.127 in the middle and above 1/8 for 225 of them, above 1/6 for 91; two levels at
  0.014 without water and 0.039 with islands. T3b had not made it worse on the whole: before it 272 and 176. The
  test now takes the middle one of 31 seeds against 1/7, 1/25 and 1/16.
- **A zone's base size** below 0 or above 1 000 000 is refused where a pack is compiled: step 2's jagged lines need
  not end with a limit below 0, which a larger size wraps to. A size of 0 ends in RMG-QUIRK-3's typed error, as
  before.
