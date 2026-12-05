# ADR-0017 amendments for E09 increment 8 (draft)

- Status: Draft, written by T74 (2026-12-05); for `TWN-Q45`; applied by T76 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part J (§141 to §160); E09 decisions 276 to
  287 (`TWN-Q43`, `TWN-Q44`; T74's calls for `TWN-Q45`).
- Points touched: 1 (the commands: Town Portal's cast, the Castle Gate, the dig, the Grail's
  build; the state; the new game's Grail and obelisks, the ban), 2 (the views and events), 4 (the
  Grail's draws, the puzzle's local generators), 8 (the env), 9 (the versions), 10 (the arrivals,
  the gate's visit, the find, the take, the moments, the bonuses), 11 (the Grail never captured;
  the morale and luck input); the Consequences; the Alternatives.

## Point 1 (amended: the cast; increment 2's build; a paragraph after "**E09's increment 7**")

In the cast (increment 15), "a target exactly for Scuttle Boat and Dimension Door" becomes "a
target exactly for Scuttle Boat, Dimension Door and Town Portal at Advanced and Expert"; in E09's
increment 2's build, "its Grail half stays with increment 6 and E10's victory conditions" becomes
"its Grail half lifted by E09's increment 8 (the ban, below)".
**E09's increment 8** (travel and the Grail; E09 decisions 283 to 287; design note
`E09-design.md` Part J §141 calls 1, 2, 4, 9, 10, §144 to §150) adds no contract type:
- **Town Portal is the map cast's sixth behaviour** (TWN-TPT-001 to -003; `ADV-STUB-20` lifted;
  call 1): `GameCommand::Cast { hero, spell, target }`, the target the destination town's
  entrance at Advanced and Expert, none below. The game's gates first, as every map spell's
  (GAM-SPL-001: `SpellPoints` at the mastery, `Ground`, `AntiMagic`), the mastery the hero model's
  on the hero's ground (ADR-0013 point 17; TD-38); then Town Portal's own (ADR-0016 point 4). At
  Advanced and Expert the cast is targeted, its destinations listed by point 8's per-hero target
  query (`legal_cast_targets`, in town order) as the door's and Scuttle Boat's; below,
  `legal_casts` lists the untargeted cast (§144); the computer's casts are its policy's (`AI-STUB-22`).
- **`TownCommand::CastleGate { town, target }`** (TWN-CGT-001; TD-41; call 2, as
  `BuyWarMachine`): `town` the source, `target` the destination town; the hero is the source's
  visitor, never named by the payload. At any time of the actor's turn with no decision open
  (GAM-DEC-001; the turn checked by the caller), each refusal typed and changing nothing, in order: `UnknownTown`; `NotOwner` (the actor's
  own town, or an ally's whose visitor is the actor's: the trades' and the upgrade's rule); `NoGate` (a standing
  `castle_gate` building); `NoVisitor`; with `TWN-QUIRK-29`'s flag off `NotOwner` for another
  player's visitor; `Target` (a town of the **actor's own**, not an ally's, not `town`, with the
  role ever built and no hero on its entrance). Listed per target for each visitor the actor may send
  (its own at its own and its allies' gated towns; with the flag on, an ally's at its own; E10
  decision 24's "served nothing" excepts the gate only with the flag on). **`TWN-QUIRK-29`** (T-35, decision 279): `fix-optional`,
  `quirk.town.castle_gate_any_visitor`, `faithful` on (the visitor whoever owns it), `strict-fixed`
  off (the actor's own visitor only, VCMI's); added at T76 once batch TWN-8's TWN-8-4 confirms,
  the fixed rule until then.
- **`AdventureCommand::Dig { hero }`** (TWN-DIG-001; `ADV-STUB-23` lifted; call 9, as
  `Revisit`): the hero's owner's in its turn with no decision open (GAM-DEC-001); the
  adventure's refusals and Hole (ADR-0016 point 3), the game composing the find (point 10).
- **The Grail's building through `TownCommand::Build`** (TWN-GRB-001; TWN-BLD-001 amended; call
  10; `TownCommandError::Grail` lifted): the hall's offer and the command unchanged; after
  `Built` and `Forbidden`, the `grail` role's own test, **a hero of the town carrying the core's
  `grail` artifact** (the visitor, else the garrison hero; `NoGrail`), in place of the
  requirements, the cost and the day's test; the owner's, as every build (E10 decision 17).

