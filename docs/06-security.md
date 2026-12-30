# 06 — Security and anti-cheat design

## Scope

The original game had exploits such as spending another player's resources in your town, and in networked play the client held far more information than the player should see. The engine must make that class of bug structurally hard.

Protections apply to the **authoritative (server) mode**: a trusted engine instance with untrusted clients. In local single-player or hotseat with an embedded engine, the local user is trusted (hotseat hiding is a UI concern). The design works in both because the same API is used.

## Trust boundaries

```
untrusted client ──bytes──▶ [transport/decoder adapter] ──typed Command──▶ [session: authenticates → Actor] ──▶ game.apply(actor, command)
untrusted files  ──bytes──▶ [formats adapter: validates, bounds, converts] ──▶ domain types
                                                              game state ──▶ [observe/project per viewer] ──▶ client
```

1. **Identity comes from the session, never from the payload.** The `Actor` passed to `apply` is created by the trusted session layer from the authenticated connection. Commands never contain "who I am" or "whose resources to use".
2. **Commands carry intent only.** No prices, resource amounts, ownership claims, derived stats or results. Everything derivable is computed from state. Example: `TownCommand::Build { town, building }` (E09 increment 2) — cost and payer come from the ruleset and the actor's own treasury.
3. **Validation is total and centralized.** `apply` checks: it is the actor's turn/phase, the actor owns every referenced entity (or the interaction is explicitly modelled), all references exist, preconditions hold, resource checks use the *actor's* stock, bounds hold. The validator runs before any mutation; on failure state is unchanged (atomicity is property-tested).
4. **No reach-through.** Domain functions receive the minimal capability they need (e.g., the actor's own treasury handle), not the whole state plus an id, which makes cross-player access impossible to express by accident.
5. **Legal-command consistency.** `legal_commands` and `apply` share one precondition implementation (or are tested equivalent), so UI hints can't diverge from enforcement.

## Information hiding

- The server never sends full state to a client. It sends `Observation`s and events **projected per viewer**: every event has a visibility scope; `project(event, viewer)` drops or redacts what the viewer may not know.
- Fog of war, unexplored tiles, opponents' unseen armies/heroes/resources, hidden object contents, and opponents' private decisions are excluded from projections. Define per context what each viewer may know (adventure context epic owns the list).
- **Lockstep-with-full-state multiplayer is excluded** by design: every client would hold the complete state and could read everything.
- **Clients therefore need a view model** that applies projected events to partial state. Keeping client code out of the core (ADR-0005) makes this a client concern, but projections are a core contract.
- **Side channels to consider:** RNG seed/stream state must not reach clients (it predicts rolls); saves and replays are exported *per viewer* (redacted) unless the requester is authorized (e.g., post-game); state hashes must not be computed over, or exposed in a form that leaks, hidden data; error messages must not reveal hidden facts ("no such hidden object at tile X" vs. "invalid").
- **Hotseat** hiding is UI-level and out of scope for the core.

### What a viewer may know: a battle (E04a–E04c)

ADR-0013 point 9 owns the list (ADR-0014 for magic, ADR-0023 for a town); `h3_battle::observe` and `project` implement it, the battle's hygiene properties and `h3-protocol`'s frame tests check it. Two points E04c's review settled (the user, BAT-Q50):

- **A town's Escape Tunnel** is its defender's: at a town the attacker and a spectator see the defender's `may_retreat` as `false` and the observed siege without the tunnel (E04c T10b). The original enables the retreat control for the acting side only (0x478573), and a town's buildings are no public fact, but for those that change morale and luck (ADR-0023 point 2, CLT-Q40).
- **The computer's choices for a side** (the automatic turrets' and Ballista's targets, ADR-0023 point 7) read the other side's private Armorer reduction and Artillery level, as the original's computer does, and the target shot is public, so a side may infer something of them from it. Kept as the original in every profile (BAT-SIE-020, BAT-WAR-008; the quirks ledger, beside BAT-Q31's berserk walk, which reads the hidden pits of its own side the same way).

### What a viewer may know: the adventure map (E08)

The list the adventure epic owns (ADR-0016 points 5 and 6, ADR-0017 point 5); `h3_game::observe` and `project` implement it (E08 T8b1), the property tests of E08 T8b2 check it. A player viewer:

- **Public facts:** the map's size and levels, the day, the turn group whose turn is running and which of its players still act, each player's colour; the ruleset (its profile included).
- **Its own:** its explored tiles and their fringe (the hidden tiles touching an explored one, ADV-FOG-005), and its heroes in full: tile, army and its formation, movement points left, and their details (experience, primary and secondary skills, artifacts, spells, spell points; GAM-HER-001, E08 T18b). Since E24 M6 T9 (protocol v166) also whether each can still move today (`OwnHeroView::can_move`, ADV-MOV-018): its points against the price of a step from its own tile, which it sees, by its own spells, levels and army; nothing around the tile is read, so it tells of no hidden tile, object or hero, and it is told with the hero's movement to its owner alone (`MovementChanged`). And its own player's faction as the build resolved it, a Random choice drawn (`PlayerView::faction`, TWN-SET-001): none in any other player's view, since the draw is that player's to show by its towns and heroes.
- **Explored tiles** show their current content (ADV-FOG-004): terrain, road, river, what objects cover there (blocked and visitable tiles), and the heroes standing there.
- **The fringe** shows terrain, roads and rivers. Under `ADV-QUIRK-1` (the `faithful` profile) it also shows what objects cover there and the heroes standing there: an object's appearance is public there while its contents stay hidden (increment 1's objects have none; contents come with increment 2's objects). A wandering monster shows on the fringe in either profile (E08 decision 40): it guards the explored tiles beside it, so the viewer's legal moves (the reachable tiles, the points left) would reveal it anyway.
- **Another player's hero**, where the viewer sees its tile: its tile, owner, identity and hero type (and so its class, as the original's portrait; E08 T18b), never its army, movement points or details (ADV-FOG-006; what the original's right-click view shows comes with the battle seam), but a garrison hero's army as its town's garrison at the viewer's level (TWN-VEW-002). Its facing (its last step's way, a turn toward what it visits from beside told as `HeroTurned`; ADV-MOV-017, E24 M8 T10, protocol v163) goes to every viewer of its tile, one that did not see that step too: the original's machines draw every hero in view by it, so nothing its screen does not show; it names no tile the hero came from.
- **Events:** a hero's step is told to its owner and to the players who see the hero on the tile it leaves or enters, so the viewer learns of a move only where it can see it; a viewer that sees the hero on one of the two tiles is told both and which of them it sees (since E24 L6, protocol v173; ADR-0016 point 6 as amended 2026-12-29, MCL-Q44 (a)): the other is a neighbour, and nothing else of it is told, no terrain, object or hero there; its observation holds the hero only while it sees his tile, and a step it sees neither tile of stays untold. A jump's hidden end is never told. A projected event names the viewer alone, since the full set of its viewers would tell which tiles other players explored. A move is refused onto an unexplored tile before anything else about that tile is checked (ADV-MOV-008), so a rejection says nothing about a hidden tile.
- **Never:** any other tile, other players' explored tiles, the master seed, the streams, the state hash. A viewer that is not a player of the game sees the public facts and no tile.

Increment 2 (objects, the treasury, offers; ADR-0016 points 4–6, ADR-0017 points 1, 6 and 10; survey `rules/surveys/E08-objects.md` §8) adds:

- **Typed objects** are seen whole (type, anchor, masks) once any tile they cover is explored, or on the fringe under `ADV-QUIRK-1` (E08 T12b). The type is public, a random resource's drawn resource included (its picture shows it). Never their contents: a pile's or campfire's amount, a campfire's resource. Objects are listed in map order, never by index: an index counts the objects before it, seen or not.
- **Its own:** its treasury (E08 T13; other players' treasuries are hidden: the Thieves' Guild comes with towns); its per-object state, the Cartographer kinds bought and the keys held (T14, T15); its open decision, kind and price (T14).
- **Events:** a pickup tells its owner the gain (the treasury's change); an object leaving the map is told to every player who sees it there, as the observation shows it (T13). A reveal tells the visitor its new explored tiles only (T14, T15). A border guard's removal and a hero on a border gate are public where the tiles are seen (T15). An offer's opening or refusal (the price not payable), its answer and the price paid are told to its owner only, and a Cartographer's reveal tells it how many tiles it explored; a visit to a kind already bought tells nothing (T14).

Increment 3 (battles on the map; ADR-0013 point 9, ADR-0016 point 6, ADR-0017 points 5, 6 and 11; survey `rules/surveys/E08-battles.md` §9) adds:

- **A battle** (E08 T19a): each of its owners sees its side's observation of it (`h3_battle::observe`: never the other side's private part) and its events by their visibility (a public one to both owners, a side's to that side's owner); its start (the heroes, the tile) and its end (the result) are told to its owners only. Other players learn nothing of it but its effects where they see the tiles (a hero leaving the map). Its seed and stream are server-only as every stream (drawn from the attacking player's stream); under `ADV-QUIRK-5` (`faithful`) its obstacles follow from its tile, as the original's, so they are public in effect.
- **A wandering monster** (E08 T20a2a, T20b; survey §9): its creature and the word of its count (few, several, pack, lots, horde, throng, swarm, zounds, legion) are public where its tiles are seen; its exact count, aggression, whether it never flees or grows, and its treasure are hidden from every player. Its offers (to join, for a price, to flee) are its visitor's owner's decisions, told to it alone with their price (which, with the creature's cost, tells the count); a group joining is told to its owner, its treasure's resources to that treasury; the monster's leaving is public where its tiles are seen. A battle against it is its visitor's owner's (its unowned side's events reach no player); the split into stacks shows in that battle only, and under `ADV-QUIRK-6` (`faithful`) it follows from the tile and the armies, as the original's, so it is public in effect; else its draws come from the attacking player's stream. After a battle it survived, its new count word is told to the players that see its tiles (`MonsterChanged`, E08 T20b3b1), as the observation shows it.
- **A guarded pile** (E08 T21a, ADV-PIK-004) looks like any pile: its guards, whether it asks before the battle and what a battle left of them are hidden from every player. Its question (an offer to fight) is its visitor's owner's decision, told to it alone; the battle shows that player the guards' stacks, as any battle shows the other side, and its unowned side's events reach no player. What a viewer later sees is the pile itself: picked up after a win, still there after a loss, a retreat or a draw.
- **A surrender's gold** leaves the surrendering side's owner's treasury and enters the other's: each change is told to its owner only.
- **The heroes after a battle** (E08 T19a2a, T19a2b): each change to a hero's details (spell points, experience, an artifact lost with a destroyed war machine, an artifact received or taken in the capture, a spell learned by Eagle Eye) and the creatures its Necromancy raises into its army are told to the hero's owner only (`HeroChanged`): the winner's owner learns the artifacts it captured, as the original's message shows them, and the loser's owner what it lost. Other players see neither, as they never see another player's hero's details (ADV-FOG-006).
- **A player's management of its heroes** (E08 T51a, GAM-MAN-001, GAM-MAN-002): each slot an army command changes, a formation or a tactics flag set and each artifact change are told to the hero's owner only (`StackChanged`, `FormationSet`, `TacticsSet`, `HeroChanged`); the per-hero listing (`legal_management`, `split_range`) answers the actor about its own heroes in its turn and is empty otherwise. Other players learn nothing of it; a meeting's step is a step (its viewers as for any step).

Increment 7 (rewards on the map; `docs/epics/E08-design.md` §13, survey `rules/surveys/E08-rewards.md`) adds:

- **Its own:** what its heroes' visits learned of an object (ADV-VIS-006, E08 T62a): what the game's build drew for it (a Shrine's spell, a Witch Hut's skill, a gift's drawn price, a University's skills) and whether a find or the Pyramid is emptied **as its team's own last visit left it** (one another team empties since stays as it was in its knowledge, and nothing tells of it: the original's hint reads the visit's mark alone), kept while the object is on the map; and its heroes' once-per-hero marks; both told to it alone after the command that taught them (`ObjectKnown`, `HeroMarked`; E24 L5, protocol v171). No other player learns it but its team's (below). Which artifact an artifact lying on the map is, one the map places as a random one's draw, every player that sees it sees (E24 L5: `ObjectView::artifact`, as the original draws it by its own picture). What a chest, a box or the Pyramid holds, a guarded artifact's guards and what the build drew for them are hidden from every player; a visit tells the visitor's owner what it gives.
- **Events** (ADV-FOG-007, E08 T62b2): an event is never observed, whatever the player explored, and nothing tells of one before it fires (paths are blind to it, ADV-MOV-011) but two refusals the original makes on its tile: a landing onto its coastal tile (ADV-SEA-003) and, since E09 T82, a dig on it (`TWN-QUIRK-35`, below), which the tile query tells before the dig (E24 L3, below); its firing is told to the mover's owner alone, then what its guards' battle or its record gives as any visit's.

Increment 8 (boats and the sea; ADR-0016 points 1 and 6, ADR-0017 point 8; `docs/epics/E08-design.md` §12, survey `rules/surveys/E08-sea.md` §9) adds:

- **Boats:** an empty boat is seen where the viewer sees heroes on its tile (ADV-FOG-008, E08 T72): its tile, type and facing, as the original draws it; never its owner or last captain (an empty boat shows no flag) and never its index, which would count the boats before it. A hero in a boat shows its boat's type with the hero (ADV-FOG-006: public, the original draws the hero's flag on it); its day's maximum, as its points, is its owner's only (`OwnHeroView::max_movement`).
- **Events** (E08 T73a, T74a, T74b): a boarding (`Boarded`), a landing (`Landed`, the boat left on its water tile with its facing) and a boat leaving the map with its hero after a battle (`BoatRemoved`, right after `HeroRemoved`) are told to the hero's owner and the players that see heroes on the boat's tile, each naming the boat by its type, never its index, owner or captain; a landing's tile is told by the step's own event to those that see it, so no viewer learns a tile it does not see. A message read (`MessageRead`, the Ocean Bottle) is told to the visitor's owner alone; its text is the client's. The sea's pickups hide their contents as increment 7's finds; their visits and leaving are told as any pickup's.
- **The fog** is unchanged: a boat adds nothing to the scouting radius. A battle at sea is a battle (its owners only), on the deck or the two boats, which the battle's observation shows them.

Increment 9 (mines, the week and owned objects; ADR-0016 points 5 and 6; `docs/epics/E08-design.md` §12, survey `rules/surveys/E08-economy.md` §2.7, §9.4) adds (E08 T83b2b; teams come with E10: until then a player's team is the player alone):

- **Owners:** every viewer sees an ownable object's owner where it sees the object (ADV-OWN-003: the original draws its flag in the owner's colour).
- **A mine's production** (its resource and daily amount) is its owner's team's knowledge only, so an abandoned mine's drawn resource is hidden from every other player, before its flagging and after; a neutral abandoned mine's is no player's. Its new owner's team is told it with the flag (`ObjectOwned`, E24 L5, protocol v171), as a Shipyard's boat tile.
- **A mine's guards** are seen by every viewer as the original's hint shows them (`mine_hint_text` 0x40D670, `army_description_text` 0x40ABE0): the size word of their total count, every stack counted (an upgraded one too), and their creature only when all stacks are of one; its popup (the tile query, ADV-INF-009) each kind once with the word of its count; never their stacks or counts. The owner's team sees their stacks and counts. A guarded pile's guards stay hidden from every player (increment 3).
- **A Shipyard's boat tile** is static, and shown only to a viewer of the Shipyard's owner's team (E08 decision 229, ADV-Q40), which has explored every offset the build tried (a flag's reveal, an owned object's at the start); shown to anyone else, the tile would tell which earlier offsets were land or held an object on tiles that viewer may not have explored. A neutral Shipyard's boat tile is no viewer's.
- **A weekly object** (Windmill, Water Wheel, Mystical Garden) shows the viewer its own visited mark (set for the visitor's team, a Garden's too: E08 decision 222, `ADV-QUIRK-35`), kept through the weeks: it says "visited once", never "emptied". Its resource and amount are never shown, before a visit or after.
- **Monsters added in play** (a creature month) are seen as placed ones where their tiles are; a monster's fraction (the sixteenths its weekly growth left) is never shown, its word follows its count.
- **A flag and a mine's visit** (E08 T84a, ADV-OWN-001, ADV-MIN-002): a flag (`ObjectFlagged`: the object by type and anchor and its new owner) is told to every player that sees the object and to its new owner; the tiles it reveals to the new owner alone (`TilesRevealed`, with the number it had not explored). A guarded mine's question is its visitor's owner's alone, as a guarded pile's. An own mine's Leave Guards dialog is its owner's alone: its opening names the mine by type and anchor (`LeaveGuardsOpened`) and then the guards' stacks (`ArmyDialogOpened`), each change the slots it touched (`StackChanged`), its close (`DecisionClosed`); what is left there stays the mine's guards. A change of the guards' hint (their creature when all stacks are of one, the word of their total count, or none left: `GuardsChanged`) is told to every player that sees the mine, never their stacks or counts, and not when the hint stays. A mine's battle is its sides' owners': an owned mine's owner plays the guards' side outside its turn and sees that side's observation, as a hero battle's defender; a neutral mine's side is the neutral seat's. Other players learn of the battle only its effects where they see the mine: the guards' hint, the flag, a hero's leaving the map.
- **A Lighthouse's and a weekly object's visit** (E08 T84b1, ADV-OWN-005, ADV-WEK-001 to -003): a Lighthouse's flag is told as a mine's (`ObjectFlagged`, `TilesRevealed`); the sea points it adds are its owner's heroes' own (each one's movement is its owner's knowledge). A weekly object's visit tells a mark it sets anew to the players whose mark it is (`ObjectMarked`: the visitor's team, a Garden's too since E08 T84b2; not told when the mark was held), then its gain to the visitor's owner alone (`ResourceGained`: the amount, so the owner learns what this week's contents were) or that it was empty (`ObjectEmpty`, the visitor's owner alone). Another player learns neither what it held nor that it was emptied: only the hero's step onto the entrance where it sees the hero.
- **A Shipyard's visit and `BuildBoat`** (E08 T84b2, ADV-SHY-002, ADV-SHY-003): a Shipyard's flag is told as a mine's (`ObjectFlagged`, `TilesRevealed`). Its boat offer is its visitor's owner's alone, as every offer, and so is the reason it makes none (`ShipyardBlocked`: no boat tile, or a boat or a hero on it; the tile's content is what the owner sees there or the static map's). A built boat (`BoatBuilt`: the tile and the boat's type, never its index or owner) is told to its builder and to the players that see heroes on the tile, as they see the empty boat there (ADV-FOG-008); the price paid is the builder's alone (`ResourcePaid`). `BuildBoat` names its Shipyard by type and anchor and is validated against the trusted actor: a Shipyard the player has not explored and a name that is no Shipyard give the same `UnknownObject`, so a command reveals no hidden Shipyard; then its owner must be the player or an ally (`NotOwner`), its tile exist and be free (`NoBoatTile`, `BoatTileTaken`: as the original's message, it tells whether a boat or a hero is on the tile, which the owner has explored with the flag's reveal, its radius 3 in the base pack covering the twelve offsets within 2 of the entrance), and the treasury pay the price, checked before anything changes (`CannotPay`).
- **The week's and a creature month's steps** (E08 T85a, ADV-WEK-001 to -003, ADV-MON-013, ADV-MON-014; the game runs them from T85b): the week refills the weekly objects with no event, as their contents are never shown. A monster's growth tells its new count word to the players that see it (`MonsterChanged`) only when the word changes: a change within the word would tell the count's or the fraction's change, both hidden. A creature month's monster is told to the players that see it as a placed one (`MonsterAdded`: its type, tile, creature and count word; never its index among the objects, its count or its aggression); the walk's draws come from the game's stream, server-only (E08 decision 9).
- **The day's start** (E08 T85b; GAM-CAL-002 to -004, GAM-RES-003 to -005, HER-MAN-002): a week's and a month's start (`WeekStarted`, `MonthStarted` with the month's kind) and the month's kind in the observation (`GameObservation::month`) are public, as the original's messages; the kind and its creature are drawn from the game's stream, server-only. Each player's income is told to it alone (`ResourceGained`, one per resource; asked at any time by `GameQuery::Income`, the asking seat's own day's income and no other's), so no other player learns its mines' production or its heroes' income; its heroes' regained spell points show only in its own observation, with no event. A map's timed event is its players' own: at each one's turn start its gains and losses (`ResourceGained`; `ResourceLost`, the amount actually taken) and its firing (`TimedEventFired`, by its index in the map's list, which names the message) are told to that player alone, and `GameObservation::events_today` lists the events that fired at the viewer's turn start today (day 1's fire inside the build), never another player's.

