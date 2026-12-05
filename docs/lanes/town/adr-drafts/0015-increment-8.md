# ADR-0015 amendments for E09 increment 8 (draft)

- Status: Draft, written by T74 (2026-12-05); for `TWN-Q45`; applied by T76 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part J (§141 to §160); E09 decisions 276 to
  287 (`TWN-Q43`, `TWN-Q44`; T74's calls for `TWN-Q45`).
- Points touched: 4 (the import from E09's increment 1: the Grail object and the Obelisks); the
  Consequences; the Alternatives.

## Point 4 (amended: a bullet after "**A hero on a town's blocked tile**")

- **The Grail and the Obelisks** (from E09 increment 8; TWN-HBL-002, TWN-GRL-001; E09 decisions
  283, 287 call 5; design note `E09-design.md` §143): **class 36** (the Grail object) is read into
  the setup (`AdventureSetup::grail`): its anchor and the low byte of the file's radius, **the last
  in the file winning** (survey `E09-travel-grail.md` §6); **no object is placed** (today an
  untyped footprint). The import still draws nothing: the place is drawn at the new game, on the
  setup stream after its other draws (TWN-GRL-001, call 6; ADR-0017). **Class 57** becomes the
  adventure part's kind **`Obelisk`** (today an untyped blocker; its tiles as its template's;
  visited from its entrance, no owner; ADR-0016 point 4), numbered by the game's new game, not by
  the import. The map import v33 (the adventure lane's, `cross-lane`, T77b). The 160 shipped maps
  keep importing: the census's 21 Grail objects and 1 051 Obelisks on 127 maps (survey §1) are the
  original-data step's checks (T84).
  *Why:* §141 call 5, §143 (decisions 283, 287).

## Consequences (appended)

- E09's increment 8: the map import's version bumps (v33: classes 36 and 57; the adventure
  lane's, `cross-lane`, T77b, the next at merge); the census (design note `E09-design.md` §156)
  checks the Grail objects and their radii and the Obelisks per map in the original-data step
  (T84), so every shipped map still imports.

## Alternatives considered (appended)

- E09's increment 8 (decision 287 call 5, settled at `TWN-Q45`): the Grail object kept as a map
  object (today's untyped footprint) beside the setup's place.
