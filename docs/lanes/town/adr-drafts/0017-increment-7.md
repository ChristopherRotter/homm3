# ADR-0017 amendments for E09 increment 7 (draft)

- Status: Draft, written by T63 (2026-12-01); accepted at `TWN-Q41`; applied by T65 (`shared/`).
- Source: the design note `docs/epics/E09-design.md` Part I (§121 to §140); E09 decisions 239 to
  250 (`TWN-Q39`, `TWN-Q40`; T63's calls settled at `TWN-Q41`).
- Points touched: 1 (the command, the state, the build), 2 (the views, the Thieves' Guild's tie),
  3 (the week's first day, every new day), 4 (the Pond's draws), 8 (the env), 9 (the versions),
  10 (the visit's triggers and gains, the week's economy, the upgrade, the derived values), 11
  (the Necromancy's input, T-29's fallback); the Consequences; the Alternatives.

## Point 1 (amended: a paragraph after "**E09's increment 6**")

**E09's increment 7** (the buildings for heroes and the map, the creature upgrade; E09 decisions
239 to 250) adds one town command (ADR-0028 point 6): **`TownCommand::Upgrade { town, army, slot,
target }`** (TWN-UPG-001; decision 248) turns one whole stack of an own town's row, or of an
ally's visitor's own army in its host town, into the town's upgrade of its creature for
max(0, Δ) × count of each resource; its player's, in its turn, with no decision open
(GAM-DEC-001), any number a turn, each refusal typed and changing nothing; listed by
`legal_commands` for each stack the actor may upgrade and afford, with the town's target only
until `TWN-STUB-23` is lifted (§121 call 7). **The state.** A town's record gains the Pond's week
(the town state hash v5); the adventure state the towns' sea points per player (ADR-0016 point
1); a hero's mark of a town is E08's once-per-hero mark of the town's object (decision 246).
**The build** sets each player's towns' sea points after the towns' records exist (point 10),
draws no Pond (the first week empty) and gives no building's visit (the Vortex's triggers,
decision 239: the start teaches alone, TD-10).
*Why:* §121 calls 4, 5, 7; §123, §126, §127, §131 (decisions 246, 248).

## Point 2 (amended: a paragraph after "**E09's increment 5**")

**E09's increment 7** (TWN-VEW-006): the owner's town view gains **the Pond's week line** (none
before the first draw; a capture's new owner sees the week's draw); a hero's view its marks of
towns as E08's visit marks; a team's lost tiles are told as **`TilesHidden`** to that team
(ADR-0016 points 5 and 6); the upgrade and the visit's gains as the existing events
(`StackChanged`, the treasury's, `HeroChanged`, the levels). The fold gate maps the new event.
**The Thieves' Guild's best hero** (TWN-TAV-009 amended; E09 decision 236 (1)): the first of
equals in `AdventureState::hero_list`'s order (the original's first strictly greater; today by
id).
*Why:* §126, §129, §132, §133 (decisions 236, 245 (10)).

## Point 3 (amended: a paragraph after "**From E09 increment 6**")

