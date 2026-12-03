# E10 special victory and loss conditions and the score survey (E10 T8a)

Increment 2's survey (E10 decisions 4, 5; the epic's increment 2 sketch): the scenario's special
victory and loss conditions and the won scenario's score, read from `Heroes3.exe` (the Complete
edition, SHA-256 `aac39e8c…`), compared with the wiki and VCMI 1.7.5, with a census of the 160
shipped maps. **The cut** (E10 decision 33, the user at T8a's start after the reading was measured:
about 5.4 KB of unread code in ten functions, the census, VCMI and the wiki): **whole**; not
chosen: two parts, the original first and our side next (recommended); two parts, the score
first.

What was read before and is only cited here: the check's moments and the verdict (survey
`E10-teams.md` §4, `scenario_condition_met` 0x4F2CE0), the conditions' messages and the end
screens (`docs/epics/E27-design.md` §5.2, §5.5), the resources, mines, Grail, days and the loss's
days tests (E10 T1a, E31 T1a3c), the "standard also" flag's first part (E27 M3 T2a, §21.1). Read
here (whole unless said): the conditions' read `map_conditions_read` 0x4C3200, the rest of
`victory_standard_set` 0x4BF780, the tests of goals 0, 1, 3, 5, 6, 7, 8, 10 and 11 and of the two
losses, the score's float step. Addresses and names: `docs/exe/map.toml`; the game record's
fields from +0x1F89C: `docs/exe/structs.toml`.

## 0. Findings in short

- **Eleven goals and three losses**, one each per map (the codes of `h3_map::Victory` and `Loss`).
  Codes 11 (every monster) and 12 (survive N days) exist in the executable for three SoD campaign
  scenarios only (map_header_read writes them, §1.1); no shipped map has them and `h3_map` rejects
  them: E20's (and E34's, HotA's editor).
- **Each goal has its own test at its own moments** (§1.3): most run for the **current player**
  (the one whose turn it is) and credit it; some credit another colour: the town's owner (3, 4),
  the new owner (6), the hero's owner (7, 10), the battle's winner (5).
