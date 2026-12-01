# ADR-0015 amendments for E09 increment 7 (draft)

- Status: Draft, written by T63 (2026-12-01); accepted at `TWN-Q41`; applied by T65 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part I §132 and §135; E09 decision 240
  (`TWN-Q39`); `TWN-QUIRK-25` (T-29, exploit-fix).
- Points touched: 4 (the import from E09's increment 1: a hero on a town's tiles); the
  Consequences; the Alternatives.

## Point 4 (amended: the bullet "**A hero on a town's blocked tile**", a sentence appended)

From E09 increment 7 (TWN-SET-010 amended; E09 decision 240; `TWN-QUIRK-25`), **a hero (not a
prisoner) placed on, or right of, the entrance of a town owned at the start by a player not of
the hero's team** (the map's teams) makes the map `Unsupported` (a new reason, T67b names it):
the original's step onto such a hero opens the town for the mover's team, no battle (T-29,
E09 decision 236 (2)), an exploit the engine does not import. No shipped map places one (survey
`E09-hero-buildings.md` §1.7, the census). A hero on, or right of, a **neutral** town's entrance
stays as today (moved onto the entrance, the town's visitor; the original's and the engine's
siege against it, no exploit), as does one of the owner's team. Wherever the state still arises
(a crafted save, a guard battle's aftermath), the adventure's fallback holds (ADR-0016 point 3:
another team's hero on a player's own town's entrance is no visitor). The refusal reads the
map's records alone, as the import's other `Unsupported` cases, and draws nothing.
*Why:* §132 (decision 240: the maps refused, VCMI's fix the fallback).

## Consequences (appended)

- E09's increment 7: the map import's version bumps (the refusal; the adventure lane's,
  `cross-lane`, T67b, the next at merge); the census (§136) keeps "no T-29 map" as a check of
  the original-data step, so no shipped map is refused.

## Alternatives considered (appended)

- E09's increment 7 (`TWN-Q39`, decision 240): VCMI's fix alone, such maps imported and the
  hero no visitor (recommended, not chosen); the engine's siege kept; the original's screen with
  owner tests; T-29 `fix-optional`.
