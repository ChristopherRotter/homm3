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

*Nothing yet.*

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

(2026-12-28 and -29, builder `l10`; design-last §9.100 to §9.107; protocol v171, `cross-lane`.)

- **Read:** the window whole: its opener, page, constructor, drawing, presses, hover, procedure, bar and flags (14
  functions, 3 strings and the globals in `docs/exe/map.toml`). No artifact or creature moves between heroes in it.
  Its only opener is the map's button 3 or K; its only way on is a town's picture.
- **Built, the client:** `h3_map_view::overview` (`facts`, `laid`, `open`), `crate::overview_play` (hosted in play, on
  another player's turn too), `crate::overview` (the recordings' viewer, `h3-map-view overview`), the loop's ask
  (`timeline::kingdom`, `reach::Hosted::kingdoms`); the heroes' page offers the specialists' Upgrade
  (`creature::open_away`). `MCL-STUB-7` narrowed: its notice for this window only where a host takes none.
- **Built, the engine and the wire** (`cross-lane`: server, town, adventure): `GameQuery::Income` (GAM-RES-003's day,
  the asker's alone); `AllySeen::Visitor`'s `AllyScreen` (TWN-VEW-009: the overview opens an ally's visitor's hero
  screen, its owner's quest log and its book with it); `Manage::Dismiss` of a garrison hero (GAM-MAN-003: the overview
  offers it).
- **Recorded:** 16 runs of three situations, 150 shots (`clients/map/overview/`, `h3overview.py`), every one the whole
  screen exact in two passes under Wine. They corrected the first reading in nine places (§9.106). Not recorded: End
  and Page Down with fewer than four rows (MCL-Q576), the fades, the ally's visitor's hero screen whole (§9.106).
- **Played:** `overview.window.txt` (a hot seat of one, `overview-full`): 68 of 68 frames read back exact, every
  expected line met. `overview.online.window.sh` (Red's seat in its window against a local server, `overview-few`):
  every frame exact in two runs (98 and 95), Red's six commands in the server's journal and no other, each seat's
  record the server's. `play/tests/overview.rs`: a hot seat's and a server's pictures the same, Blue's seat on Red's
  turn changes nothing; the shared window tests (`play/tests/hosted.rs`): the turn's end, a dropped connection, late
  answers, the held popups and buttons.
- **Sounds:** none of its own (no call site in 0x51BD50 to 0x5225D0); its buttons `button.wav` through `h3-ui`'s
  standard button, as the dialogs' over it.
- **Checks:** `ci-run engine` 52458149106 green on a655b8775 (the merge of L5 and L9; no engine code after it),
  `ci-run clients` 52461018047 green on d43bf34a0 (no client code after it; coverage of the pure crates 100 %).
  Locally, since GitHub skips what needs the installation: play's tests of the overview, the hosted windows, the
  ally's town and the quest log (48 passed); `exe.py check`, `cited` (0 uncovered) and `sounds --check` (156 call
  sites); the overview's 150 shots drawn again after the merge and the same. The harness's Python tests: all but
  `test_h3altar`'s count of its set (35 written, 38 there: the shared branch's own, not of this package).
- **Questions:** MCL-Q572 to MCL-Q579. `overview_play::ODDITIES` turns Q573 to Q575, Q578 and Q579 to the fixed
  profile in one line; until the user answers, play shows the original's.
- **Left:** nothing of the window.

## L11 — Sounds and small ones

*Nothing yet.*

## L12 — Records, and what was never recorded

*Nothing yet.*
