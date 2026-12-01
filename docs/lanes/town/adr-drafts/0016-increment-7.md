# ADR-0016 amendments for E09 increment 7 (draft)

- Status: Draft, written by T63 (2026-12-01); accepted at `TWN-Q41`; applied by T65 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part I (§121 to §140); E09 decisions 239 to
  250 (`TWN-Q39`, `TWN-Q40`; T63's calls settled at `TWN-Q41`).
- Points touched: 1 (the marks of towns, the towns' sea points), 3 (the visitor, T-29's
  fallback; the Stables' mark), 4 (the kind `Town`'s step; the Lighthouses), 5 (the hide, the
  re-reveal, the Lookout's reveal at the build), 6 (`TilesHidden`, the marks' views); the
  Consequences; the Alternatives.

## Point 1 (amended: a bullet after "**E09's increment 6**")

- **E09's increment 7** (E09 decisions 246, 250 call 4): **the once-per-hero marks** take the
  town objects too (`Visits::mark` with the town's object index; TWN-ONC-001), no new field, kept
  through dismissal, defeat and re-hire as every mark by hero id. **The towns' sea points**, per
  player (TWN-LHT-001): a derived value the game sets at the new game, a build, a capture and a
  town's loss (ADR-0017 point 10), never read from the town store, in the adventure state hash
  (v32), shared until written; the adventure lane's fields (`cross-lane`, T67a, T68).
  *Why:* §123, §127 (decision 246; 250 call 4).

## Point 3 (amended: after "**E09's towns:**" and after "its timed marks")

**From E09 increment 7** (TWN-VIS-002 amended; E09 decision 240; `TWN-QUIRK-25`): a hero on a
town's entrance is its visitor only when it is of the town owner's team or the town is neutral
(`AdventureState::town_visitor`, `besieges`); another team's hero on a player's own town's
entrance (a crafted save, a guard battle's aftermath: the import refuses the map, ADR-0015 point
4) is met as any hero on the map: no service, gain, learning or siege; a step onto it by
another team's hero is a field battle against it alone (GAM-BAT-004).
**The Stables' week mark** is one for the map's Stables and the town's (§121 call 3; TWN-STB-001):
the town's visit sets it (ADR-0017 point 10) with the same lifetime and week points
(`week_land_points`, `drop_timed_marks`).
*Why:* §121 calls 3, 8; §124, §132 (decisions 240, 245 (3)).

## Point 4 (amended: the kind `Town`'s step and the Lighthouses)

- The kind `Town`: "a town of another team or none that is defended (a visiting hero…)" reads the
  visitor of point 3 (E09 increment 7); a step onto another team's hero on an own town's entrance
  is point 3's field battle, not the town's entry or siege.
- **Lighthouses** (ADV-OWN-005; TWN-LHT-001; T-30 `fix-optional`, `TWN-QUIRK-24`): from E09
  increment 7 `sea_day_points` adds the player's towns' sea points (point 1) after its owned
  Lighthouses', read at a turn's start in a boat and at boarding, as theirs (E08), so a build
  changes no hero already at sea.
*Why:* §127, §132 (decisions 240, 241, 245 (6)).

## Point 5 (amended: a paragraph after "**E10's increment 1**")

**From E09 increment 7** (TWN-COV-001; E09 decisions 242, 247) **the fog may lose tiles**: on every
new day (never day 1) after the day's town work and before the income (ADR-0017 point 3), each
town with a standing `cover` building, whatever its owner, clears from the explored tiles of
every team but its owner's (every team's for a neutral town) the tiles of its level with
dx² + dy² ≤ (radius + 0.5)² around it (420 for 20). Once after all the hides, **every player's
owned objects re-reveal** around themselves as the original's `reveal_owned` (ADV-OWN-002
widened: the start's reveal with the heroes' scouting radius added; T69 checks the kinds against
survey `E09-hero-buildings.md` §6.2), each for its team. A **town's build** of a building with a
`reveal` role (the Lookout Tower's 20) reveals at once for the owner's team, the town reveal of
increment 1 (`TownReveal`; TWN-SGT-001), `reveal_owned` staying the new game's and
`capture_town` the capture's.
*Why:* §121 call 6; §128, §129 (decisions 242, 245 (7), 247).

## Point 6 (amended: a paragraph after "**E10's increment 1**")

**From E09 increment 7** each team is told the tiles it lost, a new adventure event
**`TilesHidden`**, to that team alone; the re-reveals as E08's (the explored tiles). A hero's
marks of towns are its owner's, seen in its visit view as E08's marks; the towns' sea points are
their player's. The protocol's fold and the server's projection follow; `docs/06-security.md`
lists a team's lost tiles (E09 T65).
*Why:* §129, §133 (decision 247).

## Consequences (appended)

- E09's increment 7: the explored layers shrink for the first time: the client's fog, the
  server's projection, the env's observation and the AI's memory (E31) are told (T65, T69); the
  Cover's daily hide on a map-sized grid is measured at T69 (the bench). The adventure state hash
  moves once (v32).

## Alternatives considered (appended)

- E09's increment 7 (`TWN-Q39`, `TWN-Q40`): a separate cover layer over a fog that only grows
  (decision 247); VCMI's Cover, on day 1 too and re-revealing the hidden player's own objects
  only (decision 242); VCMI's T-29 fix alone, or the engine's siege kept (decision 240).
