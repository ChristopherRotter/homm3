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

2026-12-28/29, builder `l3`. Design: §9.30 to §9.34.

**Read.** `panel_right_click` 0x402E70 and `object_popup_text` 0x4137C0 whole (with its two quest texts 0x5743E0,
0x572E40), the start of `tile_click_path` 0x40A5D0, `garrison_quick_view_create` 0x5307D0's box and colours,
`quick_view_place` 0x530CA0, `terrname_load` 0x5B92A0, `level_up_dialog_proc` 0x4F9780's right press again,
`choice_frame_popup` 0x4F0B20 whole. Two readings the recordings corrected or settled: a press past the map's edge shows
nothing (the text's own case for it is never reached), and an empty list slot, its bars and the status bar show nothing.

**Built.**
- `h3-map-view`: `popup::text`, `popup::towns`, `popup::pictures`, `engine::popups`; `timeline::popups` (what lies under
  the mouse; a text held over a box). `h3-map-client`: `popup_play`, the painter's `popups`. `h3-ui`:
  `MessageBox::picture_at`.
- A level-up's descriptions over the map, the town screen and the Altar.
- Engine and wire (`cross-lane`): `h3_adventure`'s `AdventureState::tile_glance`, `h3_game::tile_glance`,
  `GameQuery::Tile` and `GameAnswer::Tile`, protocol v171, rule ADV-INF-009, `docs/06-security.md`'s projections.
- Harness: a held text, a town's and a garrison's quick view, a box's pictures' frames in the `[[popup]]` tables.
- With L9 joined: a visited hut's and guard's seer and quest in the hint and the popup, from the viewer's quest log
  (`engine::hover::quest_row`); a done hut's seer in the popup (`TileGlance::seer`).
- The window shows a popup at once: over a map on which nothing moves it ran the loop 600 s ahead for its next change,
  about a second, so the box came late or not before the release (M6's popups too; found in the hot-seat game's shots).
- `MCL-STUB-146` lifted. New: `MCL-STUB-160` (the hint of a hut whose quest is done names no seer), `MCL-STUB-161` (a box's
  pictures over the other windows). Questions MCL-Q516, MCL-Q517, MCL-Q518.

**Recorded** (each twice, every frame exact both times, its timeline as ours; kept with their digests): `popup-ground` (each
terrain, special grounds, an event, a Hole, the dark, past the edge), `popup-visits-a`, `popup-visited-a`, `popup-visited-b`,
`popup-owners`, `popup-banks`, `popup-teach`, `popup-quests` (every class of the hints), `popup-panels` (every panel item, both
lists' rows, the empty slots and places that show nothing), `popup-towns-0` to `-3` (the levels 0 to 3 of own, ally's,
enemy's and neutral towns and garrisons), `popup-garrison-colours`, `level-up-help`, `popup-box-chest`, `-event`, `-hut`,
`-shrine`, `-artifact`, `-school`, `-temple`, `-fortune`; over the town screen `dungeon-level-help`. The recordings corrected
four readings: nothing past the map's edge, the help boxes' place (their right edge at 592), the default cursor under a
held text, a garrison's box in the last town's colours.

**Played** (PLAYED)

**Sounds:** none: no popup plays a sample, nor does the press; no row of the ledger changes.

**Checks** (CHECKS)

**Left.** `MCL-STUB-160`, `MCL-STUB-161`.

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

*Nothing yet.*

## L11 — Sounds and small ones

*Nothing yet.*

## L12 — Records, and what was never recorded

*Nothing yet.*
