# ADR-0015 amendment draft: the import's class rule (E12 increment 1)

Status: **accepted at the checkpoint** (E12 T5, 2026-12-07, the user, ADV-Q71: decision 36). Applied by T6
(`shared/e12-t6`) as accepted, then amended as built by T11.
Inputs: E12 decisions 23 to 25 and 30 (`docs/epics/E12-map-objects.md`), increment 1's design note
§7 to §10 (`docs/epics/E12-design.md`), survey `docs/rules/surveys/E12-objects.md` §3.3, §3.5,
§3.6, E18's counts rows CT-59 and CT-60 (`docs/rules/surveys/E18-extensions.md` §2, its O4).

## Point 4, the import stage: a new sub-point after "*The import from E09's increment 1*"

> - *The import's class rule, from E12's increment 1* (ADV-OBJ-012; E12 decisions 23 to 25;
>   increment 1's design note §7 to §10). Every object of a map imports as exactly one of: a
>   **typed** object (the import's table; a subclass its class does not define refused, as
>   before); **a hero, a boat or the Grail** (out of the static layer, as before); **refused as
>   before** (the hero placeholder `Unsupported`, the dwelling classes 18 and 19); **scenery**, a
>   class the adventure ruleset part names scenery (its data, ADR-0016 point 4), kept as an
>   untyped footprint that blocks; **a listed blocker**, E12's own classes until their increments
>   (15, 27, 37, 83, 215; `ADV-STUB-24`), kept the same way; or **refused**: any other class is an
>   invalid map for this ruleset, a typed `ImportError::Class` (E18's O4: an unknown class refused,
>   never skipped; CT-60's "dropped" was a blocker in fact, and is now one of these outcomes). The
>   (class, subclass) pairs outside the editor's object list are not refused (E18's per-format
>   lists, E34, E35); the reader's body kinds per format stay CT-59's (E34, E35). The rule reads
>   the map's records and the ruleset alone and draws nothing; the refusal is the host's, before
>   any player (`docs/06-security.md`, "Untrusted files"). The 160 shipped maps and the generated
>   maps import (the `--with-original-data` census, checked). Map import v35 (the Sign typed), v36
>   (the Sanctuary typed), v37 (the rule).

## Revision history line

> - 2026-12-xx: E12 increment 1 (T6, ADV-Q71): point 4's class rule (scenery by the adventure
>   part's data, E12's listed blockers, any other class refused).
