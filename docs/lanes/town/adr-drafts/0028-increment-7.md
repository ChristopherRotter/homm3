# ADR-0028 amendments for E09 increment 7 (draft)

- Status: Draft, written by T63 (2026-12-01); accepted at `TWN-Q41`; applied by T65 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part I (§121 to §140); E09 decisions 239 to
  250 (`TWN-Q39`, `TWN-Q40`; T63's calls settled at `TWN-Q41`).
- Points touched: the header's "Amends with it" (appended: "ADR-0013, ADR-0015, ADR-0016 and
  ADR-0017 with increment 7's (E09 T65; `TWN-Q39` to `TWN-Q41`, decisions 239 to 250)"); 2 (the
  record's Pond; the rules of the visit, the week's economy, the Lighthouse, the Cover, the
  Necromancy's part, the upgrade); 5 (the part v11); 6 (`TownCommand::Upgrade`; the visit's and
  the derived values' crossing); 9 (the versions); the Consequences; the Alternatives.
- Terms: Part I's "built set" is this ADR's **standing** (the original's +0x150), its
  "every-built set" this ADR's **ever-built set** (+0x158; design note §4).

## Point 2 (amended: a paragraph after "**Increment 6**")

**Increment 7** (the buildings for heroes and the map, the creature upgrade; E09 decisions 239 to
250) adds to the town's record **the Mystic Pond's week** (`Town::pond`: a resource and an
amount, none before the first draw; TWN-PND-001), the town state hash v5. A hero's mark of a town
(E08's once-per-hero mark, decision 246) and the towns' sea points (§121 call 4) are the
adventure's (ADR-0016 point 1). A role is read on the standing buildings (the visit roles,
`stables`, `lighthouse`, `cover`) or the ever-built set (`treasury`, `pond`, `necromancy`: the
Pond produces after the Fountain of Fortune supersedes it), as the original (§122). Its rules,
each a pure function of `h3-towns` over the store, the part, the core and the game's inputs:
- **The visit of the town's buildings** (TWN-ONC-001, TWN-STB-001; §121 call 1, §123, §124):
  `town::buildings::visit` replaces `town::guild::visit`, the original's `town_visit_buildings`
  in its branch order for each hero the game names, in its order (the garrison hero, then the
  visitor): the Mana Vortex (TWN-GLD-009 as today), then a standing `stables` building (the
  week's mark and points the adventure's, ADR-0016 point 3), then a standing building with a
  visit role while the hero holds no mark of the town (the mark, then the gain: `visit_primary`'s
  skill and amount, `visit_experience`'s amount); then the guild's learning as today. No owner,
  team or day test: an ally's visitor and an ally's garrison hero take it (TD-32, decision 239).
  One mark a town (a pack's second visit building in one town: T67a decides).
- **The Treasury** (TWN-TRS-001; §125): the percent of a `treasury` building ever built (10);
  the gold it gives is the game's (ADR-0017 point 10).
- **The Pond's draw** (TWN-PND-001; §126): on a week's first day, with draws from the towns'
  stream the game passes, every town with a `pond` building ever built, neutral included, in
  `TownId` order: the resource (uniform over the parameter's four), then the amount (uniform over
  its range, 1 to 4); every other town's week cleared. The payment is the game's, an owned
  town's alone.
- **The Lighthouse** (TWN-LHT-001; §127): whether a `lighthouse` building stands; the count over
  the map's towns or the player's is the game's (`TWN-QUIRK-24`'s flag).
- **The Cover of Darkness** (TWN-COV-001; §129): a standing `cover` building's radius (20); the
  hide is the adventure's (ADR-0016 point 5).
- **The Necromancy's towns part** (TWN-NEC-001; §130, decision 249): the sum of the `necromancy`
  basis points of the ever-built sets of the towns the game names (the hero's owner's: the store
  knows no owners, as the count's); a derived input of `h3_heroes::necromancy` (ADR-0013 point 2),
  never an effect on the owner's heroes.
- **The upgrade** (TWN-UPG-001; §131): a stack's creature the town faction's base creature of a
  level whose upgraded dwelling is ever built and the target that level's upgrade, else
  `NoUpgrade` (a type-6 specialty's target `TWN-STUB-23`); the price per resource
  max(0, target's cost − creature's cost) × count in 64 bits (T-31 fixed by construction,
  `TWN-QUIRK-26`, as the Hill Fort's `upgrade_price`).
- **The Lookout Tower** keeps increment 1's reveal radius (20), read at its build too
  (TWN-SGT-001; §128; ADR-0016 point 5).

*Why:* §122 to §131 (decisions 239, 243 to 246, 248, 249; 250's calls 1, 2, 5).

## Point 5 (amended: a paragraph after "**Increment 6**")

**Increment 7** (TWN-HBL-001; E09 decisions 245, 250 call 2) gives the town records' buildings
**eight roles**, the pack's keys flat on the building (`BuildingDto`; `BuildingRoles`):
**`visit_primary`** (a primary skill, `attack`, `defence`, `power` or `knowledge`, and an amount:
the Wall of Knowledge's knowledge, the Order of Fire's power, the Hall of Valhalla's attack, the
Cage of Warlords' defence, each 1), **`visit_experience`** (an amount: the Academy of Battle
Scholars' 1 000), **`stables`** and **`lighthouse`** (flags: the Castle's), **`treasury`** (a
percent: the Rampart's 10), **`pond`** (a flag: the Rampart's Mystic Pond), **`cover`** (a
radius: the Necropolis's Cover of Darkness, 20) and **`necromancy`** (basis points: the
Necromancy Amplifier's 1 000, the Soul Prison's 2 000). Roles, not factions: a pack's building
carries its role whatever its faction, the original's faction tests the base pack's placement
(§121 call 2). The compiler refuses a second visit role on one building. The parameters
(`TownParamsDef`) gain **`pond`**: its resources in draw order (mercury, sulfur, crystal, gems:
the original's table 0x63E668) and its amount range (1 to 4). The Stables' points, the
Lighthouse's sea points and the week mark are the adventure part's (one value for the map's and
the town's, §121 call 3), the Lookout's 20 increment 1's `reveal`. Each is tier-2 data of the
reading, harvested or the harvest's gap-fill (`h3-harvest`, `cross-lane`).
*Why:* §122 (decision 245; 250 calls 2, 3).

## Point 6 (amended: a paragraph after "**E10's increment 1**")

**Increment 7** (E09 decisions 239, 248, 249) adds the town command's **`TownCommand::Upgrade
{ town, army, slot, target }`** (TWN-UPG-001; decision 248, a one-shot command as
`BuyWarMachine`, the original's creature dialog in the town screen), at any time of the actor's
turn, the turn checked by the caller; in order, each refusal typed and changing nothing: the town
in the store (`UnknownTown`); the army (`TownArmy`), the garrison row (the garrison hero's army,
else the town's own) of the actor's own town or the visitor's army of a town of the actor's team
whose visitor is the actor's (`NotOwner`; §131 names the own town's garrison row, criterion 9
and §134's 14 entries both its rows: T70 decides the own town's visitor row); a stack in the slot
(`NoStack`; T70 decides whether it is point 6's `EmptySlot`, as `Transform`'s); the upgrade of
point 2 (`NoUpgrade`); the price within the actor's treasury (the game's `CannotPay`, as every
price's). Then the price paid, the slot's creature replaced in place, its count kept; no visit,
no movement point, nothing drawn. **The visit's gains** cross as the services' (increment 5):
`h3-towns` names the role, the game applies the `h3_heroes::HeroChange`s and the adventure's
marks (`Visits::mark` with the town's object index, the Stables' week mark) in one infallible
application at ADR-0017 point 10's triggers. **The derived values** cross as plain inputs: the
towns' sea points written into the adventure (ADR-0016 point 1), the towns' basis points passed
to `h3_heroes::necromancy` (ADR-0013 point 2); the adventure never reads the store. No new
contract type.
*Why:* §121 calls 1, 4, 7; §123, §127, §130, §131 (decisions 239, 248, 249).

## Point 9 (amended: a paragraph after "**Increment 6**")

**Increment 7** bumps the town ruleset part (v11: the eight roles, the Pond's parameters; T66)
and the town state hash (v5: the Pond's week; T68). The adventure lane's versions it moves
(`cross-lane`): the adventure state hash (v32: the towns' sea points; T68), the game state hash,
the map import (T-29's refusal; T67b) and the adventure replay format (the next at merge: 32 → 33: `town upgrade`;
the Pond's, the Cover's, the Treasury's and the visit's replays re-recorded); the protocol (the
server lane's, the next at merge: 92 → 93) and the env's action encoding (the AI lane's, 26 → 27), each
`cross-lane` (ADR-0017 points 8, 9); `h3-harvest`'s roles and parameters (the battle lane's,
`cross-lane`). `shared/` (E09 T65): `TWN-QUIRK-24`'s flag once batch TWN-7's TWN-7-6 confirms
T-30 (the quirk flags 56; the profiles' ruleset hashes move); no new stream. Each number is the
next at merge, in merge order with the adventure lane's open work (E10 T4, the game state hash
v43): the second to merge rebases and bumps again.
*Why:* §134, §135, §137.

## Consequences and Alternatives considered (one bullet appended to each)

- Consequences, increment 7: one `shared/` pull request after batch TWN-7 (E09 T65): the five
  drafts with TWN-7's verdicts, `docs/03-domain.md`'s terms (the marks, the visit, the towns' sea
  points, the hide), `docs/06-security.md`'s lines (a team's lost tiles), `TWN-QUIRK-24`'s flag;
  `cross-lane` after it, T66 to T70 (§138). A Pond town is written every week's first day; a
  Cover costs a disc's hide and every player's re-reveal each new day (measured at T69).
- Alternatives, increment 7 (`TWN-Q40`): the marks as a set of heroes in the town store, or a new
  per-hero block (decision 246); the upgrade as a decision window as the Hill Fort's (decision
  248); the Necromancy's towns part as an effect on the owner's heroes (decision 249).
