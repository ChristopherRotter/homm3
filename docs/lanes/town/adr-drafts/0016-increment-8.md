# ADR-0016 amendments for E09 increment 8 (draft)

- Status: Draft, written by T74 (2026-12-05); for `TWN-Q45`; applied by T76 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part J (§141 to §160); E09 decisions 276 to
  287 (`TWN-Q43`, `TWN-Q44`; T74's calls for `TWN-Q45`).
- Points touched: 1 (the Grail's place, the obelisks' numbering, the presence and the marks, a
  dug Hole), 3 (the arrival as the visitor, the dig, the day's maximum), 4 (Town Portal's
  binding, the Holes, the kind `Obelisk`, the Grail object, the diggable test), 5 (the arrival's
  reveal), 6 (the Grail's place in no view, the puzzle's projection, `ObeliskVisited`, `Dug`);
  the Consequences; the Alternatives.

## Point 1 (amended: a bullet after "**E09's increment 7**")

- **E09's increment 8** (travel and the Grail; E09 decisions 283, 287 calls 5, 6; TWN-GRL-001,
  TWN-OBL-001): **the Grail's place** (its tile and level, or none; `StaticMap::grail`) is
  static: drawn once at the new game (ADR-0017 points 1 and 4) and written into the static map
  **before it is shared**, never after; the import's Grail object is read into the setup
  (`AdventureSetup::grail`; point 4). **The obelisks' numbering** is the static map's too: at the
  new game the `Obelisk` objects by their entrance tile (level, then row, then column), the first
  `obelisks` (48) each its index, **the count n** the number numbered, never recounted. **Dynamic,
  in the adventure state hash, shared until written:** the Grail's **presence** (buried until
  dug) and **the obelisks' marks**, one byte of colours per numbered obelisk, a bit per player,
  none until the first visit (the table's shape T80's). **A dug Hole** is an object added in play
  as the month's monsters (`add_object`: a record after the static map's objects, its tiles in
  the live presence layer). The adventure state hash v33 (the presence, the marks; T80); the
  adventure lane's fields (`cross-lane`, T80, T82).
  *Why:* §143, §146, §148, §149 (decisions 283, 287).

## Point 3 (amended: a paragraph after "**From E09's increment 7 the Stables' week mark**")

