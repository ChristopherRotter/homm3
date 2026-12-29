# E24 log, the last task: done increments in full

The full record of E24's last task (L1 to L12; the sub-lane `map-client-sub1`). **Not start-of-session reading:** the
epic file keeps one line per done increment; read the matching section here when a task builds on an earlier one or a
decision is questioned.

## L0 — T0, the list with the user (2026-12-28)

The user, 23:00 and 23:26: finish the whole list, the work spread over sub-agents in parallel (the holidays' token allowance;
"one agent at a time" and "no large sub-agents in parallel" lifted for this run, packages kept sensible). His answers:

- **`cross-lane` consent for the whole list:** engine, wire and server (L5, L6, L7, L9), the client lane's crates (L2, L11),
  ADR-0016 point 6 amended for MCL-Q44 (a), **and the three items that waited for other lanes** are built here too: the town
  list's order (`MCL-STUB-216`, town), an ally's request for resources (`MCL-STUB-152`, ai), a map battle's obstacles
  (MCL-Q49 (a), battle). Those lanes are told in their inboxes.
- **He merges every pull request himself;** the branches are stacked so that work goes on meanwhile.
- **`HORSE2x` on a road** (L11, MCL-Q11 (c)): wanted, an option, **off by default**; the comparisons use the original's.
- The list itself stands as proposed, L1 to L12; the order is the run's: what shares code goes one after the other.

### The run's ids

| Increment | Questions | Stubs | Quirks |
|---|---|---|---|
| L1 | MCL-Q500 to Q507 | MCL-STUB-154 to -156 | MCL-QUIRK-101 to -105 |
| L2 | MCL-Q508 to Q515 | MCL-STUB-157 to -159 | MCL-QUIRK-106 to -110 |
| L3 | MCL-Q516 to Q523 | MCL-STUB-160 to -162 | MCL-QUIRK-111 to -115 |
| L4 | MCL-Q524 to Q531 | MCL-STUB-163 to -165 | MCL-QUIRK-116 to -120 |
| L5 | MCL-Q532 to Q539 | MCL-STUB-166 to -168 | MCL-QUIRK-121 to -125 |
| L6 | MCL-Q540 to Q547 | MCL-STUB-169 to -171 | MCL-QUIRK-126 to -130 |
| L7 | MCL-Q548 to Q555 | MCL-STUB-172 to -174 | MCL-QUIRK-131 to -135 |
| L8 | MCL-Q556 to Q563 | MCL-STUB-175 to -177 | MCL-QUIRK-136 to -140 |
| L9 | MCL-Q564 to Q571 | MCL-STUB-178 to -180 | MCL-QUIRK-141 to -145 |
| L10 | MCL-Q572 to Q579 | MCL-STUB-181 to -183 | MCL-QUIRK-146 to -150 |
| L11 | MCL-Q580 to Q587 | MCL-STUB-184 to -186 | MCL-QUIRK-151 to -155 |
| L12 | MCL-Q588 to Q595 | MCL-STUB-187 to -189 | MCL-QUIRK-156 to -160 |

## L1 — The visits that tell nothing

*Nothing yet.*

## L2 — The computers play in a local game

*Nothing yet.*

## L3 — The right mouse button on the adventure screen

*Nothing yet.*

## L4 — After a battle

*Nothing yet.*

## L5 — What the engine must tell: texts and lists

**2026-12-29, sub-lane map-client-sub1, `cross-lane` (engine, wire, map import and writer, the client's use).** Design:
[`E24-design-last.md`](E24-design-last.md) §9.50 to §9.58. Protocol **v169** (an ally's quests) and **v171** (the rest), game state hash **v52**, town state hash **v7**,
map import **v44**. Lifted: `MCL-STUB-1`, `MCL-STUB-102`, `MCL-STUB-216`, `SRV-STUB-4`, `SRV-STUB-10`. New rules GAM-CAL-005,
GAM-HER-008, TWN-CAP-004, TWN-VEW-010; amended ADV-TCH-001, ADV-VIS-006, ADV-OWN-003, ADV-MON-008, ADV-PIK-007, ADV-QST-011,
TWN-VEW-009.

- **Read:** the four visits' first tests (0x49E7D0, 0x4A33E0, 0x4A7A40, 0x4A6710; the Library's 0x4A3280), the names' draws
  (0x4C87A6, 0x4C8FCC) and their one reader 0x4CC7D0, the gold offer 0x4A7250, the cursor's swords (0x40EA1F on,
  `town_defended` 0x5BDFE0), the portrait's box 0x4DD660, the random artifact's picture 0x4C9990, the towns' lists (0x4C61E0,
  0x5BE2D0). Each compared with VCMI where it has the thing; the names are the original's alone.
