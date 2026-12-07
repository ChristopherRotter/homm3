# ADR-0016 amendment draft: the Sign, the Sanctuary and scenery as data (E12 increment 1)

Status: **accepted at the checkpoint** (E12 T5, 2026-12-07, the user, ADV-Q71: decision 36). Applied by T6
(`shared/e12-t6`) as accepted, then amended as built by T11 (batch MOB-1's row 6 may turn the
owner test below into the team test, E12 decision 22).
Inputs: E12 decisions 22, 24 and 30 (`docs/epics/E12-map-objects.md`), increment 1's design note
§1 to §8 (`docs/epics/E12-design.md`), survey `docs/rules/surveys/E12-objects.md` §3.

## Point 4, its opening paragraph

Today: "The import maps the original's class and subclass numbers to object-type keys; it is the
only place that knows them. ... A class without a type is a `Blocker`: its blocked and visitable
tiles block."

> The import maps the original's class and subclass numbers to object-type keys; it is the only
> code that knows them. **Since E12's increment 1** the adventure part also holds one list of
> class numbers, **`scenery`** (class ranges per pack, their union, a class twice an error), which
> the import alone reads: data from the executable's decoration flag (`object_classes_decoration`
> 0x63A854, checked by the original-data step), so that HotA's and WoG's packs add their own
> (E12 decision 24). A class without a type is a `Blocker` (its blocked and visitable tiles
> block) only when it is scenery or one of E12's listed classes until their increments; any other
> is refused at the import (ADR-0015 point 4, the class rule).

## Point 4, "Visits": the line on another player's hero

Today: "A tile holding another player's hero is visited from a neighbouring tile, and the visit is
a battle at once; an own hero is met (increment 6, below); a hero's own tile is always leavable."

> A tile holding another player's hero is visited from a neighbouring tile, and the visit is a
> battle at once; an own hero is met (increment 6, below); a hero's own tile is always leavable.
> **Since E12's increment 1, a hero standing on a Sanctuary's entrance** (the kind `Sanctuary`,
> below) **is neither met nor fought by a hero of another owner** (an ally's included, the
> original's owner test, ADV-OBJ-011): its tile is a flight's pass only, never a stop; a walker
> does not enter it. The reach, `MoveHero` and the computer's search hold the same rule.

## Point 4, a new entry after E09's kinds (`Obelisk`, the Grail)

> - **E12's increment 1** (ADV-OBJ-009 to -011; design note `E12-design.md` §1 to §6):
>   - **The Sign** (class 91) is a type of the kind `Message` with `leaves` false: entered, not
>     visitable from above, no owner, no mark; every visit (a `Revisit` too) tells the visitor's
>     owner `MessageRead`; its text is the map's, the client's to show (a Sign without one: the
>     original's default by its column).
>   - **The kind `Sanctuary`** (class 80; tag 54, no parameter): entered, not visitable from
>     above, no owner, no mark, no limit, no price; every visit tells the visitor's owner
>     `MessageRead` (the client shows its fixed text); its passage is the "Visits" line above.
>     The computer's search keeps the original's two sites (a hero of another owner on its
>     entrance a flight only in every mode; in the threat run its empty entrance a flight only)
>     and a computer's hero on it does not step off.

## Revision history line

> - 2026-12-xx: E12 increment 1 (T6, ADV-Q71): point 4's scenery list (class numbers as the
>   part's data, read by the import alone), the Sign and the kind `Sanctuary`, a hero on a
>   Sanctuary met by no hero of another owner.
