# E30 — log: the borders' teeth and the islands' coasts (increment 4)

## The repair's borders like the original's (2026-12-22, increment 4)

T4d's look found the custom maps' zone borders too smooth and their coasts straight too long
(`E30-log-guise.md`, "What refuses the custom maps", points 2 and 3). Found out what does it, and mended.

### Which part does it

The same layouts with parts of the repair switched off, 452 two-player cases of M to XL, cut off after step 6; the
median place in the original's deviations (`zones_teeth`; `coast_straight` with islands). The switches were
a patch that was thrown away.

| | M | L | XL | under M | under L | under XL | coast M | coast L | coast XL |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| the original, these cases | +0.1 | +0.1 | +0.1 | -0.1 | -0.1 | -0.1 | -0.2 | -0.4 | +0.1 |
| no repair | +0.4 | +0.5 | +0.4 | +0.2 | +0.6 | +0.4 | +0.4 | +0.6 | +0.8 |
| only made whole | -0.2 | -0.3 | -0.3 | -0.5 | -0.8 | -1.1 | +0.5 | +0.4 | +0.6 |
| the whole repair | -0.3 | -0.7 | -1.0 | -0.8 | -1.2 | -2.6 | +1.1 | +0.4 | +0.6 |

- **The borders: the repair, all of it.** Making the zones whole takes the small pieces away, which are all teeth;
  the sizes' part then draws the borders it moves with too little grain. Neither the search nor the gates' ground
  has a part in it: without the repair the borders are a little rougher than the original's.
- **Each part alone** (158 of these cases with other seeds, M and XL): the sizes' part leaves the borders at -0.6 and
  -0.7, -1.0 and -2.3 underground, the coasts' part and the gates' ground where making them whole left them.
- **The coasts, islands on M: the coasts' part** (alone +0.8 for +0.3). Land grows until the fence two cells off the
  zones' borders stops it, and with islands those borders run straight.
- **The coasts, islands on L and XL: not the repair.** They have it without. It goes with the sea, which is 46 to 48 %
  of the surface for the original's 59 to 62: the original's own maps with less sea have straighter coasts too
  (correlation -0.4 to -0.7). With 60 % asked for instead of 50 the whole repair stands at 0.0, 0.0 and +0.2.
- **With a sea on normal water** the sizes' part mends what making the zones whole does (M, L, XL: from +1.6, +1.4
  and +1.5 to +0.2, +0.4 and +1.0).
- **Not the zones' size words:** they are larger than the original's on the same cases, not smaller.

### What is built

- **`TEETH` 24 for 16** (RMG-ZON-015): each cell's own noise, one and a half layers. Tried: 24, 32, 40 and 48, and
  a tension of 1 and 0. 32 is too rough (+0.6 to +0.9 on the surface); 24 with a tension of 2 is as good as 16
  with 1.
- **A ragged fence** (RMG-ZON-016): every second cell, by its own noise, keeps three cells off the next zone in place
  of two. Tried beside it: a smooth noise on the fence (half as good), a larger grain on the coasts' own order (+0.8
  on M: the fence stops them all the same).

### Before and after, finished maps