- **Built, engine and wire:** a gift's refusal told (`NothingWhy::Refused` new); what a visit teaches its own player and marks on
  its hero told after the command by the written bits (`OwnHeroes::tell_taught`, `BitGrid::added_since`); `ObjectOwned` after a
  flag; the names from a generator of their own, no stream moved, kept in one byte (`Names`; the RoE flag moved to the cold
  `Progression`, so a fork costs what it did); `JoinForGold::asking`; `h3_game::defended` in `Moves`; `Object::artifact`;
  `GameQuery::Biography`; `h3_towns::Town::taken` and `h3_game::town_list`. An ally's quests at the visit
  (`AllySeen::Held::quests`), whose use is L9's. The fold keeps all of it: over every golden replay it equals the view.
- **Built, client:** `Find::Asked` and the Library's refusal; the drawn names on the weeks' and months' boxes; the exact number
  asking gold; a freed mine's resource (`visits::mined`); `Reach::defended`; a visited bank's guards; `engine::became` for
  artifacts; the map's biography on the hero screen; the lists by `town_list`. The situations write a biography
  (`HeroSpec::biography`, the map writer's `Extras::biographies`).
- **The goldens** (189) rehashed from their own commands: only the hash lines and the two versions moved. `h3-server`'s and the
  scripts' pinned hashes with them.
- **Recorded** (each twice, exact): `find-arena-visited`, `find-school-visited`, `find-war-visited`, `find-tree-visited` (every
  frame 0 differing); the hero screen's `box-biography-map` and `box-biography-empty` (0 differing). **Again, with the original's
  draw forced to ours:** `game-week` (`rolls.week_name = 12`, the engine's drawn name under seed 1): its nine frames of the week's
  box, 361 pixels each until now, 0 differing; `battle-mine` (`resource = 6`, a new key of a situation's `visits`: the resource the
  engine drew, written on the original's mine): its two frames of the freed mine's box, 16 007 pixels each until now, 0
  differing (the battle's three stay, `battle-mine-frames.txt`), with `battle-mine-retreat` of the same map (exact once; three
  more runs under a loaded machine began the battle 1 ms late, the pictures the same). Not recorded: the gold
  offer (`ask-join-gold` has it), the swords and a visited bank's hint (`hover-owners`, `hover-banks` have them).
- **Played:** `clients/map/games/facts.window.txt` on `facts.toml`'s map in play's window (a single game, seed 7,
  day 8): the biography's box over the hero screen; the Library's refusal; the Arena's choice, then its visited box by Space;
  the freed mine's Ore, the drawn resource, in its box; the random artifact in its own picture; the town taken last in the
  list; the swords with the day over the farther town's entrance; the second week "of the Raven", the engine's name. 678 of 678
  frames read back exact, 801 of 801 as composed afresh, 678 of 678 as the headless loop's, 0 lines amiss.
- **Sounds:** none new: a visit's sound is its class's (`visit_sound` 0x4AB410, `Sounds::visit_sound`), the same at a visited object;
  the boxes' OK the standard button's.
- **Speed:** `month-start-xl-144` rose 5.9 % at first: `event_at` went out of line in the month's walk when the crate's units moved;
  `#[inline]` on it, now -1.12 % against its baseline. The forks as before (+0 instructions).
- **Checks:** @CHECKS@
- **Left:** L9's use of the quests (`MCL-STUB-220`). A School too dear for its visitor (ADVEVENT 73) is told as `OfferRefused`; its
  box is L1's.

## L6 — A computer's turn as the original shows it

*Nothing yet.*

## L7 — A click or a key stops a walk

*Nothing yet.*

## L8 — The adventure options, the dig, the puzzle map

*Nothing yet.*

## L9 — The quest log

(2026-12-28 and -29, builder `l9`; design-last §9.90 to §9.94; protocol v170, `cross-lane`.)

- **Read:** `quest_log_open` 0x52E430 and all it calls, its three callers, the nine quest types' lists and
  the texts' records, `quest_init` and `seer_hut_load`'s draws (13 new entries and 4 amended in
  `docs/exe/map.toml`). The window is the picture, sixteen centred rows, the bar and the OK: no quest's
  picture, no title item, no hint, no right press, no deadline, no reward.
- **Built, the engine** (`cross-lane`): **ADV-QST-014**, the quest's text variant and the seer's name drawn
  as the game is built (`AdventureState::draw_quest_words`, the setup stream's last draws; ADV-QUIRK-79:
  the original divides by zero at the 49th hut), told with the log's entries beside the hero a mission
  names where the map gives it a look of its own (`QuestLogEntry`'s `variant`, `seer`, `hero`); a player's
  world keeps them for its own log's quests alone. Three quest goldens' final hashes moved
  (`quests-guard-s1`, `quests-hut-s1`, `quests-monster-s1`: commands and checkpoints unchanged); no other
  draw or hash.
- **Built, the client:** `h3_ui::quest_log` (the window), `h3_map_view::quest_log` (the rows' texts, the
  button's state), `crate::quest_play` (hosted over the map, on another player's turn too), the hero
  screen's and the meeting's child (`hero::Child::Quests`), an ally's garrison hero's its owner's quests
  (L5's `AllySeen::Held::quests`); the button lit or put out by every visit's end as the engine's log
  stands (`Hosted::log_lit`, over L1's feed `crate::purse`). `MCL-STUB-103` and `MCL-STUB-220` lifted.
- **Recorded:** 32 recordings of six situations (`clients/map/quest-log/`, `h3quests.py`), every one exact in
  two runs under Wine: twelve quests of the types 1 to 8, seventeen, forty, long rows, none, two in the
  meeting; the bar, the OK, the keys, the right button, an expired deadline; opened by the button, by Q,
  from the hero screen and from the meeting. The visits lie where the engine lets a hero step: a Seer's
  Hut is not entered from above, so none of the situations' visited huts lies below its hero.
- **Played:** `quest-log.window.txt` (hot seat, `quests-pair`): dark before the first visit, lit at its
  end, the log by the button and by Q, from the hero screen, from both heroes of the meeting: 121 of 121
  frames exact, every expected line met. `quest-log.online.window.sh` (Red's seat in its window against a
  local server, the same map): the log on day 1 by the button and from the hero screen, on day 2 by Q,
  121 of 121 frames exact, nothing of the log sent (Red's four commands in the journal: two steps, two End
  Turns), each seat's record the server's.
- **Sounds:** the OK's `button.wav` as it goes down (`button_press` 0x4568B8, its ledger row set); the
  opening, the rows and the bar have none in the original. The button that opens it presses through the
  panel's and the screens' own.
- **Checks:** `ci-run clients` 52444112233 green on fe98521ed (the last commit of code; coverage of the pure
  crates 100 %), `ci-run engine` 52437686679 green on 9c34dfcb6 (coverage, replays, gates, bench; no
  engine code after it). Locally, since GitHub skips what needs the installation: play's tests of the
  hosted windows, the quest log, the ally's town, the hero screen and the meeting; the three quest goldens and the three shipped maps' verified; `exe.py check`, `cited`
  and `sounds --check`; the harness's `test_h3quests`; ours drawn again and the same: `quest-log` 32,
  `hero` 185, `meeting` 165, the sequence `hover-quests` (44 frames), whose hint shares its lists.
- **Questions:** MCL-Q564 (who draws a seer's name and a quest's text: the engine, as built), MCL-Q565
  (the meeting's Quest Log in a network trade: his own quests, as built).
- **Left:** nothing of the window. Beside it, seen in play and not of this package: a Seer's Hut's and a
  Quest Guard's visit still tells none of its texts (its question a notice the engine's default
  declines).

## L10 — The Kingdom Overview

*Nothing yet.*

## L11 — Sounds and small ones

*Nothing yet.*

## L12 — Records, and what was never recorded

*Nothing yet.*
