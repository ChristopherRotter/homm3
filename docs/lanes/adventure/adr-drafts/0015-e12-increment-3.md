# ADR-0015 amendment draft: E12's increment 3, the information objects' import

Status: **draft, accepted at ADV-Q75 (2026-12-11)** as written (E12 T21; E12 decisions 59 to 66:
66, the import typed last, T27). Applied to ADR-0015 by T22 (`shared/`); rewritten as built by the
audit (T35).
Inputs: the design note `docs/epics/E12-design.md` §36 (the kinds and the import), §49 (the
versions), §51 (the cut: the import typed last, T27); the survey `E12-objects.md` §2.3 (the census).

## Proposed text

### Point 4 (the import boundary), after *The quests, from E12's increment 2*

> - *The information objects, from E12's increment 3* (ADV-INF-012; increment 3's design note
>   `E12-design.md` §36). Classes 15 (the Cover of Darkness), 27 (the Eye of the Magi) and 37
>   (the Hut of the Magi) are typed at subclass 0 (the kinds `CoverOfDarkness`, `EyeOfTheMagi`,
>   `HutOfTheMagi`, ADR-0016 point 4), with no body; a subclass past 0 is refused
>   (`ImportError::Subclass`, the host's, before any player; none shipped, no quirk: every shipped
>   one is subclass 0, so VCMI's link of a Hut to its subclass's Eyes changes nothing). They were
>   the last listed blockers: the list goes (`ADV-STUB-24` closed), and a class without a type is
>   a `Blocker` only when it is scenery. The census: 173 Eyes on 46 maps, 106 Huts on 44, 105
>   Covers on 50, none listed; the generator writes none of the three. The writer writes them
>   for the test maps. Map import v40.

### Point 4, the quests' bullet's version (a correction)

The quests' bullet ends "Map import v38"; T19 built them as **v39** (v38 was the town lane's E09
T87, the lane HANDOFF's "Versions"): "Map import v39."

## Revision history line (proposed)

> - 2026-12-xx (E12 T22 `shared/`; E12 decisions 7, 15 to 21, 59 to 66; ADV-Q75):
>   point 4 for E12's increment 3, the information objects (map import v40). Drafted in E12 T21
>   (design note `E12-design.md` §36 to §53), accepted at ADV-Q75.
