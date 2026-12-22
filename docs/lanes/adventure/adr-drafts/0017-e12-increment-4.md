# ADR-0017 amendment draft: E12's increment 4, `FlyTo` and the original computer's rules

Status: **draft, accepted at ADV-Q76 (2026-12-21)** (E12 T36b; E12 decisions 27 and 81 to 90). To be
applied to ADR-0017 (and ADR-0030's lines) by T37 (`shared/`), rewritten as built by the audit
(T45).
Inputs: the design note `docs/epics/E12-design.md` Part G (§54 to §72).

## Proposed text

### Point 1 (one entry point), after the adventure commands

> **E12's increment 4** (design note `E12-design.md` §56, §58):
> - **`AdventureCommand::FlyTo { hero, path, stop }`** (ADV-MOV-016; as built by T39, ADV-Q78): a
>   flying hero's `Walk` along `path`, the host's steps up to the step `stop` and its owner's
>   `Stop` (point 13) in one command, by the same functions: the same state, events and refusals,
>   nothing past the stop entered or told. `stop` is short of the path's end (`NoStop` else).
>   Refused for a hero that does not fly (`NotFlying`). Not listed: the env's action encoding stays.
>   In the adventure replay format v42 (`<player> fly-to <hero> <stop> <path>`).
> - **Dimension Door in the computer's form** (ADV-SPL-007): for a player whose `human` is false,
>   with AI-QUIRK-1's flag on, the cast asks for no movement points, takes none and passes an
>   anti-magic garrison's ground; everything else as the human's. The listing follows. As Town
>   Portal's and the Castle Gate's computer forms (TWN-TPT-004, TWN-CGT-002).

### Point 6 (pending decisions), after *E10's increment 1*

> **E12's increment 4** (design note §62): in the meeting a computer's hero opened with an ally's,
> with `quirk.adventure.computer_takes_from_allies` on, the visitor's owner moves the stacks and
> the artifacts of both heroes as its own (ADR-0016 point 3); the ally is told its hero's changes,
> as before. A human's meeting with an ally's hero stays gifts only.
>
> A Black Market's window (design note §64) has the computer's trader (`MarketWindow::trader`) for
> a player whose `human` is false, with AI-QUIRK-1's flag on, by the test the town's windows use
> (TWN-MKT-006). A Trading Post's trader is the human's for everyone.
>
> The `Exchange` (GAM-DEC-009) is told and commanded without the garrison's object index (E12
> decision 88; ADR-0016 point 3): `DecisionView::Exchange` and `ExchangeOpened` name it by type and
> anchor, its stacks and commands by `ArmyRef::MapGarrison`. The decision keeps the index.

### Point 11 (battles through the game), appended

> **E12's increment 4** (GAM-BAT-001; design note §63): with AI-QUIRK-1's flag on, a side whose
> `human` flag is false gets the loose formation, whatever its hero's.

### Point 13 (a walk streamed and stopped), item 4, appended

> **`FlyTo`** (E12's increment 4) is a flyer's `Walk`, its steps and that `Stop` in one command.

### ADR-0030, point 11 (the difficulty and `human`), appended

> The rules the original gives its computer alone on the map (E12's increment 4: a move into the
> fog, the free Dimension Door, an ally's hero's army, the Black Market's price, the loose side)
> are the engine's and follow the seat's `human` flag, not who plays it: the policy playing a seat
> marked human plays by a human's rules. The patrol is the policy's own: it keeps to it on any
> seat it plays. The fair variant asks for none of the computer-only abilities.

### ADR-0030, point 14 (the fair variant), *Between the world and the game*

> A command holds no object index since E12 T44: `choose_fair` maps a map garrison's no more.

## Revision history line (proposed)

> - 2026-12-xx (E12 T37 `shared/`; E12 decisions 27, 81 to 90; ADV-Q76): points 1, 6, 11 and 13 for
>   E12's increment 4: `FlyTo`, the computer's Dimension Door, exchange with an ally's hero, Black
>   Market price and loose side. Drafted in E12 T36b (design note `E12-design.md` Part G).