Increment 10 (dwellings and hiring; ADR-0016 points 4 and 6, ADR-0017 points 6, 10 and 11; `docs/epics/E08-design.md` §10, §13, survey `rules/surveys/E08-dwellings.md` §9, batch E10's §16) adds (E08 T92; the events' names come with the build, T94 and T95; teams come with E10: until then a player's team is the player alone):

- **A dwelling** shows every viewer that sees it its type (so its name and creatures; a random dwelling's drawn type, footprint and moved anchor, as the original draws it) and its owner (ADV-OWN-003); **never its counts or guards**, before a visit or after, as the original's hint and popup show neither (batch E10's E10-10). A battle's change of its guards and the week's refill are told to no one.
- **A Refugee Camp** shows its type only: its creature and count are hidden from every viewer, from its visitor's owner too once the visit is over (no knowledge kept; VCMI shows a visited camp's creature: not followed, E10-10). Its draws come from the setup's and the game's streams, server-only (E08 decision 9), and are told to no one.
- **A visit's questions and gifts** are the visitor's owner's alone: the guards' question (the guards' first creature and the size word of their total), the hire question (its creatures; a camp's creature), the free creatures joined or refused for want of room, a camp found deserted. The guards' battle is its sides' owners': the guards' side is unowned, the neutral seat's whoever owns the dwelling (ADR-0017 point 11), so an owner learns of a battle at its dwelling only what other viewers do. Other players see its effects where they see the dwelling: the flag (`ObjectFlagged`, its reveal to the new owner alone, as a mine's) and a hero's leaving the map.
- **The hire dialog** (GAM-DEC-008) is its owner's alone: its view (the source by type and anchor, each creature's count and cost) and its purchases (the price paid, `ResourcePaid`; the creatures joined) reach no other player. A purchase is validated against the trusted actor and the open decision, never the payload's price: the creature must be the source's, the amount from 1 to its count, the hero's army must have room and the treasury pay the cost times the amount, each checked before anything changes and refused typed with the state untouched (ADR-0004). An ally's dialog (E10's teams) is read-only, `Close` alone: an ally sees the offer, buys nothing and never flags (the original's disabled dialog, E10-6).

Increment 11 (the teleporters; ADR-0016 points 1, 4, 5 and 6, ADR-0017 points 1, 4, 6 and 11; `docs/epics/E08-design.md` §10, §13, survey `rules/surveys/E08-teleporters.md` §10, batch E11's §15) adds (E08 T102; the events' names come with the build, T105):

