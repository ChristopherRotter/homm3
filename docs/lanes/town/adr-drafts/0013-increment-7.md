# ADR-0013 amendments for E09 increment 7 (draft)

- Status: Draft, written by T63 (2026-12-01); accepted at `TWN-Q41`; applied by T65 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part I §123, §127, §130; E09 decisions 239,
  243, 245, 249 (`TWN-Q39`, `TWN-Q40`).
- Points touched: 2 (Necromancy's towns input), 13.6 (the towns' sea points), 15.6 added (a
  town's building visited once; point 15, rewards, is the fitting point: point 12's pattern, the
  Learning Stone's experience in 15.3).

## Point 2 (amended: a sentence after "…Necromancy and Learning, …")

**From E09 increment 7** (TWN-NEC-001; the heroes' Necromancy rule HER-NEC-001 amended; E09
decisions 243, 249) `h3_heroes::necromancy` takes a derived input, **the towns' basis points**:
`h3-game`'s sum of the `necromancy` role over the ever-built sets of the hero's owner's towns
(ADR-0028 point 2: the Necromancy Amplifier's 1 000, the Soul Prison's 2 000; an ally's town
none), added to the share **only when the hero has the Necromancy skill** (without it the
Cloak's 0.30 alone: TD-36 the original's), **before the cap** (10 000). The input is a plain
number: the crate knows no town, and nothing is an effect on the owner's heroes (decision 249).
Read at a battle's end (GAM-BAT-006; ADR-0017 point 11) and by the computer's estimate
(`computer/fight.rs`), both `cross-lane` (T69); its term in Q-0005's single-precision sum: T69
decides. No seam changes (`BattleOutcome` as today).
*Why:* §130 (decisions 243, 245 (8), 249).

## Point 13.6 (amended: its last sentence replaced)

"The Castle's Lighthouse building (A-30) is E09's." becomes: From E09 increment 7 the adventure
adds **its player's towns' sea points** (TWN-LHT-001; ADR-0016 points 1 and 4) after the owned
Lighthouses' points, saturating: the adventure part's Lighthouse points times the towns with a
standing `lighthouse` building, every town of the map in `faithful`, the player's own in
`strict-fixed` (T-30, `TWN-QUIRK-24`, `fix-optional`); the hero model sees one more number.
*Why:* §127 (decisions 241, 245 (6); 250 call 4).

## Point 15.6 (added)

6. **A town's building visited once** (E09 increment 7; TWN-ONC-001; E09 decisions 239, 245
   (2)): the town's part names the role (ADR-0028 points 2 and 5), the hero's side is point 12's
   pattern: a `visit_primary` gain is `HeroChange::GainPrimary` (point 2: added and saturating at
   the core's `primary_max`, ADV-QUIRK-13's fix, A-9's class); a `visit_experience` gain is the
   Learning Stone's experience of point 15.3 (`learning_experience`: the amount × the Learning
   factor, truncated, HER-EXP-001: 1 000, 1 050, 1 100, 1 150 for the Academy), then the levels
   that follow (point 12; the scenario's level limit, 12.2, caps it, the mark still set). The
   once-per-hero mark and the triggers are the adventure's and the game's (ADR-0016 point 1,
   ADR-0017 point 10). The Stables' 400 stays point 13.1's week input (the map's mark).
   *Why:* §123, §124 (decisions 239, 245 (2), (3), 246).