`$look measure --again 21` and `22`, `--players 2 --ways original,custom` (T4d's `$look`; one attempt a map),
then the new `$look places STATISTIC MAPS...`: median place, maps beyond the statistic's own limit. Two draws of
seeds together, first before, then after:

| `zones_teeth` | S | M | L | XL |
|---|---:|---:|---:|---:|
| the original (`--again 21`) | -0.29, 0 / 140 | +0.08, 3 / 207 | +0.17, 0 / 136 | +0.00, 4 / 109 |
| surface, before | -0.10 and +0.11, 14 / 280 | -0.41 and -0.53, 23 / 413 | -0.62 and -0.46, 17 / 272 | -0.77 and -0.73, 20 / 218 |
| surface, after | +0.22 and +0.44, 16 / 280 | +0.23 and +0.12, 12 / 412 | +0.22 and +0.10, 6 / 272 | -0.06 and -0.04, 3 / 218 |
| underground, before | -0.12 and -0.20, 0 / 147 | -0.79 and -0.76, 0 / 215 | -1.62 and -1.43, 12 / 110 | -2.43 and -2.56, 23 / 80 |
| underground, after | +0.28 and +0.16, 0 / 147 | -0.23 and -0.07, 0 / 214 | -0.49 and -0.50, 1 / 110 | -0.98 and -0.68, 4 / 80 |

| `coast_straight`, surface | S | M | L | XL |
|---|---:|---:|---:|---:|
| the original (`--again 21`) | +0.11, 0 / 42 | +0.04, 0 / 105 | +0.12, 3 / 79 | -0.16, 0 / 65 |
| before | -0.11 and +0.35, 1 / 84 | +0.56 and +0.35, 13 / 207 | +0.51 and +0.35, 3 / 151 | +0.74 and +0.58, 1 / 130 |
| after | -0.02 and +0.14, 0 / 84 | -0.21 and -0.05, 3 / 207 | -0.23 and -0.24, 1 / 151 | +0.17 and +0.30, 0 / 130 |

- **Maps above 1 000** (`$look refused`): 85 of 1 184 before, 86 of 1 183 after; the original 41 of 592. M to XL
  45 and 35 of 904; S, with three more draws (`--again 23` to 25), 104 and 110 of 700. The differences are within
  the noise: these two statistics were seldom what refused a map.
- **One map of 1 183 had no attempt that stood** (`NoStart`: no place for a start's town; M, two levels, seed
  1402242015), before none. Four attempts, as in play, give it.
- **The layouts' cost** (`lab --players 2 --templates --work 1 --tries 1 --whole --rows --variants port`, 592 cases,
  and with `--salt 1`), after less before, map by map: +0.09 ± 0.04 and +0.03 ± 0.03, together +0.06 ± 0.02 (3.25 to
  3.34 on the first). Without water +0.00, with a sea +0.03 ± 0.02, with islands +0.13 ± 0.06, most of it on S. No map
  refused.
- **The price** (callgrind as in `E30-log-repair.md`, millions of instructions, before and after): `Repair::zones`
  2.4 and 2.4 (case 40), 25.9 and 26.0 (312), 9.2 and 9.2 (420), 60.1 and 60.1 (576); `Repair::coasts` 6.8 and 7.5,
  18.9 and 20.4, 27.0 and 29.9 on the last three: at most 0.1 % of a run at a quarter of the work, less at the whole
  of it. The runs differ by 2 % for the other steps' sake, whose floods see another map.
- **To the eye** (12 maps of M and XL with the same seeds before and after, beside the original's of the same
  cases): borders and coasts of one kind in all three; the change is hard to see without the numbers. The islands'
  coasts are a little more ragged.

### Agent decisions (change freely)

- **24 on every size.** Reckoned from the slope between 16 and 32 it would be 20 on S and 28 on XL's underground
  (+0.3 and -0.8 now); one number is within the original's spread on all of them.
- **The fence, not the zones' borders:** with islands step 2 draws those straight, as the original does, and the
  coasts face each other by them.
- **`$look places` stays** in the example: the look's report without it says only what refuses a map.

### Traps

- **The islands of small zones miss their share by more:** `the_sea_is_what_its_target_asks` stood at 52 and 53 % of sea
  on two of four M maps for a target of 50, and stands at 53 and 54 with the ragged fence; its bound went from 3 to
  4 points.

### Open

- **The islands' sea on M to XL** (46 to 48 % for the original's about 60) is the rest of the straight coasts on L and
  XL. A target of 60 % for 50 took `coast_straight` from +0.8, +0.5 and +0.8 to 0.0, +0.1 and +0.2 and `coast_teeth`
  from -0.7, -0.6 and -0.7 to -0.5, +0.1 and -0.3 (M, L, XL; 174 cases, one draw, without the ragged fence), and the
  layouts' cost by +0.3, -0.2 and 0.0. The targets are preset data by size now: a decision for whoever holds them.
- **A statistic of step 6's end is not the finished map's:** the terrains' outlines (`lands_teeth`, `lands_turns`)
  underground need the later steps' rock. Only the zones' borders and the coasts can be read there.
