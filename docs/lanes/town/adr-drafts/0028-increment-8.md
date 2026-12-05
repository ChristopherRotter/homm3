# ADR-0028 amendments for E09 increment 8 (draft)

- Status: Draft, written by T74 (2026-12-05); for `TWN-Q45`; applied by T76 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part J (§141 to §160); E09 decisions 276 to
  287 (`TWN-Q43`, `TWN-Q44`; T74's calls for `TWN-Q45`).
- Points touched: the header's "Amends with it" (appended: "ADR-0013, ADR-0015, ADR-0016 and
  ADR-0017 with increment 8's (E09 T76; `TWN-Q43` to `TWN-Q45`, decisions 276 to 291)"); 2 (the
  Castle Gate's town side, the `grail` build's own test and the ban, the morale and luck bonuses;
  nothing new in a town's record); 5 (the part v12); 6 (`TownCommand::CastleGate`; the arrival's,
  the bonuses' and the ban's crossings); 9 (the versions); the Consequences; the Alternatives.

## Point 2 (amended: a paragraph after "**Increment 7**"; increment 2's buildable now qualified)

In increment 2's buildable now, "not of role `grail`" becomes "a building of role `grail` by
increment 8's own test alone".

**Increment 8** (travel and the Grail; E09 decisions 276 to 291; design note `E09-design.md` Part
J §141 to §151) adds **nothing to the town's record**: the town state hash stays v5 (the ban is
increment 2's forbidden set). The Obelisks' marks and the Grail's presence (the adventure state),
its place (the static map) and the Holes (added objects) are the adventure's (ADR-0016 point 1;
decision 283); the puzzle map is a projection for a viewer (ADR-0016 point 6) over point 5's
tables, never a command or a draw (`TWN-QUIRK-28`, T-34 fixed in every profile, decision 278). A
role is read on the standing buildings (`castle_gate` at the gate's source) or the ever-built set
(`castle_gate` at its destination, `morale`, `luck`). Its rules, each a pure function of
`h3-towns` over the store, the part, the core and the game's inputs:
- **The Castle Gate's town side** (TWN-CGT-001; §145, TD-41): a standing `castle_gate` building
  in the source (`NoGate`), the role ever built in the destination; the owners, the visitor and
  the entrance are the game's and the adventure's (point 6). At the arrival the guild's learning
  for the visitor and the garrison hero, then **the buildings' visit for the visitor alone**
  (increment 7's `town::buildings::visit`: the Vortex, the Stables, the building visited once,
  the learning; TD-32's Castle Gate trigger, decision 239); no victory test (TD-41). Town
  Portal's arrival (TWN-TPT-003, the adventure's cast) gives the learning alone, no visit (TD-37).
- **The `grail` build's own test** (TWN-GRB-001, TWN-BLD-001 amended; §150, call 10;
  `TownCommandError::Grail` lifted): a building of role `grail`, after `Built` and `Forbidden`,
  needs **a hero of the town carrying the core's `grail` artifact** (the visitor, else the
  garrison hero, §8.1; `NoGrail`) in place of the requirements (the original's mask 0), the cost
  (none) and the day's test; then the Grail taken from that hero, the building built with the
  day's mark set (`town_build_effects`: no other build that day), `Built` and goal 4's moment
  (`Moment::Built`, E10's GAM-VIC-008). The hall offers it while such a hero is in the town. The
  actor the owner, as every build (E10 decision 17).
- **The ban** (TWN-GRB-001; §150, §8.2; `TWN-STUB-2` lifted): at the new game, under a Grail
  victory naming a town (E10's `Goal::Grail { town }` with a town; "any town" bans nothing),
  every other town has the `grail` buildings in its forbidden set for the whole game, whatever
  its owner.
- **The morale and luck bonuses** (TWN-GRB-002; §150, call 11; CLT-Q40; TD-47): a player's
  morale bonus the largest `morale` amount over the ever-built sets of the towns the game names
  (the player's: the store knows no owners, as the Necromancy's towns part), its luck bonus the
  same with `luck`; 2 with one or more Castles with 26, once (batch TWN-8's TWN-8-8 checks
  TD-47); a neutral town gives nobody, an ally's nothing. A derived per-player value, an input of
  the hero model's morale and luck (ADR-0013 point 2), never an effect on the owner's heroes.

*Why:* §141 calls 2, 3, 10, 11; §145, §150 (decisions 277, 283, 287).

## Point 5 (amended: a paragraph after "**Increment 7**")

**Increment 8** (TWN-HBL-002; E09 decision 287 calls 3, 4; design note `E09-design.md` §142) gives
the town records' buildings **three roles**: **`castle_gate`** (a flag: the Inferno's 22),
**`morale`** and **`luck`** (an amount: the Castle's 26 the Colossus' 2 morale, the Rampart's 26
the Spirit Guardian's 2 luck); roles, not factions, as increment 7's (the base pack places them).
Each faction record gains **the puzzle** (`FactionDto`'s `puzzle`): the 48 pieces' order
(`puzzle_piece_order` 0x681F64, a permutation of 0..47 by rank) and rectangles (the positions
`puzzle_piece_positions` 0x6818A4 with the pieces' pictures' sizes), for the nine factions (the
base pack's eight, the Conflux's with AB). The compiler refuses a puzzle that is no permutation or
a rectangle outside the view. The parameters (`TownParamsDef`) gain **`puzzle`**: the pieces (48),
the view's size (read at T77a from `puzzle_map_show` 0x41A7F0) and the Grail's place in the view
((9, 8) from its origin). Town Portal's points, the `Obelisk` kind and the obelisks' cap (48) are
the adventure part's (v29; ADR-0016); the `grail` role is the part's already. **The core**
(`shared/`, E09 T76; call 4): the artifact flag **`grail`** on the base pack's artifact 2 names
the artifact the dig finds, the `grail` building takes and a battle's winner never takes (ADR-0013
point 14); no lane hard-codes id 2. Each is tier-2 data of the reading, harvested or the harvest's
gap-fill (`h3-harvest`, `cross-lane`).
*Why:* §141 calls 3, 4; §142 (decisions 281, 287).

## Point 6 (amended: a paragraph after "**Increment 7**")

**Increment 8** (E09 decisions 279, 287 calls 1, 2, 10, 11) adds the town command's
**`TownCommand::CastleGate { town, target }`** (TWN-CGT-001; call 2, a one-shot command as
`BuyWarMachine`: `town` the source, `target` the destination town, the hero the source's visitor,
never named by the payload), at any time of the actor's turn with no decision open (GAM-DEC-001),
the turn checked by the caller; in
order, each refusal typed and changing nothing: `town` in the store (`UnknownTown`); the actor's own
town, or an ally's whose visitor is the actor's (the trades' and the upgrade's rule; `NotOwner`);
a standing `castle_gate` building (`NoGate`); a visitor (`NoVisitor`, GENRLTXT 127); with
`TWN-QUIRK-29`'s flag off, the visitor the actor's own (`NotOwner`); `target` a town of the
actor's own (not an ally's), not `town`, with the role ever built and no hero on its entrance
(`Target`). Then, free (no points, no mana, no minimum): **the arrival's move is the
adventure's** (`arrival`: `HeroTeleported`, the reveal round it at the hero's scouting radius for
its team; the hero the target's visitor, ADR-0016 point 3), as Town Portal's (TWN-TPT-003, a map
cast: GAM-SPL-001's sixth behaviour, call 1); **the learning and the visit are the game's**
application of point 2's part (the learning for both heroes, the buildings' visit for the visitor
alone; Town Portal's arrival the learning alone), in one infallible application at ADR-0017 point
10's triggers. The listing offers each target for each visitor the actor may send (its own at its
own and its allies' gated towns; with the flag on, an ally's at its own); an ally's visitor is
played by the command, not by the env (§154). With the flag on the gate is the one service an own
town gives an ally's visitor (E10 decision 24 serves it nothing, fixed; decision 279 keeps the
original's gate optional). **The
`grail` build** stays `TownCommand::Build` (call 10: the hall's offer and the command unchanged),
the hero carrying the Grail the game's, as a service's hero (increment 5). **The morale and luck
bonuses** cross as plain inputs (call 11, as the Necromancy's towns part, decision 249): the game
passes each player's bonuses to the hero model's morale and luck for every hero of the player,
anywhere (ADR-0013 point 2: `BattleBonuses` in battle, `facts::hero_morale_and_luck` in the
views), labelled `EffectSource::Building { faction, index }` of the first such town in `TownId`
order. **The ban** crosses from E10's goal: the game reads `Goal::Grail { town }` at the new game
and writes the `grail` buildings into every other town's forbidden set. No new contract type
(`EffectSource::Building` is CLT-Q40's); the new refusals `NoGate`, `Target` and the build's
`NoGrail` are `h3-towns`' types, which `h3-game` re-exports.
*Why:* §141 calls 1, 2, 10, 11; §144, §145, §150 (decisions 279, 287).

## Point 9 (amended: a paragraph after "**Increment 7**")

**Increment 8** (design note `E09-design.md` §142, §154, §155) bumps the town ruleset part (v12:
the three roles, the factions' puzzles, the parameters' `puzzle`; T77a); the town state hash does
not move (v5: nothing new in a town's record, the ban increment 2's forbidden set). The adventure
lane's versions it moves (`cross-lane`): the adventure ruleset part (v29: Town Portal's points, the
`Obelisk` kind, the cap; T77b), the map import (v33: classes 36 and 57; T77b), the adventure state
hash (v33: the Grail's presence, the obelisks' marks; T80), the game state hash and the adventure
replay format (the next at merge: `castle gate`, `dig`, Town Portal a `cast`; every golden's state
hash moves with the adventure state v33); the protocol (the server lane's, the next at merge) and
the env's action encoding (the AI lane's, 27 → 28: 24 entries; one bump if T78 to T82 merge in one
series), each `cross-lane` (ADR-0017 points 8, 9); `h3-harvest`'s roles and puzzles (the battle
lane's, `cross-lane`). `shared/` (E09 T76): the core's `grail` flag (the core ruleset hash and the
pack format, the next at merge); `TWN-QUIRK-29`'s flag `quirk.town.castle_gate_any_visitor` (the
registry's next position at merge; `faithful` on, `strict-fixed` off; the profiles' ruleset hashes
move), added once batch TWN-8's TWN-8-4 confirms T-35, the rule the fixed one until then; no new
stream (the Grail's draws last on the setup stream, call 6). Each number is the next at merge, in
merge order with the adventure lane's open work: the second to merge rebases and bumps again.
*Why:* §145, §154, §155, §157.

## Consequences and Alternatives considered (one bullet appended to each)

- Consequences, increment 8: one `shared/` pull request after batch TWN-8 (E09 T76): the five
  drafts with TWN-8's verdicts, the core's `grail` flag, `docs/03-domain.md`'s terms (the
  Obelisks' marks, the puzzle map, the Grail's place, the dig, the Hole, the Castle Gate),
  `docs/06-security.md`'s lines (the puzzle masked, the Grail's place never sent),
  `TWN-QUIRK-29`'s flag once TWN-8-4 confirms; `cross-lane` after it, T77 to T84 (§158). Every
  golden's state hash moves with the adventure state v33; only a map with obelisks or a Grail
  object draws more (call 6). The masked view is built per viewer on request and at a change of
  its marks (measured with T81); the morale input is read per battle hero (measured at T83).
- Alternatives, increment 8 (`TWN-Q44`): one Grail block in the adventure state with a dug-tile
  layer, or the Grail in the game state (decision 283); the whole puzzle to its viewer, or the
  count and the pieces only (decision 284); T-39 `faithful` (an artifact move rewriting the day's
  maximum) or `fix-optional` (decision 285); the Grail lost with its hero (decision 286). The
  agent's calls (decision 287): Town Portal a command of its own; the gate's hero named by the
  payload; the gate and the bonuses by faction; the Grail's id hard-coded; the Grail object a map
  object; the Grail's draws among the setup's existing ones (every golden's setup moved); the
  puzzle's view by the map's coordinates; the Grail's building by a command of its own; the
  Colossus' and the Spirit Guardian's +2 an effect on the owner's heroes.
