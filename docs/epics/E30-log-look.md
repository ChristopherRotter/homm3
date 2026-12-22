# E30 — the log of T4a, the measure of the look

## T4a — the look's measure (2026-12-21, increment 4)

- **Built:** `h3-pack-rmg`'s example `look` (`examples/look/`, feature `lab`; its head has the
  commands): pictures of finished maps, about 120 statistics a level in seven families, their distance
  from the original's own maps of the same size, levels and water as a score from 0 to 10 000 with each
  statistic's part, sixteen ways to damage a map, two learned critics, a blind mix for the eye. The
  survey `docs/rules/surveys/E30-look.md` has the method, every number and the commands that print them.
- **In `h3-rmg`,** behind the feature `lab` only: `Trace::plan_obstacles` with `ObstaclePlan` and
  `PlanMark`, the obstacle plan after step 10 to change. After step 10 and not before step 13, since
  step 11 makes the underground's rock from it. Increment 5's prototypes need the same hook. Play's
  build has none of it; `RMG_GENERATOR_VERSION` stays 2.
- **The measure tells** (survey, section 5): @@REC@@
- **Phase 1's layouts** (T1c's question; section 8): `hybrid` at the size factor 1 loses the original's
  look on normal water (56 % of 55 maps above the originals' 95th percentile), at 0.6 it is not told
  from it (4 %); it breaks between 0.7 and 0.8. Sent to the sea's and the borders' workers during the
  session.@@RECSEA@@
- **`borders.rs`** stands alone for the borders' worker: the outlines' turns, teeth, straight runs and
  bend from a map's cells after step 6 or 15, the same numbers.

**Agent decisions** (change freely):

- The score is a distance with the correlations taken out, per family and over all, the farthest
  counting; the mean of single statistics' excess was weaker, one distance over all blind to roads.
- 1 000 is the originals' 95th percentile, 0 their median: a target "no worse than an ordinary original"
  is a score below 1 000.
- The two-level maps' score is the mean of the levels. The farther level would match the eye better on a
  spoiled patch but finds less overall.
- The short form (the five statistics farthest out) is what would enter `h3-rmg`.
- Statistics of a sea only where it is 1 % of the map: nearly every map has a stray water cell.

**Traps met:**

- A plan's *loose* cells (neither obstacle nor kept free) are covered by step 13 to about 0.6: a damage
  that leaves every free cell loose fills the map. `damage.rs` marks and bisects for the same density.
- Road forks counted by eight neighbours count every staircase corner; count the arms round the cell.
- A statistic many maps of a group lack must not enter the matrix as a far value: it swells the
  variances and hides everything else.
- The first blind mix changed the score's form, so it proves nothing about it; a second one was drawn.

**Open:** no map file was here, so the second corpus's way (`look files`) is tested by a round trip of
generated maps only; the integer form is a sketch (section 10); the eye's marks are an agent's.

**For the user, at increment 4's refinement:**

@@Q@@
