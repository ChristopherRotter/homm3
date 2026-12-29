# E24 design notes, the last task

Working detail of E24's last task (`docs/epics/E24-map-client.md`, "The last task"; the sub-lane
`map-client-sub1`): its code readings, formats and layouts, as section 9 of E24's design notes. The conventions of
[`E24-design.md`](E24-design.md) hold (its addresses, the manager, each reading compared with VCMI 1.7.5 and
confirmed by captures); decisions live in the epic file, done tasks in full in [`E24-log-last.md`](E24-log-last.md).
Each increment L<n> has the sections §9.<n>0 to §9.<n>9 (L1: §9.10 to §9.19; L12: §9.120 to §9.129), under its heading.

## L1 — The visits that tell nothing (§9.10 to §9.19)

*Nothing yet.*

## L2 — The computers play in a local game (§9.20 to §9.29)

*Nothing yet.*

## L3 — The right mouse button on the adventure screen (§9.30 to §9.39)

*Nothing yet.*

## L4 — After a battle (§9.40 to §9.49)

*Nothing yet.*

## L5 — What the engine must tell: texts and lists (§9.50 to §9.59)

### 9.50 What the engine tells now, and to whom (protocol v169)

Each fact below is the original's own, read from its records; the rules carry the readings and the sources. Told means: to
the player the original's screen tells it to, by an event, by the view or by an answer to its question. No new fact is in a
view where the original keeps it from the player (`docs/06-security.md` names each).

| Fact | Rule | Told by | The client's use |
|---|---|---|---|
| An ally's quests at the visit | TWN-VEW-009, ADV-QST-011 | `GameQuery::TownScreen`'s `AllySeen::Held::quests` | L9's (`MCL-STUB-220`) |
| A gift's refusal: visited, or the Library's level | ADV-TCH-001 | `NothingGained`, `NothingWhy::Refused` new | §9.51 |
| What a visit teaches its own player | ADV-VIS-006 | `ObjectKnown` to the visitor's owner, `HeroMarked` (`SRV-STUB-4` lifted) | the map's hint, without a new view |
| What a flag shows its new owner's team | ADV-OWN-003 | `ObjectOwned` just after `ObjectFlagged` (`SRV-STUB-10` lifted) | §9.53, and a mine's hint |
| A normal week's and month's name | GAM-CAL-005 | `WeekStarted`, `MonthStarted`, the view | §9.52 |
| The monsters that ask gold: creature and count | ADV-MON-008 | `OfferKind::JoinForGold::asking` | §9.53 |
| The entrances an army defends | TWN-VEW-010 | `Moves::defended` with a hero's moves | §9.54 |
| A map's biography of a hero | GAM-HER-008 | `GameQuery::Biography` | §9.55 |
| An artifact lying on the map | ADV-PIK-007 | the view's `Object::artifact` | §9.56 |
| The player's list of towns | TWN-CAP-004 | the view's `town_list` | §9.57 |

- **Told after the command, by its difference.** What a visit teaches its own player and marks on its hero is told once the
  command is done, by comparing the visits' block with its copy from before (`OwnHeroes::tell_taught`, as movement points and
  marks are told since E16): one place for every rule that marks, a battle's end among them. The block is shared and copied on
  write, so a command that marks nothing compares one pointer.
- **A University's skills** are the visitor's alone (`KnownPart::Offered`), never its allies'.

### 9.51 The visited boxes and the Library's refusal (MCL-Q42 (a))

- **Which boxes** (each handler's first test, the hero's bit of the object; an OK's box of style 1 without a picture, before
  any question, price or level): the Arena ADVEVENT 1 (`visit_arena` 0x49E7D0), a School of Magic 72 (0x4A33E0), a School of
  War 159 (0x4A7A40), the Tree of Knowledge 147 (0x4A6710), the Library 67 and, not marked and below the level, 68
  (0x4A3280, the mark first at 0x4A3294). The other gifts (the Stone, the Axis, the Camp, the Tower, the Garden) had their
  visited boxes since E24 M5 T9c1 and lacked only the engine's word.
- **Ours:** `finds::Find::Asked` for the four that ask otherwise (their box alone), `Find::Library`'s `refused`; chosen in
  `engine::visits::shown` by `NothingGained`'s reason, in a recording by the hero's mark (`Find::of`, before the question).

### 9.52 The week's and the month's name (MCL-Q40 (a))

- **The original** draws `random_between(0, 14)` first at every week's start (0x4C87A6) and `random_between(0, 9)` for a month
  of neither a creature nor the Plague (0x4C8FCC), from its one stream; `player_turn_start` 0x4CC7D0 alone reads both, for the
  message each player sees, and the network game sends them with the turn. So the same for every player, and no rule reads it.
- **Ours:** drawn by a generator of its own from the game's seed, the day and which list, so that **no stream of the game
  moves**: a game recorded before v52 plays on as it did, its name apart. The first week and month have none: no message names
  them. A fair computer's world keeps the name.

