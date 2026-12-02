# ADR-0017 amendment draft: E10 increment 2 (the conditions and the score)

Draft by E10 T8b (2026-12-02; E10 decisions 34 to 42; design note `E10-design.md` §22 to §39).
Applied by T9 (`shared/e10-t9`) once accepted, then deleted; amended as built by T12. Each block
is appended to its point, after the point's E10 increment 1 paragraph.

## Point 1 (one entry point; after "**The teams and the game's end**")

**The scenario's conditions and the score** (E10 increment 2; E10 decisions 34 to 42; design note
`E10-design.md` §22 to §32): `GameSetup` carries the map's **victory** (standard, or one of the
eleven goals with its "standard also" and "computers too" flags) and **loss** (standard, a town, a
hero or the days), a town named by its `TownId`, a hero or a monster by its static object's index
(map import v31; a town condition naming no town refused). The build **settles** them once as the
original's start does (the standard flag's rewrite, the drops: a goal or loss the setup cannot
meet, a town or hero loss when two or more teams hold a human; the victory artifact out of the
random draws) and keeps them in `GameState` with two **latches** (the victory and the loss met,
each by a player). Each goal and loss is **tested only at the original's moments** (E10 decision
36): the game marks a moment where it does the original's event (a turn's end, a human's turn
start, the new day, an artifact gained, a battle's settle, a map event, a visit, a town's entry, a
building built, a dwelling or mine flagged, a capture, a monster's removal) and runs the settled
condition's test for the current player there, which latches and changes nothing else; the
adventure's outcome reports the moments it reaches (point 10). The check's **verdict** reads the
latches after the eliminations: a goal met ends the game for the meeting player's team (the hero
goal only for a team holding a human), a loss met ends it with no winner (the time for all), the
conquest counts only when the victory allows the standard and overrides a loss met in the same
check, then no human left as before. `EndReason` gains the goal, the loss and the time. A won
game has a **score** per winning human (`GameState::score`: the original's base and its
difficulty factor, exact without a float). The loss's hero may not be **dismissed** (`Dismiss`
refused, `TWN-STUB-16` lifted).

## Point 1 (`Manage::Dismiss`; the sentence ending "waits for E10's scenarios (`TWN-STUB-16`)")

Replace "the loss condition's "lose this hero" waits for E10's scenarios (`TWN-STUB-16`)" by: "and
for the hero the scenario's loss names (E10 increment 2, design note §30: the original's
`hero_mission_critical` 0x5F2A40)".

## Point 8 (`AdventureEnv`; after "**E10's increment 1**")

**E10's increment 2** (design note §34): the terminal step reports the new end reasons; the seats'
`human` marks decide which goals count (the human test, design note §27). The action encoding and
the observation's encoding unchanged.

## Point 9 (versions; after "**E10's increment 1**")

**E10's increment 2** (design note §36) bumps the map import (the conditions), the game state hash
(the settled conditions and the latches) and `h3-protocol`'s protocol at each wire task (the
server lane's); the next at merge: map import v31, game state hash v44. The adventure state hash,
the ruleset parts, the replay format and the action encoding stay.

## Point 10 (outcomes; at the point's end)

**E10's increment 2** (design note §26, §29): the adventure's outcome also names the original's
moments its command reached (an artifact gained, a visit, a map event, a mine or Lighthouse
flagged) and the monster an action removed (beaten, fled, joined), so the game tests the
scenario's conditions at them; no adventure state holds them.

## Revision history (a new line)

- 2026-12-0x (E10 T9 `shared/`; E10 decisions 34 to 42): points 1, 8, 9 and 10 for E10 increment
  2: the conditions in the setup, their settling and latches, the tests at the original's moments,
  the verdict's order, the score, the loss's hero kept from dismissal; the env's reasons; the
  versions; the outcome's moments.
