# E30 — log: the fairest map of a layout

## T6a, T6b, T6d — whole and cheap tries on a finished layout (2026-12-23, increment 6)

- **Built, the redraws** (T6b, RMG-AIM-030, `crates/h3-rmg/src/redraws.rs`): an attempt goes through steps
  4 to 15 again from the kept state after step 3, `Objectives.redraws` times, each from a stream of its own.
  All are made and the fairest is kept. The order they are compared by: how far the gates' refusals are from
  none, a map not to be kept last; then the layout's excess over its bounds, since step 6 makes the
  connections anew; then the balance's total. Between equals the earlier one wins.
- **Built, the recounts** (T6a, RMG-AIM-031, same file): on that map each guard's count is drawn again with a
  chance of one in six, as the original draws it for the value the guard was made for, `Objectives.recounts`
  times, each time from the fairest counts so far. Creature and place stay, so the look does too.
- **Another redraw comes before another attempt:** all of an attempt's redraws are made before its map is
  judged. No more than the preset's are made for a refused layout: of 202 attempts the first map was refused in
  15; the next redraw passed in 7 of them, a further one in 12 of 72, a new attempt in about 93 of 100.
- **The report is the kept map's:** the layout's report is measured again after the redraw's step 6. The report
  of the finished map says what every redraw got, which was kept, how many recounts were, and the balance
  before and after; the CLI prints a line each (`redraws:`, `recounts:`), the provenance has `--redraws` and
  `--recounts`.
- **Built, the presets:** both numbers by map size and levels. `sod:fair` is a `[[variant]]` of `sod:default`:
  its own redraws and recounts, all else the default's, so the days between two starts, the bound on `shut`,
  the seas and the layout's work can never differ between the two.
- **The streams:** bits 40 to 47 of the layout stream's seed hold the redraw's number, 48 to 63 the
  recount's, so none depends on how many follow. The attempt's number stays in 32 to 39.
- **The original's maps and the custom ones without tries have not moved:** 498 maps (the original's generator
  in all three formats and `sod:default` with 0 and 0; every size, level and water, two and four players)
  were the same byte for byte as `e30/inc4`'s at b1c96c6c2; 6 cases ended in the same error in both.

### T6c — the recounts keep whole floods

The interface for a map under change (`TravelFrame`, `Crossing`; `E30-log-flood.md`) was built into the
recounts and compared: guards changed one by one, `refresh`, `undo` where the counts do not win. The same maps
and reports to the byte in 12 of 12 cases with 200 recounts. Its price, callgrind, millions of instructions
for 30 recounts, one map a line:

| starts | | S, 1 | S, 2 | M, 1 | M, 2 | L, 1 | L, 2 | XL, 1 | XL, 2 |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| two | a whole flood each | 22 | 35 | 78 | 141 | 143 | 353 | 331 | 566 |
| | `Crossing` | 17 | 32 | 87 | 158 | 187 | 739 | 843 | 912 |
| eight | a whole flood each | 61 | | 235 | | 435 | | 739 | |
| | `Crossing` | 78 | | 158 | | 574 | | 1153 | |

A recount touches one guard in six all over the map, so most of it is flooded again anyway, and the refused
ones are undone. It wins on small maps with two starts and on the medium one with eight, where a recount is
cheap already, and loses up to one and a half times elsewhere. The recounts stay with a whole flood each: one way,
less code. A search that moves one thing at a time (increment 5) is what `Crossing` is for.
