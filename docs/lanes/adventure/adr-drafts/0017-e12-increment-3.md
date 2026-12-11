# ADR-0017 amendment draft: E12's increment 3, the viewers' Visions, the quick view, the monster query and the Cover's outcome

Status: **draft, for ADV-Q75** (E12 T21, 2026-12-11). Applied to ADR-0017 by T22 (`shared/`) once
the checkpoint accepts it, with the options chosen there; rewritten as built by the audit (T35).
Inputs: the design note `docs/epics/E12-design.md` §39 (the Cover's outcome), §42 to §48 (the
spells), §51 (the cut), §53 (the options B1, B3, B4, written here as recommended); E12 decisions
7, 17, 18, 20, 21.

## Proposed text

### Point 2 (actors and viewers), after *E12's increment 1*

> **E12's increment 3** (ADV-INF-005 to -009; design note `E12-design.md` §43 to §47):
> - **One model of Visions** (decision 20): the game derives a viewer's **seers**
>   (`h3_game::visions::seers`: its heroes on the map with a Visions reach, `AdventureState::
>   visions_reach`: the day's level raised to 3 by a Visions creature, the radius the core
>   spell's effect at the level times the Power, at least the adventure part's
>   `visions_min_radius`, a tile on the hero's level strictly inside it) and the **best level**
>   among those that hold a tile (`visions::best`). The town's and the map garrison's top level
>   read `best == Some(3)` (the Rogue's and an Expert cast's alike; the town part keeps no
>   Visions data); the hero's quick view reads level 2 or more. A change of reach (a step, a
>   cast, a Visions creature gained or lost, the Power, a defeat, the new day) is told by the
>   views whose level it flips (`TownChanged`, `GarrisonChanged`, `HeroGlanced`), for a sink that
>   keeps events (`TWN-STUB-13` closed).
> - **The quick view** (`HeroInfo::quick`, `h3_game::glance`): each hero a viewer sees that is
>   not its own, at the viewer's level (1, or 2 for its team and its seers at 2 or more), its
>   stacks as shown (Disguise, ADR-0016 point 6) and level 2's facts; the team's army by slot is
>   folded into it, and **`HeroGlanced`** (after the command's other events, to that viewer
>   alone) replaces E10's `HeroStackSeen` (`Glances` before and after a command, `TeamArmies`'
>   shape).
> - **The monster query** (decision 18), beside point 12's route: **`h3_game::monster_glance
>   (state, rules, actor, (hero, at))`**, validated against the state and the trusted actor (a
>   player; its hero on the map; a wandering monster on `at` that the actor sees; the hero's
>   Visions reach holds `at`), answers the count, the answer by the visit's thresholds (fight,
>   flee, join, join for gold with the price) without the Easy raise under `ADV-QUIRK-82`; `None`
>   for every failure alike; nothing written, nothing drawn, at any time. On the wire
>   `GameQuery::Monster` and `GameAnswer::Monster`. The hero, town and garrison popups stay
>   pushed views (any own hero in reach, the original's best level).
> - **View Earth and View Air** are told by one adventure event to the caster's owner
>   (`WorldViewed`), mapped to the wire as every event; no view keeps them.

### Point 8 (`AdventureEnv`), the cast entries

> From E12's increment 3 the adventure part binds ten adventure spells; the env casts the first
> six codes (`CAST_SPELLS` 6: the information spells are never in its mask, the ai lane's to
> open with an action encoding version).

### Point 10 (gains and costs cross by outcome), appended

> **E12's increment 3** (design note `E12-design.md` §39): an outcome may name a **Cover of
> Darkness's hide** (`AdventureOutcome::cover`: the visited tile and the radius). The game's
> `settle_outcome` (a held visit's too) composes every town's re-reveal (`town::cover::reveals`,
> the towns' sight from the town part) and hands it to the adventure's `hide_visited`, which
> hides the disk from every team but the visitor's, re-reveals every player's owned things and
> tells `TilesHidden` to each team that lost tiles: the Necropolis' day's body (TWN-COV-001).

## Revision history line (proposed)

> - 2026-12-xx (E12 T22 `shared/`; E12 decisions 7, 15 to 21 and the checkpoint's; ADV-Q75):
>   points 2, 8 and 10 for E12's increment 3: one model of Visions, the quick view, the monster
>   query, the world view's event, the env's six casts, the Cover's outcome. Drafted in E12 T21
>   (design note `E12-design.md` §36 to §53), accepted at ADV-Q75.