### 9.53 The monsters' number and a freed mine's resource (MCL-Q63 (a), MCL-Q48 (a))

- **Only the offer for gold names a count** (`monster_join_for_gold` 0x4A7250 formats the stack's number and price; the free
  offer 0x4A7000 and the flight 0x4A6DF0 name the creature alone), so `asking` is that offer's alone: the player learns no
  number the box does not say.
- **A freed abandoned mine's box** takes MINEEVNT's record and the picture by the mine's own resource (its record's +0x1), not
  by its map subclass 7: `ObjectOwned::production` names it, `visits::mined` reads it, the subclass where nothing was told.

### 9.54 The swords and a visited bank's guards (MCL-Q37 (a), the rest)

- **The cursor** (0x40EA1F on): over the entrance of a garrison (33) or a town (98) not of the player's team the attack when
  an army defends it: a garrison's own (0x40EAD7), a town's by `town_defended` 0x5BDFE0 (a visitor, else its garrison hero's
  army, else its own). A neutral one too (0x40EB1B). Else the tile's kind as any other entrance's, a monster's guard included.
- **Ours:** `Moves::defended` names those entrances where the player explored them, for the hero whose moves it asks:
  `reach::Reach::defended`, one kind with a guarded tile (`Hover::cursor_in`). It is no view field: the garrison's view at
  level 0 says nothing, and a fair computer's world must show its player the same view as the game does.
- **A visited bank's guards** in its hint were on the wire (`Object::guards` once the team visited it, ADV-BNK-006): the
  client's `[hover]` table takes them now, the creature and the first count of its word.

### 9.55 A map author's biography (`MCL-STUB-102` lifted)

- **The original:** §6.9's portrait box, first case: the hero's flag +0x3D9 set shows the text at +0x3DE, an empty one an empty
  box. A map writes it for a hero type (SoD's custom heroes) or in a placed hero's or prisoner's body, the body's winning.
- **Ours:** asked as the hero screen opens and as another hero is listed (`Session::biography`, without waiting; a server's
  answer comes a pass later), kept by the open screen (`hero::Screen::map_biography`), the box's text before every other.

### 9.56 A random artifact drawn as what it became (`MCL-STUB-1` lifted)

- §2.7's picture: the copy's DEF `ava%04d` of its number, class 5; the client draws the game's own template of it (MCL-Q3 (a)),
  the comparisons the original's. `Object::artifact` names it for every artifact on the map, seen or not taken yet; its hint
  is the artifact's name, as a placed one's.
- A fair computer's world knows a lying artifact too (E31's row 32 amended): the player sees the picture.

### 9.57 The list of towns (`MCL-STUB-216` lifted; MCL-Q38 (a))

- **The original** appends a town taken to its new owner's list (`town_change_owner` 0x4C61E0) and closes the old owner's over
  it (`town_remove_from_owner` 0x5BE2D0); a new game's list is by the entrances' tiles.
- **Ours:** `h3_game::town_list` by each town's place among those taken (`h3_towns::Town::taken`), then by the tile; the view's
  `town_list`, kept by the fold from `TownCaptured`. The lists of the panels, the town screen and `Tab` follow it. A player's
  world keeps the places' order, not their numbers: which towns others took, and when, stays unknown.

### 9.58 The recordings and the game

- **The visited boxes** (`find-arena-visited`, `-school-`, `-war-`, `-tree-visited`): the hero's mark written by the situation
  (`visits`; a Tree's needs `hero = true`, its mark being the hero's own field), a step up onto the entrance, the box, Enter. The
  viewer takes a Tree's mark from its content's row, every other's from the visits'.
- **The biography** (`box-biography-map`, `-empty`): a map's text and an empty one, by SoD's customised hero types, which the
  map writer now writes (`Extras::biographies`: nothing else of the type customised).
- **The engine's draws written on the original's map:** a week's name (`rolls.week_name`) and an abandoned mine's resource
  (a `visits` entry's `resource`, the record's +0x1) are forced to what the engine drew under the sequence's `engine_seed`, so
  `game-week`'s and `battle-mine`'s boxes are the same picture in both (E24-design.md §5.13's 361 pixels and §5.21's gone).
- **`facts.window.txt`:** one map with every fact play can show without a stronger hero (§9.51 to §9.57); an undefended neutral
  town cannot be written: the game gives one without a garrison a drawn one, so the town is taken by a battle.

## L6 — A computer's turn as the original shows it (§9.60 to §9.69)

*Nothing yet.*

## L7 — A click or a key stops a walk (§9.70 to §9.79)

*Nothing yet.*

## L8 — The adventure options, the dig, the puzzle map (§9.80 to §9.89)

*Nothing yet.*

## L9 — The quest log (§9.90 to §9.99)

*Nothing yet.*

## L10 — The Kingdom Overview (§9.100 to §9.109)

*Nothing yet.*

## L11 — Sounds and small ones (§9.110 to §9.119)

*Nothing yet.*

## L12 — Records, and what was never recorded (§9.120 to §9.129)

*Nothing yet.*