- **The "computers too" flag** is tested only by goals 0, 1, 2, 6, 8, 9 and 10 (the current
  player's team must hold a human, or the flag be set); goals 3, 4, 5 and 7 never test it. The
  shipped maps (and VCMI's notes on the map editor) always set it for 3, 4 and 7 and never for 5
  (§2), so only goal 5's behaviour shows: the verdict counts it only for the viewing human's team.
- **The game's start settles the conditions** (`victory_standard_set` with 1, §1.2): it drops a
  goal 5 whose hero is missing or on a human's team (with a team-for-colour mix-up, A-59), a goal 7
  whose tile holds no monster, a goal 6 whose town a human's team owns, and **both losses of a town
  or a hero when two or more teams hold a human**, or when the named town or hero is not a human
  team's. The losses so never meet a multi-team hot seat or a hosted game of two human teams.
- **The "standard also" flag**: goal 5 always gets it; goals 0, 4 and 10 lose it when one colour
  alone plays; otherwise the file's (E27 §21.1, confirmed whole).
- **A goal met by a colour ends the game** at the next check: won for the viewing human's team,
  lost for the others (E27 §5.2); goal 5 only for the viewing team. A loss met by a colour of the
  viewing team: lost; the time's loss: lost for all.
- **The score** (E27 §5.5, CLT-Q105) re-read for its float step: the base times the difficulty's
  `f32` factor is exact in the x87 and truncated, so on Hard a base that is a multiple of 10 scores
  one less than 1.3 times it (200 → 259; A-63). The Grail's +25 is for the human who dug the Grail
  up (the wiki: who built it; D-88).
- **The census** (§2): 52 maps with a special goal (capture a town 14, Grail 7 with the Tutorial,
  monster 7, artifact 5, hero 5, dwellings 5, mines 4, creatures 2, resources 1, upgrade 1,
  transport 1), 19 with a special loss (the time 15, a town 2, a hero 2). Towns are named by their
  entrance tile, heroes by the tile they stand on, monsters by their tile. One map plays alone
  (Island of Fire) and its goal has no standard victory: increment 1's one-team conquest must give
  way there (§7).
- **Disputes** D-85 to D-90 (mines and Lighthouses, the creatures' count, the one-player rule, the
  Grail's bonus, the losses in a multi-team game, the transport's moment) and **quirk candidates**
  A-59 to A-63 (§6). **The Grail goal and the Grail's bonus wait for E09's increment 8** (the
  engine has no Grail on the map, §7).

## 1. The original (the code reading)

### 1.1 The record and its read

The game keeps the map's header record at +0x1F86C (`map_header_read` 0x4C4390 writes it; the
scenario screen reads the same copy). The victory condition is its +0x30 (game +0x1F89C, 0x4C
bytes; H3API's `H3VictoryCondition`), the loss its +0x7C (game +0x1F8E8, 0x24 bytes). The header
read clears the met flags (+0x78, +0x9E) and sets the met colours to -1 (+0x79, +0x9F).

`map_conditions_read` 0x4C3200: the two flags (any non-zero byte is true) into +1 (the standard
victory also) and +2 (computers too), then by the code: 0 the artifact (u8 in RoE, else i16); 1
the creature (same widths) and a u32 count; 2 the resource (i8) and a u32 amount; 3 the town's
tile (three u8), the hall code, the fort code; 4 a tile whose 0xFF bytes become -1 (any town); 5
the hero's tile; 6 the town's tile; 7 the monster's tile; 8, 9 and 11 nothing; 10 the artifact
(u8) and the town's tile; 12 a u32 of days. The fields as the game holds them:

| Game + | Field | Codes |
|---|---|---|
| 0x1F89C, 0x1F89D, 0x1F89E | the code (0xFF none), the standard also, computers too | all |
| 0x1F8A0 | the artifact | 0, 10 |
| 0x1F8A4, 0x1F8A8 | the creature, the count (7: the monster's creature, written at the start) | 1, 7 |
| 0x1F8AC, 0x1F8B0 | the resource, the amount | 2 |
| 0x1F8B4 to 0x1F8BC | the town's tile, i32 each | 3, 4, 6, 10 |
| 0x1F8C0, 0x1F8C1 | the hall code (0 Town Hall, 1 City Hall, 2 Capitol), the fort code (0 Fort, 1 Citadel, 2 Castle) | 3 |
| 0x1F8C4 to 0x1F8CC, 0x1F8D0 | the hero's tile, the hero's type (found at the start) | 5 |
| 0x1F8D4 to 0x1F8DC | the monster's tile | 7 |
| 0x1F8E0 | the days | 12 |
| 0x1F8E4, 0x1F8E5 | met, met by (a colour) | all |
| 0x1F8EC to 0x1F8F4; 0x1F8F8 to 0x1F900, 0x1F904 | the loss's town tile; its hero's tile and type | loss 0; 1 |
| 0x1F908; 0x1F90A, 0x1F90B | the loss's days (u16); met, the colour it concerns | loss 2; all |

The hall code is tested against buildings 11 + code (Town Hall 11, City Hall 12, Capitol 13) in
the town's every-built set (+0x158, which keeps what a built one supersedes), the fort code against
7 + code; a hall code 3 (VCMI reads 0 to 3) is never met. `h3_map`'s doc comment on
`UpgradeTown::hall` ("0 town hall … 3 capitol") is off by one: a fix in the build's round.

**Codes 11 and 12** (`map_conditions_campaign` 0x4C4700): in a campaign game, map_header_read
rewrites three scenarios' victory by the campaign's id and its second argument, by its values a
scenario's index (not followed; campaign 10's
index 2 to code 11 without the standard victory, campaign 12's index 0 to code 11 with it,
campaign 11's index 2 to code 12 with 112 days). The map editor cannot write them; HotA's can. Their tests: code 11 met (no
colour written) when no other tile holds a monster (`monster_victory_test`, after a monster's
end); code 12 (`victory_days_test`) once the day number exceeds the days. E20's.

### 1.2 The start (`victory_standard_set` 0x4BF780)

Called with 0 after the header's read (the scenario screen's copy) and with 1 by `new_game_heroes`
once the heroes are placed (random ones drawn, a hero on a town's tile moved to its entrance).
**Both calls:** goals 0, 4 and 10 clear the standard flag when exactly one colour is not defeated
(+0x1F636; never at the screen, where every flag is clear), else a campaign decides by its ids,
else set it; goal 5 sets it; the others keep the file's. **With 1 only**, in this order:

1. **Goal 5:** the hero whose map tile is the condition's (the 156 hero records' +0, +2, +4),
   kept by type in +0x1F8D0. The goal is dropped (code 0xFF: the standard victory alone) when no
   hero stands there, or when a human colour's **team byte equals the hero's owner's colour
   number** (0x4BF98C; the owner's own team is never looked up). A map without teams gives each
   colour the team of its own number (`map_teams_default` 0x4C47D8), so there it reads "the
   hero's owner is human"; on a map with teams it tests an unrelated team (A-59).
2. **Goal 7:** the tile must hold a monster's entrance (class 54, access 0x10); its creature goes
   to +0x1F8A4. Else the goal is dropped and the standard flag set.
3. **Goal 6:** the town at the tile (the towns' entrances, +5 to +7); the goal is dropped when its
   owner's team holds a human. A missing town is read through address 1 (a crash; only a broken
   file names none).
4. **Loss 1 (a hero):** the hero on the loss's tile, kept by type in +0x1F904. The loss is dropped
   when no hero stands there, when **two or more teams hold a human**, or when the hero's owner's
   team holds no human (an unowned hero is kept).
5. **Loss 0 (a town):** dropped when two or more teams hold a human, when the town is unowned or
   when its owner's team holds no human (a missing town as in 3).

"Holds a human" is the player record's human byte (+0xE2) of a colour of the team. Random draws
never give the victory artifact of goals 0 and 10 (`hero_pool_init` 0x4C4EF4 bans it).

### 1.3 The goals' tests

"Current" is the player whose turn it is (`current_player` 0x69CCA8); every test first requires
the current player not defeated. "Human test": the current player's team holds a human
(`player_id_is_human`) or the computers-too flag is set. Each test sets the met flag and the colour
and the caller runs the check (`scenario_condition_met` 0x4F2CE0 with 0) where it does not run
anyway; T1a's §4.1 lists the check's own moments.

| Code | Test | Called | Human test | Met when | Met by |
|---|---|---|---|---|---|
| 0 artifact | `scenario_conditions_test` 0x5F1610 | the turn's end; every artifact a hero gains (`hero_give_artifact`) | yes | a hero of the current player holds it, or (a combination artifact) one hero holds every part of its set | current |
| 1 creatures | `scenario_condition_test` 0x5F1B10 | the turn's end; after a battle, an event, a visit, a town's visit | yes | the type's count (its upgrade not counted) over the current player's heroes plus each of its towns' shown army ≥ the count; a garrison hero's army is the town's shown army, so it would count twice (A-60) were the hero in the list; it is not (§8.1, row 1: once) | current |
| 2 resources | `victory_resources_test` 0x5F1C80 | the turn's end, a human's turn start, the new day (its check only then), an event, a visit | yes | the current player's stock ≥ the amount | current |
| 3 upgrade | `victory_upgrade_test` 0x5F1D40 | the turn's end; a building built | **no** | the town has an owner and its hall and fort codes are built | the town's owner |
| 4 Grail | `victory_grail_test` 0x5F1EF0 | the turn's end; the Grail built (also by a computer's visit) | **no** | a town of the current player's team (the condition's, or any) has building 26 | the town's owner |
| 5 hero | `victory_hero_defeat_test` 0x5F2100 | after a battle between heroes (below) | **no** | the defeated hero's type is the condition's | the battle's winner |
| 6 capture | `victory_capture_town_met` 0x5F22A0 | the town changes owner (`town_change_owner`, after `victory_capture_town_is`) | yes | always | the new owner |
| 7 monster | `monster_victory_test` 0x5F2390 | the monster beaten (a won battle, after its treasure), fled (not after a fight), joined (free or for gold) | **no** | its tile is the condition's | the hero's owner |
| 8 dwellings | `victory_dwellings_test` 0x5F2600 | a dwelling's owner changes | yes | every dwelling record (classes 17 and 20) owned by the current player's team; an unowned one fails | current |
| 9 mines | `victory_mines_test` 0x5F2720 | a mine's or Lighthouse's owner changes | yes | every record of the mines' vector (mines, abandoned mines and **Lighthouses**) owned by the current player's team | current |
| 10 transport | `victory_town_visit_test` 0x5F2860 | a hero's visit of a town (own, or after its capture); Town Portal's arrival | yes | the visit's tile is the condition's and the hero holds the artifact (or every part of its combination) | the hero's owner (the current player for parts) |
| loss 0 town | `loss_town_test` 0x5F2E40 | a town's capture | — | the captured town is the condition's | the former owner |
| loss 1 hero | `loss_hero_test` 0x5F2E10 | after a hero leaves the game by a battle (either side's loss, a retreat and a surrender too) and at a town's visit (0x4AB179) | — | `hero_mission_critical` 0x5F2A40: kind 1 and the hero's type is the condition's (or a campaign's kept hero) | the hero's former owner |
| loss 2 time | `loss_days_test` 0x5F2F20 | a human's turn start (and a network turn's end) | — | the day number exceeds the days | current |

**Goal 5's battles** (adventure_battle 0x4AD470): on a won attack, the attacker's colour for the
defender's hero; on a lost one, the defender's colour for the attacker's hero; on a battle both
sides lost, both; after a quick battle between two computers, the attacker's colour for the
defender's hero. A hero lost to a monster gives the defender's colour, no player's (not followed
further). Any of
these met flags then reaches the verdict, which counts code 5 only for the viewing player's team:
a computer's or a monster's defeat of the hero ends nothing and leaves the goal unmeetable (the
hero is gone; a re-hired hero of that type would count again), and the standard victory, which
goal 5 always has, decides.

**The day number** is (month × 4 + week − 5) × 7 + day: 1 on the first day. A loss of 84 days is
met at the first human turn start of day 85.

### 1.4 The verdict and after (cited)

The check (T1a's §4.2; E27 §5.1, §5.2): the eliminations, then the special victory
(`scenario_victory_test` 0x4F15E0: once met, the colour on the viewing player's team wins, another
loses; code 5 only the first; the GENRLTXT of each code, E27's table), else the loss
(`scenario_loss_test` 0x4F2960: codes 0 and 1 for a colour on the viewing team, code 2 for anyone:
lost), then the standard victory only when there is no special goal or it allows the standard
(+0x1F89D): no enemy left, won with `victory_by_conquest`, overwriting a loss met in the same
check; then no human left: lost. So **a conquest without the standard flag does not end the
game**: the goal (or the time's loss) does.

## 2. The census (the 160 shipped maps, `h3_map::read`)

A throwaway example over `h3_map::read` (not committed, as T1a's), with the objects at each
condition's tile.

- **Victory:** standard 108; special 52. By code with its flags (standard also / computers too):
  0 artifact 5 (all 1/1; artifacts 12, 30, 35, 55, 92: no combination); 1 creatures 2 (0/0;
  creature 43 × 500, 83 × 25); 2 resources 1 (1/1; gold 75 000); 3 upgrade 1 (1/1, Hold the
  middle: Capitol and Castle in a neutral town); 4 Grail 7 with the Tutorial (all 1/1; one any town,
  Search for the Grail); 5 hero 5 (all 0/0); 6 capture 14 (0/0 4, 0/1 8, 1/0 2); 7 monster 7 (0/1
  5, 1/1 2); 8 dwellings 5 (0/1 3, 1/1 2); 9 mines 4 (0/0, 0/1, 1/1 ×2); 10 transport 1 (1/1,
  artifact 96). The editor's own constraints VCMI notes hold on every map: goals 0, 4, 10 with the
  standard, 3, 4, 7 with computers too, 5 without.
- **Loss:** standard 141; the time 15 (56 days 2, 84 2, 112 4, 140 3, 168 3, 280 1); a town 2 (For
  Sale, Fort Noxis); a hero 2 (Adventures of Jared Haret, Unholy Quest).
- **How the tiles name objects:** a town by its entrance (the object's anchor less 2 columns: all
  14 capture, 7 Grail but the any-town one, the upgrade, the transport and both town losses); a
  hero by the tile it stands on (the anchor less 1); a monster by its anchor. Wings of War's hero
  stands on a town's anchor and is moved to its entrance (TWN-SET-010), which is the condition's
  tile: found only after that move. Thousand Islands (both) names a **random hero** (class 70,
  Teal, computer only): its type is known only after the draw.
- **The start's drops (§1.2) on the shipped maps:** none fires in a game with one human team.
  Goal 5's heroes all belong to computer-only colours; goal 6's towns are neutral (9) or a
  computer's (5); both losses' heroes and towns are the human's. Each of the four maps with a
  town or hero loss has one colour a human may play, so no setup of a shipped map reaches the
  drop of two human teams (an edited or hosted setup could).
- **Mines and Lighthouses:** of the four mines maps, Overthrow Thy Neighbors has a Lighthouse beside
  its 52 mines (D-85).
- **One player alone:** Island of Fire (RoE, Red alone) with goal 7 without the standard: the
  original plays on to the monster's defeat or the 112 days; increment 1's engine ends it at its
  first check by conquest (E10 decision 27's case; T1a's census counted teams, not a lone player).
- **Goal 6 with computers too clear** (6 maps) and goal 1 (2) and 9 (1): a computer's capture,
  creatures or mines then count for nothing; the human-only test is visible there.

## 3. The score and the end messages

- **The base** (`scenario_base_score` 0x4F3E30, E27 §5.5): 200 − (days + 10) / (towns + 5),
  integer division (i32, toward zero), days the day number (§1.3), towns the screen player's (its
  +0x3E); + 25 when `grail_finder` 0x69950C is the viewing player (set only when a **human** current
  player digs the Grail up, 0x40EFF3; D-88); + 25 with `victory_by_conquest` (the standard victory
  ended the game). It may be negative after long games (2 000 days with one town: −135).
- **The final score** (`scenario_win_screen` 0x4F3F60; `scenario_score` 0x4F3EB0 the same for a
  campaign): the base as an `f32` (exact), times `difficulty_score_factors` 0x67F558 (`f32`: 0.8,
  1.0, 1.3, 1.6, 2.0) in the x87, truncated by `crt_ftol` toward zero. The product of a 16-bit
  integer and a 24-bit factor is exact in any x87 precision, so the score is exactly
  trunc(base × F) with F the `f32` values: 0.8 is 13 421 773 / 2^24 (above 0.8), 1.3 is
  10 905 190 / 2^23 (below 1.3), 1.6 is 13 421 773 / 2^23 (above). So Easy is 4·base/5 and Very
  Hard 8·base/5 by integer division (Normal and Impossible exact), but on **Hard a multiple of 10
  scores one nearer zero than 13·base/10** (200 → 259, −130 → −168), any other base 13·base/10
  (A-63). The engine needs no
  float: an i64 product and a shift.
- **The rank's creature and the high scores** are the shell's (E27 §5.5, §5.6). The engine reports
  the score with the result; the shell needs the day, the difficulty and the score (CLT-Q105).
- **The messages' values** (E27 §5.2; the client lane's note of 2026-11-12): the goal's code and,
  by code, the artifact, the count and the creature, the amount and the resource, the hero (its
  type's name, or a map's custom name), the town (its name); the loss's town or hero and the colour
  it concerns (GENRLTXT 671 names a teammate's hero). Codes 3, 4, 7, 8, 9, 10 need no value.

## 4. How the conditions name their objects, and the engine's ids

The original names each by a tile and settles heroes and monsters at the start (§1.2); after that
it tests tiles (towns, monsters, transport) or types (heroes). The engine's ids and what survives:

| Object | The original | The engine's id | Capture, removal, replacement |
|---|---|---|---|
| a town (3, 4, 6, 10, loss 0) | its entrance tile, each test | `TownId`: the town's index among the map's towns, fixed at the build (ADR-0028 point 3) | a capture changes its owner only; no rule removes or replaces a town |
| a hero (5, loss 1) | its type, found by its tile at the start | the hero's `HeroId` in the store (one record per type from its first placing or draw, kept: `GameState::hero_record`) | defeat sends the hero to the pool; a re-hire keeps the record, so the original's "by type" is the record; a random hero is known only after the build's draw |
| a monster (7) | its tile | the static map object's index (`AdventureState::object`) | a defeat, a flight or a join removes the object; the index stays (marked removed) and no object takes its place |
| an artifact, a creature, a resource (0, 1, 2, 10) | type ids | `ArtifactTypeId`, the creature's and the resource's ids | none |
| the dwellings, the mines (8, 9) | the vectors, each test | the map's objects of those classes with owners | a defeated player's become neutral (GAM-END-003) |

So the import names towns by `TownId` and monsters by object index; heroes are named by the hero
object (or the town a hero stands on) and settled to a `HeroId` at the build, after the draws and
the moves onto towns. A condition whose tile names nothing of its kind is the start's drop for
goals 5 and 7 and loss 1, a refused import for goal 6 and loss 0 (the original crashes; agent's
call: refuse with an import error), and goal 3's or 10's town missing never meets.

## 5. `TWN-STUB-16` and `ADV-STUB-9`'s condition fact

- **`TWN-STUB-16`** (the town lane's `town/leave.rs::check_dismissal`): the original's hero screen
  disables Dismiss while `hero_mission_critical` holds (outside a campaign: the loss is kind 1 and
  names the hero's type). Since the loss is dropped at the start unless one team holds the humans
  (§1.2), the rule binds only then. Its other caller is the loss's own test. Lifting it reads the
  game's loss condition from the town lane's dismissal check: `cross-lane` with the user's consent
  (E10 decision 7) or the town lane's inbox.
- **`ADV-STUB-9`**: `RetreatFacts::wanted` (h3-contracts) is the fact "the scenario's victory
  condition is to defeat this hero"; the original's computer reads it (`ai_retreat_test` 0x41E570:
  code 5 and the hero's type, whatever the flags or the side). Increment 2 sets it for the goal 5
  hero at the battle's start (`state/battle.rs::start_battle`); the stub's other facts stay E31's.

## 6. VCMI 1.7.5 and the wiki; disputes and quirk candidates

**VCMI** (`MapFormatH3M.cpp::readVictoryLossConditions`, `CMap::checkForObjectives`,
`CGameState::checkForVictory`) turns each condition into triggered events evaluated for every
player at its checks, the special victory as "all of (is human, the goal)" when computers may not
win by it, the special loss as "all of (is human, the loss)". It resolves the tiles to object ids
once at the load. It agrees on: goal 5 always with the standard victory ("H3 behavior"); the
editor's fixed flags; the upgrade's codes (hall code + 1 as its hall level); the dwellings (classes
17 and 20, an unowned one failing); the time (day > days); the creatures over heroes and towns.
**The wiki** (Victory and Loss Conditions; Score) gives one-line rules, the Lighthouses in "flag
all mines", the score's formula without its rounding.

| Id | Dispute | The original (code) | VCMI / wiki | Recommendation |
|---|---|---|---|---|
| D-85 | the mines goal's objects | every mines' record: mines (53), abandoned mines (220), Lighthouses (42) | VCMI class 53 alone; the wiki: Lighthouses count | the original (the wiki agrees); a batch row |
| D-86 | the creatures' count | a garrison hero's army twice (A-60) | VCMI each army once | to the checkpoint with A-60; batch GAM-2 (§8.1): the original counts once too |
| D-87 | one player alone | goals 0, 4, 10 lose the standard flag | VCMI every goal | the original (no shipped map differs) |
| D-88 | the score's Grail bonus | the human who dug the Grail up | the wiki: who installed it in a town | the code; a batch row |
| D-89 | the town and hero losses with two or more human teams | dropped at the start | VCMI keeps them, per human | the original |
| D-90 | the transport's moment | at a visit of the town (or Town Portal's arrival) by the hero holding it | VCMI at any check while the hero is in the town (garrison or visitor) | the original |

VCMI was not read for a monster's flight or join (its "destroyed objects" list); the code counts
both (§1.3).

**Quirk candidates** (`A-<n>`; classed at T8b's checkpoint):

- **A-59** goal 5's start drop compares a human colour's team byte with the hero's owner's colour
  (§1.2): no effect without teams; on a map with teams the goal is dropped or kept by an unrelated
  team. No shipped map shows it (Thousand Islands (allies): Teal is computer-only, no team 5).
  Recommended: fixed (the owner's team), harmless either way on the shipped maps.
- **A-60** the creatures goal counts a garrison hero's army twice (§1.3): moving the hero into the
  garrison row doubles its count toward the goal, an exploit. Recommended: fixed (each army once,
  as VCMI); a batch row first confirms that a garrison hero is in its player's hero list.
  **Refuted** by batch GAM-2's row 1 (§8.1): the hero leaves the list; `ADV-QUIRK-64` withdrawn.
- **A-61** goals 3, 4, 5 and 7 ignore the computers-too flag. The editor sets it for 3, 4, 7 and
  never for 5; goal 5's verdict is the viewing team's anyway. Recommended: the original's for 3,
  4, 7 (accepted, no shipped map differs); goal 5 as A-62.
- **A-62** goal 5 counts only for the viewing player's team (the client lane's note of
  2026-11-13): the same as "humans only" in a single player game; in a hot seat it depends on which
  human viewed last. Recommended: the defeat counts for the winner's team when it holds a human
  (VCMI's rule), a computer's or a monster's never; the standard victory decides then.
- **A-63** the score's Hard factor below 1.3 (§3): harmless and accepted (the shell shows the
  original's number).
- **A-64** (read before T10b1, 2026-12-02; classed by E10 decision 46): §1.3's new-day test of
  goal 2 (`new_day` 0x4C8227) runs with current player 8, so its defeated byte is the day and it
  never meets; the turn start's test (before the timed events) finds the income instead. Accepted,
  the original's (no engine moment). The other sites as pinned: design note §26, "As read".

Rules, not quirks (recommended): the losses dropped with two or more human teams (D-89), a goal 6
dropped when a human's team owns its town at the start, the transport's and the capture's credit
to the hero's or new owner, the combination's parts meeting goals 0 and 10 (no shipped map; VCMI
not), the victory artifact banned from random draws.

## 7. The engine today

- **Increment 1's check** (`state/end.rs`, GAM-END-004 to -006): after every accepted command but
  `EndTurn`, at the turn's end before the count-down, at a human's turn start; the verdict a
  conquest (one team left with a human) or no human left; `GameResult { winner, why }` with
  `EndReason::{Conquest, NoHumanLeft}` ("increment 2 adds the scenario's special conditions").
  The conditions join it: the special victory first, the loss, then the conquest only without a
  goal or with its standard flag (§1.4). A one-team game's first-check conquest (E10 decision 27)
  keeps its rule only when the standard victory counts (Island of Fire, §2).
- **The moments:** the engine's check is finer than the original's tests (after every command),
  and the original's tests run for the current player at its own events (§1.3). Testing every goal
  for the current player at every check meets each goal at the same command or earlier in the same
  turn; the visible difference is a goal met mid-turn then lost before the turn's end (a computer
  spending its gold), which the original's turn-end test misses. A question for T8b.
- **The import** (`h3_map::import`) carries no condition (`GameSetup` has none; the client lane's
  CLT-Q79: E10 adds them). The reader parses all three and rejects codes 11 and 12.
- **The Grail:** no Grail on the map, no digging, no obelisks (the town lane's E09 increment 8;
  `TWN-STUB-17`, E31's stub on the puzzle target). Goal 4's test can be built (building 26 in the
  condition's town or any; the original's `grail_victory_town` 0x5F2160 limits where it may be
  built, E09's) but not met, and the score's Grail bonus stays 0 until E09's increment 8 digs.
- **The wire:** `EndReason` and `GameResult` are on it (`h3-protocol`, ADR-0018 point 5): a new
  reason or field is the server lane's mapping in the same pull request (`cross-lane`); the env's
  terminal (`h3-sim`) reads the result.

## 8. Batch GAM-2's plan (the capture harness; rows `GAM-2-<n>`)

The writer (`h3_map::writer`) writes the standard victory and loss only (0xFF, 0xFF): the batch
needs the conditions in `h3_map::writer` (the adventure lane's) and in `h3-experiment`'s map spec
(`cross-lane`, as T5 allowed). Hot seat or one human, Easy, two runs each; the readings at risk
first:

| Row | What | Predicted (the reading) | Settles |
|---|---|---|---|
| GAM-2-1 | goal 1, Red's hero with N − k of the creature moves into its town's garrison row holding k more; End Turn | won at the move's check if the hero list holds the garrison hero (the hero's k counted twice), else at the turn's end | A-60, D-86 |
| GAM-2-2 | goal 9 on a map with two mines and a Lighthouse; Red flags both mines, then the Lighthouse | no win after the mines; won at the Lighthouse's flag | D-85 |
| GAM-2-3 | goal 5 on a map with teams (Red human on team 1, the hero Blue's, Blue alone on team 0): the scenario screen and the first End Turn | the goal dropped (the standard victory's text in the scenario info); with Blue on team 1 instead, kept | A-59 |
| GAM-2-4 | goal 5, Tan's (computer) hero beaten by Blue (computer) in Blue's turn; Red then beats every enemy | nothing at Tan's hero's defeat; GENRLTXT 660 at the conquest | A-62 |
| GAM-2-5 | loss 1 in a hot seat of Red and Blue on two teams, Red's named hero lost; and with one human | two teams: nothing (dropped); one: GENRLTXT 254, the lost screen | D-89, §1.2 |
| GAM-2-6 | goal 7, the monster joins for gold; another run, it flees | won at the join; won at the flight | §1.3 |
| GAM-2-7 | goal 10, the hero holding the artifact enters the town; another run, it buys the artifact while in the town and stays | won at the entry; no win until it leaves and enters again | D-90 |
| GAM-2-8 | goal 6 std 0 ai 0, a computer captures the town; the human then beats every enemy | nothing at the capture, nothing at the conquest (no standard): play goes on | §1.3, §1.4 |
| GAM-2-9 | Hard, a won game whose base is a multiple of 10 (a chosen day and towns) | the score screen's final score 13·base/10 − 1 | A-63 |
| GAM-2-10 | a won game after Red dug the Grail up and did not build it; another after it built a Grail given by an event | +25 in the first, not in the second | D-88 (needs a Grail on the map: E09's increment 8's maps, or the original's dig on a shipped map) |

### 8.1 The outcome (E10 T11, 2026-12-03)

Run on the capture harness (Complete 4.0 `Heroes3.exe` under Wine, without HD; Easy but rows 9 and
10, Hard; a hot seat or a single scenario as each row needs), twelve maps written by `h3-experiment`
with `[map.victory]` and `[map.loss]` (parts a to l, specs `experiments/specs/E10-batch-GAM-2{a..l}.toml`,
recipes `clients/capture/batches/`), two runs each: `experiments/results/E10-batch-GAM-2{a..l}.md`
and `…-run2.md` (E10 decision 51: built and run by two worker sub-agents). The runs differ only in
their draws (the starting bonus's gold and artifact, a monster's aggression, the week's creature);
every reading below is the same in both. **Every row as read but row 1, where the reading's
condition fails: A-60 refuted.**

| Row | Part | Verdict | What the original did | Rules |
|---|---|---|---|---|
| GAM-2-1 | a | **the reading's condition fails** (A-60 refuted; the engine's count the original's) | the variant: the garrison empty, the goal 15 Pikemen, the hero's 10 (the survey's setup reaches N at the visit either way). Moved into the garrison row the hero left Red's hero list (heroes 0, the list empty): no win at the visit, the move, the screen's close or the turn's end (10, not 20). The control: five Pikemen hired into the garrison hero's army on day 2, won at Red's day-2 End Turn (GENRLTXT 277). Each army once (D-86 as VCMI): `ADV-QUIRK-64` withdrawn | GAM-VIC-005, -003 |
| GAM-2-2 | b | as read (D-85) | a sawmill (MINEEVNT 0) and an ore pit (MINEEVNT 2) flagged: no win; the Lighthouse flagged: ADVEVENT 69, GENRLTXT 291, won | GAM-VIC-013 |
| GAM-2-3 | f, g | as read (A-59) | single scenario, Red human on team 1, Blue on team 0, the goal hero Blue's: the victory 255 from the start, the scenario information's mark scnrvict.def frame 11 and GENRLTXT 235 (the standard's), the hero beaten with no box, nothing at the End Turn; the teams swapped (g): kept (frame 5, GENRLTXT 230), won at the battle (GENRLTXT 253). The engine keeps the goal in f (`ADV-QUIRK-63`, fixed) | GAM-VIC-001, -009 |
| GAM-2-4 | h | as read (A-62), a variant | Blue's and Tan's computers walled in apart from Red (Blue's computer avoids a target Red can reach): Blue beat Tan's goal hero in its day-1 turn, the condition "met by Blue", GENRLTXT 6 for Tan, nothing ended; Blue, without a town, out at its day-7 turn's end: GENRLTXT 9, then 660 at Red's day-8 start, won (the score screen: base 222, final 177 on Easy). The variant: the last enemy out by the days, not by Red's battles (the same conquest) | GAM-VIC-009, -015; GAM-SCO-001, -002 |
| GAM-2-5 | i | as read (D-89, §1.2) | game 1, a hot seat of Red and Blue (each its own team): the loss 255 from the start; Red's hero lost to 20 Archangels: no box, Red not out (its town), End Turn to Blue; game 2, a single scenario: the loss kept, GENRLTXT 254, the lost screen (result 0) | GAM-VIC-001, -015; GAM-LOS-002 |
| GAM-2-6 | c | as read | Expert Diplomacy, ten friendly Peasants (the aggression held at 5 to 7 by restarts): the join for gold (ADVEVENT 89+90) accepted, 100 gold, GENRLTXT 287, won; in a second game declined and the flight (ADVEVENT 91) let go: GENRLTXT 287, won | GAM-VIC-011 |
| GAM-2-7 | d | as read (D-90), a variant | the victory's artifact is barred from the draws (§1.2, GAM-VIC-016), so no Artifact Merchant sells it: the hero starts on the town's entrance holding it. No win on day 1, at either End Turn or Red's day-2 start, nor at the step out; at the step back in GENRLTXT 293 (no town screen), won | GAM-VIC-014 |
| GAM-2-8 | j, k | as read, in two maps | a computer holding the goal's town can be beaten only by taking it, which meets the goal: j, goal 6 without the standard and the computers, Blue's computer took the neutral town on day 1: not met, nothing through day 3; k, the town left neutral, Red beat Blue's only hero: GENRLTXT 6, Blue out, the conquest flag 0, play went on through day 3 | GAM-VIC-010, -015, -003 |
| GAM-2-9 | l (game 3) | as read (A-63) | Hard, the date written to day 22, one town, the conquest: the base 220, the final 285 (the high score's entry; 13 x 220 / 10 = 286) | GAM-SCO-001, -002 |
| GAM-2-10 | l (games 1, 2) | as read (D-88), the original's half | Hard, day 1, one town, the conquest: game 1, the Grail's place written under Red's hero and dug up (the finder Red), kept: base 249, final 323; game 2, the Grail given by a map event and built (GENRLTXT 598 yes, building 26; the finder none): base 224, final 291. The +25 is the digger's. The engine's half: `ADV-STUB-23` (E09's increment 8) | GAM-SCO-001 |
| GAM-2-11 | e | as read (decision 36) | the goal 31 wood, the town opened from the town list (no visit): one wood bought at its Marketplace (31), the Tavern built (26): no win in the window, at the screen's close, at either End Turn or Red's day-2 start; five wood bought on day 2 (31) and kept: won at Red's day-2 End Turn (GENRLTXT 279) | GAM-VIC-006 |

E10 T11 marks the rules `verified` with these results as sources. The harness learned
(`clients/capture/README.md`, "The goals' moments" and "The conditions, the scenario's information
and the score"): the won and lost screens after an End Turn, a turn's boxes and a town step; a
single scenario (`players = ["Red"]`) and a `new_game`'s own players, difficulty and bonus; the
scenario information (`info`), the score screen and the high score's entry (`score`); the Grail's
place written and a dig; `game:conditions`, `game:grail`; a monster's aggression required.

## 9. The interfaces' sketch (for T8b)

- **`h3_game::GameSetup`** gains `victory` and `loss` (the client lane's shell fills them from the
  scenario screen, CLT-Q79): `Victory { goal, standard_also, computers_too }` with
  `Goal::{Artifact(ArtifactTypeId), Creatures(creature, count), Resources(resource, amount),
  Upgrade(TownId, hall 0..=2, fort 0..=2), Grail(Option<TownId>), Hero(HeroRef),
  Capture(TownId), Monster(object index), Dwellings, Mines, Transport(ArtifactTypeId, TownId)}`;
  `Loss::{Town(TownId), Hero(HeroRef), Time(days)}`; `HeroRef` the hero object (or the town whose
  tile it stands on) settled to a `HeroId` at the build. The import resolves the tiles (§2's
  offsets) and refuses a goal 6 or loss 0 naming no town.
- **The build** (`GameState::new`): §1.2's settling once (the standard flag, the drops), the
  settled condition in the state (hashed: the game state hash's next version), the victory
  artifact banned from random draws (`GameSetup::banned_artifacts`, joined by the build).
- **The check:** each goal's test for the current player (§1.3's "met by"), the verdict's order of
  §1.4, `EndReason` gaining `Goal(code)`, `Loss(kind)` (the losing colour), `TimeExpired`; the
  result carries the score per winning human (`GameResult` or the `GameOver` event: the day, the
  towns, the difficulty, the score). The met colour's team wins when the goal counts for it (the
  computers-too flag or a human on it; goal 5 humans only); a loss ends the game lost for the
  humans (no winner), the time for all.
- **Elsewhere:** `RetreatFacts::wanted` at the battle's start (§5); `check_dismissal` refuses the
  loss's hero (`TWN-STUB-16`, §5); the env's terminal and the server's reasons (`cross-lane`).

## 10. The proposed rule ids

New groups (E10 decision 7): **`GAM-VIC`** (the special victories), **`GAM-LOS`** (the special
losses), **`GAM-SCO`** (the score).

- `GAM-VIC-001` the conditions from the map and their settling at the start (§1.2), `-002` the
  standard flag's rewrite, `-003` the computers-too test (and the goals that skip it), `-004` to
  `-014` the eleven goals' tests (§1.3), `-015` the verdict's order (§1.4; amends GAM-END-004),
  `-016` the victory artifact banned from random draws.
- `GAM-LOS-001` the town's loss, `-002` the hero's loss (and its dismissal refused, the town lane's
  `TWN-STUB-16`), `-003` the time.
- `GAM-SCO-001` the base, `-002` the final score with the factor's truncation.
- Quirks (`ADV-QUIRK-63` on): A-59 to A-63 by the checkpoint's answers.

## 11. For T8b: the checkpoint's questions

1. **The cut:** the design note and the build in rounds: (a) the setup and the import (the
   conditions in `GameSetup`, the tiles resolved, the build's settling), (b) the tests and the
   verdict (the goals, the losses, the reasons on the wire), (c) the score, the stubs and the
   writer for the batch, then batch GAM-2 and the audit (recommended); or the score first (the
   shell's stub lifted sooner).
2. **The moments** (§7): every goal tested for the current player at every check (recommended), or
   each goal only at its original events.
3. **A-60 / D-86** (the garrison hero's army twice): fixed (recommended) or the original's.
4. **A-62** (goal 5 for the viewing team only): the winner's team if it holds a human (recommended)
   or the original's viewing team.
5. **D-85** (the Lighthouses in the mines goal) and **D-89** (the losses dropped with two or more
   human teams): the original's (recommended), or VCMI's.
6. **A-59, A-61, A-63:** A-59 fixed, A-61 and A-63 accepted (recommended).
7. **`TWN-STUB-16`:** lifted here `cross-lane` (recommended: one line in `check_dismissal` reading
   the state's loss) or handed to the town lane's inbox.
8. **The Grail goal before E09's increment 8:** built and tested with a state that has building 26
   (recommended), or left to E09's increment 8 with a stub.