**From E09 increment 7** (TWN-PND-001, TWN-TRS-001, TWN-COV-001; GAM-CAL-002 amended):
**every week's first day** draws **the Mystic Ponds** (point 4) right after `Towns::start_week`
(the Vortex flags). **Every new day** (day 1 has none; T69 checks the engine's), after the towns'
day (`town::start_day`) and before the income, runs **the Covers of Darkness**: each town with a
standing `cover` building, whatever its owner, hides its disc from every team but its owner's
(every team for a neutral town), then, once after all the hides, every player's owned objects
re-reveal (ADR-0016 point 5); then **the income**, which on a week's first day carries the owned
Treasuries' gold and the owned Ponds' resources (point 10). **No turn start gives a building's
visit** (TD-32, decision 239): a capturing hero gains at the next opening or visit.
*Why:* §121 call 6; §125, §126, §129 (decisions 239, 242, 244, 247).

## Point 4 (amended: a paragraph after "**E09's increment 6**")

**E09's increment 7** draws **the Mystic Ponds from the towns' stream** (`StreamId::TOWNS`) on
every week's first day (point 3), ADR-0028 point 2's draw; the stream's later draws move where a
Pond stands, so the replays and plans with a Pond town re-record and re-seed (T68). Nothing else
of the increment draws.
*Why:* §126, §134, §140.

## Point 8 (amended: a paragraph after "**E09's increment 6**")

**E09's increment 7** appends (`cross-lane`, the AI lane's paths, E09 decision 7) **14
`TOWN_UPGRADE` entries** (the encoding 26 → 27), one per row and slot of a town (the two rows'
seven slots, the town's target), each legal where `legal_commands` lists its command, the town by
its entrance in the tile head. The observation adds the Pond's line, a hero's marks (its towns
visited) and the towns' sea points where the adventure's observation has their kin. The visit's
gains need no entry (they follow the visit, the opening, the build and the hire).
*Why:* §134.

## Point 9 (amended: a paragraph after "**E09's increment 6**")

**E09's increment 7** bumps the adventure state hash (v31 → v32: the towns' sea points; T68), the
game state hash (the store's v5, the adventure's), the map import (T-29's refusal; T67b) and the
adventure replay format (the next at merge: 32 → 33: `town upgrade`; T70; the replays where a Pond stands or a
Cover, a Treasury or a visit building changes a state re-recorded, the goldens checked at T68 to
T71); the protocol (the server lane's, the next at merge: 92 → 93: the command, its errors, `TilesHidden`, the
Pond's view) and the env's action encoding (point 8), each `cross-lane`; the adventure ruleset
part stays; the town's own versions are ADR-0028 point 9's; `shared/` (T65) `TWN-QUIRK-24`'s
flag. Each number the next at merge, in merge order with the adventure lane's open work (E10 T4,
the game state hash v43): the second to merge rebases and bumps again.
*Why:* §134, §135, §137.

## Point 10 (amended: increment 5's list; a paragraph after increment 6's gains and costs)

In increment 5's list, "Town Portal's and Castle Gate's arrivals (increment 7)" becomes
"(increment 8)" (E09 decision 197).
**E09's increment 7: the visit of the town's buildings** (TWN-ONC-001, TWN-STB-001; TD-32 the
original's, decision 239; §121 call 1) takes the Vortex's place in increment 5's list: at **a
visit's end** (`settle_outcome`), **the opening**, **a build** (the command's and a town event's,
`build_told`, after its learning: the original's `town_build_effects`) and **a town's hire** (the
hired hero, after its learning), the town's part (ADR-0028 point 2) gives, per hero (the garrison
hero, then the visitor), the Mana Vortex, the Stables, the building visited once; the learning
stays where increment 5 has it. **Not a siege's end** (it teaches alone) **nor a turn's start**.
**The Stables** (decision 245 (3)): a hero without the week's Stables mark gets it and today's
points and day's maximum gain the adventure part's 400, as `visit_stables` without its Cavalier
upgrade. **The building visited once** (decision 246): the mark set (`Visits::mark`), then the
gain (ADR-0013 point 15.6), then `give_levels`; the mark kept through dismissal, defeat and
re-hire, saved with the state; a campaign's carried hero (E12) starts without it.
**The week's economy** (decisions 244, 245 (4), (5)): in the day's income (`day_income`) on a
week's first day, for each owned town with a `treasury` building ever built, in `TownId` order,
the owner's gold income gains trunc(G × percent / 100), G its gold **before** the day's income
(each Treasury the same G), in 64 bits, the treasury saturating (GAM-RES-001; T-32 fixed by
construction, `TWN-QUIRK-27`); each owned Pond town pays its week's amount of its resource; an
ally's nothing; the handicap and the computer's bonus wait (TD-33, `TWN-STUB-24`).
**The upgrade** (TWN-UPG-001): ADR-0028 point 6's checks, then the price paid, the slot's
creature replaced in place, its count kept; no visit, no movement point.
**The derived values** (§121 call 4; decisions 241, 249): the game sets each player's **towns'
sea points** at the new game, a build, a capture and a town's loss (the adventure part's
Lighthouse points times every town of the map with a standing `lighthouse` building in
`faithful`, times the player's own in `strict-fixed`: T-30, `TWN-QUIRK-24`) and passes **the
towns' basis points** of the hero's owner's towns to `h3_heroes::necromancy` (point 11; the
computer's estimate, `computer/fight.rs`, `cross-lane`). **The Lookout's reveal at the build**
(TWN-SGT-001): a build of a building with a `reveal` role reveals at once for the owner's team
(`TownReveal`), told as the capture's.
*Why:* §123 to §128, §130, §131 (decisions 239, 241, 244 to 246, 249).

## Point 11 (amended: a paragraph after "**From E09 increment 4**")

**From E09 increment 7**: the outcome's Necromancy (GAM-BAT-006) reads the share with the towns'
basis points of the hero's owner's towns (TWN-NEC-001; ADR-0013 point 2; `state/battle.rs`,
`cross-lane`). **T-29's fallback** (TWN-VIS-002, TWN-SIE-001 amended; decision 240;
`TWN-QUIRK-25`): another team's hero on a player's own town's entrance is no visitor (ADR-0016
point 3): no service, gain, learning or siege; a step onto it is a field battle against it alone
(GAM-BAT-004); `siege::defending_side` loses its TWN-SET-010 case.
*Why:* §130, §132 (decisions 240, 243, 249).

## Consequences and Alternatives considered (one bullet appended to each)

- Consequences, E09's increment 7: each new day a Cover pass (a disc per Cover town, every
  player's re-reveal; measured at T69), each week a Pond draw moving the towns' stream (T68).
- Alternatives, E09's increment 7 (`TWN-Q39`): VCMI's entering hero alone (decision 239); the
  Treasury and the Pond scaled by the handicap, rounded up, VCMI's (decision 244).
