# E30 — the log of T4a, the measure of the look

## T4a — the look's measure (2026-12-21 and -22, increment 4)

- **Built:** `h3-pack-rmg`'s example `look` (`examples/look/`, feature `lab`; its head has the
  commands): pictures of finished maps, about 120 statistics a level in seven families, their distance
  from the original's own maps of the same size, levels and water as a score from 0 to 10 000 with each
  statistic's part, sixteen ways to damage a map, the lab's layouts as further ways, two learned critics, a blind mix for the eye. The
  survey `docs/rules/surveys/E30-look.md` has the method, every number and the commands that print them.
- **In `h3-rmg`,** behind the feature `lab` only: `Trace::plan_obstacles` with `ObstaclePlan` and
  `PlanMark`, the obstacle plan after step 10 to change. After step 10 and not before step 13, since
  step 11 makes the underground's rock from it. Increment 5's prototypes need the same hook. Play's
  build has none of it; `RMG_GENERATOR_VERSION` stays 2.
- **The measure tells** (survey, section 5): 5.0 % of 644 held-out originals score above 1 000 (the
  limit, their 95th percentile). Of the maps with half of their walls' plan, obstacles or objects damaged
  52 to 100 % do, with a tenth thinned or moved only 4 to 6 %: there a critic trained on the damage tells
  them (AUC 0.92 to 0.96) and the score does not (0.61). The eye's marks on 32 pictures agree with the
  score at a rank correlation of 0.59.
- **Phase 1's layouts** (T1c's question; section 8): `hybrid` at the size factor 1 loses the original's
  look on normal water (56 % of 55 maps above the originals' 95th percentile), at 0.6 it is not told
  from it (4 %); it breaks between 0.7 and 0.8. Sent to the sea's and the borders' workers during the
  session.
- **The sea's rules** (T2a's, `e30/sea` merged up to d5312e39e; the same 55 cases with normal water): off
  are 1 original, 8 maps of the rule as built, 2 with the factor at most 0.7, 16 of the two kinds of maps,
  2 at the fixed factor 0.6 without the sea objective. Only the last comes near the original's coast.
  The two kinds fail on the maps meant dry that keep 1 to 15 % of sea (15 of 20 off, 0 of 31 of the dry
  ones and those with a large sea): a straight rim along the map's edge. The original makes 20 % of sea
  only on the average: 54 % of its maps are dry, 40 % have over 30 %.
- **`borders.rs`** stands alone for the borders' worker: the outlines' turns, teeth, straight runs and
  bend from a map's cells after step 6 or 15, the same numbers.

**Agent decisions** (change freely):

- The score is a distance with the correlations taken out, per family and over all, the farthest
  counting; the mean of single statistics' excess was weaker, one distance over all blind to roads.
- 1 000 is the originals' 95th percentile, 0 their median: a target "no worse than an ordinary original"
  is a score below 1 000.
- The two-level maps' score is the mean of the levels. The farther level would match the eye better on a
  spoiled patch but finds less overall.
- The short form is what would enter `h3-rmg`: the five statistics farthest out or a family's three. The five
  alone hardly saw moved objects and missing roads.
- The rim is noted beside the score (`aside.rim`, printed by `look seas`), not in it: the reference and
  every number were made before it was asked for.
- Statistics of a sea only where it is 1 % of the map: nearly every map has a stray water cell.

**Traps met:**

- A `measure` wrote its file at the end; a restart of the machine lost a long run. It now keeps each
  case's maps in `OUT.part` as they are done.
- A way's random draws hang on its place in `WAYS`: add new ways at the end, or every damage changes.
- A plan's *loose* cells (neither obstacle nor kept free) are covered by step 13 to about 0.6: a damage
  that leaves every free cell loose fills the map. `damage.rs` marks and bisects for the same density.
- Road forks counted by eight neighbours count every staircase corner; count the arms round the cell.
- A statistic many maps of a group lack must not enter the matrix as a far value: it swells the
  variances and hides everything else.
- The first blind mix changed the score's form, so it proves nothing about it; a second one was drawn.

**Open:** no map file was here, so the second corpus's way (`look files`) is tested by a round trip of
generated maps only; the integer form is a sketch (section 10); the eye's marks are an agent's.

**For the user, at increment 4's refinement:**

The survey's section 12 has the proposal (the short form as a gate at 1 000 once per finished try, a critic
per optimiser in the lab) and the questions with their options; in short, with what I recommend:

1. Whose look, the generator's or the shipped maps' too? The generator's now, the shipped ones measured
   beside it (`look files`, where the maps are) before increment 6 closes.
2. A gate or an aim? A gate: paid for a lower score, an optimiser makes average maps.
3. Shall the share of dry maps be the original's (about half) with normal water? Yes, once a map meant dry
   ends dry; else a sea of about 20 %, a look of our own, is the honest name for it.
4. May some statistics count on one side only? Not until it is seen to hold an optimiser back.