**The state.** The static map the Grail's place and the obelisks' numbering, the adventure state
the Grail's presence and the obelisks' marks (ADR-0016 point 1); `GameState::grail_finder` as
built (point 10); a town's record nothing (the town state hash stays v5). **The new game** reads
the import's Grail object into the setup, numbers the obelisks (ADR-0016 point 4) and draws **the
Grail's place** last (TWN-GRL-001; TD-46; point 4), written into the static map before it is
shared, in the original's order: a Grail object of radius 0 its tile, no test, no draw; with no
Grail object, no obelisk numbered → no Grail, else the centre (w/2, h/2) with radius 127 on the
level `random_between(1, levels) − 1` (one draw on two levels, none on one); the candidates the
diggable tiles (ADR-0016 point 4) of the square box of the radius round the place (Chebyshev),
clipped to columns 10..w−10 and rows 9..w−9 (the width for both, as the original's), column
outer, row inner, none on the level → the other level (at most the map's levels passes); k
uniform over them (no draw for one), the k-th; no candidate, no Grail (`TWN-QUIRK-31`, T-37 fixed
by construction: a one-level map's second pass reads no tiles). **The ban** (`TWN-STUB-2`
lifted): under a Grail victory naming a town (`Goal::Grail { town }` with a town; "any town" bans
nothing), every other town has the `grail` buildings in its forbidden set for the whole game,
whatever its owner (increment 2's set: no new field).
*Why:* §141 calls 1, 2, 9, 10; §144, §145, §148 to §150 (decisions 279, 283, 287).

## Point 2 (amended: a paragraph after "**E09's increment 7**")

**E09's increment 8** (TWN-VEW-007; TWN-TAV-008 amended; decision 284; design note
`E09-design.md` Part J §147, §150, §152, §153): the new events **`ObeliskVisited { obelisk,
first }`** (the visitor's team) and **`Dug { hero, found }`** (the viewers that see the tile,
`found` to the hero's team alone); Town Portal's and the Castle Gate's moves as `HeroTeleported`,
the learning, the visit's gains, the build, the artifact moves and the Hole's addition as the
existing events. The views: each player's obelisk count (v of n) and its puzzle (ADR-0016 point
6); a Hole as an added object under the fog's rules; a hero's Grail as any artifact; the hall's
offer of a `grail` building when a hero of the town carries the Grail; a hero's morale and luck
with the bonuses (point 10, `facts::hero_morale_and_luck`); **the Thieves' Guild's row 5**
(`GuildRow::Obelisks`, `TWN-STUB-17` lifted): each player's team's marks, a defeated player −1,
ranked as the other rows, shown from 3 taverns. **Never the Grail's place.** The tavern's rumour
of its direction waits with the taverns' rumours (`TWN-STUB-25`). Every viewer's changed view
told; the fold gate maps the new events.
*Why:* §147, §150, §152, §153 (decision 284).

## Point 4 (amended: a paragraph after "**E09's increment 7**")

**E09's increment 8** (TWN-GRL-001, TWN-PUZ-001, -002; decision 278; calls 6, 7) draws **the
Grail's place from the setup stream, last** among the build's setup draws (after the Merchants'): the level's draw on two levels, then the candidate's (point 1), so no earlier draw moves
and a map without a Grail keeps every golden's setup; the replays of a map that draws a Grail or
numbers obelisks re-record (T84). **The puzzle draws from no stream** (`TWN-QUIRK-28`, T-34
fixed in every profile): the walk per colour (`set_random_seed(colour × 424909 + 423869)`, steps
of `random_between(1, 5)`) and the view's jitter (`set_random_seed(67843·x + 81901·y + 79451)`
of the Grail's tile, `random_between(−2, 2)` on x then y) are local ports of the C runtime's
generator inside the projection, never a stream and never state; the count a pinned table of the
original's f32 steps (n ≤ 48, v ≤ n), generated once by a test and kept as data in code. The
Hole's animation phase is a picture's, not drawn. Nothing else of the increment draws.
*Why:* §141 calls 6, 7; §147, §148, §154.

## Point 8 (amended: a paragraph after "**E09's increment 7**")

**E09's increment 8** (`cross-lane`, the AI lane's paths, E09 decision 7; call 12; design note
`E09-design.md` Part J §154) moves the action encoding 27 → **28** (one bump if T78 to T82 merge
in one series, else each the next at merge): **`CAST_SPELLS` 5 → 6**, Town Portal the cast's
sixth code (8 entries; the core's spell order, so `CAST_BASE + 6s + c`, every later entry
shifting), the destination's entrance in the tile head at Advanced and Expert, 0 below; **`CASTLE_GATE_BASE +
slot`** (8): the slot's hero, the source the town it visits, the destination's entrance in the
tile head, legal where `legal_commands` lists the command (an ally's visitor, the flag on, is
the command's, not the env's); **`DIG_BASE + slot`** (8, as `REVISIT_BASE`). The observation
adds the obelisk count and the puzzle's projection (the count, the uncovered pieces, the shown
view tiles' terrain by their place in the view), **never the Grail's place**, and the morale and
luck bonuses where the hero's are. The computer's Grail play stays E31's (`AI-STUB-15`, `-17`,
`-20`, `-22`, `-32`; told).
*Why:* §141 call 12; §147, §154.

## Point 9 (amended: a paragraph after "**E09's increment 7**")

**E09's increment 8** (design note `E09-design.md` Part J §154, §155) bumps the adventure state
hash (v32 → v33: the presence, the marks; T80), the game state hash (the adventure's), the
adventure ruleset part (v29: Town Portal's binding, the kind `Obelisk`, the cap; T77b), the map
import (v33: classes 36 and 57; T77b), the adventure replay format (the next at merge, 35 today:
the words `castle gate` and `dig`, Town Portal a `cast`; T79, T82; re-recorded where a map draws
a Grail or numbers obelisks, every golden's state hash moving with v33), the protocol (the server
lane's, the next at merge, 111 today: `CastleGate` and `Dig` with their errors, Town Portal's
cast errors, the two events, the puzzle's and the obelisks' views, the row) and the env's action
encoding (v28, point 8), each `cross-lane`; the town state hash stays v5 (the ban is increment
2's forbidden set); the town's own versions (the town part v12) are ADR-0028 point 9's;
`shared/` (T76): the core's `grail` flag (the core ruleset hash and the pack format) and
`TWN-QUIRK-29`'s flag once TWN-8-4 confirms (the next registry position at merge, 82 today). No
new stream. Each number the next at merge, in merge order with the adventure lane's open work:
the second to merge rebases and bumps again.
*Why:* §154, §155, §157.

## Point 10 (amended: increment 5's list; a paragraph after increment 7's gains and costs)

In increment 5's list, "Town Portal's and Castle Gate's arrivals (increment 8; E09 decision 197)
and the computer's re-visits and book purchases (E10, E13) are not built here" becomes "The
computer's re-visits and book purchases (E10, E13) are not built here; Town Portal's and the
Castle Gate's arrivals are E09's increment 8's (below)".
**E09's increment 8: travel and the Grail** (TWN-TPT-003, TWN-CGT-001, TWN-DIG-001, TWN-GRB-001,
-002; TD-32 the original's, decision 239; TD-37, TD-41, TD-47; calls 4, 9 to 11; design note
`E09-design.md` Part J §144, §145, §149, §150). **Town Portal's arrival:** after the
adventure's move (ADR-0016 point 3), the spell points less the mana at the mastery (no army
modifier, `SetSpellPoints`), then the guild's learning (`town::guild::learn`) for the visitor and
the garrison hero, then goal 10's moment (`Moment::Entered { town, hero }`); **no town visit**
(no Stables, building visited once or Vortex), no screen. **The Castle Gate's**, free (no
points, no mana, no minimum): the arrival, the learning for the visitor and the garrison hero,
then **the buildings' visit for the visitor alone** (`town::buildings::visit`: the Vortex, the
Stables, the building visited once, the learning; TD-32's Castle Gate trigger); **no victory
test** (TD-41). **The dig's find:** on the Grail's tile with the Grail present, the core's
`grail` artifact to the backpack (HER-CHG-002), goal 0's moment (`Moment::Artifact`) and, for a
**human** current player, `GameState::grail_finder` set (the score's +25, D-88). **The Grail's
take** (the build's test passed, point 1): the Grail taken from that hero, the building built
with the day's mark set (`town_build_effects`: no other build that day), `Built` and goal 4's
moment (`Moment::Built`, GAM-VIC-008). **The sale** stays point 6's (the Merchants buy the Grail for 1 unit;
the Altar for nothing; never in a stock: `TWN-QUIRK-30`, T-36 `faithful`, decision 280, once
TWN-8-7 confirms). **The derived values** gain **the Colossus' and the Spirit Guardian's**
(TWN-GRB-002; call 11; CLT-Q40): a player's morale bonus is the largest `morale` amount over its
towns' ever-built sets (2 with one or more Castles with 26: once, TD-47), its luck bonus the same
with `luck`; a neutral town gives nobody, an ally's nothing; passed to the hero model's morale
and luck (ADR-0013 point 2) for every hero of the player, anywhere, labelled
`EffectSource::Building { faction, index }` of the first such town in `TownId` order; the
original's earlier exits (the Hourglass of the Evil Hour, a no-luck flag) as the hero model's.
*Why:* §144, §145, §149 to §151 (decisions 239, 280, 287).

## Point 11 (amended: a paragraph after "**From E09 increment 7**")

**From E09 increment 8** (HER-ART-004 amended; TD-48; TWN-GRB-002; decision 286; calls 4, 11):
**the Grail is never captured**: `h3_heroes::next_capture` skips the core's `grail` artifact as
the slots it skips (`cross-lane`; no lane hard-codes the base pack's artifact 2); the loser keeps
it, its record too (`town::leave`), so a re-hire returns it with the hero, by whichever player
hires it (`TWN-QUIRK-34`, T-40 `faithful`; batch TWN-8's TWN-8-6 confirms, else the build
follows the row). **The morale and luck input:** each side's `BattleBonuses` carry the owner's
Colossus and Spirit Guardian bonuses (point 10), read per battle hero (measured at T83).
*Why:* §150, §151 (decisions 286, 287 calls 4, 11).

## Consequences (amended and appended)

- In increment 2's consequence, "increment 6 the Grail's building" becomes "E09's increment 8
  the Grail's building".
- E09's increment 8: three new commands (a cast's sixth behaviour, two of their own) through the
  env, the protocol and the replays; the setup's last draw (the Grail's), so the goldens' setups
  stay and every state hash moves once (v33); the cast block's sixth code shifts the later entries
  of the action encoding; the morale input read per battle hero (T83's bench). The env, the
  server and the map client lanes are told at each task's start (§157).

## Alternatives considered (appended)

- E09's increment 8 (`TWN-Q43` to `TWN-Q45`): Town Portal as a command or contract type of its
  own (call 1); the Castle Gate naming its hero in the payload (call 2); the gate and the +2 by
  faction rather than by role (call 3); the Grail by its id, not a core flag (call 4); the Grail's
  draws among the setup's others, moving every golden (call 6); the puzzle drawn on a stream as
  the original's one generator, each look moving it (T-34, decision 278).
