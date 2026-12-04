# ADR-0017 amendment draft: E10 increment 3 (the starting bonus and the handicap)

Draft by E10 T13b (2026-12-04; E10 decisions 54 to 60, ADV-Q67); applied by T14
(`shared/e10-t14`) once the user accepts it, then deleted. Working detail: the design note
`docs/epics/E10-design.md` §40 to §54; survey `docs/rules/surveys/E10-bonus.md`.

## Point 1 (after "The scenario's conditions and the score")

**The starting bonus and the handicap** (E10 increment 3; E10 decisions 54 to 60; design note
`E10-design.md` §40 to §46): `PlayerSetup` carries the player's **bonus** (none, or the original's
artifact, gold, resource or Random) and **handicap** (none, mild, severe), none by default: the
import, a hand-built setup and an older replay build as before; the host chooses them (the shell,
the server, the env), nothing validated beyond the values (an artifact for a player with no hero
accepted, giving nothing). The build runs the original's per-colour step in colour order: the
difficulty's **starting row by the seat** (`human`: the human row, else the computer row), the
bonus from the setup stream before the Artifact Merchants' stock (Random gold or resource without
a first hero; gold; the faction's resource, a Random choice's faction drawn then; a treasure from
the random artifacts' marks to the player's **first hero**: its fixed pick at a generating main
town, else its first hero in object order, else its main town's), then the handicap on all seven
amounts. The state keeps each player's handicap and drawn bonus, hashed only when set, both
public (the original's scenario information). The original's doubles are computed exactly in the
kernel's x87 arithmetic (one below 70 % for some amounts, accepted).

## Point 8 (after "E10's increment 2")

**E10's increment 3** (design note §49): a seat's bonus and handicap are among the env's setup
choices, none by default; the encodings unchanged.

## Point 9 (the versions)

E10's increment 3: the game state hash (v46, or v45's encoding extended when an unset player hashes
as before), the adventure ruleset part v28 (the bonus's amounts, the handicaps, the computer's
factors as tier 1 data), the adventure replay format v35 (each player's bonus and handicap,
written when set).

## Point 10 (after "The week's economy")

**The day's income** (E10 increment 3; design note §47, §48): the game composes a player's income
as the original's: the six resources and the gold of its mines, towns, heroes and armies, then a
computer's gold factor and, on Expert and Impossible, its resource raise spread over the week,
then the handicap on the six and the gold; the Treasuries' interest, which the town context reports
apart, added outside both (TD-33, `TWN-STUB-24` lifted). Its readers take that income.

## Revision history line

- 2026-12-?? (E10 T14 `shared/`; E10 decisions 54 to 61, ADV-Q67): points 1, 8, 9 and 10 for E10
  increment 3: the setup's bonus and handicap, the build's per-player step (the seat's row, the
  bonus, its first hero, the handicap), the state's facts and views; the env's choices; the
  versions; the day's income with the computer's factors and the handicap.
