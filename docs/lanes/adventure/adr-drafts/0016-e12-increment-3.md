# ADR-0016 amendment draft: E12's increment 3, the information objects and the four spells

Status: **draft, accepted at ADV-Q75 (2026-12-11)** (E12 T21; E12 decisions 59 to 66: A1, A2, B3
and B5 as recommended and written here; B6 not asked, the agent's call: the ground as the
original's drawers show it, read by T34). Applied to ADR-0016 by T22 (`shared/`); rewritten as
built by the audit (T35).
Inputs: the design note `docs/epics/E12-design.md` §36 to §48 (the rules), §49 (the versions),
§50 (the security lines), §53 (the checkpoint's answers); E12 decisions 15 to 21, 59 to 66.

## Proposed text

### Point 3 (heroes on the map), the day spells' paragraph ("From increment 15 a hero holds …")

> **E12's increment 3** (ADV-INF-004; design note `E12-design.md` §42): `DaySpells` also holds
> the **Visions** and **Disguise** levels (none, or 0 to 3 by the cast's mastery on its ground),
> hashed after the doors (adventure state hash v36). A later cast overwrites (a lower one
> lowers: the original's, not VCMI's maximum); a boarding keeps both; a hero keeps them into a
> town's garrison and off the map the same day; the start of the day drops them with the block.
> A Visions creature is not stored: the hero's Visions level is its day's, raised to 3 while its
> army holds a creature of the adventure part's `visions_creatures` (the AB pack's Rogue).

### Point 4 (map objects), the class rule's sentence

> A class without a type is a `Blocker` (its blocked and visitable tiles block) only when it is
> scenery (E12's listed classes all typed by its increment 3); any other is refused at the
> import (ADR-0015 point 4, the class rule).

### Point 4, after *E12's increment 2*

> - **E12's increment 3** (ADV-INF-001 to -003, -012; design note `E12-design.md` §36 to §39):
>   three kinds, each entered, not visitable from above, no owner, no mark, no price, no limit
>   of days; adventure part v34.
>   - **`EyeOfTheMagi`** (class 27; tag 57, no parameter): every visit (a `Revisit` too) tells
>     the visitor's owner `MessageRead`, nothing else (D-96: entered, the reading and batch
>     MOB-1's row 3). Its own kind and not `Message`, because rules read it beyond its visit.
>   - **`HutOfTheMagi { radius }`** (class 37; tag 58; the pack's 10): every visit reveals the
>     radius around **every Eye of the map, both levels**, to the visitor's team (point 5): a
>     rule whose target is map-wide, the Eyes found by the kind at the visit (no list kept, no
>     link by subclass). One `TilesRevealed` (the tiles new to the team, 0 too) to the visitor's
>     owner.
>   - **`CoverOfDarkness { radius }`** (class 15; tag 59; the pack's 20): every visit tells the
>     visitor's owner `MessageRead` and hides the radius around it from every team but the
>     visitor's, then every player's owned things re-reveal (point 5); one body with the
>     Necropolis' day (TWN-COV-001, `hide_around`); the game composes the towns' reveals (ADR-0017
>     point 10).

### Point 5 (fog of war)

First sentence: "… until a rule clears it (a Cover of Darkness: the Necropolis building's at the
day's start, the object's at its visit)". Appended:

> **E12's increment 3** (design note `E12-design.md` §38 to §40, §43, §48): the Hut of the
> Magi's visit reveals for the visitor's team, as an observatory's. **The fog may lose tiles
> inside a command**, not only at the day's start: a Cover of Darkness's visit hides its disk
> from every other team, then every player's owned things re-reveal as at the day's (a radius
> grown in the day shows there at once). Visions' reach, View Earth and View Air reveal nothing:
> no explored tile is set by a spell of information.

### Point 6 (information hiding), after *E12's increment 2, the quests*

> **E12's increment 3** (ADV-INF-001 to -011; design note `E12-design.md` §40, §42 to §48;
> E12 decisions 16 to 21):
> - **The objects:** the Eye's and the Cover's message and the Hut's count are the visitor's
>   owner's; `TilesHidden` is told to each team that lost tiles at a Cover's visit as at the
>   day's; what a viewer no longer sees leaves its view (`AdventureReveal::lost`).
> - **The day levels** of Visions and Disguise are the owner's (its own hero's view); other
>   viewers see their effects only.
> - **The quick view** of another player's hero (the original's popup; level 1 was named here
>   since E08 and is now built): **level 1** to every viewer that sees the hero (the fringe too,
>   `ADV-QUIRK-1`): the creatures packed, each with its count's size word; **level 2** to the
>   owner's team and to a viewer whose own hero's Visions reach holds the hero's tile at level 2
>   or more: each count, the primary skills, the spell points, morale and luck; the team's army
>   by slot within it (GAM-TEM-004 amended); never experience, secondary skills, artifacts or
>   spells. The owner's views are the hero screen's.
> - **Disguise** replaces the quick view's types (the army's most valuable, at Expert the owner's
>   faction's) and, from level 2, its counts (0) for every other team's viewer, and for an ally
>   only under `ADV-QUIRK-83` (`fix-optional`, on in `faithful`: batch MOB-1's row 4); the team's
>   army by slot is withheld while disguised to it. The owner's views stay true (A-72:
>   `ADV-QUIRK-85`, harmless, not reproduced; a faithful client may draw it). The facts are never
>   disguised.
> - **Visions' top level** of a town or a map garrison: a hero of the viewer's whose reach holds
>   the entrance at level 3, by a Visions creature or an Expert cast (TWN-VEW-003, ADV-GAR-006);
>   a change of reach is told by the views it flips.
> - **A wandering monster's count and answer** under Visions are not in any view: a query
>   (ADR-0017 point 2).
> - **View Earth and View Air** tell the caster's owner once, by an event (`WorldViewed`), the
>   unexplored entrances of their kinds by mastery (resource piles, mines, at Expert Earth the
>   unexplored tiles' ground as the original draws it, each one's terrain at least; artifacts but
>   Spell Scrolls, heroes, towns) with their owners; nothing is kept and the state's hash does
>   not move.
> `docs/06-security.md` lists it (E12 T22).

## Revision history line (proposed)

> - 2026-12-xx (E12 T22 `shared/`; E12 decisions 7, 15 to 21, 59 to 66; ADV-Q75):
>   points 3 to 6 for E12's increment 3, the information objects and the four spells (adventure
>   part v34, adventure state hash v36). Drafted in E12 T21 (design note `E12-design.md` §36 to
>   §53), accepted at ADV-Q75.
