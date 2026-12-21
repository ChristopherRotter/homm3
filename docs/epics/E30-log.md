# E30 — log

The record of E30's tasks (`docs/epics/E30-custom-map-generator.md`): what each built, measured and
decided, beyond the one line in the epic file. Newest last; grep the task id (`## T1a`), never read
whole.

## T1a — the layout's objectives measured (2026-12-21, increment 1)

- **Built:** `h3_rmg::LayoutMeasure` (`crates/h3-rmg/src/objective.rs`): `LayoutMeasure::new` over a
  `StepState` at step 6's end gives each `LayoutObjective` as a ratio `Measured { value, of }` with a
  `score` in ten-thousandths (0 the best, `WORST` 10 000 the worst, 0 with nothing to measure), and
  per template zone a `ZoneMeasure` (land, target, the errors) for the lab's drawings and T1b's worst
  zones, and per connection a `ConnectionMeasure` (its levels, whether its zones meet, its ways; added
  with T1b). Integers only; one pass over the cells and one flood.
- **The seam:** `StepState` carries the kept template and, from step 6 on, `Connected`, which now
  records per connection the `Way`s step 6 made for it (land, shipyard, gates, monoliths, broken
  monoliths). The original keeps no such record; nothing it does reads it, so no draw or cell moved
  (the phase oracle's digests and the kept maps unchanged, `RMG_GENERATOR_VERSION` still 2).
- **The ids:** `RMG-AIM-001` to `-011` (an *aim*; `OBJ` is the objects' prefix), `kind = "design"`.

  | Id | Name | Unit |
  |---|---|---|
  | 001 | `teleports` | connections made by monoliths |
  | 002 | `shipyards` | connections made by a shipyard |
  | 003 | `unmade` | connections without a whole way |
  | 004 | `apart` | same-level connections without a common border |
  | 005 | `ungated` | cross-level connections whose boxes do not overlap |
  | 006, 007 | `size`, `worst_size` | the zones' mean and worst error against their target |
  | 008 | `spread` | the zones' mean spread (0 a disc) |
  | 009 | `pieces` | land outside its zone's largest piece |
  | 010 | `levels` | the two levels' land per demand |
  | 011 | `no_zone` | cells of no zone |

- **Agent decisions** (change freely):
  - **Shipyards apart from monoliths** (the epic had both as one "fallback ways" objective): on a map
    with water a crossing by sea can be what the user wants, so each has its own weight.
  - **`unmade` added:** RMG-CON-017 skips a monolith that finds no position and still counts the
    connection as made, so a template connection can silently not exist; the natural hard bound (0).
  - **The target share goes with the base size's square, per level.** The original reads a base size
    as a length: it places two zones their bases' sum apart (RMG-ZON-003, -004) and scales a base as
    it scales a position (RMG-ZON-006), so a zone is a disc of that radius and its area goes with the
    square. The input does the same. The share is of the land of the zone's own level; `levels` holds
    the split between them, so the two do not count one fault twice.
  - **The spread by the second moment,** not by the perimeter (the input's Polsby–Popper): step 2's
    jagged borders lengthen every perimeter by their draws, whatever the layout.
  - **A common border by the zone byte,** water included, so the objective says something on islands
    too.
  - A zone's connection to itself (6LM10's zone 13) and step 2's water connections are left out: no
    layout changes them.
- **First numbers** (the oracle's cases, pinned in `the_originals_layouts_are_measured`): on
  `m1-4p-t2` exactly the connections without a common border became teleports; the mean size error
  is 14 to 39 %, the worst zone's up to 81 % (`m2-2p`).

## T1b — the baseline (2026-12-21, increment 1)

- **Built:** `h3-pack-rmg`'s example `layouts` (port-only, threads): every template the original keeps
  × size × levels × water × seeds, stopped after step 6, scored by T1a's measure; and, apart, the time
  of whole generations. The tables, the commands and what they say:
  `docs/rules/surveys/E30-baseline.md` (4 736 cases with two players, 3 870 with every count).
- **The findings the next tasks build on** (the survey's section 1): teleports come almost only from
  zones that do not meet, so `apart` and `ungated` stand in for them during the optimisation; the
  original's zones follow the template's sizes weakly (land with about the base's square root), and
  miss even equal targets by a fifth; the optimiser's budget is about 20 ms on S to 0.7 s on two-level
  XL.
- **Agent decisions** (change freely):
  - **A seed sought per template,** not the original's draw over random settings (the census of E14
    T7e): the draw favours the templates kept for many settings, and a template's row would rest on a
    few maps.
  - **Computer-only players only where a template needs them** (Gauntlet, South of Hell): they change
    which templates are kept, not how a layout is made.
  - **Means, the share of maps with a teleport and the worst zone,** not quantiles: a score is itself
    a ratio over a map's zones or connections. The lab compares on the same seeds, map by map.