- **A teleporter** (a monolith, a Subterranean Gate, a Whirlpool) shows every viewer that sees it its type, so a monolith's channel (the picture's colour, as the original draws it); **never a channel's exits or a gate's pair**, which the static map holds and no view lists: a player learns an exit only by a jump of its own or by seeing a hero arrive there.
- **A jump** is seen as a step's two ends (a new event with the step's fields and projection, ADV-FOG-004 amended): by the players that see the hero on the entrance or on the exit, a viewer that sees one end only told that end and nothing of the other, so no viewer learns a hidden exit (**A-41 not reproduced**: the original's view goes to the exit on a Replay Opponent Turn, batch E11's E11-18). The arrival's reveal (the scouting radius) and an occupied exit's (radius 1, before its battle or meeting) change only the owner's explored tiles, with no event of their own. The exit's draw comes from the acting player's stream, server-only (E08 decision 9); a rejected command leaves the stream untouched (the draw only after every check), so a probing command learns nothing of a draw.
- **To the visitor's owner alone:** a Whirlpool's loss (the stack and its count left), "leads nowhere" (a one-way exit, a gate without a pair; the object by type and anchor), and a gate's meeting with a hero of the team (the meeting's own projection). A monolith without a candidate tells nothing. A battle at an exit is seen as any battle (its sides' owners; other players its effects where they see the tiles: a hero's leaving the map, the jump after a win).
- **`Revisit { hero }`** (the original's space key, ADV-TEL-008) is validated against the trusted actor: the player's turn running with no open decision, the hero the player's and on the map (`NotYourHero`), its tile the visitable tile of an entered object whose kind has a built visit, else one typed `NothingToRevisit` that names nothing but the player's own tile; each refusal leaves the state and the stream untouched. A revisit is told only by what its visit tells (no step event, no reveal of its own); it spends no points, so a client or a rollout may repeat it within a turn (the env's step cap is the AI lane's, ADR-0017 point 8).

Increment 12 (garrisons and the bonus visitables; ADR-0016 points 3, 4 and 6, ADR-0017 points 1, 2, 6 and 11; `docs/epics/E08-design.md` §10, §13, survey `rules/surveys/E08-garrisons-bonuses.md` §8 and §10.7, batch E12's §15) adds (E08 T112; the events' names come with the build, T114b and T115b; teams come with E10: until then a player's team is the player alone):

- **A map garrison** shows every viewer that sees it its type (an anti-magic one by its picture) and its owner (the flag, ADV-OWN-003), and **its army at the viewer's level**, as the original's popup (`garrison_popup` 0x416F80, survey §8) and as a town's garrison (TWN-VEW-002, -003): all of it for the owner's team or a viewer one of whose heroes has Visions at level 3 within reach of the entrance, else by the viewer's towns with a standing Tavern, at most level 2; a neutral garrison by the viewer's taverns or Visions alone. **Its removable flag** is the owner's team's alone (the original shows it in the exchange, to the visitor). A change of its army (an exchange's move, a battle's survivors, a capture) is told to every viewer that sees it, at its level.
- **The exchange** (GAM-DEC-009) is its owner's alone: its view (the garrison by type and anchor, its army by slot, its removable flag) and its moves reach other players only as the garrison's changed army above. Neither names the garrison by its object index (E12 T44: "The original computer's own map rules"). Each army command is validated against the trusted actor and the open decision, never a payload's owner: the armies named must be the decision's pair (or a meeting's, an army dialog's, a town's rows), and **the one owner rule** holds (ADR-0016 point 3): a stack is taken only from a bar of the acting player; into a bar of another owner, none included (a non-removable garrison), a command only moves or splits a stack into an empty slot, never merges into, swaps with or dismisses its stacks; a hero's last stack never leaves its army; each refusal typed, the state untouched (ADR-0004; batch E12's E12-3, D-61 the original). A garrison's battle is its sides' owners' (its owner's side without a hero, played outside its turn, or unowned guards, the neutral seat's).
- **A bonus visitable** shows every viewer that sees it its type. **A team's kind marks** are its own (the hint's bonus line; a new mark told to each player of the team that did not hold it). A Fountain of Fortune's knowledge is by object, **its value never** (the visitor learns it as its hero's bonus); its draws come from the setup's and the game's streams, server-only (E08 decision 9), and are told to no one. **A Spring's entrances' state never** shows (a weekly object's contents never do). A hint over an unexplored tile shows nothing (batch E12's E12-16, ADV-VIS-006).
- **To the visitor's owner alone:** a hero's battle bonuses with each once-mark's amounts and its day's and week's marks (its own hero's view on the map), the movement gains (the points left and the day's maximum), the Sirens' losses and the Stables' upgrade (by slot), and a refused visit with its reason (visited, full, emptied). In a battle each visit's morale and luck is a source of the hero's effects, public as every hero's (ADR-0013 point 9).

Increment 13 (creature banks; ADR-0016 points 1, 4 and 6, ADR-0017 points 2, 4, 6 and 11, ADR-0022 point 8; `docs/epics/E08-design.md` §10, §13, §16, survey `rules/surveys/E08-banks.md` §7, batch E13's §14) adds (E08 T122; the events are existing variants; teams come with E10: until then a player's team is the player alone):

- **A creature bank** shows every viewer that sees it its type, and by **its team's visit mark** what the original's hint shows (`army_description_text` 0x40ABE0, as a mine's guards): not visited; visited and looted or with no guards standing; or the word of the guards' total count with their creature when every stack is of one (its popup, ADV-INF-009, each kind once with the word of its count), never their stacks or counts. The mark and that view are live for every team that visited: a battle's survivors and the loot change it (`GuardsChanged` to the players whose team visited it). A hint over an unexplored tile shows nothing (ADV-VIS-006).
- **Hidden from every viewer** until the battle (its stacks and counts, the battle's own view) and the win (the reward's events): the level, the guards' counts and split, the upgrade, the artifacts and the reward. The draws come from the setup stream when the game is built, server-only (E08 decision 9), and are told to no one.
- **A team's marks** are its own: an attack kind marks the visitor's team at the visit (so a declined attack teaches its team the guards' word without a fight), a search kind only after a yes (D-66, batch E13's E13-2); each player whose mark is set anew is told (`ObjectMarked`), then the hint.
- **To the visitor's owner alone:** the offer (`Fight` or `Search`), a looted visit (`ObjectEmpty`), the reward (the creature joined or the army dialog, the artifacts, the gains) and a looted search's once-bonus (−1 morale and its once-mark, the hero's own view on the map). The answer is validated against the trusted actor and the open offer, as every offer's; a refusal leaves the state and the streams untouched (ADR-0004). The battle is its sides' owners': the guards' side is unowned, the neutral seat's. **The bank flag** (`BattleSetup::creature_bank`) is public but not in the battle's observation: its effects show in the battle itself (ADR-0022 point 6).

Increment 14 (the trades and services; ADR-0016 points 1, 4 and 6, ADR-0017 points 6 and 10; `docs/epics/E08-design.md` §10 to §17, survey `rules/surveys/E08-trades.md` §8, batch E14's §21) adds (E08 T131; the events' names come with the build, T133b and T134; teams come with E10: until then a player's team is the player alone):

- **A market, an Altar of Sacrifice, a Hill Fort and a War Machine Factory** show every viewer that sees them their type, the same to all (no owner, no flag); the market's rates are the ruleset's, public.
- **A Black Market's stock** is server-only outside its visitor's open decision: the market's view shows the seven with the sold ones empty to the decision's owner alone; no viewer keeps anything of a market it visited (the original shows the stock only in the window). Its draw comes from the setup stream when the game is built, server-only (E08 decision 9), and is told to no one.
- **Every answer is validated against the trusted actor and the open decision, never a payload's value:** the decision the actor's own and of the named kind; a market's screen one the object has, the lots, the amount and the slot within what the treasury and the army hold (the army keeping one creature), the entry unsold and the hero able to receive its artifact (A-46 fixed: refused before paying), the price, the rate and the most the state's; a transfer's recipient another player still in the game; a sacrifice's places, slots and amounts the hero's own, what its faction allows, at most 23 artifacts, never the Spell Book or the Catapult, its total above 0; an upgrade's row upgradable and its price within the treasury, `All` only when every row's is; a factory's machine one the hero lacks. Each refusal leaves the state and the stream untouched.
- **To the decision's owner alone:** the window's opening and view (the rates, the stock, the Altar's values, the Hill Fort's rows and prices) and each trade's, sale's, purchase's, sacrifice's and upgrade's changes (the treasury, the army, the hero's artifacts and experience, its levels); the Altar's and the Hill Fort's kind marks to each player of the team that gains one (increment 12's). **A transfer** shows its recipient its gain alone, never the giver's object or treasury (the original's hot seat shows the treasury only).

Increment 15 (the Prison, the Market of Time and the adventure spells; ADR-0013 point 17, ADR-0016 points 1, 3 to 6, ADR-0017 points 1, 4 and 10; `docs/epics/E08-design.md` §11, §13, §14, survey `rules/surveys/E08-spells.md` §2, §10, batch E15's §18) adds (E08 T140; the events' names come with the build, T141a to T143b; teams come with E10: until then a player's team is the player alone):

- **A prison** shows every viewer that sees it its type, never its prisoner (the original's popup names the prison alone: batch E15's E15-1); the prisoner is in no player's list and in no observation. **A freed prisoner** arrives as a hired hero does (`PrisonerFreed` to its owner and every player that sees the tile, as `HeroHired`); the prison's removal is any object's. A visit at the eight heroes on the map (`PrisonFull`) and an emptied prison are the visitor's owner's alone. **The Market of Time** shows its type; it has no state.
- **A hero's day spells** (its Fly and Water Walk levels, its doors of the day) are its owner's, in its own hero's view; another viewer sees their effects only: a door's relocation as a jump (`HeroTeleported` to the viewers of each end), a summoned boat's leave and arrival by tile, a scuttled boat's removal, a created boat's arrival.
- **A cast** (`GameCommand::Cast`) is validated against the trusted actor and the state, never a payload's value: the actor's turn with no decision open, the hero its own and on the map, the spell among the hero's available spells (no book test, ADR-0013 point 17.3) and one of the adventure part's, the ground's highest spell level and the anti-magic garrison, the cost the state's (`map_spell_cost` at the mastery on the hero's tile's ground) within the spell points, then the adventure's checks (the target within the window, the boats, the day's doors and points). Each refusal is typed and leaves the state and every stream untouched (ADR-0004); a **charged failure** is an accepted cast whose cost is paid and whose reason is told to the caster alone.
- **The chance draws** (Summon Boat's and Scuttle Boat's) come from the caster's stream, server-only (E08 decision 9), after every check, and are told to no one but by their outcome.
- **The hidden tiles:** under `strict-fixed` the legal moves never depend on a hidden tile (the flight's compromise, the door's and Scuttle Boat's targets offered on any hidden tile in the window, the truth read only at the cast), and a failed door onto a hidden tile or any Scuttle Boat cast onto one reveals that tile to the caster's team; under `faithful` the flight's reach and those targets read the hidden truth as the original's (`ADV-QUIRK-15`, `-51`, `-52`: fix-optional, the user's flags, E08 decisions 399, 402), a leak the profile accepts.
- **A walk in progress** (F5; GAM-DEC-014, GAM-SYS-004, ADV-MOV-013, ADR-0017 point 13): `Walk` is validated as `MoveHero` against the trusted actor (its turn with no open decision, its hero, the whole path checked and priced before anything changes, a refusal leaving the state untouched). The rest of the path is its owner's alone: `WalkOpened` and the walk's view (the hero alone) reach the owner only; another player learns only the steps it sees (`HeroStepped`, as a move's), never the remaining path or where the plan ends. **A step's points left** (`HeroStepped`'s points, MCL-Q39 (a)) are told to the hero's owner alone, as its own hero's points are. While the walk is open its owner's only legal command is its stop (also the system's default answer); the next step is the trusted host's `SystemCommand::Step` alone (`SystemOnly` from a seat), refused unless the player's first decision is a walk; a step and a stop apply only what the plan fixed at the walk's command, from the state then, so no streamed step tells more than the whole move would. **A server steps it on its own clock** (E24 L7; `h3_protocol::session::game::walking`): the pace is a hint of the seat's (`step_ms`, held within 10 to 1 000 ms, none in an echo), so a seat neither holds the game nor rushes it by it, and the turn's time runs on through a walk (one that runs out walks the hero to his walk's end at once, by the system's steps, then ends the turn: no time gained); each step is told to each player as a command of its own, so the reveals reach the owner no sooner than its hero walks, and a player that sees nothing of a step is sent **nothing, not an empty message**, so that the messages' count tells neither a hidden walk's length nor its pace (the `Walk` itself is told as any seat's command: an empty message where nothing of it is seen). A stop that comes after the walk's end, or from another seat, is refused and changes nothing; a dropped connection leaves the walk to its end, and a seat taken again in mid-walk is told what its view holds then.

### What a viewer may know: a town (E09 increment 1)

The list the town epic owns (ADR-0028; the design note `epics/E09-design.md` §12 and §17,
survey `rules/surveys/E09-towns.md` §12: the original's map picture, hint and right-click popup;
rules TWN-VEW-001 to -003); `h3_game::observe` (`GameObservation::towns`) and `project` implement
it (E09 T8a2, T8b1, T8c1, T8c2), `h3-game`'s `town/tests/view.rs` checks it. A player's team is
the map's (E10 T3a, GAM-TEM-001; every colour its own on a map without teams); a neutral town is
nobody's team.

- **Public where the viewer has explored a tile of the town** (a tile only on its fringe gives
  no view): its object links to it (`ObjectView::town`), its owner (the flag), faction, name, fort
  level and whether it has a Capitol. Whether it is defended only as the step and the legal moves
  tell it (a reachable town's cursor).
- **The garrison** to a viewer of another team by its level, the number of the viewer's own towns
  with a standing Tavern, at most 2: 0 nothing, not even whether it is empty; 1 each stack's
  creature, packed in slot order (never the slots); 2 also each stack's size word (the monsters'
  words).
- **The top level** (3): the stacks' counts, the hall level and the day's income (the gold and
  the silo's resources), to the owner's team, and to a viewer one of whose own heroes on the map
  has a Visions creature in its army (the AB pack's Rogue) or, since E12 T29b, a Visions cast at
  Expert, and stands on the level of the town's entrance within its Visions radius (Visions'
  effect at Expert, 3, times the hero's Power, at least the adventure part's
  `visions_min_radius`, 3: one model, `h3_adventure::VisionsReach`; E09 T8c2, E12 T29b), as the
  original's popup shows them. The garrison by slot (the town screen's,
  which the garrison's `StackChanged` events change) is the owner's team's only.
- **Never public:** the town's other buildings, its ever-built and forbidden sets, the Escape
  Tunnel and the defender's bonuses; a merge's stacks (the visitor's owner's); a draw's values
  (a random town's faction before it is seen, a neutral garrison, the start's dwelling), drawn
  from server-only streams.
- **Events:** a capture (`TownCaptured`) and a change of the town's picture (`TownChanged`) to the
  players that see the town and to its new owner; the capture's reveal to the new owner alone
  (`TilesRevealed`). A siege is told as any battle, to its sides' owners; others learn its
  effects where they see the town. The day's income is told to its owner alone, in its
  `ResourceGained` with the mines' and the heroes', and as the answer to `GameQuery::Income` (E24
  L10, protocol v171, GAM-RES-003): the asking player's own, what an ordinary day gives it as
  things stand, on any player's turn, never another's; the question names nobody, changes nothing and draws nothing.
- **A town's `TownId`** (ADR-0028 point 3: its index among the map's towns in object order) names
  it in the views and events, so a seen town's id tells how many towns come before it in object
  order, seen or not. Kept, as ADR-0028 point 3 names a town by it in the commands, events and
  observations (unlike an object, named by type and anchor); in the original each player of a
  game holds the map file, which lists the same towns.

### A town's construction (E09 increment 2)

ADR-0028 points 2 and 6, ADR-0017 points 1, 2 and 10, ADR-0016 point 6 (E09 decisions 42, 45,
47; the design note `epics/E09-design.md` §29 and §31; rule TWN-VEW-004). The build task
(E09 T18b) implements it; `h3-game`'s view tests and the hygiene and told-views properties check
it with builds.

- **The build is the owner's** (`GameCommand::Town(TownCommand::Build { town, building })`):
  the actor must own the town and be in its turn with no open decision; the price is the
  building's cost from the town part, paid from the actor's own treasury, never named by the
  command. The original's build dialog refuses any other player (batch TWN-2, survey
  `rules/surveys/E09-construction.md` §13), so no visitor spends its own or another player's
  resources in a town it does not own. A refused build changes nothing.
- **Public where the town is seen:** as increment 1's, plus **whether it was built in today**
  (the popup's portrait); its fort level and Capitol change with a build.
- **The owner's team's** (since E24 M8, MCL-Q195; TWN-VEW-004): the town's buildings (ever built,
  forbidden, so the standing ones), at any time and on any turn, each change told as to the owner:
  the original opens the town screen of any town of the viewing player's team from the map, with no
  test of the owner. Not Visions' top level (the popup shows no buildings).
- **The owner's alone:** the legal builds; the order of its list of towns (TWN-LST-001,
  `GameObservation::town_list`, protocol v169), which tells when each was taken: not an ally's.
- **An ally's visit** (E10 T3c2, TWN-VEW-004): while its hero stays the visiting player also sees
  the Mana Vortex's week flag (increment 5), told at the entering step, at every change and at the
  leaving.
- **Never public:** another team's town's buildings, another player's legal builds; the town's boat
  spot (increment 5 places its view as a Shipyard's boat tile, the owner's team).
- **Events:** a build and a town event's buildings (`TownBuilt`) and a town event's firing
  (`TownEventFired`) to the owner alone, the creatures it added (`TownCreaturesAdded`, E24 M7 R6)
  to the owner alone, its resources in the owner's `ResourceGained` and
  `ResourceLost`; every change of a viewer's view of a town it sees (a build's, a capture's, a
  siege's garrison, the day's start's marks, a new Tavern's raised levels) told to that viewer
  alone as its whole view (`TownChanged`, then the stacks its level shows and its top level's
  income lines; E09 T18b2a, SRV-Q26), so a viewer learns what its own view shows and nothing of
  another viewer's level. A change of Visions' reach is told, after the command, by the views
  whose top level it flips, a flip the step told at its level not told again (E12 T30,
  `h3_game::visions::Moved`; `TWN-STUB-13` closed).

### A town's growth, recruitment and the army rows (E09 increment 3)

ADR-0028 points 2 and 6, ADR-0017 points 1 to 6, 8 and 10, ADR-0016 points 3 and 6 (E09
decisions 71, 75, 77, 80 to 83; the design note `epics/E09-design.md` §46, §47 and §55; rules
TWN-VEW-001, -004). The build tasks (E09 T25 to T28) implement it; `h3-game`'s view tests and the
hygiene and told-views properties check it with growth, recruits and garrison heroes.

- **Public:** the week's kind (`WeekStarted`, the observation's calendar), as the month's; since E24
  L5 (protocol v171) a normal one's name with it (GAM-CAL-005), drawn from a generator of its own whose
  few bits tell nothing of a stream or the seed.
- **The owner's team's:** a town's available creatures and its Portal of Summoning (its creature
  and count), beside its buildings in the town view (since E24 M8, MCL-Q195: the ally's screen's
  panel, its fort's rows and its read-only hires show them). **The owner's alone:** the hire
  dialog's view and `HireOpened` for a town's source. Another team's player learns a town's counts
  only by what its own view's level shows of the garrison.
- **The towns' stream is server-only** (ADR-0017 point 5): the week's kind is told once drawn;
  a neutral town's garrison week and a Portal's pick are told only as their results, never their
  draws. A Portal's other draws come from the acting player's stream after every check, so a
  refused command draws nothing.
- **Recruitment is the owner's** (`GameCommand::Town(TownCommand::Recruit { town, building })`):
  the actor must own the town and be in its turn with no open decision; the source is a standing
  building of the town; the creature and the amount are checked against the town's stock in the
  store, the room in the target army by the adventure and the price, the core's, against the
  actor's own treasury; the command names neither price nor target. The target is the town's
  **upper bar** (the garrison hero's army when one stands, else the town's garrison), never the
  visitor's army (batch TWN-3's TWN-3-6). A refused recruit or purchase changes nothing.
- **The garrison hero's moves are the owner's** (`TownHeroes { town, change }`: enter, leave,
  swap): the town's owner in its turn, the heroes its own; an ally's visitor moves nothing (TD-17,
  the original's). **The rows** (army commands naming a town's upper bar, alone or with its
  visitor's army) are admitted only for the actor's own town, by E08's one owner rule; they open
  no decision and draw nothing.
- **A garrison hero** is seen in its town's view at the level that shows the garrison's army
  (level 3) as the garrison, and by its owner among its own heroes with its town in place of a
  tile; nobody sees it on the map.
- **Events:** the week's and the month's writes told to each town's owner as its whole view
  (`TownChanged`), a neutral town's grown garrison to each viewer at its level; a purchase's
  `StackChanged` to the owner and the upper bar's change to the town's viewers at their level; the
  hero moves as heroes leaving and entering the map, by name (`GarrisonEntered`, `GarrisonLeft`)
  only to the viewers that see the town's garrison hero (its view's level 3: the owner's team,
  Visions within reach; E09 T31), and the town's change to its viewers. A hero that comes out is
  first told to every viewer of the entrance but its owner as any hero come into sight
  (`HeroSighted`: what the map shows of it; an ally too since E24 M8 T10).

### The Tavern and the Thieves' Guild (E09 increment 4)

ADR-0017 points 1 to 4, 6, 10 and 11, ADR-0016 points 3, 4 and 6, ADR-0028 points 6 and 8 (E09
decisions 103, 109, 111, 112, 115 to 119, 126; the design note `epics/E09-design.md` §61 to §69, §73
to §75; rules TWN-TAV-001 to -009, GAM-DEC-010, GAM-MAN-003). The build tasks (E09 T37 to T39)
implement it; `h3-game`'s view tests and the hygiene and told-views properties check it with tavern
heroes, hires, leaves and the guild.

- **The owner's alone:** a player's two tavern heroes (each the hero's id, type, details as the
  tavern's held hero screen shows them, army by slot, formation and tactics flag; no points, no
  returning mark, no learned spells, no offered levels, the backpack's first five places and its
  count; E09 decision 134), whether or not it owns a Tavern, and their changes (`TavernOffered` and
  its `TavernPartSeen`s) after a week's release and fill, a hire's replacement and a hero's return.
  Never another player's.
- **Never shown:** the pool's statuses (which types are free, offered to another player, taken or
  out of the game), the away records and the returning marks; a leave without a return tells nothing
  beyond the hero's removal.
- **The taverns' stream is server-only** (ADR-0017 point 5): the fills are told only as their
  offers, never their draws. A hire's replacement draws from the hirer's stream and a return's slot
  from its owner's, each after every check, so a refused hire draws nothing.
- **The hire is the owner's** (`GameCommand::Town(TownCommand::Hire { town, slot })`): the actor
  must own the town and be in its turn with no open decision; the town must have a standing Tavern
  and no visitor, the slot the actor's own tavern hero; the actor's heroes on the map must be fewer
  than the part's `most_heroes` (a garrison hero not counted) and its own treasury pay the part's
  price; the command names neither price nor hero nor tile. The map Tavern's hire is an answer of
  the actor's own open tavern decision, checked the same way without the visitor test (a hero on the
  Tavern's visited tile refuses it). A refused hire changes nothing.
- **The dismissal is the owner's** (`Manage::Dismiss { hero }`): the actor's own hero on the map or,
  since E24 L10, in its own town's garrison, in its turn with no open decision, not a town's
  visitor, not the hero the scenario's loss names, not its last hero on the map while it owns no
  town; a refusal changes nothing.
- **A hired hero** is seen as any hero on the map: `HeroHired` (the hero, its type, owner and tile)
  to the owner and every player that sees the tile, its slot to the owner alone; the owner's view of
  it is the tavern slot's it held, with its own details the slot did not show told to it alone
  (`HiredPartSeen`: the levels last offered, the backpack past its first five places, the learned
  spells). A dismissal is told as a removal (`HeroRemoved`) to the owner and
  the players that see its tile; a garrison hero's to its owner alone, and the town's emptied bar
  (`TownChanged`) to each player whose view of the garrison it changes, at that view's level.
- **The Thieves' Guild** shows, at the viewer's level (its towns with a Tavern counted to 5, as the
  original's window), the places of every player in the game in each row it shows, equal values
  sharing a place, **never the values**; by level, each player's best hero's type, then its four
  primary skills, then its kind, then its best creature; the best hero is named by its id only where the game's looks give it a
  look of its own (`hero_looks.heroes`: a map's hero or prisoner, whose id every viewer already
  holds), never otherwise: another hero's id would tell when its record was made, a part of the
  taverns' draws (E09 T92b, MCL-Q309 (b); TWN-Q53); from level 3 each shown player's kind (a computer's
  Warrior, Builder or Explorer, as its map sets it or as drawn at the start, a human's Human;
  GAM-SET-005, MCL-Q310), none below; never a screen of another player's hero or creature. It
  is a query answered only in the viewer's turn while it owns a town with a Tavern, sees the
  buildings of an ally's with one (E24 M8: that town's screen opens for it) or has a tavern
  decision open (on the wire `GameQuery::ThievesGuild`, for the asking seat's player only); a Den
  of Thieves' visit tells its visitor's owner alone the guild at everything (`ThievesGuildSeen`
  and its `GuildPartSeen`s). It changes nothing and draws nothing.

### The mage guild (E09 increment 5)

ADR-0028 points 2, 5 and 6, ADR-0017 points 1 to 4 and 10, ADR-0016 point 4, ADR-0013 points 15.5
and 16.6 (E09 decisions 167 to 180; the design note `epics/E09-design.md` §85 to §94; rules
TWN-GLD-002 to -009, TWN-VEW-004 amended). The build tasks (E09 T47b to T49) implement it;
`h3-game`'s view tests (`town/tests/view.rs`) and the hygiene and told-views properties check it
with guilds, learning, the Vortex and the book.

- **The owner's team's:** a town's guild, with its buildings, per level 1 to 5 the spells the guild
  shows (none above the guild level) and whether an Aurora Borealis teaches every spell there (since
  E24 M8, MCL-Q195: the guild's window tests no owner). Never to another team's viewer, not even
  Visions' top level (the original's quick view shows no spells, survey
  `rules/surveys/E09-towns.md` §12.3).
- **The owner's and a visiting ally's:** the Mana Vortex's week flag, which no part of the screen
  shows, only the box of a hero it serves; false to the rest of the owner's team.
- **Never shown:** a guild's slots it does not show (the spare without the Tower's Library, every
  level above the guild level), not even to the owner: a build that shows them tells them then
  (`TownChanged`); a capture shows the new owner what the guild shows.
- **The towns' stream is server-only** (ADR-0017 point 5): the guilds' draws at the build are told
  only as the spells a guild shows; nothing in play draws a guild.
- **The opening is the owner's** (`GameCommand::Town(TownCommand::Open { town })`): the actor must
  own the town and be in its turn with no open decision (`UnknownTown`, `NotOwner` refused,
  changing nothing); the command names no hero and no spell. It is free and may be repeated: the
  Vortex gives once a week a town (the flag) and a hero learns only spells it does not know, so a
  repeat changes nothing.
- **The spell book's purchase is the owner's** (`GameCommand::Town(TownCommand::BuySpellBook {
  town })`): the actor's own town in its turn with no open decision and a standing Mage Guild; the
  hero the town's visitor, else its garrison hero, wearing no spell book; the part's price from
  the actor's own treasury. The command names neither hero nor price; each refusal (`NoGuild`,
  `NoHero`, `HasSpellBook`, the treasury's) changes nothing.
- **Events:** learning as `HeroChanged { change: LearnSpell(spell) }` per spell and the Vortex as
  `HeroChanged { change: SetSpellPoints(points) }`, each to the hero's owner, then the town's
  `TownChanged` for the cleared flag (in the owner's part); the book's purchase as `ResourcePaid` and
  `HeroChanged { change: AddArtifact(book) }` to the owner, then the learning's; a week's set
  flags in the week's views; the night's refill tells nothing (the points in the owner's
  observation, as the day's regain).

### The town's trades (E09 increment 6)

ADR-0028 points 2, 5 and 6, ADR-0017 points 1, 3, 4, 6 and 10, ADR-0016 points 1, 4 and 6 (E09
decisions 202, 203, 207, 209 to 214; the design note `epics/E09-design.md` §101 to §114; rules
TWN-MKT-001 to -005, TWN-STK-001, -002, TWN-SMT-001, TWN-SHY-001, TWN-UNI-001, TWN-TRF-001,
TWN-VEW-005). The build tasks E09 T56 to T60 implement it, each with its view tests; the fold
gate checks that every change is told.

- **The merchants' stock is seen only in its window:** a town's market view (GAM-DEC-011's
  `MarketView`) shows it with its prices to the window's owner alone, as a Black Market's, beside
  the artifact sale's places; never in a town view, never to another viewer, and no event tells
  anyone else that a purchase emptied an entry. Its draws (the setup stream at the build, the
  towns' stream each month) are server-only (ADR-0017 point 5), told only as the stock a window
  shows; so are the artifact pool's marks (the artifacts kept out of the draws), in the adventure
  state and never projected.
- **The market view is the window's owner's alone:** its place (a map object or the town), its
  hero (none possible at a town), E08's `MarketOffers` (the screens, the count, the lots, the stock
  with its prices, the sale's places and prices) and the recipients. **The University's view**
  (GAM-DEC-006's, its owner's): the place, the hero, the skills with their slot states, the price.
  The town view is unchanged; the boat at a town's spot is the map's view (fog as ever).
- **Every town command of the trades is the town owner's** (`GameCommand::Town(..)`): the actor's
  own town, or a town of its team its own hero visits (E10 T3c2, `TWN-STUB-21` lifted: the
  window where the Artifact Merchants or the Freelancer's Guild stand, the University, the
  Transformer, the Blacksmith and the boat, each for that hero at the actor's count and
  treasury; an own town's ally visitor is served nothing), in its turn, with no open decision;
  `h3-towns` checks the town's part, the game the rest. No command names a price, a rate, a count
  or a stock: each is the part's, the core's or the state's at the moment it applies; each refusal
  is typed (`TownCommandError`) and changes nothing.
- **`Market { town }`** names no building and no hero: the game names the window's hero (the
  visitor; the garrison hero only with `TWN-QUIRK-15`'s flag off) and refuses a town without the
  buildings (`NoMarket`) or without the hero they need (`NoVisitor`). The count is the actor's own
  Marketplaces, read from the store at each view and answer. The window's answers are checked as a
  map market's (`Screen` for a screen the town does not offer; `Entry`, `NoPrice`, `NoRoom`,
  `CannotPay`); **`SellArtifact { place, take }`** sells the window's hero's own artifact (`Screen`,
  `Place`, `NotTradable`, `NoPrice`), the place priced being the place removed (T-20 fixed); a
  transfer goes to another player still in the game.
- **`University { town, hero }`**: the named hero the town's visitor or garrison hero and the
  actor's (`NotTownHero`), a standing University (`NoUniversity`); each purchase at the part's
  price from the actor's treasury.
- **`BuyWarMachine { town, building }`**: the named building of the town's record, standing, with
  a `war_machine` (`UnknownBuilding`, `NotStanding`, `NoWarMachine`); the window's hero
  (`NoVisitor`) wearing no such machine (`HasWarMachine`); the machine's creature's cost from the
  actor's treasury.
- **`BuildBoat { town }`**: a standing Shipyard (`NotStanding`), the town's spot free of an empty
  boat and of a hero (`BoatSpotTaken`), the part's price from the actor's treasury; no hero needed.
- **`Transform { town, army, slot }`**: a standing Transformer (`NoTransformer`), the visitor's
  army (`NoVisitor`) or the upper bar's, a stack in the slot (`UnknownSlot`, `EmptySlot`) that
  changes (`NothingToTransform`); free, the count kept.
- **Events:** `MarketOpened` and `UniversityOpened` name their place (a map object or a town);
  every change is an existing event (`ResourcePaid`, `ResourceGained`, `StackChanged`,
  `HeroChanged`, `BoatBuilt`, `DecisionClosed`), told to whom E08 tells it: `ResourceGained` to a
  transfer's recipient alone, with who sent it since E24 M6 T9 (`ResourceSent`, ADV-MKT-004: the
  original's message names the sender); a computer's request of a human ally to that ally alone
  (`ResourceAsked`, ADV-MKT-009, E24 L5b), who asks and for which resource, as the original's box
  tells (so what the asker is short of), never an amount; `BoatBuilt` by the fog's rules, `StackChanged` and `HeroChanged` to
  the owner and to the viewers who see the army or the hero. The fold gate covers each.

### The buildings for heroes and the map, the creature upgrade (E09 increment 7)

ADR-0028 points 2, 5, 6 and 9, ADR-0017 points 1 to 4 and 8 to 11, ADR-0016 points 1 and 3 to 6,
ADR-0015 point 4, ADR-0013 points 2, 13.6 and 15.6 (E09 decisions 239 to 250; the design note
`epics/E09-design.md` §121 to §135; rules TWN-ONC-001, TWN-STB-001, TWN-TRS-001, TWN-PND-001,
TWN-LHT-001, TWN-SGT-001, TWN-COV-001, TWN-NEC-001, TWN-UPG-001, TWN-VEW-006, TWN-SET-010,
TWN-VIS-002). The build tasks E09 T66 to T71 implement it, each with its view tests; the fold
gate checks that every change is told.

- **A team's lost tiles:** the Cover of Darkness's hide takes tiles out of a team's explored grid
  (ADR-0016 point 5: the fog may now shrink). Each team is told only how many tiles it lost
  (`TilesHidden`, a count: neither the town nor the tiles), never another team's; the lost tiles'
  views and the re-reveal around the owned objects come with the server's reveal by the viewer's
  grid, as a step's reveal. The server's reveal also names what the viewer saw and no longer sees
  (`GameReveal::lost`: heroes, objects, empty boats, towns' and map garrisons' views; protocol v99,
  E09 T69b) and the protocol's fold drops it, so a lost tile is shown as one never explored until
  it is explored again; what the viewer learned by its visits stays.
- **What a building gives is derived, never named:** the visit's gains (the primary skill, the
  experience, the Stables' points), the Treasury's gold, the Pond's resource, the towns' sea
  points and the Necromancy's towns part are the part's and the state's at the moment they
  apply; no command names a building, a hero to gain or an amount. The Pond's draws come from
  the towns' stream, server-only (ADR-0017 point 5), told only as the week's line in the owner's
  town view (a capture's new owner sees the week's draw).
- **The marks and the sea points:** a hero's marks of towns are E08's once-per-hero marks, seen
  as its visit marks are (its owner's hero view); the towns' sea points are their player's; no
  viewer learns another player's.
- **`Upgrade { town, army, slot, target }`:** the actor's turn checked by the game; the army the
  garrison row of the actor's own town, or the visitor row of a town of the actor's team whose
  visitor is the actor's (`NotOwner`); a stack in the slot (`EmptySlot`); its creature the town
  faction's base creature of a level whose upgraded dwelling was ever built, `target` that level's
  upgrade (`NoUpgrade`); the price the part's cost difference times the count, in 64 bits, from
  the actor's treasury (`CannotPay`). The payload's `target` is checked, never trusted as a
  price; each refusal is typed (`TownCommandError`) and changes nothing.
- **Another team's hero on an own town's entrance** (T-29, `TWN-QUIRK-25`): the import refuses a
  map that places one (TWN-SET-010); wherever the state arises it is no visitor, so it takes no
  service, gain or learning of the town and causes no siege (TWN-VIS-002).
- **Events:** the gains, the payments, the upgrade and the reveals are existing events
  (`HeroChanged`, `ResourceGained`, `ResourcePaid`, `StackChanged`, `TilesRevealed`), told to whom
  E08 tells them; `TilesHidden` is the one new event (ADR-0016 point 6).

### Travel and the Grail (E09 increment 8)

ADR-0028 points 2, 5, 6 and 9, ADR-0017 points 1, 2, 4 and 8 to 11, ADR-0016 points 1 and 3 to 6,
ADR-0015 point 4, ADR-0013 points 2, 14.6 and 17.4 (E09 decisions 276 to 291; the design note
`epics/E09-design.md` §141 to §160; rules TWN-TPT-001 to -003, TWN-CGT-001, TWN-OBL-001,
TWN-PUZ-001, -002, TWN-GRL-001, TWN-DIG-001, TWN-GRB-001, -002, TWN-VEW-007). The build tasks E09
T77 to T83 implement it, each with its view tests; the fold gate checks that every change is told.

- **The Grail's place is never sent** (decision 284): the static map holds it server-side; no
  view, observation, protocol message or record carries its tile, the owner's, an ally's or a
  spectator's; the puzzle never draws its mark, even with every piece uncovered or after the
  dig. Since E24 M6 T6c1a (GAM-RUM-004; MCL-Q223 (3) amends decision 284) the tavern's rumour, a
  query to a human player whose tavern may open (GAM-RUM-005), tells the buried Grail's region of
  the map's thirds and whether it lies underground, or its tile's terrain, as the original's
  taverns do; never a column, a row or a tile. Since E24 M6
  T9 (protocol v166) a map's own rumour comes with its text, untrusted text of the map's file bounded as its other
  texts, to that player alone and never its name: the map's author's words, which the original shows there. A dig tells `Dug { hero, found }` to the viewers that see the tile and `found`
  to the hero's team alone, so a failed dig tells others nothing of where the Grail is not.
- **The puzzle is masked and view-local:** a projection built per viewer from its own team's
  obelisk marks, never stored and never a draw (the state is the same whether or how often a
  player looks; T-34 fixed). It carries the count, the uncovered pieces and, each by its
  place in the view, the terrain of the view tiles whose centre lies in no covered piece and, since
  E24 L8 (protocol v171), the pictures of every tile an uncovered piece touches: its terrain's
  picture and the non-flat objects drawn there, each whole, its template and its anchor, also where
  its other cells lie under covered pieces; for a touched tile off the map the frame of the map's
  edge drawn there (its column or row modulo 4). Never the view's origin in map coordinates, never
  a tile no uncovered piece touches. The pictures beyond the centres' tiles widen decision 284 by the
  user's answer (MCL-Q557 (a), 2026-12-29): a changed client can see a mountain or a wood partly under
  covered pieces, never the Grail's place. The walk's and the view's generators are local ports seeded
  from the colour and the Grail's tile, not the game's streams, and run only on the server.
- **The scenario information** (GAM-SCN-001; E24 L8b, protocol v173, `GameQuery::Scenario`) is one
  answer, the same for every player of the game and for nobody else, on any turn: the map's header
  (the host's file's name, description, size, marks, seats, teams), the difficulty, **each player's
  faction and first hero as the game was begun, a Random choice as drawn**, and of the special
  conditions the towns they name with whether each has a Fort, Citadel or Castle now, the heroes
  they name by id (every hero's own name is told to all, GAM-HER-006), and the
  monster's creature, level and part of the map (thirds of its side), never its tile. The original
  shows it to every player, so this query alone tells one another's faction: an observation still
  keeps it to its player (v166). MCL-Q559 (a), the user, 2026-12-29: as the original's, in this window alone.
- **The obelisks' marks** are their team's: each player sees its own team's count (v of n) and
  puzzle, never another team's; `ObeliskVisited` goes to the visitor's team alone.
- **Travel's checks:** Town Portal's destination, mastery, points and mana are derived on the
  server (the hero's ground, the adventure part's points); at Advanced and Expert the payload's
  town is checked against the towns the rule allows, never trusted. `CastleGate { town, target }`:
  the actor's turn checked by the game; `town` the actor's own or an ally's whose visitor is the
  actor's (`NotOwner`), a standing gate (`NoGate`), a visitor (`NoVisitor`), with
  `TWN-QUIRK-29`'s flag off the visitor the actor's own; `target` a town of the actor's own with
  the gate ever built and no hero on its entrance (`Target`). The dig's refusals (`NotFullDay`,
  `BackpackFull`, `Water`, `NotDiggable`) are tested whether or not the Grail lies there, so a
  refusal tells nothing of the place. Each refusal is typed and changes nothing.
- **The Grail's building** is offered and built only while a hero of the town carries the core's
  `grail` artifact, taken from that hero by the build; the scenario's Grail ban is the town's
  forbidden set, its owner's to see as any forbidden building.
- **Events:** the moves (`HeroTeleported`), the learning, the visit's gains, the build, the
  artifact moves and a dig's Hole are existing events told to whom E08 tells them;
  `ObeliskVisited` and `Dug` are the new ones (ADR-0016 point 6). A hero standing on an event
  that has not fired for it is refused a dig (`NotDiggable`) and is listed none, which tells its
  player that an event lies under it before it fires, as a landing's refusal on a coastal
  event's tile does (ADV-SEA-003): the original's tile class refuses both (`TWN-QUIRK-35`, kept in
  every profile, E09 decision 308; `h3-game`'s events property exempts that one dig).

### The inbox's other town rules (E09 increment 9)

ADR-0028 points 2, 5, 6 and 9, ADR-0017 points 1, 4, 6, 8 and 9, ADR-0015 point 4 (E09 decisions
320 to 331; the design note `epics/E09-design.md` §161 to §176; rules TWN-NAM-001, TWN-SET-001,
TWN-BLD-004, TWN-MKT-006, TWN-CGT-002, TWN-ROW-006, TWN-VEW-008, GAM-DEC-008). The build tasks E09
T87 to T91 implement it, each with its view tests.

- **The defended towns and map garrisons** (TWN-VEW-010; E24 L5, protocol v171; the user, MCL-Q37 (a):
  known play, no leak) are told with a hero's moves (`Moves::defended`), to the hero's owner: each
  one's entrance the player has explored, not of its team, that any army defends; never of what or
  how many, and in no view, so that a level-0 garrison's view stays as it is.
- **The town's name** is public: drawn on the server's setup stream at the new game, the one name
  every viewer sees; no command changes it.
- **The town screen's facts are asked** (`GameQuery::TownScreen { town }`): answered only to the
  town's owner and to the players of its team that see the town (TWN-VEW-004's buildings rule; at an
  ally's visit alone before E24 M8, MCL-Q195), else none; an ally sees the owner's Statue of Legion
  share and dwellings by creature, as the original's box shows them to whoever opens the screen. Its upgrades (E24 M7 R6) are the asking player's own:
  its own town's bars and its visitor's stacks, an ally's visitor never the upper bar's, payable by
  its own treasury. Its Artifact Merchants (MCL-Q315) are told on any turn to the player whose own
  market window there would show them (its visitor at its own town or an ally's): the stock with its
  prices and that hero's own artifacts' sale prices; never to the owner for an ally's visitor, nor
  to anyone else. Its allies' heroes (E24 M7 T9, TWN-VEW-009), as the original's town screen shows
  them: of an ally's visitor of the asking player's own town its army by slot, its stacks' numbers
  with the hero and the town, whether the guild offers it a spell book and, since E24 L10 (protocol
  v171, `AllyScreen`), what its hero screen shows: the town's own screen opens none for it, but the
  Kingdom Overview's row of the town does, whoever the hero's owner is (0x51F523); of an ally's
  garrison hero, while a hero of the asking player's visits its town, the same. What a hero screen
  shows: its level, experience, secondary skills, artifacts worn and carried, spell points, facts,
  army, formation and tactics flag, its owner's quest log (ADV-QST-011; protocol v171: E24 L5,
  MCL-Q331; a visitor's L10: that screen's Quest Log opens it), and its spells as the answer to
  `GameQuery::Book`; never the levels last offered nor the base primary skills. The town's owner alone
  is told a visitor's, the visiting hero's player alone a garrison hero's, at the ask. Nothing of
  a hero of another team, and nothing once the hero or the asking player's right to the screen is
  gone. No event follows it, and no command changes it (`AllyHero`, `NotYourHero`). A query changes
  nothing and draws nothing.
- **A spell book over a window** (`GameQuery::Book { hero, moved }`, E24 M6 T9, protocol v166; GAM-SPL-002): the asking
  player's own hero's spells as if its artifacts were where its client's window holds them (the Altar's, which moves
  nothing before it is left). The hero is checked as in every such question; each place holds an artifact and is named
  once, no more places than the hero has artifacts, each position takes what is put on it: else no answer, every failure
  alike. The answer tells only what the player could see by making the moves; nothing changes and nothing is drawn.
- **A hero's biography is asked** (`GameQuery::Biography { hero }`, E24 L5, protocol v171; GAM-HER-008): the text the map's
  author gave the asking player's own hero, or an ally's garrison hero's whose screen it may open (TWN-VEW-009);
  for any other hero no text, as for a hero the map gives none (a refusal and a none look alike). Map text, in no view: the
  public table of the heroes' looks names no hero that has one.
- **A held artifact is asked** (`GameQuery::Held { hero, place, onto, steps }`, E24 M6 T9): what the hero
  screens show with it off the player's own hero, of that hero, and where it goes on another own
  hero or the open meeting's ally's; none for any other hero (every failure alike) and for a place
  that holds nothing. It tells what the player's view and its commands' answers tell, changes
  nothing and draws nothing: the artifact stays with its hero until a move is accepted.
  Since protocol v167 with the `steps` done since it was taken up (HER-ART-009; at most 64, else no answer): the
  answer tells only what the player could see by making them, and none where the command would refuse them.
- **A held artifact's steps are one command** (`Manage::Held { from, steps }`, E24 M6 T9, protocol v167; GAM-MAN-001,
  HER-ART-009, MCL-Q264): checked whole on copies before anything changes, at most 64 steps, on the acting player's own
  hero and the one it meets; an ally's hero is given what is in hand and nothing is taken of it (`AllyHero`), in a trade
  only of the player who acts. A step refused, or something left in hand, refuses all of it, the state untouched; nothing is lost,
  doubled or nowhere in any state, and nothing is told before the command. Each change is told as a move's is.
- **`Switch { town }`** is the owner's, checked as `Open` (the turn, no decision, `UnknownTown`,
  `NotOwner`); it teaches the town's visitor and garrison hero the guild's spells, each
  `HeroChanged` to the hero's owner, and visits no building.
- **The original computer's rules** (`TWN-QUIRK-38`'s slips, `TWN-QUIRK-40`'s exchange,
  `TWN-QUIRK-42`'s clear) are keyed on the players' setup on the server (`PlayerSetup::human`),
  never on a payload or a seat's controller, so no client claims a computer's lot, price or gate
  points; an ally's treasury never pays for a computer's gate (`TWN-QUIRK-39`, exploit-fix).
- **A town's hire closes after its purchase** (GAM-DEC-008): a further answer is refused, changing
  nothing; the reopened dialog sells from the lowered count, at the part's price.
- **`merged_visitor`** (`AdventureState`) is a pure read for the server's computer players: it
  changes nothing and reaches no client.

### The teams and the game's end (E10 increment 1)

ADR-0016 points 1, 4, 5 and 6, ADR-0017 points 1, 2, 3, 6 and 8, ADR-0028 point 6 (E10 decisions
2, 9 to 19; the design note `epics/E10-design.md` §1 to §16; rules GAM-TEM-001 to -004, GAM-END-001
to -008). The build tasks E10 T3 to T6 implement it, each with its view tests; the fold gate
checks that every change is told.

- **The teams come from the setup and never change:** no command sets a team (no diplomacy in
  play); the build refuses teams that are not dense (`SetupError::Team`, through
  `GameSetupError::Adventure`). What a team shares is its members' alone: the explored layer is
  the team's, a viewer sees a hero, town or garrison of its team at the popups' top level (each
  ally's hero's army exact, each slot a command changes told to the allies after it,
  `HeroStackSeen`; since E12 T32 the quick view's, `HeroGlanced`), a visit's knowledge is the
  team's where the original's tile bits are
  (`ObjectKnown`, each ally told part by part). While a meeting with an ally's hero is open its
  visitor's owner sees that hero whole with its army (`MeetingPartSeen`) and, since E24 M6
  T4b3a (protocol v133), its facts as its owner has them (`GameFacts`), as the exchange screen's
  other hero, among them whether any of its owner's heroes wears the Angelic Alliance
  (`HeroFacts::alliance`, GAM-HER-005; since E24 M6 T9, protocol v166: the flag its stacks' morale
  is summed with, never which hero wears it); the close ends the view of its details and facts. The
  spells the visitor taught that hero at the meeting are told to the visitor's owner (`MeetingTaught`, HER-SPL-007;
  protocol v166), as the original's box names them: it sees that hero's whole book from the opening on; the ally is told
  its own lessons alone. **In a network game's meeting of
  two humans' heroes, a trade** (GAM-TEM-005; E24 M6 T9, protocol v161), the visited hero's owner
  sees the visitor so too, each change of either hero as it is made, and which of the two acts,
  until the trade closes; no third player learns of it. Not shared, each player's own: its treasury, the border gates' keys, its
  turn, its decisions, its days without a town, the Corpse's, the Lean To's, the Spring's and the
  University's visits, its quest log (ADV-QST-011) but for two cases, each with a hero's screen
  (TWN-VEW-009): while a hero of the player's visits an ally's town with a garrison hero, that
  ally's (MCL-Q331); while an ally's hero visits the player's own town, that ally's (E24 L10, the
  Kingdom Overview's portrait of the visitor).
- **An ally's things are validated against the trusted actor:** at an ally's hero the meeting
  allows gifts only (the visitor's stack into an empty slot, its artifact into an empty place;
  nothing taken, but by the original computer's meeting, below; none of the ally's settings
  changed; each refusal typed, `AllyHero`, changing nothing, and none telling what an army the
  player may not name holds); in a trade (GAM-TEM-005) only the one of its two players that acts is
  taken (`NotActing`), by its seat, never by what a command says; the visited hero's owner, whose
  turn it is not, only on the met hero's own stacks and artifacts and by the same rule of gifts
  (any other command `NotYourTurn`), its commands numbered, journaled and counted against its
  bound as a turn's; whether a game is a network game is the host's word before the first
  command, never a client's; at an ally's town the trades are the visitor's (its treasury, its
  hero), building and recruiting the owner's alone; an ally's dwelling's hire dialog is read-only.
- **The hand-over is the host's alone:** `SystemCommand::HandOver { player }` is a system command
  (ADR-0017 point 2), never a player's (`SystemOnly`); refused, changing nothing, after the end
  (`GameOver`), for a defeated player
  (`Defeated`), a player not in the game (`UnknownPlayer`) or one that is not human (`NotHuman`).
  No player command removes a player; the server maps a resign or a dropped seat to the
  hand-over (its policy the server lane's).
- **A player's days are its own:** its days without a town are in its own view only (`DaysLeft`
  and `LastTownLost` told to it alone); its team, its defeat and whether it is human are public,
  as the game's result is.
- **A defeated player never acts again:** its commands are refused (`NotYourTurn`), a system
  command naming it `Defeated`; it leaves every loop over players (the turn order, the income, the
  taverns, the Thieves' Guild, the market's recipients), so no transfer reaches it.
- **Every command is refused after the end:** once the result is set every command and system
  command is refused (`GameOver`) with the state untouched, `legal_commands` is empty and no day
  or turn advances; `GameOver` is the last event of the command that ended the game (E10
  decision 31); the env, the replays and the server stop at a final state. The fixtures' switch
  (`GameState::endless`: nobody defeated, no end) is never a hosted game's.
- **Events:** `PlayerDefeated`, `PlayerHandedOver` and `GameOver` to every player;
  `ObjectFreed` to the players that see the object and to its old owner; a defeated player's
  heroes' `HeroRemoved` and boats' `BoatRemoved` by the fog's rules. The fold gate covers each.

### The scenario's conditions and the score (E10 increment 2)

ADR-0017 points 1, 8, 9 and 10 (E10 decisions 34 to 42; the design note `epics/E10-design.md`
§22 to §35; rules GAM-VIC, GAM-LOS, GAM-SCO). The build tasks E10 T10a1 to T10c implement it, each
with its view tests; the fold gate checks that every change is told.

- **The conditions are public, with their ids:** every viewer sees the settled victory and loss
  as the original's scenario information shows them (the goal's kind and flags, its artifact,
  creature and count, resource and amount, its town's `TownId`, its hero's type; the loss's town,
  hero type or days), each player holding the map file. **Never a monster's index or a tile:** a
  goal's monster is named by neither (an object is named by type and anchor, never by index), and
  goal 7's view takes no value.
- **The conditions come from the setup and the build alone:** no command sets or changes them; a
  town condition naming no town and a `TownId` out of range are refused (the import's error,
  `GameSetupError::Condition`).
- **A met goal or loss is untold until the check:** the latches (the victory and the loss met, by
  whom) are in no view; the check's verdict tells the end as the game's result (public, with its
  reason), as the original shows nothing before its check.
- **The score is the viewer's own:** a winning human's score is in its own view only.
- **The loss's hero is validated against the state:** `Manage::Dismiss` naming it is refused
  (typed, changing nothing), whatever the command says.
- *As built (E10 T10a1 to T10c; audited by T12):* the view is `GameObservation::conditions`
  (`ConditionsView`), made from the settled victory and loss alone, so no latch can reach it; a
  hero by its record's type (a drawn random hero's as drawn), goal 7 as `GoalView::Monster` with
  no field; the same for every viewer, in the snapshot on the wire (protocol v95), no event. The
  import refuses a town tile naming no town and a negative amount, the reader codes 11 and 12, the
  setup's check what the game lacks (`GameSetupError::Condition`). The end's reasons
  (`EndReason::Goal`, `Lost`, `TimeOut`) are public with the result. The score is
  `GameObservation::score`, the viewer's own; `GameOver` carries it per viewer, the session adding
  each viewer's own (protocol v100), never another's. The loss's hero's dismissal is refused
  `ManageError::Critical` (protocol v98).

### The starting bonus and the handicap (E10 increment 3)

ADR-0017 points 1, 8, 9 and 10 (E10 decisions 54 to 61; the design note `epics/E10-design.md`
§40 to §49; rules GAM-BON, GAM-HCP, GAM-DIF). Built by E10 T15a to T15c (`PlayerView::handicap`
and `bonus`; protocol v110: each player's handicap and drawn bonus) and audited by T17.

- **The choices are the host's:** each player's bonus and handicap come from the setup (the
  shell, the server's lobby, the env), never from a command; no command changes them. A seat's
  choice is validated by its type alone (an artifact for a player with no hero gives nothing).
- **The handicap and the drawn bonus are public:** every viewer sees each player's handicap and
  the kind of bonus it drew, as the original's scenario information shows them; the amounts and
  the artifact are not told (the player's own treasury and hero show them, as any gain). Since E24 M6
  T9 (protocol v167, MCL-Q265) **its owner alone** is told which artifact it was, on which hero and where
  (`GameObservation::bonus_artifact`), so that its client asks of the combination it completed; no other
  viewer, no spectator, and no computer's believed world of another player.
- **The computer's factors read the seat's mark:** a player counts as a computer by
  `PlayerSetup::human` as the setup or a hand-over left it, never by a payload's claim.

### The class rule, the Sign and the Sanctuary (E12 increment 1)

ADR-0015 point 4, ADR-0016 point 4, ADR-0017 point 2 (E12 decisions 22 to 26, 36 to 40, 43;
the design note `epics/E12-design.md` §1 to §14; rules ADV-OBJ-009 to -012, GAM-END-009). Built by
E12 T7 to T10, audited by T11 (2026-12-08).

- **A message read:** `MessageRead` for the Sign and the Sanctuary is told to the visitor's owner
  alone, as the Ocean Bottle's; the Sanctuary's fixed text is the client's, a Sign's (the map's)
  reaches the viewer with that event alone (the map's own texts above, protocol v126).
- **The Sanctuary's passage:** the refusal of a step toward another owner's hero on a Sanctuary's
  entrance, a flight's over or onto it too (E12 decision 43), and the reach that leaves that tile
  out, tell the mover nothing beyond what it sees on its explored tiles (no error of its own, E12
  decision 39: `Blocked`, as onto any blocked tile).
- **The class rule** (Untrusted files): an unknown class is refused at the import, by the host,
  before any player; scenery is data of the ruleset, never of the map.
- **The take-over is the host's alone** (E12 T9b, GAM-END-009): `SystemCommand::TakeOver { player }`
  makes a computer's colour human, the hand-over's reverse, a system command never a player's
  (`SystemOnly`); refused, changing nothing, after the end, for a defeated player, a player not in the game or a human one (`Human`);
  `PlayerTakenOver` is public, as the hand-over's. When a seat is taken over (a load with more
  names than its humans) is the host's policy; no payload's claim makes a colour human.

### The quests (E12 increment 2)

ADR-0015 point 4, ADR-0016 points 1, 4, 6, ADR-0017 points 6, 10, 11 (E12 decisions 12 to 14, 46
to 52; the design note `epics/E12-design.md` §18 to §32; rules ADV-QST-001 to -013). Designed in
E12 T12, accepted at ADV-Q73; built by T13b to T19 and audited by T20 (as built below).

- **A quest's facts:** its mission, deadline, a hut's reward and the shown text reach a player only
  with its own hero's visit and in its own quest log after that: the visit's `QuestShown` names the
  text shown and no fact, the question (`OfferKind::Quest`) its reward and price, the log
  (`GameObservation::quests`, sent as `GameQuests` after a command that changed it) the facts of
  the held quests its player visited, a hero target by its type (and by its id where the
  map gives it a look of its own, which every player knows) and a monster by its creature and
  anchor, with its text's variant and its seer's name (ADV-QST-014; E24 L9, protocol v171); since
  protocol v173 (E24 L9b) the progress text tells what of the list the hero does not bring, which
  only its own hero and treasury decide, and a refusal which of the engine's own rules it is (its own army or
  its own hero's room for a reward its log tells it already; MCL-Q567 (b)), the map's own text comes with the visit's event or the
  question alone, and the seer of a hut the player visited stays in its view's `known` once the quest is gone; a quest object's view shows its type alone. Another player's visits, the visited
  bits and the defeat records are in no view (a property over the views, E12 T17).
- **The question, the take and the reward** are the visitor's owner's: a resources mission's
  amounts are the question's price, checked by the game before the question opens and paid from
  the owner's treasury at its acceptance (E12 decision 52; unpaid, the visit's text and no
  question), its artifacts and creatures the visiting hero's (never its last creature, A-68); a
  quest is completed once, for everyone, and a guard's removal is told to those who see its
  tiles (a property over random visits and answers, E12 T20).
- **The import** (Untrusted files): the malformed forms (a list with a duplicate, a value past the
  original's signed reads, the Spell Scroll or a war machine in an artifacts mission, a content not
  the ruleset's, a player past the map's players, an amount of 0, an identifier two heroes or two
  monsters share) are refused by the host before any player (`ImportError::Quest`); an unknown
  identifier is kept as a quest nothing meets (E12 decision 47); a map of any number of huts loads, and
  a creatures mission's counts are read pair by pair (`ADV-QUIRK-79`, `-80`, `exploit-fix`).

### The information objects and the four spells (E12 increment 3)

ADR-0015 point 4, ADR-0016 points 3 to 6, ADR-0017 points 2, 8, 10 (E12 decisions 15 to 21, 59 to
77; the design note `epics/E12-design.md` §36 to §50; rules ADV-INF-001 to -012). Designed in E12
T21, accepted at ADV-Q75; built by T24a to T34c and audited by T35 (as built below).

- **The Eye's visit** tells its visitor's owner a message only (`MessageRead`, by type); every
  other viewer sees the step.
- **The Hut's visit** reveals a radius-10 disk around every Eye (both levels) to the visitor's
  team, as an observatory's; the count of tiles new to the team beyond the step's own scouting
  (`TilesRevealed`, 0 too) to the visitor's owner alone (the ally's view gains the disks'
  objects, as any reveal of the team's).
- **The Cover's visit** removes a radius-20 disk around it from every other team's explored
  tiles, then every player's owned things re-reveal for their teams; each team that lost tiles is
  told its own (`TilesHidden`, inside a move or a held visit's rest), and a viewer's lost hero,
  objects and garrisons leave its view (the grids compared after every command, a move's loss
  exactly the told one, E12 T27a). The other teams learn the Cover's place from their lost tiles,
  as in the original.
- **The day levels** of Visions and Disguise are the owner's alone (its own view,
  `DaySpellsChanged`); every other viewer sees only their effects.
- **The monster query** (`GameQuery::Monster`, `h3_game::monster_glance`) is validated against the
  trusted actor (a player; its own hero on the map; a wandering monster on the tile that it sees,
  explored or on the fringe; the tile in the hero's Visions reach): the count, the answer (which
  bounds the monster's aggression and tells its flee flag) and the price to that player alone;
  every failure the same `None`; no turn check (a look), nothing changes, nothing is recorded
  (A-70 as `ADV-QUIRK-82` says).
- **The tile query** (`GameQuery::Tile`, `h3_game::tile_glance`, ADV-INF-009; E24 L3, v171: the
  original's popup of a tile) answers a player for a tile it explored, or one an object it sees is
  visited from: whether the ground can be dug, the kinds of the guards its hint shows (a mine's,
  a bank's its team visited), each with the size word of its count, never a count, and the seer of a
  Seer's Hut its own hero visited (ADV-QST-014), also once the quest is done; every failure the
  same `None`; no turn check, nothing changes, nothing is recorded. Land it says cannot be dug for no
  visible cause holds an event, as the original's popup tells it (MCL-Q516).
- **The quick view** of another player's hero (`HeroQuickView`): level 0 (nothing) on a tile the
  viewer has not explored, the fringe's too; level 1 (the creatures packed, each count's size
  word) to every other viewer that sees the hero; level 2 (each count, the primary skills, the
  spell points, morale and luck) to its owner's team and to a viewer whose hero with Visions 2 or
  more holds its tile; never the details (experience, secondary skills, artifacts, spells). Told
  to that viewer alone (`HeroGlanced` and a `HeroStackGlanced` per stack) when it changes.
- **Disguise** replaces the shown types and, from Advanced, the counts (0) for every other team's
  viewer, and for allies under `ADV-QUIRK-83`, the team's army by slot then withheld; an ally whose
  open meeting holds the hero sees it true, as its exchange screen; the owner's views stay true;
  the facts are not disguised. The player's world (E31) takes a disguised view as shown and a
  count of 0 as unknown (its army guessed from the type, from the view alone): both E12 T33's
  calls, confirmed by the user at T35.
- **Visions' top level** (an Expert cast, or a Visions creature) gives a town's and a map
  garrison's top-level view within reach of its entrance; its gain and its loss are told by the
  views they flip (`TWN-STUB-13` closed).
- **View Earth and View Air** tell the caster's owner alone, at every cast, the world view of the
  tiles its team has not explored (the fringe's included): their kinds by mastery (piles, mines
  and abandoned mines; artifacts but Spell Scrolls, heroes, towns) with their owners, never which
  hero, faction or amount, an abandoned mine never its drawn resource (`ADV-QUIRK-87`). Expert View
  Earth also shows the ground (terrain, road, river) of every such tile and the flat typed objects
  with such a tile (E12 decision 73), with the host map's pictures of those tiles (decision 77). A
  hero on an object's entrance stands for the tile under `ADV-QUIRK-88` (`fix-optional`, on in
  `faithful`: the hero's symbol from Advanced View Air, never the object beneath, as the original
  reads the tile's class, D-99; `strict-fixed` shows both); an empty boat never lies on an
  entrance. The engine's event is a head (`WorldViewed`); the session builds the view after the
  command for that viewer alone (decision 76). Nothing is kept (no explored tile, the state's hash
  unchanged); `ADV-STUB-19` closed. Since E24 M6 T9 (protocol v166; ADV-INF-010, -011) the view also names the
  tiles its minimap colours, as the original's does: every tile a shown mine, abandoned mine or town is recorded on
  and a shown hero's, among those the team has not explored, each a tile and an owner (`WorldMark`) and nothing of what
  stands there, no object's mask or anchor; the kinds are the mastery's, as the symbols'.
- **The import** (Untrusted files) refuses a subclass past 0 of the three classes by the host,
  before any player (`ImportError::Subclass`).

### The original computer's own map rules (E12 increment 4)

ADR-0016 points 1, 3, 4 and 6, ADR-0017 points 1, 6, 11 and 13 (E12 decisions 27, 81 to 90; the
design note `epics/E12-design.md` §54 to §69; rules ADV-MOV-015, ADV-MOV-016, GAM-HER-007, GAM-MAN-004 and the
amended ones of §68). Designed in E12 T36a and T36b, accepted at ADV-Q76; as built by T38 to T41,
T44 and T46 (audited by E12 T45).

- **Every rule of this increment for a computer reads the server's own mark of the seat**
  (`Seat::human`, `GameState::human`), never a payload; a client's seat is human. A take-over
  ends them at once, a hand-over starts them.
- **A computer's move into the fog** (`ADV-QUIRK-89`; T38) is checked against the true tile: its
  acceptance or refusal tells the seat's player what the tile holds. Neither the listing nor the
  reachable tiles offer such a move, so only a policy that reads the whole state asks for one. The
  rule of the explored tiles is asked first, and where both refuse, its reason is the one given.
- **The computer's Dimension Door, price and loose side** (`ADV-QUIRK-92`; T38, T41) show nothing
  new: the Door is listed for such a seat as it is taken, the Black Market's price stands in the
  window its visitor's owner alone sees, and a formation shows in its battle alone, as any.
- **A computer's flight over the water an object is entered from, or off the shore a monster's**
  (`ADV-QUIRK-92`; T47) is offered by no listing and no reachable tile. Over an explored tile it
  tells nothing: the object shows there. Over a hidden one, only within such a flight, its
  acceptance tells what lies there, as a move into the fog does.
- **`FlyTo`** (T39, ADV-Q78) is `Walk`, its steps and its `Stop` run at once: it tells and refuses
  what they do. Its own two refusals read the player's hero and the command alone, and a walk that
  an event or a hidden tile ends before the stop ends as it does, never refused for it; it names no
  object.
- **A hero's patrol** (T40) is its owner's alone, as its marks: in the observation, and in the
  events for a hero that joins it (`HiredPart::Patrol`). A patrol outlives a defeat
  (`ADV-QUIRK-93`), so a player who hires a beaten computer's hero, or frees a prisoner, learns the
  tile that hero started on, perhaps one it has not explored: the map's data of its own hero, never
  what stands there now, and allowed.
- **A computer's exchange with an ally's hero** (`ADV-QUIRK-90`; T41) names the two heroes of the
  open meeting, by the trusted actor; the ally's owner is told each change of its hero as its own,
  never the meeting.
- **No index in a view** (E12 decision 88; T44): an open exchange names its garrison by type and
  anchor, its commands and events by the exchange itself (`ArmyRef::MapGarrison`, the garrison of
  the actor's open exchange). The object index, which would count the objects before it, stays in
  the game's decision; a command that names the garrison without an open exchange is refused, the
  state untouched.
- **A specialist's upgrade away from a town** (`Manage::Upgrade`, GAM-MAN-004; E12 decision 92;
  T46) names the hero, a slot and the creature it becomes; the hero is checked to be the trusted
  actor's and held by the open decision, the target against the hero's specialty, and the price is
  the core's. An ally's hero is never upgraded, whoever plays the seat. The payment and the slot are
  told to the actor alone, a garrison hero's town's changed view to each viewer at its level; the
  listing answers for the actor's own heroes, so no refusal and no list tells of another's army.

### A cast's targets (E24 M6 T5f2)

GAM-SPL-001, ADV-SPL-008, `ADV-QUIRK-51`, `ADV-QUIRK-86` (the map client's sub-lane 1, MCL-Q220;
design note `epics/E24-design-m6.md` §6.30).

- **A cast's targets are asked** (`GameQuery::CastTargets { hero, spell }`, protocol v145):
  answered only for the asking player's own hero on the map in its turn with no decision open
  (`h3_game::legal_cast_targets`, the targets `apply` takes, and `h3_game::cast_target_refusal`,
  the cast's first refusal but its target's own); every other question an empty list and no
  refusal. Dimension Door's targets under `faithful` read the window's hidden tiles' truth
  (`ADV-QUIRK-51`: the original's cursor does, A-53), as the env's masks already do; under
  `strict-fixed` every hidden tile of the window is a target. A query changes nothing and draws
  nothing.
- **The caster's own tile** takes Dimension Door under `faithful` (`ADV-QUIRK-86`): a landing in
  place, charged as any; refused under `strict-fixed`. No exploit: the cast spends the points, a
  spell's cost and a cast of the day, and moves nothing.

## Denial of service and resource limits

- Bounded command size and count per turn; bounded work per command (path search limits, list lengths).
- Deterministic termination: loops in rules must have ruleset-defined bounds.
- Memory bounds for map/archive parsing; reject dimensions or counts above configured limits.
- Arithmetic: checked/saturating operations wherever overflow is possible; no panics on external input (enforced via the lint policy in `05-testing.md`).
- Rate limiting, connection handling and authentication are the server's job ("Hosted games" below); the core supplies bounded, panic-free primitives.

## Hosted games (the server, E16, ADR-0018)

The server (`h3-server`, the I/O shell around `h3-protocol`'s sans-I/O session core) is the first surface where untrusted clients send commands. It adds no rules; it guarantees:

- **Identity is the connection's seat** (ADR-0018 point 6). A connection becomes a seat's actor by taking it: the first time without a token (the server hands the seat's token out in `Joined`), afterwards only with that token, 128 bits of OS randomness compared in a time independent of where it differs. Commands name no side or player (a command with such a field does not decode); the session applies them with the seat's side. A connection without a seat is no actor (`NotSeated`). Since E16 M3 T3 a seat a logged-in connection takes belongs to its account: any connection logged in as it re-takes the seat, no token and no other account takes it, and its `Joined` carries no token (the journal's copy of the seat's token takes nothing); a seat an anonymous connection takes keeps its token.
- **Accounts** (E16 M3, ADR-0019 point 1; `E16-design.md` §10): a login name and a password derive an Ed25519 key on the client (Argon2id, salted by the login name); the server stores the login name, the public key and the display name in its player log, never a password or a hash of one. A login signs the server's id (the address its clients dial, `public_url`) and a challenge drawn per connection from the OS, so it can be neither replayed nor relayed to another server; signatures are checked strictly (no small-order key, no malleable signature), and a refusal does not say whether the name, the key or the signature failed. A re-key needs both keys' signatures and closes the account's other connections logged in with another key (`Rekeyed`); a rename or a preference from a connection whose key the account re-keyed from meanwhile is refused (checked under the player log's lock); a forgotten password is rebound by the operator while the server is stopped (`h3-server rebind`, the data directory's lock). Failed logins (10 a minute) and requests that may write the player log (20 an hour: registrations, re-keys, renames, preferences) count per address, beyond its connections' lifetimes; beyond them a request closes its connection (`RateLimited`). Each change is synced to the log before its answer, and a refused one's line is cut off again. Other clients see display names only (unique ignoring case); a login name and a key are shown to their owner. Without a login a connection plays anonymously where `[server] anonymous` allows (the default).
- **A rejected command changes nothing**: neither the battle nor the journal, and the other seat hears nothing; while the battle runs, the seat not to act gets `NotYourTurn`. Property-tested over the wire in `h3-protocol`.
- **Everything outbound is projected per viewer by construction** (point 7): the mapping's observation and events take the viewer and call the engine's `observe` and `project`; the unprojected conversion is private to it. Every accepted command gives every viewer an `Events` message, even an empty one, so the shape of a viewer's stream does not depend on what it may not see. A spectator (E16 M2 T4) gets the battle's spectator viewer: what is public to both sides, neither hero's private part, never a token, a turn or the replay. Property-tested: a hidden cast leaves the other viewer's and the spectators' bytes equal for any two seeds. A whole game's spectator (E16 M5 2c, SRV-Q35, SRV-Q36; ADR-0018 point 7, hosted since T22b) sees every player's view, as each player's seat is sent it (never a token), only in a game its creator opened to spectators before the start (closed by default; the lobby shows it, so taking a seat agrees to it), never in a ranked game, live; what a player is sent does not depend on whether anyone watches. It shows whoever watches every player's map, kingdom, decisions and battles, a player of the game watching from a second connection too: the creator's setting and the players' agreement are the only protection (no delay). The host's change before the start is told to every other player (`GameSpectators`) and each seat's `GameJoined` names the setting (E16 M5 T24, SRV-Q38), so a seat that does not agree leaves before the start; a watch needs a login where play does. Hosted, a watch binds to the game as a seat's join does and counts against the connection bounds, at most `spectators_per_game` (8) a game; a spectator takes no seat while it watches, any query or command of its is `NotSeated`, and it gets every player's stream, so up to eight players' messages, under the same outbound queue that drops a slow client; a paused game takes no spectator (only a seat's token or account resumes it), and the host's pause, a void, an abandoned game and the server's stop end a watch as they end the seats' play.
- **Secrets stay on the server** (point 8). The tools derive the visible random obstacles and the hidden battle RNG from one seed (different streams), so a seed a client could guess from the layout would predict every roll. The server therefore draws the battle's seed as 64 bits of OS randomness, independent of anything a client sees, and the obstacles from a separate seed that is used once and forgotten; the obstacles enter the setup as pieces, so no journal or replay holds an obstacle seed. Seeds, RNG state, state hashes and tokens never reach a client or a log line (a token reaches only the client that takes its seat, in `Joined`). The replay (seed, setup, every command) reaches no one before the battle ends (`NotOver`; a whole game's before the game ends, E16 M7 T2); until then a viewer may fetch its *record*, the log of what it was sent. Afterwards it is public (E16 M2 T5d, SRV-Q15): a verified game's replay joins the server's archive, which any client lists and downloads from without a game, by an id the archive names (a client never names a file); a game its host closed to spectators, or one of whose seated accounts opted out of the listing (E16 M3 T3, ADR-0019 point 2), is archived unlisted; the archive keeps at most `replays_kept` (10 000) replays in each part, the oldest deleted.
- **Bounds, all configured** (point 9; `[limits]` in the configuration, defaults in parentheses): the frame size (4 096 bytes, checked before parsing; a frame far over it is dropped unread), messages per second per connection (20) and across one address's connections (40; E16 M2 T5b), WebSocket pings included, then `RateLimited`, connections in total (64) and per address (8, refused before the handshake), the idle timeout (no message from the client for 300 s; it also bounds a stalled write and the handshake), the server's own pings (every 15 s; a connection it heard nothing from, not even a pong, for 30 s closes, `IdleTimeout`; E16 SRV-Q20: a connection that died silently frees its seat within seconds), the hello (10 s after the handshake) and the time in no game (60 s after the hello or after leaving a game it was in; E16 M2 T5b; a refused join does not restart it, T5e; one that keeps asking for the games, `ListGames`, stays longer, to `lobby_listing_ms`, an hour, holding one of its address's places meanwhile, as one that dials again would: E24 M8 T9), so a connection that never joins does not keep its counted place, the outbound queue per connection (256 frames and 2 MiB, E16 M2 T5c: a client too slow to read is dropped, `TooSlow`, never buffered for; a frame larger than the bytes' bound alone is queued only into an empty queue, E16 M7 T5: a long whole game's replay, which a seat asks for alone, so a slow reader holds at most that one frame), a viewer's record (its latest messages within 512 KiB, E16 M2 T5c; `FetchRecord` sends that window), the games that are not over, in total (16) and created from one address (2; each game is a thread; E16 M2 T1); a running game none of whose seats is held for 30 minutes pauses, and a paused one nobody resumes within 72 hours is void (E16 M2 T5a); a waiting game none of whose seats is held leaves at once, also with spectators watching (E16 M3 T4a); a game that reaches 10 000 commands without an end is void (E16 M3 T4a: `CommandLimit`, no replay), which bounds its journal, its memory and its replay, the archived one included, and the configuration refuses a limit whose replay would not fit the outbound queue. The limits per address count an IPv6 address by its /64 prefix, and a connection from a configured reverse proxy (`trusted_proxies`) as the client the last entry of its `X-Forwarded-For` names; a forwarded header from any other peer is ignored (E16 M3 T4b). Whoever connects from a trusted address chooses the address it counts as, so a network in `trusted_proxies` (E22 M3: a proxy in a container gets its address from its network) must lie wholly in a private range, else the configuration is refused; a public proxy is listed by its address. A client creates games only from the server's offers, never from a setup of its own. One command in flight per seat holds by construction: the game's thread handles one message at a time. A malformed, binary, oversized or out-of-place message closes the connection with its reason; decoding never panics (property-tested on arbitrary bytes and on mutated valid messages, E16 M2 T5d; a coverage-guided fuzzer later, `05-testing.md`).
- **One ruleset, the server's** (point 10): clients run no rules in a hosted game, and the server trusts no client-computed value; the manifest at join names the content. Since E16 M7 T4 (ADR-0031 point 6, protocol v106) that is the packs in the load order the offer's ranking chose, the profile, the game options off their defaults (`options`, as the replay header records them) and each part's hash, and the lobby's offers name the same before anyone joins: a client's content check compiles that setup (the load order as the ranking, the options) and previews only when its hashes equal the manifest's. The offers' setups are the operator's configuration, compiled at the start (a setup that does not compile stops it); a client chooses none.
- **The journal and the data directory** (point 12; E16 M2 T2): every accepted command, every seat taken and the start are written to the game's journal and synced before anything that depends on them is sent, so a restart re-runs the game to exactly what its players were told; a journal whose engine or content identity is not the server's, or that does not re-run to its recorded hashes, restores nothing (it is moved aside, void). A start that fails, at a taken address or at a fault it finds, has restored and voided nothing and added nothing to the logs (E22 M2). The engine's identity is its version's `0.x`, from 1.0 on its major number, compared wherever a journal is read as a game (the start, a paused battle's resume, a save's load, a result's verification; E22 M1 T2): the state hashes alone would notice another build's rules late, or not at all. The operator sees what a start would void before it (`h3-server check`, which changes nothing and names no seed, token or key). The journal holds the battle's seed and the seats' tokens (the operator's copy, for a player who lost its `Joined`): the data directory is as trusted as the server's memory and must be readable by the server's user only (on Unix the server creates its directories owner-only and the journals owner-read-write). Errors about a journal name its line, never its text. Since E16 M6 it also holds the server's key (below): whoever reads it can speak as the server, not as a player. A copy or a backup of the directory holds all of these secrets. A stop loses no game: SIGTERM ends every game's thread with its journal kept and tells every connection `Goodbye { Shutdown }` within a few seconds (E22 M1 T2), so a service manager's or a container's stop never has to kill the server; killed, it loses nothing it had acknowledged.
- **Integrity** (point 12; E16 M2 T3): a finished game's journal is read back from disk and re-run in a fresh battle before its replay is published; every checkpoint, the live game's final state hash and result must match, and the ruleset in memory must still hash to its content hash. A whole game that ended (E16 M7 T2) is verified so before its end is told: its journal re-run as `h3 adventure verify` re-runs a replay, every checkpoint and the live game's final day and state hash matching, the ruleset's parts (core, battle, adventure, towns) still hashing to their content hashes; its archived replay carries its players' choices, so anyone verifies it against the map alone. A game that does not verify is void: its replay is withheld (`Unverified`), the journal and the replay as played, with the diagnosis, are kept in `<data>/void/`, and the log line names the step, never a hash. An optional shadow instance applies every command to a second battle and, if the two differ, rebuilds both from the journal before anything is sent.
- **Backup and restore** (E22 M2; `h3-server`'s `backup`, its `README.md`): a backup is as secret as the server. It holds the server's key, the seeds and the seats' tokens of the open games and of those kept for saves, the players' login names and public keys; whoever reads it can speak as the server until every player changed the pin by hand, take an anonymous player's seat, and predict the open games' rolls. On Unix its files are owner-read-write and the directories it makes owner-only whatever the source's are, a restore's too (an empty directory the operator made keeps its rights); on Windows both have the rights of the folder they are put in, which the operator chooses. The two commands run beside the server with no more rights than the user who starts them (the README: the server's own user, never root, whom a link planted in the data directory could be meant for), take nothing from the network and touch neither the running server nor its lock. **No link found is followed** below the data directory, in a backup or into one: a source that is no regular file of its own is an error (on Unix the opened file is compared with the one looked at, so that a link put in its place meanwhile does not pass), every file and directory made is new, never one that is there; the data directory itself and the files the configuration names are the operator's word. That is no wall against who writes in the directory at that very moment: a directory on the way exchanged for a link between the look at it and the opening of a file in it is followed (`std` opens nothing relative to an open directory), so what bounds a run is its user's rights alone. **A restore trusts no manifest**: a path is taken only if it is one the server keeps its own files under (no `..`, no drive, no other directory), each file only if its length and SHA-256 are the manifest's, all checked before the first is written; the hashes find damage, not a forger, who could write the manifest too. It fills an empty data directory only, under the data directory's lock, and until it is done the key file holds no key, so no start serves from half a copy. Two servers on one key are one identity to every client: the operator must never start the one a restored backup is of again (said by the command and the README; no server can notice it). It never fills a data directory inside the backup it reads. Errors and messages name files and line numbers, never a file's text; the few words they do take from one (the build a manifest names, a stray file's name, an offer a journal names) are cut and escaped (`crate::shown`), so that no file commands the operator's terminal or forges a line.
- **Pause** (E16 M2 T3; a battle's alone since protocol v168: a whole game stops, below): only the host (the seat taken first) pauses a running unranked battle (the other seat may ask it once until the game moves on, E16 M4 T6; a ranked game's pause below); a paused game is its journal, and only a seat's token, or for an account's seat its account (E16 M3 T3), resumes it: the server checks either before it re-runs the journal, so a stranger cannot make it restore a paused game.
- **Ladders and ranked games** (E16 M4, ADR-0019 points 4–9; `E16-design.md` §11): only a logged-in account queues, in one ladder's queue at a time, and never while its ranked game on that ladder is unfinished (running or paused); a client names the ladder and whether it accepts a bot, nothing else: the server pairs players by the ratings it holds, draws the scenario from the ladder's pool and the sides with OS randomness, and binds both seats to the accounts (journaled) before any join reaches the game, so no other connection takes them. A ranked game has no host: a pause needs both seats (one proposes within the ladder's count and length, the other agrees, E16 M4 T6). An absent seat is timed by the server's clock only (a grace per absence, a total per game; the server's own downtime never counts, and its pings notice a dead connection); beyond either the player forfeits, and both away make the game void and unrated. Results are rated by the server alone, after the game's journal re-ran from disk (a game that does not verify is void, unrated, its players told), written once to the ladder's results log (synced, read back at start, never recomputed; a game's id is never handed out twice), and the clients see ratings as whole numbers. The server's bots play from accounts without a key (no login, re-key or rebind reaches them) and are flagged wherever a player meets them (the ladder list, the lobby, `MatchFound`, the leaderboard); a player may queue for people only. Leaderboards show display names, never login names or keys. The queues hold one entry per queued account, in memory; a seat asks for a pause once until the game moves on.
- **Server identity and discovery** (E16 M6, ADR-0021; `E16-design.md` §12): the server's Ed25519 key (`<data>/server.key`, written owner-read-write at the first start, never replaced; a key file that does not read stops the start) is its identity across addresses. Its welcome signs the client's nonce, the server's id on that connection (the address the client dialed when it is one of the server's own, its `public_url` otherwise; a client refuses an id that is not the address it dialed) and the connection's challenge, so a client that pins the key per address knows that the key's holder answered there; it does not prove that nobody sits between (TLS does). Every signed text starts with its purpose and version (`h3-welcome-v1`, `h3-card-v1`, `h3-list-v1`, and the logins' `h3-login-v1`), so no signature serves two purposes, and every signature is checked strictly, as a login's is. The card (`Describe`, after the hello, no login needed) is the server's own signed word about itself, relayed verbatim as signed; a reader accepts it within its bounds (8 KiB of text, at most 8 addresses, 64 peers, 16 rulesets, 16 ladders), from its issue time (at most 10 minutes ahead of the reader's clock) to its expiry (a day by default). Its counts are public to anyone who asks unless `[discovery] counts = false`. The server dials only the addresses its configuration names (its `[[peer]]`s and the servers its lists name), never one it read in a card: one fetch at a time, each within `timeout_ms`, its frames and their total bounded; it takes a card only from the key configured for the address, whose welcome names that address. A card a peer relays is kept only if it verifies and each link of its vouching chain (`via`) holds from the peer's own card, within `depth` hops and at most `cards` of each peer's cards; what the server relays is checked again against what it serves, so a client can check every chain from the cards it receives (`card::chain`), and a card is relayed only until the first card of its chain expires. A list of servers is signed by its own key and read from `<data>/lists/` (32 KiB, 128 servers, at most 16 lists; a forged, malformed or expired list, or a second of one key, is skipped and logged); its servers are fetched as peers are, their own cards only, relayed marked with the list's key, and `Lists` gives the lists, so a client checks that one names each such card. A peer's list stays the peer's: what it relays for a list is not relayed on. Vouching says who vouches, not whether a server is good: the client shows the chain and contacts a server only on the player's choice (the client lane's).
- **The whole game** (E16 M5 part 1, SRV-Q25 to SRV-Q27; `h3-protocol`'s `session::game` and `map::game`, `E16-design.md` §14): one game hosted in-process, over the network since part 2's first increment (the next point). The host names the player of each command, which the wire's commands never name; the system actor's commands come from the host alone. A command is mapped before the engine sees it (a building beyond any record, 64 or more, is refused there); a rejection changes neither the game nor the journal and is told to its player alone, to nobody when it is the system actor's or a player's outside the game. Everything a player gets is projected for it by construction (`map::game::observe`, `events` and `reveal` take the viewer and call the engine's `observe`, `project` and `reveal`): its snapshot at the start and after a restore; after every accepted command its echo, a `GameEvents` for every player (also empty), its battle's last `Snapshot` as its own side saw it, a `GameReveal` when its own explored tiles grew (the engine's answer against the grid it was last told: nothing of another player's sight), a `GameDecision` when its own open decision as the engine projects it for it (`map::game::decision`: what its snapshot holds) is not what it was last told (E24 M8 T3a, protocol v123), a `GameFacts` with each of its own heroes whose facts as the engine projects them for it (`map::game::facts`: its snapshot's `HeroInfo::facts`, an own hero's alone) are not what it was last told (E24 M8 T3c, protocol v127), a `GameArmies` with each of its own heroes whose army is not what it was when it was last told (E24 M8 T3d, protocol v129: `map::game::armies_changed`, the heroes its snapshot shows as its own), a `GameDetails` with each of those heroes whose details are not what they were when it was last told (E24 M8 T3e1, protocol v130: `map::game::details_changed`, its snapshot's `HeroInfo::details` of its own heroes), a battle's `Snapshot` when one opens for it, its turn. **The map's own texts** (E24 M8 T3b, protocol v126; MCL-Q62 (a)) reach a player only with the event or the question that shows them, never before (the session's `session::game::texts`, from the host's `MapPictures::texts`): Pandora's Box's and a guarded object's with its question, a sign's or a bottle's with `MessageRead`, an event's with `EventFired`, a quest's proposal and progress with `QuestShown` and its completion with its question (E24 L9b, v173), a timed event's and a town's event's with theirs; a guarded artifact's question without a text names its guards' first stack (creature and count word, as the original's GENRLTXT 421; MCL-Q84 (a)), no other guards' question names any. Each text at most 4 KiB, a message's texts at most 64 KiB in all (a host's map is untrusted input). A view names an object by its type and anchor, in tile order, never by its index, which counts the objects before it, seen or not (a creature month's monster would also tell how many were added elsewhere). The fold (`GameObservation::fold`, `reveal`), which clients and record readers share, applies only what a message carries. No message or record holds a seed, a stream or a state hash (`h3-server`'s `tests/record.rs` looks for the hashes in decimal and hex in every golden replay's records); the journal (the seed, each command with its actor, the checkpoints) is the host's. A player's record is what it was sent, cut only at its snapshots: past half the record's bound since its last, a player gets a fresh `GameSnapshot` after a command, so a reader always folds from one (E16 M5 T7a1). **Bounds** (T7a1, `tests/game_bounds.rs`): a reveal's tiles are packed as a snapshot's, so a reveal is at most the snapshot it brings its view to (unpacked, a whole XL map's was 60 times it); on the 144-tile fixtures a snapshot is at most 431 KB, any other frame 22 KB. **Mutation tests** (T7a2, `tests/game_mutation.rs`): a player's frames and a game event of every kind, mutated in their bytes or values, decode or not and fold onto the view without a panic; mutated commands of every kind played into the session by a player, the next actor, the system actor or a player outside the game never panic, a rejection leaves no trace, an accepted command restores to the same state.
- **The whole game over the network** (E16 M5 2a, SRV-Q29, T8 to T13; `session::game`'s seats, `h3-server`'s `whole`): the lobby offers the operator's maps (`[[map]]`), each pinned by its file's content hash (the server does not start with a file of another hash, and a journal whose map is not the offer's by content hash and import version is void), every player of the map a seat, the game starting when every seat is held (no computer player and no empty seat before E13; since 2b an absent player's turns run out on its turn timer; since E24 M8 T4b, protocol v132, the creator may name players the server's computer plays, `CreateMapGame`'s and `UploadMap`'s `computers`: other players of the map than its own, each once, else `BadComputers`, built as the computer's and no one's seat, a join of one refused `HandedOver`, the game starting when the humans' seats are held); whole games share the battles' id space and limits (the games in total and per address, the connections' bounds, the sweeps: a running game nobody is in stops, a waiting one with no seat held goes). A seat is taken as a battle's: by account, or in the anonymous mode by its token (128 bits of OS randomness, compared in a time independent of where it differs, handed only to the connection that takes the seat, in `GameJoined`); the wire's commands and queries never name a player, the session applies them as the seat's. A seat's accepted commands are numbered by its client, strictly increasing: one at or below the seat's last is a resend, answered with its first echo while the seat keeps it (its last 16) and never applied twice, an older one `Stale`; a rejected command takes no number and changes nothing. The host is the seat taken first; once its player is handed over or defeated the next human in the game by index (E24 M8 T8b). The journal (`<data>/whole/<game>.journal`, owner-only as a battle's: the seed, the seats' tokens, every command with its actor) is synced before anything that depends on it is sent, so a restart restores a running game to exactly what its players were told, its seats re-taken with their numbers kept (`h3-server`'s `tests/whole.rs`, T13: two clients play through a restart inside a battle, a resend after it applies nothing, each player gets one `GameEvents` per command, the journal re-runs in-process to the views a fresh join gets, no record holds an answer or a state hash). The game's seed is 64 bits of OS randomness, never sent (E24 M8 T4b, ADR-0018 point 8 as amended: an operator's `seeds` pins a `[[map]]`'s or `[[host_rules]]`' game and computer seeds for a test or kit server, none by default, the server warning at its start). **The unowned battle sides** (a wandering monster, a pile's guards; T10) are played by the server's computer as the system actor, which the offer names: by default the fair one (`h3_battle_ai::choose_fair`, its side's view only), the all-seeing one by the operator's choice; its stream is seeded from the OS at each hosting and never journaled, its commands are, and a choice the engine refuses is replaced by its side's first legal command. **Queries** (`GameQuery`, T11) are answered for the seat's player alone (a hero or a town not its own is answered none, as one that does not exist, a battle without its side no targets), unnumbered and unrecorded (a client asking often never fills its record); outside a running game a query is rejected as a command is. A hero's moves come as a path tree, at most 11 KB on the fixtures (1 263 moves of random play on the XL map; gated at 32 KB, `tests/game_bounds.rs`). The start's events (`GameStartEvents`, protocol v143, E09 T92a: everything the first group's day-1 turn start told but `TurnStarted`; told, not folded, the snapshot already shows them) go to each player as it may see them, right after its snapshot, never again at a restore or a re-take. Inside a battle too, a player past half its record's bound gets a fresh `GameSnapshot`, which holds its battle's view (T12), so its own rejections there stay within the bound; a viewer's open battle is known by its heroes and tile, so a battle queued behind another never gets the first's view.
- **The whole game's time and bounds** (E16 M5 2b, SRV-Q31 to SRV-Q33, T14 to T19; `session::game`'s `clock` and `bounds`, `h3-server`'s `whole`): **the system's commands** (`h3-game`'s `SystemCommand`, GAM-SYS-001 to GAM-SYS-003: a player's turn ended, its open decision answered by `default_answer`, a battle command for its side) are applied as the player's own and refused as its would be; only the host issues them (a seat's is `SystemOnly`), none is among any actor's legal commands, the level-up hold admits only its owner's default answer; each is journaled as the system actor's and told to every player as the player's command would be. **The clock** is the offer's (`[[map]]`: one of the original's turn durations or unlimited, the level-up's time, a battle's base and increment between two players' sides where the operator sets them: since E24 M8 none by default, under a limited turn too), shown in the lobby and fixed at the game's creation in its journal's first line: a restore takes the journal's, whatever the offer says now (the lobby lists each game with its own clock, T19). Time moves only by the host's monotonic clock (`GameSession::elapse` before everything else, the game's thread waking at the session's `deadline`), never by a client's word: no client message carries a time. At a timer's end the host takes the system's steps: a level-up's default answer, a timed-out side played by the computer for the rest of its battle (a chess clock at 0, or its player's turn), a timed-out player's turn ended. The time counted is journaled before anything that changes which timers run, at a timer's end and at the latest every 15 s, and a stop journals it up to the stop, so a restart keeps the time left and its downtime never counts (a crash gives back at most 15 s). A player is told only its own timers, the chess clocks of its own battle, and whether the game waits for another player's level-up (not whose: SRV-Q31; nor does the rejection of a command during the hold, `WaitingForLevelUp`, since T19). While a level-up holds the game every turn timer is stopped, the owner's too; in a battle between two players' sides (heroes, or a hero and a player's garrison) the attacker's turn timer is stopped and, where the offer limits such battles, the side to act's chess clock runs (Fischer's base and increment, SRV-Q32). **Without a limit (the default) a connected player who does not move in such a battle holds the other for as long as it likes, as in an unlimited turn;** a dropped one keeps only its grace, and a ranked server sets `battle_ms`. A disconnected player has the turn timer: under a limited duration its turns, and its battle sides where they are limited, run out as anyone's (an unlimited turn or battle, and a level-up without a limit, wait for it: below); since E16 M7 T3 the grace too (the next point). **A seat's commands are bounded** (`[limits]`, T18): `commands_per_turn` (1 000) map commands in a turn, beyond them `TurnLimit` (since E16 M7 T1, protocol v102, also the answers that keep a window open for another: a market's trades, an Altar's sacrifices, a Hill Fort's upgrades, a hire dialog's and a University's purchases; leaving the window, as every other answer, never); since E24 M8 T6c (protocol v148) a seat's Quick Combat settings in one day of the game too (sent out of its turn as well); `commands_per_battle` (4 000) in one battle, beyond them `BattleLimit` and the computer plays the side to the battle's end (whether the battle then ends is the computer's: below); both checked before the engine, counted from the accepted commands (a restore counts again; nothing journaled), the system's never counted, and a seat's `GameTurn` leaves out what a bound refuses and the battle commands of a side whose turn or chess clock ran out. Tests: `h3-protocol`'s `tests/game_clock.rs` and `tests/game_limits.rs`; `h3-server`'s `tests/clock.rs` with real time, end to end (T19): two clients play a golden replay's opening through a turn run out, a battle between their heroes under the chess clocks and two held level-ups, a restart inside the battle (the stopped clocks kept exactly) and another in the hold, the system's one command after exactly the turn's duration, the journal re-running to the golden replay's state.
- **A turn's time and its player's word** (E24 M8 T10, protocol v163; MCL-Q168 (b); `session::game`'s `clock`, `docs/epics/E24-design-m8.md` §8.56): a limited turn's timer starts when the seat says that its screen begins the turn (`TurnBegun`, by the turn's day), at its first accepted command of the turn, or 15 s after the turn's start, whichever comes first. The word carries no time and is taken for the seat's own player's running turn alone; another day's, a second one or one while nothing waits changes nothing. **A client that never sends it wins at most 15 s a turn, in which it does nothing.** The word is journaled, the wait's time counted as a timer's (a pause and the downtime never). Only the player itself (and the game's spectators, who see every view) is told that its timer waits. A battle turn's targets are asked in one message (`GameQuery::BattleTargets`): the asking seat's own side's, while it is to act, what single queries gave it before; one message of the connection's rate, its answer bounded by the castable spells times the battle's most targets of a spell.
- **A battle's, a level-up's and a meeting's time and its player's word** (E24 M8, 2026-12-29; `docs/epics/E24-design-m8.md` §8.68): as the turn's above, the clocks of a battle between two players (each side's, where the battle's time is limited), of a level-up and of the turn after such a battle start when the seat says that its screen has begun (`ScreenBegun`, naming the battle, the meeting or the level-up), at its first accepted command there, or after 15 s, whichever comes first; the timer of a player in turn stands in a meeting only while the ally holds the action and has no screen of it yet. **A client that never says its screens wins at most 15 s per battle and side, per level-up and per such battle again for the turn after it, and an allied team 15 s a turn in all its meetings together; in each of them it does nothing.** The words carry no time, name what they begin and are taken for the seat's own player alone; nobody is told that the side not to act has not begun.
- **The chat** (E24 M8 T5b2c4a, protocol v140; `docs/epics/E24-design-m8.md` §8.29): a seat's line (`Say`, to every other player or whispered to one) is untrusted text the server passes on, no game state. Its sender is the seat's player, never anything the message says; it is checked before anything is sent (1 to 126 characters, no control character, a `to` that is another player of the game; else `BadLine` to the sender alone, a connection without a seat `NotSeated`), and it goes as `Said` only to the connections holding the addressed seats at that moment: every other seat's, or the whispered player's alone. It reaches no spectator, is never journaled and enters no record or replay, so a whisper reaches nobody else, a later reader of the game included. The connection's message rate bounds it, and since v152 a rate of its own (`[limits] lines_per_second`, 3; `TooManyLines`), kept by the connection's task before the game has the line, in a game in setup too. Since E24 M8's second look a connection may say a burst of lines first (`[limits] lines_burst`, 10), then `lines_per_second` (3); a refused line takes nothing from the burst, and the client tells its sender.
- **An artifact on the cursor in a trade** (E24 M6 T9, protocol v166; GAM-TEM-005; `h3-protocol`'s `session::game::held`; `docs/epics/E24-design-m6.md` §6.61): the seat of a trade's acting player says which place of its own hero there it holds on the cursor (`TradeHeld`), and the trade's other player alone is told that hero without the artifact (`h3_game::trade_held`). No command: it moves nothing, takes no number, is in no state, hash, journal, record or replay, and no spectator or third player is told. **Checked against the state** as it is said and again each time it is told: the player and the hero are the seat's and the trade's, never the message's; without an open trade, while the other acts and for a place that holds nothing it is nothing held (nobody is told, the sender neither); a connection without a seat is answered `NotSeated`. **What the other learns** is only that the artifact is held: a trade shows it the hero whole. **It ends** with the seat's next command, the action passed, the trade's end, a hand-over and the loss of the seat's connection, so no hero is shown short of an artifact for good; the game never lacks it. **How often:** told only when it changes, compared once after each of the server's steps; the connection's message rate bounds it. Tests: `h3-protocol`'s `tests/game_trade.rs`.
- **Exposure**: the server binds loopback by default; on the internet it runs behind a TLS-terminating reverse proxy (E16 M3 T4b, the operator's setup in `crates/h3-server/README.md`), with `public_url` naming the address clients dial and the proxy among `trusted_proxies`. Logins are safe without TLS (a signed challenge is no secret); a session's integrity is not. Since E16 M6 the server also dials out, to the addresses above only: at `wss://` through its own TLS client (`rustls` with the pure-Rust graviola backend, certificates checked against the operating system's roots; ADR-0018 point 2 as amended, ADR-0021 point 4), at `ws://` on a LAN.
- **The leaving seat** (E16 M7 T3, SRV-Q39 (a); `session::game`'s `resign` and `hand_over_after`, `h3-server`'s `tests/whole_leave.rs`): a seat's `Resign` names no player: the host hands over the seat's own player alone, the system's `HandOver` (GAM-END-008, journaled as the system actor's, refused as the engine refuses it: a defeated player, an ended game; since E24 M8, 2026-12-29, not under another player's level-up, which stays its owner's to answer), answers it with that command and closes the connection (`Goodbye { HandedOver }`). A seat no connection holds for `whole_grace_ms` (300 000, *provisional*; 0: never) in one stretch is handed over by the host (its level-up holding the game too, E16 M7 T5), its stretch counted on the host's clock only while the game runs and another seat is held (a time with no seat held and the server's downtime never count, and no hand-over is done with nobody there; a crash gives back at most the time not journaled yet) and journaled, so a restart keeps it; a connection that takes the seat again before ends the stretch. A handed-over seat is no one's (`Refused { HandedOver }` to its token or account, told only to that claim since E16 M7 T5: a stranger's is refused as at any seat, so probing the seats tells no hand-over): its player gets no `GameTurn`, the server's computer player plays its turns and answers its decisions (E31 T5d1, AI-Q63: the original's, in the variant the offer's computer names since E31 T6f2, AI-Q90: by default the fair `h3_game::computer::choose_fair`, on its player's world, which reads only what the colour may know, the faithful `choose` where the offer's computer is all-seeing; each command validated as the colour's player's and journaled so, the system's default answer or turn's end only when it has none or the engine refuses it; its memory journaled, its stream the host's secret as the battle computer's), and the server's battle computer plays its battle sides (a battle started after the hand-over asks the leave question, BAT-Q65); the battle it defends as it is handed over ends at once as its side's retreat (E24 M8 T10, GAM-END-010, the original's: two commands of the system's, both journaled), one it attacks in is fought on; its record goes on as any player's. The last human handed over ends the game (GAM-END-005). A resigned player watches on only as any spectator, where the game takes them.
- **A seat away, a new host, an ended game kept** (E24 M8 T8b, protocol v157; MCL-Q150 (a); `h3-protocol`'s `session::game::presence` and `Lobby::may_stay`, `h3-server`'s `whole`; `docs/epics/E24-design-m8.md` §8.50, step b7): what a running game's seats are told of each other's connections. **What is told:** every held seat of the game hears that another human's seat lost its connection (`SeatAway`: the player and what is left of its grace, nothing without one) and that it is held again (`SeatBack`); a joiner hears those away then. Never why (a quit, a cut line and a crash are alike), never an address, an account or a connection; nothing of a player defeated or handed over, whose own events tell that; nothing before the start or after the end; no spectator is told. The messages are unnumbered, in no record, journal or replay, as the chat's. **How often:** the server compares once after each step, so a seat re-taken within one step is not told; a seat that drops and joins again and again is told each time, bounded by what bounds its joins alone (MCL-Q177). **The host's role** passes on once its player is handed over or defeated, to the next human in the game by index, held or not: derived from the commands, never asked for by a client, so a restart's re-run gives the same host; the held seats hear it (`GameHost`). **An ended game** stays up to `ended_game_ms` (10 min from its end; 0: not at all), though every connection left it, for a seat whose player's own end came while no connection held it, until that seat's next join, answered as any (its token or its account); one that saw its end keeps nothing. A game that is over counts for no creation, so the games kept so have a bound of their own: at most `games` of them, `games_per_address` of one address, the oldest; a restart keeps none and a drain waits for none. Tests: `h3-protocol`'s `tests/game_presence.rs` and `tests/lobby.rs`, `h3-server`'s `tests/whole_leave.rs`.
- **Auto Combat and the hidden battle** (E24 M8 T6c, protocol v148; `session::game`'s `auto`, `h3-server`'s `ComputerBot::human`): a seat's `GameAuto` names no side and no player: the server's computer decides the seat's own side, to act, as the original's computer as of a human's side (all-seeing, from the game's secret stream, never journaled), and plays it as the seat's numbered command, validated as any (the bounds, the engine); its question (`GameAsked`) is the session's to keep, answered only by that seat's `GameAutoAnswer` (another seat's, or none open: `NoQuestion`), never by a payload's question or price; a refused choice is replaced by Defend or another legal command, never by a retreat or a surrender the human did not answer for. A hidden battle's human sides (Quick Combat) are played by the server as their players' commands (journaled, re-run by a restore without the computer), its question holding the battle until the seat answers or its time runs out (answered as its Cancel); a human side whose time ran out is played without the question. Tests: `h3-protocol`'s `tests/game_auto.rs`, `h3-server`'s `tests/whole_auto.rs`.
- **A host's map** (E24 M8 T2, ADR-0018 points 8, 11 and 12 as amended; `h3-server`'s `upload`, `whole::host` and `whole::end`; `E24-design-m8.md` §8.6 to §8.10): a whole game's map may come from its host, as untrusted input. **The upload** (protocol v118: `UploadMap`, then `MapPiece`s): a login where play needs one, under rules the configuration names for hosts' maps (`[[host_rules]]`, listed in the lobby; none, and every upload is refused), one upload open per connection, at most `host_map_uploads` (4) at once in total and `host_map_uploads_per_address` (1); the file within `host_map_file_bytes` (1 MiB; at most `h3_map::Limits`' 4 MiB) and inflated within `host_map_bytes` (4 MiB; at most `h3_map::Limits`' 16 MiB); its pieces in order, each within the frame bound and its base64 decoded strictly, outside the message rates but paced by `host_map_upload_rate` (1 MiB a second, each piece counted as a whole `max_frame` whatever it holds: the connection's next message is read only once its pieces are within it), the whole within `host_map_upload_ms` (60 s), each piece within `host_map_piece_ms` (10 s) of the last; an upload that ends without a game leaves the lobby's deadline as it was. Any refusal (a bound, the parse, the import, the rules' check, a setup the map cannot start) refuses it whole, with no game and nothing stored or journaled, and tells the kind, not the reason. A map of more heroes (prisoners included) than the rules have hero types, or of more than 256 towns, is refused before its import, whose cost grows with their product; the game that must start is the one its players then get, its seeds drawn before. An accepted map is stored under its SHA-256 (the content hash is FNV-1a, which a client can collide) and its journal names it so; a restore checks the game's first state hash before the re-run; a game whose stored map is missing or differs is void; the file goes with the last journal that names it, never while a journal does not read (a void game's keeps it for the operator). A game from a host's map is never ranked. **While its game runs** no client gets the file, which shows the whole map: each viewer is told the map's pictures as it discovers them (point 8). **After the end** (protocol v121) a custom map is served to whoever may fetch the replay: a seat of the ended game (`FetchMap`; `NotOver` before the end, `Unverified` with the replay withheld) and anyone by a listed replay's id (`FetchArchivedMap`; an unlisted or unknown id `NoSuchReplay`), whole in one `MapFile` frame, so the configuration refuses a `host_map_file_bytes` whose frame would not fit `outbound_bytes`; the archive keeps the file beside the replay and drops it with it, or past `replay_maps_bytes` (1 GiB, the listed and the closed each: the oldest first, their replays stay). **A shipped map is never served** (`NoMapFile`): the server knows the shipped maps by a committed table of their names and content hashes (`crates/h3-server/shipped-maps.toml`, the base game's 161 copies) and checks a file's hash against it before serving it (a host's upload of a shipped map, a file found beside a replay); the replay names the map by its hash and a client resolves it from its own installation. Nor is an offer's map served, nor a file past the current bound (one stored under a larger bound before a restart).
- **The setup phase** (E24 M8 T7b1, T7b2 and T9, protocol v150 to v152; `h3-protocol`'s `setup`, `h3-server`'s `setup`; `E24-design-m8.md` §8.42 to §8.44 and §8.51; MCL-Q113 (a), Q114 (a)): a game opened in setup by its host (`OpenSetup`) under the server's rules for hosts' maps, joined by its id into one of eight slots (`JoinSetup`), its state (the slots, each with its own record, the computers' records by colour, the difficulty and duration, the selection, the list's look) told whole to every slot at each change, and to its sender alone when an accepted request changes nothing; no game state, never journaled, never ranked, no spectators. **Identity:** every request is judged by the sender's slot, never by a payload field naming it: a colour's town, hero and bonus only by the slot that holds the colour (the host's for a colour no slot holds), a handicap, the slots' colours (all eight in one request, judged whole), the list, its look, the selection, the difficulty, the duration and the panel only by the host (at a selection and a join the server gives the colours itself); the host's role passes to the lowest held slot when it leaves. **Checks:** each choice against the selected map's summary (a faction of the seat's mask, a hero of the colour's offer for a fixed town, a colour a human may play and no other slot holds); a refusal changes nothing and tells nobody else. **What a small request draws:** the host's list and the selected map's heroes are told once, when the host sends them and to a joiner, never with a state; a state is under 3 KB with every slot held and its name at its bound, eight at most a request. **The host's word:** the list's summaries and the selected map's hero offers are the host's client's until Begin, whose import of the uploaded file is checked against the summary the guests saw (`OtherMap`): a lie shows the guests a wrong list, never a game. **Begin** (`SetupBegin`): the host's slot alone, once a map is selected, its own slot holds a colour and two slots do, judged at the request, before the upload's own conditions, and again when the file is there; the file comes as any host's map's (its places, size, pace and time: the point above) and is untrusted alike; meanwhile the setup takes no joiner and no request but a line or a leaving, so what is begun is what every slot saw; a join that waited behind the judged file is refused by the game it became (`NoSuchGame`) and its connection unbound. The records are judged by the engine as the game starts; a refusal stores nothing and the setup goes on. Accepted, the game's secrets are drawn by the server and each slot with a colour is seated on the connection that held it, by the server's own binding (never a payload's player), its token told to it alone; a slot without a colour is closed (`NoColour`) with nothing of the game told. **Bounds:** the lobby's games in total and per address count setups; eight slots; a game's name 1 to 19 characters and a player's 1 to 20, without a control character; the list within `setup_list_entries` (512) entries, each summary's texts bounded (a name 60 bytes, a description 1 000), each offer 16 types; the list and the selected map's heroes come in pieces within the frame bound (`SetupMaps`' `from`, `SetupHeroes`: a piece only appends, an overwrite refused) and the message rates; a joiner's queue is not bounded against a full list (a hostile host's own joiners dropped as too slow, *provisional*); a setup without Begin ends after `setup_ms` (4 h), and when its last slot leaves. The chat in setup follows the game chat's rule (a line, to every other slot, no whisper). Tests: `h3-protocol`'s `setup` tests, `h3-server`'s `tests/setup.rs`, `tests/begin.rs` and `tests/setup_begin.rs` (among them `a_request_after_the_selection_sends_its_heroes_no_more`, `what_waits_behind_the_file_is_the_whole_games_to_answer`, `a_connections_lines_are_bounded`).
- **A whole game saved and loaded** (E24 M8, the second look, protocol v168; `h3-protocol`'s `wire::save`, `session::game`'s `saving` and `setup::load`, `h3-server`'s `saves`, `whole::saving` and `whole::loading`; `E24-design-m8.md` §8.63; MCL-Q198 (a), Q199 (a)): a save is a place in the game's own journal and stays on the server; no client ever gets, sends or names a state. **Making one:** a seat's `SaveGame` saves for that seat alone (never a payload's player), its name 1 to 60 characters without a control character, shown only, never a path; the seat alone hears of it (`GameSaved`), in no record and no spectator's view. That a *named* one was made, and by whom, every seat hears (`GameSavedBy`, v172, the user's wish; §8.70), nothing of its name, key or place, and nothing of an automatic one or a refused one: unnumbered and unrecorded as a chat line, a seat that is away owed at most one a player. It is the server's own word: no player's name may read "system" (`BadName`), and a client takes the system's mark out of what players typed. Each seat's automatic save is made at the start and at the end of each of its turns. **Its key** opens it: 128 bits of OS randomness, an automatic one's the seat's token; the server keeps the SHA-256 alone (no key in a mark, a log or `check`'s report), and answers a wrong key and a save that is not there alike (`NoSuchSave`; `DropSave` always `SaveDropped`). Whoever holds the key may load or drop the save, as whoever holds a token may take the seat; nothing else is checked. **What a save tells** (`SavedGame`, to its seat, and to the slots of a setup that has it selected): the map, the difficulty and duration, and by colour whether a human plays it, whether it lost, its player's name, and the town, hero and bonus it began with *as chosen*: a Random one stays Random, for a seat reads it in the middle of the game. Never the day, another's holdings, the seed or a hash. **Loading** (`OpenSetup`'s `load`, `SetupSelectSave`, `SetupLoad`): the setup phase's rules hold (the point above), its host's requests alone; the host's client writes the list, but the selected entry is the server's own summary, told to every slot, and nothing of the save may be changed but who plays which colour. The loaded game is made by re-running the old journal to the save, compared with the hash kept there, on the engine and rules it was played on (else `SaveUnreadable`, the reason in the log alone, the setup going on); it has a number, a journal and seats' tokens of its own, and the old game is not touched. A colour nobody took is handed over, a computer's taken over, by the system's commands (GAM-END-008, -009). **Accepted, as the original's (MCL-Q198 (a)):** nobody checks who held a colour before, so whoever loads his save with a second connection sees another's side as it was then, and goes on from an older state. Where that is an abuse (duels, ranked rules) the operator sets `saves = false`: `SavesOff` for a save and for a load, and no automatic ones. **The replay holds every secret of the game**, from which a save may go on: while a named save of a decided game is left, its replay and its map are held back from everybody (`SaveKept`; archived closed, listed nowhere), so one seat's save can withhold the replay from all until it is dropped or expires; a decided game's automatic saves go at its end, and a game its last human left makes no replay while a save of it is left. **A game nobody is in** counts no time and hands no colour over, so nobody loses his colour for want of anybody to wait for him. After `whole_empty_ms` (2 min), or at the start of a server that did not run for that long, it stops: each remaining human's automatic save moves to that moment (closing the window takes nothing back), and its journal is kept for them; only its own seats' tokens are told so (`GameStopped`), all others `NoSuchGame`; with `saves = false` it is over (GAM-END-005). **Bounds** (`[limits]`): `saves_per_seat` (20 named ones a game), `saves_per_address` (200, by the address its game was opened from), `saves` (2 000), `saves_bytes` (1 GiB of journals and maps kept for saves alone), `saved_game_ms` (180 days since made or last loaded); full, a named save is refused, and room for a stopped game is made of the same address's oldest automatic saves alone, never of another's or of a named one. The marks and journals are written and read by the games' and setups' own threads, a dropped one's removed by a blocking task: never under the registry's lock nor on a connection's task; a load re-runs a journal on its setup's thread, as a restart does, one at a time a setup, the setups bounded as games. Tests: `h3-protocol`'s `tests/game_saving.rs`, `tests/game_loaded.rs` and `tests/setup_load.rs`, `h3-server`'s `tests/saves.rs`, `tests/loads.rs` and `tests/whole_empty.rs`.
- **A game left out of the list** (E24 M8, the third look; `Registry::list`, `Lobby::loads`, `Saves::listed`; `E24-design-m8.md` §8.70): a running whole game nobody is in is not listed while a lobby in the load mode holds a save of it, or the game that came of it runs. The host's list is its word, so a save counts only by the game and the moment this server gave it (told to its own seat alone, and to the slots of a lobby that lists it), or once opened with its key: a made-up list hides nobody's game. The list is the same for everybody and gives no reason; the game itself is as it was, its seats' tokens good.
- **A hero's ways** (`GameQuery::Ways { hero }`, E24 M8, protocol v172; ADV-MOV-012; `E24-design-m8.md` §8.70): in one answer what `GameQuery::Route` answers for each tile, under its conditions (the seat's own hero, its turn running, no decision open), by the same search. Every step told lies on such a route, in an order made of the routes alone: no cost, no order of nearness, nothing of an unexplored tile that a route does not tell. **Its cost:** one search of the hero's level run to its end, as much as one route to a tile far off or out of reach: about 1 to 2 ms on the original's largest maps, up to about 60 ms on a 252 × 252 map with nothing in the way; its answer at most about 140 KB of `outbound_bytes`' 2 MiB. The session keeps a seat's answers until its next message, which every command makes, so asking again costs no search; what is left is bounded as commands are, by the messages a second, and stalls the asker's own game alone. Tests: `h3-adventure`'s `search/tests/ways.rs`, `h3-protocol`'s `tests/game_query.rs`.
- **Not covered yet**: a waiting game whose creator stays seated has no deadline of its own (the limit of games per address bounds it); a host with more than one /64 (a /48 holds 65 536) counts as many addresses; the player log's readers (every login) wait behind a change's sync, bounded by the changes' rate; a connected player may stall a ranked battle on its turn (no turn timer before the game's rules bring one, M5, SRV-Q19); a seat may forfeit within a ping period of a server-side drop that took the other seat's connection too (SRV-Q20); colluding accounts trading wins, or one person's many accounts, are not detected (the changes per address bound the registrations); a battle's hidden draws (pit and mine hexes, a random caster's drawn spell, Eagle Eye) come from the same generator as its public rolls, seeded from 64 bits, so a client that recovers the generator's state from the public rolls knows them (E04b's security review: a keyed stream for hosted games, `h3-kernel`, when the server needs it); timing and message-size side channels (bounded by projection and the stream's fixed shape; timing is out of scope for now). Discovery (E16 M6): a server key cannot be revoked (a leaked one speaks as the server until each player changes the pin by hand; a lost one is a new identity whose welcome every pin refuses), nor a list before its expiry (up to 366 days; the operators serving it remove its file); a card's claims beyond its signature and bounds (its counts, rulesets, ladders) are its server's word alone; a peer of another protocol version cannot be fetched (no version negotiation before 1.0); any client may ask, after its hello, for a page of up to 50 relayed cards or the lists per message, bounded by the message rates and by the client reading each answer before its next message is handled; the graviola backend is young and runs on x86_64 and aarch64 with their crypto extensions only (elsewhere every `wss://` fetch fails, logged). A whole game's timers (E16 M5 2b) run on the host's clock: a player's network latency and the server's own load count against the player's time (no lag compensation), a game under an unlimited turn duration (an offer without `turn_minutes`) waits on a connected player's turn as long as it takes (a disconnected one's seat is handed over after the grace since E16 M7 T3; with `whole_grace_ms = 0` it waits on it too, and only the sweep, once every seat is empty, ends the wait), and a level-up without a limit (`level_up_ms = 0`) holds the game under any duration (every turn timer stops while it holds), a disconnected owner's until its grace hands it over (E16 M7 T5; with `whole_grace_ms = 0` as long as it is away); a battle both of whose sides the system plays (a side timed out or past its bound against a monster, or both sides of a battle between players) has no end the host can force (the engine has no round limit, nor VCMI): once the system's commands in one battle reach `system_commands_per_battle` (10 000) the whole game is void (E16 M5 T20, SRV-Q35: `Goodbye { CommandLimit }`, its journal to `<data>/void/`), and `drive` takes at most 64 steps per call, so the game's thread handles its messages and writes its journal between them. Every player gets one `GameEvents` per command, also empty, so it learns how many commands the other players play and when (their content stays projected); a snapshot grows with the objects its player saw, bounded only by the map reader's limits (65 536 objects, names of 64 KiB: the operator's maps), and nothing checks an offered map's against the outbound queue (2 MiB) and a record (512 KiB): on the fixtures it is at most 431 KB; a record may still go beyond its bound by one command's messages; a whole game's command bounds are per turn and per battle, with no total (2a's reviewer's finding, SRV-Q30, bounded per turn in 2b): each turn and each battle counts afresh, so seats that keep ending their turns (two colluding players, or one person's two seats), or a turn of many battles, still grow the journal at the message rate; long journals (E16 M5 T23, `E16-design.md` §15, SRV-Q37): since T23b the session keeps no copy of a game of connections' commands and a restored game holds no more than a fresh one, but a restart still re-runs every whole journal, one after another, before the server listens (at the per-turn bound a two-seat game-year takes about a third of a second, so 16 such games about 5 s and 16 eight-seat ones about 21 s), each journal read whole into memory first (about 56 MiB for such a year), and a journal grows on disk with no total; a streaming restore, a lazy or parallel restart and state saves (§15's (d), (e) and (g)) are later work, and a total bound per game was ruled out (SRV-Q30: a legitimate long game must not be void). A whole game's spectators (E16 M5 T24, 2c's reviewer): the last seat's join may race the host's change of the setting (its `GameJoined` names the setting, and the game starts at that join); a spectator's queue is a connection's, so the watch's start (every player's snapshot at once, up to 431 KB each on the fixtures) or one `drive` of a many-seat game (64 steps, a `GameEvents` per player each) can exceed `outbound_bytes` or the 256 frames of `outbound_queue` and drop it as too slow, every time it watches that game.

## What is published (E22 M3)

A release is what strangers run, so its workflow (`.github/workflows/release.yml`) is a target:

- **A person approves each release**: the two jobs that write to GitHub run in the environment `release` with a required reviewer. GitHub creates an environment nobody set up without any protection, so the workflow refuses without a reviewer, before it builds and again in both jobs. The first leaves a draft and an image without a version; a person publishes the draft, which creates the tag; then the second gives the image its version, after comparing the published files with the run's own.
- **Least rights**: no job has a right it does not name; the jobs that build and try cannot write, the two that write build nothing. No secret is stored; the attestations are signed with a key GitHub issues to the run.
- **Nothing from outside unpinned**: actions by commit, images by digest, crates by `Cargo.lock`, the toolchain by its version; no cache shared with other runs; the inputs never become text of a command.
- **An origin that can be checked**: GitHub attests each file and the image to the commit and this workflow (`crates/h3-server/README.md`, "Verifying a download"). The check names the branch `master` (`--source-ref`): the workflow's name alone would accept the same file name on any branch. A published version is never replaced.
- **What the workflow cannot guard** is another workflow: whoever may push a branch here can push one that gives itself `contents: write` and `packages: write`, without the environment. GitHub's rules against pushed paths are for private repositories. So the repository's settings hold what they can (E22's user steps): immutable releases, a ruleset for `v*` tags, the environment open to `master` alone, the package's role for the repository no higher than Write. **What remains**: such a branch, or a stolen token that may write, can still change a draft, make a release under another tag and push images to the package, a version nobody pinned by digest among them; the check above refuses all of it, for whoever runs it. And `master` itself takes a pull request without an approval (0 required): a workflow merged there passes the check. The user wants their approval there (SRV-Q44): `.github/CODEOWNERS` names them for `.github/workflows/`, `packaging/` and itself, which binds once the ruleset asks for the code owner's review (E22's user steps), and binds the agents only when they no longer work through the owner's account.
- **The image** holds the program, its data and root certificates alone, without a shell; it runs as a user of its own, writes to its data volume only, and needs no capability and no writable file system (`packaging/image/compose.yaml`).

## Untrusted files

Maps, archives, and saves are attacker-controlled input. `h3-formats` parsers: no `unsafe`, strict bounds checking, length limits, graceful errors, to be fuzzed (`05-testing.md`: not set up yet). Anything that becomes domain state passes the same validation as if commands had built it (e.g., a map cannot start with negative resources or overlapping stacks beyond the limits).

## The player's client on their machine (E22 M4)

- **A link** (`hommage://…`, `hommage open "<link>"`) comes from any web page. The system hands it to
  the program as one argument: on Linux by the desktop entry's `%u`, without a shell; on Windows the
  registered command quotes it, but a quote in a link would end the quoting and split it, so `open`
  refuses any number of arguments but one and takes no option. A link is at most 2048 bytes of
  an address's characters (RFC 3986: no space, double quote, backslash or control character); a
  refused one is never echoed. What a later `open` does for a link must show the player the server first and act only on
  their word, and read `accounts.txt` and `pins.txt` in the player's folder alone, never in the
  working directory, which a browser chooses.
- **Another program's links** are not taken: registering asks the system who opens them and leaves
  one that is not this program; taking it back removes this program's values and names alone.
- **`accounts.txt`** logs in as the player: on Unix it is written owner-read-write, the player's
  folder is made for the owner alone. It is in no package, log or message. When that folder cannot be
  made nothing starts: a secret never falls into the working directory for want of it.
- **The original's installation** is read, never written: every write of the three programs passes one
  guard (`h3_battle_client::writes`), which refuses a path in an installation, symbolic links
  followed; clippy finds a write that goes around it. What it cannot know (a bind mount or a network
  share of a folder below one, folders that cannot be listed) is said at its head.

## Security regression policy

- Every known exploit class gets a quirks-ledger entry (`exploit-fix`) and a named regression test that attempts the exploit and asserts rejection.
- Property tests for ownership isolation and observation hygiene (see `05-testing.md`) run on every context.
- Adding a command requires writing its validation, rejection tests, and visibility scope in the same change. The DoD checklist enforces this.

## Out of scope for the core

Transport encryption, authentication protocols, account management, matchmaking, client integrity/anti-tamper on the client side. These belong to server and client layers; the core only guarantees that a correct server cannot be tricked via valid-looking commands and that it can avoid leaking hidden state.