**From E09's increment 8** (TWN-TPT-003, TWN-CGT-001, TWN-DIG-001; E09 decisions 285, 287 calls
1, 2, 9; design note `E09-design.md` Part J §144, §145, §149): **Town Portal's and the Castle
Gate's moves** put the hero on the destination town's entrance by the adventure's **`arrival`**
(increment 11's move without a step: `HeroTeleported`, no guard test, no visit at the exit), so
it is that town's **visitor** (above: a town of its team); Town Portal's points less the
binding's (point 4), at least 0, the gate's none; the day's maximum untouched by either; the
game composes the rest (the spell points, the learning, the gate's visit; ADR-0017 point 10).
**The dig**, **`AdventureCommand::Dig { hero }`** (as `Revisit`; `ADV-STUB-23` lifted), the
hero's owner's in its turn with no decision open; each refusal typed, free and changing nothing,
in the original's order: `NotFullDay` (the points left not equal to the day's maximum),
`BackpackFull` (the core's `HeroParams::backpack`, 64, whether or not the Grail lies there),
`Water` (a hero in a boat), `NotDiggable` (point 4); which context checks the backpack is T82's,
the order kept. Then **a Hole always** on the hero's tile (point 1), on the Grail's tile with the
Grail present the presence cleared (the artifact and the finder the game's, ADR-0017 point 10),
**the points 0** found or not, the maximum unchanged; one dig a hero a day follows from the test.
**The day's maximum** moves only at the turn's start and with the visits that raise it (the
Stables and the like): **no artifact move** changes the points or the maximum (`TWN-QUIRK-33`,
T-39 fixed by construction, decision 285: the engine has no hero screen), so a hero that has not
moved digs after any artifact move; batch TWN-8's TWN-8-5 records the original's, not followed.
*Why:* §144, §145, §149 (decisions 285, 287 calls 1, 2, 9).

## Point 4 (amended: the adventure spells, the Holes; a bullet after "**E09's kind `DenOfThieves`**")

- **The adventure spells** (increment 15): from E09's increment 8 the part binds **six** core
  spells; the sixth behaviour, **`AdventureSpell::TownPortal`** (spell 9; TWN-TPT-001, -002;
  call 1; `ADV-STUB-20` lifted), has its **points per mastery** in `[params.spells]` beside the
  door's (300, 300, 300, 200: required and spent). After the game's gates (ADR-0017 point 1), in the original's
  order, each refusal typed, free and changing nothing: the points below the binding's at the
  mastery; no town of the hero owner's team; the hero in a boat; then the destination. **At
  Advanced and Expert** the target is the entrance of a town of the hero owner's team (own or an
  ally's, never neutral) on which no hero stands (a garrison hero no obstacle), else `Target`;
  **below Advanced** no target (`Target` with one): the team's town whose entrance minimises
  dx² + dy² from the hero's tile, **the level ignored**, the first in `TownId` order on a tie
  (TD-40), refused when a hero stands on its entrance (no fallback). Then the arrival (point 3).
- **The Holes** (increment 8's kinds): from E09's increment 8 a Hole is also **added by a dig**
  (point 1), of the same kind and rules as the map's, on the digging hero's tile.
- **E09's kind `Obelisk`** (increment 8; class 57; TWN-OBL-001; TD-42; call 5): visited from its
  entrance (an ordinary visited object, its step's price), no owner, no draw; the import maps
  class 57 to it (today an untyped blocker; its tiles its template's); the part's parameter
  **`obelisks`** (the cap, 48). **A visit:** when the visitor's player's bit is clear, the bits of
  **every player of the visitor's team** are set (humans and computers alike) and
  `ObeliskVisited { obelisk, first: true }` is told to the team; else `first: false`, nothing
  changes. A team's marks v: the numbered obelisks with its player's bit. An Obelisk past the
  48th is not numbered and its visit is a repeat's (`TWN-QUIRK-32`, T-38 fixed by construction:
  no index read past the table).
- **The Grail object** (class 36) is **no map object** (call 5): the import reads its anchor and
  its radius's low byte into the setup, the last in the file winning, and places nothing (today
  an untyped footprint).
- **Diggable** (TWN-DIG-001): a tile neither rock nor water, under no blocking object, no
  object's entrance and no Hole (the map's or a dug one); no road or river test. The Grail's draw
  reads the same test at the new game (TWN-GRL-001: the static map and the map's Holes; a hero or
  a boat judged by what lies under it).
*Why:* §142, §143, §144, §146, §148, §149 (decisions 283, 287 calls 1, 5; TD-40, TD-42).

## Point 5 (amended: a paragraph after "**From E09's increment 7**")

**From E09's increment 8** (TWN-TPT-003, TWN-CGT-001): Town Portal's and the Castle Gate's
**arrival** reveals the tiles within the hero's scouting radius of the destination's entrance for
its team, as a jump's (increment 11) and a door's (increment 15). A dug Hole is seen as an added
object under the fog's rules (point 6).
*Why:* §144, §145, §153.

## Point 6 (amended: a paragraph after "**From E09's increment 7**")

**From E09's increment 8** (TWN-PUZ-001, -002, TWN-VEW-007; E09 decisions 278, 284; calls 7, 8;
design note `E09-design.md` Part J §147, §153): **the Grail's place is in no view**, a player's
or a spectator's: no observation, projection, protocol message or event carries it; it can only
be inferred (decision 284). **The puzzle map** is a projection for a viewer player, never a
command and never a draw: the state is the same whether or not, and how often, a player looks
(`TWN-QUIRK-28`, T-34 fixed in every profile, decision 278; ADR-0017 point 4). It carries the
count (the viewer's team's marks v of n, the pinned table), the uncovered pieces (the first c
ranks of the viewer's colour's walk, through the viewer's chosen faction's order) and, for each
**view tile whose centre lies in no covered piece's rectangle**, its terrain and the pictures of
the non-flat objects drawn there (no rivers, roads, flat objects, heroes or shroud), **by its
place in the view**: never the origin's map coordinates and **never the Grail's tile** (no mark,
even with every piece uncovered or after the dig; T-41 does not arise); a view tile off the map
shown as nothing; without obelisks, or on a map without a Grail, the pieces and no map. The new
events: **`ObeliskVisited { obelisk, first }`** to the visitor's team; **`Dug { hero, found }`**
to the viewers that see the tile, `found` to the hero's team alone; the Hole's addition as an
added object's. Each player sees its own count and puzzle; the env's observation carries the
same projection; the protocol's fold and the server's projection follow; `docs/06-security.md`
lists the puzzle masked and the Grail's place never sent (T76).
*Why:* §146, §147, §148, §153 (decisions 278, 284; calls 7, 8).

## Consequences (appended)

- E09's increment 8: the static map gains one value written before it is shared (the Grail's
  place); the adventure state hash moves once (v33: the presence, the marks), so every golden's
  state hash moves, while a map draws its Grail after the setup's other draws (ADR-0017 point 4)
  and nothing else of its setup moves. The masked puzzle is built per viewer on request and at a
  change of its marks, never per step (its cost measured with T81); the map client draws it
  from the projection alone (E24).

## Alternatives considered (appended)

- E09's increment 8 (`TWN-Q43`, `TWN-Q44`): the Grail's place in the adventure state, or the
  presence and the marks in the static map (decision 283); the original's puzzle with its mark,
  or unmasked (decision 284); the view sent with its map coordinates (call 8); the Grail object
  kept as an untyped footprint (call 5); the original's hero screen moving the day's maximum at
  an artifact move (T-39, decision 285).
