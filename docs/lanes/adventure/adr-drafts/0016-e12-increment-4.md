# ADR-0016 amendment draft: E12's increment 4, a computer's seat, the patrol and the ally's hero

Status: **draft, accepted at ADV-Q76 (2026-12-21)** (E12 T36b; E12 decisions 27 and 81 to 90). To be
applied to ADR-0016 by T37 (`shared/`), rewritten as built by the audit (T45). Inputs: the design
note `docs/epics/E12-design.md` Part G (§54 to §72).

## Proposed text

### Point 1 (storage), after *E12's increment 2, the quests*

> - **E12's increment 4, the patrols** (GAM-HER-007; design note `E12-design.md` §61): the static
>   map holds the placed heroes' and prisoners' patrols by `HeroId` (`Patrol { centre, radius }`,
>   from the setup), beside the seats' kinds: a patrol never changes, a defeat and a hire
>   included, so the state keeps nothing. The table enters the map's content hash only when it is
>   not empty.

### Point 3 (heroes on the map), after the one owner rule

> **E12's increment 4** (GAM-TEM-003, ADV-GAR-003; design note §62): in an open meeting whose
> visitor's owner's seat is no human's, with `quirk.adventure.computer_takes_from_allies` on
> (`faithful`), an ally's hero's bar counts as the visitor's owner's: the army commands and the
> artifact moves between the two heroes and within each are taken as between two own heroes. A
> hero's last stack still never leaves it; the ally's formation, tactics flag, dismissals and
> assemblies stay refused (`AllyHero`). For a human's seat, and with the flag off, gifts only.
>
> **The reference to a map garrison** (E12 decision 88; design note §66; replaces E08 decision
> 305's by object): `ArmyRef::MapGarrison` names the garrison of the actor's open exchange, without
> an index; the game holds the index in its decision and gives it to the adventure's `manage`.

### Point 4 (a hero's passage), after *The flight over the unexplored*

> - **E12's increment 4, a computer's moves** (ADV-MOV-015, -016; design note §55 to §58):
>   - **Into the fog.** With `quirk.adventure.computer_moves_into_the_fog` on (`faithful`),
>     `MoveHero` of a hero whose owner's seat is no human's (`Seat::human`) is checked as if every
>     tile were explored (`Fog::Revealed`), the end of a walk and of a flight included. The
>     reachable tiles, the route and the listing keep the explored rule for every player: such a
>     move is taken when asked for, never offered. Off, and for a human's seat, moves stay as
>     above.
>   - **A flight's stop** (`AdventureCommand::FlyTo`, ADR-0017 points 1 and 13; as built by T39): a
>     flying hero's walk stopped by its player, in one command: nothing visited and, under
>     `ADV-QUIRK-72`, no guard's attack, where the walk could go on. Any player's.
>   - **No hero stands where none may stop.** The original's computer flyer whose step in mid-flight
>     is not paid stays over water or an obstacle with 0 points; here the flight is not made and the
>     points are lost (`ADV-QUIRK-91`, `exploit-fix`).

### Point 6 (information hiding), after *E12's increment 3*

> **E12's increment 4** (design note §69): a hero's patrol is its owner's alone
> (`OwnHeroView::patrol`). A computer seat's move into the fog tells its player what the tile
> holds by its acceptance; nothing offers it, and no human's seat has it. An open exchange, its
> events and its commands name the garrison by type and anchor or by the exchange, never by index
> (E12 decision 88).

## Revision history line (proposed)

> - 2026-12-xx (E12 T37 `shared/`; E12 decisions 27, 81 to 90; ADV-Q76): points 1, 3, 4 and 6 for
>   E12's increment 4: the patrols, a computer's exchange with an ally's hero, its move into the
>   fog, the flight's stop, the map garrison's reference without an index. Drafted in E12 T36b
>   (design note `E12-design.md` Part G).
